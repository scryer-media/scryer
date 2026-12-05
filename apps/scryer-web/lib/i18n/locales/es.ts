import type { LocaleDictionary } from "../types";

const es: LocaleDictionary = {
  "settings.defaultMonitorType":
    "Monitorización predeterminada para títulos nuevos",
  "settings.defaultMonitorTypeHelp":
    "Selección inicial al añadir o solicitar un título. Los títulos existentes y las suscripciones a listas no cambian.",
  "settings.libraryDefaultTitleTags": "Etiquetas para títulos nuevos",
  "settings.libraryDefaultTitleTagsHelp":
    "Se añaden a cada título que se agrega a esta biblioteca, ya sea a mano, desde una lista o al aprobar una solicitud. Los títulos encontrados por un escaneo de la biblioteca y los que ya están aquí no cambian.",
  "error.reason.ACQUISITION_PROWLARR_VERSION_UNSUPPORTED":
    "Esta versión de Prowlarr no es compatible. Actualiza Prowlarr a la 2.0 o posterior.",
  "error.reason.ACQUISITION_PROXY_CONFIG_NOT_FOUND":
    "No se encontró la configuración del proxy.",
  "error.reason.ACQUISITION_PROXY_REPOSITORY_UNAVAILABLE":
    "El cliente de descarga tiene asignado un proxy, pero el repositorio de proxies no está conectado.",
  "error.reason.ACQUISITION_RECOVERY_SEARCH_JOB_NOT_FOUND":
    "No se encontró la tarea de búsqueda de recuperación.",
  "error.reason.ACQUISITION_RELEASE_DOWNLOAD_URL_INVALID":
    "La URL de descarga del lanzamiento no es válida.",
  "error.reason.ACQUISITION_RELEASE_FLAG_UNSUPPORTED":
    "Indicador de lanzamiento no compatible.",
  "error.reason.ACQUISITION_RELEASE_NAME_SOURCE_REQUIRED_INVALID":
    "El nombre y el origen del lanzamiento son obligatorios y deben tener una longitud limitada.",
  "error.reason.ACQUISITION_RELEASE_PROTOCOL_REQUIRED":
    "Un cliente seleccionado requiere un protocolo de lanzamiento.",
  "error.reason.ACQUISITION_RELEASE_SIZE_OUT_OF_RANGE":
    "El tamaño del lanzamiento no debe ser negativo.",
  "error.reason.ACQUISITION_RELEASE_URL_FLAG_LIST_EXCEEDS_INPUT_LIMIT":
    "La URL o la lista de indicadores del lanzamiento supera el límite de entrada.",
  "error.reason.ACQUISITION_RELEASE_URL_INVALID":
    "La URL del lanzamiento debe usar HTTP, HTTPS o un magnet válido.",
  "error.reason.ACQUISITION_REPLACEMENT_PASSWORD_REQUIRED":
    "Se requiere la contraseña de reemplazo.",
  "error.reason.ACQUISITION_RESOLVED_NZB_INVALID":
    "Los bytes del NZB resuelto no son válidos.",
  "error.reason.ACQUISITION_ROUTED_DOWNLOAD_CLIENT_NOT_FOUND":
    "No se encontró el cliente de descarga enrutado.",
  "error.reason.ACQUISITION_SABNZBD_CREDENTIALS_REQUIRED":
    "SABnzbd requiere una clave de API o un usuario y contraseña.",
  "error.reason.ACQUISITION_SCOPE_NOT_FOUND":
    "No se encontró este elemento buscado. Actualiza la página.",
  "error.reason.ACQUISITION_SEARCH_ACTOR_DISABLED":
    "El actor de la búsqueda está desactivado.",
  "error.reason.ACQUISITION_SEARCH_ACTOR_NO_LONGER_EXISTS":
    "El actor de la búsqueda ya no existe.",
  "error.reason.ACQUISITION_SEARCH_ACTOR_UNAVAILABLE":
    "El actor de la búsqueda no está disponible.",
  "error.reason.ACQUISITION_SEARCH_FACET_INVALID":
    "Tipo de búsqueda guardado no válido.",
  "error.reason.ACQUISITION_SEARCH_FACET_REQUIRED":
    "Se requiere el tipo de búsqueda.",
  "error.reason.ACQUISITION_SEARCH_FACET_UNSUPPORTED":
    "Tipo de búsqueda no compatible.",
  "error.reason.ACQUISITION_SEARCH_RUNNING":
    "Ya hay una búsqueda de adquisición en curso.",
  "error.reason.ACQUISITION_SEARCH_VERSION_UNSUPPORTED":
    "Versión de búsqueda guardada no compatible.",
  "error.reason.ACQUISITION_SEASON_EPISODE_INVALID":
    "La temporada y el episodio deben incluir valores numéricos.",
  "error.reason.ACQUISITION_SEASON_EPISODE_REQUIRED":
    "Se requieren la temporada y el episodio.",
  "error.reason.ACQUISITION_SEASON_INVALID":
    "La temporada debe ser un número entero.",
  "error.reason.ACQUISITION_SEASON_PACK_SEARCH_SUBJECT_NO_SEARCHABLE_TITLE_EXTERNAL_IDS":
    "El sujeto de la búsqueda del pack de temporada no tiene ningún título ni ID externos que se puedan buscar.",
  "error.reason.ACQUISITION_SEASON_VALUE_INVALID":
    "Valor de temporada no válido.",
  "error.reason.ACQUISITION_SEEDING_PROFILE_NAME_CONFLICT":
    "Ya existe un perfil de compartición con este nombre.",
  "error.reason.ACQUISITION_SEEDING_PROFILE_NOT_FOUND":
    "No se encontró el perfil de compartición.",
  "error.reason.ACQUISITION_SELECTED_LIBRARY_UNAVAILABLE_INCOMPATIBLE_ENDPOINT":
    "La biblioteca seleccionada no está disponible o no es compatible con este endpoint.",
  "error.reason.ACQUISITION_SELECTED_SEASON_NO_LONGER_MATCHES_TITLE":
    "La temporada seleccionada ya no coincide con este título. Actualiza el título e inténtalo de nuevo.",
  "error.reason.ACQUISITION_SERIES_MOVIE_SEARCH_SUBJECT_NO_SEARCHABLE_TITLE":
    "El sujeto de la búsqueda de la película de la serie no tiene ningún título que se pueda buscar.",
  "error.reason.ACQUISITION_STAGED_PAYLOAD_TOO_LARGE":
    "La carga supera el límite de tamaño de preparación.",
  "error.reason.ACQUISITION_TITLE_BEING_MOVED_SEARCH_UNAVAILABLE":
    "Este título se está moviendo. La búsqueda estará disponible cuando termine el traslado.",
  "error.reason.ACQUISITION_TITLE_NOT_FOUND": "No se encontró el título.",
  "error.reason.ACQUISITION_TITLE_NO_LONGER_EXISTS_NOT_FOUND":
    "No se encontró el título seleccionado.",
  "error.reason.ACQUISITION_TITLE_NO_NAME_EXTERNAL_IDS":
    "El título no tiene nombre ni ID externos.",
  "error.reason.ACQUISITION_TRANSPORT_PROXY_INVALID":
    "La configuración del proxy de transporte asignado no es válida.",
  "error.reason.ACQUISITION_WANTED_ITEM_NOT_FOUND":
    "No se encontró el elemento buscado.",
  "error.reason.ACQUISITION_WANTED_KIND_INVALID":
    "Tipo de elemento buscado guardado no válido.",
  "error.reason.ACQUISITION_WEAVER_JOB_IDENTITY_INVALID":
    "Identidad de tarea de Weaver no válida.",
  "error.reason.ACQUISITION_WEAVER_JOB_ID_INVALID":
    "Id de tarea de Weaver no válido.",
  "error.reason.ACQUISITION_WEAVER_VERSION_UNSUPPORTED":
    "Este Weaver es demasiado antiguo para torrents. Actualiza Weaver para usarlo con torrents.",
  "error.reason.API_KEY_API_KEYS_RESTRICTED_USERS_WHO_MANAGE_SYSTEM_SETTINGS":
    "Las claves de API están restringidas a los usuarios que gestionan los ajustes del sistema.",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_DECLARATIONS_INVALID":
    "Las declaraciones de claves de API de desarrollo deben tener ID de búsqueda únicos.",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_DECLARATION_INVALID":
    "Declaración de clave de API de desarrollo no válida.",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_LOOKUP_ID_COLLIDES_USER_MANAGED_KEY":
    "El ID de búsqueda de la clave de API de desarrollo coincide con una clave gestionada por un usuario.",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_LOOKUP_ID_DIFFERENT_SECRET":
    "El ID de búsqueda de la clave de API de desarrollo tiene un secreto distinto.",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_OWNER_DOES_NOT_EXIST":
    "El propietario de la clave de API de desarrollo no existe.",
  "error.reason.API_KEY_ENVIRONMENT_SEEDED_API_KEYS_MANAGED_SCRYER_DEV_API_KEYS":
    "Las claves de API cargadas desde el entorno se gestionan con SCRYER_DEV_API_KEYS.",
  "error.reason.API_KEY_EXPIRED_REVOKED":
    "La clave de API ha caducado o ha sido revocada.",
  "error.reason.API_KEY_LABEL_CONTROL_CHARACTER":
    "La etiqueta de la clave de API no debe contener caracteres de control.",
  "error.reason.API_KEY_LABEL_REQUIRED":
    "Se requiere una etiqueta para la clave de API.",
  "error.reason.API_KEY_LABEL_TOO_LONG":
    "La etiqueta de la clave de API no debe superar los 120 caracteres.",
  "error.reason.API_KEY_OWNER_DISABLED":
    "El propietario de la clave de API está desactivado.",
  "error.reason.API_KEY_OWNER_NO_LONGER_EXISTS":
    "El propietario de la clave de API ya no existe.",
  "error.reason.API_KEY_VALUE_INVALID": "Clave de API no válida.",
  "error.reason.APPLICATION_UPGRADE_APPLICATION_UPDATE_NOTICE_UNAVAILABLE":
    "El aviso de actualización de la aplicación no está disponible.",
  "error.reason.APPLICATION_UPGRADE_BACKUP_ALREADY_EXISTS":
    "Se rechaza sobrescribir una copia de seguridad existente de la aplicación.",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDTAG_DOES_NOT_MATCH_CURRENT_APPLICATION_UPDATE_NOTICE":
    "ExpectedTag no coincide con el aviso de actualización actual de la aplicación.",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDTAG_REQUIRED":
    "ExpectedTag no debe estar vacío.",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDVERSION_DOES_NOT_MATCH_CURRENT_APPLICATION_UPDATE_NOTICE":
    "ExpectedVersion no coincide con el aviso de actualización actual de la aplicación.",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDVERSION_INVALID":
    "ExpectedVersion debe ser estrictamente más reciente que la versión en ejecución.",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDVERSION_REQUIRED":
    "ExpectedVersion no debe estar vacío.",
  "error.reason.APPLICATION_UPGRADE_INSTALLATION_UNAVAILABLE":
    "Esta instalación no es apta para la actualización de la aplicación.",
  "error.reason.APPLICATION_UPGRADE_INSTALLER_DIGEST_INVALID":
    "Resumen del instalador no válido.",
  "error.reason.APPLICATION_UPGRADE_INSUFFICIENT_FREE_SPACE_APPLICATION_UPGRADE":
    "No hay suficiente espacio libre para la actualización de la aplicación.",
  "error.reason.APPLICATION_UPGRADE_JOB_ALREADY_RUNNING":
    "Ya hay una tarea de actualización de la aplicación en curso.",
  "error.reason.APPLICATION_UPGRADE_JOURNAL_PHASE_UNSUPPORTED":
    "El diario de actualización de la aplicación registra una fase no compatible.",
  "error.reason.APPLICATION_UPGRADE_JOURNAL_SCHEMA_UNSUPPORTED":
    "El diario de actualización de la aplicación usa un esquema no compatible.",
  "error.reason.APPLICATION_UPGRADE_NO_APPLICATION_UPDATE_NOTICE_UNAVAILABLE":
    "No hay ningún aviso de actualización de la aplicación disponible.",
  "error.reason.APPLICATION_UPGRADE_RUNNING_EXECUTABLE_NO_PARENT_DIRECTORY":
    "El ejecutable en ejecución no tiene directorio principal.",
  "error.reason.APPLICATION_UPGRADE_RUN_NOT_FOUND":
    "No se encontró la ejecución de la actualización de la aplicación.",
  "error.reason.APPLICATION_UPGRADE_UPGRADE_MANIFEST_TAG_DOES_NOT_MATCH_EXPECTEDTAG":
    "La etiqueta del manifiesto de actualización no coincide con expectedTag.",
  "error.reason.APPLICATION_UPGRADE_UPGRADE_MANIFEST_VERSION_DOES_NOT_MATCH_EXPECTEDVERSION":
    "La versión del manifiesto de actualización no coincide con expectedVersion.",
  "error.reason.AUTHORIZATION_ACTION_PERMISSION_DENIED":
    "No tienes permiso para realizar esta acción.",
  "error.reason.AUTHORIZATION_LIBRARY_ACCESS_DENIED":
    "No tienes acceso a esta biblioteca.",
  "error.reason.CATALOG_ADDITIONAL_FILE_QUEUEING_CANNOT_REPLACE_EXISTING_MEDIA":
    "Poner en cola archivos adicionales no puede reemplazar los medios existentes.",
  "error.reason.CATALOG_ADDITIONAL_FILE_QUEUEING_DOES_NOT_SUPPORT_COLLECTION_SCOPES_YET":
    "Poner en cola archivos adicionales aún no admite ámbitos de colección.",
  "error.reason.CATALOG_ADDITIONAL_FILE_QUEUEING_REQUIRES_TITLE_EPISODE_SCOPE":
    "Poner en cola archivos adicionales requiere un ámbito de título o de episodio.",
  "error.reason.CATALOG_ADDITIONAL_FILE_QUEUEING_SUPPORTS_ONLY_TITLE_SINGLE_EPISODE_SCOPES":
    "Poner en cola archivos adicionales solo admite ámbitos de título y de un solo episodio.",
  "error.reason.CATALOG_ADDITIONAL_FILE_TITLE_QUEUEING_SUPPORTS_ONLY_MOVIE_TITLES":
    "Poner en cola archivos adicionales por título solo admite títulos de película.",
  "error.reason.CATALOG_BEST_RELEASE_SEARCH_UNSUPPORTED":
    "La búsqueda del mejor lanzamiento no es compatible con ámbitos de colección.",
  "error.reason.CATALOG_BLOCKLIST_ENTRY_NOT_FOUND":
    "No se encontró la entrada de la lista de bloqueo.",
  "error.reason.CATALOG_CHANGING_TITLE_FACET_UNSUPPORTED":
    "No se puede cambiar el tipo de un título porque los títulos no pueden moverse entre bibliotecas.",
  "error.reason.CATALOG_COLLECTION_FIELD_REQUIRED":
    "Se debe proporcionar al menos un campo de la colección.",
  "error.reason.CATALOG_COLLECTION_INDEX_REQUIRED":
    "Se requiere el índice de la colección.",
  "error.reason.CATALOG_COLLECTION_NOT_FOUND": "No se encontró la colección.",
  "error.reason.CATALOG_COLLECTION_TYPE_REQUIRED":
    "Se requiere el tipo de colección.",
  "error.reason.CATALOG_COLLECTION_TYPE_UNKNOWN":
    "Tipo de colección desconocido.",
  "error.reason.CATALOG_CONFIGURED_QUALITY_PROFILE_MISSING_CATALOG":
    "Falta en el catálogo un perfil de calidad configurado.",
  "error.reason.CATALOG_DELETE_PREVIEW_CONFIRMATION_REQUIRED_BEFORE_DELETING_FILES_DISK":
    "Se requiere confirmar la vista previa de eliminación antes de eliminar archivos del disco.",
  "error.reason.CATALOG_DOWNLOAD_ALREADY_QUEUED_TITLE":
    "Ya hay una descarga en cola para este título.",
  "error.reason.CATALOG_DOWNLOAD_CLIENT_DISABLED":
    "El cliente de descarga seleccionado está desactivado.",
  "error.reason.CATALOG_DOWNLOAD_CLIENT_DOES_NOT_EXIST":
    "El cliente de descarga seleccionado no existe.",
  "error.reason.CATALOG_DOWNLOAD_CLIENT_UNAVAILABLE":
    "El cliente de descarga seleccionado no es apto.",
  "error.reason.CATALOG_EPISODE_FIELD_REQUIRED":
    "Se debe proporcionar al menos un campo del episodio.",
  "error.reason.CATALOG_EPISODE_MISSING_EPISODE_NUMBER":
    "Al episodio le falta el número de episodio.",
  "error.reason.CATALOG_EPISODE_MISSING_SEASON_NUMBER":
    "Al episodio le falta el número de temporada.",
  "error.reason.CATALOG_EPISODE_NOT_FOUND": "No se encontró el episodio.",
  "error.reason.CATALOG_EPISODE_SEARCHES_REQUIRE_SEASON":
    "Las búsquedas de episodios requieren una temporada.",
  "error.reason.CATALOG_EPISODE_TYPE_REQUIRED":
    "Se requiere el tipo de episodio.",
  "error.reason.CATALOG_EPISODE_TYPE_UNKNOWN": "Tipo de episodio desconocido.",
  "error.reason.CATALOG_EXISTING_DOWNLOAD_NO_LONGER_SAFE_REPLACE":
    "Ya no es seguro reemplazar la descarga existente.",
  "error.reason.CATALOG_ID_ALREADY_ASSIGNED_TITLE":
    "Este id externo ya está asignado a otro título.",
  "error.reason.CATALOG_INDEXER_UNKNOWN":
    "Uno de los indexadores seleccionados es desconocido.",
  "error.reason.CATALOG_INTERACTIVE_RELEASE_SEARCH_NOT_FOUND":
    "No se encontró la búsqueda interactiva de lanzamientos.",
  "error.reason.CATALOG_LIBRARY_NOT_FOUND": "No se encontró la biblioteca.",
  "error.reason.CATALOG_LISTED_BOTH_ADD_REMOVE":
    "Una etiqueta figura a la vez para añadir y para quitar; elige una opción.",
  "error.reason.CATALOG_MAGNET_LINK_NO_FILE_DOWNLOAD":
    "Este lanzamiento es un enlace magnet y no tiene ningún archivo que descargar.",
  "error.reason.CATALOG_MEDIA_FILE_DELETION_ALREADY_RUNNING":
    "Ya hay una eliminación en curso para este archivo multimedia.",
  "error.reason.CATALOG_MEDIA_FILE_NOT_FOUND":
    "No se encontró el archivo multimedia.",
  "error.reason.CATALOG_METADATA_LANGUAGE_INVALID":
    "El idioma de los metadatos debe ser eng, spa, fra, deu, ita, por, kor, zho, jpn, nld, ces o rus.",
  "error.reason.CATALOG_MINIMUM_AVAILABILITY_INVALID":
    "La disponibilidad mínima debe ser announced, in_cinemas o released.",
  "error.reason.CATALOG_MINIMUM_AVAILABILITY_ONLY_VALID_MOVIE_TITLES":
    "La disponibilidad mínima solo es válida para títulos de película.",
  "error.reason.CATALOG_MOST_RELEASES_DOWNLOADED_ONCE":
    "Se pueden descargar como máximo 50 lanzamientos a la vez.",
  "error.reason.CATALOG_MOVIE_ENTITY_NOT_FOUND":
    "No se encontró la entidad de la película.",
  "error.reason.CATALOG_MOVIE_METADATA_RESPONSE_MISSING_TITLE_NOT_FOUND":
    "SMG no devolvió metadatos para esta película.",
  "error.reason.CATALOG_MOVIE_SEARCHES_CANNOT_INCLUDE_SEASON_EPISODE":
    "Las búsquedas de películas no pueden incluir temporada ni episodio.",
  "error.reason.CATALOG_MOVIE_TITLE_DOES_NOT_CANONICAL_FOLDER_PATH":
    "El título de la película no tiene una ruta de carpeta canónica.",
  "error.reason.CATALOG_NOT_DEFINED_TAG":
    "Esta etiqueta no está definida; un administrador tiene que añadirla en Ajustes antes de que se pueda aplicar.",
  "error.reason.CATALOG_NO_QUALITY_PROFILE_NOT_CONFIGURED":
    "No hay ningún perfil de calidad configurado; elige un perfil global, de categoría, de biblioteca o de título.",
  "error.reason.CATALOG_NO_USABLE_DOWNLOAD_SOURCE":
    "Este lanzamiento no tiene ningún origen de descarga utilizable.",
  "error.reason.CATALOG_PENDING_RENAME_REFERS_MISSING_TITLE_TAG":
    "Un cambio de nombre pendiente hace referencia a una etiqueta de título que ya no existe.",
  "error.reason.CATALOG_PRIMARY_MOVIE_FILE_ONLY_SET_MOVIE_TITLES_SERIES_MOVIE_FILES_EPISODE_FILES":
    "El archivo de película principal solo se puede establecer para títulos de película, archivos de películas de series o archivos de episodios.",
  "error.reason.CATALOG_PROVIDE_EXACTLY_ONE_TITLE_ID_QUERY":
    "Proporciona exactamente uno: el id del título o la consulta.",
  "error.reason.CATALOG_RELEASE_DOWNLOAD_REQUIRED":
    "Selecciona al menos un lanzamiento para descargar.",
  "error.reason.CATALOG_RELEASE_NO_LONGER_SEARCH_NOT_FOUND":
    "Este lanzamiento ya no está en los resultados de búsqueda. Vuelve a buscar.",
  "error.reason.CATALOG_RELEASE_NO_PROTOCOL":
    "El lanzamiento no tiene protocolo.",
  "error.reason.CATALOG_RELEASE_NO_USABLE_DOWNLOAD_SOURCE":
    "El lanzamiento no tiene ningún origen de descarga utilizable.",
  "error.reason.CATALOG_RELEASE_SIZE_DOES_NOT_MATCH_SIGNED_CANDIDATE":
    "El tamaño del lanzamiento no coincide con el candidato firmado.",
  "error.reason.CATALOG_ROOTFOLDERID_MUST_REFERENCE_ROOT_TITLE_LIBRARY":
    "RootFolderId debe hacer referencia a una raíz de la biblioteca del título.",
  "error.reason.CATALOG_ROOT_REQUIRED":
    "La biblioteca del título debe tener al menos una carpeta raíz.",
  "error.reason.CATALOG_SEARCH_QUERY_REQUIRED":
    "Se requiere una consulta de búsqueda.",
  "error.reason.CATALOG_SELECTED_FILE_OUTSIDE_TITLE_S_CANONICAL_MOVIE_FOLDER":
    "El archivo seleccionado está fuera de la carpeta de película canónica del título.",
  "error.reason.CATALOG_SELECTED_RELEASE_FILES_EXCEED_64_MIB_DOWNLOAD_BUNDLE_LIMIT":
    "Los archivos de lanzamiento seleccionados superan el límite de 64 MiB del paquete de descarga.",
  "error.reason.CATALOG_SERIES_MOVIE_DOES_NOT_BELONG_TITLE":
    "La película de la serie no pertenece al título.",
  "error.reason.CATALOG_SERIES_MOVIE_LINK_NOT_FOUND":
    "No se encontró el vínculo de la película de la serie.",
  "error.reason.CATALOG_SERIES_MOVIE_NOT_FOUND":
    "No se encontró la película de la serie.",
  "error.reason.CATALOG_SERIES_MOVIE_REQUIRED":
    "Se debe proporcionar al menos una película de la serie.",
  "error.reason.CATALOG_SERIES_MOVIE_SEARCHES_CANNOT_INCLUDE_SEASON_EPISODE":
    "Las búsquedas de películas de series no pueden incluir temporada ni episodio.",
  "error.reason.CATALOG_SMG_ID_OUT_OF_RANGE":
    "El ID de SMG debe ser un número positivo.",
  "error.reason.CATALOG_SMG_NO_SERIES_NOT_FOUND":
    "SMG no tiene ninguna serie para este título.",
  "error.reason.CATALOG_SNAPSHOT_JSON_COLUMN_INVALID":
    "JSON de instantánea no válido.",
  "error.reason.CATALOG_SNAPSHOT_TITLE_MISSING_AMBIGUOUS":
    "Falta el título de la instantánea o es ambiguo.",
  "error.reason.CATALOG_SNAPSHOT_TITLE_NO_LONGER_EXISTS":
    "El título de la instantánea ya no existe.",
  "error.reason.CATALOG_TAG_ADD_REMOVE_REQUIRED":
    "Se debe proporcionar al menos una etiqueta para añadir o quitar.",
  "error.reason.CATALOG_TITLES_NO_SERIES_METADATA":
    "Los títulos de este tipo no tienen metadatos de serie.",
  "error.reason.CATALOG_TITLE_CARRY_MOST_TAGS":
    "Un título puede llevar como máximo 50 etiquetas; este cambio lo dejaría con más.",
  "error.reason.CATALOG_TITLE_FACET_UNSUPPORTED":
    "Tipo de título no compatible.",
  "error.reason.CATALOG_TITLE_FIELD_REQUIRED":
    "Se debe proporcionar al menos un campo del título.",
  "error.reason.CATALOG_TITLE_IDENTITY_REQUIRED":
    "Se requiere una identidad de título.",
  "error.reason.CATALOG_TITLE_NAME_REQUIRED":
    "Se requiere el nombre del título.",
  "error.reason.CATALOG_TITLE_REQUIRED":
    "Se debe proporcionar al menos un título.",
  "error.reason.CATALOG_TITLE_TAG_CHANGED_WHILE_RENAME_PENDING":
    "Una etiqueta de título cambió mientras su cambio de nombre estaba pendiente.",
  "error.reason.CATALOG_TOO_MANY_CONCURRENT_INTERACTIVE_SEARCHES":
    "Demasiadas búsquedas interactivas simultáneas.",
  "error.reason.CATALOG_TVDB_ID_INVALID": "El ID de TVDB debe ser un número.",
  "error.reason.CONFIGURATION_CANDIDATE_EXPECTED_STATES_REQUIRED":
    "Una transición de candidato debe indicar los estados que espera.",
  "error.reason.CONFIGURATION_LIFECYCLE_ATTEMPT_RESULT_REQUIRED":
    "La finalización de un paso de acción del ciclo de vida debe llevar un resultado de intento.",
  "error.reason.CONFIGURATION_LIFECYCLE_CANDIDATE_ALREADY_ACTIVE":
    "La regla de ciclo de vida ya tiene un candidato activo para el título.",
  "error.reason.CONFIGURATION_LIFECYCLE_CANDIDATE_PAGE_TOO_LARGE":
    "El progreso de la secuencia del ciclo de vida acepta como máximo 100 candidatos por página.",
  "error.reason.CONFIGURATION_LIFECYCLE_DISPATCH_STATE_INVALID":
    "Un envío genérico de tarea del ciclo de vida debe comenzar en estado de envío.",
  "error.reason.CONFIGURATION_LIFECYCLE_FAILED_STEP_ID_REQUIRED":
    "Al marcador de secuencia del ciclo de vida fallida le falta el id del paso fallido.",
  "error.reason.CONFIGURATION_LIFECYCLE_JOB_RUN_ID_REQUIRED":
    "Los recibos aceptados de tareas del ciclo de vida requieren un id de ejecución de tarea real.",
  "error.reason.CONFIGURATION_LIFECYCLE_MEMBERSHIP_TERMINAL":
    "La pertenencia a la secuencia del ciclo de vida es terminal hasta que se confirme una no coincidencia.",
  "error.reason.CONFIGURATION_LIFECYCLE_RECEIPT_EXPECTED_STATES_REQUIRED":
    "Una transición de recibo de tarea del ciclo de vida debe indicar los estados esperados.",
  "error.reason.CONFIGURATION_LIFECYCLE_RECEIPT_PAGE_TOO_LARGE":
    "La proyección de recibos de la secuencia del ciclo de vida acepta como máximo 700 pasos.",
  "error.reason.CONFIGURATION_LIFECYCLE_RETRY_ATTEMPT_NOT_ADVANCED":
    "Un paso de acción del ciclo de vida reintentado debe avanzar su intento.",
  "error.reason.CONFIGURATION_LIFECYCLE_RULE_HAS_HISTORY":
    "Esta regla de ciclo de vida tiene candidatos activos o historial de acciones; desactívala en su lugar.",
  "error.reason.CONFIGURATION_LIFECYCLE_SEQUENCE_IDENTITY_MISMATCH":
    "El paso de acción del ciclo de vida no coincide con la identidad de secuencia guardada.",
  "error.reason.CONFIGURATION_LIFECYCLE_STEP_ATTEMPT_INVALID":
    "La reclamación de un paso de acción del ciclo de vida debe iniciar un intento en ejecución no negativo.",
  "error.reason.CONFIGURATION_LIFECYCLE_STEP_PREFIX_MISMATCH":
    "El marcador de secuencia del ciclo de vida fallida no conserva su prefijo de pasos.",
  "error.reason.CONFIGURATION_LIFECYCLE_STEP_TARGET_INVALID":
    "La reclamación de un paso de acción del ciclo de vida tiene una identidad de destino no válida.",
  "error.reason.CONFIGURATION_LIFECYCLE_SUCCESS_EVIDENCE_INCOMPLETE":
    "Al marcador de secuencia del ciclo de vida correcta le falta evidencia completa de los pasos.",
  "error.reason.CONFIGURATION_LIFECYCLE_TERMINAL_EVIDENCE_MISMATCH":
    "El marcador terminal del ciclo de vida no coincide con la evidencia de pasos guardada.",
  "error.reason.CONFIGURATION_LIFECYCLE_TERMINAL_STATE_MISMATCH":
    "El marcador terminal de la secuencia del ciclo de vida y el estado terminal del candidato no coinciden.",
  "error.reason.CONFIGURATION_LIFECYCLE_TERMINAL_STEP_IDS_INVALID":
    "El marcador terminal de la secuencia del ciclo de vida tiene ids de paso esperados no válidos.",
  "error.reason.CONFIGURATION_PLUGIN_NOT_INSTALLED":
    "El plugin ya no está instalado.",
  "error.reason.CONFIGURATION_PLUGIN_SETTINGS_PLUGIN_REQUIRED":
    "Los ajustes del plugin requieren un plugin instalado.",
  "error.reason.CONFIGURATION_QUALITY_PROFILE_REPLACEMENT_SCOPE_REQUIRED":
    "Se requiere un ámbito para reemplazar los perfiles de calidad.",
  "error.reason.CONFIGURATION_QUALITY_PROFILE_SCOPE_REQUIRED":
    "Se requiere un ámbito para listar los perfiles de calidad.",
  "error.reason.CONFIGURATION_RULE_COPY_SOURCE_NOT_USER_RULE":
    "Los conjuntos de reglas copiados deben ser reglas de usuario normales.",
  "error.reason.CONFIGURATION_RULE_PACK_OWNERSHIP_MISMATCH":
    "El conjunto de reglas no pertenece al paquete solicitado.",
  "error.reason.CONFIGURATION_SETTING_DELETE_IDENTITY_REQUIRED":
    "Se necesitan el ámbito y la clave del ajuste para eliminar una anulación de ajuste.",
  "error.reason.CONFIGURATION_SETTING_KEY_AMBIGUOUS":
    "Esta clave de ajuste existe en más de una categoría.",
  "error.reason.CONFIGURATION_SETTING_READ_IDENTITY_REQUIRED":
    "Se necesitan el ámbito y la clave del ajuste para leer un ajuste.",
  "error.reason.CONFIGURATION_SETTING_UPDATE_IDENTITY_REQUIRED":
    "Se necesitan el ámbito y la clave del ajuste para actualizar un ajuste.",
  "error.reason.CONFIGURATION_SETTING_VALUE_EMPTY":
    "El valor del ajuste no puede estar vacío.",
  "error.reason.CONFIGURATION_SUBTITLE_PROVIDER_CONFIG_NOT_FOUND":
    "No se encontró la configuración del proveedor de subtítulos.",
  "error.reason.CONFIGURATION_SUBTITLE_PROVIDER_UPDATE_EMPTY":
    "Se debe proporcionar al menos un campo de configuración del proveedor de subtítulos.",
  "error.reason.CONFIGURATION_UNKNOWN_SETTING_KEY":
    "Clave de ajuste desconocida.",
  "error.reason.DATASTORE_BACKUP_BLOB_BASE64_INVALID":
    "La carga del blob de la copia de seguridad no es base64 válido.",
  "error.reason.DATASTORE_BACKUP_BLOB_BYTES_MISSING":
    "A la carga del blob de la copia de seguridad le faltan los bytes en base64.",
  "error.reason.DATASTORE_BACKUP_BYTEA_UNSUPPORTED":
    "La fila de la copia de seguridad contiene un valor bytea de PostgreSQL no compatible.",
  "error.reason.DATASTORE_BACKUP_FOREIGN_KEY_INVALID":
    "La base de datos restaurada no superó la validación de claves foráneas.",
  "error.reason.DATASTORE_BACKUP_INTEGER_OUT_OF_RANGE":
    "La fila de la copia de seguridad contiene un entero fuera del rango i64 de SQLite.",
  "error.reason.DATASTORE_BACKUP_NUMBER_UNSUPPORTED":
    "La fila de la copia de seguridad contiene un valor numérico no compatible.",
  "error.reason.DATASTORE_BACKUP_REQUIRED_COLUMN_MISSING":
    "A la fila de la copia de seguridad le falta una columna obligatoria.",
  "error.reason.DATASTORE_BACKUP_REQUIRED_COLUMN_NULL":
    "La fila de la copia de seguridad contiene null en una columna obligatoria.",
  "error.reason.DATASTORE_BACKUP_ROW_IMPORT_FAILED":
    "No se pudo importar la fila de la copia de seguridad para.",
  "error.reason.DATASTORE_BACKUP_ROW_INVALID":
    "Fila de copia de seguridad no válida para.",
  "error.reason.DATASTORE_BACKUP_ROW_NOT_OBJECT":
    "La fila de la copia de seguridad debe ser un objeto.",
  "error.reason.DATASTORE_BACKUP_ROW_UNREADABLE":
    "No se pudo leer la fila de la copia de seguridad.",
  "error.reason.DATASTORE_BACKUP_TABLE_MISSING":
    "Falta la carga de la tabla de la copia de seguridad para.",
  "error.reason.DATASTORE_BACKUP_TABLE_SET_MISMATCH":
    "El conjunto de tablas de la copia de seguridad no coincide con el catálogo de restauración actual.",
  "error.reason.DATASTORE_BACKUP_TIMESTAMP_BLANK":
    "La fila de la copia de seguridad contiene una marca de tiempo obligatoria en blanco.",
  "error.reason.DATASTORE_DATABASE_MIGRATION_CHECK_FAILED":
    "Falló la comprobación de migraciones de la base de datos; migraciones pendientes.",
  "error.reason.DATASTORE_DIRECTORY_RESTORE_ENGINE_UNSUPPORTED":
    "La restauración desde un directorio de copia de seguridad preparado solo es compatible con PostgreSQL.",
  "error.reason.DATASTORE_PASSWORD_FILE_EMPTY":
    "SCRYER_DB_PASSWORD_FILE no contenía ninguna contraseña.",
  "error.reason.DATASTORE_PASSWORD_FILE_UNREADABLE":
    "No se pudo leer SCRYER_DB_PASSWORD_FILE.",
  "error.reason.DATASTORE_POSTGRES_DATABASE_REQUIRED":
    "La URL del almacén de datos PostgreSQL debe incluir un nombre de base de datos.",
  "error.reason.DATASTORE_POSTGRES_HOST_REQUIRED":
    "La URL del almacén de datos PostgreSQL debe incluir un host.",
  "error.reason.DATASTORE_POSTGRES_PASSWORD_INVALID":
    "No se pudo establecer la contraseña de PostgreSQL en la URL del almacén de datos.",
  "error.reason.DATASTORE_POSTGRES_PASSWORD_REQUIRED":
    "El almacén de datos PostgreSQL requiere SCRYER_DB_PASSWORD, SCRYER_DB_PASSWORD_FILE o una contraseña en la URL.",
  "error.reason.DATASTORE_POSTGRES_SSLMODE_REQUIRED":
    "La URL del almacén de datos PostgreSQL debe incluir un sslmode explícito.",
  "error.reason.DATASTORE_POSTGRES_SSLMODE_UNSUPPORTED":
    "El modo SSL de PostgreSQL no es compatible.",
  "error.reason.DATASTORE_POSTGRES_USERNAME_INVALID":
    "No se pudo establecer el usuario de PostgreSQL en la URL del almacén de datos.",
  "error.reason.DATASTORE_POSTGRES_USERNAME_REQUIRED":
    "El almacén de datos PostgreSQL requiere SCRYER_DB_USER o un usuario en la URL.",
  "error.reason.DATASTORE_RESTORED_EVENT_INVALID":
    "No se pudo codificar la carga del evento de dominio restaurado.",
  "error.reason.DATASTORE_RESTORED_EXPLANATION_COMPACTION_FAILED":
    "No se pudo compactar la explicación de lanzamiento restaurada.",
  "error.reason.DATASTORE_RESTORED_EXPLANATION_INVALID":
    "No se pudo codificar la explicación de lanzamiento restaurada.",
  "error.reason.DATASTORE_RESTORED_EXPLANATION_NULL":
    "La explicación de lanzamiento restaurada presente está codificada como null.",
  "error.reason.DATASTORE_RESTORED_JSON_INVALID":
    "El valor restaurado contiene JSON no válido.",
  "error.reason.DATASTORE_RESTORED_REQUIRED_VALUE_NULL":
    "Un valor restaurado obligatorio es null.",
  "error.reason.DATASTORE_RESTORED_TABLE_ROW_COUNT_MISMATCH":
    "El número de filas de la tabla restaurada no coincide con la copia de seguridad.",
  "error.reason.DATASTORE_URL_INVALID": "SCRYER_DB_URL no válido.",
  "error.reason.DATASTORE_URL_SCHEME_UNSUPPORTED":
    "La URL del almacén de datos debe usar SQLite o PostgreSQL.",
  "error.reason.DISCOVERY_CONTEXT_CHANGE_TYPE_UNSUPPORTED":
    "Un tipo de cambio de contexto de descubrimiento no es compatible.",
  "error.reason.DISCOVERY_HOME_HERO_NOT_FOUND":
    "No se encontró el destacado de inicio de descubrimiento.",
  "error.reason.DISCOVERY_INCREMENTAL_RELOAD_RESOLVES_CHANGED_SUBJECTS_ABOVE_SMG_LIMIT":
    "La recarga incremental de descubrimiento resuelve más de 250 sujetos modificados, por encima del límite de SMG.",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_CHANGE_INVALID_PREVIOUS_SUBJECT_JSON":
    "Un cambio de descubrimiento pendiente tiene un JSON de sujeto anterior no válido.",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_CHANGE_INVALID_RAW_SUBJECT_JSON":
    "Un cambio de descubrimiento pendiente tiene un JSON de sujeto sin procesar no válido.",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_CHANGE_MISSING_RAW_SUBJECT_JSON":
    "A un cambio de descubrimiento pendiente le falta su JSON de sujeto sin procesar.",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_CHANGE_MISSING_SUBJECT_KEY":
    "A un cambio de descubrimiento pendiente le falta su clave de sujeto.",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_REMATCH_MISSING_PREVIOUS_SUBJECT_KEY":
    "A una nueva coincidencia de descubrimiento pendiente le falta su clave de sujeto anterior.",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_REMOVAL_MISSING_SUBJECT_KEY":
    "A una eliminación de descubrimiento pendiente le falta su clave de sujeto.",
  "error.reason.DOWNLOAD_CLIENT_CONFIG_JSON_INVALID":
    "JSON de configuración del cliente de descarga no válido.",
  "error.reason.DOWNLOAD_PATH_MAPPING_DOWNLOAD_CLIENT_CONFIG_JSON_INVALID":
    "JSON de configuración del cliente de descarga no válido.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_INVALID":
    "Los mapeos de rutas remotas guardados no son válidos.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_DUPLICATES_EXISTING_REMOTE_PATH_ROOT":
    "Una línea de asignación de rutas remotas repite una ruta remota que ya está asignada.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_INVALID":
    "Cada línea de asignación de rutas remotas debe usar el formato REMOTE => LOCAL.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_LOCAL_PATH_INVALID":
    "La ruta local de una asignación de rutas remotas debe ser absoluta.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_REMOTE_PATH_CANNOT_END_WHITESPACE":
    "La ruta remota de una asignación de rutas remotas no puede terminar con espacios en blanco.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_REMOTE_PATH_CANNOT_START_WHITESPACE":
    "La ruta remota de una asignación de rutas remotas no puede empezar con espacios en blanco.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_REQUIRES_LOCAL_PATH":
    "A una línea de asignación de rutas remotas le falta su ruta local.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_REQUIRES_REMOTE_PATH":
    "A una línea de asignación de rutas remotas le falta su ruta remota.",
  "error.reason.EVENTS_ACTIVE_PLUGIN_INSTALL_PROGRESS_NOT_FOUND":
    "No hay ninguna instalación en curso de este plugin.",
  "error.reason.EVENTS_EPISODE_NOT_FOUND": "No se encontró el episodio.",
  "error.reason.EVENTS_LIBRARY_ACCESS_DENIED":
    "No tienes acceso a esta biblioteca.",
  "error.reason.EXTERNAL_ACCOUNT_IDENTITY_MISMATCH":
    "La cuenta externa ya está vinculada a otra identidad del proveedor.",
  "error.reason.EXTERNAL_ACCOUNT_LINKED_ELSEWHERE":
    "Esta cuenta ya está vinculada a otro usuario.",
  "error.reason.EXTERNAL_IMPORT_API_VERSION_EXPECTED_ONE_UNSUPPORTED":
    "La versión de la API de la aplicación externa no es compatible.",
  "error.reason.EXTERNAL_IMPORT_COULD_NOT_DETERMINE_VERSION":
    "No se pudo determinar la versión de la aplicación externa.",
  "error.reason.EXTERNAL_IMPORT_DID_NOT_REPORT_API_VERSION":
    "La aplicación externa no indicó ninguna versión de API.",
  "error.reason.EXTERNAL_IMPORT_INVALID_HOST":
    "La URL de origen tiene un host no válido.",
  "error.reason.EXTERNAL_IMPORT_SESSION_GONE":
    "La sesión de importación ya no existe. Vuelve a conectarte.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_APPLICATION_MISMATCH":
    "La URL de origen pertenece a otra aplicación.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_URL_INVALID":
    "La URL de origen no es válida.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_URL_QUERY_OR_FRAGMENT":
    "La URL de origen no debe incluir una cadena de consulta ni un fragmento.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_UNREACHABLE":
    "No se pudo contactar con la aplicación de origen. Comprueba la URL y que esté en ejecución.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_UNAUTHORIZED":
    "La aplicación de origen rechazó la clave de API.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_RATE_LIMITED":
    "Demasiadas solicitudes a la aplicación de origen. Inténtalo de nuevo en breve.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_ENDPOINT_MISSING":
    "La aplicación de origen no ofrece la API esperada. Comprueba la URL y su ruta base.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_UNEXPECTED_RESPONSE":
    "La aplicación de origen devolvió una respuesta que Scryer no pudo leer.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_RESPONSE_TOO_LARGE":
    "La aplicación de origen devolvió más datos de los que Scryer acepta.",
  "error.reason.RULE_IMPORT_INVALID_REQUEST":
    "Esta solicitud de importación de reglas no es válida.",
  "error.reason.RULE_IMPORT_REQUEST_CHANGED":
    "Esta importación ya se inició con otro origen. Inicia una importación nueva.",
  "error.reason.RULE_IMPORT_NOT_OWNED":
    "Esta importación de reglas no existe o pertenece a otro usuario.",
  "error.reason.RULE_IMPORT_QUEUE_FULL":
    "Hay demasiadas importaciones de reglas en curso. Espera a que termine una.",
  "error.reason.RULE_IMPORT_API_KEY_REQUIRED":
    "Se requiere una clave de API para este origen.",
  "error.reason.RULE_IMPORT_TRANSLATOR_UNAVAILABLE":
    "Scryer aún no puede convertir reglas de este origen.",
  "error.reason.RULE_IMPORT_FETCH_FAILED":
    "No se pudieron leer las reglas de la aplicación de origen.",
  "error.reason.RULE_IMPORT_TOO_MANY_ITEMS":
    "El origen tiene más reglas de las que acepta una importación.",
  "error.reason.RULE_IMPORT_INTERRUPTED":
    "La importación de reglas se interrumpió antes de terminar.",
  "error.reason.RULE_IMPORT_ALREADY_EXISTS":
    "Ya existe una regla con este nombre, así que se omitió.",
  "error.reason.RULE_IMPORT_ITEM_FAILED": "No se pudo importar esta regla.",
  "error.reason.RULE_IMPORT_PROFILES_UNAVAILABLE":
    "No se pudieron leer algunos perfiles de calidad del origen.",
  "error.reason.RULE_IMPORT_TOO_MANY_PROFILE_SOURCES":
    "El origen hace referencia a más aplicaciones conectadas de las que lee una importación.",
  "error.reason.RULE_IMPORT_FORMAT_UNTRANSLATABLE":
    "Este formato personalizado usa condiciones que Scryer no puede convertir, así que no se guardó ninguna regla.",
  "error.reason.RULE_IMPORT_FORMAT_UNREADABLE":
    "No se pudo leer este formato personalizado, así que no se guardó ninguna regla.",
  "error.reason.RULE_IMPORT_PROFILE_SCORES_UNMATCHED":
    "Los perfiles de calidad puntúan este formato de forma distinta y Scryer no puede asociar algunos de ellos a un único perfil de calidad de Scryer. La regla puntúa 0 hasta que la revises.",
  "error.reason.RULE_IMPORT_PLAN_FAILED":
    "Scryer no pudo preparar la importación a partir de sus propios ajustes. No se guardó ninguna regla.",
  "error.reason.RULE_IMPORT_PROFILE_SCORES_APPLIED":
    "La puntuación sigue al perfil de calidad de Scryer con el mismo nombre.",
  "error.reason.RULE_IMPORT_FORMAT_UNSCORED":
    "Todos los perfiles de calidad puntúan este formato con 0, así que la regla puntúa 0.",
  "error.reason.RULE_IMPORT_GROUP_UNTRANSLATABLE":
    "No se pudo traducir este grupo de reglas, así que se guardó como regla inicial para terminarla a mano.",
  "error.reason.MAINTAINERR_IMPORT_JSON_TOO_LARGE":
    "Maintainerr devolvió más datos de los que lee una importación.",
  "error.reason.MAINTAINERR_IMPORT_GROUPS_JSON_INVALID":
    "No se pudieron leer los grupos de reglas de Maintainerr.",
  "error.reason.MAINTAINERR_IMPORT_CONSTANTS_JSON_INVALID":
    "No se pudo leer el catálogo de reglas de Maintainerr.",
  "error.reason.MAINTAINERR_IMPORT_GROUPS_TOO_MANY":
    "Maintainerr contiene más grupos de reglas de los que acepta una importación.",
  "error.reason.MAINTAINERR_IMPORT_PROFILES_JSON_INVALID":
    "No se pudieron leer los perfiles de calidad de Sonarr o Radarr que devolvió Maintainerr.",
  "error.reason.EXTERNAL_IMPORT_VERSION_EXPECTED_MAJOR_NEWER_UNSUPPORTED":
    "Esta versión de la aplicación externa no es compatible; se requiere una versión principal más reciente.",
  "error.reason.FOLDER_OWNERSHIP_CANNOT_CLAIM_LIBRARY_ROOT_TITLE_FOLDER":
    "No se puede reclamar una raíz de biblioteca como carpeta de título.",
  "error.reason.FOLDER_OWNERSHIP_CANNOT_COMPARE_FOLDER_FOLDER_OWNED_TITLE":
    "No se puede comparar la carpeta con una carpeta que pertenece a otro título.",
  "error.reason.FOLDER_OWNERSHIP_CANNOT_INSPECT_FOLDER_OWNED_ANOTHER_TITLE":
    "No se puede inspeccionar una carpeta que pertenece a otro título.",
  "error.reason.FOLDER_OWNERSHIP_CANNOT_INSPECT_TITLE_FOLDER":
    "No se puede inspeccionar la carpeta del título.",
  "error.reason.FOLDER_OWNERSHIP_CANNOT_RESOLVE_TITLE_FOLDER":
    "No se puede resolver la carpeta del título.",
  "error.reason.FOLDER_OWNERSHIP_FOLDER_ALREADY_OWNED_TITLE":
    "La carpeta ya pertenece a otro título.",
  "error.reason.FOLDER_OWNERSHIP_FOLDER_NOT_TITLE_BOUNDARY":
    "La carpeta registrada del título es una raíz de biblioteca, no una carpeta de título; corrige primero la carpeta del título.",
  "error.reason.FOLDER_OWNERSHIP_FOLDER_OVERLAPS_FOLDER_OWNED_TITLE":
    "La carpeta se solapa con una carpeta que pertenece a otro título.",
  "error.reason.FOLDER_OWNERSHIP_PATH_OUTSIDE_LIBRARY_ROOT":
    "No se puede reclamar una carpeta de título fuera de las raíces de su biblioteca.",
  "error.reason.FOLDER_OWNERSHIP_RECYCLE_RESTORE_DESTINATION_OVERLAPS_ANOTHER_TITLE_S_OWNED_FOLDER":
    "El destino de restauración desde la papelera se solapa con la carpeta de otro título; se conservaron los archivos reciclados.",
  "error.reason.FOLDER_OWNERSHIP_RECYCLE_RESTORE_PATH_OUTSIDE_TITLE_S_CURRENT_OWNED_FOLDER":
    "La ruta de restauración desde la papelera está fuera de la carpeta actual del título; resuelve el cambio de carpeta antes de restaurar.",
  "error.reason.FOLDER_OWNERSHIP_TITLE_ALREADY_OWNS_ANOTHER_FOLDER":
    "Este título ya es propietario de otra carpeta.",
  "error.reason.FOLDER_OWNERSHIP_TITLE_FOLDER_CHANGED":
    "La carpeta del título cambió mientras se guardaba esto. Recarga e inténtalo de nuevo.",
  "error.reason.FOLDER_OWNERSHIP_TITLE_FOLDER_INVALID":
    "La carpeta del título debe ser una ruta absoluta sin recorrido a la carpeta superior.",
  "error.reason.FOLDER_OWNERSHIP_TITLE_FOLDER_NO_EXISTING_ANCESTOR":
    "Falta la unidad o el volumen de la carpeta del título.",
  "error.missingDriveNamed":
    "No se puede llegar a la carpeta del título {{titleFolder}}: falta la unidad o el volumen {{missingDrive}}.",
  "error.weaverVersionUnsupportedNamed":
    "Los torrents necesitan Weaver {{requiredVersion}} o posterior; este Weaver indica la versión {{reportedVersion}}.",
  "error.unprovenLinkLeftBehindNamed":
    "No se pudo comprobar que un enlace creado en el destino fuera el origen ni se pudo quitar, así que sigue en {{leftBehindPath}}. Se conservó el origen; revisa esa ruta antes de volver a intentarlo.",
  "error.reason.FOLDER_OWNERSHIP_TITLE_FOLDER_PATH_REQUIRED":
    "Se requiere la ruta de la carpeta del título.",
  "error.reason.FS_SAFETY_CONFIGURED_MEDIA_ROOT_EMPTY":
    "Una raíz de medios configurada está vacía.",
  "error.reason.FS_SAFETY_CONFIGURED_MEDIA_ROOT_NOT_DIRECTORY":
    "Una raíz de medios configurada no es un directorio.",
  "error.reason.FS_SAFETY_CONFIGURED_MEDIA_ROOT_SYMLINK":
    "Una raíz de medios configurada es un enlace simbólico.",
  "error.reason.FS_SAFETY_CONFIGURED_MEDIA_ROOT_UNAVAILABLE":
    "Una raíz de medios configurada no está disponible.",
  "error.reason.FS_SAFETY_CONFIGURED_MEDIA_ROOT_UNREADABLE":
    "No se puede leer una raíz de medios configurada.",
  "error.reason.HTTP_API_EXPLORER_DISABLED":
    "El explorador de API está desactivado.",
  "error.reason.HTTP_API_EXPLORER_MODE_DUPLICATE":
    "Modo de acceso del explorador de API duplicado.",
  "error.reason.HTTP_API_EXPLORER_MODE_INVALID":
    "Modo de acceso del explorador de API no válido.",
  "error.reason.HTTP_API_EXPLORER_SESSION_CHANGED":
    "La sesión del explorador de API cambió.",
  "error.reason.HTTP_API_EXPLORER_WEB_SESSION_REQUIRED":
    "El explorador de API requiere una sesión web.",
  "error.reason.HTTP_AUTHORIZATION_HEADER_INVALID":
    "Encabezado de autorización no válido.",
  "error.reason.HTTP_BACKUP_BUNDLE_NOT_FOUND":
    "No se encontró el paquete de copia de seguridad.",
  "error.reason.HTTP_BACKUP_DOWNLOAD_AUTHORIZATION_INVALID":
    "La autorización de descarga de la copia de seguridad no es válida.",
  "error.reason.HTTP_BACKUP_DOWNLOAD_AUTHORIZATION_REQUIRED":
    "Se requiere autorización para descargar la copia de seguridad.",
  "error.reason.HTTP_BACKUP_FILENAME_INVALID":
    "Nombre de archivo de copia de seguridad no válido.",
  "error.reason.HTTP_BACKUP_METADATA_NOT_FOUND":
    "No se encontraron los metadatos de la copia de seguridad.",
  "error.reason.HTTP_BACKUP_TICKET_QUERY_FORBIDDEN":
    "No se acepta el ticket de descarga de la copia de seguridad en la consulta.",
  "error.reason.HTTP_RELEASE_DOWNLOAD_REQUEST_INVALID":
    "Solicitud de descarga de lanzamiento no válida.",
  "error.reason.IDENTITY_ADMINISTRATOR_BOOTSTRAP_SEED_STALE":
    "La semilla del administrador predeterminado cambió durante el arranque.",
  "error.reason.IDENTITY_API_KEY_NOT_ENVIRONMENT_MANAGED":
    "Una clave de API con este ID de búsqueda no está gestionada por el entorno.",
  "error.reason.IDENTITY_AUTHENTICATION_SESSION_INVALIDATED":
    "Se invalidó la sesión de autenticación.",
  "error.reason.IDENTITY_EMBY_ACCOUNT_DISABLED":
    "La cuenta de Emby está desactivada.",
  "error.reason.IDENTITY_EMBY_API_KEY_LIST_ACCESS_DENIED":
    "El administrador de Emby no puede listar las claves de API.",
  "error.reason.IDENTITY_EMBY_AVATAR_ID_INVALID":
    "Identificador de avatar de Emby no válido.",
  "error.reason.IDENTITY_EMBY_BASE_URL_INVALID":
    "La URL base de Emby no es válida.",
  "error.reason.IDENTITY_EMBY_BASE_URL_PATH_FORBIDDEN":
    "La URL base de Emby no puede contener segmentos de ruta.",
  "error.reason.IDENTITY_EMBY_BASE_URL_UNSAFE":
    "La URL base de Emby debe ser una URL HTTP(S) absoluta sin credenciales, consulta ni fragmento.",
  "error.reason.IDENTITY_EMBY_CONNECT_CREDENTIALS_INVALID":
    "Credenciales de Emby Connect no válidas.",
  "error.reason.IDENTITY_EMBY_CONNECT_SERVER_ACCESS_DENIED":
    "La cuenta de Emby Connect no puede acceder al servidor configurado.",
  "error.reason.IDENTITY_EMBY_CONNECT_SIGN_IN_FAILED":
    "Falló el inicio de sesión en Emby Connect.",
  "error.reason.IDENTITY_EMBY_CREDENTIALS_INVALID":
    "Credenciales de Emby no válidas.",
  "error.reason.IDENTITY_EMBY_CREDENTIAL_INVALID":
    "La credencial de Emby no es válida.",
  "error.reason.IDENTITY_EMBY_ENDPOINT_URL_INVALID":
    "La URL del endpoint de Emby no es válida.",
  "error.reason.IDENTITY_EMBY_LOCAL_ADMINISTRATOR_REQUIRED":
    "La cuenta de Emby debe ser un administrador local.",
  "error.reason.IDENTITY_EMBY_SERVER_IDENTITY_MISMATCH":
    "La identidad del servidor Emby no coincide con la conexión guardada.",
  "error.reason.IDENTITY_EMBY_SERVER_NOT_RECOGNIZED":
    "La URL proporcionada no es un servidor Emby.",
  "error.reason.IDENTITY_EMBY_USER_LIST_ACCESS_DENIED":
    "La clave de API de Emby no es válida o no puede listar usuarios.",
  "error.reason.IDENTITY_EMBY_USER_VERIFICATION_FAILED":
    "Falló la verificación del usuario de Emby.",
  "error.reason.IDENTITY_EXTERNAL_ACCOUNT_IDENTITY_REQUIRED":
    "La identidad de la cuenta externa debe estar presente al reclamarla.",
  "error.reason.IDENTITY_EXTERNAL_ACCOUNT_NOT_FOUND":
    "No se encontró la cuenta externa.",
  "error.reason.IDENTITY_JELLYFIN_ADMINISTRATOR_REQUIRED":
    "La cuenta de Jellyfin debe ser de administrador para crear una clave de API de Scryer.",
  "error.reason.IDENTITY_JELLYFIN_ADMIN_CREDENTIALS_INVALID":
    "Credenciales de administrador de Jellyfin no válidas.",
  "error.reason.IDENTITY_JELLYFIN_API_KEY_LIST_ACCESS_DENIED":
    "El token de administrador de Jellyfin no puede listar las claves de API.",
  "error.reason.IDENTITY_JELLYFIN_API_KEY_UNAVAILABLE":
    "La clave de API de Jellyfin no está disponible.",
  "error.reason.IDENTITY_JELLYFIN_API_KEY_URL_INVALID":
    "La URL de la clave de API de Jellyfin no es válida.",
  "error.reason.IDENTITY_JELLYFIN_API_KEY_USER_LIST_ACCESS_DENIED":
    "La clave de API de Jellyfin no es válida o no tiene acceso a la lista de usuarios.",
  "error.reason.IDENTITY_JELLYFIN_AUTHENTICATION_URL_INVALID":
    "La URL de autenticación de Jellyfin no es válida.",
  "error.reason.IDENTITY_JELLYFIN_BASE_URL_INVALID":
    "La URL base de Jellyfin no es válida.",
  "error.reason.IDENTITY_JELLYFIN_BASE_URL_QUERY_FRAGMENT_FORBIDDEN":
    "La URL base de la conexión de Jellyfin no debe incluir una consulta ni un fragmento.",
  "error.reason.IDENTITY_JELLYFIN_CREDENTIALS_INVALID":
    "Credenciales de Jellyfin no válidas.",
  "error.reason.IDENTITY_JELLYFIN_SERVER_NOT_RECOGNIZED":
    "La URL proporcionada no se identificó como un servidor Jellyfin.",
  "error.reason.IDENTITY_JELLYFIN_SYSTEM_INFO_URL_INVALID":
    "La URL de información del sistema de Jellyfin no es válida.",
  "error.reason.IDENTITY_JELLYFIN_USERS_URL_INVALID":
    "La URL de usuarios de Jellyfin no es válida.",
  "error.reason.IDENTITY_JELLYFIN_USER_ID_INVALID":
    "El ID de usuario de Jellyfin no es válido.",
  "error.reason.IDENTITY_JELLYFIN_USER_LIST_ACCESS_DENIED":
    "La clave de API de Jellyfin no es válida o no puede listar usuarios.",
  "error.reason.IDENTITY_JELLYFIN_USER_URL_INVALID":
    "La URL de usuario de Jellyfin no es válida.",
  "error.reason.IDENTITY_JELLYFIN_USER_VERIFICATION_FAILED":
    "Falló la verificación del usuario de Jellyfin.",
  "error.reason.IDENTITY_LAST_SIGN_IN_METHOD_REQUIRED":
    "No se puede quitar el último método de inicio de sesión disponible.",
  "error.reason.IDENTITY_LOGIN_VERIFICATION_CHALLENGE_NOT_FOUND":
    "No se encontró el desafío de verificación de inicio de sesión.",
  "error.reason.IDENTITY_MEDIA_SERVER_BASE_URL_INVALID":
    "La URL base del servidor multimedia no es válida.",
  "error.reason.IDENTITY_MEDIA_SERVER_REFRESH_API_KEY_REQUIRED":
    "La actualización del servidor multimedia requiere una clave de API.",
  "error.reason.IDENTITY_MEDIA_SERVER_SCAN_API_KEY_REQUIRED":
    "El escaneo del catálogo del servidor multimedia requiere una clave de API.",
  "error.reason.IDENTITY_MEDIA_SERVER_SIGNAL_USER_ID_REQUIRED":
    "Leer una señal del servidor multimedia requiere un id de usuario del proveedor.",
  "error.reason.IDENTITY_OAUTH_CLIENT_DISABLED_UNAVAILABLE":
    "El cliente OAuth está desactivado o no está disponible.",
  "error.reason.IDENTITY_OAUTH_GRANT_NOT_FOUND":
    "No se encontró la concesión OAuth.",
  "error.reason.IDENTITY_PASSKEY_DELETION_SESSION_STALE":
    "La sesión de eliminación de la llave de acceso ya no es la actual.",
  "error.reason.IDENTITY_PASSKEY_ENROLLMENT_SESSION_STALE":
    "La sesión de registro de la llave de acceso ya no es la actual.",
  "error.reason.IDENTITY_PASSWORD_CHANGE_NOT_REQUIRED":
    "Ya no es necesario cambiar la contraseña.",
  "error.reason.IDENTITY_PLEX_AUTH_TOKEN_INVALID":
    "Token de autenticación de Plex no válido.",
  "error.reason.IDENTITY_PLEX_AUTH_TOKEN_REQUIRED":
    "Se requiere el token de autenticación de Plex.",
  "error.reason.IDENTITY_PLEX_REFRESH_SERVER_REQUIRED":
    "La actualización de Plex requiere un servidor seleccionado.",
  "error.reason.IDENTITY_PLEX_SCAN_SERVER_REQUIRED":
    "El escaneo del catálogo de Plex requiere un servidor seleccionado.",
  "error.reason.IDENTITY_PLEX_SERVER_ACCESS_DENIED":
    "La cuenta de Plex no tiene acceso al servidor configurado.",
  "error.reason.IDENTITY_PLEX_USER_LIST_ACCESS_DENIED":
    "El token de Plex no es válido o no puede listar usuarios.",
  "error.reason.IDENTITY_RECOVERY_CODE_SESSION_STALE":
    "La sesión de reemplazo de códigos de recuperación ya no es la actual.",
  "error.reason.IDENTITY_TOTP_CHALLENGE_NOT_FOUND":
    "No se encontró el desafío TOTP.",
  "error.reason.IDENTITY_TOTP_CREDENTIAL_NOT_FOUND":
    "No se encontró la credencial TOTP.",
  "error.reason.IDENTITY_TOTP_DISABLEMENT_SESSION_STALE":
    "La sesión de desactivación de TOTP ya no es la actual.",
  "error.reason.IDENTITY_TOTP_ENROLLMENT_SESSION_STALE":
    "La sesión de registro de TOTP ya no es la actual.",
  "error.reason.IDENTITY_USER_NOT_FOUND": "No se encontró el usuario.",
  "error.reason.IDENTITY_USER_UI_SETTINGS_NOT_FOUND":
    "No se encontraron los ajustes de interfaz del usuario.",
  "error.reason.IDENTITY_WEBAUTHN_CHALLENGE_NOT_FOUND":
    "No se encontró el desafío WebAuthn.",
  "error.reason.IDENTITY_WEBAUTHN_CREDENTIAL_NOT_FOUND":
    "No se encontró la credencial WebAuthn.",
  "error.reason.IMPORT_ACTIVE_IMPORT_STREAM_NOT_FOUND":
    "No se encontró el flujo de importación activo.",
  "error.reason.IMPORT_ARCHIVE_DISCOVERY_DIRECTORY_DEPTH_LIMIT_EXCEEDED":
    "Se superó el límite de directorios o de profundidad al explorar archivos comprimidos.",
  "error.reason.IMPORT_ARCHIVE_DISCOVERY_ENTRY_LIMIT_EXCEEDED":
    "Se superó el límite de entradas al explorar archivos comprimidos.",
  "error.reason.IMPORT_ARCHIVE_ENTRY_ESCAPES_EXTRACTION_DIRECTORY":
    "Una entrada del archivo comprimido sale del directorio de extracción.",
  "error.reason.ARCHIVE_EXTRACTION_IN_PROGRESS":
    "Se están extrayendo los archivos comprimidos de la descarga; la importación los espera.",
  "error.reason.ARCHIVE_EXTRACTION_WORKSPACE_OCCUPIED":
    "La carpeta de extracción de la descarga contiene algo que Scryer no creó para ella; se deja como está. Vacíala y luego reintenta la importación.",
  "error.reason.ARCHIVE_EXTRACTION_WAITING":
    "Una extracción anterior de los archivos comprimidos de la descarga falló; aún no toca el siguiente intento.",
  "error.reason.ARCHIVE_EXTRACTION_FAILED":
    "No se pudieron extraer los archivos comprimidos de la descarga; la importación lo volverá a intentar más tarde.",
  "error.reason.ARCHIVE_EXTRACTION_TIMED_OUT":
    "Extraer los archivos comprimidos de la descarga tardó demasiado; la importación lo volverá a intentar más tarde.",
  "error.reason.ARCHIVE_EXTRACTION_BLOCKED":
    "No se pudieron extraer los archivos comprimidos de la descarga en ningún intento; reintenta la importación para volver a probar.",
  "error.reason.ARCHIVE_EXTRACTION_HELD":
    "La extracción de los archivos comprimidos de la descarga se bloqueó antes; reintenta la importación para volver a probar.",
  "error.reason.BLOCKLIST_IMPORT_NOT_AN_UPGRADE":
    "Se descargó, pero el archivo no era mejor que el que ya está en la biblioteca. Se bloqueó en todos los indexadores para que no se vuelva a descargar.",
  "error.reason.IMPORT_ARCHIVE_EXTRACTION_REQUIRES_RESOLVED_IMPORT_DESTINATION_BEFORE_STAGING_OUTPUT":
    "La extracción del archivo comprimido requiere un destino de importación resuelto antes de preparar la salida.",
  "error.reason.IMPORT_ARCHIVE_HOLDS_ARCHIVES_NESTED_MORE_LEVELS_DEEP":
    "El archivo comprimido contiene archivos comprimidos anidados a más de 2 niveles de profundidad.",
  "error.reason.IMPORT_ARCHIVE_HOLDS_MORE_NESTED_ARCHIVES":
    "El archivo comprimido contiene más de 16 archivos comprimidos anidados.",
  "error.reason.IMPORT_ARCHIVE_MATCHED_TITLE_BUT_EXTRACTED_WORKSPACE_COULD_NOT_MOVED_WITHOUT_COPYING":
    "El archivo comprimido coincidió con un título, pero sus archivos extraídos no se pudieron mover al destino del título sin copiarlos.",
  "error.reason.IMPORT_ARCHIVE_OUTPUT_DIRECTORY_NOT_INSIDE_STAGING_WORKSPACE":
    "El directorio de salida del archivo comprimido no está dentro del espacio de preparación.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_DOES_NOT_SUPPORT_EXTRACTION":
    "El plugin de archivos comprimidos no admite la extracción de este formato.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_MANIFEST_OUTPUT_NOT_REGULAR_FILE":
    "La salida del manifiesto del plugin de archivos comprimidos no es un archivo normal.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_MANIFEST_SIZE_MISMATCH":
    "El manifiesto del plugin de archivos comprimidos indica un tamaño distinto para un archivo extraído.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_CONTAINS_SYMLINK":
    "La salida del plugin de archivos comprimidos contiene un enlace simbólico.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_CONTAINS_TOO_MANY_DIRECTORIES":
    "La salida del plugin de archivos comprimidos contiene demasiados directorios.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_CONTAINS_TOO_MANY_ENTRIES":
    "La salida del plugin de archivos comprimidos contiene demasiadas entradas.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_CONTAINS_TOO_MANY_FILES":
    "La salida del plugin de archivos comprimidos contiene demasiados archivos.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_EXCEEDS_BYTES":
    "La salida del plugin de archivos comprimidos supera el límite de 2 TiB.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_NOT_REGULAR_FILE":
    "La salida del plugin de archivos comprimidos no es un archivo normal.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_TOO_LARGE":
    "La salida del plugin de archivos comprimidos es demasiado grande.",
  "error.reason.IMPORT_ARCHIVE_REEXTRACTION_FAILED":
    "El archivo comprimido coincidió con un título, pero no se pudo volver a extraer en el destino del título.",
  "error.reason.IMPORT_ARCHIVE_SOURCE_LIES_INSIDE_OWN_EXTRACTION_OUTPUT":
    "El origen del archivo comprimido está dentro de su propia salida de extracción.",
  "error.reason.IMPORT_ARCHIVE_SOURCE_METADATA_ESCAPES_SOURCE_DIRECTORY":
    "Los metadatos del origen del archivo comprimido salen de su directorio de origen.",
  "error.reason.IMPORT_ARCHIVE_SOURCE_METADATA_EXCEEDS_ENTRY_LIMIT":
    "Los metadatos del origen del archivo comprimido superan el límite de entradas.",
  "error.reason.IMPORT_ARCHIVE_SOURCE_METADATA_MUST_IDENTIFY_REGULAR_FILE":
    "Los metadatos del origen del archivo comprimido deben identificar un archivo normal.",
  "error.reason.IMPORT_ARCHIVE_SOURCE_NOT_REGULAR_DIRECTORY":
    "El origen del archivo comprimido no es un directorio normal.",
  "error.reason.IMPORT_ARCHIVE_SOURCE_SYMLINK_FORBIDDEN":
    "El origen del archivo comprimido no debe ser un enlace simbólico.",
  "error.reason.IMPORT_ARCHIVE_STAGING_OUTPUT_DIRECTORY_NOT_EMPTY":
    "El directorio de salida de preparación del archivo comprimido no está vacío.",
  "error.reason.IMPORT_ARR_SOURCE_WARMUP_RESULT_NOT_FOUND":
    "Los resultados de la comprobación de importación de Sonarr o Radarr ya no están disponibles. Vuelve a iniciar la comprobación.",
  "error.reason.IMPORT_CHANGED_WHILE_RETRY_REQUESTED":
    "La importación cambió mientras se solicitaba el reintento; actualiza su historial.",
  "error.reason.IMPORT_CLEANUP_ATTRIBUTION_MISSING":
    "La limpieza registrada no tiene una atribución de enrutamiento válida.",
  "error.reason.IMPORT_CLEANUP_LOCATOR_REUSED_IDENTITY_AMBIGUOUS":
    "El localizador de limpieza está reutilizado o la identidad es ambigua.",
  "error.reason.IMPORT_CLEANUP_STATE_INVALID":
    "El estado de limpieza registrado no es válido.",
  "error.reason.IMPORT_CLEANUP_TARGET_IS_OUTPUT_ROOT":
    "Se rechaza eliminar la raíz de salida del cliente de descarga.",
  "error.reason.IMPORT_CLEANUP_TARGET_OVERLAPS_LIBRARY_ROOT":
    "Se rechaza eliminar el contenido del cliente de descarga porque se solapa con una raíz de biblioteca configurada.",
  "error.reason.IMPORT_CLIENT_DOES_NOT_REPORT_COMPLETED_DOWNLOAD":
    "El cliente no indica una descarga completada; el reintento de importación no puede reiniciar una descarga fallida o activa.",
  "error.reason.IMPORT_CLIENT_JOB_ID_NOW_BELONGS_DIFFERENT_DOWNLOAD":
    "El ID de tarea del cliente pertenece ahora a otra descarga; usa la importación manual para los archivos conservados.",
  "error.reason.IMPORT_CLIENT_REPORTED_SUBTITLE_NOT_REGULAR_FILE":
    "El subtítulo indicado por el cliente no es un archivo normal.",
  "error.reason.IMPORT_CLIENT_REPORTED_SUBTITLE_REPARSE_POINT":
    "El subtítulo indicado por el cliente es un punto de reanálisis.",
  "error.reason.IMPORT_CLIENT_RETURNED_DIFFERENT_DOWNLOAD_IDENTITY":
    "El cliente devolvió otra identidad de descarga; actualiza y reintenta.",
  "error.reason.IMPORT_COMPLETED_DOWNLOAD_NOT_OBSERVED_YET":
    "Aún no se ha observado la descarga completada; vuelve a liberarla cuando se haya observado.",
  "error.reason.IMPORT_COMPLETED_SOURCE_NO_TRUSTWORTHY_DOWNLOAD_IDENTITY":
    "El origen completado no tiene una identidad de descarga fiable; usa la importación manual.",
  "error.reason.IMPORT_COPY_KEPT_SOURCE_GONE":
    "La copia se conservó en su destino porque el origen ya no contiene el archivo.",
  "error.reason.IMPORT_DESTINATION_ALIAS_UNKNOWN":
    "No se pudo saber si el destino existente es el propio archivo de origen. No se eliminó nada. Si se muestra una ruta conservada, el origen está allí en lugar de con su propio nombre.",
  "error.reason.IMPORT_DESTINATION_IS_SOURCE":
    "El destino existente es el propio archivo de origen, así que eliminar el origen eliminaría la única copia. No se eliminó nada.",
  "error.reason.IMPORT_DESTINATION_OCCUPIED":
    "Ya hay en el destino un archivo que esta importación no colocó. No se reemplazó nada allí.",
  "error.reason.IMPORT_DISC_IMPORT_TARGETS_INVALID":
    "Los destinos de la importación del disco deben coincidir exactamente con sus asignaciones explícitas de episodios.",
  "error.reason.IMPORT_DISC_SELECTION_CANNOT_INCLUDE_SEPARATE_EPISODE_SERIES_MOVIE_TARGET":
    "La selección del disco no puede incluir un destino de episodio o de película de serie aparte.",
  "error.reason.IMPORT_DISC_SELECTION_MAPPING_LIMIT_EXCEEDED_INVALID":
    "Selección de disco no válida o límite de asignaciones superado.",
  "error.reason.IMPORT_DISC_TITLES_REQUIRE_DISTINCT_EXPLICIT_SINGLE_EPISODE_MAPPINGS":
    "Los títulos del disco requieren asignaciones explícitas y distintas a un solo episodio.",
  "error.reason.IMPORT_DISK_FULL":
    "No hay suficiente espacio en disco para importar el archivo.",
  "error.reason.IMPORT_DOWNLOAD_ALREADY_BEING_IMPORTED":
    "Esta descarga ya se está importando.",
  "error.reason.IMPORT_DOWNLOAD_ALREADY_SETTLED":
    "La descarga ya está resuelta; actualiza su historial.",
  "error.reason.IMPORT_DOWNLOAD_AWAITING_IMPORT_RETRY_RECONCILIATION":
    "Esta descarga está esperando la conciliación del reintento de importación.",
  "error.reason.IMPORT_DOWNLOAD_BUSY_IMPORT_CHANGED":
    "La descarga está ocupada o la importación cambió; actualiza y reintenta.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_COMPLETED_DOWNLOAD_NOT_FOUND":
    "La descarga completada del cliente de descarga no está disponible para limpiar su contenido.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_CONFIGURATION_NO_LONGER_MATCHES_SOURCE":
    "La configuración del cliente de descarga ya no coincide con este origen; usa la importación manual.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_NOT_FOUND":
    "No se encontró el cliente de descarga.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PATH_MAPPING_UNUSABLE_LOCAL_ROOT":
    "La asignación de rutas del cliente de descarga tiene una raíz local inutilizable.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_CLEANUP_CHECKPOINT_NOT_DIRECTORY":
    "El punto de control de limpieza del contenido del cliente de descarga no es un directorio.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_CLEANUP_REQUIRES_CONFIGURED_CLIENT_ID":
    "La limpieza del contenido del cliente de descarga requiere un id de cliente configurado.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_PATH_INVALID":
    "La ruta del contenido del cliente de descarga debe ser absoluta.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_PATH_NOT_FILE_DIRECTORY_SYMLINK":
    "La ruta del contenido del cliente de descarga no es un archivo, un directorio ni un enlace simbólico.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_PATH_OUTSIDE_OUTPUT_ROOT":
    "La ruta del contenido del cliente de descarga está fuera de la raíz de salida del cliente.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_PATH_TRAVERSES_SYMLINK":
    "La ruta del contenido del cliente de descarga pasa por un enlace simbólico.",
  "error.reason.IMPORT_DOWNLOAD_FAILED":
    "La descarga falló; reintenta la descarga antes de importar.",
  "error.reason.IMPORT_DOWNLOAD_HOLDS_MORE_ARCHIVE_SETS":
    "La descarga contiene más de 256 conjuntos de archivos comprimidos.",
  "error.reason.IMPORT_DOWNLOAD_NO_STABLE_IDENTITY_YET":
    "Esta descarga aún no tiene una identidad estable; sus orígenes siguen retenidos.",
  "error.reason.IMPORT_DOWNLOAD_NO_TITLE_AUTHORIZE_RELEASE_AGAINST":
    "Una importación de esta descarga no tiene ningún título con el que autorizar su liberación.",
  "error.reason.IMPORT_DOWNLOAD_PAYLOAD_DIRECTORY_NO_LONGER_REAL_DIRECTORY":
    "El directorio de contenido de la descarga ya no es un directorio real.",
  "error.reason.IMPORT_DOWNLOAD_PAYLOAD_DIRECTORY_TOO_MANY_ENTRIES_INVENTORY_SAFELY":
    "El directorio de contenido de la descarga tiene demasiadas entradas para inventariarlo de forma segura.",
  "error.reason.IMPORT_DOWNLOAD_PAYLOAD_INVENTORY_ENTRY_NOT_SAFE_RELATIVE_PATH":
    "Una entrada del inventario del contenido de la descarga no es una ruta relativa segura.",
  "error.reason.IMPORT_DOWNLOAD_STATE_UNAVAILABLE":
    "No se pudo determinar el estado actual de la descarga en el cliente; inténtalo de nuevo cuando su historial esté disponible.",
  "error.reason.IMPORT_DOWNLOAD_STILL_BEING_IMPORTED":
    "Esta descarga aún se está importando; libera sus orígenes cuando termine.",
  "error.reason.IMPORT_DO_NOT_ACCESS_ANY_LIBRARIES":
    "No tienes acceso a ninguna biblioteca.",
  "error.reason.IMPORT_EPISODE_LOOKUP_FAILED": "No se pudo cargar el episodio.",
  "error.reason.IMPORT_EPISODE_NOT_FOUND": "No se encontró el episodio.",
  "error.reason.IMPORT_EPISODIC_DISCS_REQUIRE_PLAYBACK_TITLE_MAPPINGS":
    "Los discos de episodios requieren asignaciones de títulos de reproducción; los discos de películas no pueden asignar episodios.",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_DEDUPKEY_DUPLICATED":
    "La configuración de importación externa incluye la misma entrada más de una vez.",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_INSTANCEID_DUPLICATED":
    "instanceId duplicado en la configuración de importación externa.",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_CANNOT_EMPTY":
    "El borrador de secreto de la configuración de importación externa no puede estar vacío; borra el borrador en su lugar.",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_OUT_OF_RANGE":
    "Un secreto de la configuración de importación externa es demasiado largo.",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_REQUIRED":
    "Un secreto de la configuración de importación externa no puede estar vacío.",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_SUPPORTS_MOST":
    "La configuración de importación externa admite como máximo 500 sustituciones de cada tipo.",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_SUPPORTS_MOST_INSTANCE_API_KEYS":
    "La configuración de importación externa admite como máximo 25 claves de API de instancia.",
  "error.reason.IMPORT_EXTRACTED_ARCHIVE_WORKSPACE_UNAVAILABLE":
    "No se puede acceder al espacio de trabajo del archivo comprimido extraído.",
  "error.reason.IMPORT_FILE_NOT_FOUND": "No se encontró el archivo de origen.",
  "error.reason.IMPORT_FILE_PAYLOAD_CHANGED_SINCE_IMPORT":
    "El contenido del archivo cambió desde la importación; se conservan el origen y la entrada del cliente.",
  "error.reason.IMPORT_FILE_PAYLOAD_CLEANUP_REQUIRES_DURABLE_JOB_OWNERSHIP":
    "La limpieza del contenido del archivo requiere la propiedad persistente de la tarea.",
  "error.reason.IMPORT_FILE_PAYLOAD_OWNERSHIP_UNVERIFIED":
    "La propiedad del contenido del archivo no está verificada; se conservan el origen y la entrada del cliente.",
  "error.reason.IMPORT_GRAB_DOWNLOAD_CAME_COULD_NOT_RESOLVED":
    "No se pudo resolver la captura de la que procede esta descarga; vuelve a liberarla cuando se pueda.",
  "error.reason.IMPORT_IMPORTED_VIDEO_NO_FILENAME_STEM":
    "El vídeo importado no tiene raíz de nombre de archivo.",
  "error.reason.IMPORT_IMPORTED_VIDEO_NO_PARENT_DIRECTORY":
    "El vídeo importado no tiene directorio principal.",
  "error.reason.IMPORT_INSUFFICIENT_DISK_ALLOWANCE_SCENE_SUBTITLES":
    "Cuota de disco insuficiente para los subtítulos de la scene; se conservó el espacio de trabajo.",
  "error.reason.IMPORT_IO_FAILED":
    "Falló la operación del sistema de archivos.",
  "error.reason.IMPORT_LIBRARY_ACCESS_DENIED":
    "No tienes acceso a esta biblioteca.",
  "error.reason.IMPORT_MANUAL_IMPORT_CANDIDATE_IDS_INVALID":
    "Los ids de los candidatos de importación manual deben ser únicos.",
  "error.reason.IMPORT_MANUAL_IMPORT_CANDIDATE_ID_REQUIRED":
    "Se requiere el id del candidato de importación manual.",
  "error.reason.IMPORT_MANUAL_IMPORT_CANDIDATE_REQUIRED":
    "Se requiere al menos un candidato de importación manual.",
  "error.reason.IMPORT_MANUAL_IMPORT_EPISODE_TARGET_DOES_NOT_BELONG_TITLE":
    "Un episodio de destino de la importación manual no pertenece a este título.",
  "error.reason.IMPORT_MANUAL_IMPORT_EPISODE_TARGET_UNAVAILABLE":
    "El episodio de destino de la importación manual no está disponible.",
  "error.reason.IMPORT_MANUAL_IMPORT_FILE_INVALID":
    "El archivo de la importación manual debe tener un nombre de archivo.",
  "error.reason.IMPORT_MANUAL_IMPORT_FILE_OUTSIDE_TRUSTED_SOURCE_ROOT":
    "El archivo de la importación manual está fuera de la raíz de origen de confianza.",
  "error.reason.IMPORT_MANUAL_IMPORT_FILE_PATH_OUTSIDE_TRUSTED_SOURCE_ROOT":
    "La ruta del archivo de la importación manual está fuera de la raíz de origen de confianza.",
  "error.reason.IMPORT_MANUAL_IMPORT_FILE_UNAVAILABLE":
    "No se puede acceder al archivo de la importación manual.",
  "error.reason.IMPORT_MANUAL_IMPORT_MAPPING_CANNOT_INCLUDE_BOTH_EPISODE_ID_SERIES_MOVIE_LINK_ID":
    "Una asignación de importación manual puede apuntar a un episodio o a una película vinculada, no a ambos.",
  "error.reason.IMPORT_MANUAL_IMPORT_MAPPING_REQUIRES_EPISODE_ID_SERIES_MOVIE_LINK_ID":
    "Una asignación de importación manual debe apuntar a un episodio o a una película vinculada.",
  "error.reason.IMPORT_MANUAL_IMPORT_PATH_UNAVAILABLE":
    "No se puede acceder a la ruta de la importación manual.",
  "error.reason.IMPORT_MANUAL_IMPORT_REQUEST_ACTOR_NO_LONGER_EXISTS":
    "El actor de la solicitud de importación manual ya no existe.",
  "error.reason.IMPORT_MANUAL_IMPORT_REQUEST_MISSING_ACTOR":
    "A la solicitud de importación manual le falta un actor.",
  "error.reason.IMPORT_MANUAL_IMPORT_SERIES_MOVIE_TARGET_DOES_NOT_BELONG_TITLE":
    "Una película de serie de destino de la importación manual no pertenece a este título.",
  "error.reason.IMPORT_MANUAL_IMPORT_SERIES_MOVIE_TARGET_UNAVAILABLE":
    "La película de serie de destino de la importación manual no está disponible.",
  "error.reason.IMPORT_MANUAL_IMPORT_SOURCE_CONFLICTING_CANONICAL_DOWNLOAD_IDENTITY":
    "El origen de la importación manual tiene una identidad de descarga canónica en conflicto.",
  "error.reason.IMPORT_MANUAL_IMPORT_SOURCE_NOT_FILE":
    "El origen de la importación manual no es un archivo.",
  "error.reason.IMPORT_MANUAL_IMPORT_SOURCE_ROOT_NOT_FILE_DIRECTORY":
    "La raíz de origen de la importación manual no es un archivo ni un directorio.",
  "error.reason.IMPORT_MANUAL_IMPORT_SOURCE_ROOT_REQUIRED":
    "Se requiere la raíz de origen de la importación manual.",
  "error.reason.IMPORT_MANUAL_IMPORT_SOURCE_ROOT_UNAVAILABLE":
    "No se puede acceder a la raíz de origen de la importación manual.",
  "error.reason.IMPORT_MANUAL_IMPORT_TITLE_DOES_NOT_MATCH_SCRYER_SUBMISSION_GRABBED_DOWNLOAD":
    "El título de la importación manual no coincide con el envío de Scryer que capturó esta descarga.",
  "error.reason.IMPORT_MANUAL_TITLE_OUTSIDE_DURABLE_SCRYER_SUBMISSION_TITLE":
    "El título elegido manualmente no es el título para el que se envió esta descarga.",
  "error.reason.IMPORT_MAPPED_DISC_EPISODE_NO_LONGER_BELONGS_IMPORT_TITLE":
    "Un episodio de disco asignado ya no pertenece al título de la importación.",
  "error.reason.IMPORT_MEDIA_FILE_CHANGED_BEFORE_IMPORT_METADATA_PUBLISHED":
    "El archivo multimedia cambió antes de que se publicaran los metadatos de la importación.",
  "error.reason.IMPORT_MEDIA_FILE_NOT_FOUND":
    "No se encontró el archivo multimedia.",
  "error.reason.IMPORT_MEDIA_ROOT_REQUIRED":
    "No se puede mejorar este archivo de forma segura porque no se pudo resolver ninguna raíz de medios configurada.",
  "error.reason.IMPORT_MULTIPLE_SCENE_SUBTITLES_MAP_SAME_DESTINATION":
    "Varios subtítulos de la scene apuntan al mismo destino; se conservaron los orígenes.",
  "error.reason.IMPORT_NEWER_IMPORT_ATTEMPT_OWNS_DOWNLOAD":
    "Un intento de importación más reciente es propietario de esta descarga; actualiza su historial.",
  "error.reason.IMPORT_NOT_HOLDING_SOURCES":
    "Esta importación no está reteniendo sus orígenes.",
  "error.reason.IMPORT_NO_COMPLETED_IMPORT_ATTEMPT_UNAVAILABLE":
    "No hay ningún intento de importación completado que reintentar; usa la importación manual.",
  "error.reason.IMPORT_NZBGET_CLEANUP_IDENTITY_CHANGED":
    "La identidad de limpieza de NZBGet cambió.",
  "error.reason.IMPORT_NZBGET_HISTORY_REMOVAL_WOULD_DELETE_RETAINED_UNVERIFIED_DATA":
    "Quitar el historial de NZBGet eliminaría datos conservados o no verificados.",
  "error.reason.IMPORT_NZBGET_NATIVE_DELETION_PARENT_UNAVAILABLE":
    "La carpeta principal para la eliminación nativa de NZBGet no está disponible.",
  "error.reason.IMPORT_NZBGET_NATIVE_DELETION_PATH_UNVERIFIED":
    "La ruta de eliminación nativa de NZBGet no está verificada.",
  "error.reason.IMPORT_NZBGET_TERMINAL_CLEANUP_METADATA_NOT_FOUND":
    "Los datos de limpieza de NZBGet de esta descarga ya no están disponibles.",
  "error.reason.IMPORT_PATH_OUTSIDE_LIBRARY_ROOT":
    "Se rechaza la mejora porque el archivo antiguo está fuera de las raíces de medios actuales; mantén configurada la raíz antigua hasta que los archivos existentes se muevan, se reemplacen o se eliminen.",
  "error.reason.IMPORT_PAYLOAD_DIRECTORY_OWNERSHIP_UNVERIFIED":
    "La propiedad del directorio de contenido no está verificada; se rechaza eliminar un directorio compartido.",
  "error.reason.IMPORT_PAYLOAD_OVERLAPS_RECYCLE_ROOT":
    "El contenido se solapa con una raíz de reciclaje.",
  "error.reason.IMPORT_PAYLOAD_PATH_UNSAFE":
    "La ruta del contenido del cliente de descarga no debe ser una raíz del sistema de archivos ni contener recorridos.",
  "error.reason.IMPORT_PERMISSION_DENIED":
    "El sistema de archivos denegó el acceso a la importación.",
  "error.reason.IMPORT_PROWLARR_WARMUP_RESULT_NOT_FOUND":
    "Los resultados de la comprobación de importación de Prowlarr ya no están disponibles. Vuelve a iniciar la comprobación.",
  "error.reason.IMPORT_RECORD_CONFLICTS_COMPLETED_SOURCE_IDENTITY":
    "El registro de importación entra en conflicto con la identidad de su origen completado; usa la importación manual.",
  "error.reason.IMPORT_RECYCLE_BIN_CONFIG_REQUIRED":
    "Se rechaza la mejora porque no se pudo resolver ningún ajuste de papelera de reciclaje para la raíz del archivo antiguo.",
  "error.reason.IMPORT_REGULAR_FILE_REQUIRED":
    "Se rechaza reemplazar el archivo antiguo durante la mejora porque no es un archivo normal.",
  "error.reason.IMPORT_RELEASING_THESE_SOURCES_ALSO_RELEASES_IMPORT_TITLE_MAY_NOT_RESOLVE_IMPORTS":
    "Liberar estos orígenes también libera una importación de un título cuyas importaciones no puedes resolver.",
  "error.reason.IMPORT_RESOURCE_NOT_FOUND": "No se encontró la importación.",
  "error.reason.IMPORT_RETRY_ALREADY_RUNNING_AWAITING_RECONCILIATION":
    "Este reintento de importación ya está en curso o esperando la conciliación.",
  "error.reason.IMPORT_RETRY_IMPORT_RECORD_NOT_FOUND":
    "No se encontró el registro de importación que reintentar.",
  "error.reason.IMPORT_RETRY_LIMIT_REACHED":
    "Se detuvieron los reintentos automáticos de importación: los intentos repetidos no avanzaron. Reintenta la importación cuando se haya corregido la causa.",
  "error.reason.IMPORT_SAVED_DISC_SELECTION_CHANGED_BEFORE_IMPORT_METADATA_PUBLISHED":
    "La selección de disco guardada cambió antes de que se publicaran los metadatos de la importación.",
  "error.reason.IMPORT_SCENE_SUBTITLE_AGGREGATE_SIZE_LIMIT_EXCEEDED":
    "Se superó el límite de tamaño total de los subtítulos de la scene; se conservó el espacio de trabajo.",
  "error.reason.IMPORT_SCENE_SUBTITLE_DELIVERY_CONTEXT_UNAVAILABLE":
    "El contexto de entrega de los subtítulos de la scene no está disponible.",
  "error.reason.IMPORT_SCENE_SUBTITLE_DESTINATION_ALREADY_EXISTS_DIFFERENT_CONTENTS":
    "El destino del subtítulo de la scene ya existe con otro contenido; se conservó el origen.",
  "error.reason.IMPORT_SCENE_SUBTITLE_DIRECTORY_ENTRY_LIMIT_EXCEEDED":
    "Se superó el límite de entradas de directorio de los subtítulos de la scene.",
  "error.reason.IMPORT_SCENE_SUBTITLE_DIRECTORY_NESTING_LIMIT_EXCEEDED":
    "Se superó el límite de anidamiento de directorios de los subtítulos de la scene.",
  "error.reason.IMPORT_SCENE_SUBTITLE_FILE_COUNT_LIMIT_EXCEEDED":
    "Se superó el límite de número de archivos de subtítulos de la scene; se conservó el espacio de trabajo.",
  "error.reason.IMPORT_SCENE_SUBTITLE_HANDLE_LIES_OUTSIDE_OWNED_WORKSPACE_REPARSE_POINT":
    "El identificador del subtítulo de la scene está fuera de su espacio de trabajo o es un punto de reanálisis.",
  "error.reason.IMPORT_SCENE_SUBTITLE_HANDLE_PATH_INVALID_UTF_16":
    "La ruta del identificador del subtítulo de la scene no es UTF-16 válido.",
  "error.reason.IMPORT_SCENE_SUBTITLE_LIES_OUTSIDE_OWNED_WORKSPACE":
    "El subtítulo de la scene está fuera de su espacio de trabajo.",
  "error.reason.IMPORT_SCENE_SUBTITLE_NOT_BOUNDED_REGULAR_FILE":
    "El subtítulo de la scene no es un archivo normal de tamaño acotado.",
  "error.reason.IMPORT_SCENE_SUBTITLE_NOT_REGULAR_FILE":
    "El subtítulo de la scene no es un archivo normal.",
  "error.reason.IMPORT_SCENE_SUBTITLE_PATH_COMPONENT_INVALID":
    "Componente de ruta del subtítulo de la scene no válido.",
  "error.reason.IMPORT_SCENE_SUBTITLE_PATH_CONTAINS_SYMLINK":
    "La ruta del subtítulo de la scene contiene un enlace simbólico.",
  "error.reason.IMPORT_SCENE_SUBTITLE_PATH_INVALID":
    "Ruta del subtítulo de la scene no válida.",
  "error.reason.IMPORT_SCENE_SUBTITLE_PATH_NO_FILENAME":
    "La ruta del subtítulo de la scene no tiene nombre de archivo.",
  "error.reason.IMPORT_SCENE_SUBTITLE_SIZE_LIMIT_EXCEEDED":
    "Se superó el límite de tamaño del subtítulo de la scene.",
  "error.reason.IMPORT_SCENE_SUBTITLE_STAGING_REQUIRES_OWNED_ARCHIVE_WORKSPACE":
    "La preparación de subtítulos de la scene requiere un espacio de trabajo de archivo comprimido propio.",
  "error.reason.IMPORT_SCENE_SUBTITLE_STAGING_WORKSPACE_UNAVAILABLE":
    "El espacio de preparación de subtítulos de la scene no está disponible.",
  "error.reason.IMPORT_SCENE_SUBTITLE_WORKSPACE_IDENTITY_CHANGED":
    "La identidad del espacio de trabajo de subtítulos de la scene cambió.",
  "error.reason.IMPORT_SCHEDULED_SCRIPTS_REQUIRE_SCHEDULE":
    "Los scripts programados requieren una programación.",
  "error.reason.IMPORT_SCRIPT_NOT_FOUND": "No se encontró el script.",
  "error.reason.IMPORT_SCRIPT_S_TRIGGER_CANNOT_CHANGED_AFTER_CREATED":
    "El disparador de un script no se puede cambiar después de crearlo.",
  "error.reason.IMPORT_SOURCE_JOB_FAILED": "La descarga de origen falló.",
  "error.reason.IMPORT_SOURCE_UNAVAILABLE":
    "El origen de la importación manual no está disponible.",
  "error.reason.IMPORT_STATUS_ONLY_FAILED_SKIPPED_IMPORTS_RETRIED":
    "Solo se pueden reintentar las importaciones fallidas u omitidas.",
  "error.reason.IMPORT_SYMLINK_REFUSED":
    "Se rechaza reemplazar el archivo antiguo durante la mejora porque es un enlace simbólico.",
  "error.reason.IMPORT_UNAVAILABLE": "La importación ya no se puede cancelar.",
  "error.reason.IMPORT_UNSAFE_ARCHIVE_ENTRY_PATH":
    "Ruta de entrada del archivo comprimido no segura.",
  "error.reason.IMPORT_UPGRADE_PREPARATION_FAILED":
    "Se conservó el archivo existente porque falló la preparación de su reemplazo.",
  "error.reason.IMPORT_UPGRADE_RECYCLE_BIN_PATH_UNSAFE":
    "Se rechaza la mejora porque la ruta de la papelera de reciclaje no es segura.",
  "error.reason.INTEGRATION_ACTION_PERMISSION_DENIED":
    "No tienes permiso para realizar esta acción.",
  "error.reason.INTEGRATION_API_KEY_APPEARS_MASKED_PLACEHOLDER_ENTER_REAL_KEY":
    "La clave de API parece un marcador enmascarado: introduce la clave real.",
  "error.reason.INTEGRATION_ASSIGN_INDEXER_TEST_HTTP_3_CONNECT_THROUGH_DESTINATION":
    "Asigna un indexador para probar HTTP/3 CONNECT a través de su destino.",
  "error.reason.INTEGRATION_BASE_URL_CREDENTIALS_FORBIDDEN":
    "La URL base no debe incluir credenciales incrustadas.",
  "error.reason.INTEGRATION_BASE_URL_HOST_REQUIRED":
    "La URL base debe incluir un host.",
  "error.reason.INTEGRATION_BASE_URL_INVALID":
    "La URL base debe usar http o https.",
  "error.reason.INTEGRATION_CHALLENGE_SOLVER_PROXIES_DO_NOT_ACCEPT_USERNAME_PASSWORD":
    "Los proxies de resolución de desafíos no aceptan usuario ni contraseña.",
  "error.reason.INTEGRATION_CLIENT_ID_REQUIRED":
    "Se requiere el id del cliente.",
  "error.reason.INTEGRATION_CLIENT_NAME_REQUIRED":
    "El nombre del cliente no puede estar vacío.",
  "error.reason.INTEGRATION_CLIENT_TYPE_REQUIRED":
    "Se requiere el tipo de cliente.",
  "error.reason.INTEGRATION_DOWNLOAD_ALREADY_BEING_PROCESSED":
    "Esta descarga ya se está procesando.",
  "error.reason.INTEGRATION_DOWNLOAD_ALREADY_RESOLVED":
    "La descarga ya está resuelta; no hay nada que ignorar.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_CONFIG_INVALID":
    "La configuración del cliente de descarga no es válida.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_CONFIG_NOT_FOUND":
    "No se encontró la configuración del cliente de descarga.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_DOES_NOT_SUPPORT_ALL_PROTOCOL_FAMILIES_REQUIRED_INDEXER":
    "El cliente de descarga no admite todas las familias de protocolos que requiere el indexador.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_DOES_NOT_SUPPORT_PASSWORD_RETRIES":
    "Este cliente de descarga no admite reintentos con contraseña.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_FIELD_REQUIRED":
    "Se debe proporcionar al menos un campo del cliente de descarga.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_ITEM_ID_REQUIRED":
    "Se requiere el id del elemento del cliente de descarga.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_NAME_REQUIRED":
    "Se requiere el nombre del cliente de descarga.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_TYPE_UNSUPPORTED":
    "Este tipo de cliente de descarga no es compatible.",
  "error.reason.INTEGRATION_DOWNLOAD_NOT_STATE_IMPORTED_HAND_RIGHT_NOW":
    "Esta descarga no está ahora mismo en un estado que permita importarla a mano.",
  "error.reason.INTEGRATION_DOWNLOAD_SUBMISSION_NOT_FOUND":
    "No se encontró el envío de la descarga.",
  "error.reason.INTEGRATION_DOWNLOAD_UNAVAILABLE":
    "La descarga ya no está disponible para la importación manual.",
  "error.reason.INTEGRATION_ENABLE_PROXY_BEFORE_TESTING_OUTBOUND_ROUTE":
    "Activa este proxy antes de probar su ruta de salida.",
  "error.reason.INTEGRATION_FIELD_REQUIRED": "Un campo obligatorio está vacío.",
  "error.reason.INTEGRATION_HELD_SOURCES_COULD_NOT_SETTLED":
    "No se pudieron resolver los orígenes retenidos.",
  "error.reason.INTEGRATION_HTTP_3_CONNECT_ENDPOINT_INVALID":
    "El endpoint de HTTP/3 CONNECT debe ser https://host[:puerto] sin ruta, consulta ni fragmento.",
  "error.reason.INTEGRATION_HTTP_3_CONNECT_REQUIRES_HTTPS_ENDPOINT":
    "HTTP/3 CONNECT requiere un endpoint https.",
  "error.reason.INTEGRATION_HTTP_PROXY_BASE_URL_INVALID":
    "La URL base del proxy HTTP debe usar http o https.",
  "error.reason.INTEGRATION_INDEXER_CONFIG_ID_REQUIRED":
    "Se requiere el id de configuración del indexador.",
  "error.reason.INTEGRATION_INDEXER_CONFIG_INVALID":
    "La configuración del indexador no es válida.",
  "error.reason.INTEGRATION_INDEXER_CONFIG_JSON_INVALID":
    "Los ajustes del indexador deben ser un objeto JSON.",
  "error.reason.INTEGRATION_INDEXER_CONFIG_NOT_FOUND":
    "No se encontró la configuración del indexador.",
  "error.reason.INTEGRATION_INDEXER_CONNECTION_TEST_DID_NOT_RETURN_VALID_NEWZNAB_CAPS_DOCUMENT":
    "La prueba de conexión del indexador no devolvió un documento de capacidades Newznab válido.",
  "error.reason.INTEGRATION_INDEXER_CONNECTION_TEST_FAILED":
    "Falló la prueba de conexión del indexador.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_CONNECTION_TEST_FAILED":
    "Falló la prueba de conexión del cliente de descarga.",
  "error.reason.INTEGRATION_INDEXER_CONNECTION_UNREACHABLE":
    "No se pudo contactar con el indexador.",
  "error.reason.INTEGRATION_INDEXER_CONNECTION_URL_REQUIRED":
    "Se requiere la URL de conexión del indexador.",
  "error.reason.INTEGRATION_INDEXER_DOES_NOT_SUPPORT_TORRENTS_SO_SEEDING_PROFILE_CANNOT_ASSIGNED":
    "Este indexador no admite torrents, así que no se le puede asignar un perfil de compartición.",
  "error.reason.INTEGRATION_INDEXER_FIELD_REQUIRED":
    "Se debe proporcionar al menos un campo del indexador.",
  "error.reason.INTEGRATION_INDEXER_ID_REQUIRED":
    "Se requiere el id del indexador.",
  "error.reason.INTEGRATION_INDEXER_NAME_REQUIRED":
    "El nombre del indexador no puede estar vacío.",
  "error.reason.INTEGRATION_INDEXER_PROVIDER_DECLARES_MULTIPLE_CONNECTION_URL_CONFIG_FIELDS":
    "El plugin del indexador declara más de un campo de URL de conexión.",
  "error.reason.INTEGRATION_INDEXER_PROVIDER_DOES_NOT_DECLARE_SUPPORTED_PROTOCOL_FAMILY":
    "El proveedor del indexador no declara ninguna familia de protocolos compatible.",
  "error.reason.INTEGRATION_INDEXER_PROVIDER_TYPE_UNSUPPORTED":
    "Este tipo de proveedor de indexador no es compatible.",
  "error.reason.INTEGRATION_INDEXER_PROVIDER_UNAVAILABLE":
    "El proveedor del indexador no está disponible.",
  "error.reason.INTEGRATION_INDEXER_REQUEST_REJECTED":
    "El indexador rechazó la solicitud.",
  "error.reason.INTEGRATION_INDEXER_SETTINGS_CHANGED_DURING_VALIDATION":
    "Los ajustes del indexador cambiaron durante la validación; recarga y vuelve a probar.",
  "error.reason.INTEGRATION_LIBRARY_ACCESS_DENIED":
    "No tienes acceso a esta biblioteca.",
  "error.reason.INTEGRATION_MANAGED_CHILD_INDEXERS_CANNOT_SYNCED_DIRECTLY":
    "Los indexadores secundarios gestionados no se pueden sincronizar directamente.",
  "error.reason.INTEGRATION_MANAGED_CHILD_INDEXERS_CONTROLLED_THEIR_PARENT_SYNC":
    "Los indexadores secundarios gestionados se controlan desde la sincronización de su principal.",
  "error.reason.INTEGRATION_MANAGED_CHILD_INDEXERS_CONTROLLED_THEIR_PARENT_SYNC_CANNOT_EDITED_DIRECTLY":
    "Los indexadores secundarios gestionados se controlan desde la sincronización de su principal y no se pueden editar directamente.",
  "error.reason.INTEGRATION_MANAGED_CHILD_INDEXER_REQUIRES_CHILD_KEY":
    "El indexador secundario gestionado requiere una clave de secundario.",
  "error.reason.INTEGRATION_MANAGED_CHILD_INDEXER_REQUIRES_PARENT":
    "El indexador secundario gestionado requiere un principal.",
  "error.reason.INTEGRATION_MANAGED_CHILD_PLAN_CONTAINS_DUPLICATE_CHILD_KEY":
    "El plan de secundarios gestionados incluye la misma clave de secundario más de una vez.",
  "error.reason.INTEGRATION_MANAGED_CHILD_PLAN_ENTRIES_REQUIRE_CHILD_KEY":
    "Cada entrada de indexador hijo gestionado necesita una clave hija.",
  "error.reason.INTEGRATION_MANAGED_CHILD_REQUIRES_NAME":
    "Un secundario gestionado requiere un nombre.",
  "error.reason.INTEGRATION_MANAGED_CHILD_REQUIRES_PROVIDER_TYPE":
    "Un secundario gestionado requiere un tipo de proveedor.",
  "error.reason.INTEGRATION_MANAGED_CHILD_ROUTING_CONTAINS_DUPLICATE_SCOPE":
    "El enrutamiento de secundarios gestionados incluye el mismo ámbito más de una vez.",
  "error.reason.INTEGRATION_MANAGED_CHILD_ROUTING_SCOPE_UNSUPPORTED":
    "Un ámbito de enrutamiento de secundarios gestionados no es compatible.",
  "error.reason.INTEGRATION_MANAGED_INDEXERS_CANNOT_USE_PROXY":
    "Los indexadores gestionados no pueden usar un proxy; la aplicación que los gestiona se encarga de resolver los desafíos.",
  "error.reason.INTEGRATION_MANUAL_IMPORT_CANDIDATE_UNAVAILABLE":
    "El candidato de importación manual no está disponible.",
  "error.reason.INTEGRATION_MANUAL_IMPORT_FILES_UNAVAILABLE":
    "Los archivos de la importación manual ya no están disponibles.",
  "error.reason.INTEGRATION_MANUAL_IMPORT_SELECTION_CHANGED":
    "La selección de la importación manual cambió; vuelve a abrir el diálogo de importación.",
  "error.reason.INTEGRATION_MANUAL_IMPORT_SELECTION_TITLE_UNAVAILABLE":
    "El título de la selección de la importación manual no está disponible.",
  "error.reason.INTEGRATION_MANUAL_IMPORT_SELECTION_UNAVAILABLE":
    "La selección de la importación manual no está disponible; vuelve a abrir el diálogo de importación.",
  "error.reason.INTEGRATION_MANUAL_IMPORT_TITLE_DOES_NOT_MATCH_SCRYER_SUBMISSION_GRABBED_DOWNLOAD":
    "El título de la importación manual no coincide con el envío de Scryer que capturó esta descarga.",
  "error.reason.INTEGRATION_MAPPED_DOWNLOAD_CLIENT_NO_LONGER_EXISTS":
    "Un cliente de descarga asignado ya no existe.",
  "error.reason.INTEGRATION_MAX_QUERIES_PER_MINUTE_OUT_OF_RANGE":
    "El máximo de consultas por minuto debe ser al menos 1, o estar vacío para no tener límite.",
  "error.reason.INTEGRATION_MAX_QUERIES_PER_MINUTE_SET_EACH_MANAGED_INDEXER_NOT_INDEXER_SYNCS_THEM":
    "El máximo de consultas por minuto se establece en cada indexador gestionado, no en el indexador que los sincroniza.",
  "error.reason.INDEXER_MONTHLY_QUOTA_REQUEST_LIMIT_REACHED":
    "Se alcanzó el límite mensual de solicitudes configurado localmente para este indexador.",
  "error.reason.INDEXER_MONTHLY_QUOTA_GRAB_LIMIT_REACHED":
    "Se alcanzó el límite mensual de capturas configurado localmente para este indexador.",
  "error.reason.INDEXER_MONTHLY_QUOTA_ACCOUNTING_UNAVAILABLE":
    "No se pudo comprobar de forma persistente el uso mensual del indexador; se rechazó la solicitud.",
  "error.reason.INDEXER_MONTHLY_QUOTA_CONFIGURATION_INVALID":
    "Los límites mensuales de solicitudes y capturas deben ser números enteros positivos, o estar vacíos para no tener límite.",
  "error.reason.INTEGRATION_MINIMUM_SEEDERS_FLOOR_CANNOT_NEGATIVE":
    "El mínimo de seeders no puede ser negativo.",
  "error.reason.INTEGRATION_NOT_DNS_SERVER_ADDRESS":
    "Una entrada DNS no es una dirección de servidor DNS; la línea `DNS` admite direcciones IP.",
  "error.reason.INTEGRATION_NO_INDEXER_MANAGEMENT_CLIENT_AVAILABLE_PROVIDER_TYPE":
    "No hay ningún cliente de gestión de indexadores disponible para este tipo de proveedor.",
  "error.reason.INTEGRATION_NO_INDEXER_PROVIDER_AVAILABLE_PROVIDER_TYPE":
    "No hay ningún proveedor de indexador disponible para este tipo de proveedor.",
  "error.reason.INTEGRATION_ONLY_SSH_TUNNELS_TAKE_PRIVATE_KEY_PASSPHRASE":
    "Solo los túneles SSH admiten una frase de contraseña de clave privada.",
  "error.reason.INTEGRATION_ONLY_SSH_TUNNEL_PROXIES_PIN_HOST_KEY":
    "Solo los proxies de túnel SSH fijan una clave de host.",
  "error.reason.INTEGRATION_ONLY_TUNNELS_TAKE_PRIVATE_KEY":
    "Solo los túneles admiten una clave privada.",
  "error.reason.INTEGRATION_PASSWORD_RETRY_REQUIRES_EXACT_DOWNLOAD_CLIENT":
    "El reintento con contraseña requiere un cliente de descarga exacto.",
  "error.reason.INTEGRATION_PLUGIN_RETURNED_INVALID_CONFIG_FIELDS":
    "El plugin devolvió campos de configuración no válidos.",
  "error.reason.INTEGRATION_PRIVATE_KEY_INVALID":
    "La clave privada debe ser un bloque PEM que empiece por -----BEGIN y termine en -----.",
  "error.reason.INTEGRATION_PROVIDER_TYPE_DOES_NOT_SUPPORT_MANAGED_CHILD_SYNC":
    "Este tipo de proveedor no admite la sincronización de secundarios gestionados.",
  "error.reason.INTEGRATION_PROVIDER_TYPE_REQUIRED":
    "El tipo de proveedor no puede estar vacío.",
  "error.reason.INTEGRATION_PROWLARR_INDEXERS_CANNOT_USE_CHALLENGE_SOLVERS":
    "Los indexadores de Prowlarr no pueden usar resolvedores de desafíos; Prowlarr se encarga de los desafíos.",
  "error.reason.INTEGRATION_PROWLARR_MANAGEMENT_PARENTS_CANNOT_ASSIGNED_SEEDING_PROFILE":
    "A los principales de gestión de Prowlarr no se les puede asignar un perfil de compartición.",
  "error.reason.INTEGRATION_PROWLARR_MANAGEMENT_PARENTS_CANNOT_MAPPED_DOWNLOAD_CLIENT":
    "Los principales de gestión de Prowlarr no se pueden asignar a un cliente de descarga.",
  "error.reason.INTEGRATION_PROXIES_DO_NOT_USE_CHALLENGE_SOLVER_PROTOCOL":
    "Los proxies de este tipo no usan un protocolo de resolución de desafíos.",
  "error.reason.INTEGRATION_PROXY_BASE_URL_HOST_REQUIRED":
    "La URL base del proxy debe incluir un host.",
  "error.reason.INTEGRATION_PROXY_BASE_URL_INVALID":
    "La URL base del proxy no es válida. Introduce una URL completa con un esquema compatible, un host y un puerto.",
  "error.reason.INTEGRATION_PROXY_BASE_URL_REQUIRED":
    "Se requiere la URL base del proxy.",
  "error.reason.INTEGRATION_PROXY_CONFIGURATION_NOT_FOUND":
    "No se encontró la configuración del proxy.",
  "error.reason.INTEGRATION_PROXY_CONFIG_ASSIGNED_ENABLED_DOWNLOAD_CLIENT_S":
    "El proxy está asignado a clientes de descarga activados.",
  "error.reason.INTEGRATION_PROXY_CONFIG_ASSIGNED_ENABLED_INDEXER_S":
    "El proxy está asignado a indexadores activados.",
  "error.reason.INTEGRATION_PROXY_CONFIG_ASSIGNED_ONE_MORE_DOWNLOAD_CLIENTS":
    "La configuración del proxy está asignada a uno o más clientes de descarga.",
  "error.reason.INTEGRATION_PROXY_CONFIG_ASSIGNED_ONE_MORE_INDEXERS":
    "La configuración del proxy está asignada a uno o más indexadores.",
  "error.reason.INTEGRATION_PROXY_CONFIG_ID_REQUIRED":
    "Se requiere el id de configuración del proxy.",
  "error.reason.INTEGRATION_PROXY_CONFIG_NOT_FOUND":
    "No se encontró la configuración del proxy.",
  "error.reason.INTEGRATION_PROXY_CREDENTIALS_INVALID":
    "Las credenciales del proxy no son válidas.",
  "error.reason.INTEGRATION_PROXY_DISABLED_DOWNLOAD_CLIENT":
    "El proxy está desactivado para este cliente de descarga.",
  "error.reason.INTEGRATION_PROXY_DISABLED_INDEXER":
    "El proxy está desactivado para este indexador.",
  "error.reason.INTEGRATION_PROXY_FIELD_REQUIRED":
    "Se debe proporcionar al menos un campo del proxy.",
  "error.reason.INTEGRATION_PROXY_NAME_REQUIRED":
    "Se requiere el nombre del proxy.",
  "error.reason.INTEGRATION_PROXY_PASSWORD_REQUIRES_USERNAME":
    "La contraseña del proxy requiere un usuario.",
  "error.reason.INTEGRATION_PROXY_TIMEOUT_OUT_OF_RANGE":
    "El tiempo de espera del proxy debe estar entre 1 y 120 segundos.",
  "error.reason.INTEGRATION_PROXY_URL_CREDENTIALS_FORBIDDEN":
    "La URL base del proxy no debe incluir credenciales; usa los campos de usuario y contraseña.",
  "error.reason.INTEGRATION_REMOTE_DNS_APPLIES_ONLY_SOCKS_PROXIES":
    "El DNS remoto solo se aplica a los proxies SOCKS.",
  "error.reason.INTEGRATION_SEEDING_PROFILE_FIELD_REQUIRED":
    "Se debe proporcionar al menos un campo del perfil de compartición.",
  "error.reason.INTEGRATION_SEEDING_PROFILE_ID_REQUIRED":
    "Se requiere el id del perfil de compartición.",
  "error.reason.INTEGRATION_SEEDING_PROFILE_NOT_FOUND":
    "No se encontró el perfil de compartición.",
  "error.reason.INTEGRATION_SEEDING_PROFILE_STILL_ASSIGNED":
    "El perfil de compartición sigue asignado a un indexador o a un cliente de descarga.",
  "error.reason.INTEGRATION_SOCKS4_PROXIES_DO_NOT_CARRY_CREDENTIALS":
    "Los proxies SOCKS4 no llevan credenciales; usa SOCKS5 para un proxy autenticado.",
  "error.reason.INTEGRATION_SOCKS4_PROXY_BASE_URL_INVALID":
    "La URL base del proxy SOCKS4 debe usar socks4 o socks4a.",
  "error.reason.INTEGRATION_SOCKS5H_SOCKS4A_RESOLVE_NAMES_PROXY":
    "Los esquemas socks5h:// y socks4a:// resuelven los nombres en el proxy. Usa socks5:// o socks4:// para resolverlos localmente.",
  "error.reason.INTEGRATION_SOCKS5_PROXY_BASE_URL_INVALID":
    "La URL base del proxy SOCKS5 debe usar socks5 o socks5h.",
  "error.reason.INTEGRATION_SSH_PRIVATE_KEY_INVALID":
    "No se pudo leer la clave privada SSH.",
  "error.reason.INTEGRATION_SSH_TUNNELS_DO_NOT_ACCEPT_PASSWORDS":
    "Los túneles SSH no aceptan contraseñas; usa una clave privada Ed25519.",
  "error.reason.INTEGRATION_SSH_TUNNELS_REQUIRE_ED25519_PRIVATE_KEY":
    "Los túneles SSH requieren una clave privada Ed25519.",
  "error.reason.INTEGRATION_SSH_TUNNELS_REQUIRE_USERNAME":
    "Los túneles SSH requieren un usuario.",
  "error.reason.INTEGRATION_SSH_TUNNEL_BASE_URL_INVALID":
    "La URL base del túnel SSH debe usar ssh.",
  "error.reason.INTEGRATION_STORED_PROXY_PROTOCOL_DOES_NOT_MATCH_PROVIDER":
    "El protocolo del proxy guardado no coincide con su proveedor.",
  "error.reason.INTEGRATION_TEST_URL_INVALID":
    "La URL de prueba debe usar HTTP o HTTPS y no contener credenciales.",
  "error.reason.INTEGRATION_TRACKED_DOWNLOAD_BUSY_PROCESSING":
    "Esta descarga rastreada está ocupada procesándose.",
  "error.reason.INTEGRATION_TRACKED_DOWNLOAD_NOT_FOUND":
    "No se encontró la descarga rastreada.",
  "error.reason.INTEGRATION_TRACKED_DOWNLOAD_NOT_IGNORABLE":
    "Solo se puede ignorar una descarga cuya importación esté bloqueada o haya fallado.",
  "error.reason.INTEGRATION_TUNNEL_MTU_OUT_OF_RANGE":
    "La MTU del túnel está fuera del rango permitido.",
  "error.reason.INTEGRATION_WIREGUARD_ADDRESS_INVALID":
    "La dirección de la interfaz WireGuard no es válida.",
  "error.reason.INTEGRATION_WIREGUARD_ADDRESS_REQUIRED":
    "Los túneles WireGuard requieren al menos una dirección de interfaz; copia la línea `Address` de la configuración de WireGuard (por ejemplo `10.6.0.2/32`).",
  "error.reason.INTEGRATION_WIREGUARD_BASE_URL_INVALID":
    "La URL base de WireGuard debe usar wireguard.",
  "error.reason.INTEGRATION_WIREGUARD_FIELDS_WRONG_TUNNEL_KIND":
    "Solo los túneles WireGuard admiten clave pública del par, clave precompartida, direcciones del túnel, servidores DNS, MTU o keepalive.",
  "error.reason.INTEGRATION_WIREGUARD_KEYS_INVALID":
    "Las claves de WireGuard no son válidas.",
  "error.reason.INTEGRATION_WIREGUARD_TUNNELS_AUTHENTICATE_KEYS_NOT_USERNAME_PASSWORD":
    "Los túneles WireGuard se autentican con claves, no con usuario ni contraseña.",
  "error.reason.INTEGRATION_WIREGUARD_TUNNELS_NO_HOST_KEY_RESET":
    "Los túneles WireGuard no tienen clave de host que restablecer.",
  "error.reason.INTEGRATION_WIREGUARD_TUNNELS_REQUIRE_PEER_S_PUBLIC_KEY_PEER_SECTION":
    "Los túneles WireGuard requieren la clave pública del par de la sección `[Peer]`.",
  "error.reason.INTEGRATION_WIREGUARD_TUNNELS_REQUIRE_PRIVATE_KEY":
    "Los túneles WireGuard requieren una clave privada; las claves de WireGuard son 32 bytes en base64, tal como las imprime `wg genkey` (44 caracteres terminados en `=`).",
  "error.reason.JOB_RELEASE_GRAB_JOBS_INVALID":
    "Las tareas de captura de lanzamientos deben iniciarse desde la mutación de captura.",
  "error.reason.JOB_TASK_FAILED": "Falló la tarea en segundo plano solicitada.",
  "error.reason.JOB_ACQUISITION_SEARCH_JOBS_INVALID":
    "Las tareas de búsqueda de adquisición deben iniciarse desde la mutación de búsqueda de adquisición.",
  "error.reason.JOB_ACTION_PERMISSION_DENIED":
    "No tienes permiso para realizar esta acción.",
  "error.reason.JOB_ALREADY_RUNNING": "Esta tarea ya está en curso.",
  "error.reason.JOB_APPLICATION_UPGRADE_JOBS_INVALID":
    "Las tareas de actualización de la aplicación deben iniciarse desde la mutación de actualización de la aplicación.",
  "error.reason.JOB_ARTWORK_ENCODING_SHUTTING_DOWN":
    "La codificación de ilustraciones se está deteniendo.",
  "error.reason.JOB_BACKGROUND_LIBRARY_REFRESH_TEMPORARILY_DISABLED":
    "La actualización de la biblioteca en segundo plano está desactivada temporalmente.",
  "error.reason.JOB_CUSTOM_JOB_RUN_DOES_NOT_NAME_SCRIPT":
    "La ejecución de la tarea personalizada no indica ningún script.",
  "error.reason.JOB_CUSTOM_JOB_RUN_NEEDS_ID_SCHEDULED_SCRIPT_RUN":
    "Una ejecución de tarea personalizada necesita el id del script programado que se va a ejecutar.",
  "error.reason.JOB_DISCOVERY_INCREMENTAL_REQUIRES_ACTIVE_GENERATION":
    "El descubrimiento incremental requiere una generación activa.",
  "error.reason.JOB_DISCOVERY_INCREMENTAL_REQUIRES_PREVIOUS_FINGERPRINT":
    "El descubrimiento incremental requiere una huella anterior.",
  "error.reason.JOB_EMPTYING_RECYCLE_BIN_ALREADY_RUNNING":
    "El vaciado de la papelera de reciclaje ya está en curso.",
  "error.reason.JOB_FULL_HASH_BACKFILL_SHUTTING_DOWN":
    "El relleno de hashes completos se está deteniendo.",
  "error.reason.JOB_LIBRARY_ACCESS_DENIED":
    "No tienes acceso a esta biblioteca.",
  "error.reason.JOB_LIBRARY_DELETION_JOBS_INVALID":
    "Las tareas de eliminación de bibliotecas deben iniciarse eliminando la biblioteca.",
  "error.reason.JOB_LOCATION_OPERATIONS_INVALID":
    "Las operaciones de ubicación deben iniciarse desde la mutación de operación de ubicación.",
  "error.reason.JOB_MEDIA_FILE_DELETION_JOBS_INVALID":
    "Las tareas de eliminación de archivos multimedia deben iniciarse desde la mutación de eliminación de archivos multimedia.",
  "error.reason.JOB_NO_LIBRARIES":
    "Esta tarea no tiene bibliotecas sobre las que ejecutarse.",
  "error.reason.JOB_ONLY_RUN_CONFIGURED_SCHEDULE":
    "Esta tarea solo puede ejecutarse según su programación configurada.",
  "error.reason.JOB_PATH_OUTSIDE_LIBRARY_ROOT":
    "Se rechaza restaurar esta entrada de la papelera de reciclaje porque su ruta original está fuera de las raíces de la biblioteca.",
  "error.reason.JOB_RECYCLE_BIN_BATCHES_CANNOT_INCLUDE_SAME_ITEM_MORE_ONCE":
    "Los lotes de la papelera de reciclaje no pueden incluir el mismo elemento más de una vez.",
  "error.reason.JOB_RECYCLE_BIN_BATCHES_LIMITED_ITEMS":
    "Los lotes de la papelera de reciclaje están limitados a 250 elementos.",
  "error.reason.JOB_RECYCLE_BIN_ITEM_REQUIRED":
    "Selecciona al menos un elemento de la papelera de reciclaje.",
  "error.reason.JOB_RECYCLE_ENTRY_NOT_FOUND":
    "No se encontró la entrada de la papelera.",
  "error.reason.JOB_RECYCLE_OPERATION_ALREADY_RUNNING":
    "Ya hay una operación en curso para esta entrada de la papelera de reciclaje.",
  "error.reason.JOB_RECYCLE_PURGE_JOBS_INVALID":
    "Las tareas de purga de la papelera deben iniciarse desde la mutación de la papelera de reciclaje.",
  "error.reason.JOB_RECYCLE_RESTORE_ALREADY_RUNNING":
    "Ya hay una restauración en curso para esta entrada de la papelera de reciclaje.",
  "error.reason.JOB_RECYCLE_RESTORE_ALREADY_RUNNING_ONE_SELECTED_DESTINATIONS":
    "Ya hay una restauración desde la papelera en curso para uno de los destinos seleccionados.",
  "error.reason.JOB_RECYCLE_RESTORE_JOBS_INVALID":
    "Las tareas de restauración desde la papelera deben iniciarse desde la mutación de restauración desde la papelera.",
  "error.reason.JOB_RECYCLE_RESTORE_PREVIEW_STALE":
    "La vista previa de la restauración desde la papelera está desactualizada; vuelve a revisar la opción de conflicto.",
  "error.reason.JOB_REGULAR_FILE_REQUIRED":
    "Se rechaza reemplazar el destino de la restauración porque no es un archivo normal.",
  "error.reason.JOB_REPLACE_RECYCLE_BIN_UNAVAILABLE":
    "Se rechaza reemplazar el archivo porque la papelera de reciclaje no está disponible.",
  "error.reason.JOB_RESTORE_DESTINATION_CHANGED_AFTER_CONFIRMATION":
    "El destino de la restauración cambió después de la confirmación; previsualiza y reintenta este elemento.",
  "error.reason.JOB_SCHEDULED_SCRIPT_ALREADY_RUNNING":
    "Este script programado ya está en ejecución.",
  "error.reason.JOB_SCHEDULED_SCRIPT_DISABLED":
    "Este script programado está desactivado.",
  "error.reason.JOB_SCHEDULED_SCRIPT_NO_LONGER_EXISTS":
    "Este script programado ya no existe.",
  "error.reason.JOB_SCRIPT_NOT_FOUND": "No se encontró el script.",
  "error.reason.JOB_SCRIPT_NOT_SCHEDULED_SCRIPT":
    "Este script no es un script programado.",
  "error.reason.JOB_SELECTED_RECYCLE_ENTRIES_CANNOT_SHARE_SAME_RESTORE_DESTINATION":
    "Las entradas de la papelera seleccionadas no pueden compartir el mismo destino de restauración.",
  "error.reason.JOB_SELECT_FILES_SEASONS_TITLES_REFRESH_SCORES":
    "Selecciona archivos, temporadas o títulos para actualizar las puntuaciones.",
  "error.reason.JOB_SYMLINK_REFUSED":
    "Se rechaza reemplazar el destino de la restauración porque es un enlace simbólico.",
  "error.reason.JOB_TITLE_DELETION_JOBS_INVALID":
    "Las tareas de eliminación de títulos deben iniciarse desde la mutación de eliminación de títulos.",
  "error.reason.JOB_TITLE_RENAME_JOBS_INVALID":
    "Las tareas de cambio de nombre de títulos deben iniciarse desde la mutación de cambio de nombre.",
  "error.reason.JOB_VIEW_RECYCLE_BIN_PERMISSION_DENIED":
    "No tienes permiso para ver la papelera de reciclaje.",
  "error.reason.LIBRARY_AUTOMATIC_TITLE_DISCOVERY_DEPTH_LIMIT_REACHED":
    "Se alcanzó el límite de profundidad del descubrimiento automático de títulos.",
  "error.reason.LIBRARY_BATCH_SIZE_OUT_OF_RANGE":
    "El tamaño del lote debe ser positivo.",
  "error.reason.LIBRARY_COLLECTION_DOES_NOT_BELONG_TITLE":
    "La colección no pertenece a este título.",
  "error.reason.LIBRARY_CONFIGURED_ROOT_FOLDER_INVALID":
    "Una carpeta raíz configurada no es válida.",
  "error.reason.LIBRARY_DEFAULT_LIBRARIES_CANNOT_DELETED":
    "Las bibliotecas predeterminadas no se pueden eliminar.",
  "error.reason.LIBRARY_DEFAULT_LIBRARY_NOT_FOUND":
    "Este tipo de medio no tiene biblioteca predeterminada.",
  "error.reason.LIBRARY_DEFAULT_MONITOR_TYPE_INVALID":
    "Elige una monitorización predeterminada compatible con esta biblioteca.",
  "error.reason.LIBRARY_DELETE_TARGET_NOT_FILE":
    "Se rechaza eliminar un directorio desde una eliminación de un solo archivo.",
  "error.reason.LIBRARY_DELETE_TARGET_OUTSIDE_ROOTS":
    "Se rechaza eliminar esta ruta porque está fuera de las carpetas raíz configuradas.",
  "error.reason.LIBRARY_DELETE_TARGET_PARENT_REQUIRED":
    "Se rechaza eliminar esta ruta porque no tiene directorio principal.",
  "error.reason.LIBRARY_DELETION_ALREADY_RUNNING":
    "Esta biblioteca ya se está eliminando.",
  "error.reason.LIBRARY_DESTINATION_FOLDER_CONTAINS_INDEPENDENT_UNRESOLVED_TITLE_BOUNDARY":
    "La carpeta de destino contiene un límite de título independiente o sin resolver.",
  "error.reason.LIBRARY_DESTINATION_OCCUPIED":
    "Se rechaza restaurar este archivo reciclado porque su destino está ocupado.",
  "error.reason.LIBRARY_EPISODE_FOLDER_OPTIONAL_GROUP_INVALID":
    "Grupo opcional de la carpeta de episodios no válido.",
  "error.reason.LIBRARY_EPISODE_FOLDER_PATTERN_INVALID":
    "Patrón de carpeta de episodios no válido.",
  "error.reason.LIBRARY_EPISODE_ID_REQUIRED":
    "Se requiere al menos un id de episodio.",
  "error.reason.LIBRARY_EPISODE_SELECTION_REQUIRED":
    "Se debe seleccionar al menos un episodio.",
  "error.reason.LIBRARY_EXTERNAL_SUBTITLE_NOT_FOUND":
    "No se encontró el subtítulo externo.",
  "error.reason.LIBRARY_FAILED_ATTACH_PENDING_IMPORT_FILE_SELECTED_MOVIE":
    "No se pudo vincular el archivo de importación pendiente a la película seleccionada.",
  "error.reason.LIBRARY_FAILED_BIND_PENDING_IMPORT_FILE_SELECTED_EPISODES":
    "No se pudo asociar el archivo de importación pendiente a los episodios seleccionados.",
  "error.reason.LIBRARY_FOLDER_NOT_TITLE_BOUNDARY":
    "La carpeta de destino ya contiene otras carpetas de títulos; es una carpeta organizativa, no una carpeta de título.",
  "error.reason.LIBRARY_FOLDER_OWNERSHIP_CONFLICT":
    "Los conflictos de propiedad de carpetas no se pueden asociar ni adoptar.",
  "error.reason.LIBRARY_LINKED_FOLDER_REQUIRES_EXPLICIT_OWNERSHIP_RESOLUTION_BEFORE_SCANNING":
    "La carpeta vinculada requiere resolver explícitamente su propiedad antes de escanear.",
  "error.reason.LIBRARY_LIFECYCLE_DELETION_FILE_CHANGED":
    "El archivo de la eliminación del ciclo de vida cambió; se requiere una nueva evaluación.",
  "error.reason.LIBRARY_LIFECYCLE_DELETION_FINGERPRINT_CHANGED":
    "La huella de la eliminación del ciclo de vida cambió.",
  "error.reason.LIBRARY_LIFECYCLE_DELETION_TARGETS_CHANGED":
    "Los destinos de la eliminación del ciclo de vida cambiaron; se requiere una nueva evaluación.",
  "error.reason.LIBRARY_MEDIA_FILE_NOT_FOUND":
    "No se encontró el archivo multimedia.",
  "error.reason.LIBRARY_MEDIA_IDENTITY_CONFLICTS_PROPOSED_TITLE_FOLDER":
    "La identidad de los medios entra en conflicto con la carpeta de título propuesta.",
  "error.reason.LIBRARY_MEDIA_ROOT_REQUIRED":
    "Se rechaza eliminar o restaurar este archivo porque no hay raíces de medios configuradas disponibles.",
  "error.reason.LIBRARY_NAME_REQUIRED":
    "Se requiere el nombre de la biblioteca.",
  "error.reason.LIBRARY_NO_ROOT_FOLDERS_UNAVAILABLE":
    "No hay carpetas raíz configuradas disponibles para una eliminación segura.",
  "error.reason.LIBRARY_NUMBERING_CHANGE_REQUIRES_RENAME":
    "Este título tiene archivos, así que su numeración de biblioteca solo cambia junto con el cambio de nombre que los mueve.",
  "error.reason.LIBRARY_NUMBERING_CHOICE_NOT_PENDING":
    "Esta importación pendiente no está esperando que se elija una numeración de biblioteca.",
  "error.reason.LIBRARY_NUMBERING_SWITCH_PLAN_BLOCKED":
    "Algunos archivos no se pueden mover a la nueva numeración, así que no se cambió.",
  "error.reason.LIBRARY_LAYOUT_NOT_WRITTEN":
    "No se pudo guardar la disposición de episodios de esta numeración, así que la numeración y los archivos se dejaron como estaban.",
  "error.reason.LIBRARY_NUMBERING_RESTORE_FAILED":
    "La numeración se cambió, pero no se pudo guardar su disposición de episodios ni restablecer la numeración anterior. No se movió ningún archivo.",
  "error.reason.LIBRARY_ONE_MORE_SELECTED_EPISODES_DO_NOT_BELONG_TARGET_TITLE":
    "Uno o más episodios seleccionados no pertenecen al título de destino.",
  "error.reason.LIBRARY_ONLY_PROVIDER_BACKED_DOWNLOADED_SUBTITLES_BLOCKLISTED":
    "Solo los subtítulos descargados de un proveedor se pueden añadir a la lista de bloqueo.",
  "error.reason.LIBRARY_OWNED_FOLDER_UNAVAILABLE":
    "La carpeta propia no está disponible.",
  "error.reason.LIBRARY_PATH_CANNOT_ESCAPE_ROOT":
    "La ruta no puede salir de su raíz.",
  "error.reason.LIBRARY_PATH_COMPONENT_INVALID":
    "La ruta o la plantilla de nombres contiene un componente de ruta no válido; usa solo componentes relativos y no vacíos distintos de . y ..",
  "error.reason.LIBRARY_PATH_INVALID": "La ruta debe ser absoluta.",
  "error.reason.LIBRARY_PATH_NOT_DIRECTORY":
    "La ruta de la biblioteca no es un directorio.",
  "error.reason.LIBRARY_PATH_OUTSIDE_LIBRARY_ROOT":
    "Se rechaza eliminar o restaurar esta ruta porque está fuera de las raíces de medios configuradas.",
  "error.reason.LIBRARY_PENDING_IMPORT_ALREADY_BEING_RESOLVED":
    "Esta importación pendiente ya se está resolviendo.",
  "error.reason.LIBRARY_PENDING_IMPORT_DIRECTORY_CONTAINS_NO_FILES_ATTACH":
    "El directorio de la importación pendiente no contiene archivos que vincular.",
  "error.reason.LIBRARY_PENDING_IMPORT_DOES_NOT_KNOWN_TITLE":
    "La importación pendiente no tiene un título conocido.",
  "error.reason.LIBRARY_PENDING_IMPORT_FILE_UNAVAILABLE":
    "El archivo de la importación pendiente no está disponible.",
  "error.reason.LIBRARY_PENDING_IMPORT_ID_REQUIRED":
    "Se requiere el id de la importación pendiente.",
  "error.reason.LIBRARY_PENDING_IMPORT_IGNORE_BATCH_TOO_LARGE":
    "Demasiadas importaciones pendientes para ignorarlas a la vez.",
  "error.reason.LIBRARY_PENDING_IMPORT_NOT_FOUND":
    "No se encontró la importación pendiente.",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_FOLDER_NOT_FILE_SO_CANNOT_BOUND_EPISODES":
    "La ruta de la importación pendiente es una carpeta, no un archivo, así que no se puede asociar a episodios; se borró su vínculo obsoleto con el título, así que recarga las importaciones pendientes y vuelve a vincular la carpeta a un título.",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_INVALID":
    "Falta la ruta de la importación pendiente o no es válida.",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_NOT_FILE":
    "La ruta de la importación pendiente no es un archivo.",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_NOT_FILE_DIRECTORY":
    "La ruta de la importación pendiente no es un archivo ni un directorio.",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_NO_PARENT_FOLDER":
    "La ruta de la importación pendiente no tiene carpeta principal.",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_UNAVAILABLE":
    "La ruta de la importación pendiente no está disponible.",
  "error.reason.LIBRARY_PENDING_IMPORT_REQUIRES_EXPLICIT_EPISODE_BINDING":
    "La importación pendiente requiere una asociación explícita de episodios.",
  "error.reason.LIBRARY_RECORDED_MEDIA_PATH_NO_FOLDER":
    "La ruta de medios registrada no tiene carpeta.",
  "error.reason.LIBRARY_RECORDED_MEDIA_PATH_OUTSIDE_TITLE_S_OWNED_FOLDER":
    "La ruta de medios registrada está fuera de la carpeta propia de su título.",
  "error.reason.LIBRARY_RECORDED_SUBTITLE_PATH_OUTSIDE_TITLE_S_OWNED_FOLDER":
    "La ruta de subtítulos registrada está fuera de la carpeta propia de su título.",
  "error.reason.LIBRARY_RECYCLE_BIN_PATH_UNSAFE":
    "Se rechaza reciclar este archivo porque la ruta de la papelera de reciclaje no es segura.",
  "error.reason.LIBRARY_RECYCLE_ENTRY_ID_NOT_VALID_OPAQUE_ID":
    "El id de la entrada de la papelera no es un id opaco válido.",
  "error.reason.LIBRARY_REGULAR_FILE_REQUIRED":
    "Se rechaza eliminar o restaurar este archivo porque no es un archivo normal.",
  "error.reason.LIBRARY_RENAMER_DISABLED":
    "El cambio de nombre está desactivado para este tipo de medio.",
  "error.reason.LIBRARY_RENAME_ALREADY_RUNNING":
    "Ya hay un cambio de nombre en curso para este título.",
  "error.reason.LIBRARY_RENAME_FOLDERS_OVERLAP":
    "Las carpetas de títulos seleccionadas se solapan.",
  "error.reason.LIBRARY_RENAME_PATH_OUTSIDE_ROOT":
    "La ruta propuesta para el cambio de nombre está fuera de su raíz de biblioteca.",
  "error.reason.LIBRARY_RENAME_STALE_PLAN":
    "Los archivos cambiaron después de la vista previa del cambio de nombre. Vuelve a generar la vista previa.",
  "error.reason.LIBRARY_REQUESTED_FACET_DOES_NOT_MATCH_TITLE_FACET":
    "El tipo solicitado no coincide con el tipo del título.",
  "error.reason.LIBRARY_RESOURCE_NOT_FOUND": "No se encontró la biblioteca.",
  "error.reason.LIBRARY_ROOTS_NOT_CONFIGURED":
    "No hay raíces de biblioteca configuradas para este tipo de medio.",
  "error.reason.LIBRARY_ROOT_ALREADY_ASSIGNED":
    "Esta raíz de biblioteca ya la usa otra biblioteca.",
  "error.reason.LIBRARY_ROOT_CANNOT_USED":
    "Esta raíz de biblioteca no se puede usar.",
  "error.reason.LIBRARY_ROOT_DUPLICATED":
    "Las raíces de biblioteca deben ser únicas dentro de una biblioteca.",
  "error.reason.LIBRARY_ROOT_ID_DUPLICATED":
    "La misma raíz aparece dos veces. Deja una sola entrada por raíz.",
  "error.reason.LIBRARY_ROOT_REMOVAL_MISMATCH":
    "Las raíces confirmadas para quitar ya no coinciden con lo que se guarda. Recarga la biblioteca e inténtalo de nuevo.",
  "error.reason.LIBRARY_ROOT_REMOVAL_NOT_ACKNOWLEDGED":
    "Al guardar se quitarían raíces que no se confirmaron. Recarga la biblioteca y revisa las raíces antes de guardar.",
  "error.reason.LIBRARY_ROOT_ID_REQUIRED":
    "Esa carpeta ya es una raíz de esta biblioteca. Conserva la raíz existente en lugar de volver a añadirla.",
  "error.reason.LIBRARY_ROOT_REQUIRED":
    "Las bibliotecas requieren al menos una carpeta raíz.",
  "error.reason.LIBRARY_ROOT_TITLES_BUSY":
    "Un título de una raíz que se está quitando está ocupado con un traslado o una eliminación. Inténtalo de nuevo cuando termine.",
  "error.reason.LIBRARY_SCAN_ALREADY_RUNNING":
    "Ya hay un escaneo de la biblioteca en curso.",
  "error.reason.LIBRARY_SCAN_CANCEL_UNAVAILABLE":
    "La sesión de escaneo de la biblioteca no se puede cancelar.",
  "error.reason.LIBRARY_SCAN_FOLDER_BOUNDARY_INVALID":
    "La carpeta no es un límite de título válido para escanear.",
  "error.reason.LIBRARY_SCAN_SESSION_NOT_FOUND":
    "No se encontró la sesión de escaneo de la biblioteca.",
  "error.reason.LIBRARY_SCAN_UNSUPPORTED":
    "El escaneo de la biblioteca no es compatible con este tipo.",
  "error.reason.LIBRARY_SCOPED_POLICY_DELETION_CANNOT_REMOVE_DIRECTORIES":
    "La eliminación por política con ámbito no puede quitar directorios.",
  "error.reason.LIBRARY_SELECTED_FOLDER_ORGANIZING_FOLDER_MIXED_TITLE_LAYOUT":
    "La carpeta seleccionada es una carpeta organizativa o tiene una estructura de títulos mixta; selecciona la carpeta del título que contiene sus medios.",
  "error.reason.LIBRARY_SYMLINK_REFUSED":
    "Se rechaza eliminar o restaurar este archivo porque es un enlace simbólico.",
  "error.reason.LIBRARY_TEMPLATE_BRACES_UNBALANCED":
    "La plantilla de nombres contiene una llave sin pareja.",
  "error.reason.LIBRARY_TEMPLATE_IDENTITY_TOKEN_REQUIRED":
    "La plantilla de nombres debe incluir un token de identidad.",
  "error.reason.LIBRARY_TEMPLATE_OPTIONAL_GROUP_INVALID":
    "El grupo opcional de la plantilla no es válido.",
  "error.reason.LIBRARY_TEMPLATE_REQUIRED":
    "Se requiere la plantilla de cambio de nombre.",
  "error.reason.LIBRARY_TEMPLATE_TOKEN_UNSUPPORTED":
    "La plantilla de nombres usa un token no compatible.",
  "error.reason.LIBRARY_TITLE_ALREADY_EXISTS_LIBRARY":
    "El título ya existe en esta biblioteca.",
  "error.reason.LIBRARY_TITLE_DIRECTORY_NOT_DIRECTORY":
    "El directorio del título no es un directorio.",
  "error.reason.LIBRARY_TITLE_FOLDER_OVERLAPS_ANOTHER_TITLE":
    "La carpeta del título se solapa con otro título; se rechaza eliminar los medios.",
  "error.reason.LIBRARY_TITLE_IDENTITY_REQUIRED":
    "Se requiere una identidad de título.",
  "error.reason.LIBRARY_TITLE_ID_RENAME_REQUEST_DUPLICATED":
    "Id de título duplicado en la solicitud de cambio de nombre.",
  "error.reason.LIBRARY_TITLE_LIBRARY_SCAN_ONLY_SUPPORTED_EPISODIC_TITLES":
    "El escaneo de biblioteca por título solo es compatible con títulos episódicos.",
  "error.reason.LIBRARY_TITLE_NO_OWNED_FOLDER":
    "El título no tiene carpeta propia.",
  "error.reason.LIBRARY_TITLE_NO_RECORDED_MEDIA":
    "El título no tiene medios registrados.",
  "error.reason.LIBRARY_TITLE_REQUIRED":
    "Se requiere al menos un título para cambiar el nombre.",
  "error.reason.LIBRARY_UNCLOSED_EPISODE_FOLDER_TOKEN":
    "Token de carpeta de episodios sin cerrar.",
  "error.reason.LIST_ACCOUNT_DISABLED": "La cuenta está desactivada.",
  "error.reason.LIST_ACCOUNT_LINK_NOT_FOUND":
    "No se encontró el vínculo de la cuenta de listas.",
  "error.reason.LIST_ACCOUNT_NOT_FOUND": "No se encontró la cuenta de listas.",
  "error.reason.LIST_ADD_SEARCH_NEED_TITLE_MANAGEMENT_PERMISSION":
    "Añadir y buscar requieren el permiso de gestión de títulos.",
  "error.reason.LIST_COULD_NOT_START_ACCOUNT_LINK":
    "No se pudo iniciar la vinculación de la cuenta.",
  "error.reason.LIST_DEPARTURE_CHANGES_NEED_TITLE_MANAGEMENT_PERMISSION":
    "Los cambios de salida requieren el permiso de gestión de títulos.",
  "error.reason.LIST_EXCLUSION_NOT_FOUND":
    "No se encontró la exclusión de la lista.",
  "error.reason.LIST_OWNER_DISABLED":
    "El propietario de la lista está desactivado.",
  "error.reason.LIST_OWNER_NOT_FOUND":
    "No se encontró el propietario de la lista.",
  "error.reason.LIST_PERSONAL_LISTS_NOT_ALLOWED_MEMBER":
    "Las listas personales no están permitidas para este miembro.",
  "error.reason.LIST_PROVIDER_NOT_FOUND":
    "No se encontró el proveedor de la lista.",
  "error.reason.LIST_SUBSCRIPTION_CHANGED_NOT_FOUND":
    "La cuenta de esta lista cambió durante la solicitud. Actualiza la página y vuelve a intentarlo.",
  "error.reason.LIST_SUBSCRIPTION_NOT_FOUND":
    "No se encontró la suscripción a la lista.",
  "error.reason.LIST_TITLE_NOT_FOUND": "No se encontró el título.",
  "error.reason.LIST_USER_NOT_FOUND": "No se encontró el usuario.",
  "error.reason.LOCATION_CATALOG_CANNOT_MAP_FILE_OUTSIDE_RECORDED_FOLDER":
    "El catálogo no puede asignar un archivo fuera de la carpeta registrada del título. Corrige primero la asignación de su carpeta.",
  "error.reason.LOCATION_CATALOG_PATH_AMBIGUOUS":
    "La ruta del catálogo de este título es ambigua. Corrige la asignación de su carpeta antes de moverlo.",
  "error.reason.LOCATION_CONFIRMED_PLAN_NO_INSTRUCTIONS_TITLE":
    "El plan confirmado no tiene instrucciones para este título.",
  "error.reason.LOCATION_COULD_NOT_COMPARE":
    "No se pudieron comparar los archivos. Comprueba que se puedan leer e inténtalo de nuevo; se conservó el origen.",
  "error.reason.LOCATION_DESTINATION_CHANGED_DURING_COMPARISON":
    "El destino cambió durante la comparación. Se conservó el origen; inténtalo de nuevo cuando los archivos dejen de cambiar.",
  "error.reason.LOCATION_DESTINATION_COPY_NO_LONGER_HOLDS_CONTENT_MOVE_PROVED_IDENTICAL_SOURCE":
    "La copia de destino ya no contiene el contenido que este traslado comprobó idéntico al origen. Se conservó el origen; reintenta para volver a comparar los archivos.",
  "error.reason.LOCATION_DESTINATION_NO_SPACE":
    "El destino no tiene suficiente espacio libre para este archivo. Se conservó el origen; libera espacio allí e inténtalo de nuevo.",
  "error.reason.LOCATION_DESTINATION_OCCUPIED":
    "La ruta de preparación del destino está ocupada por un archivo que este traslado no escribió. Se conservaron ambos archivos; mueve o quita ese archivo e inténtalo de nuevo.",
  "error.reason.LOCATION_DESTINATION_PERMISSION_DENIED":
    "Scryer no tiene permiso para escribir este archivo en el destino. Se conservó el origen; revisa los permisos de la carpeta e inténtalo de nuevo.",
  "error.reason.LOCATION_DESTINATION_REQUIRED":
    "Elige una biblioteca o raíz de destino.",
  "error.reason.LOCATION_DESTINATION_TITLE_NOT_FOUND":
    "No se encontró el título de destino.",
  "error.reason.LOCATION_EXISTING_PATH_NOT_REGULAR_FILE":
    "Una ruta existente no es un archivo normal. Resuelve la ruta en conflicto e inténtalo de nuevo; se conservó el origen.",
  "error.reason.LOCATION_FILE_CHANGED_BEFORE_SOURCE_CLEANUP":
    "Un archivo cambió antes de la limpieza del origen. Se conservó el origen; reintenta para volver a compararlo.",
  "error.reason.LOCATION_FILE_CHANGED_WHILE_BEING_COMPARED":
    "Un archivo cambió mientras se comparaba. Se conservó el origen; inténtalo de nuevo cuando los archivos dejen de cambiar.",
  "error.reason.LOCATION_FILE_CHANGED_WHILE_HASHING":
    "El archivo cambió mientras se calculaba su hash.",
  "error.reason.LOCATION_FOLDER_ALREADY_OWNED_TITLE":
    "La carpeta ya pertenece a otro título; elige intercambiar o tomar el control.",
  "error.reason.LOCATION_FOLDER_NOT_INSIDE_ROOT_LIBRARY":
    "La carpeta no está dentro de una raíz de esta biblioteca.",
  "error.reason.LOCATION_FOLDER_NOT_OWNED_ANOTHER_TITLE":
    "La carpeta no pertenece a otro título, así que esta resolución no se aplica.",
  "error.reason.LOCATION_FOLDER_NOT_TITLE_BOUNDARY":
    "La carpeta es una raíz de biblioteca, no una carpeta de título.",
  "error.reason.LOCATION_FOLDER_PATH_REQUIRED":
    "Se requiere la ruta de la carpeta.",
  "error.reason.LOCATION_FULL_HASH_BACKFILL_ALREADY_RUNNING":
    "El relleno de hashes completos ya está en curso.",
  "error.reason.LOCATION_FULL_HASH_BACKFILL_CANCELLED":
    "Se canceló el relleno de hashes completos.",
  "error.reason.LOCATION_LIBRARY_NOT_FOUND": "No se encontró la biblioteca.",
  "error.reason.LOCATION_LIBRARY_ROOT_NOT_FOUND":
    "No se encontró la raíz de la biblioteca.",
  "error.reason.LOCATION_MERGE_TITLE_INTO_BLOCKED":
    "La fusión de estos títulos está bloqueada.",
  "error.reason.LOCATION_MERGE_UNAVAILABLE":
    "La fusión no tiene una asignación de identidad válida.",
  "error.reason.LOCATION_MORE_ONE_CATALOG_RECORD_WOULD_POINT":
    "Más de un registro del catálogo apuntaría a la misma ruta. Resuelve ese conflicto del catálogo antes de confirmar el traslado manual.",
  "error.reason.LOCATION_OPERATION_NOT_FOUND":
    "No se encontró la operación de ubicación.",
  "error.reason.LOCATION_OPERATION_SOURCE_LIBRARIES_UNAVAILABLE":
    "Las bibliotecas de origen de la operación de ubicación no están disponibles.",
  "error.reason.LOCATION_OPERATION_STILL_RUNNING":
    "Esta operación de ubicación sigue en curso; cancélala o espera a que se detenga primero.",
  "error.reason.LOCATION_OWNERSHIP_BUSY":
    "Una operación de ubicación es ahora propietaria de estos elementos.",
  "error.reason.LOCATION_PATH_COMPONENT_INVALID":
    "La carpeta no debe contener componentes . ni ..",
  "error.reason.LOCATION_PATH_NOT_FOUND": "No se encontró la ruta.",
  "error.reason.LOCATION_PATH_OUTSIDE_LIBRARY_ROOT":
    "La carpeta seleccionada se resuelve fuera de su raíz de biblioteca.",
  "error.reason.LOCATION_RECORDED_FOLDER_LIBRARY_ROOT_NOT_FOLDER_SWAP":
    "La carpeta registrada del título es una raíz de biblioteca, no una carpeta que intercambiar; toma el control de la carpeta en su lugar.",
  "error.reason.LOCATION_RECOVERY_ALREADY_RUNNING":
    "La recuperación ya está en curso.",
  "error.reason.LOCATION_RECOVERY_COMMIT_RECEIPT_REQUIRED":
    "La recuperación ya se confirmó; un recibo que falta no puede autorizar otra copia.",
  "error.reason.LOCATION_RECOVERY_CONTENT_DISCOVERY_LIMIT_REACHED":
    "Se alcanzó el límite de detección de contenido.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_ANCESTOR_NOT_FOUND":
    "No existe ninguna de las carpetas superiores del destino de recuperación.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_BOUNDARY_INVALID":
    "El destino de la recuperación no es una carpeta de título válida.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_CHANGED":
    "El destino cambió durante la detección de contenido.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_CLAIM_FAILED":
    "No se pudo reclamar el destino; se conservaron los archivos originales y los preparados.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_CONTENT_MISMATCH":
    "El contenido del destino no coincide; se conservaron ambos archivos.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_HASH_AMBIGUOUS":
    "Varios archivos de destino coinciden con el hash del origen que falta.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_HASH_NOT_FOUND":
    "Ningún archivo de destino coincide con el hash del contenido completo del origen que falta.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_NAME_SIZE_AMBIGUOUS":
    "Más de un archivo de destino tiene el nombre y el tamaño del origen que falta.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_NAME_SIZE_NOT_FOUND":
    "Ningún archivo de destino tiene el nombre y el tamaño del origen que falta.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_INVENTORY_LIMIT_REACHED":
    "Se superó el límite del inventario del destino generado.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_NOT_FOUND":
    "El plan de recuperación no tiene destino.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_OUTSIDE_LIBRARY":
    "El destino está fuera de la biblioteca del título.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_OWNERSHIP_CONFLICT":
    "Otro título es propietario de una carpeta de destino que se solapa.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_PARENT_NOT_DIRECTORY":
    "La carpeta principal del destino de la recuperación no es un directorio.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_PARENT_REQUIRED":
    "El destino no tiene carpeta principal.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_PATH_INVALID":
    "Los destinos de los archivos de la recuperación colisionan o salen de la carpeta del título.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_RECORD_CONFLICT":
    "Un destino ya está asociado a otro registro de medios.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_ROOT_UNPROVEN":
    "No hay ninguna raíz de destino comprobada.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_UNPROVEN":
    "No hay ningún destino comprobado.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_UNRELATED_CONTENT":
    "El destino generado contiene contenido no relacionado; la propiedad sigue sin resolverse.",
  "error.reason.LOCATION_RECOVERY_DOT_SEGMENT_PATH_FORBIDDEN":
    "La recuperación no sigue rutas con segmentos de punto.",
  "error.reason.LOCATION_RECOVERY_FILE_IDENTITY_UNAVAILABLE":
    "La identidad del sistema de archivos no está disponible.",
  "error.reason.LOCATION_RECOVERY_FILE_IDENTITY_UNSUPPORTED":
    "La identidad del sistema de archivos no es compatible.",
  "error.reason.LOCATION_RECOVERY_FILE_NOT_IN_PLAN":
    "El archivo de la recuperación no está en el plan guardado.",
  "error.reason.LOCATION_RECOVERY_FILE_OWNERSHIP_CONFLICT":
    "Otro título rastrea un archivo de origen o de destino.",
  "error.reason.LOCATION_RECOVERY_FOLDER_DISCOVERY_LIMIT_REACHED":
    "Se alcanzó el límite de detección de carpetas; no hay reparación automática.",
  "error.reason.LOCATION_RECOVERY_FOLDER_IDENTITY_AMBIGUOUS":
    "Varias carpetas identifican este título.",
  "error.reason.LOCATION_RECOVERY_FOLDER_IDENTITY_CHANGED":
    "La identidad exacta de la carpeta cambió; la propiedad sigue sin resolverse.",
  "error.reason.LOCATION_RECOVERY_FOLDER_OWNERSHIP_UNPROVEN":
    "Ningún medio ni carpeta con ID exacto establece la propiedad.",
  "error.reason.LOCATION_RECOVERY_FOLDER_TITLE_IDENTITY_MISMATCH":
    "La identidad de la carpeta rastreada contradice el título.",
  "error.reason.LOCATION_RECOVERY_FULL_HASH_REQUIRED":
    "Falta el hash completo.",
  "error.reason.LOCATION_RECOVERY_GENERATED_DESTINATION_IDENTITY_MISMATCH":
    "El destino generado no es la carpeta registrada de esta recuperación.",
  "error.reason.LOCATION_RECOVERY_GENERATED_DESTINATION_NOT_DIRECTORY":
    "El destino generado no es un directorio.",
  "error.reason.LOCATION_RECOVERY_GENERATED_DESTINATION_UNCLAIMED":
    "El destino generado ya existe sin pruebas de propiedad.",
  "error.reason.LOCATION_RECOVERY_IDENTITY_EVIDENCE_CONFLICT":
    "Las pruebas de identidad de la carpeta son contradictorias.",
  "error.reason.LOCATION_RECOVERY_IDENTITY_SIDECAR_INVALID":
    "El archivo auxiliar de identidad no es compatible o es demasiado grande.",
  "error.reason.LOCATION_RECOVERY_INDEPENDENT_COPY_REQUIRED":
    "La recuperación requiere una copia de destino independiente, no un enlace duro.",
  "error.reason.LOCATION_RECOVERY_MEDIA_NOT_LOOSE_AT_ANCESTOR":
    "Los medios no están sueltos en la carpeta ascendiente dañada.",
  "error.reason.LOCATION_RECOVERY_MEDIA_PARENT_REQUIRED":
    "Los medios no tienen carpeta principal.",
  "error.reason.LOCATION_RECOVERY_NATIVE_ABSOLUTE_PATH_REQUIRED":
    "La recuperación requiere una ruta absoluta nativa del sistema de archivos.",
  "error.reason.LOCATION_RECOVERY_OWNERSHIP_CHANGED":
    "La propiedad del título cambió; se conservan los originales.",
  "error.reason.LOCATION_RECOVERY_PATH_UNAVAILABLE":
    "La ruta de la recuperación no está disponible.",
  "error.reason.LOCATION_RECOVERY_PLAN_NOT_FOUND":
    "No se encontró el plan de recuperación.",
  "error.reason.LOCATION_RECOVERY_PLAN_UNSUPPORTED":
    "Plan de recuperación no compatible.",
  "error.reason.LOCATION_RECOVERY_RECYCLE_STORAGE_OVERLAP":
    "El destino de la recuperación se solapa con el almacenamiento de reciclaje configurado.",
  "error.reason.LOCATION_RECOVERY_REGULAR_FILE_REQUIRED":
    "La recuperación requiere un archivo normal.",
  "error.reason.LOCATION_RECOVERY_REPARSE_POINT_FORBIDDEN":
    "La recuperación no sigue puntos de reanálisis.",
  "error.reason.LOCATION_RECOVERY_ROOTS_CHANGED":
    "Las raíces de la biblioteca cambiaron; la recuperación necesita un plan nuevo.",
  "error.reason.LOCATION_RECOVERY_ROOTS_REQUIRED":
    "La biblioteca del título no tiene raíces configuradas.",
  "error.reason.LOCATION_RECOVERY_ROOT_CORRUPTION_REQUIRED":
    "La propiedad del título no es un caso de raíz dañada.",
  "error.reason.LOCATION_RECOVERY_ROOT_NOT_FOUND":
    "La raíz de biblioteca de esta recuperación ya no está configurada.",
  "error.reason.LOCATION_RECOVERY_SELECTED_ROOT_NOT_FOUND":
    "No se encontró la raíz seleccionada.",
  "error.reason.LOCATION_RECOVERY_SELECTED_ROOT_OUTSIDE_ANCESTOR":
    "La raíz seleccionada no está por debajo de la carpeta ascendiente dañada.",
  "error.reason.LOCATION_RECOVERY_SOURCE_AND_DESTINATION_NOT_FOUND":
    "Faltan tanto el origen como el destino.",
  "error.reason.LOCATION_RECOVERY_SOURCE_CHANGED":
    "El origen cambió durante la verificación.",
  "error.reason.LOCATION_RECOVERY_SOURCE_CONTENT_PROOF_REQUIRED":
    "El origen que falta no tiene prueba de contenido completo.",
  "error.reason.LOCATION_RECOVERY_SOURCE_FILENAME_REQUIRED":
    "El nombre de archivo de origen no está disponible.",
  "error.reason.LOCATION_RECOVERY_SOURCE_FULL_HASH_REQUIRED":
    "El origen que falta no tiene un hash completo acreditado.",
  "error.reason.LOCATION_RECOVERY_SOURCE_LOCATION_UNPROVEN":
    "El origen rastreado no está en la carpeta comprobada ni suelto en la carpeta ascendiente dañada.",
  "error.reason.LOCATION_RECOVERY_SOURCE_PARENT_UNAVAILABLE":
    "La carpeta principal del origen no está disponible.",
  "error.reason.LOCATION_RECOVERY_SYMLINK_FORBIDDEN":
    "La recuperación no sigue enlaces simbólicos.",
  "error.reason.LOCATION_RECOVERY_TITLE_CHANGED":
    "El título cambió durante la recuperación; se conservaron las asignaciones originales.",
  "error.reason.LOCATION_RECOVERY_TITLE_NOT_FOUND": "No se encontró el título.",
  "error.reason.LOCATION_RECOVERY_TRACKED_MEDIA_CHANGED":
    "Los medios rastreados cambiaron; se conservan los originales.",
  "error.reason.LOCATION_RELATED_MEDIA_FILE_COULD_NOT_TRANSFERRED":
    "No se pudo transferir el archivo multimedia relacionado. Se conservaron sus archivos complementarios.",
  "error.reason.LOCATION_RELATED_MEDIA_TRANSFER_INTERRUPTED":
    "Se interrumpió la transferencia de los medios relacionados. Se conservó el origen.",
  "error.reason.LOCATION_ROOT_MOVE_SPANS_ONE_LIBRARY":
    "El traslado de una raíz abarca una sola biblioteca; elige una biblioteca de destino para una selección que abarque varias.",
  "error.reason.LOCATION_ROOT_NEW_PATH_REQUIRED":
    "Elige una ruta nueva para esta raíz.",
  "error.reason.LOCATION_ROOT_NOT_FOUND":
    "Esta carpeta raíz no es una raíz configurada de la biblioteca.",
  "error.reason.LOCATION_SELECTED_FOLDER_OVERLAPS_ANOTHER_TITLE_S_FOLDER":
    "La carpeta seleccionada se solapa con la carpeta de otro título; no se cambió ninguna propiedad.",
  "error.reason.LOCATION_SELECTION_NOTHING_MOVE":
    "Esta selección no tiene nada que mover.",
  "error.reason.LOCATION_SET_ASIDE_SOURCE_NOT_PUT_BACK":
    "Una limpieza apartó el origen para distinguirlo de su copia y no se pudo devolver a su propio nombre. Se conserva donde se apartó y no se eliminó nada.",
  "error.setAsideSourceKeptNamed":
    "Una limpieza apartó el origen para distinguirlo de su copia y no se pudo devolver a su propio nombre. Se conserva en {{leftBehindPath}} y no se eliminó nada.",
  "error.reason.LOCATION_SOURCE_CHANGED_BEFORE_CLEANUP":
    "El origen cambió antes de la limpieza; se conservó.",
  "error.reason.LOCATION_SOURCE_CHANGED_DURING_FILE_PLACEMENT":
    "El origen cambió durante la colocación del archivo.",
  "error.reason.LOCATION_SOURCE_CHANGED_DURING_TRANSFER":
    "El origen cambió durante la transferencia. Se conservó; inténtalo de nuevo cuando el archivo deje de cambiar.",
  "error.reason.LOCATION_SOURCE_DESTINATION_CHANGED_BEFORE_CLEANUP":
    "El origen o el destino cambiaron antes de la limpieza.",
  "error.reason.LOCATION_SOURCE_DESTINATION_SAME_PATH":
    "El origen y el destino son la misma ruta.",
  "error.reason.LOCATION_STALE_PLAN":
    "El plan cambió. Vuelve a previsualizarlo.",
  "error.reason.LOCATION_TITLE_OWNS_NO_FOLDER_SWAP":
    "Este título no tiene ninguna carpeta que intercambiar; toma el control de la carpeta en su lugar.",
  "error.reason.LOCATION_TITLE_SELECTION_REQUIRED":
    "Selecciona al menos un título para mover.",
  "error.reason.LOCATION_TRANSFERRED_FILE_NEEDS_VERIFIED_AGAIN_BEFORE_CATALOG_ENTRY_UPDATED":
    "El archivo transferido debe verificarse de nuevo antes de poder actualizar su entrada del catálogo.",
  "error.reason.LOCATION_TRANSFERRED_FILE_NOT_FINISHED_VERIFICATION":
    "El archivo transferido no ha terminado la verificación. Su entrada del catálogo no se modificó.",
  "error.reason.LOCATION_UNPROVEN_LINK_NOT_REMOVED":
    "No se pudo comprobar que un enlace creado en el destino fuera el origen ni se pudo quitar, así que sigue ahí. Se conservó el origen; revisa esa ruta antes de volver a intentarlo.",
  "error.reason.LOCATION_VERIFICATION_FAILED":
    "Falló la verificación del archivo transferido.",
  "error.reason.LOCATION_VERIFICATION_MISMATCH":
    "El destino no superó la verificación.",
  "error.reason.LIFECYCLE_RULE_DELETE_HAS_ACTION_HISTORY":
    "Esta regla ya ha ejecutado acciones en tu biblioteca, y eliminarla borraría el registro de lo que hizo. Ponla en Desactivada en su lugar: la regla se detiene de inmediato y se conserva su historial.",
  "error.reason.LIFECYCLE_FILE_COVERAGE_AMBIGUOUS":
    "Cobertura de archivos del ciclo de vida ambigua.",
  "error.reason.LIFECYCLE_ARM_COUNT_MISMATCH":
    "El número de candidatos cambió. Revisa el número actual antes de armar.",
  "error.reason.LIFECYCLE_CHILD_DELETION_SUBJECT_REQUIRED":
    "La eliminación de elementos hijos requiere un episodio o una temporada.",
  "error.reason.LIFECYCLE_RULE_DELETE_HAS_ACTIVE_CANDIDATES":
    "Esta regla está siguiendo títulos ahora mismo, y eliminarla los descartaría sin dejar rastro. Ponla en Desactivada en su lugar, o borra primero los candidatos.",
  "error.reason.LIFECYCLE_DELETE_FILES_UNMONITOR_STEP_MISMATCH":
    "DeleteFiles tiene un requisito previo de Unmonitor incompatible.",
  "error.reason.LIFECYCLE_DELETE_FILES_UNMONITOR_STEP_MISSING":
    "DeleteFiles requiere un paso Unmonitor anterior.",
  "error.reason.LIFECYCLE_EXCLUSION_NOT_FOUND":
    "No se encontró la exclusión del ciclo de vida.",
  "error.reason.LIFECYCLE_FIELD_REQUIRED": "Un campo obligatorio está vacío.",
  "error.reason.LIFECYCLE_FILE_OWNERSHIP_CHANGED":
    "La propiedad de los archivos del ciclo de vida cambió.",
  "error.reason.LIFECYCLE_FILE_TARGETS_CHANGED":
    "Los archivos de destino del ciclo de vida cambiaron; se requiere otra evaluación.",
  "error.reason.LIFECYCLE_GRACE_PERIOD_INVALID":
    "El periodo de gracia debe ser de cero días o más.",
  "error.reason.LIFECYCLE_GRACE_PERIOD_OUT_OF_RANGE":
    "El periodo de gracia debe ser como máximo de 3650 días (diez años).",
  "error.reason.LIFECYCLE_MOVIE_HAS_NO_EPISODES":
    "Los títulos de películas no tienen inventario de episodios.",
  "error.reason.LIFECYCLE_PERSON_TARGETING_PERMISSION_REQUIRED":
    "Esta regla lee datos sobre personas concretas, así que guardarla requiere permiso para gestionar permisos. Pide a un administrador que la guarde, o reescribe la regla sin esos datos.",
  "error.reason.LIFECYCLE_PREVIEW_TITLE_LIMIT_EXCEEDED":
    "La vista previa acepta como máximo 50 títulos.",
  "error.reason.LIFECYCLE_PREVIEW_SUBJECT_COUNT_OUT_OF_RANGE":
    "La vista previa requiere entre uno y cincuenta sujetos.",
  "error.reason.LIFECYCLE_PREVIEW_SUBJECT_OUTSIDE_LIBRARIES":
    "El sujeto de la vista previa falta, está fuera de las bibliotecas de la regla o no pertenece a los títulos y el ámbito seleccionados.",
  "error.reason.LIFECYCLE_RULE_CHANGED_WHILE_CONFIRMING":
    "La regla cambió durante la confirmación; revísala de nuevo antes de armar la eliminación.",
  "error.reason.LIFECYCLE_ARM_CONFIRMATION_STALE":
    "La configuración de la regla debe revisarse de nuevo antes de armar la eliminación; vuelve a abrir la confirmación.",
  "error.reason.LIFECYCLE_RULE_EVALUATION_FAILED":
    "Falló la evaluación de la regla.",
  "error.reason.LIFECYCLE_RULE_COMPILE_FAILED":
    "La regla del ciclo de vida no se pudo compilar.",
  "error.reason.LIFECYCLE_RULE_SET_NOT_FOUND":
    "No se encontró el conjunto de reglas del ciclo de vida.",
  "error.reason.LIFECYCLE_SYSTEM_RULE_READ_ONLY":
    "Esta regla viene incluida con Scryer y no se puede editar. Se puede ver y se puede cambiar su estado.",
  "error.reason.LIFECYCLE_SYSTEM_RULE_DELETE_REFUSED":
    "Esta regla viene incluida con Scryer y no se puede eliminar. Ponla en Desactivada en su lugar.",
  "error.reason.LIFECYCLE_SYSTEM_RULE_RENAME_REFUSED":
    "Esta regla viene incluida con Scryer y no se puede renombrar.",
  "error.reason.LIFECYCLE_RULE_SOURCE_INVALID":
    "El código fuente de la regla del ciclo de vida no es válido.",
  "error.reason.LIFECYCLE_RULE_HAS_NO_EFFECT":
    "La acción de esta regla nunca cambia nada, así que solo puede ejecutarse como simulación.",
  "error.reason.LIFECYCLE_RULE_VALIDATION_FAILED":
    "Falló la validación de la regla.",
  "error.reason.LIFECYCLE_SEQUENCE_STEP_PARAMETERS_INVALID":
    "Los parámetros del paso de la secuencia del ciclo de vida no son válidos.",
  "error.reason.LIFECYCLE_SUBJECT_ID_REQUIRED":
    "Se requiere el ID del sujeto del ciclo de vida.",
  "error.reason.LIFECYCLE_SUBJECT_KIND_INVALID":
    "Tipo de sujeto del ciclo de vida no válido.",
  "error.reason.LIFECYCLE_SUBJECT_NOT_FOUND":
    "No se encontró el sujeto del ciclo de vida, o ya no pertenece a este título.",
  "error.reason.LIFECYCLE_CANDIDATE_TITLE_MISMATCH":
    "La identidad del candidato a dejar de monitorizar del ciclo de vida no coincide con su título.",
  "error.reason.MEDIA_ANALYSIS_INVALID":
    "El resultado del análisis de medios no es válido.",
  "error.reason.MEDIA_ARTWORK_WORKER_COUNT_INVALID":
    "El número de trabajadores de ilustraciones debe ser dos o cuatro.",
  "error.reason.MEDIA_CACHED_AVIF_INVALID":
    "El codificador de JPEG en caché devolvió un AVIF no válido.",
  "error.reason.MEDIA_CACHED_IMAGE_NOT_JPEG":
    "La imagen en caché no es un JPEG.",
  "error.reason.MEDIA_CACHED_JPEG_DECODE_FAILED":
    "No se pudo decodificar el JPEG en caché.",
  "error.reason.MEDIA_CACHED_JPEG_DIMENSIONS_INVALID":
    "Tamaño del JPEG en caché o ancho de destino no válido.",
  "error.reason.MEDIA_CACHED_JPEG_KIND_UNSUPPORTED":
    "Tipo de JPEG en caché no compatible.",
  "error.reason.MEDIA_CACHED_JPEG_TOO_LARGE":
    "El JPEG en caché supera el límite de tamaño de origen.",
  "error.reason.MEDIA_CLAIM_EXTENSION_NOT_FUTURE":
    "La extensión de la reclamación debe estar en el futuro.",
  "error.reason.MEDIA_CLAIM_EXTENSION_NOT_LONGER":
    "La extensión de la reclamación debe alargar una concesión finita vigente.",
  "error.reason.MEDIA_COLLECTION_NOT_FOUND": "No se encontró la colección.",
  "error.reason.MEDIA_COLLECTION_UPDATE_EMPTY":
    "Se debe indicar al menos un campo de la colección.",
  "error.reason.MEDIA_DESTINATION_LIBRARY_NOT_FOUND":
    "No se encontró la biblioteca de destino.",
  "error.reason.MEDIA_DISC_ANALYSIS_REQUIRES_REVIEW_BEFORE_EPISODES_MADE_AVAILABLE":
    "El análisis del disco requiere revisión antes de que los episodios puedan estar disponibles.",
  "error.reason.MEDIA_DISC_EPISODE_MAPPINGS_REQUIRE_ISO_IMAGE":
    "Las asignaciones de episodios del disco requieren una imagen ISO.",
  "error.reason.MEDIA_DISC_EPISODE_MAPPING_DUPLICATE":
    "Asignación de episodio del disco duplicada.",
  "error.reason.MEDIA_DISC_EPISODE_MAPPING_INVALID":
    "Asignación de episodio del disco no válida o incompleta.",
  "error.reason.MEDIA_DISC_EPISODE_MAPPING_LIMIT_EXCEEDED":
    "Se superó el límite de asignaciones de episodios del disco.",
  "error.reason.MEDIA_DISC_EPISODE_TITLE_MISMATCH":
    "El episodio del disco pertenece a otro título o ya no existe.",
  "error.reason.MEDIA_DISC_SELECTION_REQUIRES_ISO_IMAGE":
    "La selección del disco requiere una imagen ISO.",
  "error.reason.MEDIA_DISC_TITLE_RUNTIME_SECONDS_IMPLAUSIBLE_EPISODE":
    "La duración de un título del disco no es verosímil para el episodio al que está asignado.",
  "error.reason.MEDIA_EACH_EPISODE_DISTINCT_PLAYBACK_TITLE_OCCUR_ONLY_ONE_MAPPING":
    "Cada episodio y cada título de reproducción distinto solo pueden aparecer en una asignación.",
  "error.reason.MEDIA_EPISODE_MAPPINGS_REQUIRE_SERIES_TITLE":
    "Las asignaciones de episodios requieren un título de serie.",
  "error.reason.MEDIA_EPISODE_NOT_FOUND": "No se encontró el episodio.",
  "error.reason.MEDIA_EPISODE_UPDATE_EMPTY":
    "Se debe indicar al menos un campo del episodio.",
  "error.reason.MEDIA_EXTERNAL_ID_AMBIGUOUS":
    "Los ids externos ya corresponden a varios títulos.",
  "error.reason.MEDIA_FACET_LIBRARY_NOT_FOUND":
    "No se encontró la biblioteca del tipo.",
  "error.reason.MEDIA_FILE_NOT_FOUND": "No se encontró el archivo multimedia.",
  "error.reason.MEDIA_FILE_OWNERSHIP_CHANGED":
    "La propiedad del archivo multimedia cambió.",
  "error.reason.MEDIA_IMAGE_DECODE_FAILED": "No se pudo decodificar la imagen.",
  "error.reason.MEDIA_IMAGE_DIMENSIONS_EMPTY":
    "Las dimensiones de la imagen no pueden ser cero.",
  "error.reason.MEDIA_IMAGE_DIMENSIONS_TOO_LARGE":
    "Esta imagen tiene más píxeles de los permitidos para una ilustración.",
  "error.reason.MEDIA_IMAGE_FORMAT_DETECTION_FAILED":
    "No se pudo detectar el formato de la imagen.",
  "error.reason.MEDIA_IMAGE_FORMAT_UNSUPPORTED":
    "Formato de imagen no compatible.",
  "error.reason.MEDIA_IMAGE_NO_RECOGNIZED_DISC_TITLES":
    "La imagen no tiene títulos de disco reconocidos.",
  "error.reason.MEDIA_IMAGE_PROXY_CONTENT_TYPE_MISMATCH":
    "Los bytes de la respuesta del proxy de imágenes no coinciden con su tipo de contenido de imagen.",
  "error.reason.MEDIA_IMAGE_PROXY_CONTENT_TYPE_UNSUPPORTED":
    "Tipo de contenido del proxy de imágenes no compatible.",
  "error.reason.MEDIA_IMAGE_PROXY_RESPONSE_TOO_LARGE":
    "La respuesta del proxy de imágenes es demasiado grande.",
  "error.reason.MEDIA_IMAGE_PROXY_SOURCE_UNAPPROVED":
    "Origen del proxy de imágenes no aprobado.",
  "error.reason.MEDIA_IMAGE_SOURCE_REJECTED":
    "El origen de la imagen no superó la validación de URL HTTP pública.",
  "error.reason.MEDIA_LIBRARY_NOT_FOUND": "No se encontró la biblioteca.",
  "error.reason.MEDIA_LIBRARY_PATH_NOT_DIRECTORY":
    "La ruta de la biblioteca debe ser un directorio.",
  "error.reason.MEDIA_LIBRARY_PATH_UNAVAILABLE":
    "Error en la ruta de la biblioteca.",
  "error.reason.MEDIA_LIBRARY_ROOT_ALREADY_CONFIGURED":
    "Esta raíz de biblioteca ya está configurada.",
  "error.reason.MEDIA_LIBRARY_ROOT_NOT_FOUND":
    "No se encontró la raíz de la biblioteca.",
  "error.reason.MEDIA_LIBRARY_ROOT_ID_REQUIRED":
    "Esa carpeta ya es una raíz de esta biblioteca. Conserva la raíz existente en lugar de volver a añadirla.",
  "error.reason.MEDIA_LIBRARY_ROOT_PATH_EMPTY":
    "La ruta de una raíz de biblioteca no puede estar vacía.",
  "error.reason.MEDIA_LIBRARY_ROOT_REFERENCED":
    "La raíz de la biblioteca no se puede quitar mientras haya títulos que la referencien.",
  "error.reason.MEDIA_LIFECYCLE_CLAIM_NOT_LIVE":
    "La reclamación del ciclo de vida ya no está vigente.",
  "error.reason.MEDIA_LIST_ACCOUNT_NOT_FOUND":
    "No se encontró la cuenta de listas.",
  "error.reason.MEDIA_LIST_EXCLUSION_NOT_FOUND":
    "No se encontró la exclusión de la lista.",
  "error.reason.MEDIA_LIST_MOVIE_SELECTION_MISSING":
    "Falta la selección de película de la lista.",
  "error.reason.MEDIA_LIST_SUBSCRIPTION_NOT_FOUND":
    "No se encontró la suscripción a la lista.",
  "error.reason.MEDIA_LOCATION_OPERATION_NOT_FOUND":
    "No se encontró la operación de ubicación.",
  "error.reason.MEDIA_MAPPED_DISC_TITLE_INCOMPLETE_UNSUPPORTED_ANALYSIS":
    "Un título de disco asignado tiene un análisis incompleto o no compatible.",
  "error.reason.MEDIA_MAPPED_DISC_TITLE_NO_ESTABLISHED_RUNTIME":
    "Un título de disco asignado no tiene una duración establecida.",
  "error.reason.MEDIA_MAPPED_DISC_TITLE_NO_LONGER_EXISTS":
    "Un título de disco asignado ya no existe; revisa la asignación.",
  "error.reason.MEDIA_MAPPED_EPISODE_DOES_NOT_BELONG_TITLE":
    "El episodio asignado no pertenece a este título.",
  "error.reason.MEDIA_MAP_EACH_COMPLETE_DISC_TITLE_ONE_EPISODE":
    "Asigna cada título de disco completo a un episodio; los episodios combinados requieren títulos de reproducción creados por separado.",
  "error.reason.MEDIA_MOST_SEARCH_LANGUAGES_ALLOWED":
    "Se permiten como máximo 16 idiomas de búsqueda.",
  "error.reason.MEDIA_MOVIE_IDENTITY_UNSUPPORTED":
    "La película seleccionada no tiene una identidad compatible.",
  "error.reason.MEDIA_NATIVE_DIAGNOSTICS_NOT_COMPILED_INTO_TARGET":
    "Los diagnósticos nativos no están compilados en este destino.",
  "error.reason.MEDIA_NUMERIC_DISC_TITLE_IDENTITY_INVALID":
    "Identidad numérica de título de disco no válida.",
  "error.reason.MEDIA_PENDING_IMPORT_UNRESOLVED":
    "No se pudo resolver la importación pendiente para el título.",
  "error.reason.MEDIA_PLAYBACK_CONNECTION_MISMATCH":
    "El ID de conexión de la asignación de reproducción no coincide con el destino de persistencia.",
  "error.reason.MEDIA_RECOVERY_CANCELED_BEFORE_COMMIT":
    "Recuperación cancelada antes de confirmarse en el catálogo; se conservaron las asignaciones originales.",
  "error.reason.MEDIA_RECOVERY_CATALOG_EVIDENCE_LIMIT_EXCEEDED":
    "Se superó el límite de pruebas del catálogo de la recuperación; no se hizo ningún cambio.",
  "error.reason.MEDIA_RECOVERY_IDENTITY_CHANGED":
    "La identidad de la recuperación cambió.",
  "error.reason.MEDIA_RECOVERY_MEDIA_CHANGED":
    "Los medios cambiaron durante la recuperación.",
  "error.reason.MEDIA_RECOVERY_NOT_REPLANNABLE":
    "La recuperación no se puede replanificar en su estado actual.",
  "error.reason.MEDIA_RECOVERY_OPERATION_INVALID":
    "Operación de recuperación no válida.",
  "error.reason.MEDIA_RECOVERY_OPERATION_NOT_FOUND":
    "No se encontró la operación de recuperación.",
  "error.reason.MEDIA_RECOVERY_PLAN_UNRESOLVED":
    "El plan de recuperación cambió o sigue sin resolverse.",
  "error.reason.MEDIA_RECOVERY_ROOT_MISSING":
    "Falta la raíz de la recuperación.",
  "error.reason.MEDIA_RECOVERY_STAGING_EVIDENCE_LIMIT_EXCEEDED":
    "Se superó el límite de pruebas de preparación de la recuperación.",
  "error.reason.MEDIA_RECOVERY_TITLE_NOT_FOUND":
    "No se encontró el título de la recuperación.",
  "error.reason.MEDIA_RECOVERY_VERIFICATION_MISMATCH":
    "La recuperación requiere recibos de verificación completa coincidentes.",
  "error.reason.MEDIA_RECOVERY_VERIFICATION_RECEIPT_REQUIRED":
    "El archivo de la recuperación no tiene un recibo de verificación duradero.",
  "error.reason.MEDIA_REGISTERED_MEDIA_PATH_CHANGED_BEFORE_INSPECTION":
    "La ruta de medios registrada cambió antes de la inspección.",
  "error.reason.MEDIA_RENAME_TARGET_PATH_REQUIRED":
    "Se requiere la ruta de destino del cambio de nombre para las acciones de traslado.",
  "error.reason.MEDIA_REQUESTED_DISC_TITLE_COULD_NOT_ESTABLISHED":
    "No se pudo establecer el título de disco solicitado; revisa su estado de inspección.",
  "error.reason.MEDIA_REQUESTED_DISC_TITLE_DOES_NOT_EXIST":
    "El título de disco solicitado no existe.",
  "error.reason.MEDIA_REQUEST_ADVANCED_MONITORING_ONLY_VALID_SERIES_ANIME_TITLES":
    "La monitorización avanzada solo es válida para títulos de series y anime.",
  "error.reason.MEDIA_REQUEST_APPROVAL_TITLE_CHANGED":
    "El título de la solicitud cambió durante la aprobación; reinténtalo.",
  "error.reason.MEDIA_REQUEST_APPROVED_QUALITY_PROFILE_NAME_REQUIRED":
    "Se requiere el nombre del perfil de calidad aprobado.",
  "error.reason.MEDIA_REQUEST_APPROVED_QUALITY_PROFILE_REQUIRED":
    "Se requiere el perfil de calidad aprobado.",
  "error.reason.MEDIA_REQUEST_CLAIM_EXTENSION_MUST_LENGTHEN_FINITE_LEASE_INTO_FUTURE":
    "La extensión de la reclamación debe alargar una concesión finita hacia el futuro.",
  "error.reason.MEDIA_REQUEST_DO_NOT_OWN_MEDIA_REQUEST":
    "No eres el propietario de esta solicitud de medios.",
  "error.reason.MEDIA_REQUEST_EXTERNAL_IDS_MAP_MULTIPLE_TITLES":
    "Los ids externos corresponden a varios títulos.",
  "error.reason.MEDIA_REQUEST_ID_REQUIRED":
    "Se requiere el id de la solicitud de medios.",
  "error.reason.MEDIA_REQUEST_LIBRARY_FACET_DOES_NOT_MATCH_REQUESTED_MEDIA_FACET":
    "El tipo de la biblioteca no coincide con el tipo de los medios solicitados.",
  "error.reason.MEDIA_REQUEST_LIBRARY_NOT_FOUND":
    "No se encontró la biblioteca.",
  "error.reason.MEDIA_REQUEST_LIFECYCLE_CLAIM_NOT_FOUND":
    "No se encontró la reclamación del ciclo de vida.",
  "error.reason.MEDIA_REQUEST_LIST_MOVIE_APPROVAL_MUST_RETAIN_SELECTED_MOVIE":
    "La aprobación de una película de lista debe conservar su película seleccionada.",
  "error.reason.MEDIA_REQUEST_LIST_MOVIE_REQUEST_MUST_RETAIN_SELECTED_MOVIE":
    "La solicitud de una película de lista debe conservar su película seleccionada.",
  "error.reason.MEDIA_REQUEST_MEDIA_REQUESTS_INVALID":
    "Las solicitudes de medios deben incluir un identificador de SMG que se pueda buscar.",
  "error.reason.MEDIA_REQUEST_MONITORING_TARGET_REQUIRED":
    "La monitorización avanzada requiere al menos una temporada o una película de la serie.",
  "error.reason.MEDIA_REQUEST_MOVIE_METADATA_RESPONSE_MISSING_TITLE_NOT_FOUND":
    "SMG no devolvió metadatos para esta película.",
  "error.reason.MEDIA_REQUEST_NOT_DISMISSED":
    "Solo se puede reabrir una solicitud de medios descartada.",
  "error.reason.MEDIA_REQUEST_NOT_FOUND": "No se encontró la solicitud.",
  "error.reason.MEDIA_REQUEST_NOT_PENDING":
    "La solicitud ya no está pendiente.",
  "error.reason.MEDIA_REQUEST_NO_LONGER_PENDING":
    "La solicitud de medios ya no está pendiente.",
  "error.reason.MEDIA_REQUEST_ONLY_DISMISSED_MEDIA_REQUEST_REOPENED":
    "Solo se puede reabrir una solicitud de medios descartada.",
  "error.reason.MEDIA_REQUEST_QUALITY_PROFILE_ID_REQUIRED":
    "Se requiere el id del perfil de calidad.",
  "error.reason.MEDIA_REQUEST_QUALITY_PROFILE_UNKNOWN":
    "El perfil de calidad seleccionado es desconocido.",
  "error.reason.MEDIA_REQUEST_RELEASE_REASON_REQUIRED":
    "Se requiere un motivo de liberación.",
  "error.reason.MEDIA_REQUEST_REQUESTED_QUALITY_PROFILE_NOT_ALLOWED_LIBRARY":
    "El perfil de calidad solicitado no está permitido en esta biblioteca.",
  "error.reason.MEDIA_REQUEST_REQUEST_MONITOR_TYPE_UNSUPPORTED":
    "El tipo de monitorización de la solicitud no es compatible.",
  "error.reason.MEDIA_REQUEST_REQUEST_TITLE_REQUIRED":
    "Se requiere el título de la solicitud.",
  "error.reason.MEDIA_REQUEST_RESOURCE_NOT_FOUND":
    "No se encontró la solicitud de medios.",
  "error.reason.MEDIA_REQUEST_STATE_NOT_PENDING":
    "La solicitud de medios ya no está pendiente.",
  "error.reason.MEDIA_REQUEST_TITLE_ALREADY_EXISTS_TARGET_LIBRARY":
    "El título ya existe en la biblioteca de destino.",
  "error.reason.MEDIA_REQUEST_TITLE_BEING_MODIFIED":
    "El título se está modificando; reintenta la aprobación.",
  "error.reason.MEDIA_REQUEST_TITLE_CHANGED_DURING_APPROVAL":
    "El título cambió durante la aprobación; reinténtalo.",
  "error.reason.MEDIA_REQUEST_TITLE_NOT_FOUND": "No se encontró el título.",
  "error.reason.MEDIA_SCAN_BATCH_SIZE_INVALID":
    "El tamaño del lote debe ser mayor que 0.",
  "error.reason.MEDIA_SEARCH_LANGUAGE_CHOOSE_LANGUAGE_OFFERED_SEARCH_LANGUAGE_PICKER_UNKNOWN":
    "Un idioma de búsqueda es desconocido; elige un idioma que ofrezca el selector de idiomas de búsqueda.",
  "error.reason.MEDIA_SELECTED_ROOT_CHANGED": "La raíz seleccionada cambió.",
  "error.reason.MEDIA_SERIES_MOVIE_LINK_NOT_FOUND":
    "No se encontró el vínculo de la película de la serie.",
  "error.reason.MEDIA_SERVER_ACCOUNT_LISTING_REQUIRES_JELLYFIN_OR_EMBY_CONNECTION":
    "Las cuentas solo se pueden elegir desde un servidor Jellyfin o Emby; las cuentas de Plex se vinculan iniciando sesión con Plex.",
  "error.reason.MEDIA_SERVER_BASE_URL_INVALID":
    "La URL base del servidor multimedia debe ser una URL HTTP o HTTPS.",
  "error.reason.MEDIA_SERVER_BASE_URL_QUERY_OR_FRAGMENT":
    "La URL base del servidor multimedia no debe incluir una consulta ni un fragmento.",
  "error.reason.MEDIA_SERVER_BASE_URL_REQUIRED":
    "Se requiere la URL base del servidor multimedia.",
  "error.reason.MEDIA_SERVER_BOTH_EMBY_ADMINISTRATOR_USERNAME_PASSWORD_REQUIRED":
    "Se requieren tanto el nombre de usuario como la contraseña del administrador de Emby.",
  "error.reason.MEDIA_SERVER_BOTH_JELLYFIN_ADMIN_USERNAME_PASSWORD_REQUIRED":
    "Se requieren tanto el nombre de usuario como la contraseña del administrador de Jellyfin.",
  "error.reason.MEDIA_SERVER_CANNOT_CHANGE_PROVIDER_CONNECTION_LINKED_ACCOUNTS":
    "No se puede cambiar el proveedor de una conexión con cuentas vinculadas.",
  "error.reason.MEDIA_SERVER_CHANGING_EMBY_SERVER_URL_REQUIRES_STORED_API_KEY":
    "Cambiar la URL de un servidor Emby requiere una clave de API guardada.",
  "error.reason.MEDIA_SERVER_CHOOSE_EITHER_EMBY_API_KEY_LOCAL_ADMINISTRATOR_CREDENTIALS_NOT_BOTH":
    "Elige una clave de API de Emby o credenciales de administrador local, no ambas.",
  "error.reason.MEDIA_SERVER_CHOOSE_EITHER_JELLYFIN_API_KEY_JELLYFIN_ADMIN_LOGIN_CREDENTIALS_NOT_BOTH":
    "Elige una clave de API de Jellyfin o credenciales de inicio de sesión de administrador de Jellyfin, no ambas.",
  "error.reason.MEDIA_SERVER_CONNECTION_ID_REQUIRED":
    "Se requiere el id de la conexión del servidor multimedia.",
  "error.reason.MEDIA_SERVER_CONNECTION_NOT_FOUND":
    "No se encontró la conexión del servidor.",
  "error.reason.MEDIA_SERVER_CONNECTION_REFERENCED_LINKED_ACCOUNTS":
    "La conexión del servidor multimedia está referenciada por cuentas vinculadas; desactívala en su lugar.",
  "error.reason.MEDIA_SERVER_CONNECTION_REFERENCED_NOTIFICATION_CHANNELS":
    "La conexión del servidor multimedia está referenciada por canales de notificación; desactívala en su lugar.",
  "error.reason.MEDIA_SERVER_DISCOVER_SELECT_PLEX_SERVER_BEFORE_ENABLING_LOGIN_LINKING_AUTO_ADD":
    "Descubre y selecciona un servidor Plex antes de activar el inicio de sesión, la vinculación o la adición automática.",
  "error.reason.MEDIA_SERVER_EMBY_API_KEY_REQUIRED":
    "Se requiere la clave de API de Emby.",
  "error.reason.MEDIA_SERVER_EMBY_AVATAR_NOT_FOUND":
    "No se encontró el avatar de Emby.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECTION_NO_VERIFIED_SERVER_IDENTITY":
    "La conexión de Emby no tiene una identidad de servidor verificada.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECTION_REQUIRES_VERIFIED_INTEGRATION_API_KEY":
    "La conexión de Emby requiere una clave de API de integración verificada.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECTION_TEST_REQUIRES_SAVED_INTEGRATION_API_KEY":
    "La prueba de la conexión de Emby requiere una clave de API de integración guardada.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_LOCAL_CREDENTIALS_FORBIDDEN":
    "La configuración de Emby Connect no acepta una clave de API pegada ni credenciales de administrador local.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_LOGIN_REQUIRES_VERIFIED_SERVER_IDENTITY":
    "El inicio de sesión de Emby Connect requiere una identidad de servidor verificada.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_PASSWORD_REQUIRED":
    "Se requiere la contraseña de Emby Connect.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_SIGN_DISABLED_CONNECTION":
    "El inicio de sesión con Emby Connect está desactivado para esta conexión.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_TEST_REQUIRES_EMBY_CONNECTION":
    "La prueba de Emby Connect requiere una conexión de Emby.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_USERNAME_EMAIL_REQUIRED":
    "Se requiere el nombre de usuario o el correo electrónico de Emby Connect.",
  "error.reason.MEDIA_SERVER_EMBY_SERVER_IDENTITY_DOES_NOT_MATCH_SAVED_CONNECTION":
    "La identidad del servidor Emby no coincide con la conexión guardada.",
  "error.reason.MEDIA_SERVER_EMBY_USER_LISTING_REQUIRES_EMBY_CONNECTION":
    "La lista de usuarios de Emby requiere una conexión de Emby.",
  "error.reason.MEDIA_SERVER_EMBY_USER_LISTING_REQUIRES_SAVED_INTEGRATION_API_KEY":
    "La lista de usuarios de Emby requiere una clave de API de integración guardada.",
  "error.reason.MEDIA_SERVER_ENABLED_EMBY_CONNECTION_MUST_RETAIN_VERIFIED_API_KEY":
    "Una conexión de Emby activada debe conservar una clave de API verificada.",
  "error.reason.MEDIA_SERVER_EPISODE_NOT_FOUND": "No se encontró el episodio.",
  "error.reason.MEDIA_SERVER_EXTERNAL_URL_CREDENTIALS_FORBIDDEN":
    "La URL externa del servidor multimedia no debe incluir credenciales.",
  "error.reason.MEDIA_SERVER_EXTERNAL_URL_INVALID":
    "La URL externa del servidor multimedia debe ser una URL HTTP o HTTPS.",
  "error.reason.MEDIA_SERVER_EXTERNAL_URL_QUERY_OR_FRAGMENT":
    "La URL externa del servidor multimedia no debe incluir una consulta ni un fragmento.",
  "error.reason.MEDIA_SERVER_JELLYFIN_USER_LISTING_REQUIRES_JELLYFIN_CONNECTION":
    "La lista de usuarios de Jellyfin requiere una conexión de Jellyfin.",
  "error.reason.MEDIA_SERVER_JELLYFIN_USER_LISTING_REQUIRES_SAVED_API_KEY":
    "La lista de usuarios de Jellyfin requiere una clave de API guardada; guarda una clave de API para cargar los usuarios de Jellyfin.",
  "error.reason.MEDIA_SERVER_LOCAL_EMBY_SETUP_DOES_NOT_ACCEPT_EMBY_CONNECT_CREDENTIALS":
    "La configuración local de Emby no acepta credenciales de Emby Connect.",
  "error.reason.MEDIA_SERVER_PATH_MAPPINGS_INVALID":
    "Las asignaciones de rutas del servidor multimedia deben tener rutas de origen únicas.",
  "error.reason.MEDIA_SERVER_PLEX_ACCOUNT_DOES_NOT_ACCESS_SELECTED_SERVER":
    "La cuenta de Plex no tiene acceso al servidor seleccionado.",
  "error.reason.MEDIA_SERVER_PLEX_DID_NOT_RETURN_ANY_ACCESSIBLE_SERVERS_ACCOUNT":
    "Plex no devolvió ningún servidor accesible para esa cuenta.",
  "error.reason.MEDIA_SERVER_SELECTED_EMBY_CONNECT_SERVER_IDENTITY_DOES_NOT_MATCH_REACHABLE_SERVER":
    "La identidad del servidor de Emby Connect seleccionado no coincide con el servidor accesible.",
  "error.reason.MEDIA_SERVER_SELECTED_PLEX_SERVER_NOT_RETURNED_PLEX_DISCOVERY":
    "El descubrimiento de Plex no devolvió el servidor Plex seleccionado.",
  "error.reason.MEDIA_SERVER_SELECT_EMBY_CONNECT_SERVER":
    "Selecciona un servidor de Emby Connect.",
  "error.reason.MEDIA_SERVER_SELECT_PLEX_SERVER_BEFORE_SAVING_CONNECTION":
    "Selecciona un servidor Plex antes de guardar esta conexión.",
  "error.reason.MEDIA_SERVER_SIGN_PLEX_BEFORE_SELECTING_PLEX_SERVER":
    "Inicia sesión con Plex antes de seleccionar un servidor Plex.",
  "error.reason.MEDIA_SERVER_SIGN_PLEX_TEST_CONNECTION":
    "Inicia sesión con Plex para probar esta conexión.",
  "error.reason.MEDIA_SOURCE_CHANGED_DURING_INSPECTION":
    "El origen de los medios cambió durante la inspección.",
  "error.reason.MEDIA_SOURCE_SELECTION_CHANGED_DURING_INSPECTION":
    "El origen o la selección de los medios cambiaron durante la inspección; actualiza y reinténtalo.",
  "error.reason.MEDIA_SOURCE_SELECTION_CHANGED_DURING_MAPPING":
    "El origen o la selección de los medios cambiaron durante la asignación; actualiza y reinténtalo.",
  "error.reason.MEDIA_TITLE_FACET_CHANGE_UNSUPPORTED":
    "No se puede cambiar el tipo de un título porque los títulos no pueden moverse entre bibliotecas.",
  "error.reason.MEDIA_TITLE_IMAGE_CONTENT_TYPE_UNSUPPORTED":
    "Tipo de contenido de la imagen del título no compatible.",
  "error.reason.MEDIA_TITLE_IMAGE_HOST_UNAPPROVED":
    "El host de la imagen del título no es un proveedor de ilustraciones aprobado.",
  "error.reason.MEDIA_TITLE_IMAGE_REDIRECT_FORBIDDEN":
    "No se permiten redirecciones en las imágenes de títulos.",
  "error.reason.MEDIA_TITLE_IMAGE_TOO_LARGE":
    "La imagen del título supera el tamaño máximo permitido.",
  "error.reason.MEDIA_TITLE_IMAGE_URL_CREDENTIALS_FORBIDDEN":
    "La URL de la imagen del título no debe incluir credenciales.",
  "error.reason.MEDIA_TITLE_IMAGE_URL_EMPTY":
    "La URL de la imagen del título no debe estar vacía.",
  "error.reason.MEDIA_TITLE_IMAGE_URL_HOST_REQUIRED":
    "La URL de la imagen del título debe incluir un host.",
  "error.reason.MEDIA_TITLE_IMAGE_URL_INVALID":
    "URL de la imagen del título no válida.",
  "error.reason.MEDIA_TITLE_IMAGE_URL_SCHEME_UNSUPPORTED":
    "La URL de la imagen del título debe usar http o https.",
  "error.reason.MEDIA_TITLE_MERGE_BLOCKED":
    "Los títulos seleccionados no se pueden fusionar.",
  "error.reason.MEDIA_TITLE_NAME_EMPTY":
    "El nombre del título no puede estar vacío.",
  "error.reason.MEDIA_TITLE_SLUG_AMBIGUOUS":
    "El slug del título corresponde a varios títulos.",
  "error.reason.MEDIA_TITLE_TAG_LIMIT_EXCEEDED":
    "El título ha alcanzado su límite de etiquetas.",
  "error.reason.MEDIA_TITLE_TAG_NOT_FOUND":
    "No se encontró la etiqueta del título.",
  "error.reason.MEDIA_TITLE_UPDATE_EMPTY":
    "Se debe indicar al menos un campo del título.",
  "error.reason.MEDIA_TRANSFER_DESTINATION_REQUIRED":
    "Una transferencia necesita tanto una biblioteca de destino como una raíz de destino.",
  "error.reason.MEDIA_VIDEO_NOT_FOUND":
    "No se encontró ninguna pista de vídeo en los medios seleccionados.",
  "error.reason.NOTIFICATION_CHANNELS_CANNOT_REFERENCE_MEDIA_SERVER_CONNECTIONS":
    "Los canales de notificación no pueden referenciar conexiones de servidores multimedia.",
  "error.reason.NOTIFICATION_CHANNEL_DISABLED":
    "El canal de notificación está desactivado.",
  "error.reason.NOTIFICATION_CHANNEL_MEDIA_SERVER_CONNECTION_PROVIDER_DOES_NOT_MATCH_CHANNEL_TYPE":
    "El proveedor de la conexión del servidor multimedia del canal de notificación no coincide con el tipo de canal.",
  "error.reason.NOTIFICATION_CHANNEL_NAME_REQUIRED":
    "El nombre del canal no debe estar vacío.",
  "error.reason.NOTIFICATION_CHANNEL_NOT_FOUND": "No se encontró el canal.",
  "error.reason.NOTIFICATION_CHANNEL_TYPE_INVALID": "Tipo de canal no válido.",
  "error.reason.NOTIFICATION_CONFIGURATION_INVALID":
    "La configuración de la notificación debe ser un objeto JSON.",
  "error.reason.NOTIFICATION_EVENT_TYPE_NOT_SUBSCRIBABLE":
    "No es posible suscribirse a este tipo de evento de notificación.",
  "error.reason.NOTIFICATION_EVENT_TYPE_UNKNOWN":
    "Tipo de evento de notificación desconocido.",
  "error.reason.NOTIFICATION_MEDIA_SERVER_CONNECTION_DISABLED":
    "La conexión del servidor multimedia está desactivada.",
  "error.reason.NOTIFICATION_MEDIA_SERVER_CONNECTION_NOT_FOUND":
    "No se encontró la conexión del servidor multimedia.",
  "error.reason.NOTIFICATION_MEDIA_SERVER_NOTIFICATION_PROVIDERS_INVALID":
    "Los proveedores de notificaciones de servidores multimedia deben usarse a través de conexiones de servidores multimedia.",
  "error.reason.NOTIFICATION_MEDIA_SERVER_NOTIFICATION_TARGETS_INVALID":
    "Los destinos de notificaciones de servidores multimedia deben gestionarse en Servidores multimedia.",
  "error.reason.NOTIFICATION_MEDIA_SERVER_PROVIDER_INVALID":
    "El proveedor del servidor multimedia no es válido.",
  "error.reason.NOTIFICATION_PLEX_MEDIA_SERVER_BASE_URL_INVALID":
    "La URL base del servidor multimedia Plex no es válida.",
  "error.reason.NOTIFICATION_PLUGIN_CHANNEL_TYPE_NOT_FOUND":
    "Ningún plugin de notificaciones instalado admite este tipo de canal.",
  "error.reason.NOTIFICATION_PROVIDER_DOES_NOT_SUPPORT_EVENT":
    "Este proveedor de notificaciones no admite uno de los eventos seleccionados.",
  "error.reason.NOTIFICATION_PROVIDER_DOES_NOT_SUPPORT_TEST_NOTIFICATIONS":
    "Este proveedor de notificaciones no admite notificaciones de prueba.",
  "error.reason.NOTIFICATION_PROVIDER_REQUIRES":
    "A este proveedor de notificaciones le falta un ajuste obligatorio.",
  "error.reason.NOTIFICATION_PROVIDER_UNAVAILABLE":
    "Este proveedor de notificaciones no está disponible.",
  "error.reason.NOTIFICATION_SUBSCRIPTION_NOT_FOUND":
    "No se encontró la suscripción.",
  "error.reason.NOTIFICATION_SUBSCRIPTION_TARGET_REQUIRED":
    "Se requiere el destino de la suscripción de notificaciones.",
  "error.reason.NOTIFICATION_TARGET_ID_REQUIRED_TARGET_KIND":
    "Se requiere un id de destino de notificación para este tipo de destino.",
  "error.reason.NOTIFICATION_TARGET_KIND_INVALID":
    "Tipo de destino de notificación no válido.",
  "error.reason.NOTIFICATION_TARGET_KIND_REQUIRED_WHEN_TARGET_ID_PROVIDED":
    "Se requiere el tipo de destino de notificación cuando se indica un id de destino.",
  "error.reason.OAUTH_AUTHLESS_AUTHORIZATION_CODE_NO_LONGER_ALLOWED":
    "El código de autorización sin autenticación ya no está permitido.",
  "error.reason.OAUTH_AUTHLESS_REFRESH_GRANT_NO_LONGER_ALLOWED":
    "La concesión de actualización sin autenticación ya no está permitida.",
  "error.reason.OAUTH_AUTHORIZATION_CODE_BINDING_MISMATCH":
    "Discrepancia en la vinculación del código de autorización.",
  "error.reason.OAUTH_AUTHORIZATION_CODE_EXPIRED_ALREADY_USED":
    "El código de autorización ha caducado o ya se ha usado.",
  "error.reason.OAUTH_AUTHORIZATION_CODE_INVALID":
    "El código de autorización no es válido.",
  "error.reason.OAUTH_AUTHORIZATION_CODE_SESSION_UNAVAILABLE":
    "La sesión del código de autorización ya no es válida.",
  "error.reason.OAUTH_AUTHORIZATION_CODE_UNAVAILABLE":
    "El código de autorización ya no es válido.",
  "error.reason.OAUTH_CLIENT_DISABLED_UNAVAILABLE":
    "El cliente OAuth está desactivado o no está disponible.",
  "error.reason.OAUTH_CLIENT_DISPLAY_NAME_REQUIRED":
    "Se requiere el nombre visible del cliente OAuth.",
  "error.reason.OAUTH_CLIENT_DISPLAY_NAME_TOO_LONG":
    "El nombre visible del cliente OAuth no debe superar los 120 caracteres.",
  "error.reason.OAUTH_CLIENT_NOT_FOUND": "No se encontró el cliente OAuth.",
  "error.reason.OAUTH_CLIENT_UNKNOWN": "Cliente OAuth desconocido.",
  "error.reason.OAUTH_CODE_CHALLENGE_INVALID":
    "El parámetro code_challenge debe ser un valor S256 base64url válido.",
  "error.reason.OAUTH_CODE_CHALLENGE_METHOD_INVALID":
    "El parámetro code_challenge_method debe ser S256.",
  "error.reason.OAUTH_CODE_VERIFIER_INVALID":
    "El parámetro code_verifier debe tener entre 43 y 128 caracteres no reservados según RFC 7636.",
  "error.reason.OAUTH_CUSTOM_OAUTH_REDIRECT_URIS_INVALID":
    "Las URI de redirección OAuth personalizadas deben ser URL HTTPS absolutas sin credenciales.",
  "error.reason.OAUTH_GRANT_REVOKED_UNAVAILABLE":
    "La concesión OAuth está revocada o no está disponible.",
  "error.reason.OAUTH_INVALID_SCOPE":
    "El ámbito de autorización solicitado no es compatible.",
  "error.reason.OAUTH_JELLYFIN_CONNECTION_AMBIGUOUS":
    "Coincide más de una conexión de Jellyfin. Elige una conexión.",
  "error.reason.OAUTH_PKCE_VERIFICATION_FAILED": "Falló la verificación PKCE.",
  "error.reason.OAUTH_REDIRECT_URIS_INVALID":
    "Las URI de redirección OAuth deben ser únicas.",
  "error.reason.OAUTH_REDIRECT_URI_FRAGMENT_FORBIDDEN":
    "El parámetro redirect_uri no debe contener un fragmento.",
  "error.reason.OAUTH_REDIRECT_URI_INVALID":
    "URI de redirección OAuth no válida.",
  "error.reason.OAUTH_REDIRECT_URI_NOT_ALLOWED_OAUTH_CLIENT":
    "Este redirect_uri no está permitido para este cliente OAuth.",
  "error.reason.OAUTH_REDIRECT_URI_REQUIRED":
    "Se requiere al menos una URI de redirección OAuth.",
  "error.reason.OAUTH_REFRESH_TOKEN_CLIENT_MISMATCH":
    "El cliente del token de actualización no coincide.",
  "error.reason.OAUTH_REFRESH_TOKEN_INVALID":
    "El token de actualización no es válido.",
  "error.reason.OAUTH_REFRESH_TOKEN_REUSED":
    "El token de actualización se reutilizó.",
  "error.reason.OAUTH_REFRESH_TOKEN_REVOKED":
    "El token de actualización está revocado.",
  "error.reason.OAUTH_REFRESH_TOKEN_SESSION_UNAVAILABLE":
    "La sesión del token de actualización ya no es válida.",
  "error.reason.OAUTH_TOKEN_MALFORMED":
    "El token OAuth tiene un formato incorrecto.",
  "error.reason.OAUTH_USER_NO_LONGER_EXISTS":
    "El usuario de OAuth ya no existe.",
  "error.reason.PLUGIN_ALREADY_INSTALLED": "Este plugin ya está instalado.",
  "error.reason.PLUGIN_ALREADY_VERSION_SELECTED_RELEASE":
    "El plugin ya está en la versión de la publicación seleccionada.",
  "error.reason.PLUGIN_ARCHIVE_EXTRACTOR_CONFLICT":
    "Varios plugins de extracción de archivos comprimidos activados admiten este formato. Desactiva uno en Ajustes → Plugins.",
  "error.reason.PLUGIN_ARCHIVE_PATH_OUTSIDE_ROOT":
    "La ruta del plugin de archivos comprimidos está fuera de la raíz permitida.",
  "error.reason.PLUGIN_ARCHIVE_PATH_UNSAFE":
    "La ruta del plugin de archivos comprimidos no es una ruta relativa segura.",
  "error.reason.PLUGIN_ARTIFACT_DIGEST_REQUIRED":
    "El artefacto del plugin debe incluir al menos un resumen.",
  "error.reason.PLUGIN_ARTIFACT_REDIRECTS_NOT_ALLOWED":
    "No se permiten redirecciones para este artefacto de plugin.",
  "error.reason.PLUGIN_ARTIFACT_REDIRECT_DID_NOT_INCLUDE_LOCATION_HEADER":
    "Una redirección del artefacto de plugin no incluía un encabezado Location.",
  "error.reason.PLUGIN_ARTIFACT_REDIRECT_INCLUDED_INVALID_LOCATION_HEADER":
    "Una redirección del artefacto de plugin incluía un encabezado Location no válido.",
  "error.reason.PLUGIN_ARTIFACT_REDIRECT_INCLUDED_INVALID_LOCATION_URL":
    "Una redirección del artefacto de plugin incluía una URL de Location no válida.",
  "error.reason.PLUGIN_ARTIFACT_REDIRECT_LIMIT_EXCEEDED":
    "La descarga del artefacto del plugin se redirigió demasiadas veces.",
  "error.reason.PLUGIN_ARTIFACT_UNTRUSTED":
    "No se pudo confiar en el artefacto del plugin.",
  "error.reason.PLUGIN_BLOCKED_VERSION_SCRYER_SO_CANNOT_TESTED":
    "Este plugin está bloqueado en esta versión de Scryer, así que no se puede probar.",
  "error.reason.PLUGIN_BROTLI_DECOMPRESSION_NOT_COMPILED_INTO_TARGET":
    "La descompresión brotli de plugins no está compilada en este destino.",
  "error.reason.PLUGIN_BUNDLED_PLUGIN":
    "Este es un plugin incluido; desinstala cualquier sustitución descargada antes de subir una compilación local.",
  "error.reason.PLUGIN_CANNOT_REVERT_BUILT_PLUGIN_NO_BUNDLED_DEFINITION_UNAVAILABLE":
    "No se puede revertir este plugin integrado porque no hay ninguna definición incluida disponible.",
  "error.reason.PLUGIN_CANNOT_UNINSTALL_BUILT_PLUGINS":
    "Los plugins integrados no se pueden desinstalar; desactívalos en su lugar.",
  "error.reason.PLUGIN_CATALOG_ARTIFACTS_MISSING":
    "La redirección del catálogo de plugins no contenía ningún artefacto.",
  "error.reason.PLUGIN_CATALOG_REDIRECT_CATALOG_VERSION_OUT_OF_RANGE":
    "El valor catalog_version de una redirección del catálogo de plugins debe ser mayor que cero.",
  "error.reason.PLUGIN_CATALOG_REDIRECT_DID_NOT_YIELD_USABLE_CATALOG":
    "La redirección del catálogo de plugins no produjo un catálogo utilizable.",
  "error.reason.PLUGIN_CATALOG_REDIRECT_JSON_INVALID":
    "JSON de la redirección del catálogo de plugins no válido.",
  "error.reason.PLUGIN_CATALOG_REDIRECT_OUT_OF_RANGE":
    "La redirección del catálogo de plugins debe incluir al menos un artefacto.",
  "error.reason.PLUGIN_CATALOG_REDIRECT_SCHEMA_UNSUPPORTED":
    "La redirección del catálogo de plugins usa un esquema no compatible.",
  "error.reason.PLUGIN_CATALOG_SCHEMA_UNSUPPORTED":
    "El catálogo de plugins usa un esquema no compatible.",
  "error.reason.PLUGIN_CATALOG_V3_JSON_INVALID":
    "JSON del catálogo de plugins v3 no válido.",
  "error.reason.PLUGIN_CATALOG_VERSION_INVALID":
    "La versión del catálogo no es válida.",
  "error.reason.PLUGIN_CATALOG_VERSION_OUT_OF_RANGE":
    "La versión del catálogo de plugins debe ser mayor que cero.",
  "error.reason.PLUGIN_CHANGED_WHILE_RUNTIME_BEING_PREPARED":
    "El plugin cambió mientras se preparaba su entorno de ejecución.",
  "error.reason.PLUGIN_CLIENT_CONFIG_JSON_INVALID":
    "Los ajustes del cliente de descarga no son válidos.",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_APPROVED_TIER_INVALID":
    "El nivel aprobado de una fuente de catálogo de la comunidad debe ser verified_community.",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_MUST_PUBLISH_EXACTLY_ONE_PLUGIN":
    "Una fuente de catálogo de la comunidad debe publicar exactamente un plugin.",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_PUBLISHED_PLUGIN":
    "La fuente de catálogo de la comunidad publicó un plugin distinto del que se aprobó.",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_SIGNER_REPO_DOES_NOT_MATCH_APPROVED_REPO":
    "El repositorio firmante de la fuente de catálogo de la comunidad no coincide con su repositorio aprobado.",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_SOURCE_REPO_DOES_NOT_MATCH_APPROVED_REPO":
    "El repositorio de origen de la fuente de catálogo de la comunidad no coincide con su repositorio aprobado.",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_SUPPORT_TIER_DOES_NOT_MATCH_APPROVED_TIER":
    "El nivel de soporte de la fuente de catálogo de la comunidad no coincide con su nivel aprobado.",
  "error.reason.PLUGIN_COMMUNITY_RULE_PACK_PUBLISH_FORBIDDEN":
    "Una fuente de catálogo de la comunidad no debe publicar paquetes de reglas.",
  "error.reason.PLUGIN_COMMUNITY_SOURCE_ID_PLUGIN_CATALOG_DUPLICATED":
    "El catálogo de plugins incluye el mismo id de fuente de la comunidad más de una vez.",
  "error.reason.PLUGIN_COMMUNITY_SOURCE_NESTING_FORBIDDEN":
    "Una fuente de catálogo de la comunidad no debe publicar fuentes de la comunidad anidadas.",
  "error.reason.PLUGIN_COMMUNITY_SOURCE_SUPPORT_TIER_INVALID":
    "El nivel de soporte de una fuente de la comunidad debe ser verified_community.",
  "error.reason.PLUGIN_COMPONENT_DESCRIPTOR_DIFFERS_PERSISTED_METADATA":
    "El descriptor del componente difiere de sus metadatos guardados.",
  "error.reason.PLUGIN_COMPONENT_DESCRIPTOR_MISMATCH":
    "El descriptor del componente inicializado difiere de los metadatos incrustados.",
  "error.reason.PLUGIN_COMPONENT_REPLACEMENT_CHANGED_PLUGIN_IDENTITY":
    "El reemplazo del componente cambió la identidad del plugin.",
  "error.reason.PLUGIN_COMPONENT_UPGRADE_BLOCKED":
    "La actualización del plugin está bloqueada por componentes instalados.",
  "error.reason.PLUGIN_DECOMPRESSED_PAYLOAD_EXCEEDS_MAXIMUM_SIZE_BYTES":
    "El contenido descomprimido supera su tamaño máximo.",
  "error.reason.PLUGIN_DECOMPRESSED_SIZE_LIMIT_EXCEEDS_PLATFORM_S_MAXIMUM_BUFFER_SIZE":
    "El límite de tamaño descomprimido supera el tamaño máximo de búfer de esta plataforma.",
  "error.reason.PLUGIN_DESCRIPTOR_ID_MISMATCH":
    "El id del descriptor del plugin descargado no coincide con el id del registro.",
  "error.reason.PLUGIN_DIGEST_ALGORITHM_REQUIRED":
    "Falta el algoritmo del resumen.",
  "error.reason.PLUGIN_DIGEST_MISMATCH":
    "El resumen blake3 del artefacto del plugin no coincide.",
  "error.reason.PLUGIN_DIGEST_STRING_INVALID":
    "La cadena del resumen no es válida.",
  "error.reason.PLUGIN_DIGEST_VALUE_INVALID":
    "El valor del resumen debe ser hexadecimal.",
  "error.reason.PLUGIN_DIGEST_VALUE_REQUIRED": "Falta el valor del resumen.",
  "error.reason.PLUGIN_DOES_NOT_INCLUDE_BLAKE3_DIGEST":
    "El artefacto del plugin no incluye un resumen blake3.",
  "error.reason.PLUGIN_DOWNLOADED_PLUGIN_PLUGIN_TYPE_BUT_REGISTRY_EXPECTS":
    "El tipo de plugin del plugin descargado no coincide con lo que espera el registro.",
  "error.reason.PLUGIN_DOWNLOADED_PLUGIN_PROVIDER_TYPE_BUT_REGISTRY_EXPECTS":
    "El tipo de proveedor del plugin descargado no coincide con lo que espera el registro.",
  "error.reason.PLUGIN_DOWNLOADED_PLUGIN_SDK_VERSION_BUT_SELECTED_RELEASE":
    "La versión del SDK del plugin descargado no coincide con la publicación seleccionada.",
  "error.reason.PLUGIN_DOWNLOADED_PLUGIN_VERSION_BUT_SELECTED_RELEASE":
    "La versión del plugin descargado no coincide con la publicación seleccionada.",
  "error.reason.PLUGIN_FIELD_REQUIRED": "Un campo obligatorio está vacío.",
  "error.reason.PLUGIN_GITHUB_OWNER_REQUIRED":
    "Falta el propietario de GitHub.",
  "error.reason.PLUGIN_GITHUB_REPOSITORY_INVALID":
    "El repositorio de GitHub debe incluir el propietario y el repositorio.",
  "error.reason.PLUGIN_GITHUB_REPOSITORY_URL_INVALID":
    "URL del repositorio de GitHub no válida.",
  "error.reason.PLUGIN_GITHUB_REPO_NAME_REQUIRED":
    "Falta el nombre del repositorio de GitHub.",
  "error.reason.PLUGIN_ID_PLUGIN_CATALOG_DUPLICATED":
    "El catálogo de plugins incluye el mismo id de plugin más de una vez.",
  "error.reason.PLUGIN_INDEXER_HOST_FORBIDDEN":
    "El host del indexador no está permitido en esta instancia.",
  "error.reason.PLUGIN_INSTALLED_PACK_VERSION_INVALID":
    "Versión del paquete instalado no válida.",
  "error.reason.PLUGIN_INSTALLED_PLUGIN_SETTINGS_DESCRIPTOR_UNAVAILABLE":
    "El descriptor de ajustes del plugin instalado no está disponible.",
  "error.reason.PLUGIN_INSTALLED_VERSION_INVALID":
    "La versión instalada no es válida.",
  "error.reason.PLUGIN_INVALID_PERSISTED_DESCRIPTOR_JSON":
    "El descriptor guardado del plugin no es válido.",
  "error.reason.PLUGIN_LIST_LINKED_ACCOUNT_REQUIRED":
    "El proveedor de listas solo lee las listas propias de un miembro y necesita la cuenta vinculada de ese miembro.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_CATALOG_NOT_UTF_8":
    "El catálogo de plugins manual no está en UTF-8.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_CATALOG_SOURCE_MISSING_GITHUB_REPO":
    "A la fuente del catálogo de plugins manual le falta su repositorio de GitHub.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_MISSING_SOURCE_REPO":
    "Al plugin manual le falta su repositorio de origen.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_REPOSITORIES_INVALID":
    "Los repositorios de plugins manuales deben estar alojados en github.com.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_REPO_MUST_PUBLISH_EXACTLY_ONE_PLUGIN_ENTRY":
    "Un repositorio de plugin manual debe publicar exactamente una entrada de plugin.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_REPO_NO_SDK_COMPATIBLE_RELEASE":
    "El repositorio del plugin manual no tiene ninguna publicación compatible con el SDK.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_REPO_PUBLISHED_PLUGIN_SOURCE_REPO":
    "El repositorio del plugin manual publicó un plugin de otro repositorio de origen.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_UPLOAD_FILE_NAME_REQUIRED":
    "Se requiere el nombre del archivo de la subida del plugin manual.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_UPLOAD_INVALID":
    "La subida del plugin manual debe ser un archivo .wasm o .wasm.zst.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_UPLOAD_PAYLOAD_INVALID":
    "El contenido de la subida del plugin manual no es base64 válido.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_UPLOAD_REQUIRES_EXPLICIT_RISK_ACKNOWLEDGEMENT":
    "La subida de un plugin manual requiere aceptar explícitamente el riesgo.",
  "error.reason.PLUGIN_MISSING_PERSISTED_DESCRIPTOR_JSON":
    "Al plugin le falta su descriptor guardado.",
  "error.reason.PLUGIN_MISSING_PERSISTED_WASM_DIGEST_ALGORITHM":
    "Al plugin le falta el algoritmo de su resumen WASM guardado.",
  "error.reason.PLUGIN_MISSING_PERSISTED_WASM_DIGEST_VALUE":
    "Al plugin le falta el valor de su resumen WASM guardado.",
  "error.reason.PLUGIN_MISSING_PERSISTED_WASM_PAYLOAD":
    "Al plugin le falta su contenido WASM guardado.",
  "error.reason.PLUGIN_MISSING_USABLE_BLAKE3_DIGEST":
    "Al artefacto del plugin le falta un resumen blake3 utilizable.",
  "error.reason.PLUGIN_MUST_USE_SUPPORTED_ALGORITHM_HEX_DIGEST":
    "Un resumen debe usar un formato <algorithm>:<hex> compatible.",
  "error.reason.PLUGIN_NETWORK_ENDPOINT_RESOLUTION_FAILED":
    "No se pudieron resolver los endpoints configurados del indexador.",
  "error.reason.PLUGIN_NEWZNAB_PROFILE_INVALID":
    "El perfil de proveedor Newznab seleccionado no es válido.",
  "error.reason.PLUGIN_NOT_AVAILABLE_PLUGIN_CATALOG_NOT_FOUND":
    "Este plugin no está disponible en el catálogo de plugins.",
  "error.reason.PLUGIN_NO_LONGER_HOST_COMPATIBLE_RELEASE_SCRYER_VERSION":
    "El plugin ya no tiene una publicación compatible con esta versión de Scryer.",
  "error.reason.PLUGIN_NO_LONGER_INSTALLED_NOT_FOUND":
    "Este plugin ya no está instalado.",
  "error.reason.PLUGIN_OFFICIAL_NZBGEEK_PLUGIN_NOT_AVAILABLE_BUILTIN_MIGRATION_NOT_FOUND":
    "El plugin oficial de NZBgeek no está disponible para la migración desde el indexador integrado.",
  "error.reason.PLUGIN_PAYLOAD_EXCEEDS_MAXIMUM_SIZE_BYTES":
    "El contenido supera su tamaño máximo.",
  "error.reason.PLUGIN_PAYLOAD_TOO_LARGE_VALIDATE_DECOMPRESSED_SIZE":
    "El contenido es demasiado grande para validar su tamaño descomprimido.",
  "error.reason.PLUGIN_PROVIDER_TYPE_RESERVED_FIRST_PARTY_CODE":
    "Este tipo de proveedor está reservado para código propio.",
  "error.reason.PLUGIN_PROXY_CONFIGURATION_NOT_FOUND":
    "No se encontró la configuración del proxy.",
  "error.reason.PLUGIN_PROXY_DISABLED_DOWNLOAD_CLIENT":
    "El proxy está desactivado para este cliente de descarga.",
  "error.reason.PLUGIN_RELEASE_ARTIFACT_BYTES_OUT_OF_RANGE":
    "El tamaño de un artefacto de publicación de plugin debe ser mayor que cero.",
  "error.reason.PLUGIN_RELEASE_ARTIFACT_INVALID":
    "Un artefacto de publicación de plugin debe incluir wasm_digests.",
  "error.reason.PLUGIN_RELEASE_DUPLICATE_ARTIFACT_VARIANT_ENCODING_ROWS":
    "Una publicación de plugin tiene filas duplicadas de variante y codificación de artefacto.",
  "error.reason.PLUGIN_RELEASE_INVALID_MAX_SCRYER_VERSION":
    "Una publicación de plugin tiene un max_scryer_version no válido.",
  "error.reason.PLUGIN_RELEASE_INVALID_MIN_SCRYER_VERSION":
    "Una publicación de plugin tiene un min_scryer_version no válido.",
  "error.reason.PLUGIN_RELEASE_MIN_SCRYER_VERSION_GREATER_MAX_SCRYER_VERSION":
    "Una publicación de plugin tiene un min_scryer_version mayor que su max_scryer_version.",
  "error.reason.PLUGIN_RELEASE_OUT_OF_RANGE":
    "Una publicación debe incluir al menos un artefacto.",
  "error.reason.PLUGIN_RELEASE_VERSION_INVALID":
    "La versión de la publicación del plugin no es válida.",
  "error.reason.PLUGIN_RELEASE_VERSION_PLUGIN_DUPLICATED":
    "Un plugin incluye la misma versión de publicación más de una vez.",
  "error.reason.PLUGIN_REQUESTS_HOST_PROCESS_CAPABILITY_WHICH_RESERVED_OFFICIAL_PLUGINS":
    "El plugin solicita la capacidad de proceso del host, que está reservada para plugins oficiales.",
  "error.reason.PLUGIN_REQUIRED_PLUGIN_SETTING_REQUIRED":
    "Falta un ajuste obligatorio del plugin.",
  "error.reason.PLUGIN_RESOURCE_NOT_FOUND": "Este plugin no está instalado.",
  "error.reason.PLUGIN_RULE_PACK_CATALOG_CHANGED_DURING_DOWNLOAD":
    "El catálogo del paquete de reglas cambió durante la descarga.",
  "error.reason.PLUGIN_RULE_PACK_CONTAINS_DUPLICATE_RULE_ID":
    "El paquete de reglas contiene un id de regla duplicado.",
  "error.reason.PLUGIN_RULE_PACK_CONTAINS_NO_RULES":
    "El paquete de reglas no contiene reglas.",
  "error.reason.PLUGIN_RULE_PACK_CONTAINS_RULE_REQUIRED_FIELDS_MISSING":
    "El paquete de reglas contiene una regla a la que le faltan campos obligatorios.",
  "error.reason.PLUGIN_RULE_PACK_DOES_NOT_MATCH_CATALOG_ID_VERSION":
    "El paquete de reglas no coincide con el id y la versión del catálogo.",
  "error.reason.PLUGIN_RULE_PACK_EMPTY":
    "El paquete de reglas tiene un campo obligatorio vacío.",
  "error.reason.PLUGIN_RULE_PACK_ID_PLUGIN_CATALOG_DUPLICATED":
    "El catálogo de plugins incluye el mismo id de paquete de reglas más de una vez.",
  "error.reason.PLUGIN_RULE_PACK_INVALID_MIN_SCRYER_VERSION":
    "Un paquete de reglas tiene un min_scryer_version no válido.",
  "error.reason.PLUGIN_RULE_PACK_NOT_FOUND":
    "No se encontró el paquete de reglas.",
  "error.reason.PLUGIN_RULE_PACK_NO_COMPATIBLE_ARTIFACT":
    "El paquete de reglas no tiene ningún artefacto compatible.",
  "error.reason.PLUGIN_RULE_PACK_RELEASE_INVALID":
    "Una publicación de paquete de reglas debe incluir rule_pack_digests.",
  "error.reason.PLUGIN_RULE_PACK_RELEASE_VERSION_DUPLICATED":
    "Un paquete de reglas incluye la misma versión de publicación más de una vez.",
  "error.reason.PLUGIN_RULE_PACK_SELECTED_ARTIFACT_UNSUPPORTED_ENCODING":
    "El artefacto seleccionado del paquete de reglas tiene una codificación no compatible.",
  "error.reason.PLUGIN_RULE_PACK_USES_UNSUPPORTED_SCHEMA_VERSION":
    "El paquete de reglas usa una versión de esquema no compatible.",
  "error.reason.PLUGIN_SDK_CONSTRAINT_PLUGIN_INVALID":
    "Un plugin tiene un sdk_constraint no válido.",
  "error.reason.PLUGIN_SELECTED_ARTIFACT_BYTES_MISMATCH":
    "El artefacto seleccionado del plugin no tiene el tamaño que indica el catálogo.",
  "error.reason.PLUGIN_SELECTED_ARTIFACT_TOO_LARGE_VALIDATE_BYTES":
    "El artefacto seleccionado del plugin es demasiado grande para validarlo.",
  "error.reason.PLUGIN_SELECTED_ARTIFACT_UNSUPPORTED_ENCODING":
    "El artefacto seleccionado del plugin tiene una codificación no compatible.",
  "error.reason.PLUGIN_SETTING_UNKNOWN": "Ajuste del plugin desconocido.",
  "error.reason.PLUGIN_SETTING_VALUE_INVALID":
    "Valor del ajuste del plugin no válido.",
  "error.reason.PLUGIN_SIGNATURE_VERIFICATION_NOT_COMPILED_INTO_TARGET":
    "La verificación de firmas de plugins no está compilada en este destino.",
  "error.reason.PLUGIN_SIGNER_REPO_DOES_NOT_MATCH_SOURCE_REPO":
    "El repositorio firmante del plugin no coincide con su repositorio de origen.",
  "error.reason.PLUGIN_SUBTITLE_CONFIG_NOT_OBJECT":
    "Los ajustes del proveedor de subtítulos deben ser un objeto JSON.",
  "error.reason.PLUGIN_SUBTITLE_HOST_BINDING_REQUIRED":
    "Al proveedor de subtítulos le falta un enlace de host obligatorio.",
  "error.reason.PLUGIN_SUBTITLE_INPUT_FILENAME_REQUIRED":
    "La ruta de entrada de subtítulos debe nombrar un archivo.",
  "error.reason.PLUGIN_SUBTITLE_INPUT_TOO_LARGE":
    "La entrada de subtítulos supera el límite de tamaño.",
  "error.reason.PLUGIN_SUBTITLE_INPUT_TOO_LONG":
    "La entrada de subtítulos supera el límite de duración.",
  "error.reason.PLUGIN_SUBTITLE_SYNC_FILENAME_REQUIRED":
    "La ruta de sincronización de subtítulos debe nombrar un archivo.",
  "error.reason.PLUGIN_SUBTITLE_SYNC_OUTPUT_NOT_FILE":
    "La salida del plugin de sincronización de subtítulos no es un archivo normal.",
  "error.reason.PLUGIN_SUBTITLE_SYNC_OUTPUT_OUTSIDE_DIRECTORY":
    "La salida del plugin de sincronización de subtítulos sale del directorio de salida.",
  "error.reason.PLUGIN_SUBTITLE_SYNC_OUTPUT_PATH_MISMATCH":
    "El plugin de sincronización de subtítulos devolvió una ruta de salida inesperada.",
  "error.reason.PLUGIN_SUBTITLE_SYNC_OUTPUT_TOO_LARGE":
    "La salida de la sincronización de subtítulos supera el límite de tamaño.",
  "error.reason.PLUGIN_TEST_CONNECTION_UNSUPPORTED":
    "La prueba de conexión no es compatible con este tipo de cliente.",
  "error.reason.PLUGIN_TYPE_BUILT_PREPARATION_UNSUPPORTED":
    "Este tipo de plugin no es compatible con la preparación integrada.",
  "error.reason.PLUGIN_TYPE_BUILT_RESTORE_UNSUPPORTED":
    "Este tipo de plugin no es compatible con la restauración integrada.",
  "error.reason.PLUGIN_TYPE_RUNTIME_REMOVAL_UNSUPPORTED":
    "Este tipo de plugin no es compatible con la eliminación en tiempo de ejecución.",
  "error.reason.PLUGIN_TYPE_RUNTIME_UPSERT_UNSUPPORTED":
    "Este tipo de plugin no es compatible con la instalación o actualización en tiempo de ejecución.",
  "error.reason.PLUGIN_URL_INVALID":
    "La URL no es válida; debe usar http o https.",
  "error.reason.PLUGIN_USES_UNSUPPORTED_DIGEST_ALGORITHM":
    "El resumen usa un algoritmo no compatible.",
  "error.reason.PLUGIN_WASM_ARTIFACT_TOO_LARGE":
    "El artefacto WASM del plugin supera el límite de 128 MiB.",
  "error.reason.PLUGIN_ZSTD_COMPRESSION_NOT_COMPILED_INTO_TARGET":
    "La compresión zstd de plugins no está compilada en este destino.",
  "error.reason.PLUGIN_ZSTD_DECOMPRESSION_NOT_COMPILED_INTO_TARGET":
    "La descompresión zstd de plugins no está compilada en este destino.",
  "error.reason.PORTS_ARTIFACT_DOWNLOAD_UNSUPPORTED":
    "Este cliente no admite la descarga de artefactos.",
  "error.reason.PORTS_CACHED_JPEG_ENCODING_UNAVAILABLE":
    "La codificación de JPEG en caché no está disponible.",
  "error.reason.PORTS_CATEGORY_OUT_OF_RANGE":
    "La categoría debe tener como máximo 255 bytes y no contener caracteres de control.",
  "error.reason.PORTS_CLIENT_ROUTING_DISCOVERY_UNSUPPORTED":
    "El descubrimiento del enrutamiento del cliente no es compatible.",
  "error.reason.PORTS_DISC_TITLE_SELECTION_UNSUPPORTED_ANALYZER":
    "Este analizador no admite la selección de títulos de disco.",
  "error.reason.PORTS_INDEXER_CONFIGURATION_NOT_FOUND":
    "No se encontró la configuración del indexador.",
  "error.reason.PORTS_INDEXER_SETTINGS_CHANGED_DURING_VALIDATION":
    "Los ajustes del indexador cambiaron durante la validación; recarga e inténtalo de nuevo.",
  "error.reason.PORTS_MULTIPLE_TITLES_FOUND_SLUG_LOOKUP":
    "Se encontraron varios títulos al buscar por slug.",
  "error.reason.PORTS_SELECT_DOWNLOAD_CLIENT":
    "Selecciona un cliente de descarga.",
  "error.reason.PORTS_STRUCTURAL_DIAGNOSTICS_UNSUPPORTED_ANALYZER":
    "Este analizador no admite diagnósticos estructurales.",
  "error.reason.QUALITY_FILE_NOT_FOUND":
    "No se encontró el archivo seleccionado.",
  "error.reason.QUALITY_FILE_SCORE_EVALUATION_FAILED":
    "Falló la evaluación de la puntuación del archivo; se conservó la evaluación anterior.",
  "error.reason.QUALITY_FILE_SCORING_INPUTS_CHANGED":
    "Los datos de puntuación del archivo cambiaron; vuelve a actualizar.",
  "error.reason.QUALITY_MEDIA_FILE_NOT_FOUND":
    "No se encontró el archivo multimedia.",
  "error.reason.QUALITY_MEDIA_TITLE_NOT_FOUND": "No se encontró el título.",
  "error.reason.QUALITY_SCORE_REFRESH_BELONGS_ANOTHER_USER":
    "La actualización de puntuaciones pertenece a otro usuario.",
  "error.reason.QUALITY_SCORE_REFRESH_QUEUE_FULL":
    "La cola de actualización de puntuaciones está llena.",
  "error.reason.QUALITY_SCORE_REFRESH_USER_NO_LONGER_EXISTS":
    "El usuario de la actualización de puntuaciones ya no existe.",
  "error.reason.QUALITY_SEASON_NOT_FOUND":
    "No se encontró la temporada seleccionada.",
  "error.reason.QUALITY_SELECT_BETWEEN_1_1000_FILES_SEASONS_TITLES":
    "Selecciona entre 1 y 1000 archivos, temporadas o títulos.",
  "error.reason.QUALITY_TITLE_NOT_FOUND":
    "No se encontró el título seleccionado.",
  "error.reason.RELEASE_TOKEN_EXPIRED":
    "Los resultados de la búsqueda caducaron. Vuelve a buscar.",
  "error.reason.RELEASE_TOKEN_INVALID":
    "No se pudo verificar la selección del lanzamiento. Vuelve a buscar.",
  "error.reason.REQUEST_RULE_ENGINE_BUILD_FAILED":
    "No se pudo construir el motor de reglas de solicitudes.",
  "error.reason.REQUEST_RULE_FIELD_REQUIRED":
    "Un campo obligatorio está vacío.",
  "error.reason.REQUEST_RULE_LEASE_OUT_OF_RANGE":
    "Una concesión debe ser de 1 a 3650 días (diez años), o para siempre.",
  "error.reason.REQUEST_RULE_LIBRARY_FACET_MISMATCH":
    "El tipo de la biblioteca no coincide con el tipo de los medios solicitados.",
  "error.reason.REQUEST_RULE_LIBRARY_NOT_FOUND":
    "No se encontró la biblioteca.",
  "error.reason.REQUEST_RULE_DECISION_READ_FORBIDDEN":
    "No puedes leer la decisión de esta solicitud.",
  "error.reason.REQUEST_RULE_MEDIA_REQUESTS_INVALID":
    "Las solicitudes de medios deben incluir identificadores externos de SMG.",
  "error.reason.REQUEST_RULE_MEDIA_REQUEST_ID_REQUIRED":
    "Se requiere el id de la solicitud de medios.",
  "error.reason.REQUEST_RULE_MEDIA_REQUEST_NOT_FOUND":
    "No se encontró la solicitud de medios.",
  "error.reason.REQUEST_RULE_PERSON_TARGETING_PERMISSION_REQUIRED":
    "Esta regla lee datos sobre personas concretas, así que guardarla requiere permiso para gestionar permisos. Pide a un administrador que la guarde, o reescribe la regla sin esos datos.",
  "error.reason.REQUEST_RULE_TAG_LIMIT_EXCEEDED":
    "Una solicitud puede llevar como máximo 16 etiquetas.",
  "error.reason.REQUEST_RULE_RULE_EVALUATION_FAILED":
    "Falló la evaluación de la regla.",
  "error.reason.REQUEST_RULE_COMPILE_FAILED": "La regla no se pudo compilar.",
  "error.reason.REQUEST_RULE_RULE_VALIDATION_FAILED":
    "Falló la validación de la regla.",
  "error.reason.REQUEST_RULE_SAMPLE_LIBRARY_NOT_FOUND":
    "No se encontró la biblioteca de ejemplo.",
  "error.reason.REQUEST_RULE_SAMPLE_REQUESTER_NOT_FOUND":
    "No se encontró el solicitante de ejemplo.",
  "error.reason.REQUEST_RULE_SET_NOT_FOUND":
    "No se encontró el conjunto de reglas de solicitudes.",
  "error.reason.REQUEST_RULE_TAG_TOO_LONG":
    "Una etiqueta puede tener como máximo 64 caracteres.",
  "error.reason.REQUEST_RULE_TAG_CONTAINS_UNSUPPORTED_CHARACTER":
    "Una etiqueta contiene un carácter no compatible; usa letras, dígitos, '.', '_', '-' o espacios.",
  "error.reason.REQUEST_RULE_TAG_REQUIRED": "La etiqueta no debe estar vacía.",
  "error.reason.REQUEST_RULE_TAG_USES_RESERVED_PREFIX":
    "Una etiqueta no puede empezar por el prefijo reservado 'scryer:'.",
  "error.reason.RULE_AUTOMATIC_RULE_PACK_UPDATES_REQUIRE_STABLE_PATCH_INSTALLED_MAJOR_MINOR":
    "Las actualizaciones automáticas de paquetes de reglas requieren un parche estable en la versión mayor/menor instalada.",
  "error.reason.RULE_BUNDLED_RULE_PACK_INSTALLATION_CONFLICTED_ANOTHER_CHANGE":
    "La instalación del paquete de reglas incluido entró en conflicto con otro cambio.",
  "error.reason.RULE_BUNDLED_TRASH_PACK_CONTAINS_NO_TEMPLATES":
    "El paquete TRaSH incluido no contiene plantillas.",
  "error.reason.RULE_BUNDLED_TRASH_PACK_INVALID":
    "Paquete TRaSH incluido no válido.",
  "error.reason.RULE_BUNDLED_TRASH_PACK_UNSUPPORTED_IDENTITY_SCHEMA":
    "El paquete TRaSH incluido tiene una identidad o un esquema no compatibles.",
  "error.reason.RULE_CANNOT_ADOPT_DUPLICATE_LEGACY_LOCALE_RULES":
    "No se pueden adoptar reglas de idioma heredadas duplicadas para esta plantilla.",
  "error.reason.RULE_COPYING_TRACKED_RULE_REQUIRES_DISABLING_SOURCE":
    "Copiar una regla rastreada requiere desactivar su origen.",
  "error.reason.RULE_COPY_DISABLES_SOURCE_REQUIRES_COPY_SOURCE_RULE_SET":
    "Para desactivar la regla original se necesita una regla de la que copiar.",
  "error.reason.RULE_ENABLED_TEMPLATES_INVALID":
    "Las plantillas activadas deben ser miembros únicos del paquete seleccionado.",
  "error.reason.RULE_EPISODE_CANNOT_SELECTED_WHEN_TESTING_MOVIE_RULE":
    "No se puede seleccionar un episodio al probar una regla de películas.",
  "error.reason.RULE_EPISODE_DOES_NOT_BELONG_TITLE":
    "El episodio no pertenece a este título.",
  "error.reason.RULE_EPISODE_NOT_FOUND": "No se encontró el episodio.",
  "error.reason.RULE_EPISODE_REQUIRED_WHEN_TESTING_SERIES_ANIME_RULE":
    "Se requiere un episodio al probar una regla de series o anime.",
  "error.reason.RULE_FAILED_BUILD_RULES_ENGINE":
    "No se pudo construir el motor de reglas.",
  "error.reason.RULE_INDEXER_LANGUAGES_TOO_LARGE_SCORING_PREVIEW":
    "Los idiomas del indexador son demasiado extensos para una vista previa de puntuación.",
  "error.reason.RULE_INPUT_RETIRED":
    "La regla usa un campo de entrada retirado.",
  "error.reason.RULE_MANAGED_CONVENIENCE_SETTING":
    "Esta regla la gestiona un ajuste de conveniencia. Cambia el ajuste en lugar de editar la regla directamente.",
  "error.reason.RULE_MANAGED_LOCALE_FILTER_FORBIDDEN":
    "Los paquetes de idioma gestionados de TRaSH Guides usan su política de idioma predefinida y no se pueden filtrar.",
  "error.reason.RULE_MANAGED_TRACKED_RULES_INVALID":
    "Las reglas gestionadas o rastreadas deben copiarse antes de editarlas.",
  "error.reason.RULE_MEDIA_FILE_DOES_NOT_COVER_EPISODE":
    "El archivo multimedia no cubre este episodio.",
  "error.reason.RULE_MEDIA_FILE_NOT_FOUND":
    "No se encontró este archivo multimedia en el título.",
  "error.reason.RULE_ONLY_ONE_ENABLED_RULE_MAY_USE_EXCLUSIVE_GROUP":
    "Solo una regla activada puede usar un grupo exclusivo.",
  "error.reason.RULE_PACK_ALREADY_INSTALLED":
    "Este paquete de reglas ya está instalado.",
  "error.reason.RULE_PACK_FACET_INVALID":
    "El tipo del paquete de reglas no es válido.",
  "error.reason.RULE_PACK_INSTALLATION_CONFLICTED_ANOTHER_CHANGE":
    "La instalación del paquete de reglas entró en conflicto con otro cambio.",
  "error.reason.RULE_PACK_PRIORITY_TEMPLATE_ID_DUPLICATED":
    "ID de plantilla de prioridad del paquete de reglas duplicado.",
  "error.reason.RULE_PACK_SETTINGS_REFERENCE_UNKNOWN_REMOVED_TEMPLATE":
    "Los ajustes del paquete de reglas hacen referencia a una plantilla desconocida o eliminada.",
  "error.reason.RULE_PACK_TEMPLATE_ID_DUPLICATED":
    "ID de plantilla del paquete de reglas duplicado.",
  "error.reason.RULE_PACK_UPDATE_INVALID":
    "La actualización del paquete de reglas debe ser una versión más reciente.",
  "error.reason.RULE_PACK_UP_TO_DATE":
    "El paquete de reglas ya está actualizado.",
  "error.reason.RULE_PACK_VERSION_DIGEST_DID_NOT_MATCH_VERIFIED_CATALOG_RELEASE":
    "La versión o el resumen del paquete de reglas no coincidió con la publicación verificada del catálogo.",
  "error.reason.RULE_PREVIEW_CANNOT_EDIT_COPY_RULE_SAME_TIME":
    "Una vista previa no puede editar y copiar una regla al mismo tiempo.",
  "error.reason.RULE_PREVIEW_REQUIRES_EITHER_DRAFT_SAVED_RULE_SET":
    "Una vista previa requiere un borrador o un conjunto de reglas guardado.",
  "error.reason.RULE_PUBLISHED_INVALID":
    "La fecha de publicación debe ser una marca de tiempo RFC 2822 o RFC 3339.",
  "error.reason.RULE_RELEASE_NAME_TOO_LARGE_SCORING_PREVIEW":
    "El nombre del lanzamiento es demasiado largo para una vista previa de puntuación.",
  "error.reason.RULE_RULES_PACK_CANNOT_COPIED":
    "Las reglas de este paquete no se pueden copiar.",
  "error.reason.RULE_SET_FIELD_REQUIRED":
    "Se debe indicar al menos un campo del conjunto de reglas.",
  "error.reason.RULE_SET_NOT_FOUND": "No se encontró el conjunto de reglas.",
  "error.reason.RULE_SET_NOT_TRACKED_RULE_PACK":
    "El conjunto de reglas no lo rastrea ningún paquete de reglas.",
  "error.reason.RULE_SIZE_BYTES_CANNOT_NEGATIVE":
    "El tamaño en bytes no puede ser negativo.",
  "error.reason.RULE_SOURCE_INVALID":
    "El código fuente de la regla no es válido.",
  "error.reason.RULE_SOURCE_USES_RETIRED_FIELDS":
    "El código fuente de la regla usa campos retirados.",
  "error.reason.RULE_STORED_MEDIA_FILE_SCORED_OWN_SIZE_LISTING_FACTS":
    "Un archivo multimedia guardado se puntúa a partir de su propio tamaño y de los datos de su listado; los datos de tamaño y listado solo se aplican a un nombre de lanzamiento.",
  "error.reason.RULE_TAG_FILTER_ONLY_APPLIES_MANAGED_RULE_SETS":
    "Un filtro de etiquetas solo se aplica a conjuntos de reglas gestionados.",
  "error.reason.RULE_TARGETS_PERSON":
    "Las reglas de solicitudes no pueden apuntar a una persona.",
  "error.reason.RULE_TESTING_SAVED_RULE_CANNOT_INCLUDE_DRAFT_EDIT_COPY_CONTEXT":
    "Probar una regla guardada no puede incluir un contexto de borrador, edición o copia.",
  "error.reason.RULE_TEST_EITHER_RELEASE_NAME_STORED_MEDIA_FILE_NOT_BOTH":
    "Prueba un nombre de lanzamiento o un archivo multimedia guardado, no ambos.",
  "error.reason.RULE_TITLE_EITHER_RELEASE_NAME_STORED_MEDIA_FILE_REQUIRED":
    "Se requieren el título y un nombre de lanzamiento o un archivo multimedia guardado.",
  "error.reason.RULE_TITLE_REQUIRED": "Se requiere un título.",
  "error.reason.RULE_TRACKED_COMMUNITY_PACK":
    "Esta regla la rastrea un paquete de la comunidad. Cambia sus ajustes a través del paquete rastreado para que las revisiones de pertenencia sigan siendo atómicas, o cópiala para personalizar su contenido.",
  "error.reason.RULE_TRACKED_RULE_PACK_AUTOMATIC_UPDATES_DISABLED":
    "Las actualizaciones automáticas del paquete de reglas rastreado están desactivadas.",
  "error.reason.RULE_TRACKED_RULE_PACK_CHANGED":
    "El paquete de reglas rastreado cambió; recarga y reinténtalo.",
  "error.reason.RULE_TRACKED_RULE_PACK_NOT_FOUND":
    "No se encontró el paquete de reglas rastreado.",
  "error.reason.RULE_TRACKED_RULE_REQUIRED": "Falta una regla rastreada.",
  "error.reason.RULE_VALIDATION_ERROR": "Error de validación de la regla.",
  "error.reason.RULE_VALIDATION_FAILED": "Falló la validación de la regla.",
  "error.reason.RULE_VERSION_INVALID":
    "La versión no es una versión semántica válida.",
  "error.reason.RULE_VOTES_CANNOT_NEGATIVE":
    "Los votos no pueden ser negativos.",
  "error.reason.SCRIPTS_SCHEDULE_INVALID":
    "La programación del script no es válida.",
  "error.reason.STANDBY_NOT_FOUND": "Este candidato guardado ya no existe.",
  "error.reason.STANDBY_NOT_AVAILABLE":
    "Este candidato guardado ya no está disponible. Actualiza la lista e inténtalo de nuevo.",
  "error.reason.STANDBY_NOT_QUEUEABLE":
    "La publicación guardada no se pudo poner en cola. Sigue disponible para reintentar.",
  "error.reason.STANDBY_RELEASE_BLOCKLISTED":
    "Esta publicación está en la lista de bloqueo del título. Quítala de la lista de bloqueo para ponerla en cola.",
  "error.reason.STANDBY_ALREADY_ACTIVE":
    "Esta publicación ya está en la cola de descargas.",
  "error.reason.STANDBY_TITLE_BUSY":
    "Hay otra búsqueda o acción de cola en curso para este título. Inténtalo de nuevo cuando termine.",
  "error.reason.SECURITY_ACCOUNT_NO_PASSWORD_SET":
    "La cuenta no tiene contraseña establecida.",
  "error.reason.SECURITY_ACTOR_CAPABILITY_CLAIM_UNKNOWN":
    "Declaración de capacidad del actor desconocida.",
  "error.reason.SECURITY_ADMIN_DISABLED_SCRYER_DISABLE_DEFAULT_ADMIN":
    "Admin está desactivado por SCRYER_DISABLE_DEFAULT_ADMIN; quita ese ajuste y reinicia antes de usar el administrador predeterminado.",
  "error.reason.SECURITY_ADMIN_PASSWORD_REQUIRED":
    "Se requiere la contraseña del administrador.",
  "error.reason.SECURITY_ADMIN_RESET_PASSWORD_REQUIRED":
    "SCRYER_ADMIN_PASSWORD_RESET requiere SCRYER_ADMIN_PASSWORD o SCRYER_ADMIN_PASSWORD_FILE.",
  "error.reason.SECURITY_ADMIN_USERNAME_REQUIRED":
    "Se requiere el nombre de usuario del administrador.",
  "error.reason.SECURITY_ALTERNATIVE_LOCAL_ADMIN_REQUIRED":
    "SCRYER_DISABLE_DEFAULT_ADMIN requiere otro administrador completo local activado con una contraseña utilizable.",
  "error.reason.SECURITY_ANONYMOUS_RESERVED_AUTHLESS_AUDIT_ATTRIBUTION":
    "Anonymous está reservado para la atribución de auditoría sin autenticación.",
  "error.reason.SECURITY_AUTHENTICATION_SESSION_INVALIDATED":
    "La sesión de autenticación se invalidó.",
  "error.reason.SECURITY_BACKUP_BUNDLE_ENCRYPTED_REQUIRES_PASSWORD":
    "Este paquete de copia de seguridad está cifrado y requiere una contraseña.",
  "error.reason.SECURITY_BACKUP_BUNDLE_ENTRY_TYPE_UNSUPPORTED":
    "Esta copia de seguridad contiene algo distinto de archivos y carpetas, así que no se puede restaurar.",
  "error.reason.SECURITY_BACKUP_BUNDLE_INVALID":
    "El paquete de copia de seguridad no es válido.",
  "error.reason.SECURITY_BACKUP_BUNDLE_NOT_FOUND":
    "No se encontró el paquete de copia de seguridad.",
  "error.reason.SECURITY_BACKUP_BUNDLE_SCRATCH_SPACE_LOW":
    "No hay suficiente espacio libre en disco para desempaquetar esta copia de seguridad y restaurarla.",
  "error.reason.SECURITY_BACKUP_BUNDLE_STILL_BEING_CREATED":
    "El paquete de copia de seguridad todavía se está creando.",
  "error.reason.SECURITY_BACKUP_BUNDLE_TABLE_SET_DOES_NOT_MATCH_CURRENT_RESTORE_CATALOG":
    "Las tablas de la copia de seguridad no coinciden con lo que esta versión de Scryer puede restaurar.",
  "error.reason.SECURITY_BACKUP_BUNDLE_TOO_MANY_ENTRIES":
    "Esta copia de seguridad contiene más entradas de las que tiene una copia de seguridad de Scryer, así que no se puede restaurar.",
  "error.reason.SECURITY_BACKUP_CHECKSUM_MANIFEST_INCOMPLETE":
    "El manifiesto de sumas de comprobación de la copia de seguridad está incompleto.",
  "error.reason.SECURITY_BACKUP_CHECKSUM_MISMATCH":
    "Una suma de comprobación de la copia de seguridad no coincide.",
  "error.reason.SECURITY_BACKUP_CREATION_FAILED":
    "No se pudo crear la copia de seguridad.",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_SUBJECT_UNKNOWN":
    "Sujeto de descarga de la copia de seguridad desconocido.",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_TOKEN_FILENAME_DOES_NOT_MATCH_REQUEST":
    "El nombre de archivo del token de descarga de la copia de seguridad no coincide con la solicitud.",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_TOKEN_INVALID":
    "Token de descarga de la copia de seguridad no válido.",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_TOKEN_KIND_INVALID":
    "Tipo de token de descarga de la copia de seguridad no válido.",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_TOKEN_SUBJECT_DOES_NOT_MATCH_ACTOR":
    "El sujeto del token de descarga de la copia de seguridad no coincide con el actor.",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_TOKEN_SUBJECT_EMPTY":
    "El sujeto del token de descarga de la copia de seguridad está vacío.",
  "error.reason.SECURITY_BACKUP_ENCRYPTION_METADATA_INVALID":
    "Los metadatos de cifrado de la copia de seguridad no son válidos.",
  "error.reason.SECURITY_BACKUP_EXPORT_REQUIRES_CONFIGURED_ENCRYPTION_MASTER_KEY":
    "La exportación de copias de seguridad requiere una clave maestra de cifrado configurada.",
  "error.reason.SECURITY_BACKUP_EXPORT_REQUIRES_NON_EMPTY_PASSWORD":
    "La exportación de copias de seguridad requiere una contraseña no vacía.",
  "error.reason.SECURITY_BACKUP_FILENAME_INVALID":
    "Nombre de archivo de la copia de seguridad no válido.",
  "error.reason.SECURITY_BACKUP_FORMAT_VERSION_UNSUPPORTED":
    "Esta versión del formato de copia de seguridad no es compatible.",
  "error.reason.SECURITY_BACKUP_MANIFEST_INVALID":
    "El manifiesto de la copia de seguridad no es válido.",
  "error.reason.SECURITY_BACKUP_MANIFEST_MISSING":
    "Falta el manifiesto de la copia de seguridad.",
  "error.reason.SECURITY_BACKUP_METADATA_NOT_FOUND":
    "No se encontraron los metadatos de la copia de seguridad.",
  "error.reason.SECURITY_BACKUP_PART_PATH_ESCAPES_BUNDLE_ROOT":
    "La ruta de una parte de la copia de seguridad sale de la raíz del paquete.",
  "error.reason.SECURITY_BACKUP_PART_PATH_INVALID":
    "La ruta de una parte de la copia de seguridad debe ser un archivo normal.",
  "error.reason.SECURITY_BACKUP_PART_PATH_UNREADABLE":
    "La ruta de una parte de la copia de seguridad no se puede leer.",
  "error.reason.SECURITY_BACKUP_PASSWORD_REQUIRED_FULL_BACKUPS":
    "Se requiere una contraseña para las copias de seguridad completas.",
  "error.reason.SECURITY_BACKUP_SECRETS_PAYLOAD_INVALID":
    "El contenido de secretos de la copia de seguridad no es válido.",
  "error.reason.SECURITY_BACKUP_SECRETS_PAYLOAD_MISSING":
    "Falta el contenido de secretos de la copia de seguridad.",
  "error.reason.SECURITY_BOOTSTRAP_ADMINISTRATOR_NO_USABLE_CREDENTIALS":
    "El administrador inicial no tiene credenciales utilizables.",
  "error.reason.SECURITY_BOOTSTRAP_ADMIN_PASSWORD_REQUIRED":
    "Un nuevo administrador inicial requiere SCRYER_ADMIN_PASSWORD o SCRYER_ADMIN_PASSWORD_FILE.",
  "error.reason.SECURITY_CANNOT_CHANGE_LOGIN_STATUS_CURRENT_USER":
    "No se puede cambiar el estado de inicio de sesión del usuario actual.",
  "error.reason.SECURITY_CANNOT_CREATE_ADMIN_WHILE_SCRYER_DISABLE_DEFAULT_ADMIN_TRUE":
    "No se puede crear admin mientras SCRYER_DISABLE_DEFAULT_ADMIN sea true.",
  "error.reason.SECURITY_CANNOT_DELETE_CURRENT_USER":
    "No se puede eliminar el usuario actual.",
  "error.reason.SECURITY_CANNOT_DELETE_DEFAULT_ADMIN":
    "No se puede eliminar el administrador predeterminado; desactiva su inicio de sesión en su lugar.",
  "error.reason.SECURITY_CANNOT_DELETE_LAST_FULL_ADMINISTRATOR":
    "No se puede eliminar el último administrador completo.",
  "error.reason.SECURITY_CANNOT_DEMOTE_LAST_FULL_ADMINISTRATOR":
    "No se puede degradar al último administrador completo.",
  "error.reason.SECURITY_CANNOT_DISABLE_ADMIN_WITHOUT_ANOTHER_USABLE_ADMINISTRATOR":
    "No se puede desactivar admin sin otro administrador utilizable.",
  "error.reason.SECURITY_CANNOT_DISABLE_LAST_USABLE_FULL_ADMINISTRATOR":
    "No se puede desactivar el último administrador completo utilizable.",
  "error.reason.SECURITY_CANNOT_PROVISION_SELECT_ADMIN_WHILE_SCRYER_DISABLE_DEFAULT_ADMIN_TRUE":
    "No se puede aprovisionar ni seleccionar admin mientras SCRYER_DISABLE_DEFAULT_ADMIN sea true.",
  "error.reason.SECURITY_CANNOT_REMOVE_OWN_USER_MANAGEMENT_PERMISSION_MANAGEMENT_ACCESS":
    "No puedes quitar tu propio acceso de gestión de usuarios o de gestión de permisos.",
  "error.reason.SECURITY_CANNOT_RESET_OWN_AUTHENTICATION_FACTORS":
    "No puedes restablecer tus propios factores de autenticación.",
  "error.reason.SECURITY_CANNOT_RESOLVE_BACKUP_DOWNLOAD_SIGNING_KEY_ACTOR":
    "No se puede resolver la clave de firma de descarga de copias de seguridad para este usuario.",
  "error.reason.SECURITY_CANNOT_RESOLVE_RELEASE_CANDIDATE_SIGNING_KEY_ACTOR":
    "No se puede resolver la clave de firma de candidatos de lanzamiento para este usuario.",
  "error.reason.SECURITY_CONNECTION_DISABLED":
    "Esta conexión de inicio de sesión está desactivada.",
  "error.reason.SECURITY_CONNECTION_NOT_CONFIGURED":
    "Esta conexión de inicio de sesión no está configurada para el inicio de sesión externo.",
  "error.reason.SECURITY_COULD_NOT_ALLOCATE_SCRYER_USERNAME_EXTERNAL_ACCOUNT":
    "No se pudo asignar un nombre de usuario de Scryer a la cuenta externa.",
  "error.reason.SECURITY_CREDENTIALS_INVALID": "Credenciales no válidas.",
  "error.reason.SECURITY_CREDENTIALS_UNAVAILABLE":
    "Credenciales no disponibles.",
  "error.reason.SECURITY_CURRENT_PASSWORD_INCORRECT":
    "La contraseña actual es incorrecta.",
  "error.reason.SECURITY_CURRENT_PASSWORD_INVALID":
    "Contraseña actual no válida.",
  "error.reason.SECURITY_CURRENT_PASSWORD_REQUIRED":
    "Se requiere la contraseña actual.",
  "error.reason.SECURITY_CURRENT_PASSWORD_REQUIRED_REAUTHENTICATION":
    "Se requiere la contraseña actual para volver a autenticarte.",
  "error.reason.SECURITY_DISCOVERABLE_PASSKEY_CREDENTIAL_CHANGED_DURING_AUTHENTICATION":
    "La credencial de llave de acceso detectable cambió durante la autenticación.",
  "error.reason.SECURITY_DISCOVERABLE_PASSKEY_CREDENTIAL_DOES_NOT_BELONG_RESOLVED_USER":
    "La credencial de llave de acceso detectable no pertenece al usuario resuelto.",
  "error.reason.SECURITY_DISCOVERABLE_PASSKEY_CREDENTIAL_NOT_FOUND":
    "No se encontró la credencial de llave de acceso detectable.",
  "error.reason.SECURITY_EMBY_ACCOUNT_ALREADY_LINKED_INVITED":
    "La cuenta de Emby ya está vinculada o invitada.",
  "error.reason.SECURITY_EMBY_CONNECTION_NO_VERIFIED_SERVER_IDENTITY":
    "La conexión de Emby no tiene una identidad de servidor verificada.",
  "error.reason.SECURITY_EMBY_CONNECT_SIGN_DISABLED_CONNECTION":
    "El inicio de sesión con Emby Connect está desactivado para esta conexión.",
  "error.reason.SECURITY_EMBY_INVITES_REQUIRE_SAVED_INTEGRATION_API_KEY":
    "Las invitaciones de Emby requieren una clave de API de integración guardada.",
  "error.reason.SECURITY_EMBY_INVITES_REQUIRE_SELECTING_EMBY_USER_PICKER":
    "Las invitaciones de Emby requieren seleccionar un usuario de Emby en el selector.",
  "error.reason.SECURITY_EMBY_SIGN_FAILED":
    "Falló el inicio de sesión con Emby.",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_HEADER_TRUNCATED":
    "El encabezado de la copia de seguridad cifrada está truncado.",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_METADATA_HEADER_TRUNCATED":
    "El encabezado de metadatos de la copia de seguridad cifrada está truncado.",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_METADATA_TRUNCATED":
    "Los metadatos de la copia de seguridad cifrada están truncados.",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_PAYLOAD_LENGTH_INVALID":
    "La longitud del contenido de la copia de seguridad cifrada no es válida.",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_PAYLOAD_LENGTH_TRUNCATED":
    "La longitud del contenido de la copia de seguridad cifrada está truncada.",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_PAYLOAD_TRUNCATED_INVALID":
    "El contenido de la copia de seguridad cifrada está truncado o no es válido.",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_VERSION_UNSUPPORTED":
    "Esta versión de copia de seguridad cifrada no es compatible.",
  "error.reason.SECURITY_EXTERNALLY_MANAGED_USERS_CANNOT_SET_SCRYER_PASSWORD":
    "Los usuarios gestionados externamente no pueden establecer una contraseña de Scryer.",
  "error.reason.SECURITY_EXTERNAL_ACCOUNT_DISABLED":
    "La cuenta externa está desactivada.",
  "error.reason.SECURITY_EXTERNAL_ACCOUNT_DISABLED_INVALID":
    "La cuenta externa está desactivada y debe repararla un administrador.",
  "error.reason.SECURITY_EXTERNAL_ACCOUNT_NOT_FOUND":
    "No se encontró la cuenta externa.",
  "error.reason.SECURITY_EXTERNAL_ACCOUNT_NOT_INVITED":
    "La cuenta externa no está invitada.",
  "error.reason.SECURITY_FAILED_COMPUTE_NEXT_BACKUP_DAY":
    "No se pudo calcular el próximo día de copia de seguridad.",
  "error.reason.SECURITY_FAILED_DECRYPT_BACKUP_BUNDLE":
    "No se pudo descifrar el paquete de copia de seguridad: contraseña incorrecta o datos dañados.",
  "error.reason.SECURITY_FAILED_DERIVE_BACKUP_ENCRYPTION_KEY_PASSWORD":
    "No se pudo derivar la clave de cifrado de la copia de seguridad a partir de la contraseña.",
  "error.reason.SECURITY_FAILED_FINISH_DISCOVERABLE_PASSKEY_AUTHENTICATION":
    "No se pudo completar la autenticación con llave de acceso detectable.",
  "error.reason.SECURITY_FAILED_FINISH_PASSKEY_AUTHENTICATION":
    "No se pudo completar la autenticación con llave de acceso.",
  "error.reason.SECURITY_FAILED_FINISH_PASSKEY_REGISTRATION":
    "No se pudo completar el registro de la llave de acceso.",
  "error.reason.SECURITY_FAILED_IDENTIFY_DISCOVERABLE_PASSKEY_AUTHENTICATION":
    "No se pudo identificar la autenticación con llave de acceso detectable.",
  "error.reason.SECURITY_FAILED_RESOLVE_CONFIGURED_LOCAL_BACKUP_TIME":
    "No se pudo resolver la hora local configurada de la copia de seguridad.",
  "error.reason.SECURITY_FAILED_START_DISCOVERABLE_PASSKEY_AUTHENTICATION":
    "No se pudo iniciar la autenticación con llave de acceso detectable.",
  "error.reason.SECURITY_FAILED_START_PASSKEY_AUTHENTICATION":
    "No se pudo iniciar la autenticación con llave de acceso.",
  "error.reason.SECURITY_FAILED_START_PASSKEY_REGISTRATION":
    "No se pudo iniciar el registro de la llave de acceso.",
  "error.reason.SECURITY_JELLYFIN_ACCOUNT_ALREADY_LINKED_INVITED":
    "La cuenta de Jellyfin ya está vinculada o invitada.",
  "error.reason.SECURITY_JELLYFIN_CONNECTION_AUTHORIZATION_CHANGED":
    "La autorización de la conexión de Jellyfin cambió.",
  "error.reason.SECURITY_JELLYFIN_CONNECTION_UNAVAILABLE":
    "La conexión de Jellyfin no está disponible.",
  "error.reason.SECURITY_JELLYFIN_CREDENTIALS_INVALID":
    "Credenciales de Jellyfin no válidas.",
  "error.reason.SECURITY_JELLYFIN_INVITES_REQUIRE_SELECTING_JELLYFIN_USER_PICKER":
    "Las invitaciones de Jellyfin requieren seleccionar un usuario de Jellyfin en el selector.",
  "error.reason.SECURITY_JELLYFIN_INVITE_API_KEY_REQUIRED":
    "Las invitaciones de Jellyfin requieren una clave de API de Jellyfin guardada para que Scryer pueda resolver el id de usuario inmutable.",
  "error.reason.SECURITY_JELLYFIN_LINK_AUTHORIZATION_CHANGED":
    "La autorización del vínculo de Jellyfin cambió.",
  "error.reason.SECURITY_JELLYFIN_USER_ID_INVALID":
    "El ID de usuario de Jellyfin no es válido.",
  "error.reason.SECURITY_JELLYFIN_USER_VERIFICATION_FAILED":
    "Falló la verificación del usuario de Jellyfin.",
  "error.reason.SECURITY_LAST_EXTERNAL_LOGIN_REMOVAL_FORBIDDEN":
    "No se puede desvincular el último inicio de sesión externo sin una contraseña local o una llave de acceso.",
  "error.reason.SECURITY_LOGIN_VERIFICATION_CHALLENGE_ALREADY_USED":
    "El desafío de verificación del inicio de sesión ya se usó.",
  "error.reason.SECURITY_LOGIN_VERIFICATION_CHALLENGE_EXPIRED":
    "El desafío de verificación del inicio de sesión ha caducado.",
  "error.reason.SECURITY_LOGIN_VERIFICATION_CHALLENGE_INVALIDATED":
    "El desafío de verificación del inicio de sesión se invalidó.",
  "error.reason.SECURITY_LOGIN_VERIFICATION_CHALLENGE_UNAVAILABLE":
    "El desafío de verificación del inicio de sesión no está disponible.",
  "error.reason.SECURITY_LOGIN_VERIFICATION_USER_UNAVAILABLE":
    "El usuario de la verificación del inicio de sesión no está disponible.",
  "error.reason.SECURITY_MALFORMED_BACKUP_DOWNLOAD_TOKEN":
    "Token de descarga de la copia de seguridad con formato incorrecto.",
  "error.reason.SECURITY_MALFORMED_TOKEN": "Token con formato incorrecto.",
  "error.reason.SECURITY_MANUAL_BACKUP_ALREADY_RUNNING":
    "Ya hay una copia de seguridad manual en curso.",
  "error.reason.SECURITY_NEW_PASSWORD_MUST_DIFFER_TEMPORARY_PASSWORD":
    "La nueva contraseña debe ser distinta de la contraseña temporal.",
  "error.reason.SECURITY_NOT_ENABLED":
    "Este proveedor de inicio de sesión no está activado para este uso.",
  "error.reason.SECURITY_OAUTH_CLIENT_UNAVAILABLE":
    "El cliente OAuth no está disponible.",
  "error.reason.SECURITY_OAUTH_GRANT_UNAVAILABLE":
    "La concesión OAuth no es apta para la vinculación con Jellyfin.",
  "error.reason.SECURITY_OAUTH_TOKENS_CANNOT_CARRY_ACTOR_CAPABILITIES":
    "Los tokens OAuth no pueden llevar capacidades de actor.",
  "error.reason.SECURITY_OAUTH_TOKENS_CANNOT_CARRY_APP_PERMISSIONS":
    "Los tokens OAuth no pueden llevar permisos de la aplicación.",
  "error.reason.SECURITY_OAUTH_TOKEN_CLAIMS_INVALID":
    "Declaraciones del token OAuth no válidas.",
  "error.reason.SECURITY_PASSKEY_AUTHENTICATION_NOT_CONFIGURED":
    "La autenticación con llave de acceso no está configurada.",
  "error.reason.SECURITY_PASSKEY_AUTHENTICATION_RESPONSE_PAYLOAD_INVALID":
    "Contenido de la respuesta de autenticación con llave de acceso no válido.",
  "error.reason.SECURITY_PASSKEY_AUTHENTICATION_UNAVAILABLE_WHILE_FORM_LOGIN_DISABLED":
    "La autenticación con llave de acceso no está disponible mientras el inicio de sesión con formulario esté desactivado.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_DOES_NOT_BELONG_CURRENT_USER":
    "El desafío de la llave de acceso no pertenece al usuario actual.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_DOES_NOT_BELONG_LOGIN_VERIFICATION":
    "El desafío de la llave de acceso no pertenece a esta verificación del inicio de sesión.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_EXPIRED":
    "El desafío de la llave de acceso ha caducado.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_NOT_ACTOR_BOUND":
    "El desafío de la llave de acceso no está vinculado a un actor.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_NOT_AUTHENTICATION_CEREMONY":
    "El desafío de la llave de acceso no es una ceremonia de autenticación.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_NOT_FOUND":
    "No se encontró el desafío de la llave de acceso.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_NOT_REGISTRATION_CEREMONY":
    "El desafío de la llave de acceso no es una ceremonia de registro.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_SESSION_INVALIDATED":
    "La sesión del desafío de la llave de acceso se ha invalidado.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_STORED_AUTHENTICATION_CEREMONY":
    "El desafío de la llave de acceso guardó una ceremonia de autenticación.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_STORED_REGISTRATION_CEREMONY":
    "El desafío de la llave de acceso guardó una ceremonia de registro.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_UNEXPECTED_AUTHENTICATION_PURPOSE":
    "El desafío de la llave de acceso tiene un propósito de autenticación inesperado.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_UNEXPECTED_REGISTRATION_PURPOSE":
    "El desafío de la llave de acceso tiene un propósito de registro inesperado.",
  "error.reason.SECURITY_PASSKEY_CREDENTIAL_CHANGED_DURING_AUTHENTICATION":
    "La credencial de la llave de acceso cambió durante la autenticación.",
  "error.reason.SECURITY_PASSKEY_CREDENTIAL_DOES_NOT_BELONG_CHALLENGE_USER":
    "La credencial de la llave de acceso no pertenece al usuario del desafío.",
  "error.reason.SECURITY_PASSKEY_CREDENTIAL_DOES_NOT_BELONG_LOGIN_VERIFICATION":
    "La credencial de la llave de acceso no pertenece a esta verificación del inicio de sesión.",
  "error.reason.SECURITY_PASSKEY_CREDENTIAL_ID_ALREADY_REGISTERED":
    "Ya hay registrada una llave de acceso con este id de credencial.",
  "error.reason.SECURITY_PASSKEY_CREDENTIAL_NOT_FOUND":
    "No se encontró la credencial de la llave de acceso.",
  "error.reason.SECURITY_PASSKEY_FACTOR_UNAVAILABLE":
    "El factor de llave de acceso ya no está disponible.",
  "error.reason.SECURITY_PASSKEY_REAUTHENTICATION_CHALLENGE_BELONGS_ANOTHER_USER":
    "El desafío de reautenticación con llave de acceso pertenece a otro usuario.",
  "error.reason.SECURITY_PASSKEY_REAUTHENTICATION_UNAVAILABLE_ACCOUNT":
    "La reautenticación con llave de acceso no está disponible para esta cuenta.",
  "error.reason.SECURITY_PASSKEY_REGISTRATION_RESPONSE_PAYLOAD_INVALID":
    "Contenido de la respuesta de registro de la llave de acceso no válido.",
  "error.reason.SECURITY_PASSWORD_CHANGE_ENROLLMENT_TOKEN_CLAIMS_INVALID":
    "Declaraciones del token de registro de cambio de contraseña no válidas.",
  "error.reason.SECURITY_PASSWORD_HASH_VERSION_UNSUPPORTED":
    "Versión del hash de contraseña no compatible.",
  "error.reason.SECURITY_PASSWORD_OUT_OF_RANGE":
    "La contraseña debe tener al menos {{minLength}} caracteres.",
  "error.passwordLengthRequirement":
    "La contraseña no cumple el requisito de longitud configurado.",
  "error.reason.SECURITY_PASSWORD_REAUTHENTICATION_UNAVAILABLE_ACCOUNT":
    "La reautenticación con contraseña no está disponible para esta cuenta.",
  "error.reason.SECURITY_PASSWORD_REQUIRED": "Se requiere la contraseña.",
  "error.reason.SECURITY_PLEX_ACCOUNT_ALREADY_LINKED_INVITED":
    "La cuenta de Plex ya está vinculada o invitada.",
  "error.reason.SECURITY_PLEX_INVITES_REQUIRE_SELECTING_PLEX_USER_PICKER":
    "Las invitaciones de Plex requieren seleccionar un usuario de Plex en el selector.",
  "error.reason.SECURITY_PLEX_INVITE_TOKEN_REQUIRED":
    "Las invitaciones de Plex requieren un token de Plex guardado para que Scryer pueda resolver el id de usuario inmutable.",
  "error.reason.SECURITY_PLEX_SERVER_DISCOVERY_REQUIRED_BEFORE_USING_PLEX_AUTH":
    "Se requiere descubrir el servidor Plex antes de usar Plex para la autenticación.",
  "error.reason.SECURITY_PREPARED_BACKUP_DIRECTORY_CONTAINS_UNSUPPORTED_ENTRY":
    "El directorio de copia de seguridad preparado contiene una entrada no compatible.",
  "error.reason.SECURITY_RECOVERY_ADMIN_LOGIN_MANAGED_ENVIRONMENT":
    "El inicio de sesión de recovery-admin lo gestiona el entorno.",
  "error.reason.SECURITY_RECOVERY_ADMIN_USER_EXTERNALLY_MANAGED_CANNOT_REPAIRED_LOCAL_LOGIN":
    "El usuario administrador de recuperación se gestiona externamente y no se puede reparar para el inicio de sesión local.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_EXPIRED":
    "El candidato de lanzamiento caducó; vuelve a buscar.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_EMPTY_EPISODE_SET_SCOPE":
    "El token del candidato de lanzamiento tiene un ámbito de conjunto de episodios vacío.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_KIND_INVALID":
    "Tipo de token del candidato de lanzamiento no válido.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_MISSING_COLLECTION_SCOPE_ID":
    "Al token del candidato de lanzamiento le falta el id del ámbito de colección.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_MISSING_EPISODE_SCOPE_ID":
    "Al token del candidato de lanzamiento le falta el id del ámbito de episodio.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_MISSING_EPISODE_SET_SCOPE_ID":
    "Al token del candidato de lanzamiento le falta el id del ámbito de conjunto de episodios.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_MISSING_SERIES_MOVIE_SCOPE_ID":
    "Al token del candidato de lanzamiento le falta el id del ámbito de película de la serie.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_REQUIRES_SOURCE_HINT":
    "El token del candidato de lanzamiento requiere una pista de origen.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_REQUIRES_SOURCE_TITLE":
    "El token del candidato de lanzamiento requiere un título de origen.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_SCOPE_DOES_NOT_MATCH_REQUEST":
    "El ámbito del token del candidato de lanzamiento no coincide con la solicitud.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_SUBJECT_DOES_NOT_MATCH_ACTOR":
    "El sujeto del token del candidato de lanzamiento no coincide con el actor.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_TITLE_DOES_NOT_MATCH_REQUEST":
    "El título del token del candidato de lanzamiento no coincide con la solicitud.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_UNKNOWN_SCOPE":
    "El token del candidato de lanzamiento tiene un ámbito desconocido.",
  "error.reason.SECURITY_RELEASE_REPORTS_SEEDERS_BELOW_MINIMUM_INDEXER":
    "El lanzamiento indica menos seeders que el mínimo de este indexador.",
  "error.reason.SECURITY_REQUESTED_LOGIN_VERIFICATION_FACTOR_UNAVAILABLE":
    "El factor de verificación del inicio de sesión solicitado no está disponible.",
  "error.reason.SECURITY_RESERVED_INSTANCE_RECOVERY":
    "El nombre de usuario recovery-admin está reservado para la recuperación de la instancia.",
  "error.reason.SECURITY_RESTRICTED_AUTHENTICATION_TOKENS_CANNOT_CARRY_ACTOR_CAPABILITIES":
    "Los tokens de autenticación restringidos no pueden llevar capacidades de actor.",
  "error.reason.SECURITY_SCRYER_ADMIN_USERNAME_CONFLICTS_EXISTING_USERNAME":
    "SCRYER_ADMIN_USERNAME entra en conflicto con un nombre de usuario existente; usa su escritura exacta guardada.",
  "error.reason.SECURITY_SCRYER_ADMIN_USERNAME_MUST_NAME_NON_RESERVED_LOCAL_ADMINISTRATOR":
    "SCRYER_ADMIN_USERNAME debe nombrar a un administrador local no reservado.",
  "error.reason.SECURITY_SELECTED_BOOTSTRAP_ACCOUNT_MUST_ALREADY_ENABLED_LOCAL_FULL_ADMINISTRATOR":
    "La cuenta inicial seleccionada ya debe ser un administrador completo local activado; usa la recuperación en caso de bloqueo.",
  "error.reason.SECURITY_SELECTED_EMBY_USER_NOT_FOUND_CONFIGURED_SERVER":
    "No se encontró el usuario de Emby seleccionado en el servidor configurado.",
  "error.reason.SECURITY_SELECTED_JELLYFIN_USER_NOT_FOUND_CONFIGURED_SERVER":
    "No se encontró el usuario de Jellyfin seleccionado en el servidor configurado.",
  "error.reason.SECURITY_SELECTED_PLEX_USER_NOT_FOUND_CONFIGURED_ACCOUNT":
    "No se encontró el usuario de Plex seleccionado en la cuenta configurada.",
  "error.reason.SECURITY_SESSION_DURATION_OUT_OF_RANGE":
    "La duración de la sesión debe estar entre 1 y 365 días.",
  "error.reason.SECURITY_TOKEN_INVALID": "Token no válido.",
  "error.reason.SECURITY_TOKEN_SUBJECT_NO_LONGER_EXISTS":
    "El sujeto del token ya no existe.",
  "error.reason.SECURITY_TOKEN_SUBJECT_UNKNOWN":
    "Sujeto del token desconocido.",
  "error.reason.SECURITY_TOTP_ALREADY_ENABLED": "TOTP ya está activado.",
  "error.reason.SECURITY_TOTP_CHALLENGE_NOT_FOUND":
    "El desafío TOTP caducó o no existe. Vuelve a iniciar sesión.",
  "error.reason.SECURITY_TOTP_ENROLLMENT_CHALLENGE_EXPIRED":
    "El desafío de registro de TOTP ha caducado.",
  "error.reason.SECURITY_USERNAME_REQUIRED":
    "Se requiere el nombre de usuario.",
  "error.reason.SECURITY_USER_ALREADY_EXISTS": "Este usuario ya existe.",
  "error.reason.SECURITY_USER_NOT_FOUND": "No se encontró el usuario.",
  "error.reason.SECURITY_USE_CHANGE_OWN_PASSWORD_UPDATE_OWN_PASSWORD":
    "Cambia tu propia contraseña desde tu perfil, no desde la gestión de usuarios.",
  "error.reason.SECURITY_V2_PASSWORD_HASH_INVALID":
    "Hash de contraseña v2 no válido.",
  "error.reason.SECURITY_VERIFIED_EXTERNAL_IDENTITY_CONNECTION_DID_NOT_MATCH_REQUESTED_CONNECTION":
    "La conexión de la identidad externa verificada no coincidió con la conexión solicitada.",
  "error.reason.SECURITY_VERIFIED_EXTERNAL_IDENTITY_PROVIDER_DID_NOT_MATCH_REQUESTED_PROVIDER":
    "El proveedor de la identidad externa verificada no coincidió con el proveedor solicitado.",
  "error.reason.SERVICES_ACTION_PERMISSION_DENIED":
    "No tienes permiso para realizar esta acción.",
  "error.reason.SERVICES_COMPLETED_DOWNLOAD_NOT_FOUND":
    "No se encontró la descarga completada.",
  "error.reason.SERVICES_DOWNLOAD_CLIENT_ASSIGNED_PROXY_WHICH_DISABLED":
    "El cliente de descarga tiene asignado un proxy que está desactivado.",
  "error.reason.SERVICES_DOWNLOAD_CLIENT_ITEM_ID_REQUIRED":
    "Se requiere el id del elemento del cliente de descarga.",
  "error.reason.SERVICES_DOWNLOAD_CLIENT_REFERENCES_PROXY_CONFIGURATION_WHICH_NOT_FOUND":
    "Este cliente de descarga usa un proxy que ya no existe. Elige otro proxy para él.",
  "error.reason.SERVICES_LIBRARY_ACCESS_DENIED":
    "No tienes acceso a esta biblioteca.",
  "error.reason.SERVICES_MAINTENANCE_OPERATION_PROGRESS":
    "Operación de mantenimiento en curso.",
  "error.reason.SERVICES_MOVIE_METADATA_RESPONSE_MISSING_TITLE_NOT_FOUND":
    "SMG no devolvió metadatos para esta película.",
  "error.reason.SERVICES_TITLE_IDENTITY_REQUIRED":
    "Se requiere una identidad de título.",
  "error.reason.SERVICES_TITLE_IDS_OUT_OF_RANGE":
    "Los ids de título deben ser positivos.",
  "error.reason.SETTINGS_ACQUISITION_POLL_INTERVAL_OUT_OF_RANGE":
    "El intervalo de sondeo de adquisición debe ser de al menos 1 segundo.",
  "error.reason.SETTINGS_ACQUISITION_THRESHOLDS_CANNOT_NEGATIVE":
    "Los umbrales de adquisición no pueden ser negativos.",
  "error.reason.SETTINGS_ACQUISITION_WALK_INTERVAL_OUT_OF_RANGE":
    "El intervalo de recorrido de adquisición debe ser de al menos 1 segundo.",
  "error.reason.SETTINGS_ANIME_SPECIFIC_SETTINGS_REQUIRE_ANIME_LIBRARY":
    "Los ajustes específicos de anime requieren una biblioteca de anime.",
  "error.reason.SETTINGS_ANIME_SPECIFIC_SETTINGS_REQUIRE_SCOPE_ANIME":
    "Los ajustes específicos de anime requieren el ámbito anime.",
  "wanted.standby": "Reserva · {{count}}",
  "wanted.standbyTooltip":
    "Se probarán {{count}} candidatos guardados si falla la captura actual.",
  "wanted.standbyScopeNote":
    "Cuenta las filas de este ámbito; los packs de temporada se cuentan en el episodio ancla de la temporada.",
  "wanted.loadingStandby": "Cargando candidatos guardados…",
  "wanted.standbyCandidates": "Candidatos de reserva · {{count}}",
  "wanted.downloadStandby": "Descargar",
  "wanted.downloadStandbyLabel": "Descargar {{name}}",
  "wanted.standbyConflictTitle": "Descargas ya en curso",
  "wanted.standbyConflictDescription":
    "Añade {{name}} a la cola junto a estas descargas, o cancélalas y ponlo en cola en su lugar.",
  "wanted.standbyQueue": "Poner en cola",
  "wanted.standbyQueuedRefreshFailed":
    "La publicación se puso en cola, pero no se pudo actualizar la lista. Recarga la página para ver el estado actual.",
  "wanted.standbyCancelAndQueue": "Cancelar y poner en cola",
  "wanted.standbyQueuedCancelFailed":
    "La publicación se puso en cola, pero {{count}} descargas en conflicto no se pudieron cancelar y siguen en curso.",
  "wanted.standbyRank": "Puesto {{rank}}",
  "wanted.standbyIndexer": "Indexador",
  "wanted.standbySize": "Tamaño",
  "wanted.standbySeeders": "Seeders",
  "wanted.standbyScore": "Puntuación",
  "wanted.standbyAge": "Antigüedad",
  "wanted.seasonPack": "Pack de temporada",
  "wanted.noStandbyCandidates": "sin candidatos de reserva",
  "settings.oauthJellyfinCallbackCopied": "URL de retorno de Jellyfin copiada.",
  "settings.oauthClientIdCopied": "ID de cliente OAuth copiado.",
  "status.copyFailedSelected":
    "No se pudo copiar. El texto está seleccionado; pulsa Ctrl+C o ⌘C.",
  "status.copyFailed":
    "No se pudo copiar: el navegador denegó el acceso al portapapeles.",
  "pendingImports.conflict.returnToConflicts":
    "Volver a los conflictos de carpetas",
  "error.reason.LIBRARY_RENAME_ADDITIONAL_FOLDER_MOVE_BLOCKED":
    "Este cambio de nombre de carpeta dejaría un archivo de película adicional fuera de la carpeta del título. Mantén el nombre de la carpeta o mueve el título con sus archivos adicionales antes de cambiarle el nombre.",
  "pendingImports.conflict.taskMissing":
    "Esta tarea de resolución ya no está disponible. Revisa Actividad para ver sus operaciones de ubicación o cierra este panel de progreso.",
  "pendingImports.conflict.hideProgress": "Ocultar progreso",
  "pendingImports.conflict.showFiles": "Mostrar archivos",
  "pendingImports.conflict.sampledFiles":
    "Solo se muestra una muestra de las rutas; los recuentos incluyen todos los archivos.",
  "pendingImports.conflict.ownershipHelp":
    "Este título ya es propietario de {{folder}}. Previsualiza Adoptar todo o Conservar una para ordenar sus carpetas, o usa Corregir coincidencia si esta carpeta pertenece a otro título.",
  "error.reason.LOCATION_CONFLICT_SELECTION_INVALID":
    "Selecciona los conflictos de carpetas pendientes que quieres resolver.",
  "error.reason.LOCATION_CONFLICT_NOT_FOUND":
    "Un conflicto seleccionado ya no existe. Actualiza la página.",
  "error.reason.LOCATION_CONFLICT_UNSUPPORTED":
    "Este conflicto no se puede resolver con este flujo de trabajo.",
  "error.reason.LOCATION_CONFLICT_PATH_MISSING":
    "Un archivo o carpeta del conflicto ya no existe. Restablece el acceso o vuelve a escanear la biblioteca.",
  "error.reason.LOCATION_CONFLICT_PATH_NOT_DIRECTORY":
    "La ruta de una carpeta del conflicto apunta a un archivo en lugar de a un directorio.",
  "error.reason.LOCATION_CONFLICT_PATH_PERMISSION_DENIED":
    "Scryer no tiene permiso para leer un archivo o carpeta del conflicto.",
  "error.reason.LOCATION_CONFLICT_PATH_IO_FAILED":
    "No se pudo leer un archivo o carpeta del conflicto. Comprueba el acceso al almacenamiento y actualiza la vista previa.",
  "error.reason.LOCATION_CONFLICT_PLAN_FAILED":
    "No se pudo preparar la vista previa del conflicto. Actualiza la vista previa y revisa los registros del servidor si sigue fallando.",
  "pendingImports.conflict.actionableCount":
    "{{failed}} no se pueden resolver y se omitirán.",
  "error.reason.LOCATION_CONFLICT_FOLDER_UNSAFE":
    "Una carpeta está fuera de las raíces permitidas o no se puede acceder a ella de forma segura.",
  "error.reason.LOCATION_CONFLICT_OWNERSHIP_CHANGED":
    "La propiedad de la carpeta ha cambiado. Actualiza la vista previa.",
  "error.reason.LOCATION_CONFLICT_MEDIA_MISSING":
    "Faltan los medios necesarios para resolver este conflicto.",
  "error.reason.LOCATION_CONFLICT_PLAN_CHANGED":
    "Los archivos o la propiedad de las carpetas han cambiado. Actualiza la vista previa antes de aplicar.",
  "error.reason.LOCATION_CONFLICT_PERMANENT_CONFIRMATION_REQUIRED":
    "Confirma las eliminaciones permanentes indicadas antes de continuar.",
  "error.reason.LOCATION_CONFLICT_FILE_CHANGED":
    "Un archivo ha cambiado desde la vista previa. Actualiza la vista previa.",
  "error.reason.LOCATION_CONFLICT_RECYCLE_UNAVAILABLE":
    "El destino de reciclaje no está disponible. Restablece el acceso e inténtalo de nuevo.",
  "error.reason.LOCATION_CONFLICT_FOLDER_HOLDS_OTHER_WORKS":
    "Una carpeta del conflicto contiene una película que nombra otro título. Mueve cada película a su propia carpeta y luego actualiza la vista previa.",
  "error.reason.LOCATION_CONFLICT_MULTI_PART_MEDIA":
    "Este título está dividido en partes, así que conservar un archivo eliminaría los demás. Usa Adoptar todo en su lugar.",
  "pendingImports.conflict.select": "Seleccionar conflicto",
  "pendingImports.conflict.adoptAll": "Adoptar todo",
  "pendingImports.conflict.keepOne": "Conservar una",
  "pendingImports.conflict.title": "Resolver conflictos de carpetas",
  "pendingImports.conflict.policy": "Política de medios",
  "pendingImports.conflict.leftovers": "Archivos restantes",
  "pendingImports.conflict.preserveAll": "Conservar todos los archivos",
  "pendingImports.conflict.mediaOnly": "Conservar solo los archivos multimedia",
  "pendingImports.conflict.preview": "Actualizar vista previa",
  "pendingImports.conflict.sampled":
    "Esto es una muestra. Los recuentos incluyen toda la selección.",
  "pendingImports.conflict.titleColumn": "Título",
  "pendingImports.conflict.primary": "Archivo principal",
  "pendingImports.conflict.moveBytes": "Por mover",
  "pendingImports.conflict.recycleBytes": "Por reciclar",
  "pendingImports.conflict.leftoverFiles": "Archivos restantes",
  "pendingImports.conflict.renamedFiles": "{{count}} renombrados",
  "pendingImports.conflict.filesBytes": "{{count}} archivos · {{bytes}}",
  "pendingImports.conflict.apply": "Aplicar resolución",
  "pendingImports.conflict.permanentTitle":
    "¿Eliminar los archivos de forma permanente?",
  "pendingImports.conflict.permanentDescription":
    "No hay ninguna papelera de reciclaje configurada. Los {{count}} archivos de la vista previa ({{bytes}}) se eliminarán de forma permanente. Esto no se puede deshacer.",
  "pendingImports.conflict.permanentConfirm": "Eliminar permanentemente",
  "pendingImports.conflict.previewFailed":
    "No se pudo obtener la vista previa de estos conflictos. Inténtalo de nuevo.",
  "pendingImports.conflict.applyFailed":
    "No se pudo iniciar la resolución de conflictos. Actualiza la vista previa e inténtalo de nuevo.",
  "pendingImports.conflict.progress":
    "{{settled}} de {{total}} conflictos resueltos; {{failed}} fallaron.",
  "pendingImports.conflict.completed":
    "Resolución terminada: {{settled}} de {{total}} resueltos; {{failed}} fallaron.",
  "pendingImports.conflict.progressUnavailable":
    "El progreso no está disponible temporalmente. La tarea en segundo plano puede continuar; revisa Actividad.",
  "pendingImports.conflict.operation": "Ver operación {{id}}",
  "pendingImports.conflict.selectPage":
    "Seleccionar los conflictos de esta página",
  "pendingImports.conflict.selected": "{{count}} seleccionados",
  "pendingImports.conflict.selectedConflicts":
    "{{count}} son conflictos de carpetas",
  "pendingImports.conflict.resolveSelected": "Resolver los seleccionados",
  "move.operationType.FOLDER_CONSOLIDATION": "Consolidación de carpetas",
  "move.operationType.FOLDER_KEEP_ONE": "Conservar una carpeta",
  "settings.copyVerificationTitle": "Verificación de copia",
  "settings.copyVerificationScope":
    "Se aplica a las importaciones desde clientes de descarga y a los traslados de bibliotecas y raíces. Rápida es la opción predeterminada. Elige Completa al mover datos fuera de un disco que piensas borrar.",
  "error.reason.MEDIA_UNVERIFIED_REPLACEMENT":
    "No se pudo verificar el archivo multimedia, por lo que no puede reemplazar un archivo existente de la biblioteca.",
  "error.reason.MEDIA_REFERENCES_REQUIRE_REVIEW":
    "Esta lista de reproducción o archivo complementario requiere revisión porque puede depender de otros archivos.",
  "error.reason.MEDIA_PROBE_IO_FAILED":
    "No se pudo leer el archivo multimedia. Comprueba el acceso al origen y vuelve a intentarlo.",
  "error.reason.MEDIA_PROBE_MALFORMED":
    "La estructura del archivo multimedia no es válida. Revisa el archivo de origen antes de importarlo.",
  "error.reason.MEDIA_PROBE_ENCRYPTED":
    "El archivo multimedia está cifrado y no se pudo verificar.",
  "error.reason.MEDIA_IMPORT_MATCHES_BAD_FILE":
    "Este archivo está marcado como defectuoso para el título, así que no se importó.",
  "error.reason.MEDIA_BAD_FILE_LOOKUP_FAILED":
    "No se pudieron comprobar los archivos defectuosos del título, así que la importación queda pendiente de revisión.",

  "error.reason.METADATA_GATEWAY_CLOCK_SKEW":
    "Scryer no puede conectarse a la pasarela de metadatos porque el reloj del sistema tiene un desfase de más de 5 minutos. Sincronice el reloj del sistema y reinicie Scryer.",
  "initialAuth.title": "Configurar el acceso a Scryer",
  "initialAuth.description":
    "Antes de continuar, elige si esta instancia requiere iniciar sesión.",
  "initialAuth.choose": "¿Cómo debe accederse a Scryer?",
  "initialAuth.passwordMode": "Requerir una contraseña de administrador",
  "initialAuth.noAuthMode": "Continuar sin autenticación",
  "initialAuth.environment":
    "Tu entorno de inicio restringe el modo de autenticación disponible.",
  "initialAuth.admin":
    "Establece la contraseña de admin. Usa al menos {{minLength}} caracteres.",
  "initialAuth.password": "Nueva contraseña",
  "initialAuth.confirm": "Confirmar contraseña",
  "initialAuth.mismatch": "Las contraseñas no coinciden.",
  "initialAuth.acknowledge":
    "Entiendo que cualquier persona que pueda llegar a esta instancia sin autenticación puede actuar como administrador. Las restricciones de red existentes siguen aplicándose.",
  "initialAuth.networkHeading": "¿Quién puede llegar a Scryer?",
  "initialAuth.networkLocal": "Solo este equipo",
  "initialAuth.networkLocalBody": "Accesible en localhost.",
  "initialAuth.networkOther": "Otros equipos pueden comunicarse con Scryer",
  "initialAuth.networkOtherBody":
    "Otros dispositivos de tu red pueden llegar a Scryer. Se aplica tras un reinicio.",
  "initialAuth.networkContainer":
    "El acceso de red lo deciden los puertos que publica tu contenedor.",
  "initialAuth.networkEnvironment":
    "Esta instalación fija la dirección de Scryer con SCRYER_BIND.",
  "initialAuth.noAuthNetworkWarning":
    "Sin autenticación, cualquier persona de tu red que pueda llegar a Scryer obtiene acceso completo de administrador, y el acceso sin autenticación desde otros equipos está obsoleto. Si otros equipos deben usar Scryer, elige «Requerir una contraseña de administrador».",
  "initialAuth.restartTitle": "Reiniciar Scryer",
  "initialAuth.restartBody":
    "La configuración está guardada. Otros equipos podrán llegar a Scryer cuando se reinicie.",
  "initialAuth.restartNow": "Reiniciar ahora",
  "initialAuth.restartLater": "Reiniciar más tarde",
  "initialAuth.restarting": "Reiniciando Scryer…",
  "initialAuth.restartUnreachable":
    "Scryer no ha respondido en 45 segundos. Revisa la salida del servidor y luego recarga esta página.",
  "initialAuth.code": "Código de configuración",
  "initialAuth.codeHelp":
    "Encuentra el código de un solo uso en la consola del servidor o en la salida del contenedor o servicio. En escritorio, abre logs/console.log en la carpeta de datos de Scryer. Reiniciar Scryer reemplaza el código.",
  "initialAuth.continue": "Guardar contraseña y continuar",
  "initialAuth.continueWithout": "Confirmar sin autenticación y continuar",
  "initialAuth.saving": "Guardando…",
  "initialAuth.loadFailed":
    "No se pudo cargar el estado de la configuración de autenticación. Reintenta para continuar.",
  "initialAuth.retry": "Reintentar",
  "initialAuth.saveFailed":
    "No se pudo guardar la configuración de autenticación.",
  "initialAuth.required":
    "Completa la configuración de autenticación antes de continuar.",
  "initialAuth.alreadyCompleted":
    "La configuración de autenticación ya se completó. Actualiza para continuar.",
  "initialAuth.replaceRequired":
    "Inicia sesión con la contraseña temporal de administrador y reemplázala.",
  "initialAuth.invalidCode":
    "Introduce el código de configuración de la consola del servidor o, en escritorio, de logs/console.log en la carpeta de datos de Scryer.",
  "initialAuth.rateLimited":
    "Demasiados códigos de configuración incorrectos. Espera un minuto e inténtalo de nuevo.",
  "initialAuth.modeConflict":
    "Esta opción entra en conflicto con el entorno de inicio o con la contraseña proporcionada.",
  "initialAuth.acknowledgeRequired":
    "Confirma que quieres continuar sin autenticación.",
  "initialAuth.sessionExpired":
    "Esta sesión temporal ha caducado. Vuelve a iniciar sesión para continuar.",
  "initialAuth.replacementTitle": "Elige una nueva contraseña",
  "initialAuth.replacementDescription":
    "El inicio de sesión usó una contraseña temporal de administrador. Reemplázala por otra contraseña que solo tú conozcas.",
  "initialAuth.showPasswords": "Mostrar contraseñas",
  "initialAuth.signOut": "Cerrar sesión",
  "error.reason.EXTERNAL_ACCOUNT_LINK_FAILED":
    "No se pudo vincular la cuenta externa.",
  "error.reason.CATALOG_TAG_INVALID": "La etiqueta del título no es válida.",
  "error.reason.NETWORK_BIND_HOST_INVALID":
    "Introduce una dirección IP, como 127.0.0.1 o 192.168.1.20, sin puerto.",
  "error.reason.NETWORK_BIND_ENV_PINNED":
    "SCRYER_BIND fija la dirección de Scryer en esta instalación, así que no se puede cambiar aquí.",
  "error.reason.NETWORK_BIND_SAVE_AND_RESET":
    "Elige una dirección o la predeterminada, no ambas.",
  "error.reason.NETWORK_RESTART_NOT_REQUIRED":
    "Scryer ya está usando esta configuración de red, así que no hace falta reiniciar.",
  "error.reason.NETWORK_RESTART_UNAVAILABLE":
    "Scryer no puede reiniciarse a sí mismo aquí. Reinícialo de la misma forma en que lo iniciaste.",
  "error.reason.SETTINGS_DELAY_PROFILE_CATALOG_INVALID":
    "El catálogo de perfiles de retraso no es válido.",
  "error.reason.SETTINGS_TRUSTED_PROXY_POLICY_INVALID":
    "La política de proxies de confianza no es válida.",
  "error.reason.INTEGRATION_SEEDING_PROFILE_INVALID":
    "El perfil de compartición no es válido.",
  "error.reason.PLUGIN_DESCRIPTOR_SDK_INCOMPATIBLE":
    "El descriptor del plugin no es compatible con este SDK.",
  "error.reason.PLUGIN_DESCRIPTOR_HOST_PERMISSIONS_INVALID":
    "El descriptor del plugin solicita permisos de host no válidos.",
  "error.reason.HTTP_WEBSOCKET_API_KEY_UNSUPPORTED":
    "Las claves de API no se admiten en conexiones WebSocket.",
  "error.reason.HTTP_WEBSOCKET_CLIENT_PROOF_REQUIRED":
    "Se requiere la prueba del cliente web de Scryer para el acceso WebSocket sin autenticación.",
  "error.reason.SETTINGS_LOCAL_TRUST_HOST_INVALID":
    "Un nombre de host permitido no es válido. Introduce hasta 64 nombres de host sin esquema, puerto ni ruta.",
  "error.reason.SETTINGS_LOCAL_TRUST_HOSTS_WOULD_LOCK_OUT":
    "Esta lista omite el nombre de host que usa esta página, así que guardarla dejaría esta página sin acceso. Añade primero ese nombre.",
  "error.reason.SETTINGS_LOCAL_TRUST_PROXY_LIST_EMPTY":
    "Añade un proxy de confianza antes de confiar en las direcciones reenviadas solo desde proxies de confianza.",
  "error.reason.HTTP_LOCAL_TRUST_HOST_NOT_ALLOWED":
    "Se llegó a Scryer mediante un nombre de host que no está en su lista de nombres de host permitidos.",
  "error.reason.PLUGIN_ARTIFACT_DESTINATION_FORBIDDEN":
    "La URL del artefacto se resuelve a un destino privado o prohibido por otro motivo.",
  "error.reason.PLUGIN_ARTIFACT_HOST_UNAVAILABLE":
    "No se pudo resolver el host del artefacto.",
  "error.reason.INDEXER_CATEGORY_MISMATCH":
    "La categoría del indexador no coincide con el tema del lanzamiento.",
  "importHistory.skipReason.SCENE_SUBTITLE_PENDING":
    "Los subtítulos de la scene aún se están preparando",
  "importHistory.skipReason.ALREADY_IMPORTED": "Ya importado",
  "importHistory.skipReason.DUPLICATE_FILE": "Archivo duplicado",
  "importHistory.skipReason.POST_DOWNLOAD_RULE_BLOCKED":
    "Bloqueado por una regla posterior a la descarga",
  "importHistory.skipReason.POLICY_MISMATCH":
    "No coincide con la política de importación",
  "importHistory.skipReason.UNRESOLVED_IDENTITY":
    "No se pudo determinar la identidad del título",
  "importHistory.skipReason.UNPARSEABLE_EPISODE":
    "No se pudo identificar el episodio",
  "importHistory.skipReason.NO_VIDEO_FILES":
    "No se encontraron archivos de vídeo",
  "importHistory.skipReason.UNWANTED_EXECUTABLES":
    "La descarga contiene ejecutables no deseados",
  "importHistory.skipReason.DOWNLOAD_IN_PROGRESS":
    "La descarga aún está en curso",
  "importHistory.skipReason.SOURCE_CHANGED":
    "El origen cambió después de la inspección",
  "importHistory.skipReason.SOURCE_UNAVAILABLE":
    "El origen no está disponible temporalmente",
  "importHistory.skipReason.DISK_FULL": "Espacio en disco insuficiente",
  "importHistory.skipReason.PERMISSION_DENIED": "Permiso denegado",
  "importHistory.skipReason.PASSWORD_REQUIRED":
    "Se requiere la contraseña del archivo comprimido",
  "importHistory.skipReason.ARCHIVE_EXTRACTION_PLUGIN_REQUIRED":
    "Se requiere un extractor de archivos comprimidos",
  "importHistory.skipReason.ARCHIVE_EXTRACTION_TIMED_OUT":
    "Se agotó el tiempo de extracción del archivo comprimido",
  "importHistory.skipReason.ARCHIVE_EXTRACTION_BLOCKED":
    "La extracción del archivo comprimido está bloqueada hasta que reintentes",
  "importHistory.skipReason.TITLE_FOLDER_CONFLICT":
    "La carpeta del título requiere atención",
  "error.reason.LIST_SOURCE_RATE_LIMITED":
    "El proveedor de la lista pidió menos solicitudes.",
  "error.reason.LIST_SOURCE_UNAVAILABLE":
    "No se pudo contactar con el proveedor de la lista.",
  "error.reason.LIST_SOURCE_FAILED":
    "El proveedor no devolvió una lista legible.",
  "error.fallback.accountSecurityVerificationFailed":
    "Falló la verificación de seguridad de la cuenta.",
  "error.fallback.connectedAppCouldNotBeRevoked":
    "No se pudo revocar la aplicación conectada.",
  "error.fallback.connectedAppsCouldNotBeLoaded":
    "No se pudieron cargar las aplicaciones conectadas.",
  "error.fallback.connectionFailed": "Falló la conexión",
  "error.fallback.connectionSucceededButProwlarrDiscoveryCouldNotStart":
    "La conexión se realizó, pero no se pudo iniciar el descubrimiento de Prowlarr",
  "error.fallback.connectionTestFailed": "Falló la prueba de conexión",
  "error.fallback.embyConnectTestFailed": "Falló la prueba de Emby Connect",
  "error.fallback.failedToCompleteSetup":
    "No se pudo completar la configuración",
  "error.fallback.failedToCreateLibrary": "No se pudo crear la biblioteca",
  "error.fallback.failedToFinalizeImport":
    "No se pudo finalizar la importación",
  "error.fallback.failedToLoadImportActivity":
    "No se pudo cargar la actividad de importación.",
  "error.fallback.failedToLoadImportProgress":
    "No se pudo cargar el progreso de la importación",
  "error.fallback.failedToLoadPreview": "No se pudo cargar la vista previa",
  "error.fallback.failedToLoadProwlarrDiscoveryStatus":
    "No se pudo cargar el estado del descubrimiento de Prowlarr",
  "error.fallback.failedToLoadQueue": "No se pudo cargar la cola.",
  "error.fallback.failedToLoadWarmupProgress":
    "No se pudo cargar el progreso del precalentamiento",
  "error.fallback.failedToRestartProwlarrDiscovery":
    "No se pudo reiniciar el descubrimiento de Prowlarr",
  "error.fallback.failedToSave": "No se pudo guardar",
  "error.fallback.failedToUpdateFacetVisibility":
    "No se pudo actualizar qué tipos de medios se muestran.",
  "error.fallback.failedToUpdateSponsorPreference":
    "No se pudo actualizar la preferencia de Sponsor.",
  "error.fallback.importFailed": "Falló la importación",
  "error.fallback.theCreateResultIsUncertainReloadOAuthApplicationsBeforeTryingAgain":
    "El resultado de la creación es incierto. Recarga las aplicaciones OAuth antes de volver a intentarlo.",
  "error.fallback.thisOAuthRequestHasAnInvalidClientOrRedirectURI":
    "Esta solicitud OAuth tiene un cliente o un URI de redirección no válidos.",
  "error.fallback.unableToAuthorizeThisIntegration":
    "No se pudo autorizar esta integración.",
  "error.fallback.unableToCancelImport": "No se pudo cancelar la importación.",
  "error.fallback.unableToCreateAPIKey": "No se pudo crear la clave de API.",
  "error.fallback.unableToDeleteOAuthApplication":
    "No se pudo eliminar la aplicación OAuth.",
  "error.fallback.unableToLoadAPIKeys":
    "No se pudieron cargar las claves de API.",
  "error.fallback.unableToLoadOAuthApplications":
    "No se pudieron cargar las aplicaciones OAuth.",
  "error.fallback.unableToRevokeAPIKey": "No se pudo revocar la clave de API.",
  "error.fallback.unableToSaveOAuthApplication":
    "No se pudo guardar la aplicación OAuth.",
  "error.reason.ACQUISITION_ANOTHER_SEARCH_RUNNING":
    "Hay otra búsqueda en curso. Espera a que termine o cancélala antes de iniciar esta búsqueda.",
  "error.reason.ACQUISITION_ARTIFACT_REDIRECT_BUDGET_EXHAUSTED":
    "Se agotó el bucle de redirecciones del artefacto de descarga.",
  "error.reason.ACQUISITION_ARTIFACT_REDIRECT_LIMIT_EXCEEDED":
    "El artefacto de descarga superó el límite de redirecciones.",
  "error.reason.ACQUISITION_ARTIFACT_REDIRECT_LOOP":
    "La redirección del artefacto de descarga entró en un bucle.",
  "error.reason.ACQUISITION_ARTIFACT_REDIRECT_SCHEME_UNSUPPORTED":
    "Las redirecciones del artefacto de descarga deben usar URL HTTP(S) o magnet.",
  "error.reason.ACQUISITION_ARTIFACT_RESOLVER_UNAVAILABLE":
    "La descarga de artefactos no es compatible: no hay ningún resolvedor de artefactos de indexador conectado.",
  "error.reason.ACQUISITION_AUTOMATIC_SEARCH_REQUIRES_TITLE":
    "La búsqueda automática requiere un título.",
  "error.reason.ACQUISITION_AUTOMATIC_SEARCH_REQUIRES_TITLE_CANNOT_SELECT_WANTED_ITEM":
    "La búsqueda automática requiere un título y no puede seleccionar un elemento de Buscados.",
  "error.reason.ACQUISITION_BANDWIDTH_LIMIT_NEGATIVE":
    "El límite de ancho de banda debe ser cero o mayor.",
  "error.reason.ACQUISITION_CANONICAL_DOWNLOAD_SUBMISSION_REQUIRES_DOWNLOAD_ID":
    "El envío canónico de descargas requiere un id de descarga.",
  "error.reason.ACQUISITION_CLIENT_ID_REQUIRED":
    "Se requiere el id del cliente.",
  "error.reason.ACQUISITION_CONNECTION_TEST_UNSUPPORTED":
    "La prueba de conexión no es compatible con este tipo de cliente de descarga.",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_REDIRECT_LOCATION_INVALID":
    "La ubicación de redirección del artefacto de descarga no era válida.",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_REDIRECT_MISSING_LOCATION":
    "A la redirección del artefacto de descarga le faltaba una ubicación.",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_REQUIRED":
    "El lanzamiento no tiene ningún artefacto de descarga que obtener.",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_TYPE_UNSUPPORTED":
    "Se resolvió la URL de descarga, pero el resultado no era un NZB, un URI magnet ni un archivo torrent.",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_URL_INVALID":
    "La URL del artefacto de descarga no es válida.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_BASE_URL_INVALID":
    "El cliente de descarga no tiene una URL base válida.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_CONFIG_INVALID":
    "JSON de configuración del cliente de descarga no válido.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_CONFIG_NOT_FOUND":
    "No se encontró la configuración del cliente de descarga.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_CREDENTIALS_REQUIRED":
    "SABnzbd necesita una clave de API o un nombre de usuario y una contraseña.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_DISABLED":
    "El cliente de descarga está desactivado.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_HOST_REQUIRED":
    "No se puede calcular la URL base a partir de la configuración: se requiere el host.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_ITEM_NOT_FOUND":
    "No se encontró el elemento del cliente de descarga.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_NOT_FOUND":
    "No se encontró el cliente de descarga.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_TYPE_NOT_FOUND":
    "No hay ningún cliente de descarga configurado para este tipo.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_TYPE_UNSUPPORTED":
    "Este tipo de cliente de descarga no es compatible.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_UNAVAILABLE":
    "Falta el cliente de descarga o está desactivado.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_UPDATE_EMPTY":
    "Se debe proporcionar al menos un campo de configuración del cliente de descarga.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_URL_CREDENTIALS_FORBIDDEN":
    "La URL no debe incluir credenciales incrustadas.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_URL_HOST_REQUIRED":
    "La URL debe incluir un host.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_URL_INVALID": "URL no válida.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_URL_SCHEME_UNSUPPORTED":
    "La URL debe usar http o https.",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_NOT_ABSOLUTE":
    "El descargador HTTP requiere una ruta absoluta para el directorio de descargas.",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_NOT_DIRECTORY":
    "El directorio de descargas no es un directorio.",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_NOT_WRITABLE":
    "No se puede escribir en el directorio de descargas.",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_REQUIRED":
    "El descargador HTTP necesita un directorio de descargas.",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_UNREACHABLE":
    "No se puede acceder al directorio de descargas.",
  "error.reason.ACQUISITION_DOWNLOAD_NOT_PAUSABLE":
    "No se puede pausar una descarga.",
  "error.reason.ACQUISITION_DOWNLOAD_NOT_RESUMABLE":
    "No se puede reanudar una descarga.",
  "error.reason.ACQUISITION_DOWNLOAD_ORIGIN_MISMATCH":
    "La URL de descarga a través del proxy no coincide con el origen de indexador asignado.",
  "error.reason.ACQUISITION_DOWNLOAD_PROXY_DISABLED":
    "El proxy del cliente de descarga asignado está desactivado.",
  "error.reason.ACQUISITION_DOWNLOAD_PROXY_NOT_FOUND":
    "No se encontró el proxy de descarga.",
  "error.reason.ACQUISITION_DOWNLOAD_ROUTING_STALE":
    "El cliente de descarga seleccionado ya no es apto. Actualiza el enrutamiento y reintenta.",
  "error.reason.ACQUISITION_DOWNLOAD_SOURCE_NOT_NZB_URL":
    "El origen de la descarga debe ser una URL de NZB.",
  "error.reason.ACQUISITION_DOWNLOAD_SOURCE_REQUIRED":
    "Se requiere una indicación de origen para poner una descarga en cola.",
  "error.reason.ACQUISITION_DOWNLOAD_SUBMISSION_NOT_FOUND":
    "No se encontró el envío de la descarga.",
  "error.reason.ACQUISITION_EPISODE_VALUE_INVALID":
    "Valor de episodio no válido.",
  "error.reason.ACQUISITION_HTTP_ARTIFACT_REDIRECT_SCHEME_UNSUPPORTED":
    "Las redirecciones del artefacto de descarga deben usar URL HTTP(S).",
  "error.reason.ACQUISITION_HTTP_DOWNLOAD_ALREADY_SUBMITTED":
    "Esta descarga ya se envió al descargador HTTP.",
  "error.reason.ACQUISITION_HTTP_DOWNLOAD_NOT_FOUND":
    "No se encontró la descarga HTTP.",
  "error.reason.ACQUISITION_HTTP_QUEUE_NOT_WRITABLE":
    "No se puede escribir en la cola del descargador HTTP.",
  "error.reason.ACQUISITION_HTTP_QUEUE_UNREADABLE":
    "No se puede inspeccionar la cola del descargador HTTP.",
  "error.reason.ACQUISITION_HTTP_SETTING_OUT_OF_RANGE":
    "Un ajuste del descargador HTTP está fuera de su rango permitido.",
  "error.reason.ACQUISITION_ID_SEARCH_FACET_UNSUPPORTED":
    "Tipo de búsqueda por ID no compatible.",
  "error.reason.ACQUISITION_INDEXER_ARTIFACT_SOURCE_REQUIRED":
    "Se requiere un origen de artefacto del indexador.",
  "error.reason.ACQUISITION_INDEXER_CAPS_BASE_URL_INVALID":
    "La URL base del indexador no es válida.",
  "error.reason.ACQUISITION_INDEXER_CAPS_BASE_URL_REQUIRED":
    "Para actualizar las capacidades del indexador se necesita su URL base.",
  "error.reason.ACQUISITION_INDEXER_CAPS_PROXY_REQUIRED":
    "La actualización de capacidades del indexador no recibió su proxy asignado; se rechaza enviarla directamente.",
  "error.reason.ACQUISITION_INDEXER_CONFIG_JSON_INVALID":
    "Los ajustes del indexador no son válidos.",
  "error.reason.ACQUISITION_INDEXER_CONFIG_NOT_FOUND":
    "No se encontró la configuración del indexador.",
  "error.reason.ACQUISITION_INDEXER_ERROR_CURSOR_INVALID":
    "Cursor de errores del indexador no válido.",
  "error.reason.ACQUISITION_INDEXER_MAPPING_CHANGED":
    "La asignación del indexador cambió; actualiza el enrutamiento y reintenta.",
  "error.reason.ACQUISITION_INDEXER_NOT_FOUND": "No se encontró el indexador.",
  "error.reason.ACQUISITION_INDEXER_PROVIDER_UNSUPPORTED":
    "Este proveedor de indexador no es compatible.",
  "error.reason.ACQUISITION_INDEXER_PROXY_DISABLED":
    "El proxy está desactivado para este indexador.",
  "error.reason.ACQUISITION_INDEXER_PROXY_NOT_FOUND":
    "No se encontró el proxy del indexador.",
  "error.reason.ACQUISITION_INDEXER_RESOLVED_DIFFERENT_ITEM":
    "El indexador resolvió un elemento distinto; se rechaza el envío.",
  "error.reason.ACQUISITION_INDEXER_RESOLVED_DIFFERENT_PAGE":
    "El indexador resolvió una página distinta; se rechaza el envío.",
  "error.reason.ACQUISITION_INDEXER_ROUTING_UNAVAILABLE":
    "El enrutamiento de indexadores no está disponible.",
  "error.reason.ACQUISITION_INDEXER_SETTINGS_STALE":
    "Los ajustes del indexador cambiaron durante la validación; recarga e inténtalo de nuevo.",
  "error.reason.ACQUISITION_INDEXER_UPDATE_EMPTY":
    "Se debe proporcionar al menos un campo de configuración del indexador.",
  "error.reason.ACQUISITION_MAGNET_REQUIRES_TORRENT_PROTOCOL":
    "Un magnet requiere el protocolo torrent.",
  "error.reason.ACQUISITION_LIFECYCLE_SEARCH_DISPATCH_REQUIRES_ACCEPTED_RECEIPT_INTENT":
    "El envío de búsquedas del ciclo de vida requiere una intención de recibo aceptada.",
  "error.reason.ACQUISITION_LIFECYCLE_SEARCH_DISPATCH_REQUIRES_PREALLOCATED_JOB_RUN_ID":
    "El envío de búsquedas del ciclo de vida requiere un id de ejecución de tarea preasignado.",
  "error.reason.ACQUISITION_MATCHED_TITLE_NO_LONGER_EXISTS_NOT_FOUND":
    "No se encontró el título coincidente.",
  "error.reason.ACQUISITION_MATCHING_EPISODES_PAUSED_ALREADY_DOWNLOADING":
    "Los episodios coincidentes están en pausa o ya se están descargando. Reanuda la adquisición en pausa o espera a que termine la descarga.",
  "error.reason.ACQUISITION_NO_ROUTABLE_DOWNLOAD_CLIENT":
    "El enrutamiento no permite ningún cliente de descarga compatible y activado.",
  "error.reason.ACQUISITION_NZBGET_JOB_ID_INVALID":
    "El ID de trabajo de NZBGet no es válido.",
  "error.reason.ACQUISITION_NZBGET_KEEP_HISTORY_DISABLED":
    "El ajuste KeepHistory de NZBGet es 0, así que las descargas terminadas se eliminan antes de que Scryer pueda importarlas. Establece KeepHistory en al menos 1 en NZBGet.",
  "error.reason.ACQUISITION_NZBGET_METHOD_UNAVAILABLE":
    "NZBGet no admite esta firma de solicitud.",
  "error.reason.ACQUISITION_NZBGET_QUEUE_ID_INVALID":
    "El ID de cola de NZBGet no es válido.",
  "error.reason.ACQUISITION_NZBGET_VERSION_UNSUPPORTED":
    "Esta versión de NZBGet es demasiado antigua. Scryer necesita NZBGet 12.0 o posterior.",
  "error.reason.ACQUISITION_NZB_ARTIFACT_TOO_LARGE":
    "El artefacto NZB resuelto supera el límite de tamaño.",
  "error.reason.ACQUISITION_NZB_COMPRESSION_UNSUPPORTED":
    "La carga de la descarga NZB es un archivo; solo se pueden preparar NZB sin comprimir o en gzip, zlib o zstd.",
  "error.reason.ACQUISITION_NZB_DECOMPRESSION_FAILED":
    "No se pudo descomprimir la carga NZB comprimida.",
  "error.reason.ACQUISITION_NZB_PAYLOAD_NOT_XML":
    "La carga de la descarga NZB no parecía XML.",
  "error.reason.ACQUISITION_NZB_ROOT_INVALID":
    "El elemento raíz de la carga de la descarga NZB debe ser <nzb>.",
  "error.reason.ACQUISITION_NZB_TEXT_DECODE_FAILED":
    "Falló la decodificación del texto XML del NZB.",
  "error.reason.ACQUISITION_NZB_TRAILING_CONTENT":
    "La carga de la descarga NZB contiene contenido fuera de su elemento raíz.",
  "error.reason.ACQUISITION_NZB_XML_INVALID":
    "La carga de la descarga NZB no era XML válido: final de archivo inesperado.",
  "error.reason.ACQUISITION_OUTPUT_FILENAME_INVALID":
    "El nombre de salida no es un nombre de archivo simple.",
  "error.reason.ACQUISITION_PASSWORD_RETRY_INPUT_REQUIRED":
    "Se requieren el ID de la tarea y la contraseña de reemplazo.",
  "error.reason.ACQUISITION_PAUSED_CONTENT_COVERED_RELEASE":
    "La adquisición está en pausa para el contenido que cubre este lanzamiento. Reanúdala antes de buscar.",
  "error.reason.ACQUISITION_PAUSED_WHILE_SEARCH_WAITING":
    "La adquisición se pausó mientras esta búsqueda esperaba. Reanúdala antes de buscar.",
  "error.reason.ACQUISITION_PROWLARR_AUTH_FAILED":
    "Prowlarr rechazó las credenciales configuradas.",
  "error.reason.ACQUISITION_PROWLARR_CONFIG_INVALID":
    "La configuración de Prowlarr no es válida.",
  "error.reason.ACQUISITION_PROWLARR_PARENT_SEARCH_UNSUPPORTED":
    "Las configuraciones principales de Prowlarr son solo de gestión; busca a través de los indexadores secundarios sincronizados.",
  "httpRelease.refusal.detailsUnavailable":
    "Los detalles de este lanzamiento ya no están disponibles. Busca de nuevo para descargarlo.",
  "httpRelease.refusal.live":
    "Este lanzamiento es una transmisión en directo y no se puede descargar.",
  "httpRelease.refusal.upcoming": "Este lanzamiento aún no se ha publicado.",
  "httpRelease.refusal.removed": "El proveedor ha retirado este lanzamiento.",
  "httpRelease.refusal.unsupportedTransport":
    "Este lanzamiento no se ofrece en un formato que el descargador HTTP pueda obtener.",
  "httpRelease.refusal.separateTracks":
    "Este lanzamiento solo se ofrece como pistas de audio y vídeo separadas, que no se pueden combinar.",
  "httpRelease.refusal.noMediaResource":
    "Este lanzamiento no tiene ningún archivo multimedia para descargar.",
  "httpRelease.refusal.noSubtitleResource":
    "No se ofrecen subtítulos en un idioma deseado para este lanzamiento.",
  "httpRelease.refusal.noAudioResource":
    "Ningún recurso multimedia cumple los idiomas de audio requeridos.",
  "httpRelease.refusal.unsupportedAuth":
    "Este recurso necesita un inicio de sesión en el proveedor que el descargador HTTP no puede proporcionar.",
  "httpRelease.refusal.unknownContainer":
    "El contenido descargado no se pudo identificar como un contenedor de vídeo compatible. Se conservó el archivo parcial.",
  "httpRelease.refusal.destinationExists":
    "El destino ya existe. No se tocaron los archivos existentes.",
  "httpRelease.refusal.publicationFailed":
    "La descarga no se pudo publicar de forma segura en este sistema de archivos. Se conservó el archivo parcial.",
  "httpRelease.refusal.recoveryUnverified":
    "La salida existente no se pudo verificar con esta descarga. Se conservó para inspeccionarla.",
  "palette.title": "Paleta de colores",
  "palette.description":
    "Elige un aspecto para tu cuenta en todos los dispositivos.",
  "palette.scryerDefault": "Predeterminada de Scryer",
  "palette.slate": "Pizarra",
  "palette.ocean": "Océano",
  "palette.forest": "Bosque",
  "palette.plum": "Ciruela",
  "palette.ember": "Brasa",
  "palette.graphite": "Grafito",
  "palette.papyrus": "Papiro",
  "palette.choose": "Elegir paleta de colores",
  "palette.saveFailed":
    "No se pudo guardar tu aspecto. Se restableció tu selección anterior.",
  "titleDelete.refusal.selection": "Selecciona títulos sin duplicados.",
  "titleDelete.refusal.busy": "Ya hay una eliminación en curso.",
  "titleDelete.refusal.preview":
    "Actualiza la vista previa de eliminación y confírmala.",
  "titleDelete.refusal.confirmation":
    "Escribe DELETE para confirmar la eliminación.",
  "titleDelete.refusal.boundary":
    "La carpeta del título debe estar dentro de una raíz de biblioteca, no ser la raíz.",
  "titleDelete.refusal.ownership":
    "No se pudo verificar a qué título pertenece la carpeta. Se conservaron los archivos.",
  "titleDelete.refusal.layout":
    "La carpeta o su contenido no se pueden eliminar con seguridad como un solo título.",
  "titleDelete.refusal.unavailable":
    "Una raíz de biblioteca no está disponible. Restablece el acceso y genera otra vista previa.",
  "titleDelete.refusal.outsideRoots":
    "La ruta del archivo está fuera de todas las raíces de biblioteca configuradas. Corrige las raíces de la biblioteca o la carpeta del título y genera otra vista previa.",
  "queue.attention.downloadPasswordRetry":
    "Un reintento de contraseña de la descarga está pendiente de conciliación. Elimina esta descarga si el cliente ya no tiene el trabajo.",
  "titleDelete.refusal.recycle":
    "Se eliminó el título, pero no se pudieron purgar algunas entradas de la papelera.",
  "titleDelete.refusal.retry":
    "Falló la limpieza del catálogo. Obtén otra vista previa antes de reintentar.",
  "settings.downloadClientHttpDownloadDir": "Carpeta de descargas",
  "settings.downloadClientHttpDownloadDirHelp":
    "Donde se escriben los archivos terminados y sus partes, tal como Scryer ve la ruta. Scryer guarda la cola de este descargador en una carpeta .scryer-http dentro de ella.",
  "settings.downloadClientHttpMaxConcurrentDownloads": "Descargas simultáneas",
  "settings.downloadClientHttpMaxConcurrentDownloadsHelp":
    "Cuántas versiones se descargan a la vez (de 1 a 8).",
  "settings.downloadClientHttpMaxConnectionsPerHost": "Conexiones por servidor",
  "settings.downloadClientHttpMaxConnectionsPerHostHelp":
    "Cuántas descargas pueden leer del mismo servidor a la vez (de 1 a 8).",
  "settings.downloadClientHttpBandwidthLimit":
    "Límite de ancho de banda (KiB/s)",
  "settings.downloadClientHttpBandwidthLimitHelp":
    "Limita la descarga a este equipo, compartido por todas las descargas de este cliente. Vacío o 0 significa sin límite.",
  "settings.downloadClientTorboxApiKey": "Token de API",
  "settings.downloadClientTorboxApiKeyHelp":
    "El token de API de la cuenta de TorBox.",
  "settings.downloadClientTorboxCachedOnly": "Solo en caché",
  "settings.downloadClientTorboxCachedOnlyHelp":
    "Rechazar las descargas que TorBox no tenga ya en caché.",
  "httpRelease.refusal.filePathInvalid":
    "Un archivo de esta descarga tiene una ruta que no se puede guardar dentro de su carpeta de descarga.",
  "httpRelease.refusal.tooManyFiles":
    "Esta descarga tiene más archivos de los que puede contener una descarga.",
  "httpRelease.refusal.linkKeyInvalid":
    "Un archivo de esta descarga no tiene una referencia de enlace utilizable.",
  "httpRelease.refusal.linkSourceUnavailable":
    "Un archivo de esta descarga necesita un enlace que este descargador no puede obtener.",
  "httpRelease.refusal.linkRefused":
    "El servidor rechazó repetidamente los enlaces de descarga de un archivo.",
  "httpRelease.refusal.linkUnavailable":
    "No llegó a estar disponible ningún enlace de descarga para un archivo.",
  "httpRelease.refusal.diskFull":
    "El disco se quedó sin espacio mientras se descargaba un archivo.",
  "error.reason.TORBOX_TOKEN_REJECTED": "TorBox rechazó el token de API.",
  "error.reason.TORBOX_PLAN_RESTRICTED":
    "El plan de TorBox no incluye esta función.",
  "error.reason.TORBOX_ACTIVE_LIMIT":
    "La cuenta de TorBox alcanzó su límite de descargas activas.",
  "error.reason.TORBOX_COOLDOWN_LIMIT":
    "La cuenta de TorBox está en un periodo de espera y aún no acepta descargas nuevas.",
  "error.reason.TORBOX_MONTHLY_LIMIT":
    "La cuenta de TorBox alcanzó su límite mensual de descargas.",
  "error.reason.TORBOX_HOURLY_LIMIT":
    "Se alcanzó el límite por hora de descargas nuevas de TorBox.",
  "error.reason.TORBOX_DOWNLOAD_TOO_LARGE":
    "Esta descarga es más grande de lo que permite el plan de TorBox.",
  "error.reason.TORBOX_NOT_CACHED":
    "TorBox no tiene esta descarga en caché, y este cliente solo acepta descargas en caché.",
  "error.reason.TORBOX_INVALID_TORRENT": "TorBox no pudo leer el torrent.",
  "error.reason.TORBOX_INVALID_NZB": "No se pudo leer el NZB.",
  "error.reason.TORBOX_DUPLICATE_ITEM":
    "Esta descarga ya está en la cuenta de TorBox.",
  "error.reason.TORBOX_ITEM_NOT_FOUND": "TorBox no tiene este elemento.",
  "error.reason.TORBOX_LINK_OFFLINE":
    "El enlace de descarga de TorBox está fuera de línea.",
  "error.reason.TORBOX_RATE_LIMITED":
    "TorBox está limitando la frecuencia con la que acepta solicitudes.",
  "error.reason.TORBOX_UNAVAILABLE": "TorBox no está disponible.",
  "error.reason.TORBOX_FILE_INFECTED":
    "TorBox marcó un archivo de esta descarga como infectado.",
  "error.reason.TORBOX_FILE_ZIPPED":
    "TorBox ofrece un archivo de esta descarga solo como archivo zip.",
  "error.reason.TORBOX_NO_VIDEO_FILE":
    "Esta descarga de TorBox no tiene ningún archivo de vídeo.",
  "error.reason.TORBOX_REMOTE_FAILED":
    "TorBox informa de que esta descarga falló.",
  "error.reason.TORBOX_ITEM_MISSING": "TorBox ya no tiene esta descarga.",
  "error.reason.TORBOX_STALLED": "Esta descarga está estancada en TorBox.",
  "error.reason.TORBOX_FILE_PATHS_UNUSABLE":
    "Los nombres de archivo de esta descarga de TorBox no se pueden guardar en este sistema.",
  "error.reason.TORBOX_SOURCE_MISSING":
    "Este release no tiene enlace magnet, archivo torrent ni NZB que enviar a TorBox.",
  "error.reason.TORBOX_ACTION_UNSUPPORTED":
    "TorBox no admite esta acción para esta descarga.",
  "error.reason.TORBOX_JOB_NOT_FOUND":
    "Este cliente de TorBox no tiene esa descarga.",
  "error.reason.TORBOX_TOKEN_REQUIRED":
    "El cliente de TorBox no tiene token de API.",
  "error.reason.TORBOX_ACCOUNT_TOO_LARGE":
    "La cuenta de TorBox tiene más elementos de los que Scryer revisa para una nueva descarga. Elimina algunos elementos en TorBox.",
  "settings.publicUrlTitle": "URL pública",
  "settings.publicUrlHelp":
    "La dirección que usan las personas y los servicios para acceder a Scryer, como https://scryer.example.com. La vinculación de cuentas y OAuth aplican un cambio de inmediato; las llaves de acceso, después de reiniciar Scryer.",
  "settings.publicUrlLabel": "URL pública",
  "settings.publicUrlEnvironmentLocked":
    "Definida por SCRYER_PUBLIC_URL. Cambia la variable de entorno para editarla.",
  "settings.publicUrlInvalid":
    "La URL pública configurada no es válida y no se usa: {{error}}",
  "settings.publicUrlError.invalid_url":
    "Introduce una URL http o https absoluta, como https://scryer.example.com.",
  "settings.publicUrlError.wildcard_host":
    "La URL pública debe indicar un único host, no un comodín.",
  "settings.publicUrlError.credentials":
    "La URL pública no debe incluir usuario ni contraseña.",
  "settings.publicUrlError.query_or_fragment":
    "La URL pública no debe incluir una cadena de consulta ni un fragmento.",
  "settings.publicUrlError.path_not_allowed":
    "Scryer se sirve en la raíz, así que la URL pública no debe incluir una ruta.",
  "settings.publicUrlError.path_mismatch":
    "La ruta de la URL pública debe estar vacía o coincidir con la ruta base de Scryer.",
  "settings.publicUrlError.environment_locked":
    "La URL pública la define SCRYER_PUBLIC_URL y no se puede cambiar aquí.",
  "settings.publicUrlError.save_and_reset":
    "Guarda una URL pública o bórrala, no ambas cosas.",
  "settings.publicUrlError.passkey_acknowledgement_required":
    "Este cambio hace que las llaves de acceso registradas dejen de funcionar. Confírmalo para guardar.",
  "settings.publicUrlPasskeyRestart":
    "Las llaves de acceso adoptan un cambio de URL pública después de reiniciar Scryer.",
  "settings.publicUrlClear": "Borrar URL pública",
  "settings.publicUrlSaved": "URL pública guardada.",
  "settings.publicUrlLoadError": "No se pudo cargar la URL pública.",
  "settings.publicUrlSaveError": "No se pudo guardar la URL pública.",
  "settings.publicUrlEffectiveValues": "Valores efectivos",
  "settings.publicUrlColumnSetting": "Ajuste",
  "settings.publicUrlColumnValue": "Valor",
  "settings.publicUrlColumnSource": "Origen",
  "settings.publicUrlEffective": "URL pública",
  "settings.publicUrlBasePath": "Ruta base",
  "settings.publicUrlBindAddress": "Dirección de escucha",
  "settings.publicUrlBindPending": "Dirección de escucha tras reiniciar",
  "settings.networkGroupTitle": "Red",
  "settings.networkTitle": "Quién puede acceder a Scryer",
  "settings.networkHelp":
    "Elige si solo este equipo u otros equipos de tu red pueden abrir Scryer. Los cambios se aplican cuando Scryer se reinicia.",
  "settings.networkAdvanced": "Avanzado",
  "settings.networkCustom": "Una dirección concreta de este equipo",
  "settings.networkCustomLabel": "Dirección IP",
  "settings.networkCustomHelp":
    "Introduce una dirección IP que pertenezca a este equipo, como su dirección en tu red. Scryer mantiene su puerto actual.",
  "settings.networkPinnedEnvironment":
    "Estos controles están desactivados porque SCRYER_BIND en la configuración de inicio de Scryer anula este ajuste. Las ejecuciones de desarrollo iniciadas con cargo xtask serve lo establecen automáticamente. Cambia la dirección en tu configuración de inicio y reinicia Scryer, o quita la anulación para gestionarla aquí.",
  "settings.networkPinnedContainer":
    "El acceso de red lo deciden los puertos que publica tu contenedor, así que no se puede cambiar aquí.",
  "settings.networkClear": "Usar el predeterminado",
  "settings.networkSaved": "Acceso de red guardado.",
  "settings.networkLoadError": "No se pudo cargar el acceso de red.",
  "settings.networkSaveError": "No se pudo guardar el acceso de red.",
  "settings.networkPendingSource": "Tras reiniciar",
  "settings.networkRestartPending":
    "Scryer escuchará en {{address}} cuando se reinicie.",
  "settings.networkRestartNow": "Reiniciar ahora",
  "settings.networkRestarting": "Reiniciando Scryer…",
  "settings.networkRestartUnreachable":
    "Scryer no ha respondido en 45 segundos. Si cambiaste quién puede acceder, ábrelo en su nueva dirección ({{address}}) o revisa la salida del servidor.",
  "settings.networkRestartFailed": "No se pudo reiniciar Scryer.",
  "settings.networkFallbackTitle":
    "Scryer está escuchando en {{address}} en lugar de la dirección configurada.",
  "settings.networkFallback.unbindable":
    "Scryer no pudo usar {{address}}, así que siguió accesible solo desde este equipo. Comprueba que la dirección pertenezca a este equipo y vuelve a elegir.",
  "settings.networkFallback.storedInvalid":
    "La dirección de red guardada no es válida, así que Scryer usó la predeterminada. Vuelve a elegir para reemplazarla.",
  "settings.networkFallback.storedUnreadable":
    "La dirección de red guardada no se pudo leer, así que Scryer usó la predeterminada. Vuelve a elegir para reemplazarla.",
  "settings.publicUrlTrustedProxies": "Proxies de confianza",
  "settings.publicUrlPasskeyRpId":
    "ID de la parte de confianza de llaves de acceso",
  "settings.publicUrlPasskeyRpOrigin": "Origen de llaves de acceso",
  "settings.publicUrlNotSet": "Sin definir",
  "settings.publicUrlSourceEnvironment": "Entorno",
  "settings.publicUrlSourceSettings": "Ajustes guardados",
  "settings.publicUrlSourceDefault": "Predeterminado",
  "settings.publicUrlSourcePublicUrl": "URL pública",
  "settings.publicUrlPasskeyWarningTitle":
    "Las llaves de acceso existentes dejarán de funcionar",
  "settings.publicUrlPasskeyWarningChanged":
    "Hay llaves de acceso registradas para {{rpId}}. Tras el próximo reinicio, las llaves de acceso pasan a {{nextRpId}} y ninguna llave de acceso existente podrá iniciar sesión.",
  "settings.publicUrlPasskeyWarningDisabled":
    "Hay llaves de acceso registradas para {{rpId}}. Esta URL pública no admite llaves de acceso (necesitan un nombre de dominio https o localhost), así que tras el próximo reinicio las llaves de acceso se desactivan y ninguna llave de acceso existente podrá iniciar sesión.",
  "settings.publicUrlPasskeyWarningCounts":
    "{{users}} usuarios tienen llaves de acceso. {{passkeyOnly}} de ellos no tienen una aplicación de autenticación como segundo factor y quedarán bloqueados: no podrán iniciar sesión hasta que se restablezcan sus factores.",
  "settings.publicUrlPasskeyWarningCountsUnknown":
    "Scryer no pudo contar las llaves de acceso registradas; da por hecho que algunos usuarios quedarán bloqueados.",
  "settings.publicUrlPasskeyWarningRecovery":
    "Para recuperar el acceso, un administrador que aún pueda iniciar sesión puede abrir {{users}} y usar {{reset}} para cada usuario bloqueado; o revierte la URL pública y reinicia Scryer; o inicia Scryer con SCRYER_RECOVERY_ADMIN_PASSWORD para entrar como administrador de recuperación.",
  "settings.publicUrlPasskeyWarningConfirm": "Guardar de todos modos",
  "settings.pluginSettings": "Ajustes del plugin",
  "settings.pluginSettingsLoadFailed":
    "No se pudieron cargar los ajustes del plugin.",
  "settings.pluginSettingsLoading": "Cargando los ajustes del plugin…",
  "settings.additionalArchivePasswords": "Contraseñas adicionales",
  "settings.additionalArchivePasswordsHelp":
    "Una contraseña por línea. Solo se prueban cuando un archivo comprimido requiere contraseña.",
  "settings.pluginSecretSaved":
    "Hay un valor guardado. Introduce uno de reemplazo o bórralo.",
  "settings.showEnteredPasswords": "Mostrar las contraseñas introducidas",
  "settings.hideEnteredPasswords": "Ocultar las contraseñas introducidas",
  "settings.pluginSettingsSaveFailed":
    "No se pudieron guardar los ajustes del plugin.",
  "settings.regoValidationUnavailable":
    "Validación no disponible. Comprueba tu conexión e intenta guardar de nuevo.",
  "settings.regoValidationFailed":
    "Falló la validación de la regla. Mostrar errores.",
  "settings.regoFileAvailability":
    "Solo disponible al puntuar un archivo importado con información multimedia. Durante las búsquedas de lanzamientos, input.file es null; compruébalo antes de leer sus campos.",
  "settings.regoExtraAvailability":
    "Atributos proporcionados por el indexador. Las claves varían según el indexador y no se sugieren.",
  "settings.regoSnippetLabel": "Fragmento",
  "settings.regoHelper.blockScore":
    "Devuelve la penalización de bloqueo estándar (-10000). Otras entradas de puntuación todavía pueden compensar esta penalización.",
  "settings.regoHelper.sizeGib":
    "Convierte un número de bytes a gibibytes (GiB).",
  "settings.regoHelper.langMatches":
    "Compara un código de idioma con otro código o con un alias de idioma compatible.",
  "settings.regoHelper.normalizeSource":
    "Normaliza una etiqueta de origen, como webdl a WEB-DL.",
  "settings.regoHelper.normalizeCodec":
    "Normaliza una etiqueta de códec, como x265 a H.265.",
  "settings.regoHelper.lower": "Convierte una cadena a minúsculas.",
  "settings.regoHelper.upper": "Convierte una cadena a mayúsculas.",
  "settings.regoHelper.count":
    "Cuenta los elementos de un array, conjunto u objeto, o los caracteres de una cadena.",
  "settings.regoHelper.objectGet":
    "Lee una clave de un objeto y devuelve el valor predeterminado si no existe. Usa un dato de entrada con nombre en las reglas de solicitudes y del ciclo de vida.",
  "settings.regoHelper.startsWith":
    "Indica si una cadena empieza por un prefijo.",
  "settings.regoSnippet.scoreEntry":
    "Añade un ajuste de puntuación con nombre cuando se cumple una condición del lanzamiento.",
  "settings.regoSnippet.tagScore":
    "Añade un ajuste de puntuación para una etiqueta de título. Reemplaza los marcadores de la etiqueta y la puntuación.",
  "settings.regoSnippet.nullableField":
    "Comprueba que haya un grupo de lanzamiento antes de comparar su nombre en minúsculas.",
  "settings.regoSnippet.denyRequest":
    "Rechaza una solicitud cuando su dato de contenido para adultos es verdadero.",
  "settings.regoSnippet.manualRequest":
    "Exige revisión manual cuando el número de aprobaciones recientes alcanza un umbral.",
  "settings.regoHelper.daysSince":
    "Días completos entre una marca de tiempo RFC3339 y el momento de la evaluación. Solo en reglas del ciclo de vida.",
  "settings.regoSnippet.unmonitorTagged":
    "Deja de monitorizar un sujeto que lleva una etiqueta.",
  "settings.regoSnippet.tagAfterDays":
    "Etiqueta un sujeto añadido hace más de un número de días.",
  "settings.regoSnippet.setProfile":
    "Mueve los títulos grandes a un perfil de calidad con nombre.",
  "settings.trustedProxiesTitle":
    "Proxies de confianza para la limitación de frecuencia",
  "settings.trustedProxiesHelp":
    "Confía en X-Forwarded-For solo desde estas direcciones de proxy al identificar clientes para la limitación de frecuencia. Esto no cambia las reglas de inicio de sesión, el acceso local ni las exenciones de la limitación de frecuencia. Los cambios se aplican de inmediato.",
  "settings.trustedProxiesAddresses":
    "Direcciones IPv4, IPv6 o CIDR (una por línea o separadas por comas)",
  "settings.trustedProxiesEmptyHelp":
    "Guardar una lista vacía no confía en ningún proxy. Los ajustes guardados anulan SCRYER_RATE_LIMIT_TRUSTED_PROXY_IPS.",
  "settings.trustedProxiesSavedSource": "Origen: ajustes guardados",
  "settings.trustedProxiesEnvironmentSource":
    "Origen: entorno (de forma predeterminada, ningún proxy de confianza)",
  "settings.trustedProxiesReset": "Usar entorno/predeterminado",
  "settings.trustedProxiesSaved": "Política de proxies de confianza aplicada.",
  "settings.trustedProxiesLoadError":
    "No se pudieron cargar los ajustes de proxies de confianza.",
  "settings.trustedProxiesSaveError":
    "No se pudieron guardar los ajustes de proxies de confianza.",
  "mediaInfo.discIntactImport":
    "La imagen de disco se importa como un solo archivo. Asigna explícitamente cada título creado a episodios.",
  "mediaInfo.discReviewRequired": "El análisis del disco necesita revisión",
  "mediaInfo.discImportMovie": "Importar película",
  "mediaInfo.discSkip": "Omitir (sin asignar)",
  "mediaInfo.discAutomaticChoice": "Título más largo automático",
  "mediaInfo.discNoTitles":
    "No se encontraron títulos de disco compatibles. El origen se quedará donde está.",
  "scoring.mandatoryRejection": "Requisito obligatorio incumplido",
  "scoring.finalScoreRejection": "Puntuación final rechazada",
  "settings.refFnBlockScore":
    "Devuelve -10000 como penalización que otras puntuaciones pueden compensar",
  "settings.refFnSizeGib":
    "Convierte bytes a GiB (p. ej. scryer.size_gib(input.release.size_bytes) > 50)",
  "settings.refFnLangMatches":
    'Compara códigos ISO 639-3 con alias (p. ej. scryer.lang_matches("jpn", "ja") es true)',
  "settings.refFnNormalizeSource":
    'Normaliza los nombres de origen (p. ej. "webdl" pasa a "WEB-DL")',
  "settings.refFnNormalizeCodec":
    'Normaliza los nombres de códec (p. ej. "h264" pasa a "H.264")',
  "settings.refSectionSandbox": "Sandbox y restricciones",
  "settings.refSandboxIntro":
    "Todas las reglas de usuario se ejecutan dentro de un evaluador Rego aislado con las siguientes restricciones:",
  "settings.refSandboxNoIO":
    "Sin acceso a la red ni al sistema de archivos: las reglas no pueden hacer solicitudes HTTP, leer archivos ni realizar ninguna E/S. Los builtins estándar de OPA como http.send no están disponibles.",
  "settings.refSandboxPkgIsolation":
    "Aislamiento de paquetes: cada regla se coloca automáticamente en su propio paquete y no puede modificar otra regla. Una regla que no es una regla base puede leer la salida de otra regla mediante data.scryer.rules.user.<id>.",
  "settings.refSandboxReadOnly":
    "Entrada de solo lectura: las reglas solo pueden leer el documento input. No pueden modificar el estado de la aplicación ni conservar datos entre evaluaciones.",
  "settings.refSandboxOutputRestricted":
    "Salida limitada a score_entry: de cada regla solo se extrae el mapa score_entry. Cualquier otra definición o asignación se ignora.",
  "settings.refSandboxIntegerOnly":
    "Deltas de puntuación solo enteros: los valores de score_entry deben ser enteros dentro del rango de i32. Los decimales se rechazan durante la validación (usa round() o ceil() para convertirlos).",
  "settings.refSandboxValidation":
    "Validación previa al guardado: las reglas se compilan y se prueban en simulación con una entrada sintética antes de poder guardarse. Las reglas no válidas se rechazan.",
  "settings.refSandboxErrorIsolation":
    "Aislamiento de errores: si una regla falla en tiempo de ejecución, el resto de reglas se siguen evaluando con normalidad. Al puntuar, el fallo se registra y la regla aporta 0. En la comprobación de importación tras la descarga, un fallo en tu regla retiene la importación para revisarla.",
  "settings.refSectionOutput": "Formato de salida de las reglas",
  "settings.refOutputIntro":
    "Las reglas deben definir una regla score_entry que devuelva un mapa de claves de texto (códigos de puntuación) a valores enteros (deltas de puntos). Los valores positivos favorecen el lanzamiento, los negativos lo penalizan y scryer.block_score() aporta una penalización recuperable de -10000. La idoneidad se decide después de sumar todas las aportaciones; los requisitos obligatorios del perfil siguen bloqueando. Las reglas basadas en archivos no hacen nada antes de la descarga porque input.file es null hasta la evaluación posterior a la descarga.",
  "label.ready": "Listo",
  "label.moreInfo": "Más información",
  "label.search": "Buscar",
  "label.autoSearch": "Búsqueda automática",
  "label.interactiveSearch": "Búsqueda interactiva",
  "label.interactive": "Interactiva",
  "label.searching": "Buscando",
  "help.autoSearchTooltip":
    "Buscar automáticamente y añadir a la cola el último lanzamiento coincidente para este elemento.",
  "help.interactiveSearchTooltip":
    "Buscar ahora para este elemento y abrir el selector de lanzamientos para elegir qué añadir a la cola.",
  "series.searchSeason": "Buscar temporada completa",
  "help.seasonSearchTooltip":
    "Buscar en los indexadores un lanzamiento de temporada completa para esta temporada.",
  "series.interactiveSearchSeason": "Buscar temporada",
  "help.seasonInteractiveSearchTooltip":
    "Busca ahora toda esta temporada y elige qué lanzamiento poner en cola.",
  "label.refresh": "Actualizar",
  "label.refreshing": "Actualizando…",
  "label.retry": "Reintentar",
  "label.save": "Guardar",
  "label.saving": "Guardando…",
  "label.loading": "Cargando…",
  "label.moveUp": "Mover arriba",
  "label.moveDown": "Mover abajo",
  "label.update": "Actualizar",
  "label.name": "Nombre",
  "label.load": "Cargar",
  "label.edit": "Editar",
  "label.delete": "Eliminar",
  "label.account": "Cuenta",
  "label.actions": "Acciones",
  "label.advanced": "Avanzado",
  "label.custom": "Personalizado",
  "label.create": "Crear",
  "label.cancel": "Cancelar",
  "folderBrowser.selectPath": "Seleccionar ruta",
  "folderBrowser.go": "Ir",
  "folderBrowser.descriptionFileOrFolder":
    "Explora rutas en el host de Scryer y selecciona un archivo o una carpeta.",
  "folderBrowser.descriptionFile":
    "Explora rutas en el host de Scryer y selecciona un archivo.",
  "folderBrowser.descriptionFolder":
    "Explora rutas en el host de Scryer y selecciona una carpeta.",
  "folderBrowser.loading": "Cargando carpetas",
  "folderBrowser.emptyFilesAndFolders": "Sin archivos ni subdirectorios",
  "folderBrowser.emptyFolders": "Sin subdirectorios",
  "folderBrowser.error": "No se puede explorar la ruta.",
  "folderBrowser.browseRoot": "Explorar /",
  "folderBrowser.selectFolder": "Seleccionar carpeta",
  "folderBrowser.newFolder": "Nueva carpeta",
  "folderBrowser.newFolderName": "Nombre de la carpeta",
  "folderBrowser.create": "Crear",
  "folderBrowser.newFolderFailed": "No se pudo crear la carpeta.",
  "label.discard": "Descartar cambios",
  "error.reason.FOLDER_CREATE_NAME_REQUIRED":
    "Escribe un nombre para la carpeta.",
  "error.reason.FOLDER_CREATE_NAME_RESERVED":
    "Ese nombre está reservado y no se puede usar para una carpeta.",
  "error.reason.FOLDER_CREATE_NAME_INVALID_CHARACTERS":
    'Los nombres de carpeta no pueden contener / \\ : * ? " < > | ni caracteres de control.',
  "error.reason.FOLDER_CREATE_NAME_TRAILING_DOT":
    "Los nombres de carpeta no pueden terminar en punto.",
  "error.reason.FOLDER_CREATE_NAME_HIDDEN":
    "Los nombres de carpeta no pueden empezar por punto, porque la carpeta quedaría oculta.",
  "error.reason.FOLDER_CREATE_NAME_TOO_LONG":
    "Ese nombre es demasiado largo para esta unidad.",
  "error.reason.FOLDER_CREATE_NAME_NOT_ALLOWED":
    "Esta unidad no acepta ese nombre. Prueba con uno más sencillo.",
  "error.reason.FOLDER_CREATE_PARENT_NOT_ABSOLUTE":
    "Elige una ruta de carpeta absoluta.",
  "error.reason.FOLDER_CREATE_PARENT_MISSING":
    "La carpeta en la que estás ya no existe o no se puede acceder a ella.",
  "error.reason.FOLDER_CREATE_PARENT_NOT_DIRECTORY":
    "La ruta en la que estás es un archivo, no una carpeta.",
  "error.reason.FOLDER_CREATE_ALREADY_EXISTS":
    "Ya hay un archivo o una carpeta con ese nombre aquí. Algunas unidades no distinguen entre mayúsculas y minúsculas.",
  "error.reason.FOLDER_CREATE_PERMISSION_DENIED":
    "Scryer no tiene permiso para crear carpetas aquí. Revisa los permisos de la carpeta para el usuario con el que se ejecuta Scryer (PUID y PGID en Docker).",
  "error.reason.FOLDER_CREATE_READ_ONLY":
    "Esta unidad es de solo lectura. Si Scryer se ejecuta en Docker, comprueba que el volumen no esté montado como solo lectura (:ro).",
  "error.reason.FOLDER_CREATE_DISK_FULL":
    "La unidad está llena o se ha agotado su cuota de almacenamiento.",
  "error.reason.FOLDER_CREATE_FOLDER_FULL":
    "Esta carpeta ya contiene tantas subcarpetas como permite su unidad.",
  "error.reason.FOLDER_CREATE_NOT_SUPPORTED":
    "Esta ubicación no permite crear carpetas.",
  "error.reason.FOLDER_CREATE_DRIVE_UNAVAILABLE":
    "La unidad o el recurso compartido de red no responde. Comprueba que esté conectado y montado.",
  "error.reason.FOLDER_CREATE_FAILED":
    "Scryer no pudo crear la carpeta. El registro del servidor tiene los detalles.",
  "error.reason.INTERFACE_CATALOG_FILTER_BLANK":
    "Las entradas del filtro del catálogo no pueden estar en blanco.",
  "error.reason.INTERFACE_CATALOG_RATING_INVALID":
    "Elige una valoración mínima entre 0 y 10.",
  "error.reason.INTERFACE_CATALOG_TAG_FILTER_INVALID":
    "Elige etiquetas del catálogo válidas.",
  "error.reason.INTERFACE_CATALOG_YEARS_INVALID":
    "El año mínimo no puede superar el año máximo.",
  "error.reason.INTERFACE_CONFIG_KEY_REQUIRED":
    "Introduce una clave de configuración.",
  "error.reason.INTERFACE_CONFIG_NUMBER_INVALID":
    "Introduce un número finito válido.",
  "error.reason.INTERFACE_CONFIG_VALUE_AMBIGUOUS":
    "Indica exactamente un valor de configuración.",
  "error.reason.INTERFACE_CONFIG_VALUE_OUT_OF_RANGE":
    "El valor de configuración está fuera de su rango permitido.",
  "error.reason.INTERFACE_CUSTOM_JOB_ID_REQUIRED":
    "Elige la tarea personalizada que ejecutar.",
  "error.reason.INTERFACE_CUSTOM_JOB_ID_UNEXPECTED":
    "Un identificador de tarea personalizada solo se puede usar con una tarea personalizada.",
  "error.reason.INTERFACE_DISCOVERY_FACET_UNSUPPORTED":
    "Elige un tipo de medio compatible.",
  "error.reason.INTERFACE_DISCOVERY_FILTER_BLANK":
    "Las entradas del filtro de descubrimiento no pueden estar en blanco.",
  "error.reason.INTERFACE_DISCOVERY_LIMIT_INVALID":
    "Elige un número válido de resultados por sección.",
  "error.reason.INTERFACE_DISCOVERY_SECTION_BLANK":
    "Elige una sección de descubrimiento que abrir.",
  "error.reason.INTERFACE_DISCOVERY_RATING_INVALID":
    "Elige una valoración mínima entre 0 y 10.",
  "error.reason.INTERFACE_DISCOVERY_SURFACE_UNSUPPORTED":
    "Elige una superficie de descubrimiento compatible.",
  "error.reason.INTERFACE_DISCOVERY_YEARS_INVALID":
    "El año mínimo no puede superar el año máximo.",
  "error.reason.INTERFACE_DOWNLOAD_CLIENT_NOT_FOUND":
    "No se encontró el cliente de descarga.",
  "error.reason.INTERFACE_DOWNLOAD_CLIENT_PROVIDER_MISMATCH":
    "El cliente de descarga seleccionado usa otro tipo de proveedor.",
  "error.reason.INTERFACE_DOWNLOAD_ID_INVALID":
    "El identificador de la descarga no es válido.",
  "error.reason.INTERFACE_HISTORY_EVENT_TYPE_INVALID":
    "Elige un tipo de evento del historial de títulos compatible.",
  "error.reason.INTERFACE_IDEMPOTENCY_KEY_DUPLICATE":
    "Cada solicitud debe tener una clave de idempotencia única.",
  "error.reason.INTERFACE_IDEMPOTENCY_KEY_REQUIRED":
    "Se requiere una clave de idempotencia.",
  "error.reason.INTERFACE_IMPORT_LIBRARY_FACET_MISMATCH":
    "La biblioteca seleccionada tiene otro tipo de medio.",
  "error.reason.INTERFACE_IMPORT_MAPPING_DUPLICATE":
    "Cada raíz de origen solo se puede asignar una vez.",
  "error.reason.INTERFACE_IMPORT_MAPPING_FACET_MISMATCH":
    "La asignación tiene un tipo de medio incompatible.",
  "error.reason.INTERFACE_IMPORT_MAPPING_INCOMPLETE":
    "Asigna todas las raíces de origen antes de continuar.",
  "error.reason.INTERFACE_IMPORT_MAPPING_REQUIRED":
    "Conecta un origen o añade una asignación.",
  "error.reason.INTERFACE_IMPORT_MAPPING_ROOT_UNKNOWN":
    "Vuelve a conectar para descubrir la raíz de origen antes de asignarla.",
  "error.reason.INTERFACE_IMPORT_MAPPING_SOURCE_INCOMPLETE":
    "La asignación del origen requiere una clave y un tipo de origen.",
  "error.reason.INTERFACE_IMPORT_MAPPING_SOURCE_MISMATCH":
    "La asignación no coincide con el origen conectado.",
  "error.reason.INTERFACE_IMPORT_MAPPING_SOURCE_UNSELECTED":
    "La asignación hace referencia a un origen que no se seleccionó.",
  "error.reason.INTERFACE_IMPORT_PROWLARR_SOURCE_CONFLICT":
    "Elige un solo origen de Prowlarr.",
  "error.reason.INTERFACE_IMPORT_ROOT_LIBRARY_MISMATCH":
    "Elige una raíz que pertenezca a la biblioteca seleccionada.",
  "error.reason.INTERFACE_IMPORT_SOURCE_NOT_READY":
    "Espera a que termine el descubrimiento de orígenes antes de continuar.",
  "error.reason.INTERFACE_IMPORT_SOURCE_REQUIRED":
    "Conecta al menos un origen Arr o Prowlarr.",
  "error.reason.INTERFACE_IMPORT_URL_REQUIRED":
    "Introduce la URL base de la instancia de Arr.",
  "error.reason.INTERFACE_INDEXER_ERROR_LIMIT_INVALID":
    "Elige entre 1 y 100 errores del indexador.",
  "error.reason.INTERFACE_INTERACTIVE_SESSION_REQUIRED":
    "Inicia sesión con una sesión interactiva para continuar.",
  "error.reason.INTERFACE_LIST_EPISODE_POLICY_INVALID":
    "Elige una política de episodios para una lista de series o anime.",
  "error.reason.INTERFACE_LIST_EXCLUSIONS_INVALID":
    "Elige exclusiones canónicas válidas.",
  "error.reason.INTERFACE_LIST_EXCLUSION_TARGET_REQUIRED":
    "Elige la lista que excluir.",
  "error.reason.INTERFACE_LIST_FACET_REQUIRED":
    "Elige un tipo de medio para este filtro de lista.",
  "error.reason.INTERFACE_LIST_LANGUAGE_UNSUPPORTED":
    "Elige un idioma original compatible.",
  "error.reason.INTERFACE_LIST_NOT_PUBLIC":
    "Aquí solo se pueden seguir listas públicas.",
  "error.reason.INTERFACE_LIST_RATING_LIMIT_EXCEEDED":
    "Reduce el número de filtros de valoración mínima.",
  "error.reason.INTERFACE_LIST_RATING_OUT_OF_RANGE":
    "Elige una valoración mínima dentro de la escala de la fuente.",
  "error.reason.INTERFACE_LIST_RATING_SCALE_REQUIRED":
    "Elige una escala para el filtro de valoración.",
  "error.reason.INTERFACE_LIST_RATING_SOURCE_UNSUPPORTED":
    "Elige una fuente de valoraciones compatible.",
  "error.reason.INTERFACE_LIST_RATING_VALUE_REQUIRED":
    "Introduce un valor para el filtro de valoración.",
  "error.reason.INTERFACE_LOCATION_DESTINATION_INVALID":
    "Elige una ruta o una raíz de destino, no ambas.",
  "error.reason.INTERFACE_LOCATION_TARGET_INVALID":
    "Elige títulos o una raíz de biblioteca.",
  "error.reason.INTERFACE_LOGIN_MFA_CONFLICT":
    "Elige requisitos de MFA coherentes para este método de inicio de sesión.",
  "error.reason.INTERFACE_LOGIN_MFA_REQUIRED":
    "Elige un requisito de MFA para el inicio de sesión con Jellyfin.",
  "error.reason.INTERFACE_LIFECYCLE_RULE_NOT_FOUND":
    "No se encontró la regla del ciclo de vida.",
  "error.reason.INTERFACE_METADATA_DATE_INVALID":
    "Introduce una fecha de metadatos válida.",
  "error.reason.INTERFACE_METADATA_ID_INVALID":
    "Introduce un identificador de metadatos válido.",
  "error.reason.INTERFACE_NOTIFICATION_CHANNEL_NOT_FOUND":
    "No se encontró el canal de notificación.",
  "error.reason.INTERFACE_PROXY_PROTOCOL_UNSUPPORTED":
    "Elige un protocolo de proxy compatible.",
  "error.reason.INTERFACE_PROXY_PROVIDER_UNSUPPORTED":
    "Elige un proveedor de proxy compatible.",
  "error.reason.INTERFACE_PROXY_TIMEOUT_INVALID":
    "El tiempo de espera de la solicitud debe ser positivo.",
  "error.reason.INTERFACE_QUALITY_PROFILE_ID_REQUIRED":
    "Introduce un identificador de perfil de calidad.",
  "error.reason.INTERFACE_QUALITY_PROFILE_NAME_REQUIRED":
    "Introduce un nombre de perfil de calidad.",
  "error.reason.INTERFACE_QUALITY_PROFILE_PACK_MIN_MISSING_EPISODES_INVALID":
    "Introduce al menos 1 como mínimo de episodios que faltan para un pack.",
  "error.reason.INTERFACE_QUALITY_PROFILE_SERIES_PACK_MIN_MISSING_PERCENT_INVALID":
    "Introduce un porcentaje de 0 a 100 para los packs de varias temporadas.",
  "error.reason.INTERFACE_QUALITY_PROFILE_TIERS_REQUIRED":
    "Añade al menos un nivel de calidad.",
  "error.reason.INTERFACE_QUALITY_PROFILE_VALUE_INVALID":
    "Introduce un valor de perfil de calidad válido.",
  "error.reason.INTERFACE_RELEASE_EXTRA_INVALID":
    "Los datos adicionales del lanzamiento deben ser un objeto JSON.",
  "error.reason.INTERFACE_RELEASE_SEARCH_EPISODE_INCOMPLETE":
    "Elige una temporada y un episodio.",
  "error.reason.INTERFACE_RELEASE_SEARCH_MOVIE_SCOPE_INVALID":
    "La búsqueda de una película de la serie no puede incluir una temporada ni un episodio.",
  "error.reason.INTERFACE_RELEASE_SEARCH_QUERY_UNSUPPORTED":
    "Esta búsqueda usa un título, no texto libre. Ejecuta una búsqueda de texto libre como búsqueda interactiva.",
  "error.reason.INTERFACE_RELEASE_SEARCH_TITLE_REQUIRED":
    "Elige un título para buscar lanzamientos.",
  "error.reason.INTERFACE_REQUEST_LEASE_CONFLICT":
    "Elige una duración de concesión o una concesión ilimitada, no ambas.",
  "error.reason.INTERFACE_RESERVED_TAG":
    "Usa las opciones del título para cambiar las etiquetas reservadas.",
  "error.reason.INTERFACE_RESTORE_SETUP_REQUIRED":
    "La restauración solo está disponible antes de completar la configuración inicial.",
  "error.reason.INTERFACE_RESTORE_UNAVAILABLE":
    "La restauración no está disponible para esta instalación.",
  "error.reason.INTERFACE_RESTORE_UPLOAD_ID_INVALID":
    "Vuelve a inspeccionar el paquete de restauración antes de continuar.",
  "error.reason.INTERFACE_RESTORE_UPLOAD_INVALID":
    "El paquete de restauración subido no es válido.",
  "error.reason.INTERFACE_RESTORE_UPLOAD_NOT_FOUND":
    "No se encontró la subida de restauración. Vuelve a inspeccionar el paquete.",
  "error.reason.INTERFACE_ROOT_FOLDER_REQUIRED": "Elige una carpeta raíz.",
  "error.reason.INTERFACE_RULE_EXCLUSION_SUBJECT_REQUIRED":
    "Elige un sujeto para las exclusiones de episodios o temporadas.",
  "error.reason.INTERFACE_RULE_PREVIEW_TARGET_CONFLICT":
    "Elige una regla guardada o un comparador sin guardar, no ambos.",
  "error.reason.INTERFACE_RULE_PREVIEW_TARGET_REQUIRED":
    "Elige una regla guardada o proporciona un borrador con su acción.",
  "error.reason.INTERFACE_RULE_SCOPE_CONFLICT":
    "Elige títulos o una biblioteca, no ambos.",
  "error.reason.INTERFACE_RULE_SCOPE_REQUIRED":
    "Elige títulos o una biblioteca para la vista previa.",
  "error.reason.INTERFACE_RULE_SOURCE_REQUIRED":
    "Introduce el código fuente de la regla para previsualizar este comparador.",
  "error.reason.INTERFACE_RULE_SUBJECT_SELECTION_INVALID":
    "Selecciona títulos al seleccionar sujetos, sin seleccionar una biblioteca.",
  "error.reason.INTERFACE_SCRIPT_ACKNOWLEDGEMENT_REQUIRED":
    "Confirma que quieres ejecutar el script de shell en línea.",
  "error.reason.INTERFACE_SCRIPT_NOT_FOUND": "No se encontró el script.",
  "error.reason.INTERFACE_SCRIPT_PATH_NOT_ABSOLUTE":
    "La ruta del script debe ser absoluta.",
  "error.reason.INTERFACE_SCRIPT_PATH_REQUIRED":
    "Introduce la ruta de un archivo de script.",
  "error.reason.INTERFACE_SCRIPT_SCHEDULE_INCOMPLETE":
    "Completa los campos obligatorios para esta programación.",
  "error.reason.INTERFACE_SCRIPT_TRIGGER_IMMUTABLE":
    "Crea un script nuevo para usar otro disparador.",
  "error.reason.INTERFACE_SCRIPT_TYPE_INVALID":
    "Elige un tipo de script de posprocesamiento compatible.",
  "error.reason.INTERFACE_SUBTITLE_DELETE_CONFIRMATION_REQUIRED":
    "Previsualiza y confirma los archivos de subtítulos antes de eliminarlos.",
  "error.reason.INTERFACE_TAG_NOT_FOUND":
    "No se encontró la etiqueta del título.",
  "error.reason.INTERFACE_TIMESTAMP_INVALID":
    "Introduce una marca de tiempo válida.",
  "error.reason.INTERFACE_UPGRADE_INELIGIBLE":
    "Esta instalación no cumple los requisitos para la actualización solicitada.",
  "error.libraryScanAlreadyRunning":
    "Ya hay un escaneo de la biblioteca en curso.",
  "error.externalImportSessionGone":
    "Esta sesión de importación ha caducado. Vuelve a conectar para continuar.",
  "error.tagAlreadyExists": "Ya existe una etiqueta con este nombre.",
  "error.ruleTargetsPerson":
    "Se requiere gestionar permisos para usar campos del solicitante en una regla.",
  "error.rulePackUpToDate": "Este paquete de reglas ya está actualizado.",
  "error.lifecycleArmCountMismatch":
    "El número de candidatos cambió. Revisa y confirma de nuevo el número actual.",
  "error.mfaStepUpRequired":
    "La verificación de los ajustes caducó. Introduce un código del autenticador para continuar.",
  "error.reauthenticationRequired": "Verifica tu identidad para continuar.",
  "error.rateLimited": "Demasiadas solicitudes. Inténtalo de nuevo en breve.",
  "error.authenticationRequired": "Inicia sesión para continuar.",
  "error.internal": "Error interno del servidor",
  "error.internalReference":
    "Error interno del servidor. ID de referencia: {{id}}",
  "error.disconnected": "Desconectado",
  "label.clear": "Borrar",
  "label.add": "Añadir",
  "label.remove": "Eliminar",
  "label.yes": "Sí",
  "label.no": "No",
  "label.filter": "Filtro",
  "label.filterOptions": "Opciones de filtro",
  "label.noMatchingOptions": "No hay opciones coincidentes",
  "label.filters": "Filtros",
  "label.enabled": "Habilitado",
  "label.disabled": "Deshabilitado",
  "label.createEnabled": "Crear habilitada",
  "label.createDisabled": "Crear deshabilitada",
  "unit.seconds": "segundos",
  "label.enable": "Habilitar",
  "label.disable": "Deshabilitar",
  "label.version": "Versión",
  "label.type": "Tipo",
  "label.title": "Título",
  "label.status": "Estado",
  "label.duration": "Duración",
  "label.output": "Salida",
  "label.testConnection": "Probar conexión",
  "external.openOn": "Abrir en {{site}}",
  "label.unknown": "Desconocido",
  "label.multiEpisodePack": "Pack de varios episodios",
  "label.multiEpisodePackHint":
    "Este lanzamiento abarca más que el episodio que buscaste.",
  "label.unchanged": "Sin cambios",
  "label.deleting": "Eliminando…",
  "label.default": "predeterminado",
  "label.language": "Idioma",
  "label.movies": "Películas",
  "label.series": "Series",
  "label.anime": "Anime",
  "label.unknownType": "tipo desconocido",
  "label.yearUnknown": "año desconocido",
  "label.noArt": "sin carátula",
  "label.none": "Ninguno",
  "color.magenta": "Magenta",
  "color.crab": "Cangrejo",
  "nav.dashboard": "Panel",
  "nav.movies": "Películas",
  "nav.series": "Series",
  "nav.anime": "Anime",
  "nav.discovery": "Descubrir",
  "nav.activity": "Actividad",
  "nav.calendar": "Calendario",
  "nav.settings": "Ajustes",
  "nav.library": "Biblioteca",
  "nav.catalog": "Catálogo",
  "nav.import": "Importar",
  "nav.requests": "Solicitudes",
  "requests.empty": "No hay solicitudes pendientes para este filtro.",
  "requests.emptyMine": "No hay solicitudes para este filtro.",
  "requests.mode.admin": "Cola",
  "requests.mode.mine": "Mías",
  "requests.approve": "Aprobar",
  "requests.approveTitle": "Aprobar solicitud",
  "requests.approvedQualityProfile": "Perfil de calidad aprobado",
  "requests.approvedMonitorType": "Monitorización aprobada",
  "requests.dismiss": "Descartar",
  "requests.reopen": "Reabrir",
  "requests.requesterFilter.label": "Solicitante",
  "requests.requesterFilter.all": "Todos los solicitantes",
  "status.requestReopened": "Solicitud de {{name}} reabierta.",
  "requests.modify": "Modificar",
  "requests.modifyTitle": "Modificar solicitud",
  "requests.saveChanges": "Guardar cambios",
  "requests.cancelRequest": "Cancelar solicitud",
  "requests.requesters": "Solicitantes",
  "requests.requestedQualityProfile": "Perfil de calidad solicitado",
  "nav.logs": "Registros",
  "nav.serviceLogs": "Registros del servicio",
  "nav.auditLogs": "Registros de auditoría",
  "nav.users": "Usuarios",
  "nav.securityAccess": "Seguridad y acceso",
  "nav.mobileTitle": "Navegación de Scryer",
  "nav.mobileDescription": "Navegación principal de Scryer",
  "nav.mobileTrigger": "Abrir navegación",
  "nav.group.overview": "Resumen",
  "nav.group.catalogs": "Catálogos",
  "nav.group.discover": "Descubrir",
  "nav.group.requests": "Solicitudes",
  "nav.group.automation": "Automatización",
  "nav.group.integrations": "Integraciones",
  "nav.group.system": "Sistema",
  "nav.group.more": "Más",

  "dashboard.commandDescription": "Resumen de operaciones",
  "dashboard.greetingMorning": "Buenos días, {{name}}",
  "dashboard.greetingAfternoon": "Buenas tardes, {{name}}",
  "dashboard.greetingEvening": "Buenas noches, {{name}}",
  "dashboard.attentionCount": "{{count}} elementos requieren atención",
  "dashboard.attentionCountOne": "1 elemento requiere atención",
  "dashboard.allClear": "Todo funciona correctamente.",
  "dashboard.sourceRequests": "solicitudes",
  "dashboard.sourceImports": "importaciones",
  "dashboard.sourcePlugins": "complementos",
  "dashboard.sourceIndexers": "indexadores",
  "dashboard.pluginUpdateCount": "{{count}} actualizaciones de complementos",
  "dashboard.pluginUpdateCountOne": "1 actualización de complemento",
  "dashboard.pluginBreaking": "Incompatible",
  "dashboard.pluginUpdateAll": "Actualizar todo",
  "dashboard.pluginManage": "Gestionar",
  "dashboard.statLibrary": "Biblioteca",
  "dashboard.statWindow": "24 h",
  "dashboard.metricMovies": "películas",
  "dashboard.metricSeries": "series",
  "dashboard.metricAnime": "anime",
  "dashboard.metricQueued": "en cola",
  "dashboard.metricUpgrades": "mejoras",
  "dashboard.metricImported": "importados",
  "dashboard.metricFailed": "fallidos",
  "dashboard.deltaHint": "Cambio respecto a las 24 horas anteriores",
  "dashboard.manualImports": "Importaciones manuales",
  "dashboard.recentlyImported": "Importado recientemente",
  "dashboard.storage": "Almacenamiento",
  "dashboard.activeQueue": "Cola activa",
  "dashboard.viewAll": "Todo",
  "dashboard.approveRequest": "Aprobar {{name}}",
  "dashboard.dismissRequest": "Descartar {{name}}",
  "dashboard.upgradeBadge": "Mejora",
  "dashboard.newImportBadge": "Nueva importación",
  "dashboard.emptyRequests": "No hay solicitudes pendientes.",
  "dashboard.emptyImports": "Ninguna importación requiere atención.",
  "dashboard.emptyImported": "Todavía no se ha importado nada.",
  "dashboard.emptyIndexers": "No hay indexadores configurados.",
  "dashboard.emptyClients": "No hay clientes de descarga configurados.",
  "dashboard.emptyStorage": "No hay carpetas raíz configuradas.",
  "dashboard.emptyQueue": "No hay descargas en curso.",
  "dashboard.columnIndexer": "Indexador",
  "dashboard.columnSearch": "Búsquedas",
  "dashboard.columnGrab": "Capturar",
  "dashboard.columnFail": "Fallos",
  "dashboard.columnQuota": "Cuota",
  "dashboard.columnStatus": "Estado",
  "dashboard.columnClient": "Cliente",
  "dashboard.columnActive": "Activos",
  "dashboard.columnQueue": "Cola",
  "dashboard.healthCount": "{{healthy}}/{{total}} correctos",
  "dashboard.erroringCount": "{{count}} con errores",
  "dashboard.erroringCountOne": "1 con errores",
  "dashboard.downCount": "{{count}} caídos",
  "dashboard.downCountOne": "1 caído",
  "dashboard.unmetered": "Sin cuota",
  "dashboard.statusOk": "OK",
  "dashboard.statusError": "Error",
  "dashboard.rootCount": "{{count}} raíces",
  "dashboard.rootCountOne": "1 raíz",
  "dashboard.storageFree": "{{size}} libres",
  "dashboard.storageCaveatDockerDesktop":
    "Docker Desktop informa del disco principal del Mac para esta carpeta. El espacio libre real puede ser distinto.",
  "dashboard.storageUnavailable": "Uso no disponible",
  "dashboard.storageUsage": "{{used}}/{{total}} TiB",
  "dashboard.storageLibrarySize": "{{size}} en esta biblioteca",
  "dashboard.storageRootSize": "{{size}} aquí",
  "dashboard.storageRingHint":
    "Esta carpeta ocupa el {{folder}} % del disco. El disco está lleno al {{disk}} %.",
  "dashboard.tagLow": "BAJO",
  "dashboard.tagCrit": "CRÍT",
  "dashboard.queueCount": "{{count}} activos",
  "dashboard.queueCountOne": "1 activo",
  "dashboard.columnType": "Tipo",
  "dashboard.requestedBy": "Solicitado por {{names}}",
  "dashboard.panel.stats": "De un vistazo",
  "dashboard.panel.statsDescription":
    "Tamaño de la biblioteca y capturas e importaciones de las últimas 24 horas.",
  "dashboard.panel.requestsDescription":
    "Solicitudes pendientes de aprobación, las más antiguas primero.",
  "dashboard.panel.manualImportsDescription":
    "Descargas que no se pudieron importar por sí solas.",
  "dashboard.panel.recentlyImportedDescription":
    "Los últimos títulos y episodios añadidos a la biblioteca.",
  "dashboard.panel.indexersDescription":
    "Estado de los indexadores, búsquedas, capturas y cuota de API.",
  "dashboard.panel.downloadClientsDescription":
    "Estado de los clientes de descarga y actividad en directo.",
  "dashboard.panel.storageDescription": "Espacio usado en cada carpeta raíz.",
  "dashboard.panel.activeQueueDescription":
    "Lo que se está descargando ahora y cuánto falta.",
  "dashboard.recycleBin": "Pendiente de eliminación",
  "dashboard.panel.recycleBinDescription":
    "Archivos de la papelera de reciclaje que se eliminarán definitivamente en las próximas 72 horas, incluidos los vencidos.",
  "dashboard.recycleBinEmpty":
    "No hay elementos de la papelera de reciclaje pendientes de eliminación en las próximas 72 horas.",
  "dashboard.recycleBinWindow": "Próximas 72 horas",
  "dashboard.recycleBinDueNow": "Vence ahora",
  "dashboard.recycleBinDueIn": "En {{hours}} h",
  "dashboard.lifecycleUpcoming": "Próximas acciones del ciclo de vida",
  "dashboard.panel.lifecycleUpcomingDescription":
    "Acciones que las reglas del ciclo de vida activadas están a punto de realizar, las más próximas primero. Añádelo más de una vez para seguir acciones distintas.",
  "dashboard.lifecycleUpcomingEmpty":
    "Ninguna regla del ciclo de vida activada tiene una acción próxima.",
  "dashboard.lifecycleUpcomingEmptyFiltered":
    "Ninguna regla del ciclo de vida activada tiene próxima una de estas acciones.",
  "dashboard.lifecycleUpcomingOff":
    "Las reglas del ciclo de vida están desactivadas en esta instancia, así que no hay acciones próximas.",
  "dashboard.lifecycleUpcomingPaused": "Acciones en pausa",
  "dashboard.lifecycleUpcomingSettingsDescription":
    "Elige qué acciones sigue este panel y cómo se llama.",
  "dashboard.lifecycleUpcomingName": "Nombre del panel",
  "dashboard.lifecycleUpcomingAllActions": "Todas las acciones",
  "dashboard.layout.edit": "Editar panel de control",
  "dashboard.layout.editing": "Editando el panel de control",
  "dashboard.layout.editHint":
    "Arrastra los paneles para moverlos y arrastra un borde o una esquina para cambiar su tamaño.",
  "dashboard.layout.editHintStacked": "Arrastra los paneles para reordenarlos.",
  "dashboard.layout.panels": "Paneles",
  "dashboard.layout.reset": "Restablecer al predeterminado",
  "dashboard.layout.resetConfirmTitle": "¿Restablecer el panel de control?",
  "dashboard.layout.resetConfirmDescription":
    "Todos los tamaños de pantalla vuelven a la disposición predeterminada. Se elimina tu disposición guardada.",
  "dashboard.layout.unsavedTitle": "Cambios del panel de control sin guardar",
  "dashboard.layout.unsavedDescription":
    "Has reorganizado el panel de control sin guardar. ¿Salir y descartar esos cambios?",
  "dashboard.layout.trayTitle": "Paneles del panel de control",
  "dashboard.layout.trayDescription":
    "Arrastra un panel al panel de control o añádelo al final.",
  "dashboard.layout.placed": "En el panel de control",
  "dashboard.layout.addPanel": "Añadir {{name}}",
  "dashboard.layout.dragPanel": "Arrastra {{name}} al panel de control",
  "dashboard.layout.movePanel": "Mover {{name}}",
  "dashboard.layout.removePanel": "Quitar {{name}}",
  "dashboard.layout.configurePanel": "Configurar {{name}}",
  "dashboard.layout.applyPanelSettings": "Aplicar",
  "dashboard.layout.empty":
    "No hay paneles en el panel de control. Abre Paneles para añadir algunos.",
  "dashboard.layout.saved": "Disposición del panel de control guardada.",
  "dashboard.layout.saveFailed":
    "No se pudo guardar la disposición del panel de control.",
  "dashboard.layout.resetDone":
    "Panel de control restablecido a la disposición predeterminada.",
  "dashboard.layout.resetFailed":
    "No se pudo restablecer la disposición del panel de control.",
  "dashboard.layout.refusal.columnsOutOfRange":
    "Esta disposición usa un número de columnas que el servidor no acepta.",
  "dashboard.layout.refusal.tooManyPanels":
    "Esta disposición tiene más paneles de los que permite el servidor.",
  "dashboard.layout.refusal.panelIdInvalid":
    "Esta disposición nombra un panel que el servidor no reconoce.",
  "dashboard.layout.refusal.panelIdDuplicate":
    "Esta disposición coloca el mismo panel dos veces.",
  "dashboard.layout.refusal.outsideGrid":
    "Un panel de esta disposición está fuera de la cuadrícula.",
  "dashboard.layout.refusal.sizeInvalid":
    "Un panel de esta disposición no tiene ancho ni alto.",
  "dashboard.layout.refusal.panelSettingsInvalid":
    "Un panel de esta disposición tiene ajustes que el servidor no puede guardar.",
  "discovery.failedToLoad": "No se pudo cargar Descubrir",
  "discovery.featured": "Destacados",
  "discovery.add": "Añadir",
  "discovery.request": "Solicitar",
  "discovery.requested": "Solicitado",
  "discovery.openFilters": "Abrir filtros",
  "discovery.closeFilters": "Cerrar filtros",
  "discovery.filters": "Filtros",
  "discovery.contentType": "Tipo de contenido",
  "discovery.type.movies": "Películas",
  "discovery.type.series": "Series",
  "discovery.type.anime": "Anime",
  "discovery.genres": "Géneros",
  "discovery.selectGenres": "Selecciona géneros...",
  "discovery.tags": "Etiquetas",
  "discovery.selectTags": "Selecciona etiquetas...",
  "discovery.emptyTitle": "Aún no hay elementos para descubrir",
  "discovery.emptyDescription":
    "Los feeds de descubrimiento aparecerán aquí cuando la sincronización tenga datos.",
  "discovery.clearAll": "Borrar todo",
  "discovery.releaseYear": "Año de estreno",
  "discovery.studio": "Estudio",
  "discovery.section.newOnStreaming": "Nuevo en streaming",
  "discovery.section.newOnPhysical": "Nuevo en Blu-ray",
  "discovery.section.allTimeFavorites": "Favoritos de siempre",
  "discovery.section.rightNow": "Ahora mismo",
  "discovery.section.fromYourTaste": "Según tus gustos",
  "settings.profile": "Perfil",
  "settings.general": "General",
  "settings.backups": "Copias de seguridad",
  "settings.enableFormLogin": "Activar el inicio de sesión",
  "settings.securityLoginSettings": "Ajustes de inicio de sesión",
  "settings.securityPasswordMinLength": "Longitud mínima de la contraseña",
  "settings.securitySessionDuration": "Inicio de sesión válido durante",
  "settings.securitySessionDurationInvalid":
    "La duración de la sesión debe ser un número entero de 1 a 365 días.",
  "settings.securityPasswordMinLengthInvalid":
    "La longitud mínima de la contraseña debe ser de al menos {{min}}.",
  "settings.openMediaServers": "Abrir Servidores multimedia",
  "settings.securitySkipLocalIps": "Omitir para IP locales",
  "settings.securitySkipLocalIpsHelp":
    "Si está activado, quienes llamen desde 10.0.0.0/8, 172.16.0.0/12 o 192.168.0.0/16 pueden acceder a Scryer sin iniciar sesión.",
  "settings.securityMcpEnabled": "Permitir el servidor MCP",
  "settings.securityMcpEnabledHelp":
    "Permite que los agentes de programación usen las habilidades de Scryer por MCP en /mcp con una clave de API. Si está desactivado, se rechaza toda solicitud MCP; las claves de API siguen funcionando con la API GraphQL.",
  "settings.securityMcpEnvOverride":
    "SCRYER_MCP_ENABLED está establecida y decide si el servidor MCP responde. La opción guardada se aplica cuando se quita la variable.",
  "settings.securityLocalTrust": "Confianza en la red local",
  "settings.securityLocalTrustHelp":
    "Modo de administrador abierto y Omitir para IP locales confían en una solicitud por la dirección de la que procede. Estos ajustes restringen esa confianza.",
  "settings.securityLocalTrustProxyWarning":
    "No es seguro detrás de un proxy inverso que no reenvía las direcciones de los clientes. Entonces todas las solicitudes llegan desde la dirección local del proxy y se saltan el inicio de sesión.",
  "settings.securityAuthlessProxyWarning":
    "Sin inicio de sesión, Scryer admite a cualquier llamante desde una dirección local. Detrás de un proxy inverso que no reenvía las direcciones de los clientes, todos los visitantes llegan desde la dirección local del proxy y obtienen acceso completo.",
  "settings.securityRestrictLocalTrustToProxies":
    "Confiar en direcciones reenviadas solo desde proxies de confianza",
  "settings.securityRestrictLocalTrustToProxiesHelp":
    "Si está activado, un proxy de confianza de la lista solo cuenta como local cuando reenvía una dirección de cliente local, y no se confía en los encabezados de reenvío de ningún otro llamante. Los llamantes locales que se conectan directamente siguen contando como locales. Necesita al menos un proxy de confianza.",
  "settings.securityLocalTrustAllowedHosts": "Nombres de host permitidos",
  "settings.securityLocalTrustAllowedHostsHelp":
    "Las solicitudes en las que se confía por su dirección deben nombrar una dirección IP, localhost, el host de la URL pública o uno de estos nombres de host. Esto bloquea el DNS rebinding. Un nombre por línea; déjalo vacío para desactivar la comprobación.",
  "settings.securityMfaConfigStepUp":
    "Exigir verificación MFA adicional para los cambios de configuración",
  "settings.securityMfaConfigStepUpHelp":
    "Si está activado, los cambios de configuración del sistema y de los tipos requieren una verificación MFA reciente.",
  "settings.securityMfaPasswordLogin":
    "Exigir MFA para el inicio de sesión con contraseña",
  "settings.securityMfaPasswordLoginHelp":
    "Si está activado, el inicio de sesión con nombre de usuario y contraseña de Scryer requiere un código de un solo uso. Las llaves de acceso no cambian.",
  "settings.securityTotpJellyfinLogin":
    "Exigir MFA para el inicio de sesión con Jellyfin",
  "settings.securityTotpJellyfinLoginHelp":
    "Si está activado, el inicio de sesión con contraseña transferida a Jellyfin requiere la llave de acceso o el factor de autenticador de Scryer registrados por el usuario.",
  "settings.securitySavedPreference": "Preferencia guardada",
  "settings.securityEffectiveMode": "Modo de ejecución efectivo",
  "settings.securityOverrideTitle": "Anulación de despliegue activa",
  "settings.securityOverrideDescription":
    "La configuración del entorno está anulando la preferencia guardada. Cambia la configuración del despliegue y reinicia Scryer para usar otro modo de ejecución.",
  "settings.securityOverrideReason": "Origen de la anulación: {{override}}",
  "settings.securityModeEnabled": "Inicio de sesión con formulario activado",
  "settings.securityModeDisabled": "Modo de administración abierto",
  "settings.securityConfirmTitle":
    "¿Activar el inicio de sesión con formulario?",
  "settings.securityConfirmDescription":
    "Introduce tu contraseña antes de que Scryer empiece a exigir el inicio de sesión.",
  "settings.securityConfirmPassword": "Contraseña",
  "settings.securityConfirmAction": "Activar",
  "settings.securitySetAdminPasswordTitle":
    "Establecer la contraseña del administrador",
  "settings.securitySetAdminPasswordDescription":
    "Tu cuenta aún no tiene contraseña. Elige una ahora y Scryer activará el inicio de sesión con ella.",
  "settings.securitySetAdminPasswordAction": "Establecer contraseña y activar",
  "settings.securitySetAdminPasswordMinLength":
    "Al menos {{count}} caracteres.",
  "settings.securityPasswordTooShort":
    "La contraseña debe tener al menos {{count}} caracteres.",
  "settings.securityDisableConfirmTitle":
    "¿Desactivar el inicio de sesión con formulario?",
  "settings.securityDisableConfirmDescription":
    "Scryer volverá al modo de administración abierto después de recargar.",
  "settings.securityDisableConfirmAction": "Desactivar",
  "settings.securityCredentialsInvalid": "Contraseña no válida.",
  "settings.securityCredentialsInsufficient":
    "Esa cuenta no puede gestionar los ajustes.",
  "settings.mfaStepUpTitle": "Verifícate para abrir los ajustes",
  "settings.securityAccessControl": "Control de acceso",
  "profile.apiKeyMfaTitle": "Verifícate para crear una clave de API",
  "profile.apiKeyMfaDescription":
    "Introduce un código del autenticador o de recuperación para seguir creando tu clave de API.",
  "profile.apiKeyMfaCode": "Código del autenticador o de recuperación",
  "settings.mfaStepUpDescription":
    "Introduce un código del autenticador antes de ver o cambiar los ajustes de configuración.",
  "settings.mfaStepUpSubmit": "Continuar",
  "settings.mfaStepUpVerifying": "Verificando...",
  "settings.mfaStepUpVerified": "Acceso a los ajustes verificado.",
  "settings.mfaStepUpFailed":
    "No se pudo verificar ese código. Inténtalo de nuevo.",
  "settings.mfaStepUpRequiredAgain":
    "La verificación de los ajustes caducó. Introduce un nuevo código del autenticador para continuar.",
  "settings.mfaStepUpPolicyLoadFailed":
    "No se pudo cargar el estado de verificación de los ajustes",
  "settings.mfaStepUpPolicyLoadFailedDescription":
    "Reintenta antes de ver o cambiar los ajustes de configuración.",
  "settings.mfaStepUpPolicyRetry": "Reintentar",
  "settings.securityEnabledSuccess":
    "Inicio de sesión con formulario activado.",
  "settings.securityDisabledSuccess":
    "Inicio de sesión con formulario desactivado. Recargando en modo de administración abierto…",
  "settings.securityPreferenceSaved": "Preferencia de seguridad guardada.",
  "settings.securityLoadFailed":
    "No se pudieron cargar los ajustes de seguridad.",
  "settings.securitySaveFailed":
    "No se pudieron guardar los ajustes de seguridad.",
  "settings.externalAuthLoginEnabled": "Inicio de sesión activado",
  "settings.mediaServerLoginRequiresFormLogin":
    "Activa el inicio de sesión con formulario antes de activar el inicio de sesión con el servidor multimedia.",
  "settings.openSecuritySettings": "Abrir ajustes de seguridad",
  "settings.externalAuthLinkingEnabled": "Vinculación activada",
  "settings.externalAccountInvites": "Invitaciones de cuentas externas",
  "settings.externalAccountInviteRequired":
    "Elige un usuario y una cuenta del servidor multimedia.",
  "settings.externalAccountInviteCreated":
    "Invitación de cuenta externa creada.",
  "settings.externalAccountInviteFailed":
    "No se pudo crear la invitación de cuenta externa.",
  "settings.mediaServerUser": "Usuario del servidor multimedia",
  "settings.mediaServerUserSearchPlaceholder":
    "Buscar usuarios del servidor multimedia",
  "settings.mediaServerUserSearchFailed":
    "La búsqueda de usuarios del servidor multimedia falló.",
  "settings.mediaServerUserPickerEmpty":
    "No se encontraron usuarios del servidor multimedia.",
  "settings.mediaServerUserPickerServerEmpty":
    "No se encontraron usuarios en este servidor.",
  "settings.previousExternalAccountInvites": "Invitaciones anteriores",
  "settings.noExternalAccountInvites":
    "Aún no hay invitaciones de cuentas externas.",
  "settings.externalAccountInviteStatusDisabled": "Desactivada",
  "settings.externalAccountInviteStatusLoggedIn": "Sesión iniciada",
  "settings.externalAccountInviteStatusPending": "Pendiente",
  "settings.externalAccountInviteStatusActive": "Activa",
  "settings.externalAccountInviteProviderUser": "Usuario del proveedor",
  "settings.externalAccountInviteCreatedAt": "Creada",
  "settings.externalAccountInviteLastLogin": "Último inicio de sesión",
  "settings.provider": "Proveedor",
  "settings.createInvite": "Crear invitación",
  "settings.users": "Usuarios",
  "settings.indexers": "Indexadores",
  "settings.indexerSearch": "Búsqueda en indexadores",
  "settings.indexerClients": "Gestión de clientes",
  "indexerClients.endpoints": "Endpoints",
  "indexerClients.existing": "Clientes de indexador",
  "indexerClients.none": "Aún no hay clientes de indexador.",
  "indexerClients.key": "Clave",
  "indexerClients.protocol.newznab": "Newznab",
  "indexerClients.protocol.torznab": "Torznab",
  "indexerClients.rotateConfirmTitle": "¿Rotar la clave de {{name}}?",
  "indexerClients.revokeConfirmTitle": "¿Revocar la clave de {{name}}?",
  "indexerClients.mfaTitle": "Verifica para cambiar los clientes de indexador",
  "indexerClients.mfaDescription":
    "Introduce un código del autenticador o de recuperación para seguir cambiando los clientes de indexador.",
  "indexerClients.secretOnce":
    "Guarda esta clave ahora. No se volverá a mostrar.",
  "indexerClients.apiKey": "Clave de API",
  "indexerClients.keyActive": "Clave activa",
  "indexerClients.keyRevoked": "Clave revocada",
  "indexerClients.lastUsed": "Último uso",
  "indexerClients.never": "Nunca",
  "indexerClients.outcome.caps": "Respuesta de capacidades preparada",
  "indexerClients.outcome.search": "Respuesta de búsqueda preparada",
  "indexerClients.outcome.partial": "Respuesta de búsqueda parcial preparada",
  "indexerClients.outcome.artifact": "Descarga obtenida",
  "indexerClients.outcome.refused": "Solicitud rechazada",
  "indexerClients.outcome.unavailable": "Solicitud no disponible temporalmente",
  "indexerClients.outcome.failed": "La solicitud falló",
  "indexerClients.outcome.unknown": "Resultado no disponible",
  "indexerClients.edit": "Editar cliente",
  "indexerClients.rotate": "Rotar clave",
  "indexerClients.revoke": "Revocar clave",
  "indexerClients.create": "Crear cliente",
  "indexerClients.name": "Nombre del cliente",
  "indexerClients.protocols": "Protocolos permitidos",
  "indexerClients.grants": "Indexadores concedidos",
  "indexerClients.allCategories":
    "Permitir todas las categorías en este indexador",
  "indexerClients.grantAll": "Conceder todos los indexadores",
  "indexerClients.grantIndexer": "Indexador",
  "indexerClients.granted": "Concedido",
  "indexerClients.grantAllCategories": "Todas las categorías",
  "indexerClients.enableRequiresKey":
    "Rota la clave antes de activar este cliente.",
  "indexerClients.error.enableRequiresKey":
    "La clave de este cliente se revocó. Rota la clave antes de activarlo.",
  "indexerClients.categories": "Categorías permitidas",
  "indexerClients.noCategories":
    "No hay categorías seleccionadas: este indexador no devolverá resultados al cliente.",
  "indexerClients.save": "Guardar cliente",
  "indexerClients.keyChangeWarning":
    "La clave actual y sus enlaces de obtención dejarán de funcionar de inmediato. Actualiza la herramienta con una clave nueva para recuperar el acceso.",
  "indexerClients.error.session":
    "Inicia sesión con tu cuenta para gestionar los clientes de indexador. Omitir el inicio de sesión para IP locales no cubre las claves de cliente.",
  "indexerClients.error.permissions":
    "Se necesitan todos los permisos de la aplicación para gestionar los clientes de indexador.",
  "indexerClients.error.key":
    "La clave del cliente no es válida, está revocada o está desactivada.",
  "indexerClients.error.unavailable":
    "La gestión de clientes de indexador no está disponible.",
  "indexerClients.error.missing":
    "Este cliente ya no existe. Actualiza la lista de clientes.",
  "indexerClients.error.changed":
    "Este cliente cambió. Actualiza la lista de clientes y vuelve a abrirlo antes de guardar.",
  "indexerClients.error.name":
    "Introduce un nombre de cliente de 1 a 120 bytes sin caracteres de control.",
  "indexerClients.error.grant":
    "Selecciona indexadores individuales existentes una sola vez cada uno, con restricciones de categoría válidas.",
  "indexerClients.error.revision":
    "Se agotó la capacidad de revisiones de este cliente.",
  "settings.pluginBeta": "Beta",
  "settings.pluginDeprecated": "Obsoleto",
  "settings.pluginBlocked": "Bloqueado",
  "settings.pluginBlockedNotRunning": "No se ejecuta",
  "settings.pluginSource": "Origen",
  "settings.pluginDocs": "Documentación",
  "settings.pluginInstallManually": "Instalar manualmente",
  "settings.pluginManualUploadTitle": "Subida de archivo local",
  "settings.pluginManualUploadHelp":
    "Sube una compilación local de un plugin para iterar rápido. Scryer acepta archivos .wasm sin procesar y paquetes .wasm.zst.",
  "settings.pluginManualUploadSelect": "Elegir archivo de plugin",
  "settings.pluginManualUploadInstall": "Revisar e instalar el archivo",
  "settings.pluginManualUploadNoFile":
    "No hay ningún archivo de plugin seleccionado.",
  "settings.pluginManualUploadFormats": "Formatos aceptados: .wasm y .wasm.zst",
  "settings.pluginManualFileUnsupported":
    "La subida manual de plugins debe ser un archivo .wasm o .wasm.zst.",
  "settings.pluginManualUploadConfirmTitle":
    "¿Instalar el archivo de plugin local?",
  "settings.pluginManualUploadConfirmDescription":
    "Vas a ejecutar código de plugin local sin verificar dentro de Scryer. Instala solo archivos que hayas compilado tú o en los que confíes expresamente.",
  "settings.pluginManualUploadConfirmCheckbox":
    "Entiendo que este plugin ejecutará código personalizado con los permisos que declara su manifiesto.",
  "settings.pluginManualUploadConfirmAction": "Instalar plugin local",
  "settings.pluginManualRepoTitle": "Instalación desde repositorio de GitHub",
  "settings.pluginManualRepoHelp":
    "Instala un plugin sin verificar directamente desde un repositorio de plugins de GitHub que publique el formato de catálogo de plugins de Scryer.",
  "settings.pluginManualRepoUrl": "Repositorio de plugins de GitHub",
  "settings.pluginInspectManual": "Inspeccionar repositorio",
  "settings.proxies": "Proxies",
  "settings.proxyUsername": "Usuario",
  "settings.proxyPassword": "Contraseña",
  "settings.proxyCredentialsStored": "Credenciales configuradas",
  "settings.proxyCredentialUnchanged": "Sin cambios",
  "settings.proxyClearCredentials": "Borrar las credenciales guardadas",
  "settings.proxyCredentialsHelp":
    "Las credenciales se guardan cifradas y no vuelven a mostrarse. Deja ambos campos vacíos si el proxy no necesita ninguna.",
  "settings.proxyCredentialsStoredHelp":
    "Este proxy tiene credenciales guardadas. Deja los campos vacíos para conservarlas o escribe valores nuevos para reemplazarlas.",
  "settings.proxyRemoteDns": "Resolver DNS en el proxy",
  "settings.proxyRemoteDnsHelp":
    "Resolver el DNS en el proxy es el comportamiento socks5h: el proxy resuelve los nombres de destino en lugar de esta máquina.",
  "settings.proxiesHelp":
    "Los proxies transportan el tráfico de los indexadores y clientes de descarga a los que se asignan. Un solver responde a los desafíos del navegador, un proxy estándar es un salto HTTP o SOCKS, y un túnel establece su propio transporte.",
  "settings.proxyFamilySolver": "Solver",
  "settings.proxyFamilyStandard": "Estándar",
  "settings.proxyFamilyTunnel": "Túnel",
  "settings.proxyFamilyOther": "Otros",
  "settings.proxyHealth": "Estado",
  "settings.proxyLastError": "Último error",
  "settings.proxyHealthHealthy": "Correcto",
  "settings.proxyHealthUnhealthy": "Con fallos",
  "settings.proxyEmpty": "No hay proxies configurados.",
  "settings.proxyTest": "Probar",
  "settings.proxyTestTitle": "Probar {{name}}",
  "settings.proxyTestUrl": "URL de prueba",
  "settings.proxyTestDescription":
    "Obtén esta URL a través del proxy guardado y muestra la IP pública que informa el endpoint.",
  "settings.proxyTestSolverDescription":
    "Pide al solucionador que obtenga esta URL y muestre su IP de salida. Esto comprueba la obtención, pero no verifica la resolución de desafíos ni la ruta que usa el resto del tráfico de Scryer.",
  "settings.proxyTestRunning": "Probando la conexión de salida…",
  "settings.proxyTestExitIp": "IP de salida del proxy",
  "settings.proxyTestSolverIp": "IP de salida del solucionador",
  "settings.proxyTestNoIp": "La respuesta no contenía una IP reconocible.",
  "settings.proxyTimeout": "Tiempo de espera",
  "settings.proxyCreateNew": "Conectar proxy",
  "settings.proxyCreate": "Crear proxy",
  "settings.proxyUpdate": "Actualizar proxy",
  "settings.proxyDeleteConfirmDescription": "¿Eliminar el proxy {{name}}?",
  "settings.proxyValidation": "El nombre y la URL base son obligatorios.",
  "settings.proxyEndpoint": "Punto de conexión",
  "settings.proxyEndpointHelp":
    "ssh://host:puerto. Si se omite, se usa el puerto 22.",
  "settings.proxyAssignment": "Proxy",
  "settings.proxyDirect": "Directo (sin proxy)",
  "settings.proxyMissing": "Proxy no encontrado",
  "settings.proxyMissingHelp": "No se encontró el proxy asignado.",
  "settings.proxyDisabledHelp": "El proxy asignado está desactivado.",
  "settings.proxyDisabledSuffix": "(desactivado)",
  "settings.proxyClearPassword": "Borrar la contraseña guardada",
  "settings.proxyTunnelAuthHelp":
    "SSH requiere un nombre de usuario y una clave privada Ed25519. No se admite la autenticación con contraseña.",
  "settings.proxyPrivateKey": "Clave privada",
  "settings.proxyPrivateKeyHelp":
    "solo se admiten claves privadas Ed25519; genere una con `ssh-keygen -t ed25519` y pegue aquí la clave privada de OpenSSH",
  "settings.proxyPrivateKeyStored": "Clave privada definida",
  "settings.proxyPrivateKeyUnchanged":
    "Hay una clave privada guardada. Pegue otra para reemplazarla.",
  "settings.proxyClearPrivateKey": "Borrar la clave privada guardada",
  "settings.proxyPrivateKeyPassphrase": "Frase de contraseña de la clave",
  "settings.proxyPrivateKeyPassphraseHelp":
    "Solo hace falta si la clave privada está protegida con una frase de contraseña.",
  "settings.proxyHostKey": "Clave del servidor",
  "settings.proxyHostKeyPinnedAt": "Fijada el {{time}}.",
  "settings.proxyHostKeyUnpinned":
    "Aún no está fijada. La primera conexión correcta fija la clave del servidor.",
  "settings.proxyHostKeyReset": "Restablecer la clave del servidor",
  "settings.proxyHostKeyResetDescription":
    "Olvida la clave fijada. La próxima conexión confiará en la que ofrezca el servidor y la fijará, así que hágalo solo si sabe que la clave del servidor cambió de verdad.",
  "settings.proxyValidationTunnelUsername":
    "Un túnel necesita un nombre de usuario.",
  "settings.proxyValidationTunnelAuth":
    "Un túnel SSH requiere una clave privada Ed25519.",
  "settings.downloadClientProxyHelp":
    "Puede asignarse cualquier tipo de proxy. Un solver de desafíos no tiene efecto en un cliente nativo, cuyas solicitudes no las hace un plugin.",
  "status.proxyCreated": "Proxy creado.",
  "status.proxyUpdated": "Proxy actualizado.",
  "status.proxyDeleted": "Proxy {{name}} eliminado.",
  "status.proxyTestPassed": "La prueba del proxy se superó.",
  "status.proxyTestFailed": "La prueba del proxy falló.",
  "status.editingProxy": "Editando el proxy {{name}}.",
  "status.proxyHostKeyReset":
    "Clave del servidor restablecida para {{name}}. La próxima conexión la fijará de nuevo.",
  "settings.proxyEndpointHelpWireguard":
    "wireguard://host:puerto. Se usa el puerto 51820 si lo omite.",
  "settings.proxyPrivateKeyHelpWireguard":
    "Las claves de WireGuard son 32 bytes en base64, tal como las imprime `wg genkey` (44 caracteres terminados en `=`)",
  "settings.proxyPeerPublicKey": "Clave pública del par",
  "settings.proxyPeerPublicKeyHelp":
    "La línea `PublicKey` de la sección `[Peer]` del servidor. Una clave pública es pública, así que se muestra completa.",
  "settings.proxyPresharedKey": "Clave precompartida",
  "settings.proxyPresharedKeyHelp":
    "Opcional. La línea `PresharedKey`, si el servidor usa una.",
  "settings.proxyPresharedKeyStored": "Clave precompartida definida",
  "settings.proxyPresharedKeyUnchanged":
    "Hay una clave precompartida almacenada. Pegue una nueva para reemplazarla.",
  "settings.proxyClearPresharedKey": "Borrar la clave precompartida almacenada",
  "settings.proxyTunnelAddresses": "Direcciones",
  "settings.proxyTunnelAddressesHelp":
    "La línea `Address` de la sección `[Interface]`, por ejemplo 10.6.0.2/32. Una por línea o separadas por comas.",
  "settings.proxyTunnelDnsServers": "Servidores DNS",
  "settings.proxyTunnelDnsServersHelp":
    "Resolutores opcionales accesibles por el túnel, uno por línea o separados por comas. Sin ellos, los destinos deben indicarse por IP.",
  "settings.proxyTunnelMtu": "MTU",
  "settings.proxyTunnelMtuHelp":
    "Opcional, entre {{min}} y {{max}}. Déjelo vacío para el valor predeterminado de {{default}}.",
  "settings.proxyTunnelKeepalive": "Keepalive",
  "settings.proxyTunnelKeepaliveHelp":
    "Opcional, en segundos. Déjelo vacío para el valor predeterminado de {{default}}, o ponga 0 para desactivar el keepalive.",
  "settings.proxyTunnelPublicKey": "Clave pública de este túnel",
  "settings.proxyTunnelPublicKeyHelp":
    "Pegue esto en la sección `[Peer]` del servidor como su línea `PublicKey`.",
  "settings.proxyTunnelPublicKeyPending":
    "Se guardará cuando se almacene la clave privada.",
  "settings.proxyTunnelPublicKeyCopy": "Copiar",
  "settings.proxyImportConfig": "Importar una configuración de WireGuard",
  "settings.proxyImportConfigHelp":
    "Pega la configuración completa que te dio tu proveedor de VPN, o elige el archivo .conf, y los campos de abajo se rellenarán con ella. Cada campo también acepta una sola línea pegada.",
  "settings.proxyImportConfigApply": "Rellenar el formulario",
  "settings.proxyImportConfigFile": "Elegir un archivo",
  "status.proxyImportConfigFilled":
    "Formulario rellenado desde la configuración de WireGuard.",
  "status.proxyImportConfigUnreadable":
    "Esto no parece una configuración de WireGuard.",
  "status.proxyImportConfigFirstPeer":
    "Tiene {{count}} pares; solo se importó el primero.",
  "status.proxyImportConfigIgnored":
    "Se ignoró {{keys}}, que un proxy de túnel no utiliza.",
  "settings.proxyValidationWireguardPrivateKey":
    "WireGuard necesita una clave privada.",
  "settings.proxyValidationWireguardPeerPublicKey":
    "WireGuard necesita la clave pública del par.",
  "settings.proxyValidationWireguardAddresses":
    "WireGuard necesita al menos una dirección de interfaz, por ejemplo 10.6.0.2/32.",
  "settings.proxyValidationWireguardKeyShape":
    "{{field}} no parece una clave de WireGuard: son 32 bytes en base64, tal como las imprime `wg genkey` (44 caracteres terminados en `=`).",
  "settings.proxyValidationWireguardMtu":
    "La MTU del túnel debe estar entre {{min}} y {{max}}.",
  "settings.proxyValidationWireguardKeepalive":
    "El keepalive es un número entero de segundos; 0 lo desactiva.",
  "status.proxyTunnelPublicKeyCopied": "Clave pública copiada.",
  "settings.qualityProfiles": "Perfiles de calidad",
  "settings.downloadClients": "Clientes de descarga",
  "settings.mediaServers": "Servidores multimedia",
  "settings.downloadClientRouting": "Enrutamiento de clientes de descarga",
  "settings.moviesSettings": "Ajustes de películas",
  "settings.seriesSettings": "Ajustes de series",
  "settings.animeSettings": "Ajustes de anime",
  "facetSettings.general": "General",
  "facetSettings.quality": "Calidad",
  "facetSettings.renaming": "Renombrado",
  "facetSettings.routing": "Enrutamiento",
  "facetSettings.scoringPersona": "Perfil de puntuación",
  "facetSettings.scoringPersonaOverrideLabel":
    "Anulación del perfil de puntuación",
  "facetSettings.scoringPersonaUseDefault": "Usar perfil predeterminado",
  "facetSettings.scoringBehavior": "Comportamiento de puntuación",
  "facetSettings.scoringBehaviorHint":
    "Cómo se puntúan los lanzamientos durante la búsqueda. Determinado por el perfil. Edita el perfil de calidad para un control más detallado.",
  "persona.trait.balanced.source":
    "Fuente: preferencias estándar (BluRay > WEB-DL > WeRip)",
  "persona.trait.balanced.audio": "Audio: ponderación de códec equilibrada",
  "persona.trait.balanced.x265": "x265: penalizado por debajo de 4K",
  "persona.trait.balanced.size":
    "Tamaño: los archivos demasiado grandes se penalizan",
  "persona.trait.balanced.remux": "Remux: no priorizado por defecto",
  "persona.trait.balanced.hdr": "HDR: Dolby Vision y HDR10 recompensados",
  "persona.trait.audiophile.source": "Fuente: BluRay fuertemente preferido",
  "persona.trait.audiophile.audio":
    "Audio: códecs sin pérdida altamente ponderados (TrueHD, DTS-X, FLAC)",
  "persona.trait.audiophile.x265":
    "x265: fuertemente penalizado por debajo de 4K",
  "persona.trait.audiophile.size": "Tamaño: archivos más grandes preferidos",
  "persona.trait.audiophile.remux": "Remux: bonificación muy alta",
  "persona.trait.audiophile.hdr": "HDR: Dolby Vision altamente recompensado",
  "persona.trait.efficient.source": "Fuente: WEB-DL y WEB-Rip preferidos",
  "persona.trait.efficient.audio":
    "Audio: códecs con pérdida aceptables (DDP preferido)",
  "persona.trait.efficient.x265":
    "x265: recompensado en todas las resoluciones",
  "persona.trait.efficient.size":
    "Tamaño: encodes compactos preferidos, los archivos demasiado grandes se penalizan mucho",
  "persona.trait.efficient.remux": "Remux: no priorizado",
  "persona.trait.efficient.hdr": "HDR: estándar",
  "persona.trait.compatible.source": "Fuente: WEB-DL preferido",
  "persona.trait.compatible.audio":
    "Audio: DDP y AAC priorizados para amplia compatibilidad",
  "persona.trait.compatible.x265": "x265: H.264 preferido sobre H.265",
  "persona.trait.compatible.size":
    "Tamaño: los archivos demasiado grandes se penalizan",
  "persona.trait.compatible.remux": "Remux: no priorizado",
  "persona.trait.compatible.hdr":
    "HDR: Dolby Vision penalizado (riesgo de compatibilidad)",
  "settings.moviesLibrarySettings": "Ajustes de medios de películas",
  "settings.seriesLibrarySettings": "Ajustes de medios de series",
  "libraryFilter.all": "Todas las bibliotecas",
  "libraryFilter.selectedCount": "{{count}} bibliotecas",
  "settings.librariesLabel": "Bibliotecas",
  "settings.libraryNameLabel": "Nombre de la biblioteca",
  "settings.libraryNamePlaceholder": "Infantil",
  "settings.libraryNewButton": "Nueva biblioteca",
  "settings.librarySaveAndScanButton": "Guardar y escanear",
  "settings.librarySaveOnlyButton": "Solo guardar",
  "settings.libraryDeleteButton": "Eliminar biblioteca",
  "settings.libraryDeleteConfirm":
    "¿Eliminar {{name}}? Los archivos multimedia del disco no se eliminarán.",
  "settings.libraryRemoveRootsTitle": "Quitar carpetas raíz",
  "settings.libraryRemoveRootsConfirm":
    "Quitar {{paths}} también quita del catálogo todos los títulos que contiene. Los archivos multimedia del disco no se eliminarán.",
  "settings.libraryRemoveRootsEntry": "{{path}} ({{count}} títulos)",
  "settings.libraryRemoveRootsEntry.one": "{{path}} ({{count}} título)",
  "settings.libraryRootsRemovedTitles":
    "Biblioteca guardada. Títulos quitados del catálogo: {{count}}.",
  "settings.libraryEmpty": "No hay bibliotecas disponibles.",
  "settings.libraryCreated": "Biblioteca creada.",
  "settings.librarySaved": "Biblioteca guardada.",
  "settings.libraryDeleted": "Biblioteca eliminada.",
  "settings.librarySaveFailed": "No se pudo guardar la biblioteca.",
  "settings.libraryDeleteFailed": "No se pudo eliminar la biblioteca.",
  "settings.libraryDeleteQueued":
    "Eliminando la biblioteca. Seguirá en la lista hasta que se quiten sus títulos.",
  "settings.libraryDeleteProgressClearing":
    "Limpiando registros de títulos: {{processed}} de {{total}}",
  "settings.libraryDeleteProgressDeleting":
    "Quitando títulos: {{processed}} de {{total}}",
  "settings.librarySettingsLoadFailed":
    "No se pudieron cargar los ajustes de la biblioteca.",
  "settings.libraryRequiredAudioLabel": "Audio requerido",
  "settings.libraryEffectiveAudio": "Efectivo: {{value}}",
  "settings.libraryEffectiveValue": "Efectivo: {{value}}",
  "settings.searchLanguages": "Idiomas de búsqueda de lanzamientos",
  "settings.searchLanguagesHelp":
    "Nombres de lanzamiento que también se buscan, en orden. Las búsquedas automáticas recurren a ellos; las búsquedas interactivas los prueban todos.",
  "settings.searchAliases": "Nombres de lanzamiento personalizados",
  "settings.searchAliasesHelp": "Separa los nombres con punto y coma",
  "settings.libraryMetadataLanguageLabel": "Idioma de los metadatos",
  "settings.libraryEffectiveMetadataLanguage": "Efectivo: {{value}}",
  "settings.librarySeasonFoldersLabel": "Carpetas de temporada",
  "settings.libraryEffectiveSeasonFolders": "Efectivo: {{value}}",
  "settings.libraryInheritGlobal": "Heredar el predeterminado global",
  "settings.useSeasonFoldersLabel": "Usar carpetas de temporada",
  "settings.useSeasonFoldersHelp":
    "Coloca los archivos de episodios en su carpeta de temporada o de especiales.",
  "settings.libraryQualityProfileLabel": "Perfil de calidad",
  "settings.libraryRequestQualityProfilesLabel": "Perfiles de solicitud",
  "settings.libraryRequestQualityProfilesHelp":
    "Déjalo vacío para que las solicitudes usen el perfil de calidad de la biblioteca.",
  "settings.libraryInheritFacet": "Heredar el predeterminado del catálogo",
  "settings.libraryCustomRouting":
    "Enrutamiento personalizado de la biblioteca",
  "settings.libraryEffectiveProfile": "Efectivo: {{value}}",
  "settings.libraryScoringPersonaLabel": "Perfil de puntuación",
  "settings.libraryEffectivePersona": "Efectivo: {{value}}",
  "settings.rootFoldersLabel": "Carpetas raíz",
  "settings.rootFoldersEmpty":
    "No hay carpetas raíz configuradas. Añade al menos una ruta.",
  "settings.rootFoldersHelp":
    "Las carpetas raíz son los directorios de nivel superior donde se almacenan los medios. La carpeta con estrella es la predeterminada para nuevos títulos.",
  "settings.rootFolderAdd": "Añadir carpeta raíz",
  "settings.rootFolderEdit": "Editar carpeta raíz",
  "settings.rootFolderConflict":
    "Esta carpeta raíz ya está en uso por {{libraries}}.",
  "settings.rootFolderSetDefault": "Establecer como predeterminada",
  "settings.rootFolderInvalid": "No válida",
  "settings.rootFolderInvalidTooltip":
    "Scryer no pudo explorar esta carpeta raíz desde el host.",
  "settings.rootFolderValidationUnavailable":
    "La validación de carpetas raíz no está disponible temporalmente. Las rutas guardadas no se han marcado como no válidas.",
  "settings.unsavedLibraryChangesTitle": "Cambios de biblioteca sin guardar",
  "settings.unsavedLibraryChangesConfirm":
    "¿Descartar los cambios de biblioteca sin guardar y salir de esta página?",
  "settings.libraryScanTitle": "Escaneo de biblioteca",
  "settings.libraryScanButton": "Escanear biblioteca",
  "settings.libraryScanRunning": "Escaneando biblioteca…",
  "settings.libraryScanSummary":
    "{{imported}} importados, {{skipped}} omitidos, {{unmatched}} sin coincidencias.",
  "settings.libraryScanFailed": "El escaneo de biblioteca falló.",
  "settings.libraryScanCancel": "Cancelar",
  "settings.libraryScanRunInBackground": "Ejecutar en segundo plano",
  "settings.libraryScanCancelFailed":
    "No se pudo cancelar el escaneo de la biblioteca.",
  "settings.libraryScanCanceledSummary":
    "Escaneo de la biblioteca cancelado. {{imported}} importado, {{skipped}} omitido, {{unmatched}} no coincidente.",
  "settings.libraryScanToastTitle": "Escaneo de biblioteca de {{facet}}",
  "settings.libraryScanDiscovering": "Descubriendo títulos…",
  "settings.libraryScanProgressPending": "Esperando el descubrimiento…",
  "settings.libraryScanProgressCalculatingTotal": "Calculando el total…",
  "settings.libraryScanProgressScannedCount": "{{count}} escaneados",
  "settings.libraryScanTitleMatch": "Coincidencia de títulos",
  "settings.libraryScanFilesScanned": "Análisis de medios",
  "settings.libraryScanNoTitleMatchNeeded":
    "No se necesita coincidencia de títulos",
  "settings.libraryScanNoFilesToScan": "No se necesita análisis de medios",
  "settings.libraryScanAlreadyRunning":
    "{{facet}} el análisis de la biblioteca ya se está ejecutando.",
  "settings.libraryScanProgressCount": "{{current}} / {{total}}",
  "settings.libraryScanScanningSubtitle":
    "Se encontraron {{count}} títulos · analizando multimedia…",
  "settings.libraryScanDoneSubtitle": "Escaneo completado · {{count}} títulos",
  "settings.libraryScanIssuesSubtitle":
    "Completado con problemas · {{count}} títulos",
  "settings.libraryScanFailedSubtitle": "El escaneo falló",
  "settings.libraryScanCanceledSubtitle": "Escaneo cancelado",
  "settings.libraryScanBadgeDone": "Hecho",
  "settings.libraryScanBadgeReview": "Revisar",
  "settings.libraryScanBadgeFailed": "Falló",
  "settings.libraryScanBadgeCanceled": "Cancelado",
  "settings.libraryScanViewTitles": "Ver {{count}} títulos",
  "settings.libraryScanReviewUnmatched": "Revisar {{count}} sin coincidencia",
  "jobs.title": "Tareas",
  "jobs.schedule": "Programación",
  "jobs.never": "Nunca",
  "jobs.runSummaryCompleted": "Completado",
  "jobs.runSummaryRunning": "En ejecución",
  "jobs.recentRuns": "Ejecuciones recientes",
  "jobs.loadingRecentRuns": "Cargando ejecuciones recientes...",
  "jobs.noRunsYet": "Aún no se han registrado ejecuciones.",
  "jobs.healthCheckIssues": "Problemas de comprobación de estado",
  "jobs.fullHashBackfillFailures": "Archivos que no se pudieron hashear",
  "jobs.fullHashBackfillFailuresMore": "…y {{count}} más sin listar",
  "jobs.nextRunPrefix": "Próxima ejecución: {{value}}",
  "jobs.nothingToDo": "Nada que hacer, comprobado {{value}}",
  "jobs.startedAt": "Iniciado {{value}}",
  "jobs.completedAt": "Completado {{value}}",
  "jobs.failedToTrigger": "No se pudo iniciar el trabajo",
  "jobs.column.name": "Nombre",
  "jobs.column.schedule": "Programación",
  "jobs.column.nextRun": "Próxima ejecución",
  "jobs.column.lastRun": "Última ejecución",
  "jobs.column.status": "Estado",
  "jobs.action.run": "Ejecutar",
  "jobs.scheduleReason.SCRIPTS_SCHEDULE_INVALID":
    "Esta programación ya no es válida, así que el script no se ejecutará con ella. Edita el script para elegir una programación nueva.",
  "jobs.scheduleReason.unknown":
    "Esta programación no se puede evaluar, así que el script no se ejecutará con ella.",
  "jobs.action.runNow": "Ejecutar ahora",
  "jobs.cancelSearchRequested":
    "Cancelación solicitada. El paso de búsqueda actual terminará antes de detener los restantes.",
  "jobs.cancelSearchNotRunning": "Esta búsqueda ya no está en curso.",
  "jobs.cancelSearchFailed": "No se pudo cancelar la búsqueda.",
  "jobs.action.runArtworkNow": "Ejecutar ahora (omitir la programación)",
  "jobs.status.idle": "Inactivo",
  "jobs.status.queued": "En cola",
  "jobs.status.discovering": "Descubriendo",
  "jobs.status.running": "En ejecución",
  "jobs.status.completed": "Completado",
  "jobs.status.warning": "Advertencia",
  "jobs.status.failed": "Fallido",
  "jobs.healthCheckReason.ARCHIVE_WORKSPACE_SCRATCH_IN_USE":
    "{{workspaces}} espacio(s) de trabajo de descarga ocupan {{bytes}} bytes de archivos comprimidos extraídos",
  "jobs.healthCheckReason.ARCHIVE_WORKSPACE_EXTRACTIONS_BLOCKED":
    "{{blocked}} descarga(s) no se pudieron extraer en ningún intento; reintenta su importación para volver a probar",
  "jobs.healthCheckReason.ARCHIVE_WORKSPACE_UNMARKED_ENTRIES":
    "{{unmarked}} elemento(s) de las carpetas .scry-ex de las raíces de biblioteca no los creó Scryer y se dejan en su sitio",
  "jobs.triggerSource.manual": "Manual",
  "jobs.triggerSource.scheduledStartup": "Inicio programado",
  "jobs.triggerSource.scheduledInterval": "Intervalo programado",
  "jobs.triggerSource.scheduledDaily": "Programada a diario",
  "jobs.triggerSource.systemInternal": "Interno del sistema",
  "jobs.builtin.title": "Programación de tareas",
  "jobs.custom.title": "Tus tareas",
  "jobs.custom.description":
    "Scripts que ejecutas de forma programada o a demanda.",
  "jobs.custom.add": "Añadir tarea",
  "jobs.custom.addTitle": "Añadir tarea",
  "jobs.custom.editTitle": "Editar tarea",
  "jobs.custom.editorDescription":
    "Escribe un script o indica uno del disco y luego elige cuándo se ejecuta.",
  "jobs.custom.empty":
    "Aún no hay tareas. Añade un script para ejecutarlo de forma programada.",
  "jobs.custom.edit": "Editar tarea",
  "jobs.custom.enable": "Activar tarea",
  "jobs.custom.disable": "Desactivar tarea",
  "jobs.custom.disabled": "Desactivada",
  "jobs.custom.delete": "Eliminar tarea",
  "jobs.custom.capturedOutput": "Salida capturada",
  "jobs.custom.noOutput": "Aún no hay ejecuciones con salida capturada.",
  "jobs.custom.started": "Iniciada",
  "jobs.custom.duration": "Duración",
  "jobs.custom.exitCode": "Código de salida",
  "deletePreview.counting": "Contando archivos para eliminar...",
  "deletePreview.error": "No se puede preparar la vista previa de eliminación.",
  "deletePreview.folderUnknown":
    "Scryer no puede saber qué carpeta contiene los archivos de este título, así que no eliminará nada del disco.",
  "deletePreview.removeFromCatalogOnly": "Quitar solo del catálogo",
  "deletePreview.files": "Archivos",
  "deletePreview.media": "Medios de comunicación",
  "deletePreview.subtitles": "Subtítulos",
  "deletePreview.images": "Imágenes",
  "deletePreview.other": "Otro",
  "deletePreview.folders": "Carpetas",
  "deletePreview.samplePaths": "Rutas de muestra",
  "deletePreview.confirmPrompt":
    "Escriba DELETE para confirmar esta eliminación.",
  "deletePreview.linkedFilm.heading":
    "Este archivo de película se comparte con {{names}}.",
  "deletePreview.linkedFilm.anotherTitle": "otro título",
  "deletePreview.linkedFilm.thisNameOnly": "Quitar solo este nombre",
  "deletePreview.linkedFilm.thisNameOnlyHint":
    "{{names}} conserva su nombre y el archivo permanece en el disco.",
  "deletePreview.linkedFilm.bothNames": "Quitar ambos nombres",
  "deletePreview.linkedFilm.bothNamesTitleHint":
    "También elimina el archivo de película de {{names}}, que se queda en la biblioteca. El archivo sale del disco.",
  "deletePreview.linkedFilm.bothNamesFileHint":
    "También elimina el archivo de película de {{names}}. Ambos títulos se mantienen.",
  "deletePreview.linkedFilm.otherTitleSummary":
    "{{name}} · {{size}} · archivos: {{count}}",
  "deletePreview.linkedFilm.otherHidden":
    "No puedes quitar el nombre del otro título, así que solo se puede quitar el de este título.",
  "deletePreview.linkedFilm.outsideSelection":
    "{{count}} títulos fuera de esta selección",
  "title.filmLink.linked": "Ambos títulos comparten un archivo en el disco.",
  "title.filmLink.broken":
    "Estos títulos ya no comparten un archivo en el disco.",
  "title.filmLink.none": "Cada título tiene su propio archivo en el disco.",
  "title.filmLink.link": "Compartir un archivo",
  "title.filmLink.unlink": "Dejar de compartir",
  "title.filmLink.linkedStatus": "Los dos títulos comparten ahora un archivo.",
  "title.filmLink.unlinkedStatus":
    "Los dos títulos ya no comparten un archivo. Ambos nombres se mantienen.",
  "title.filmLink.addRefused":
    "Se añadió la película, pero su archivo no se compartió: {{reason}}",
  "title.filmLink.addHeading": "Compartir un archivo que ya está en el disco",
  "title.filmLink.addNone": "No compartir ningún archivo",
  "title.filmLink.addShareWith": "Compartir el archivo que ya tiene {{name}}",
  "title.filmLink.addShareHint":
    "Un único archivo en el disco sirve a ambos títulos.",
  "error.reason.FILM_LINK_NOT_SAME_FILM":
    "Esta película no es la que indica la película de la serie.",
  "error.reason.FILM_LINK_ALREADY_PAIRED":
    "Uno de estos títulos ya está emparejado con otra entrada de esta película.",
  "error.reason.FILM_LINK_BOTH_SIDES_HAVE_FILES":
    "Ambos títulos ya tienen su propio archivo.",
  "error.reason.FILM_LINK_AMBIGUOUS_FILES":
    "Un título tiene más de un archivo de esta película, así que no está claro cuál compartir.",
  "error.reason.FILM_LINK_CROSS_VOLUME":
    "Los dos títulos están en volúmenes distintos, donde no se puede compartir un archivo.",
  "error.reason.FILM_LINK_NOT_SUPPORTED":
    "El disco que contiene estos títulos no puede compartir un archivo entre dos nombres.",
  "error.reason.FILM_LINK_UNVERIFIABLE":
    "No se pudo confirmar el archivo compartido, así que se volvió a quitar.",
  "error.reason.FILM_LINK_DESTINATION_OCCUPIED":
    "Otro archivo ya tiene el nombre que tomaría el archivo compartido.",
  "error.reason.FILM_LINK_PLACEMENT_FAILED": "No se pudo compartir el archivo.",
  "error.reason.FILM_LINK_RECORD_FAILED":
    "El archivo se compartió en el disco, pero no se pudo guardar su registro. El nombre nuevo se dejó en su sitio.",
  "error.reason.FILM_LINK_OTHER_SIDE_DECLINED":
    "El perfil de calidad del otro título no aceptó este archivo, así que conservó el suyo.",
  "error.reason.FILM_LINK_FACET_DISABLED":
    "El tipo de contenido del otro título está desactivado, así que su archivo se dejó como estaba.",
  "error.reason.FILM_LINK_MOVED_ACROSS_VOLUMES":
    "Uno de los títulos se movió a otro volumen, así que los dos ya no comparten un archivo.",
  "error.reason.FILM_LINK_NOT_SHARED":
    "Los dos nombres ya no contienen el mismo archivo.",
  "error.reason.FILM_LINK_DELETE_CHOICE_REQUIRED":
    "Elige si quitar solo este nombre o ambos nombres.",
  "error.reason.FILM_LINK_DELETE_OTHER_PERMISSION_DENIED":
    "Quitar ambos nombres requiere permiso para gestionar también el otro título.",
  "error.reason.FILM_LINK_SECOND_DELETE_FAILED":
    "Se quitó el primer nombre, pero se conservó el archivo del otro título.",
  "settings.movieSettingsSaved": "Ajustes de películas guardados.",
  "settings.seriesSettingsSaved": "Ajustes de series guardados.",
  "settings.qualityProfileSection": "Perfil de calidad",
  "settings.qualityProfileGlobalLabel":
    "Perfil de calidad predeterminado (global)",
  "settings.qualityProfileNameRequired":
    "El nombre del perfil de calidad es obligatorio.",
  "settings.qualityProfileNameDuplicate":
    "Los nombres de los perfiles de calidad deben ser únicos.",
  "settings.qualityProfileGlobalHelp":
    "Se usa cuando una categoría no lo anula.",
  "settings.qualityProfileOverrideLabel":
    "Anulación de calidad de {{category}}",
  "settings.qualityProfileOverridesLabel":
    "Anulaciones de perfil de calidad por categoría",
  "settings.qualityProfileOverrideHelp":
    "Usa heredar para volver al perfil global predeterminado para esta categoría de contenido.",
  "settings.qualityProfileInheritLabel": "Heredar del global",
  "settings.qualityProfileInheritNamed": "Heredar del global ({{name}})",
  "settings.qualityProfileCatalogInvalid":
    "El catálogo de perfiles de calidad no es JSON válido.",
  "settings.qualityProfileUnknown":
    'ID de perfil de calidad desconocido "{{id}}".',
  "settings.qualitySettingsSaved": "Ajustes de calidad guardados.",
  "settings.audioLanguagePreferences": "Preferencias de idioma de audio",
  "settings.audioLanguagePreferencesInfo":
    "Ordena los lanzamientos por idioma de audio sin rechazar ninguno. A diferencia de los idiomas de audio requeridos, un lanzamiento sin estos idiomas se acepta si no hay nada mejor y se reemplaza cuando aparece uno mejor.",
  "settings.libraryAudioLanguagePreferencesHelp":
    "Valores propios de esta biblioteca. Una lista vacía o la opción de heredar usa el valor predeterminado del catálogo.",
  "settings.audioPreferredLanguages": "Idiomas preferidos",
  "settings.audioPreferredLanguagesHint":
    "Por orden de preferencia. Un lanzamiento con el primer idioma se clasifica por encima de uno que solo tiene el segundo, y así sucesivamente. Un archivo sin ninguno de ellos sigue siendo candidato a mejora.",
  "settings.audioPreferredMoveUp": "Subir {{language}}",
  "settings.audioPreferredMoveDown": "Bajar {{language}}",
  "settings.audioOptionalLanguages": "Idiomas opcionales",
  "settings.audioOptionalLanguagesHint":
    "Deseables. Entre lanzamientos de la misma calidad, gana el que incluye más de estos idiomas.",
  "settings.audioOptionalKeepSearching": "Seguir buscando idiomas opcionales",
  "settings.audioOptionalKeepSearchingHint":
    "Activado, un archivo al que le faltan idiomas opcionales sigue siendo candidato a mejora. Desactivado, esos lanzamientos lo reemplazan si aparecen, pero no se buscan.",
  "settings.downloadClientRoutingSaved":
    "Enrutamiento de clientes de descarga guardado.",
  "settings.downloadClientRoutingSavedFor":
    'Descargue el enrutamiento del cliente guardado para "{{name}}".',
  "settings.delayProfiles": "Perfiles de retraso",
  "settings.acquisition": "Adquisición",
  "settings.acquisitionSaved": "Configuración de adquisición guardada.",
  "settings.acquisitionIntro":
    "RSS es la vía de adquisición permanente: cada elemento buscado se busca activamente una vez por indexador y luego se vigila por RSS. El relleno activo es dosificado y finito.",
  "settings.acquisitionEnabled": "Activar adquisición automática",
  "settings.acquisitionEnabledHelp":
    "Ejecuta el bucle de adquisición en segundo plano: barridos de búsqueda de convergencia y coincidencia RSS.",
  "qualityProfile.minUpgradeScoreDelta":
    "Delta mínimo de puntuación en el mismo nivel",
  "qualityProfile.minUpgradeScoreDeltaInfo":
    "Un lanzamiento del mismo nivel de calidad debe superar la puntuación del archivo actual al menos en este valor.",
  "qualityProfile.minMissingEpisodesForPack":
    "Mínimo de episodios faltantes para un pack",
  "qualityProfile.minMissingEpisodesForPackInfo":
    "Un pack de temporada solo se busca cuando faltan al menos esta cantidad de episodios de la temporada. Predeterminado 2. Con 1, una búsqueda automática de un solo episodio faltante también puede tomar un pack, lo que puede descargar episodios que ya tienes.",
  "qualityProfile.minMissingPercentForSeriesPack":
    "Mínimo de episodios faltantes para un pack de varias temporadas (%)",
  "qualityProfile.minMissingPercentForSeriesPackInfo":
    "Un pack de varias temporadas solo se considera cuando falta más de este porcentaje de los episodios de la serie. Predeterminado 30. Con 0, cualquier episodio faltante basta; con 100, nunca se toman packs de varias temporadas.",
  "settings.acquisitionConvergence": "Convergencia y ritmo",
  "settings.acquisitionPollIntervalSeconds": "Intervalo de sondeo (segundos)",
  "settings.acquisitionPollIntervalSecondsHelp":
    "Con qué frecuencia se comprueba si hay descargas fallidas en los clientes de descarga.",
  "settings.acquisitionWalkIntervalSeconds":
    "Intervalo de recorrido de búsqueda (segundos)",
  "settings.acquisitionWalkIntervalSecondsHelp":
    "Con qué frecuencia se revisa la biblioteca en busca de contenido que falta o que puede mejorarse y se busca un lote de títulos. Añadir un título, editar un perfil de calidad y cambios similares inician un recorrido de inmediato. Un recorrido nunca se ejecuta con más frecuencia que el intervalo de sondeo.",
  "settings.acquisitionWalkIntensity": "Intensidad del recorrido de búsqueda",
  "settings.acquisitionWalkIntensityHelp":
    "Cuánto del equipo puede usar el recorrido de búsqueda. Normal cambia a Silencioso por sí solo cuando faltan más de 10.000 elementos o están por debajo de su límite, para que una biblioteca grande se quede en segundo plano. Intenso nunca cambia.",
  "settings.acquisitionWalkIntensity.QUIET":
    "Silencioso: alrededor de una décima parte del tiempo, un título a la vez",
  "settings.acquisitionWalkIntensity.NORMAL":
    "Normal: alrededor de una quinta parte del tiempo, dos títulos a la vez",
  "settings.acquisitionWalkIntensity.EAGER":
    "Intenso: alrededor de la mitad del tiempo, cuatro títulos a la vez",
  "settings.acquisitionMaxScopesPerCycle":
    "Máximo de elementos evaluados por ciclo",
  "settings.acquisitionMaxScopesPerCycleHelp":
    "Tope de evaluación por ciclo de relleno. Los límites de los indexadores, no este valor, determinan la tasa real de peticiones.",
  "settings.acquisitionReconvergeDays": "Reconverger después de (días)",
  "settings.acquisitionReconvergeDaysHelp":
    "0 lo desactiva (recomendado): los elementos convergidos se vigilan por RSS. Actívalo solo como recomprobación de emergencia si un feed resulta incompleto.",
  "settings.movieAvailability": "Disponibilidad de películas",
  "settings.libraryMovieAvailabilityDescription":
    "Anula los ajustes de disponibilidad del tipo Películas para esta biblioteca. Cada película puede seguir fijando su propia disponibilidad mínima.",
  "settings.movieAvailabilityFacetDescription":
    "Cuándo empieza la búsqueda automática a buscar una película. Cada biblioteca de películas puede anular estos ajustes y cada película puede fijar su propia disponibilidad mínima.",
  "settings.movieDefaultAvailability": "Disponibilidad mínima predeterminada",
  "settings.movieDefaultAvailabilityHelp":
    "Se aplica a todas las películas que no fijan su propia disponibilidad mínima.",
  "settings.movieReleaseMarket": "Mercado de estreno",
  "settings.movieReleaseMarketHelp":
    "Código de país ISO-3166 de dos letras que se usa para elegir las fechas de cine, digital y física.",
  "settings.movieAvailabilityDelay": "Desfase de disponibilidad (días)",
  "settings.movieAvailabilityDelayHelp":
    "Los valores negativos permiten adquirir antes; los positivos lo retrasan. Cero empieza en la fecha de estreno.",
  "settings.movieAvailabilityStatus.available": "Disponible",
  "settings.movieAvailabilityStatus.waiting": "En espera",
  "settings.movieAvailabilityStatus.unknown": "Desconocido",
  "settings.movieAvailability.known": "Fecha conocida",
  "settings.movieAvailability.estimated": "Fecha estimada",
  "settings.movieAvailability.reason.available":
    "Se alcanzó el umbral seleccionado.",
  "settings.movieAvailability.reason.release_dates_unknown":
    "Aún no se conocen las fechas de estreno.",
  "settings.movieAvailability.reason.release_market_refresh_pending":
    "Actualizando las fechas del mercado seleccionado.",
  "settings.movieAvailability.reason.theatrical_release_date_unknown":
    "Se desconoce la fecha de estreno en cines.",
  "settings.movieAvailability.reason.home_release_date_unknown":
    "Se desconoce la fecha de estreno digital o física.",
  "settings.movieAvailability.reason.home_release_date_unusable":
    "No se pudo leer la fecha conocida de estreno doméstico.",
  "settings.movieAvailability.reason.home_release_date_estimated_worldwide":
    "Estimada a partir del primer estreno digital o físico en cualquier mercado.",
  "settings.movieAvailability.reason.home_release_date_estimated_from_worldwide_theatrical":
    "Estimada 90 días después del primer estreno en cines en cualquier mercado.",
  "settings.movieAvailability.reason.theatrical_release_date_estimated_worldwide":
    "Estimada a partir del primer estreno en cines en cualquier mercado.",
  "settings.movieAvailability.reason.theatrical_release_date_estimated_from_worldwide_home":
    "Estimada a partir del primer estreno doméstico en cualquier mercado.",
  "settings.movieAvailability.reason.waiting_for_release_date":
    "Esperando la fecha de estreno.",
  "settings.movieAvailability.reason.effective_release_date_out_of_range":
    "La fecha de estreno efectiva está fuera de rango.",
  "settings.delayProfileExisting": "Perfiles de retraso existentes",
  "settings.delayProfileNone":
    "No hay perfiles de retraso configurados. Los lanzamientos se descargarán inmediatamente.",
  "settings.delayProfileCreate": "Crear perfil",
  "settings.delayProfileCreateNew": "Crear nuevo perfil de retraso",
  "settings.delayProfileEdit": "Editar perfil",
  "settings.delayProfileConfirmDiscardTitle":
    "¿Descartar las ediciones actuales del perfil de retraso?",
  "settings.delayProfileConfirmDiscardDescription":
    "Se perderán las ediciones actuales del perfil de retraso.",
  "settings.delayProfileDeleteConfirm": "¿Eliminar este perfil de retraso?",
  "settings.delayProfileNameLabel": "Nombre",
  "settings.delayProfileNamePlaceholder": "Ej. Esperar mejor calidad",
  "settings.delayProfileNameRequired":
    "El nombre del perfil de retraso es obligatorio.",
  "settings.delayProfileUsenetDelay": "Retraso de Usenet (minutos)",
  "settings.delayProfileUsenetDelayHelp":
    "Cuánto tiempo retener los lanzamientos de Usenet antes de capturar. 0 = capturar inmediatamente.",
  "settings.delayProfileTorrentDelay": "Retraso de Torrent (minutos)",
  "settings.delayProfileTorrentDelayHelp":
    "Cuánto tiempo retener los lanzamientos de torrent antes de capturar. 0 = capturar inmediatamente.",
  "settings.delayProfileProtocolModeLabel": "Modo de protocolo",
  "settings.delayProfileProtocolModeHelp":
    "Los retrasos se miden desde cuando el indexador publicó el lanzamiento. El protocolo preferido elige entre lanzamientos equivalentes y controla la elegibilidad para omitirlos.",
  "settings.delayProfileProtocolMode.preferUsenet": "Preferir Usenet",
  "settings.delayProfileProtocolMode.preferTorrent": "Preferir Torrent",
  "settings.delayProfileProtocolMode.onlyUsenet": "Solo Usenet",
  "settings.delayProfileProtocolMode.onlyTorrent": "Solo Torrent",
  "settings.delayProfileMinAge": "Antigüedad mínima (minutos)",
  "settings.delayProfileMinAgeHelp":
    "Solo Usenet. Bloqueo estricto — los lanzamientos más recientes se retienen independientemente de la puntuación. Evita capturar NZBs incompletos. 0 = desactivado.",
  "settings.delayProfileBypassLabel": "Umbral de puntuación para omitir",
  "settings.delayProfileBypassPlaceholder": "Dejar vacío para nunca omitir",
  "settings.delayProfileBypassHelp":
    "Si un lanzamiento del protocolo preferido alcanza o supera este umbral, capturarlo inmediatamente sin importar el retraso.",
  "settings.delayProfileBypassHighestQualityLabel":
    "Omitir retraso para máxima calidad",
  "settings.delayProfileBypassHighestQualityHelp":
    "Capturar inmediatamente el lanzamiento elegible de mayor calidad si usa el protocolo preferido.",
  "settings.delayProfileFacetsLabel": "Se aplica a",
  "settings.delayProfileFacetsHelp":
    "A qué tipos de contenido se aplica este perfil. Deja todos desmarcados para todos los tipos.",
  "settings.delayProfileLibrariesLabel": "Bibliotecas",
  "settings.delayProfileLibrariesHelp":
    "Bibliotecas a las que se aplica este perfil. Deja todas seleccionadas para aplicarlo a todas las bibliotecas. Si se elimina la última biblioteca de un perfil, el perfil se desactiva.",
  "settings.delayProfileUnknownLibrary": "Biblioteca desconocida",
  "settings.delayProfileAllFacets": "Todos",
  "settings.delayProfileTagsLabel": "Etiquetas",
  "settings.delayProfileTagsPlaceholder":
    "Etiquetas separadas por comas (vacío = captura todo)",
  "settings.delayProfileTagsHelp":
    "Coincidir títulos por etiqueta. Vacío significa que este perfil es el predeterminado.",
  "settings.delayProfilePriorityLabel": "Prioridad",
  "settings.delayProfilePriorityHelp":
    "Número menor = mayor prioridad. El primer perfil coincidente gana.",
  "settings.delayProfileEnabledLabel": "Habilitado",
  "settings.delayProfilesSaved": "Perfiles de retraso guardados.",
  "settings.delayProfileSaveError": "Error al guardar los perfiles de retraso.",
  "settings.seedingProfiles": "Perfiles de siembra",
  "settings.seedingProfileExisting": "Perfiles de siembra existentes",
  "settings.seedingProfileNone":
    "No hay perfiles de siembra configurados. Los torrents se capturan sin objetivos de siembra de Scryer y siguen los límites propios de tu cliente de descarga.",
  "settings.seedingProfileCreate": "Crear perfil",
  "settings.seedingProfileCreateNew": "Crear nuevo perfil de siembra",
  "settings.seedingProfileEdit": "Editar perfil",
  "settings.seedingProfileConfirmDiscardTitle":
    "¿Descartar las ediciones actuales del perfil de siembra?",
  "settings.seedingProfileConfirmDiscardDescription":
    "Se perderán las ediciones actuales del perfil de siembra.",
  "settings.seedingProfileDeleteConfirm": "¿Eliminar este perfil de siembra?",
  "settings.seedingProfileNameLabel": "Nombre",
  "settings.seedingProfileNamePlaceholder":
    "p. ej. Tracker privado — ratio 1.0",
  "settings.seedingProfileGoalPlaceholder":
    "Déjalo vacío para usar el límite propio del cliente",
  "settings.seedingProfileRatioLabel": "Ratio",
  "settings.seedingProfileRatioHelp":
    "Deja de sembrar al alcanzar esta ratio de compartición. Introduce 0.00 para no tener obligación de siembra; los mínimos de tracker respetados pueden elevarla. Vacío delega en el límite propio del cliente de descarga.",
  "settings.seedingProfileNameRequired":
    "Introduce un nombre para este perfil.",
  "settings.seedingProfileRatioInvalid":
    "Introduce un número igual o mayor que cero, o déjalo vacío.",
  "settings.seedingProfileDurationInvalid":
    "Introduce una duración como 90m, 36h, 1d 12h o 2w, o déjalo vacío.",
  "settings.seedingProfileMinimumSeedersInvalid":
    "Introduce un número entero igual o mayor que 0, o déjalo vacío.",
  "settings.seedingProfileSeedTimeFormatHint":
    "Duración como 90m, 36h, 1d 12h o 2w. Un número sin unidad son minutos.",
  "settings.seedingProfileSeedTimeLabel": "Tiempo de siembra",
  "settings.seedingProfileMinimumSeedersLabel": "Mínimo de seeders",
  "settings.seedingProfileMinimumSeedersHelp":
    "Los lanzamientos de un indexador que usa este perfil necesitan al menos este número de seeders para capturarse. Déjalo vacío para usar el predeterminado del sistema; introduce 0 para desactivar la comprobación.",
  "settings.seedingProfileMinimumSeedersUnknownHelp":
    "Los indexadores que no informan del número de seeders siempre son aptos.",
  "settings.seedingProfileMinimumSeedersRoutingHelp":
    "Un perfil que solo se asigna mediante una entrada de enrutamiento de cliente de descarga no aplica su mínimo: la comprobación se hace antes de elegir un cliente, así que mira el perfil del indexador, después un perfil importado de Prowlarr y después el perfil predeterminado.",
  "settings.seedingProfileMinimumSeedersInheritHelp":
    "Un campo vacío hereda el ajuste Mínimo predeterminado de seeders, no un valor importado de Prowlarr: asignar este perfil a un indexador gestionado por Prowlarr sustituye ese mínimo importado.",
  "settings.seedingProfileMinimumSeedersPlaceholder":
    "Déjalo vacío para usar el predeterminado del sistema",
  "settings.seedingProfileMinimumSeedersOffBadge":
    "Comprobación de seeders desactivada",
  "settings.seedingProfileMinimumSeedersBadge": "≥ {{value}} seeders",
  "settings.seedingMinimumSeedersFloorLabel":
    "Mínimo predeterminado de seeders",
  "settings.seedingMinimumSeedersFloorHelp":
    "Se aplica cuando ningún perfil de siembra cubre el indexador del que procede un lanzamiento. Introduce 0 para permitir lanzamientos sin seeders en ningún sitio.",
  "settings.seedingMinimumSeedersFloorSaved":
    "Mínimo predeterminado de seeders guardado.",
  "settings.seedingProfileSeedTimeHelp":
    "Deja de sembrar cuando el torrent haya sembrado este tiempo. Vacío delega en el límite propio del cliente de descarga.",
  "settings.seedingProfileSeedTimeTransmissionHelp":
    "Transmission no tiene límite de tiempo total de siembra, así que allí esto se asigna a su límite de inactividad.",
  "settings.seedingProfileBehaviorColumn": "Comportamiento",
  "settings.seedingProfileSeasonPackSummary":
    "Paquetes de temporada: {{value}}",
  "settings.seedingProfileIgnoresMinimums": "Ignora los mínimos del tracker",
  "settings.seedingProfileNoneAvailable":
    "Aún no hay perfiles: crea uno en Ajustes → Perfiles de siembra",
  "settings.seedingProfileSeasonPackAdvanced":
    "Anulaciones para paquetes de temporada (Avanzado)",
  "settings.seedingProfileSeasonPackModeLabel":
    "Objetivos para paquetes de temporada",
  "settings.seedingProfileSeasonPackModeHelp":
    "Heredar usa también los objetivos anteriores para los paquetes de temporada. Anular aplica en su lugar los objetivos de paquetes de temporada.",
  "settings.seedingProfileSeasonPackInherit": "Heredar",
  "settings.seedingProfileSeasonPackOverride": "Anular",
  "settings.seedingProfileSeasonPackRatioLabel":
    "Ratio de paquetes de temporada",
  "settings.seedingProfileSeasonPackSeedTimeLabel":
    "Tiempo de siembra de paquetes de temporada",
  "settings.seedingProfileSeasonPackGoalsHelp":
    "Solo se usa en el modo de anulación. Una ratio de 0.00 no tiene obligación de siembra; los mínimos de tracker respetados pueden elevarla. Un campo vacío delega ese objetivo en el cliente de descarga.",
  "settings.seedingProfileHonorTrackerMinimumsLabel":
    "Respetar los mínimos del tracker",
  "settings.seedingProfileHonorTrackerMinimumsHelp":
    "Eleva los objetivos resueltos a la ratio y el tiempo de siembra mínimos que declara un lanzamiento, para que los trackers privados no registren un hit and run.",
  "settings.seedingProfilePostImportTrackingLabel": "Después de importar",
  "settings.seedingProfilePostImportTrackingHelp":
    "Si Scryer sigue gestionando el torrent una vez importados los archivos.",
  "settings.seedingProfilePostImportTrackingPark":
    "Seguir gestionando hasta cumplir los objetivos",
  "settings.seedingProfilePostImportTrackingHandOff":
    "Ceder al cliente de descarga",
  "settings.seedingProfilePostImportTrackingHandOffBadge": "Cedido",
  "settings.seedingProfilePostImportTrackingHandOffHelp":
    "Después de importar, Scryer deja de gestionar este torrent: la entrada se queda en el cliente, nunca se quita automáticamente y sale de la cola. Los objetivos de siembra y la acción al cumplir el objetivo dejan de aplicarse; mandan los límites propios de tu cliente. Los archivos se siguen importando por enlace duro o copia mientras el torrent siembra.",
  "settings.seedingProfileGoalMetActionLabel": "Al cumplir el objetivo",
  "settings.seedingProfileGoalMetActionHelp":
    "Qué ocurre con el torrent cuando alcanza su objetivo de siembra.",
  "settings.seedingProfileGoalMetRemoveEntry": "Quitar la entrada",
  "settings.seedingProfileGoalMetStopSeeding": "Dejar de sembrar",
  "settings.seedingProfileGoalMetKeep": "Seguir sembrando",
  "settings.seedingProfileNeverRemoveLabel": "No quitar nunca",
  "settings.seedingProfileNeverRemoveHelp":
    "Bloquea toda eliminación automática de los torrents capturados con este perfil, incluso después de cumplir el objetivo. Tendrás que quitarlos tú.",
  "settings.seedingProfileNeverRemoveBadge": "No se quita nunca",
  "settings.seedingProfileDefaultTitle": "Perfil de siembra predeterminado",
  "settings.seedingProfileDefaultLabel":
    "Se aplica cuando no coincide nada más específico",
  "settings.seedingProfileDefaultHelp":
    "Se usa para las capturas de torrents cuando ni el indexador ni la entrada de enrutamiento del cliente de descarga indican un perfil.",
  "settings.seedingProfileDefaultNone":
    "Sin predeterminado: usar los límites propios del cliente",
  "settings.seedingProfileDefaultBadge": "Predeterminado",
  "settings.seedingProfileMissing": 'Falta el perfil "{{id}}"',
  "settings.seedingProfileSaved": "Perfil de siembra guardado.",
  "settings.seedingProfileSaveError":
    "No se pudo guardar el perfil de siembra.",
  "settings.seedingProfileDeleted": "Perfil de siembra eliminado.",
  "settings.seedingProfileDeleteError":
    "No se pudo eliminar el perfil de siembra.",
  "settings.seedingProfileDefaultSaved":
    "Perfil de siembra predeterminado guardado.",
  "settings.seedingProfileProwlarrManaged": "Gestionado por Prowlarr",
  "settings.seedingProfileProwlarrManagedMinimum":
    "Gestionado por Prowlarr · mínimo {{count}} seeders",
  "settings.seedingProfileProwlarrManagedMinimumOne":
    "Gestionado por Prowlarr · mínimo 1 seeder",
  "settings.seedingProfileProwlarrManagedMinimumOff":
    "Gestionado por Prowlarr · comprobación de seeders desactivada",
  "settings.seedingProfileInherit": "Heredar el predeterminado",
  "settings.seedingProfileInheritProwlarrMinimum":
    "Heredar el predeterminado · mínimo de Prowlarr {{count}} seeders",
  "settings.seedingProfileInheritProwlarrMinimumOne":
    "Heredar el predeterminado · mínimo de Prowlarr 1 seeder",
  "settings.seedingProfileInheritProwlarrMinimumOff":
    "Heredar el predeterminado · comprobación de seeders de Prowlarr desactivada",
  "settings.seedingProfileRoutingInherit": "Heredar el predeterminado global",
  "settings.seedingProfileColumn": "Perfil de siembra",
  "settings.seedingProfileIndexerLabel": "Perfil de siembra de {{name}}",
  "settings.seedingProfileRoutingLabel": "Perfil de siembra de {{name}}",
  "settings.seedingProfileNotApplicable": "Solo indexadores de torrents",
  "status.indexerSeedingProfileSaving": "Guardando el perfil de siembra…",
  "status.indexerSeedingProfileSaved":
    'Perfil de siembra guardado para "{{name}}".',
  "settings.mediaServersSection": "Conexiones de servidores multimedia",
  "settings.mediaServerCreate": "Guardar servidor multimedia",
  "settings.mediaServerCreateNew": "Conectar un nuevo servidor multimedia",
  "settings.mediaServerUpdate": "Actualizar servidor multimedia",
  "settings.mediaServerConfirmDiscardTitle":
    "¿Descartar las ediciones actuales del servidor multimedia?",
  "settings.mediaServerConfirmDiscardDescription":
    "Se perderán las ediciones actuales del servidor multimedia.",
  "settings.mediaServerAuthCapabilities": "Permisos",
  "settings.mediaServerAutoAddEnabled":
    "Añadir automáticamente los nuevos usuarios verificados",
  "settings.mediaServerRefreshOffer":
    "Actualizar la biblioteca de este servidor cuando Scryer importe, renombre, elimine o mueva multimedia",
  "settings.mediaServerRefreshOfferHelp":
    "Suscribe esta conexión en Notificaciones a: {{events}}. Puedes cambiarla o quitarla allí.",
  "settings.mediaServerRefreshPluginMissing":
    "La actualización de la biblioteca tras las importaciones necesita el plugin de notificaciones de este servidor, que no está instalado. Para instalarlo, abre",
  "settings.mediaServerPathMappings": "Asignaciones de rutas",
  "settings.mediaServerPathMappingsHelp":
    "Cada regla se guarda como ruta del servidor => ruta de Scryer.",
  "settings.mediaServerValidation": "El nombre y la URL base son obligatorios.",
  "settings.noMediaServersFound":
    "No se encontraron conexiones de servidores multimedia.",
  "settings.capabilities": "Capacidades",
  "settings.credentials": "Credenciales",
  "settings.watchHistory": "Historial de visionado",
  "settings.watchHistoryNotRead": "Aún no se ha leído",
  "settings.watchHistoryLastFullRead": "Última lectura completa {{time}}",
  "settings.watchHistoryIncomplete": "Última lectura incompleta",
  "settings.watchHistoryIncompleteHelp":
    "Las reglas de ciclo de vida tratan el historial de visionado como desconocido hasta que todos los servidores multimedia activados se leen por completo. Motivo: {{reason}}",
  "settings.watchHistorySignalCount":
    "{{count}} elementos vistos de {{accounts}} cuentas vinculadas",
  "settings.watchHistoryDisabled": "No se lee mientras está desactivado",
  "settings.watchHistoryStale": "Desactualizado",
  "settings.watchHistoryStaleHelp":
    "Las reglas de ciclo de vida tratan el historial de visionado como desconocido hasta que todos los servidores multimedia activados se hayan leído por completo recientemente.",
  "settings.watchSyncReason.credentialMissing":
    "No hay ninguna clave de API guardada para esta conexión.",
  "settings.watchSyncReason.providerUnsupported":
    "Este tipo de servidor multimedia no admite leer el historial de visionado.",
  "settings.watchSyncReason.baseUrlInvalid":
    "La URL base de la conexión no es una dirección utilizable.",
  "settings.watchSyncReason.plexServerNotSelected":
    "No hay ningún servidor Plex seleccionado para esta conexión.",
  "settings.watchSyncReason.plexServerUnreachable":
    "El servidor Plex seleccionado no figura en la cuenta o no indica ninguna dirección para llegar a él.",
  "settings.watchSyncReason.plexAccountIdInvalid":
    "Una cuenta de Plex vinculada tiene un id que el servidor no puede buscar.",
  "settings.watchSyncReason.participantIdMissing":
    "Una cuenta vinculada no tiene id de usuario del servidor multimedia.",
  "settings.watchSyncReason.accessDenied":
    "El servidor multimedia denegó el acceso.",
  "settings.watchSyncReason.requestRejected":
    "El servidor multimedia rechazó la solicitud.",
  "settings.watchSyncReason.requestFailed":
    "No se pudo contactar con el servidor multimedia.",
  "settings.watchSyncReason.responseUnreadable":
    "El servidor multimedia envió una respuesta que Scryer no pudo leer.",
  "settings.watchSyncReason.itemsUnreadable":
    "No se pudieron leer algunos elementos vistos.",
  "settings.watchSyncReason.pagingNotHonoured":
    "El servidor multimedia no devolvió su historial de visionado página a página como se le pidió.",
  "settings.watchSyncReason.filterNotHonoured":
    "El servidor multimedia devolvió elementos no vistos cuando se le pidieron los vistos.",
  "settings.watchSyncReason.unmappedPlayedMovies":
    "Algunas películas vistas no se pudieron asociar a un título de la biblioteca.",
  "settings.watchSyncReason.unplacedFavorites":
    "Algunos favoritos no se pudieron asociar a multimedia de la biblioteca, así que los favoritos de esa cuenta no cuentan como conocidos.",
  "settings.watchSyncReason.storeFailed":
    "Scryer no pudo guardar el historial de visionado que leyó.",
  "settings.watchSyncReason.sourceUnavailable":
    "La lectura del historial de visionado no está disponible en esta compilación.",
  "settings.apiKeyConfigured": "Clave de API guardada",
  "settings.apiKeyMissing": "Falta la clave de API",
  "settings.plexServerSelected": "Servidor Plex seleccionado",
  "settings.plexServerMissing": "Servidor Plex no seleccionado",
  "settings.discoverPlexServers":
    "Inicia sesión con Plex para encontrar servidores",
  "settings.plexServer": "Servidor Plex",
  "settings.plexServerDiscoveryEmpty":
    "Plex no devolvió ningún servidor accesible.",
  "settings.plexServerDiscoveryRequired":
    "Inicia sesión con Plex y selecciona un servidor antes de activar el inicio de sesión con Plex, la vinculación o la adición automática.",
  "settings.setupViaApiKey": "Configurar mediante clave de API",
  "settings.loginAsAdmin": "Iniciar sesión como administrador",
  "settings.clearSavedApiKey": "Borrar la clave de API guardada",
  "settings.adminUsername": "Usuario administrador",
  "settings.adminPassword": "Contraseña de administrador",
  "settings.downloadClientCreate": "Guardar cliente de descarga",
  "settings.downloadClientCreateNew": "Conectar un cliente de descarga",
  "settings.downloadClientUpdate": "Actualizar cliente de descarga",
  "settings.downloadClientConfirmDiscardTitle":
    "¿Descartar las ediciones actuales del cliente de descarga?",
  "settings.downloadClientConfirmDiscardDescription":
    "Se perderán las ediciones actuales del cliente de descarga.",
  "settings.downloadClientUseSsl": "Usar SSL",
  "settings.downloadClientUrlBase": "URL base",
  "settings.downloadClientUrlPreview": "URL base calculada",
  "settings.downloadClientCategory": "Categoría",
  "settings.downloadClientRecentPriority": "Prioridad de cola reciente",
  "settings.downloadClientOlderPriority": "Prioridad de cola antigua",
  "settings.downloadClientPriorityForce": "Forzar",
  "settings.downloadClientPriorityVeryHigh": "Muy alta",
  "settings.downloadClientPriorityHigh": "Alta",
  "settings.downloadClientPriorityNormal": "Normal",
  "settings.downloadClientPriorityLow": "Baja",
  "settings.downloadClientPriorityVeryLow": "Muy baja",
  "settings.downloadClientPriority": "Prioridad",
  "settings.downloadClientRemoveCompleted": "Eliminar completados",
  "settings.downloadClientRemoveFailed": "Eliminar fallidos",
  "settings.downloadClientRemoveFailedTorrentHelp":
    "«Eliminar fallidos» se aplica a las descargas que fallaron en el cliente. Un torrent cuya importación rechazó Scryer siempre se limpia como uno importado: comparte hasta su objetivo y luego el cliente lo elimina.",
  "settings.downloadClientUseSslInfo":
    "Usar SSL/TLS al conectar con este cliente de descarga.",
  "settings.downloadClientRemotePathMappings": "Mapeos de rutas remotas",
  "settings.downloadClientRemotePathMappingsHelp":
    "Asigna las rutas que el cliente de descarga informa dentro de su contenedor o host a rutas locales que Scryer puede leer. Introduce una regla por línea como REMOTE => LOCAL.",
  "settings.downloadClientFilesystemPathMapping":
    "Asignación de rutas del sistema de archivos (avanzado)",
  "settings.downloadClientFilesystemPathMappingHelp":
    "Las asignaciones de rutas remotas rara vez hacen falta. Úsalas solo cuando Scryer y este cliente de descarga ven la misma carpeta de descargas en rutas distintas del sistema de archivos.",
  "settings.downloadClientRemotePathMappingsRemoteLabel": "Ruta remota",
  "settings.downloadClientRemotePathMappingsRemoteHelp":
    "Ruta que indica el cliente de descarga.",
  "settings.downloadClientRemotePathMappingsLocalLabel": "Ruta local",
  "settings.downloadClientRemotePathMappingsLocalHelp":
    "Ruta que debe usar Scryer en este equipo.",
  "settings.downloadClientRemotePathMappingsAdd": "Añadir asignación",
  "settings.downloadClientRemotePathMappingsEmptyState":
    "Aún no hay asignaciones de rutas configuradas. Añade una solo si Scryer no puede leer la ruta que indica el cliente de descarga.",
  "settings.downloadClientRemotePathMappingsExampleLabel": "Ejemplo",
  "settings.downloadClientRemotePathMappingsRemoteRequired":
    "La ruta remota es obligatoria cuando hay una fila de asignación.",
  "settings.downloadClientRemotePathMappingsLocalRequired":
    "La ruta local es obligatoria cuando hay una fila de asignación.",
  "settings.downloadClientRemotePathMappingsLocalAbsolute":
    "La ruta local debe ser una ruta absoluta.",
  "settings.downloadClientRemotePathMappingsRemoteDuplicate":
    "La ruta remota duplica otra asignación de este cliente.",
  "settings.downloadClientSabnzbdAuthHelp":
    "SABnzbd admite una clave de API o un nombre de usuario y contraseña. Para Decypharr, suele ser el host :8282, la base de URL /sabnzbd, el nombre de usuario = la URL de tu Arr y la contraseña = el token de tu Arr.",
  "settings.downloadClientSabnzbdNzbdavHelp":
    "Para NzbDav, apunta las descargas completadas compatibles con SAB a la ruta montada de enlaces simbólicos de completadas, asegúrate de que Scryer puede leer ese montaje localmente y añade asignaciones de rutas remotas si NzbDav indica otra ruta visible.",
  "settings.downloadClientQbittorrentDecypharrHelp":
    "For Decypharr-backed qBittorrent, use your Arr URL as the username and your Arr token as the password.",
  "settings.downloadClientDecypharrFilesystemHelp":
    "Completed-download import only works from paths Scryer can read locally. Mount Decypharr or NzbDav output paths into Scryer and add remote path mappings when the reported paths differ.",
  "settings.downloadClientNamePlaceholder": "Mi cliente de descarga",
  "settings.downloadClientHostPlaceholder": "download.example.com",
  "settings.downloadClientUrlBasePlaceholder": "Ej. api",
  "settings.downloadClientPortPlaceholder": "8080",
  "settings.downloadClientCategoryPlaceholder": "series",
  "settings.downloadClientStatus": "Estado",
  "settings.downloadClientLastError": "Error",
  "settings.downloadClientLastSeen": "Visto {{time}}",
  "settings.downloadClientNoActivity": "Sin actividad",
  "settings.downloadClientRoutingScope":
    "Metadatos del cliente de descarga para {{scope}}",
  "settings.downloadClientRoutingGloballyEnabled": "Habilitado globalmente",
  "settings.downloadClientRoutingEnabled": "Habilitado",
  "settings.noDownloadClientsFound": "No se encontraron clientes de descarga.",
  "settings.indexerRoutingScope": "Metadatos del indexador para {{scope}}",
  "settings.indexerRoutingCategories": "Categorías",
  "settings.indexerRoutingGloballyEnabled": "Habilitado globalmente",
  "settings.indexerRoutingEnabled": "Habilitado",
  "settings.indexerRoutingCategoriesPlaceholder": "Seleccionar categorías",
  "settings.indexerRoutingNoIndexers": "No se encontraron indexadores.",
  "settings.indexerRoutingCustomCategories": "Códigos personalizados",
  "settings.indexerRoutingCustomCategoryPlaceholder":
    "ID numérico de las caps del indexador",
  "settings.indexerRoutingCustomCategoryAdd": "Añadir",
  "settings.indexerRoutingIndexerCategories": "También en este indexador",
  "settings.indexerCategorySeries": "Series",
  "settings.indexerCategoryMovies": "Películas",
  "settings.indexerCategoryOther": "Otros",
  "settings.indexerCategoryForeign": "Extranjero",
  "settings.indexerCategorySd": "SD",
  "settings.indexerCategoryHd": "HD",
  "settings.indexerCategoryUhd": "UHD",
  "settings.indexerCategorySport": "Deportes",
  "settings.indexerCategoryAnime": "Anime",
  "settings.indexerCategoryDocumentary": "Documental",
  "settings.indexerCategoryBluRay": "Blu-ray",
  "settings.indexerCategoryThreeD": "3D",
  "settings.indexerCategoryMisc": "Varios",
  "indexerCategory.labelCategory": "Categoría",
  "settings.downloadClientValidation": "El nombre y el host son obligatorios.",
  "settings.downloadClientBaseUrlRequired":
    "Se requiere un host y un puerto válidos.",
  "settings.folderTemplateLabel": "Plantilla de carpeta",
  "settings.folderTemplatePlaceholder": "Marcador",
  "settings.folderTemplateRequired": "La plantilla de carpeta es obligatoria.",
  "settings.seasonFolderTemplateLabel": "Plantilla de carpeta de temporada",
  "settings.seasonFolderTemplatePlaceholder": "Temporada {season}",
  "settings.seasonFolderTemplateRequired":
    "La plantilla de carpeta de temporada es obligatoria.",
  "settings.specialsFolderTemplateLabel": "Plantilla de carpeta de especiales",
  "settings.specialsFolderTemplatePlaceholder": "Especiales",
  "settings.specialsFolderTemplateRequired":
    "La plantilla de carpeta de especiales es obligatoria.",
  "settings.seasonFolderTemplateMustContainSeason":
    "La plantilla de carpeta de temporada debe incluir {season}.",
  "settings.seasonFolderValidationUnknownToken":
    "Las plantillas de carpeta de temporada admiten {season}, título, año y tokens de ID externo. Token no válido: {{token}}",
  "settings.folderRenameSectionTitle": "Renombrado de carpetas",
  "settings.renameTemplateLabel": "Plantilla de renombrado",
  "settings.renameTemplateNoExtensionTitle": "¿Guardar sin {ext}?",
  "settings.renameTemplateNoExtensionDescription":
    "Esta plantilla de renombrado no tiene el token {ext}. Scryer añadirá la extensión de cada archivo al final del nombre.",
  "settings.renameTemplateNoExtensionConfirm": "Guardar de todos modos",
  "settings.renameTemplatePlaceholder": "Marcador",
  "settings.renameTemplateRequired":
    "La plantilla de renombrado es obligatoria.",
  "settings.renameCollisionPolicyLabel": "Política de colisión",
  "settings.renameCollisionPolicySkip": "Omitir",
  "settings.renameCollisionPolicyError": "Error",
  "settings.renameCollisionPolicyReplaceIfBetter": "Reemplazar si es mejor",
  "settings.renameMissingMetadataPolicyLabel":
    "Política de metadatos faltantes",
  "settings.renameMissingMetadataPolicyFallbackTitle":
    "Usar título como respaldo",
  "settings.renameMissingMetadataPolicySkip": "Omitir",
  "settings.renameSectionTitle": "Renombrado de archivos",
  "settings.renameReferenceTitle": "Referencia",
  "settings.renameReferenceTokens": "Tokens",
  "settings.renameReferenceFunctions": "Funciones",
  "settings.renameReferenceFiles": "Archivos",
  "settings.renameReferenceFolders": "Carpetas",
  "settings.renameLiteralBracesLabel": "Llaves literales",
  "settings.renameFunctionTruncateTitle": "Longitud",
  "settings.renameFunctionOptionalGroupTitle": "Grupo opcional",
  "settings.renameOptionalGroupDescription":
    "Muestra el grupo solo cuando su token de control tiene valor. Los grupos opcionales no se pueden anidar.",
  "settings.renameFunctionWhitespaceTitle": "Espacios",
  "settings.renameFunctionWhitespaceDescription":
    "Usa un filtro de espacios para elegir el separador del texto del token.",
  "settings.renameFunctionPaddingTitle": "Relleno de números",
  "settings.renameFunctionChainTitle": "Encadenamiento",
  "settings.renameFunctionBracesTitle": "Llaves",
  "settings.renameTruncateFilterLabel":
    "Limita un token a los primeros N caracteres.",
  "settings.renameNumberPaddingLabel":
    "Rellena los tokens numéricos hasta N dígitos.",
  "settings.renameSpaceUnderscoreFilterLabel":
    "Sustituye los espacios por guiones bajos.",
  "settings.renameSpaceDotFilterLabel": "Sustituye los espacios por puntos.",
  "settings.renameSpaceDashFilterLabel": "Sustituye los espacios por guiones.",
  "settings.renameSpaceRemoveFilterLabel":
    "Quita los espacios del valor del token.",
  "settings.renameFilterChainLabel":
    "Ejecuta los filtros de izquierda a derecha.",
  "settings.renameTokenTitle": "Nombre del título",
  "settings.renameTokenYear": "Año de lanzamiento",
  "settings.renameTokenTitleWithYear":
    "Nombre del título seguido del año, que solo se añade si el nombre no termina ya con él",
  "settings.renameTokenTitleWithoutYear":
    "Nombre del título sin el año que pueda tener al final",
  "settings.renameTokenTitleWithArticle":
    "Título con el artículo inicial movido al final según su idioma de metadatos",
  "settings.renameTokenTitleFirstCharacter":
    "Primera letra o dígito tras ordenar los artículos según el idioma; conserva los caracteres no latinos y recurre a _",
  "rename.namingLanguage": "Idioma de nombres: {{language}}",
  "rename.organizingFolderChanges":
    "Títulos que cambian de carpeta organizadora: {{count}}",
  "settings.renameTokenQuality": "Calidad (ej. 1080p)",
  "settings.renameTokenEdition": "Edición (ej. Director's Cut)",
  "settings.renameTokenImdbId": "ID de IMDb",
  "settings.renameTokenTmdbId": "ID de TMDb",
  "settings.renameTokenTvdbId": "ID de TVDb",
  "settings.renameTokenAnidbId": "ID de AniDB",
  "settings.renameTokenMalId": "ID de MAL",
  "settings.renameTokenAnilistId": "ID de AniList",
  "settings.renameTokenSource": "Fuente (ej. BluRay, WEB-DL)",
  "settings.renameTokenDynamicRange":
    "Rango dinámico (p. ej. HDR10, DV, HDR10+)",
  "settings.renameTokenRevision": "Revisión del lanzamiento (Proper/REPACK)",
  "settings.renameTokenIs3d": "Indicador 3D",
  "settings.renameTokenVideoCodec": "Códec de video (ej. x265)",
  "settings.renameTokenAudioCodec": "Códec de audio (ej. DTS)",
  "settings.renameTokenAudioChannels": "Canales de audio (ej. 5.1)",
  "settings.renameTokenAudioLanguages":
    "Idiomas de las pistas de audio (ej. JPN+ENG)",
  "settings.renameTokenVideoBitDepth": "Profundidad de bits del vídeo (ej. 10)",
  "settings.renameTokenSeason": "Número de temporada",
  "settings.renameTokenSeasonOrder": "Orden de temporada (posición narrativa)",
  "settings.renameTokenSeasonName":
    "Nombre de temporada con numeración de la comunidad",
  "settings.renameTokenEpisode": "Número de episodio",
  "settings.renameTokenAbsoluteEpisode": "Número de episodio absoluto",
  "settings.renameTokenEpisodeTitle": "Título del episodio",
  "settings.renameTokenGroup": "Grupo de lanzamiento",
  "settings.renameTokenExt": "Extensión de archivo",
  "settings.renameValidationUnmatchedOpen": "Llave de apertura '{' sin cerrar",
  "settings.renameValidationUnmatchedClose": "Llave de cierre '}' sin abrir",
  "settings.renameValidationUnknownToken": "Token desconocido: {{token}}",
  "settings.renameValidationInvalidPadding":
    "El relleno numérico debe ser un entero ASCII de 0 a 240: {{padding}}",
  "settings.renameValidationInvalidFilter":
    "Filtro de token no válido: {{filter}}",
  "settings.folderValidationUnknownToken":
    "Las plantillas de carpeta admiten {title}, {year} y tokens de ID externos. Token no válido: {{token}}",
  "settings.folderValidationEmpty":
    "La plantilla de carpeta no puede estar vacía",
  "settings.folderValidationLeafTitleToken":
    "La última carpeta de la plantilla debe incluir un token de título o de ID externo",
  "settings.folderValidationIllegalCharacter":
    "La plantilla de carpeta contiene un carácter no permitido por el sistema de archivos: {{character}}",
  "settings.renameValidationEmpty":
    "La plantilla de renombrado no puede estar vacía",
  "settings.renameValidationInvalidOptionalGroup": "Grupo opcional no válido",
  "settings.renameValidationNestedOptionalGroup":
    "Los grupos opcionales no se pueden anidar",
  "settings.renameValidationUnsupportedOptionalFallback":
    "Los grupos opcionales no admiten ramas alternativas",
  "settings.mediaSettingsSaved": "Ajustes de medios guardados.",
  "rename.previewButton": "Vista previa de renombrado",
  "rename.previewing": "Generando vista previa…",
  "rename.applyButton": "Aplicar renombrado",
  "rename.applying": "Aplicando…",
  "rename.currentPath": "Actual",
  "rename.proposedPath": "Propuesto",
  "rename.planSummary":
    "{{total}} elemento(s), {{renamable}} renombrables, {{noop}} sin cambios, {{conflicts}} conflictos, {{errors}} errores",
  "rename.noRenamableFiles": "Ningún archivo necesita renombrarse.",
  "rename.blockedFiles":
    "{{count}} archivo(s) no se pueden renombrar e impedirán que se renombre este título.",
  "rename.sampleNote":
    "Se muestran los primeros {{shown}} de {{renamable}} archivos por renombrar.",
  "settings.sectionTitle": "Ajustes • {{section}}",
  "settings.generalText": "Ajustes generales de la aplicación.",
  "settings.verificationDepthHelp":
    "Con qué rigor Scryer comprueba un archivo copiado antes de tocar el origen.",
  "settings.verificationDepthLabel": "Profundidad de verificación",
  "settings.verificationDepthFull": "Relectura completa",
  "settings.verificationDepthFullHelp":
    "Vuelve a leer la copia por completo y la compara con la suma de comprobación generada durante la copia.",
  "settings.verificationDepthQuick": "Comprobación rápida (predeterminada)",
  "settings.verificationDepthQuickHelp":
    "Compara el tamaño del archivo y muestras del principio y del final. Más rápido, con una garantía más débil.",
  "settings.verificationDepthSaved": "Profundidad de verificación guardada.",
  "settings.uiSaved": "Ajustes de visualización guardados.",
  "settings.generalPlaceholder":
    "Configurar idioma y otras preferencias globales.",
  "settings.dateTimeFormatLabel": "Formato de fecha y hora",
  "settings.dateTimeFormatLocale": "Predeterminado regional",
  "settings.dateTimeFormatIso24h": "AAAA-MM-DD, formato de 24 horas",
  "settings.dateTimeFormatHelp":
    "Controla cómo se muestran las fechas y horas en la interfaz.",
  "settings.historyRetentionTitle": "Retención del historial",
  "settings.historyRetentionHelp":
    "Esto conserva el historial visible para el usuario y el registro de auditoría de Scryer. Los cambios se aplicarán en la próxima ejecución de mantenimiento.",
  "settings.historyRetentionExternalHelp":
    "La limpieza operativa de datos temporales de adquisición seguirá ejecutándose, y esto no controla el historial conservado por SABnzbd, NZBGet o Weaver.",
  "settings.featuresHeader": "Funciones",
  "settings.apiExplorerLabel": "Activar el explorador de la API",
  "settings.apiExplorerHelp":
    "Añade GraphiQL al elemento de navegación API para los usuarios con Gestionar ajustes del sistema. Las solicitudes se ejecutan con los permisos de biblioteca de la clave de API o de OAuth.",
  "apiExplorer.accessMode": "Acceder como",
  "apiExplorer.renameTab": "Renombrar pestaña",
  "apiExplorer.tabName": "Nombre de la pestaña",
  "apiExplorer.apiKey": "Clave de API",
  "apiExplorer.oauth": "Aplicación OAuth",
  "apiExplorer.apiKeyHelp":
    "Tus permisos de aplicación y de biblioteca, sin acceso interactivo a la cuenta. Las suscripciones no están disponibles.",
  "apiExplorer.oauthHelp":
    "Solo tus permisos de biblioteca. Los ajustes de la aplicación y las operaciones de cuenta no están disponibles.",
  "apiExplorer.sessionHelp":
    "Usa tu sesión actual. No requiere credenciales ni configurar un cliente.",
  "settings.experimentalFeaturesLabel": "Habilitar funciones experimentales",
  "settings.experimentalFeaturesHelp":
    "Muestra funciones que aún se están terminando para todos en esta instancia: mover títulos entre bibliotecas y raíces, y las reglas de ciclo de vida.",
  "settings.personalizedDiscoveryLabel": "Descubrimiento personalizado",
  "settings.personalizedDiscoveryHelp":
    "Envía un resumen de tu biblioteca a la pasarela de metadatos para que Descubrimiento pueda recomendar títulos según lo que tienes. Desactívalo para limitar Descubrimiento a los feeds públicos.",
  "settings.disabledFacetsLabel": "Tipos de contenido",
  "settings.disabledFacetsHelp":
    "Desactiva un tipo de contenido para todos. Sale de la navegación, el descubrimiento, la búsqueda y los selectores, y se detienen sus búsquedas, escaneos y actualizaciones. Los títulos que ya tienes siguen accesibles.",
  "settings.disabledFacetsLastEnabled":
    "Al menos un tipo de contenido debe seguir activado.",
  "settings.srrdbFilenameRecoveryLabel":
    "Recuperar nombres de archivo ofuscados desde srrdb.com",
  "settings.srrdbFilenameRecoveryHelp":
    "Cuando una importación automática desde SABnzbd o NZBGet contiene archivos de vídeo con nombres ofuscados, Scryer envía la suma de comprobación CRC-32 y el tamaño de cada archivo a srrdb.com, un servicio de terceros, para buscar el nombre original. No se envía nada más sobre tu biblioteca ni sobre el archivo. Los archivos del disco nunca se renombran.",
  "discovery.personalizedDisabled":
    "El descubrimiento personalizado está desactivado en esta instancia.",
  "discovery.browseBy.action": "Acción",
  "discovery.browseBy.adventure": "Aventura",
  "discovery.browseBy.comedy": "Comedia",
  "discovery.browseBy.crime": "Crimen",
  "discovery.browseBy.documentary": "Documentales",
  "discovery.browseBy.drama": "Drama",
  "discovery.browseBy.family": "Familia",
  "discovery.browseBy.fantasy": "Fantasía",
  "discovery.browseBy.history": "Historia",
  "discovery.browseBy.horror": "Terror",
  "discovery.browseBy.mystery": "Misterio",
  "discovery.browseBy.romance": "Romance",
  "discovery.browseBy.science-fiction": "Ciencia ficción",
  "discovery.browseBy.thriller": "Thrillers",
  "discovery.browseBy.war": "Bélicas",
  "discovery.browseBy.western": "Westerns",
  "discovery.browseBy.sports": "Deportes",
  "discovery.browseBy.supernatural": "Sobrenatural",
  "discovery.browseBy.coming-of-age": "Madurez",
  "discovery.browseBy.found-family": "Familia elegida",
  "discovery.browseBy.revenge": "Venganza",
  "discovery.browseBy.heist": "Golpes",
  "discovery.browseBy.time-travel": "Viajes en el tiempo",
  "discovery.browseBy.dystopia": "Distopía",
  "discovery.browseBy.cyberpunk": "Cyberpunk",
  "discovery.browseBy.superhero": "Superhéroes",
  "discovery.browseBy.vampire": "Vampiros",
  "discovery.browseBy.zombie": "Zombis",
  "discovery.browseBy.survival": "Supervivencia",
  "discovery.browseBy.space": "Espacio",
  "discovery.browseBy.detective": "Detectives",
  "discovery.browseBy.organized-crime": "Crimen organizado",
  "discovery.browseBy.period-drama": "Dramas de época",
  "discovery.browseBy.psychological": "Psicológico",
  "discovery.browseBy.mythology": "Mitología",
  "discovery.browseBy.isekai": "Isekai",
  "discovery.browseBy.mecha": "Mecha",
  "discovery.browseBy.martial-arts": "Artes marciales",
  "discovery.browseBy.music": "Música",
  "discovery.browseBy.workplace": "Entorno laboral",
  "discovery.browseBy.medical": "Médico",
  "discovery.browseBy.military": "Militar",
  "discovery.browseBy.spy": "Espías",
  "discovery.browseBy.royal-politics": "Intriga palaciega",
  "discovery.browseBy.first-love": "Primer amor",
  "discovery.browseBy.forbidden-love": "Amor prohibido",
  "discovery.browseBy.lgbtq": "LGBTQ+",
  "discovery.browseBy.samurai": "Samuráis",
  "discovery.browseBy.magical-girl": "Chicas mágicas",
  "discovery.browseBy.genreHeading": "Explorar por género",
  "discovery.browseBy.themeHeading": "Explorar por tema",
  "discovery.browseBy.titleCount": "{{count}} títulos",
  "discovery.railScroll.right": "{{heading}}: desplazar a la derecha",
  "discovery.railScroll.left": "{{heading}}: desplazar a la izquierda",
  "discovery.section.seeAll": "Ver todo",
  "discovery.section.seeAllLabel": "Ver todo: {{section}}",
  "discovery.section.backToDiscovery": "Volver a Descubrir",
  "discovery.section.titleCount": "{{count}} títulos",
  "discovery.section.sortLabel": "Ordenar por",
  "discovery.section.sort.relevance": "Relevancia",
  "discovery.section.sort.popularity": "Popularidad",
  "discovery.section.sort.rating": "Valoración",
  "discovery.section.sort.releaseDate": "Fecha de estreno",
  "discovery.section.sort.title": "Título",
  "discovery.section.hideOwned": "Ocultar los que tengo",
  "discovery.section.hideRequested": "Ocultar los solicitados",
  "discovery.section.empty": "Ningún título coincide con estos filtros.",
  "discovery.section.loadMore": "Cargar más",
  "discovery.section.preferenceSaveFailed":
    "No se pudo guardar la preferencia de cuadrícula.",
  "discovery.section.fromYourWatchlist": "De tu lista para ver",
  "discovery.section.almostComplete": "Casi completo",
  "discovery.section.nextAnimeSeason": "Próxima temporada de anime",
  "discovery.section.popularInAnime": "Populares en anime",
  "discovery.section.thisSeasonInAnime": "Esta temporada en anime",
  "discovery.section.comingSoonMovies": "Próximamente: películas",
  "discovery.section.comingSoonSeries": "Próximamente: series",
  "discovery.section.topRatedForYou": "Mejor valorados para ti",
  "discovery.section.topRated": "Mejor valorados",
  "discovery.section.recommended": "Recomendados",
  "discovery.notInterested": "No me interesa",
  "discovery.hiddenTitles": "Títulos ocultos",
  "discovery.showHidden": "Mostrar ocultos",
  "discovery.updatePending": "Actualización pendiente",
  "discovery.updatePendingHint":
    "Los nuevos cambios de la biblioteca aparecerán tras la próxima sincronización.",
  "discovery.rail.becauseYouLike.action": "Porque te gusta la acción",
  "discovery.rail.becauseYouLike.adventure": "Porque te gusta la aventura",
  "discovery.rail.becauseYouLike.comedy": "Porque te gustan las comedias",
  "discovery.rail.becauseYouLike.crime":
    "Porque te gustan las historias de crímenes",
  "discovery.rail.becauseYouLike.documentary":
    "Porque te gustan los documentales",
  "discovery.rail.becauseYouLike.drama": "Porque te gusta el drama",
  "discovery.rail.becauseYouLike.family":
    "Porque te gusta el entretenimiento familiar",
  "discovery.rail.becauseYouLike.fantasy": "Porque te gusta la fantasía",
  "discovery.rail.becauseYouLike.history": "Porque te gusta la historia",
  "discovery.rail.becauseYouLike.horror": "Porque te gusta el terror",
  "discovery.rail.becauseYouLike.mystery": "Porque te gustan los misterios",
  "discovery.rail.becauseYouLike.romance": "Porque te gusta el romance",
  "discovery.rail.becauseYouLike.science-fiction":
    "Porque te gusta la ciencia ficción",
  "discovery.rail.becauseYouLike.thriller": "Porque te gustan los thrillers",
  "discovery.rail.becauseYouLike.war":
    "Porque te gustan las historias de guerra",
  "discovery.rail.becauseYouLike.western": "Porque te gustan los westerns",
  "discovery.rail.becauseYouLike.sports":
    "Porque te gustan las historias deportivas",
  "discovery.rail.becauseYouLike.supernatural":
    "Porque te gusta lo sobrenatural",
  "discovery.rail.becauseYouLike.coming-of-age":
    "Porque te gustan las historias de madurez",
  "discovery.rail.becauseYouLike.found-family":
    "Porque te gustan las familias elegidas",
  "discovery.rail.becauseYouLike.revenge":
    "Porque te gustan las historias de venganza",
  "discovery.rail.becauseYouLike.heist": "Porque te gustan los atracos",
  "discovery.rail.becauseYouLike.time-travel":
    "Porque te gustan los viajes en el tiempo",
  "discovery.rail.becauseYouLike.dystopia": "Porque te gustan las distopías",
  "discovery.rail.becauseYouLike.cyberpunk": "Porque te gusta el cyberpunk",
  "discovery.rail.becauseYouLike.superhero": "Porque te gustan los superhéroes",
  "discovery.rail.becauseYouLike.vampire": "Porque te gustan los vampiros",
  "discovery.rail.becauseYouLike.zombie": "Porque te gustan los zombis",
  "discovery.rail.becauseYouLike.survival":
    "Porque te gustan las historias de supervivencia",
  "discovery.rail.becauseYouLike.space":
    "Porque te gustan las aventuras espaciales",
  "discovery.rail.becauseYouLike.detective":
    "Porque te gustan las historias de detectives",
  "discovery.rail.becauseYouLike.organized-crime":
    "Porque te gusta el crimen organizado",
  "discovery.rail.becauseYouLike.period-drama":
    "Porque te gustan los dramas de época",
  "discovery.rail.becauseYouLike.psychological":
    "Porque te gustan las historias psicológicas",
  "discovery.rail.becauseYouLike.mythology": "Porque te gusta la mitología",
  "discovery.rail.becauseYouLike.isekai": "Porque te gusta el isekai",
  "discovery.rail.becauseYouLike.mecha": "Porque te gusta el mecha",
  "discovery.rail.becauseYouLike.martial-arts":
    "Porque te gustan las artes marciales",
  "discovery.rail.becauseYouLike.music":
    "Porque te gustan las historias musicales",
  "discovery.rail.becauseYouLike.workplace":
    "Porque te gustan las historias de oficina",
  "discovery.rail.becauseYouLike.medical":
    "Porque te gustan los dramas médicos",
  "discovery.rail.becauseYouLike.military":
    "Porque te gustan las historias militares",
  "discovery.rail.becauseYouLike.spy":
    "Porque te gustan las historias de espías",
  "discovery.rail.becauseYouLike.royal-politics":
    "Porque te gustan las intrigas de palacio",
  "discovery.rail.becauseYouLike.first-love":
    "Porque te gustan las historias de primer amor",
  "discovery.rail.becauseYouLike.forbidden-love":
    "Porque te gustan los amores prohibidos",
  "discovery.rail.becauseYouLike.lgbtq":
    "Porque te gustan las historias LGBTQ+",
  "discovery.rail.becauseYouLike.samurai": "Porque te gustan los samuráis",
  "discovery.rail.becauseYouLike.magical-girl":
    "Porque te gustan las chicas mágicas",
  "settings.keepHistoryForever": "Conservar historial para siempre",
  "settings.historyRetentionDaysHeader": "Conservar historial durante",
  "settings.historyRetentionDaysSuffix": "días",
  "settings.securitySessionDurationSuffix": "días",
  "settings.generalSaved": "Ajustes generales guardados.",
  "settings.historyRetentionValidation":
    "Los días de retención del historial deben ser al menos 1, salvo que el historial se conserve para siempre.",
  "settings.imageCacheTitle": "Caché de imágenes",
  "settings.imageCacheMaxSizeLabel": "Tamaño de la caché de imágenes",
  "settings.imageCacheMbSuffix": "MiB",
  "settings.imageCacheEnvOverride":
    "SCRYER_IMAGE_CACHE_MAX_BYTES está activa. Su valor es el efectivo; el límite guardado se aplica cuando se quita la anulación del entorno.",
  "settings.imageCacheMaxSizeValidation":
    "El tamaño máximo de la caché de imágenes debe ser de al menos 1 MiB.",
  "settings.clearImageCache": "Vaciar la caché de imágenes",
  "settings.clearingImageCache": "Vaciando la caché de imágenes…",
  "settings.imageCacheClearQueued":
    "Restablecimiento de la caché de imágenes en cola.",
  "settings.pluginHttpTrustTitle":
    "Certificados HTTPS de confianza para plugins",
  "settings.pluginHttpTrustAdvancedLabel": "Función avanzada",
  "settings.pluginHttpTrustStoredCount": "{{count}} guardados",
  "settings.pluginHttpTrustDescription":
    "Amplía la confianza HTTPS saliente de los plugins WASM con autoridades de certificación privadas o autogestionadas adicionales.",
  "settings.pluginHttpTrustWarningTitle":
    "Úsalo solo si confías en la autoridad de certificación",
  "settings.pluginHttpTrustWarningBody":
    "Estos certificados amplían la confianza HTTPS de las solicitudes salientes de los plugins. Sube solo archivos de autoridades de certificación que controles o en las que confíes expresamente.",
  "settings.pluginHttpTrustUploadButton": "Subir certificados de confianza",
  "settings.pluginHttpTrustClearButton": "Borrar todo",
  "settings.pluginHttpTrustEmpty":
    "No se han subido certificados de confianza adicionales.",
  "settings.pluginHttpTrustEntryLabel": "Certificado de confianza",
  "settings.pluginHttpTrustUploadMissingCertificate":
    "El archivo subido no contenía un bloque de certificado PEM ni un certificado DER.",
  "settings.pluginHttpTrustUploadTrailingText":
    "El archivo PEM subido contenía texto inesperado que no es de certificado.",
  "settings.pluginHttpTrustUploadInvalidCertificate":
    "No se pudo analizar el certificado subido.",
  "settings.pluginHttpTrustUploadReadError":
    "No se pudo procesar el archivo de certificado subido.",
  "settings.languageChangeTitle": "Cambiar idioma",
  "settings.languageChangeWarning":
    "Al cambiar a {{language}} se volverán a descargar los metadatos de todos los títulos de su biblioteca (nombres, descripciones, clasificación de títulos) en el nuevo idioma. Esto puede tardar varios minutos dependiendo del tamaño de su biblioteca. La interfaz cambiará inmediatamente.",
  "settings.languageChangeConfirm": "Cambiar idioma",
  "settings.metadataRehydrationStarted":
    "Se inició la rehidratación de metadatos. Los títulos se actualizarán en segundo plano.",
  "settings.metadataLanguageMismatch":
    "Los títulos y las descripciones se obtienen en este idioma: {{current}}.",
  "settings.metadataLanguageApply": "Usar {{language}} para los metadatos",
  "theme.label": "Tema",
  "theme.light": "Claro",
  "theme.dark": "Oscuro",
  "theme.system": "Sistema",
  "search.globalPlaceholder": "Busca películas, series, anime y ajustes…",
  "search.globalPlaceholderNoLibrary":
    "Busca películas, series, anime, ajustes y acciones…",
  "search.overlayPlaceholder":
    "Busca películas, series, anime, tu biblioteca y navegación…",
  "search.overlayPlaceholderNoLibrary":
    "Busca películas, series, anime, ajustes y acciones…",
  "search.shortcutHint": "⌘K",
  "search.shortcutHintControl": "Ctrl+K",
  "search.title": "Búsqueda global",
  "search.subtitle":
    "Busca películas, series, anime, tu biblioteca y navegación.",
  "search.subtitleNoLibrary":
    "Busca películas, series, anime, ajustes y acciones.",
  "search.subtitleWithQuery": "Resultados para “{{query}}”",
  "search.statusLoading": "Buscando “{{query}}”…",
  "search.statusResultOne": "1 resultado para “{{query}}”",
  "search.statusResultOther": "{{count}} resultados para “{{query}}”",
  "search.statusNoResults": "Sin coincidencias para “{{query}}”",
  "search.tabAll": "Todo",
  "search.tabLibrary": "En biblioteca",
  "search.inLibrary": "En biblioteca",
  "search.actionsAndSettings": "Acciones y ajustes",
  "search.alreadyInCollection": "ya está en tu colección",
  "search.resultCountOne": "1 resultado",
  "search.resultCountOther": "{{count}} resultados",
  "search.monitored": "Monitorizado",
  "search.unmonitored": "Sin monitorizar",
  "search.view": "Ver",
  "search.viewAll": "Ver todo",
  "search.add": "Añadir",
  "search.addToAnotherLibrary": "Añadir a otra biblioteca",
  "search.requestForAnotherLibrary": "Solicitar para otra biblioteca",
  "search.chooseLibraryToView": "Elige la biblioteca en la que ver {{name}}",
  "search.footerTip":
    "¿No lo encuentras? Prueba otro término o revisa tus indexadores.",
  "search.searchTips": "Consejos de búsqueda",
  "search.tipTitles":
    "Busca por película, serie, anime, catálogo, sección de ajustes o acción.",
  "search.tipTitlesNoLibrary":
    "Busca por película, serie, anime, sección de ajustes o acción.",
  "search.tipTabs":
    "Usa las pestañas para limitar resultados a tu biblioteca, navegación o un tipo de catálogo.",
  "search.tipTabsNoLibrary":
    "Usa las pestañas para limitar resultados a navegación o un tipo de catálogo.",
  "search.tipIndexers":
    "Usa un término más amplio antes de revisar indexadores para títulos que no aparecen en metadatos.",
  "search.noMatchesFor": "Sin coincidencias para “{{query}}”",
  "search.emptyHint":
    "Prueba otra película, serie, anime, catálogo, sección de ajustes o acción.",
  "search.emptyHintNoLibrary":
    "Prueba otra película, serie, anime, sección de ajustes o acción.",
  "search.minimumQueryTitle": "Sigue escribiendo",
  "search.minimumQueryHint":
    "Escribe al menos 2 caracteres para buscar en tu biblioteca y metadatos.",
  "search.minimumQueryHintNoLibrary":
    "Escribe al menos 2 caracteres para buscar metadatos.",
  "search.noCatalogMatches": "Aún no hay coincidencias en el catálogo.",
  "search.noMetadataMatches":
    "Aún no hay coincidencias de metadatos en esta sección.",
  "search.alreadyCataloged": "Ya en el catálogo",
  "search.cataloged": "Catalogado",
  "search.unavailable": "No disponible",
  "search.configureAdd": "Configurar opciones de añadir",
  "search.request": "Solicitar",
  "search.requesting": "Solicitando…",
  "search.addConfigLibrary": "Biblioteca",
  "search.addConfigQualityProfile": "Perfil de calidad",
  "search.addConfigRootFolder": "Carpeta raíz",
  "search.addConfigSeasonFolder": "Carpeta de temporada",
  "search.addConfigMinAvailabilityNoReleaseDate":
    "Aún no se conoce ninguna fecha de estreno. Las búsquedas automáticas esperan hasta que haya una.",
  "search.addConfigMonitorType": "Tipo de monitoreo",
  "search.addConfigNoQualityProfiles":
    "No hay perfiles de calidad configurados.",
  "search.seasonFolder.enabled": "Habilitado",
  "search.seasonFolder.disabled": "Deshabilitado",
  "search.monitorType.monitored": "Monitorizado",
  "search.monitorType.unmonitored": "Sin monitorizar",
  "search.monitorType.futureEpisodes": "Episodios futuros",
  "search.monitorType.missingAndFutureEpisodes":
    "Episodios faltantes + futuros",
  "search.monitorType.allEpisodes": "Todos los episodios",
  "search.monitorType.firstSeason": "Primera temporada",
  "search.monitorType.pilot": "Episodio piloto",
  "search.monitorType.allSeasonPilots": "Primer episodio de cada temporada",
  "search.monitorType.none": "Ninguno",
  "search.monitorType.advanced": "Avanzado",
  "monitorSelection.seasons": "Temporadas",
  "monitorSelection.seriesMovies": "Películas de la serie",
  "monitorSelection.specials": "Especiales",
  "monitorSelection.season": "Temporada {{number}}",
  "monitorSelection.seasonNamed": "Temporada {{number}}: {{name}}",
  "monitorSelection.selectAll": "Seleccionar todo",
  "monitorSelection.clear": "Borrar",
  "monitorSelection.retry": "Reintentar",
  "monitorSelection.loading": "Cargando temporadas…",
  "monitorSelection.loadFailed":
    "No se pudieron cargar las temporadas de este título.",
  "monitorSelection.noSeasons":
    "No se devolvió ninguna temporada para este título.",
  "monitorSelection.unavailable":
    "La monitorización avanzada necesita una coincidencia de TVDB, y este resultado no la tiene.",
  "monitorSelection.emptyHint":
    "Elige al menos una temporada o película de la serie.",
  "monitorSelection.summaryPrefix": "Solicitado: {{selection}}",
  "monitorSelection.summaryMovies": "Películas: {{movies}}",
  "search.adding": "Añadiendo…",
  "search.facetMovie": "Película",
  "search.facetSeries": "Series",
  "search.facetAnime": "Anime",
  "search.metadataSearch": "Búsqueda de metadatos",

  "toast.catalogAdded": "Añadido al catálogo",
  "toast.catalogAddedAutoSearch": "Búsqueda automática en cola.",
  "toast.releaseGrabbed": "Lanzamiento capturado",
  "toast.titleImported": "Título importado",
  "toast.viewInCatalog": "Ver en el catálogo",
  "toast.viewInActivity": "Ver en la actividad",

  "label.back": "Atrás",
  "label.close": "Cerrar",
  "label.copy": "Copiar",
  "label.copied": "Copiado",
  "label.dismiss": "Descartar",
  "pwa.offline":
    "Estás sin conexión. Algunas funciones podrían no estar disponibles.",
  "pwa.installApp": "Instalar Scryer",
  "pwa.iosInstallHint":
    'Toque el botón compartir y seleccione "Agregar a la pantalla de inicio" para instalar.',
  "smgUpgrade.deprecatedTitle": "Se recomienda actualizar Scryer",
  "smgUpgrade.deprecatedBody":
    "Esta versión de Scryer se acerca al fin de su soporte. Actualiza pronto para seguir usando Scryer.",
  "smgUpgrade.blockedTitle": "Es necesario actualizar Scryer",
  "smgUpgrade.blockedBody":
    "Esta versión de Scryer ya no tiene soporte. Actualiza ahora para seguir usando Scryer.",
  "smgUpgrade.minimumVersion": "Versión mínima admitida: {{version}}",
  "smgUpgrade.deadline": "Fin del soporte: {{date}}",
  "smgUpdate.title": "Hay una actualización de Scryer disponible",
  "smgUpdate.body": "Estás usando {{current}}. La más reciente es {{latest}}.",
  "smgUpdate.releaseNotes": "Notas de la versión",
  "title.addAndQueue": "Añadir título y poner en cola",
  "title.addToCatalog": "Añadir al catálogo",
  "title.name": "Nombre del título",
  "title.namePlaceholder": "Buscar TVDB por título",
  "title.facet": "Tipo",
  "title.manageMovies": "Gestionar películas",
  "title.manageSeries": "Gestionar series",
  "title.manageAnime": "Gestionar anime",
  "title.monitored": "Monitorizado",
  "title.unmonitored": "Sin monitorizar",
  "title.ended": "Terminado",
  "title.continuing": "Continua",
  "title.upcoming": "Próximamente",
  "title.backToFacet": "Volver a {{facet}}",
  "title.notFound": "No se encontró el título.",
  "title.noPoster": "Sin póster",
  "title.addedAt": "Añadido el {{date}}",
  "title.monitorAction": "Monitorizar",
  "title.unmonitorAction": "Dejar de monitorizar",
  "title.renameAction": "Renombrar",
  "title.moveAction": "Mover",
  "title.filterPlaceholder": "Filtrar títulos gestionados",
  "title.loading": "No se han cargado datos",
  "title.noManaged": "No se encontraron títulos para esta sección.",
  "title.statusTemplate": "{{count}} título(s) cargado(s).",
  "title.contextPanelTitle": "Detalles del título",
  "title.contextTitleList": "Lista de títulos",
  "title.contextListDisclosure": "Lista",
  "title.showTitleList": "Mostrar lista",
  "title.sortBy": "Ordenar por",
  "title.sortAscending": "Ascendente",
  "title.sortDescending": "Descendente",
  "title.sameFilmAsSeriesMovie":
    "También se sigue como película de la serie {{titles}}.",
  "title.sameFilmAsMovieTitle": "También se sigue como película: {{titles}}.",
  "title.sameFilmBeforeAdd":
    "Ya se sigue como película de la serie {{titles}}.",
  "title.sameFilmMarker": "También se sigue como película",
  "title.hideTitleList": "Ocultar lista",
  "title.contextForYouTitle": "Recomendado desde tu biblioteca",
  "title.contextForYouTop": "Destacados",
  "title.contextPopular": "Popular",
  "title.contextForYouTopMoviesThisWeek": "Películas destacadas de la semana",
  "title.contextForYouTopSeriesThisWeek": "Series destacadas de la semana",
  "title.contextForYouTopAnimeThisWeek": "Anime destacado de la semana",
  "title.contextForYouGenre": "Porque te gusta {{genre}}",
  "title.contextForYouTag": "Porque te gusta {{tag}}",
  "title.contextForYouAcclaimed": "Aclamados: no están en tu biblioteca",
  "title.contextForYouCompleteCollection": "Completa la colección",
  "title.contextForYouReasonTop": "Coincidencia fuerte con la biblioteca",
  "title.contextForYouReasonWeekly": "Señal semanal de la biblioteca",
  "title.contextForYouReasonGenre": "Encaja con tu estantería de {{genre}}",
  "title.contextForYouReasonTag": "Encaja con tu estantería de {{tag}}",
  "title.contextForYouReasonAcclaimed":
    "Muy bien valorado y no está en tu biblioteca",
  "title.contextForYouReasonCollection": "Parte de una colección que tienes",
  "title.contextForYouEmptyTitle": "Aún no hay recomendaciones",
  "title.contextForYouEmptyBody":
    "Añade o escanea títulos para crear esta vista de biblioteca.",
  "title.topBilledCast": "Reparto principal",
  "title.dubCast": "Reparto de doblaje",
  "title.dubCastLanguage": "Idioma",
  "title.contextMoreLikeThis": "Más como esto",
  "title.contextBlockedReleases": "Lanzamientos bloqueados",
  "title.clearBlockedRelease": "Quitar {{releaseName}} de la lista de bloqueo",
  "title.clearBlockedReleaseHint":
    "Quita este lanzamiento de la lista de bloqueo para que se pueda volver a capturar",
  "title.markedBadFile": "Marcado como defectuoso",
  "title.badFileEntry": "Archivo defectuoso ({{size}})",
  "title.unmarkBadFile": "Desmarcar el archivo defectuoso {{releaseName}}",
  "title.unmarkBadFileAction": "Desmarcar como defectuoso",
  "title.unmarkBadFileHint":
    "Desmarca este archivo para que el mismo contenido se pueda volver a importar.",
  "title.contextAdded": "Añadido",
  "title.columns": "Columnas",
  "title.toggleColumns": "Mostrar u ocultar columnas",
  "title.table.groupCore": "Principal",
  "title.table.groupRatings": "Valoraciones",
  "title.table.groupMedia": "Multimedia",
  "title.table.groupOperational": "Operativo",
  "title.table.facet": "Tipo",
  "title.table.library": "Biblioteca",
  "title.table.monitored": "Monitorizado",
  "title.table.qualityTier": "Calidad",
  "title.table.profile": "Perfil",
  "title.table.episodes": "Episodios",
  "title.table.year": "Año",
  "title.table.runtime": "Duración",
  "title.table.avgRuntime": "Duración media",
  "title.table.episodeProgressTooltip": "{{owned}} / {{total}} episodios",
  "title.table.episodeProgressExpectedTooltip":
    "{{onDisk}} / {{expected}} episodios (total: {{total}})",
  "title.table.status": "Estado",
  "title.table.root": "Raíz",
  "title.table.popularity": "Popularidad",
  "title.table.resolution": "Resolución",
  "title.table.hdr": "HDR",
  "title.table.audioCodec": "Códec de audio",
  "title.table.size": "Tamaño",
  "title.viewModeToggle": "Modo de vista",
  "title.viewModeCompact": "Compacta",
  "title.viewModePosterTable": "Lista",
  "title.viewModePoster": "Vista de póster",
  "title.viewModeGraph": "Vista de grafo",
  "libraryGraph.regionLabel": "Grafo de la biblioteca",
  "libraryGraph.resetView": "Ajustar grafo",
  "libraryGraph.clustersLabel": "Grupos",
  "libraryGraph.clusterAroundTitle": "En torno a {{title}}",
  "libraryGraph.unplaced": "Títulos sin ubicar",
  "libraryGraph.collapsedCluster": "{{name}} ({{count}} títulos)",
  "libraryGraph.linkedBy": "Unidos por",
  "libraryGraph.empty":
    "Ningún título de esta vista está todavía en el grafo de la biblioteca.",
  "libraryGraph.edgeKind.semantic": "Similar",
  "libraryGraph.edgeKind.sequel": "Secuela",
  "libraryGraph.edgeKind.prequel": "Precuela",
  "libraryGraph.edgeKind.coWatch": "Se suelen ver juntos",
  "libraryGraph.edgeKind.relation": "Relacionado",
  "libraryGraph.edgeKind.affinity": "Interés común: {{label}}",
  "libraryGraph.edgeKind.sharedTaste": "Interés común",
  "libraryGraph.edgeKind.other": "Vinculado",
  "libraryGraph.edgeKind.recommendation": "Recomendado",
  "libraryGraph.notBuilt": "El grafo de la biblioteca aún no se ha generado.",
  "discovery.refusal.neighborTargetKeyUnsupported":
    "Este título no se puede explorar más.",
  "discovery.refusal.neighborTargetKeyFacetMismatch":
    "Este título no coincide con el tipo de medio de esta biblioteca, así que no se puede explorar aquí.",
  "libraryGraph.moreLikeThisEmpty": "Aún no hay nada parecido.",
  "libraryGraph.backToOverview": "Volver a la vista general",
  "libraryGraph.findingMoreLikeThis": "Buscando títulos similares…",
  "libraryGraph.reason.recommendedBy": "Recomendado en {{sources}}",
  "libraryGraph.reason.similarOn": "Similar en {{sources}}",
  "libraryGraph.reason.shares": "En común: {{terms}}",
  "libraryGraph.recommendationGroupsLabel": "Grupos de recomendaciones",
  "libraryGraph.notInLibrary": "No está en tu biblioteca",
  "libraryGraph.inLibrary": "En tu biblioteca",
  "libraryGraph.focusedOutsideLibrary": "{{title}}, no está en tu biblioteca",
  "libraryGraph.trailLabel": "Explorado",
  "libraryGraph.canvasLabel":
    "Grafo de la biblioteca. Usa las flechas para moverte entre los títulos de un grupo y Enter para abrir uno.",
  "title.bulkSelectionCount": "{{count}} seleccionados",
  "title.bulkSelectionPanelTitle": "Selección múltiple",
  "title.bulkEditTitle": "Editar los títulos seleccionados",
  "title.bulkEditDescription":
    "Aplica cambios a {{count}} títulos seleccionados.",
  "title.bulkDeleteTitle": "Eliminar los títulos seleccionados",
  "title.bulkDeleteDescription":
    "Quita {{count}} títulos seleccionados del catálogo.",
  "title.bulkRenameTitle": "Renombrar los títulos seleccionados",
  "title.bulkRenameDescription":
    "Previsualiza y aplica los renombrados de {{count}} títulos seleccionados.",
  "title.selectTitle": "Seleccionar {{name}}",
  "title.selectAllTitles": "Seleccionar todos los títulos visibles",
  "title.seasonMonitored": "Temporada monitorizada",
  "title.episodeMonitored": "Episodio monitorizado",
  "title.seriesMovieMonitored": "Película de serie monitorizada",
  "title.deleteFilesOnDisk": "Eliminar archivos del disco",
  "title.seasonsAndEpisodes": "Temporadas y episodios",
  "title.noTrackedSeasons":
    "Todavía no se está siguiendo ninguna temporada de esta serie.",
  "title.fetchingData": "Obteniendo datos",
  "title.files": "Archivos",
  "title.noFilesTracked": "No hay archivos registrados.",
  "title.noFilesTrackedHint":
    "Ejecuta un escaneo de biblioteca para detectar los archivos en disco.",
  "title.configureRootFoldersHint":
    "Configura tus carpetas raíz de datos en la configuración de esta sección antes de escanear esta biblioteca.",
  "title.invalidRootFoldersTitle": "Una o varias carpetas raíz no son válidas.",
  "title.invalidRootFoldersHint":
    "Corrige las carpetas raíz de datos configuradas en los ajustes del tipo antes de escanear la biblioteca.",
  "title.configureRootFoldersButton": "Configurar carpetas raíz",
  "title.descriptionUnavailable": "No hay descripción disponible.",
  "title.canon": "Canónico",
  "title.mixed": "Mixto",
  "title.specials": "Especiales",
  "title.seasonNumber": "Temporada {{number}}",
  "title.episodeRange": "Episodios {{start}} - {{end}}",
  "title.episodeCountOne": "{{count}} episodio",
  "title.episodeCountOther": "{{count}} episodios",
  "title.contextReleaseSearchSummary":
    "{{releaseCount}} lanzamientos · {{indexerCount}} indexadores consultados",
  "title.contextReleaseSearchProgress":
    "{{releaseCount}} lanzamientos · {{done}}/{{total}} indexadores",
  "title.contextReleaseSearchSummaryDetailed":
    "{{releaseCount}} lanzamientos · {{searched}}/{{total}} indexadores consultados",
  "title.contextReleaseSearchIndexerFailures":
    "{{count}} indexador(es) fallaron: {{names}}",
  "title.contextReleaseSearchIndexerSkipped":
    "{{count}} indexador(es) omitidos: {{names}}",
  "title.contextReleaseSearchIndexerPartlySearched":
    "{{count}} indexador(es) consultados en parte, por encima de su presupuesto de consultas: {{names}}",
  "title.contextReleaseSearchIndexerRetryAfter":
    "{{name}}: se puede volver a consultar en {{seconds}} s",
  "title.contextReleaseSearchUnroutable.noUsenetClient":
    "{{count}} lanzamiento(s) de Usenet ocultos, no hay ningún cliente de descarga de Usenet activado: {{names}}",
  "title.contextReleaseSearchUnroutable.noTorrentClient":
    "{{count}} lanzamiento(s) de torrent ocultos, no hay ningún cliente de descarga de torrents activado: {{names}}",
  "title.contextReleaseSearchUnroutable.noHttpClient":
    "{{count}} lanzamiento(s) de descarga directa ocultos, no hay ningún cliente de descarga HTTP activado: {{names}}",
  "title.contextReleaseSearchUnroutable.usenetClientPluginUnavailable":
    "{{count}} lanzamiento(s) de Usenet ocultos, el plugin de un cliente de descarga activado no está cargado: {{names}}",
  "title.contextReleaseSearchUnroutable.torrentClientPluginUnavailable":
    "{{count}} lanzamiento(s) de torrent ocultos, el plugin de un cliente de descarga activado no está cargado: {{names}}",
  "title.contextReleaseSearchUnroutable.httpClientPluginUnavailable":
    "{{count}} lanzamiento(s) de descarga directa ocultos, el plugin de un cliente de descarga activado no está cargado: {{names}}",
  "title.contextReleaseSearchUnroutable.unknown":
    "{{count}} lanzamiento(s) ocultos, ningún cliente de descarga activado los acepta: {{names}}",
  "title.noReleasesFound": "No se encontraron lanzamientos para {{name}}.",
  "title.searchNeedsDownloadClientTitle":
    "La búsqueda requiere un cliente de descarga",
  "title.searchNeedsDownloadClientDescription":
    "Configura al menos un cliente de descarga antes de usar la búsqueda o la búsqueda interactiva desde esta página del título.",
  "title.searchNeedsDownloadClientAction": "Abrir clientes de descarga",
  "title.qualityProfile": "Perfil de calidad",
  "title.rootFolder": "Carpeta raíz",
  "title.catalogFilters.allRootFolders": "Todas las carpetas raíz",
  "title.catalogFilters.selectedCount": "{{count}} seleccionados",
  "title.catalogFilters.minimumYear": "Año de estreno mínimo",
  "title.catalogFilters.maximumYear": "Año de estreno máximo",
  "title.catalogFilters.loadError":
    "No se pudieron actualizar las opciones de filtro.",
  "title.catalogFilters.retry": "Reintentar las opciones de filtro",
  "title.defaultRootFolder": "Predeterminada ({{path}})",
  "title.inheritDefault": "Heredar predeterminado",
  "title.inheritQualityProfile": "Heredar ({{name}})",
  "title.monitoredSection": "{{facet}} monitorizados",
  "title.searchReleasesAction": "Buscar lanzamientos",
  "title.queueLatest": "Descargar último",
  "search.addConfigRequiredAudio": "Idioma de audio requerido",
  "search.addConfigPreferredAudio": "Idioma de audio preferido",
  "search.addConfigAudioChoose": "Elegir idiomas",
  "search.addConfigAudioRequireNone": "No requerir ninguno",
  "search.addConfigInheritLibrary": "Heredar de la biblioteca",
  "title.preferredAudioLanguages": "Idiomas de audio preferidos",
  "error.reason.SETTINGS_AUDIO_LANGUAGE_UNKNOWN":
    "Scryer no reconoce ese idioma de audio.",
  "error.reason.SETTINGS_AUTOMATIC_BACKUPS_REQUIRE_BACKUP_KEY":
    "Las copias de seguridad automáticas requieren una clave de copia de seguridad.",
  "error.reason.SETTINGS_AUTOMATIC_BACKUP_KEY_CANNOT_CLEARED_WHILE_AUTOMATIC_BACKUPS_DISABLED":
    "La clave de copias de seguridad automáticas no se puede borrar mientras estén activadas. Desactiva primero las copias de seguridad automáticas.",
  "error.reason.SETTINGS_AUTOMATIC_BACKUP_KEY_CANNOT_REPLACED_CLEARED_SAME_REQUEST":
    "La clave de copia de seguridad automática no se puede reemplazar y borrar en la misma solicitud.",
  "error.reason.SETTINGS_AUTOMATIC_BACKUP_KEY_OUT_OF_RANGE":
    "La clave de copia de seguridad automática debe tener al menos 8 caracteres que no sean espacios en blanco.",
  "error.reason.SETTINGS_BACKUP_PATH_INVALID":
    "La ruta de copias de seguridad debe ser un directorio.",
  "error.reason.SETTINGS_BACKUP_PATH_NOT_WRITABLE":
    "No se puede escribir en la ruta de copias de seguridad.",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_GLOBAL_DEFAULT":
    "No se puede quitar este perfil de calidad porque es el predeterminado global.",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_LIBRARY_ALLOWS_REQUESTS":
    "No se puede quitar este perfil de calidad porque una biblioteca lo permite para solicitudes.",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_LIBRARY_REFERENCES":
    "No se puede quitar este perfil de calidad porque lo usa una biblioteca.",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_NOT_CONFIGURED":
    "No se puede quitar este perfil de calidad porque es el perfil configurado para un tipo de medio.",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_PENDING_MEDIA_REQUEST_S_REFERENCE":
    "No se puede quitar este perfil de calidad porque lo usan solicitudes de medios pendientes.",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_TITLE_S_REFERENCE":
    "No se puede quitar este perfil de calidad porque lo usan títulos.",
  "error.reason.SETTINGS_CANNOT_SAVE_RESET_TRUSTED_PROXIES_TOGETHER":
    "No se pueden guardar y restablecer los proxies de confianza a la vez.",
  "error.reason.SETTINGS_CATALOG_VIEW_COLUMNS_INVALID":
    "Las columnas de la vista del catálogo deben coincidir con la clase de dispositivo y el tipo guardados.",
  "error.reason.SETTINGS_CERTIFICATE_BUNDLE_EMPTY":
    "El paquete de certificados de confianza no contenía ningún certificado X.509 legible.",
  "error.reason.SETTINGS_CHANGE_DEFAULT_ADMIN_PASSWORD_BEFORE_ENABLING_FORM_LOGIN":
    "Cambia la contraseña del administrador predeterminado antes de activar el inicio de sesión con formulario.",
  "error.reason.SETTINGS_CONFIGURE_ENABLED_FULL_ADMINISTRATOR_LOGIN_BEFORE_ENABLING_FORM_LOGIN":
    "Configura un inicio de sesión de administrador completo activado antes de activar el inicio de sesión con formulario.",
  "error.reason.SETTINGS_CONVERGENCE_PER_CYCLE_SCOPE_CEILING_OUT_OF_RANGE":
    "El límite de ámbito por ciclo de convergencia debe ser al menos 1.",
  "error.reason.SETTINGS_DEFAULT_LIBRARY_NOT_FOUND":
    "Este tipo de medio no tiene biblioteca predeterminada.",
  "error.reason.SETTINGS_DEFAULT_MOVIE_AVAILABILITY_INVALID":
    "La disponibilidad predeterminada de películas debe ser announced, in_cinemas o released.",
  "error.reason.SETTINGS_DELAY_PROFILE_ID_REQUIRED":
    "Se requiere el id del perfil de retraso.",
  "error.reason.SETTINGS_DELAY_PROFILE_NAMES_UNKNOWN_LIBRARY":
    "Un perfil de retraso nombra una biblioteca desconocida.",
  "error.reason.SETTINGS_DELAY_PROFILE_NOT_FOUND":
    "No se encontró el perfil de retraso.",
  "error.reason.SETTINGS_DOWNLOAD_CLIENT_ROUTING_ENTRY_REQUIRES_CLIENT_ID":
    "Cada entrada de enrutamiento de clientes de descarga debe indicar un cliente de descarga.",
  "error.reason.SETTINGS_EACH_TRUSTED_CERTIFICATE_ENTRY_INVALID":
    "Cada entrada de certificado de confianza debe contener exactamente un certificado X.509.",
  "error.reason.SETTINGS_FAILED_CREATE_BACKUP_DIRECTORY":
    "No se pudo crear el directorio de copias de seguridad.",
  "error.reason.SETTINGS_FAILED_PARSE_TRAILING_PEM_CONTENT_TRUSTED_CERTIFICATE":
    "No se pudo analizar el contenido PEM final del certificado de confianza.",
  "error.reason.SETTINGS_FAILED_PARSE_TRUSTED_CERTIFICATE_PEM_BLOCK":
    "No se pudo analizar el bloque PEM del certificado de confianza.",
  "error.reason.SETTINGS_FAILED_REMOVE_BACKUP_PATH_PROBE":
    "No se pudo quitar la sonda de la ruta de copias de seguridad.",
  "error.reason.SETTINGS_FORM_LOGIN_REQUIRED_DEFAULT_ADMIN_DISABLED":
    "El inicio de sesión con formulario no se puede desactivar mientras SCRYER_DISABLE_DEFAULT_ADMIN sea true, porque funcionar sin inicio de sesión usa la cuenta de administrador predeterminada; quita primero ese ajuste y reinicia.",
  "error.reason.SETTINGS_HISTORY_RETENTION_DAYS_OUT_OF_RANGE":
    "Los días de retención del historial deben ser al menos 1.",
  "error.reason.SETTINGS_IMAGE_CACHE_MAXIMUM_SIZE_OUT_OF_RANGE":
    "El tamaño máximo de la caché de imágenes debe ser de al menos 1 MiB.",
  "error.reason.SETTINGS_INDEXER_ROUTING_ENTRY_REQUIRES_INDEXER_ID":
    "Cada entrada de enrutamiento de indexadores debe indicar un indexador.",
  "error.reason.SETTINGS_LANGUAGE_OUT_OF_RANGE":
    "El idioma debe ser un código de idioma de como máximo 16 letras, dígitos o guiones.",
  "error.reason.SETTINGS_LIBRARY_ACCESS_DENIED":
    "No tienes acceso a esta biblioteca.",
  "error.reason.SETTINGS_LIBRARY_NOT_FOUND": "No se encontró la biblioteca.",
  "error.reason.SETTINGS_LIMIT_REQUIRED_OUT_OF_RANGE":
    "El límite es obligatorio y debe ser mayor que cero.",
  "error.reason.SETTINGS_MEDIA_SETTING_CHANGE_REQUIRED":
    "Se requiere al menos un cambio en los ajustes de medios.",
  "error.reason.SETTINGS_METADATA_LANGUAGE_INVALID":
    "El idioma de los metadatos debe ser eng, spa, fra, deu, ita, por, kor, zho, jpn, nld, ces o rus.",
  "error.reason.SETTINGS_MONITOR_SPECIALS_ONLY_VALID_ANIME_LIBRARIES":
    "«Monitorizar especiales y OVAs» solo está disponible para bibliotecas de anime.",
  "error.reason.SETTINGS_MOVIES_TABLE_SETTINGS_CANNOT_INCLUDE_EPISODES_COLUMN":
    "Los ajustes de la tabla de películas no pueden incluir la columna de episodios.",
  "error.reason.SETTINGS_MOVIE_AVAILABILITY_SETTINGS_REQUIRE_MOVIE_LIBRARY":
    "Los ajustes de disponibilidad de películas requieren una biblioteca de películas.",
  "error.reason.SETTINGS_MOVIE_AVAILABILITY_SETTINGS_REQUIRE_SCOPE_MOVIE":
    "Los ajustes de disponibilidad de películas requieren el ámbito movie.",
  "error.reason.SETTINGS_MOVIE_RELEASE_MARKET_INVALID":
    "El mercado de estreno de películas debe ser un código de país ISO-3166 de dos letras.",
  "error.reason.SETTINGS_MUST_ABSOLUTE_PATH_COMMAND_NAME_WITHOUT_PATH_SEPARATORS":
    "El intérprete debe ser una ruta absoluta o un nombre de comando sin separadores de ruta.",
  "error.reason.SETTINGS_MUST_RRGGBB_HEX_COLOR":
    "El color debe ser un color hexadecimal #RRGGBB.",
  "error.reason.SETTINGS_PASSWORD_MINIMUM_LENGTH_OUT_OF_RANGE":
    "La longitud mínima de la contraseña debe ser de al menos 8.",
  "error.reason.SETTINGS_PERMISSIONS_CHOWN_GROUP_SETTING_VALUE_INVALID":
    "El grupo de permisos no es válido: su id numérico de grupo está fuera de rango.",
  "error.reason.SETTINGS_PERSONA_REQUIRED_WHEN_INHERIT_GLOBAL_FALSE":
    "Elige una persona cuando este ajuste no hereda del global.",
  "error.reason.SETTINGS_PLEXMATCH_WRITE_IMPORT_ONLY_VALID_SERIES_ANIME":
    "«Escribir .plexmatch al importar» solo está disponible para series y anime.",
  "error.reason.SETTINGS_PLEXMATCH_WRITE_IMPORT_ONLY_VALID_SERIES_ANIME_LIBRARIES":
    "«Escribir .plexmatch al importar» solo está disponible para bibliotecas de series y anime.",
  "error.reason.SETTINGS_PROFILE_ID_REQUIRED":
    "Se requiere un perfil de calidad.",
  "error.reason.SETTINGS_PROFILE_ID_REQUIRED_WHEN_INHERIT_GLOBAL_FALSE":
    "Elige un perfil de calidad cuando este ajuste no hereda del global.",
  "error.reason.SETTINGS_QUALITY_PROFILE_IDS_DIFFER_ONLY_ASCII_CASE":
    "Dos ids de perfil de calidad solo se diferencian en mayúsculas y minúsculas.",
  "error.reason.SETTINGS_QUALITY_PROFILE_ID_AMBIGUOUS_PROFILE_IDS_DIFFER_ONLY_ASCII_CASE":
    "Este id de perfil de calidad es ambiguo porque hay ids de perfil que solo se diferencian en mayúsculas y minúsculas.",
  "error.reason.SETTINGS_QUALITY_PROFILE_ID_REQUIRED":
    "Se requiere el id del perfil de calidad.",
  "error.reason.SETTINGS_QUALITY_PROFILE_NOT_FOUND":
    "No se encontró el perfil de calidad.",
  "error.reason.SETTINGS_QUALITY_PROFILE_UNKNOWN":
    "El perfil de calidad es desconocido.",
  "error.reason.SETTINGS_RECYCLE_BIN_PATH_UNSAFE":
    "La ruta de la papelera de reciclaje no es segura o se solapa con medios gestionados.",
  "error.reason.SETTINGS_RECYCLE_BIN_RETENTION_OUT_OF_RANGE":
    "La retención de la papelera de reciclaje debe estar entre 1 y 3650 días.",
  "error.reason.SETTINGS_REQUEST_QUALITY_PROFILE_UNKNOWN":
    "Un perfil de calidad de solicitudes es desconocido.",
  "error.reason.SETTINGS_RE_CONVERGE_BACKSTOP_CANNOT_NEGATIVE":
    "El respaldo de reconvergencia no puede ser negativo.",
  "error.reason.SETTINGS_ROOT_FOLDER_PATH_REQUIRED":
    "Se requiere la ruta de la carpeta raíz.",
  "error.reason.SETTINGS_ROOT_REQUIRED":
    "Se requiere al menos una carpeta raíz.",
  "error.reason.SETTINGS_SEASON_FOLDERS_ONLY_VALID_SERIES_ANIME_LIBRARIES":
    "Las carpetas de temporada solo son válidas para bibliotecas de series y anime.",
  "error.reason.SETTINGS_SEASON_FOLDER_TEMPLATES_ONLY_SUPPORTED_SERIES_ANIME":
    "Las plantillas de carpetas de temporada solo son compatibles con series y anime.",
  "error.reason.SETTINGS_SESSION_DURATION_OUT_OF_RANGE":
    "La duración de la sesión debe estar entre 1 y 365 días.",
  "error.reason.SETTINGS_SETTING_VALUE_INVALID":
    "El valor de este ajuste no es válido. Una máscara de permisos admite un número octal de 3 o 4 dígitos.",
  "error.reason.SETTINGS_SOURCE_REQUIRED": "Se requiere el origen.",
  "error.reason.SETTINGS_SUBTITLE_MINIMUM_SCORE_PERCENTAGES_OUT_OF_RANGE":
    "Los porcentajes de puntuación mínima de subtítulos deben estar entre 0 y 100.",
  "error.reason.SETTINGS_SUBTITLE_SEARCH_INTERVAL_OUT_OF_RANGE":
    "El intervalo de búsqueda de subtítulos debe ser de al menos 1 hora.",
  "error.reason.SETTINGS_SUBTITLE_SYNC_MAX_OFFSET_CANNOT_NEGATIVE":
    "El desfase máximo de sincronización de subtítulos no puede ser negativo.",
  "error.reason.SETTINGS_SUBTITLE_SYNC_THRESHOLD_PERCENTAGES_OUT_OF_RANGE":
    "Los porcentajes de umbral de sincronización de subtítulos deben estar entre 0 y 100.",
  "error.reason.SETTINGS_TABLE_COLUMN_ORDER_OUT_OF_RANGE":
    "El orden de las columnas de la tabla debe ser mayor o igual que 0.",
  "error.reason.SETTINGS_TABLE_COLUMN_UNSUPPORTED":
    "Una columna de la tabla no es compatible.",
  "error.reason.SETTINGS_TITLE_IMAGE_CACHE_REFRESH_ALREADY_RUNNING":
    "La actualización de la caché de imágenes de títulos ya está en curso.",
  "error.reason.SETTINGS_TRUSTED_CERTIFICATE_BUNDLE_INVALID":
    "El paquete de certificados de confianza debe contener certificados X.509 codificados en PEM.",
  "error.reason.SETTINGS_TRUSTED_CERTIFICATE_BUNDLE_MAY_ONLY_CONTAIN_X_509_CERTIFICATE_PEM_BLOCKS":
    "El paquete de certificados de confianza solo puede contener bloques PEM de certificados X.509.",
  "error.reason.SETTINGS_UI_ALL_FACETS_HIDDEN":
    "Al menos un tipo de medio debe seguir visible.",
  "error.reason.SETTINGS_ALL_FACETS_DISABLED":
    "Al menos un tipo de medio debe seguir activado.",
  "error.reason.SETTINGS_FACET_DISABLED":
    "Este tipo de medio está desactivado en esta instancia.",
  "error.reason.SETTINGS_UI_TABLE_COLUMN_SETTING_COLUMN_DUPLICATED":
    "Los ajustes de columnas de una tabla incluyen la misma columna más de una vez.",
  "error.reason.SETTINGS_VIEW_QUALITY_PROFILES_PERMISSION_DENIED":
    "No tienes permiso para ver los perfiles de calidad.",
  "error.reason.SETTINGS_VIEW_RECYCLE_BIN_SETTINGS_PERMISSION_DENIED":
    "No tienes permiso para ver los ajustes de la papelera de reciclaje.",
  "error.reason.SETTINGS_VIEW_VERIFICATION_SETTINGS_PERMISSION_DENIED":
    "No tienes permiso para ver los ajustes de verificación.",
  "error.reason.SUBTITLES_ARCHIVE_PLUGIN_DOES_NOT_SUPPORT_SUBTITLE_ARCHIVE_FORMAT":
    "El plugin de archivos comprimidos no admite este formato de archivo comprimido de subtítulos.",
  "error.reason.SUBTITLES_ARCHIVE_PLUGIN_OUTPUT_ESCAPED_OUTPUT_ROOT":
    "La salida del plugin de archivos comprimidos salió de la raíz de salida.",
  "error.reason.SUBTITLES_ARCHIVE_SUBTITLE_NOT_FOUND":
    "El archivo comprimido de subtítulos no contenía ningún archivo de subtítulos compatible.",
  "error.reason.SUBTITLES_FILE_TOO_SMALL_SUBTITLE_FILE_HASH":
    "El archivo es demasiado pequeño para el hash de archivo de subtítulos.",
  "error.reason.SUBTITLES_MEDIA_FILE_NOT_FOUND":
    "No se encontró el archivo multimedia.",
  "error.reason.SUBTITLES_NO_ENABLED_SUBTITLE_PROVIDERS_NOT_CONFIGURED":
    "No hay proveedores de subtítulos activados configurados.",
  "error.reason.SUBTITLES_SIDECAR_SYMLINK_FORBIDDEN":
    "El archivo complementario de subtítulos no debe ser un enlace simbólico.",
  "error.reason.SUBTITLES_SUBTITLE_ARCHIVE_CONTAINS_TOO_MANY_FILES":
    "El archivo comprimido de subtítulos contiene demasiados archivos.",
  "error.reason.SUBTITLES_SUBTITLE_ARCHIVE_MULTIPLE_EQUALLY_RANKED_SUBTITLE_FILES":
    "El archivo comprimido de subtítulos tiene varios archivos de subtítulos con la misma clasificación.",
  "error.reason.SUBTITLES_SUBTITLE_ARTIFACTS_CONTAIN_TOO_MANY_FILES":
    "Los artefactos de subtítulos contienen demasiados archivos.",
  "error.reason.SUBTITLES_SUBTITLE_ARTIFACT_EXCEEDS_NESTING_INPUT_LIMITS":
    "El artefacto de subtítulos supera los límites de anidamiento o de entrada.",
  "error.reason.SUBTITLES_SUBTITLE_ARTIFACT_EXPANDS_BEYOND_BYTE_LIMIT":
    "El artefacto de subtítulos se expande más allá del límite de 128 MiB.",
  "error.reason.SUBTITLES_SUBTITLE_ARTIFACT_FORMAT_UNSUPPORTED":
    "Formato de artefacto de subtítulos no compatible.",
  "error.reason.SUBTITLES_SUBTITLE_FORMAT_UNSUPPORTED":
    "Formato de subtítulos no compatible.",
  "error.reason.SUBTITLES_SUBTITLE_LANGUAGE_CODE_INVALID":
    "Código de idioma de subtítulos no válido.",
  "error.reason.SUBTITLES_SUBTITLE_PLUGIN_PROVIDER_TYPE_NOT_FOUND":
    "Ningún plugin de subtítulos instalado admite este tipo de proveedor.",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_CONFIG_FIELD_REQUIRED":
    "Se debe indicar al menos un campo de la configuración del proveedor de subtítulos.",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_CONFIG_JSON_INVALID":
    "Los ajustes del proveedor de subtítulos deben ser un objeto JSON válido.",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_CONFIG_NAME_REQUIRED":
    "El nombre de la configuración del proveedor de subtítulos no debe estar vacío.",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_CONFIG_NOT_FOUND":
    "No se encontró la configuración del proveedor de subtítulos.",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_NOT_NOT_FOUND":
    "Este proveedor de subtítulos no está configurado.",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_TYPE_REQUIRED":
    "El tipo de proveedor de subtítulos no debe estar vacío.",
  "error.reason.SUBTITLES_SUBTITLE_SIDECAR_CHANGED_DURING_CONTENT_PROBE":
    "El archivo complementario de subtítulos cambió durante el sondeo de contenido.",
  "error.reason.SUBTITLES_SUBTITLE_SIDECAR_EXCEEDS_CONTENT_PROBE_SIZE_LIMIT":
    "El archivo complementario de subtítulos supera el límite de tamaño del sondeo de contenido.",
  "error.reason.SUBTITLES_SUBTITLE_SIDECAR_INVALID":
    "El archivo complementario de subtítulos debe ser un archivo normal.",
  "error.reason.SUBTITLES_TITLE_NOT_FOUND": "No se encontró el título.",
  "error.reason.TITLE_NOT_FOUND": "No se encontró el título.",
  "error.reason.WORKFLOW_ACQUISITION_RECEIPT_REQUIRED":
    "La búsqueda del ciclo de vida requiere un recibo aceptado para la ejecución de su tarea de adquisición.",
  "error.reason.WORKFLOW_CLEANUP_IDENTITY_REQUIRED":
    "La limpieza manual requiere el título y el tipo.",
  "error.reason.WORKFLOW_DOWNLOAD_AWAITING_RETRY_RECONCILIATION":
    "La descarga está esperando la conciliación del reintento.",
  "error.reason.WORKFLOW_DOWNLOAD_BINDING_CHANGED_DURING_RETRY":
    "La asociación de la descarga cambió durante el reintento; se requiere conciliación.",
  "error.reason.WORKFLOW_DOWNLOAD_IDENTITY_UNRESOLVED":
    "Esta descarga aún no tiene una identidad estable; sus orígenes siguen retenidos.",
  "error.reason.WORKFLOW_DOWNLOAD_RETRY_OWNERSHIP_LOST":
    "El reintento de la descarga ya no es propietario de esta tarea.",
  "error.reason.WORKFLOW_DOWNLOAD_SUBMISSION_NOT_FOUND":
    "No se encontró el envío de la descarga.",
  "error.reason.WORKFLOW_IMPORT_NOT_FOUND": "No se encontró la importación.",
  "error.reason.WORKFLOW_IMPORT_RELEASE_STALE":
    "La importación cambió mientras se solicitaba su liberación; actualiza la cola.",
  "error.reason.WORKFLOW_IMPORT_RETRY_DOWNLOAD_NOT_FOUND":
    "No se encontró la descarga del reintento de importación.",
  "error.reason.WORKFLOW_IMPORT_RUNNING":
    "Esta descarga todavía se está importando; libera sus orígenes cuando termine.",
  "error.reason.WORKFLOW_IMPORT_SOURCES_HELD":
    "Otra importación de esta descarga retiene sus orígenes; actualiza la cola.",
  "error.reason.WORKFLOW_OPERATION_NOT_FOUND": "No se encontró la operación.",
  "error.reason.WORKFLOW_PASSWORD_RETRY_AWAITING_RECONCILIATION":
    "El reintento con contraseña está esperando la conciliación; se conservó la asociación.",
  "error.reason.WORKFLOW_RETRY_DOWNLOAD_MISMATCH":
    "La respuesta del reintento pertenece a otra descarga; se requiere conciliación.",
  "error.reason.WORKFLOW_RETRY_PROGRESS_CONFLICT":
    "La respuesta del reintento contradice el progreso observado; se requiere conciliación.",
  "error.reason.WORKFLOW_SOURCE_CLEANUP_ALREADY_CLAIMED":
    "La limpieza de orígenes ya es propietaria de esta descarga.",
  "error.ruleUnknownInputPath":
    "Ruta de entrada de regla desconocida: {{path}}. Elige un campo documentado.",
  "error.ruleDynamicInputPath":
    "Esta ruta de entrada de la regla no se puede resolver de forma estática: {{path}}. Nombra el campo directamente.",
  "error.rulePackageRequired": "La regla debe declarar su paquete asignado.",
  "error.ruleInputImportUnsupported":
    "Haz referencia a input directamente en lugar de importarlo con otro nombre.",
  "error.ruleActionValueNotLiteral":
    "Asigna a esta cabecera un literal simple: una cadena entre comillas, un número entero para set_lease_days o una lista de cadenas entre comillas para las cabeceras de etiquetas y de idioma de audio.",
  "error.ruleActionValueInvalid":
    "El valor de esta cabecera no es válido: un nombre no puede estar vacío, las etiquetas deben ser etiquetas válidas, una concesión va de 0 a 3650 días y los valores de monitorización e idioma deben ser los que ofrece Scryer.",
  "error.ruleActionUnknownQualityProfile":
    "Ningún perfil de calidad tiene este nombre, así que la regla no puede aplicarlo.",
  "error.ruleActionUndefinedTag":
    "Esta etiqueta no está definida en Ajustes › Etiquetas, así que se descarta cuando se aplica la regla.",
  "settings.regoSnippet.shapeRequest":
    "Establece la concesión que escribe una aprobación cuando se cumple un dato.",
  "settings.regoSnippet.tagRequest":
    "Etiqueta el título solicitado cuando se cumple un dato.",
  "error.ruleHostHelperRedefined":
    "days_since lo proporciona Scryer y no se puede redefinir. Da otro nombre a tu propia función auxiliar.",
  "error.ruleUnreferencedRule":
    "Esta regla no es una acción y nada más en el código fuente la usa. Revisa la ortografía si debía ser una acción.",
  "error.ruleMatchRequired":
    "Define una regla booleana match para este comparador del ciclo de vida.",
  "error.ruleVoteRequired":
    "Define un vote (approve, deny o manual), un valor que dé forma a la aprobación, o add_tags para esta regla de solicitudes.",
  "error.reason.INTERFACE_ACTION_DEFINITION_CONFLICT":
    "Elige una acción o una secuencia de acciones, no ambas.",
  "error.reason.INTERFACE_ACTION_DEFINITION_REQUIRED":
    "Elige una acción o una secuencia de acciones.",
  "error.reason.INTERFACE_ACTION_SEQUENCE_INPUT_REQUIRED":
    "Usa una entrada de secuencia de acciones para crear una secuencia.",
  "error.reason.INTERFACE_ACTION_SCHEMA_VERSION_INVALID":
    "La versión del esquema de la secuencia de acciones no puede ser negativa.",
  "error.reason.INTERFACE_ACTION_UNMONITOR_PARAMETERS_INVALID":
    "Un paso de dejar de monitorizar solo acepta la opción de descendientes.",
  "error.reason.INTERFACE_ACTION_UNMONITOR_DESCENDANTS_REQUIRED":
    "Elige si el paso de dejar de monitorizar incluye los descendientes.",
  "error.reason.INTERFACE_ACTION_QUALITY_PARAMETERS_INVALID":
    "Un paso de perfil de calidad solo acepta un perfil de destino.",
  "error.reason.INTERFACE_ACTION_QUALITY_PROFILE_REQUIRED":
    "Elige un perfil de calidad de destino para el paso.",
  "error.reason.INTERFACE_ACTION_SEARCH_PARAMETERS_INVALID":
    "Un paso de búsqueda solo acepta una condición de búsqueda.",
  "error.reason.INTERFACE_ACTION_SEARCH_CONDITION_REQUIRED":
    "Elige una condición de búsqueda para el paso.",
  "error.reason.INTERFACE_ACTION_TAG_PARAMETERS_INVALID":
    "Un paso de etiquetas solo acepta etiquetas.",
  "error.reason.INTERFACE_ACTION_TAGS_REQUIRED":
    "Elige etiquetas para el paso.",
  "error.reason.INTERFACE_ACTION_PARAMETERS_UNEXPECTED":
    "Este paso de acción no acepta parámetros.",
  "error.reason.INTERFACE_REQUEST_SAMPLE_LEASE_CONFLICT":
    "Elige una duración de concesión de la vista previa o una concesión ilimitada, no ambas.",
  "error.reason.INTERFACE_MINIMUM_AVAILABILITY_INVALID":
    "Elige una disponibilidad anunciada, en cines o estrenada.",
  "error.reason.INTERFACE_MINIMUM_AVAILABILITY_FACET_UNSUPPORTED":
    "La disponibilidad mínima solo se puede establecer en una película.",
  "error.reason.INTERFACE_SEASON_FOLDERS_FACET_UNSUPPORTED":
    "Las carpetas de temporada solo se pueden establecer para series o anime.",
  "error.reason.INTERFACE_RELEASE_NUMBERING_FACET_UNSUPPORTED":
    "La numeración de lanzamientos solo se puede establecer para series o anime.",
  "error.reason.INTERFACE_LIBRARY_NUMBERING_FACET_UNSUPPORTED":
    "La numeración de la biblioteca solo se puede establecer para series o anime.",
  "error.reason.INTERFACE_MONITOR_SELECTION_FACET_UNSUPPORTED":
    "La monitorización avanzada solo se puede establecer para series o anime.",
  "error.reason.INTERFACE_MONITOR_SELECTION_REQUIRED":
    "Elige al menos una temporada o una película de la serie para la monitorización avanzada.",
  "error.reason.INTERFACE_MONITOR_SELECTION_MODE_INVALID":
    "Usa la monitorización avanzada para elegir temporadas o películas de la serie.",
  "error.reason.INTERFACE_METADATA_LANGUAGE_UNSUPPORTED":
    "Elige un idioma de metadatos compatible.",
  "error.reason.INTERFACE_SEARCH_OPTIONS_LIMIT_EXCEEDED":
    "Elige como máximo 32 opciones de búsqueda.",
  "error.reason.INTERFACE_SEARCH_ALIAS_INVALID":
    "Los alias de búsqueda deben tener entre 1 y 200 caracteres sin caracteres de control.",
  "error.reason.INTERFACE_ROOT_FOLDER_NOT_FOUND":
    "Elige una raíz de biblioteca configurada.",
  "error.reason.INTERFACE_ROOT_FOLDER_LIBRARY_MISMATCH":
    "Elige una raíz de la biblioteca del título.",
  "error.reason.INTERFACE_TITLE_LIBRARY_UNAVAILABLE":
    "La biblioteca del título no está disponible.",
  "error.reason.INTERFACE_SEARCH_LANGUAGE_UNSUPPORTED":
    "Elige un idioma de búsqueda compatible.",
  "error.reason.INTERFACE_CONFIG_JSON_INVALID":
    "La configuración debe ser JSON válido.",
  "error.reason.INTERFACE_NOTIFICATION_JSON_INVALID":
    "La configuración de la notificación debe ser JSON válido.",
  "error.reason.INTERFACE_LOGIN_FORM_REQUIRED":
    "Activa el inicio de sesión con formulario antes de activar el inicio de sesión con servidor multimedia.",
  "error.reason.INTERFACE_OAUTH_SESSION_REQUIRED":
    "Usa una sesión OAuth para esta operación.",
  "error.reason.INTERFACE_BROWSE_DIRECTORY_MISSING": "El directorio no existe.",
  "error.reason.INTERFACE_BROWSE_DIRECTORY_UNREADABLE":
    "El directorio no se puede leer.",
  "error.reason.INTERFACE_BROWSE_DIRECTORY_UNAVAILABLE":
    "El directorio no se puede abrir.",
  "error.reason.INTERFACE_RULE_ACTION_INVALID":
    "La definición de la acción del ciclo de vida no es válida.",
  "error.reason.INTERFACE_REQUEST_RULE_SAMPLE_INVALID":
    "El ejemplo de la regla de solicitudes no es válido.",
  "error.reason.INTERFACE_ACQUISITION_SCOPE_INVALID":
    "La búsqueda automática requiere un título y, opcionalmente, una temporada, sin filtros de Buscados.",
  "error.reason.INTERFACE_BROWSE_PATH_NOT_ABSOLUTE":
    "Elige una ruta de directorio absoluta.",
  "error.reason.INTERFACE_BROWSE_PATH_NOT_DIRECTORY": "Elige un directorio.",
  "lists.refusal.routeAudioLanguageUnknown":
    "Scryer no reconoce el idioma de audio de una ruta.",
  "lists.refusal.syncCapInvalid":
    "El máximo de títulos por sincronización debe ser al menos 1.",
  "lists.refusal.disabled":
    "Esta lista está desactivada. Actívala para sincronizarla.",
  "lists.refusal.exclusionIdsRequired":
    "Una exclusión necesita al menos un ID.",
  "lists.refusal.exclusionTitleRequired": "Una exclusión necesita un título.",
  "lists.refusal.accountRequired": "Elige una cuenta conectada.",
  "lists.refusal.accountReconnectRequired":
    "Vuelve a conectar esta cuenta para seguir usándola.",
  "lists.refusal.accountProviderMismatch":
    "Esa cuenta pertenece a otro proveedor.",
  "lists.refusal.accountIdentityMissing":
    "El proveedor no indicó de quién es esta cuenta. Vuelve a conectarla.",
  "lists.refusal.accountIdentityUnverified":
    "No se pudo verificar la cuenta. Vuelve a conectarla.",
  "lists.refusal.accountLinkingUnsupported":
    "Este proveedor no admite conectar una cuenta.",
  "lists.refusal.accountLinkOriginInvalid":
    "La vinculación de cuentas no puede empezar desde esta dirección.",
  "lists.refusal.accountLinksTooMany":
    "Hay demasiadas conexiones de cuentas pendientes de terminar. Termina una o espera a que caduque, y vuelve a conectar.",
  "lists.refusal.accountLinkResultInvalid":
    "La respuesta del proveedor no se pudo usar. Vuelve a iniciar la conexión.",
  "lists.refusal.accountLinkIssuerInvalid":
    "La respuesta no procedía del proveedor. Vuelve a iniciar la conexión.",
  "lists.refusal.accountKeyUnsupported":
    "Las cuentas de este proveedor no se conectan con una clave.",
  "lists.refusal.accountKeyRequired":
    "Este proveedor se conecta con una clave propia, y el plugin del proveedor instalado no la pide. Un administrador tiene que actualizar el plugin.",
  "lists.refusal.accountKeyInvalid":
    "Eso no parece una clave. Pégala en una sola línea, sin espacios.",
  "lists.refusal.accountKeyRejected":
    "El proveedor no aceptó esa clave. Comprueba que la copiaste entera y vuelve a intentarlo.",
  "lists.refusal.accountAuthUnavailable":
    "Las conexiones de cuentas no están disponibles en este servidor.",
  "lists.refusal.accountAuthAccessDenied":
    "El proveedor no concedió acceso. Vuelve a conectar y aprueba la solicitud.",
  "lists.refusal.accountAuthAuthorizationFailed":
    "El proveedor no aceptó la aprobación. Vuelve a iniciar la conexión.",
  "lists.refusal.accountAuthBusy":
    "Scryer está gestionando demasiadas conexiones de cuentas en este momento. Inténtalo de nuevo dentro de un momento.",
  "lists.refusal.accountAuthInstanceUnrecognized":
    "El servicio de inicio de sesión de Scryer no pudo confirmar este servidor. Inténtalo de nuevo dentro de unos minutos. Si sigue ocurriendo, un administrador debería comprobar que el reloj del servidor es correcto y que puede acceder a internet.",
  "lists.refusal.accountAuthInvalidProviderApp":
    "La aplicación propia de este servidor para el proveedor tiene una dirección de retorno que no coincide con la dirección en la que se abre Scryer. Un administrador tiene que corregirla en los ajustes del proveedor.",
  "lists.refusal.accountAuthInvalidProviderResponse":
    "La respuesta del proveedor no se pudo usar. Vuelve a iniciar la conexión.",
  "lists.refusal.accountAuthInvalidRequest":
    "La solicitud de conexión no se pudo usar. Vuelve a iniciar la conexión.",
  "lists.refusal.accountAuthProviderNotConfigured":
    "Este proveedor aún no está configurado para conexiones de cuentas. Un administrador tiene que terminar de configurar el proveedor.",
  "lists.refusal.accountAuthProviderRejected":
    "El proveedor rechazó la conexión. Vuelve a iniciar la conexión.",
  "lists.refusal.accountAuthProviderUnavailable":
    "El proveedor no responde en este momento. Inténtalo de nuevo más tarde.",
  "lists.refusal.accountAuthRateLimited":
    "El proveedor pidió a Scryer que fuera más despacio. Espera un minuto y vuelve a intentarlo.",
  "lists.refusal.accountAuthReconnectRequired":
    "El proveedor ya no acepta este inicio de sesión. Vuelve a iniciar la conexión.",
  "lists.refusal.accountAuthRelayUnavailable":
    "El servicio de inicio de sesión de Scryer no responde en este momento. Inténtalo de nuevo más tarde.",
  "lists.refusal.accountAuthTransportUnavailable":
    "Este servidor no pudo contactar con el proveedor. Comprueba su conexión a internet y vuelve a intentarlo.",
  "lists.refusal.accountAuthUnsupported":
    "Las cuentas de este proveedor no se pueden conectar de esta forma.",
  "lists.refusal.accountAuthUnsupportedProviderApp":
    "Este proveedor no admite una aplicación propia. Un administrador tiene que quitarla de los ajustes del proveedor.",
  "lists.refusal.providerAppUnsupported":
    "Este proveedor no admite una aplicación propia.",
  "lists.refusal.providerAppRedirectInvalid":
    "La URI de redirección no es una URL válida.",
  "lists.refusal.providerAppIncomplete":
    "Una aplicación de proveedor necesita un ID de cliente, un secreto si el proveedor lo exige y una URI de retorno de cuenta válida.",
  "requests.requestedAudioLanguages": "Idiomas de audio solicitados",
  "requests.requestedRequiredAudio": "Requeridos: {{languages}}",
  "requests.requestedPreferredAudio": "Preferidos: {{languages}}",
  "requests.requestedMonitorType": "Monitorización solicitada",
  "requests.libraryDefaultProfile": "Predeterminado de la biblioteca",
  "requests.updated": "Actualizada",
  "requests.status.pending": "Pendiente",
  "requests.status.approved": "Aprobada",
  "requests.status.canceled": "Cancelada",
  "status.requestApproved": "{{name}} aprobado.",
  "status.requestApprovedSearchFailed":
    "{{name}} aprobado, pero la búsqueda de deseados no se puso en cola: {{error}}",
  "status.requestDismissed": "Solicitud de {{name}} descartada.",
  "status.requestUpdated": "Solicitud de {{name}} actualizada.",
  "status.requestCanceled": "Solicitud de {{name}} cancelada.",
  "title.requiredAudioLanguages": "Idiomas de audio requeridos",
  "title.originalAudioLanguagePerTitle": "Idioma original (por título)",
  "title.requiredAudioLanguagesFacetInfo":
    "Estos idiomas se aplican durante la selección de lanzamientos y la validación de importación para esta faceta.",
  "title.fixMatchHeading": "Corregir coincidencia de metadatos",
  "title.fixMatchAction": "Corregir coincidencia",
  "title.fixMatchDescriptionMovie":
    "Repara la coincidencia de TVDB de esta película. El título local y el nombre de la carpeta no cambian.",
  "title.fixMatchDescriptionSeries":
    "Repare la coincidencia de TVDB para este título. El título local y el nombre de la carpeta siguen siendo los mismos.",
  "title.fixMatchDialogTitle": "Corregir coincidencia",
  "title.fixMatchDialogDescription":
    "Repare la coincidencia de TVDB para {{name}}. El título local y el nombre de la carpeta siguen siendo los mismos. Las series y el anime reconstruirán temporadas y episodios internamente.",
  "title.fixMatchUnnamed": "este título",
  "title.fixMatchSearchPlaceholder": "Buscar títulos de TVDB",
  "title.fixMatchCurrentTvdbId": "ID de TVDB actual",
  "title.fixMatchCurrentTvdbNone": "ninguno",
  "title.fixMatchSearching": "Buscando metadatos…",
  "title.fixMatchNoResults": "No se encontraron coincidencias de metadatos.",
  "title.fixMatchSelected": "Seleccionado",
  "title.fixMatchChoose": "Elegir",
  "title.fixMatchApplying": "Arreglando partido…",
  "title.fixMatchApply": "Aplicar coincidencia",
  "title.fixMatchSearchFailed": "No se pudo buscar metadatos.",
  "title.fixMatchApplyFailed":
    "No se pudo arreglar la coincidencia del título.",
  "title.changeFolderHeading": "Cambiar carpeta",
  "title.changeFolderDescription":
    "Corrija qué carpeta existente pertenece a este título. No se mueve ningún archivo.",
  "title.changeFolderAction": "Cambiar carpeta",
  "title.changeFolderDialogTitle": "Cambiar carpeta",
  "title.changeFolderDialogDescription":
    "Elija la carpeta que pertenece a {{name}}. Scryer reasigna la propiedad y vuelve a escanear la carpeta; no se mueve ningún archivo.",
  "title.changeFolderLibrary": "Biblioteca",
  "title.changeFolderCurrentFolder": "Carpeta actual",
  "title.changeFolderCurrentFolderUnknown":
    "Se muestra al seleccionar una carpeta",
  "title.changeFolderCurrentRoot": "Raíz actual",
  "title.changeFolderCurrentRootUnknown": "Desconocida",
  "title.changeFolderRootLabel": "Raíz",
  "title.changeFolderRootScopeHelp":
    "Solo se pueden seleccionar carpetas dentro de las raíces de la biblioteca de este título.",
  "title.changeFolderNoRoots":
    "La biblioteca de este título no tiene raíces que explorar.",
  "title.changeFolderBrowseLoading": "Cargando carpetas…",
  "title.changeFolderBrowseEmpty": "Aquí no hay subcarpetas.",
  "title.changeFolderBrowseFailed": "No se pudieron listar las carpetas.",
  "title.changeFolderUp": "Subir un nivel",
  "title.changeFolderOpen": "Abrir",
  "title.changeFolderSelectPrompt":
    "Seleccione una carpeta para ver una vista previa del cambio.",
  "title.changeFolderPreviewLoading": "Comprobando la carpeta seleccionada…",
  "title.changeFolderPreviewFailed":
    "No se pudo previsualizar el cambio de carpeta.",
  "title.changeFolderSelectedFolder": "Carpeta seleccionada",
  "title.changeFolderOwnershipUnowned": "Ningún título posee esta carpeta.",
  "title.changeFolderOwnershipThisTitle": "Este título ya posee esta carpeta.",
  "title.changeFolderOwnershipAnother": "{{name}} posee esta carpeta.",
  "title.changeFolderNoOpHelp":
    "No se enviará nada. Elija otra carpeta o cierre este diálogo.",
  "title.changeFolderTrackedMediaCurrent":
    "Medios registrados en la carpeta actual: {{count}}",
  "title.changeFolderTrackedMediaSelected":
    "Medios registrados en la carpeta seleccionada: {{count}}",
  "title.changeFolderNoFilesMoved":
    "No se moverá ningún archivo. Solo cambian la coincidencia de carpeta y las asociaciones de medios derivadas de ella.",
  "title.changeFolderConflictHeading":
    "Esta carpeta ya pertenece a otro título",
  "title.changeFolderChooseResolution":
    "Elija «Intercambiar carpetas» o «Tomar la carpeta» para continuar.",
  "title.changeFolderSwapAction": "Intercambiar carpetas",
  "title.changeFolderSwapExplanation":
    "{{owner}} se queda con la carpeta actual de este título y este título se queda con {{folder}}. Ambos títulos se vuelven a escanear.",
  "title.changeFolderTakeOverAction": "Tomar la carpeta",
  "title.changeFolderTakeOverExplanation":
    "Este título se queda con {{folder}}. {{owner}} queda sin carpeta, pasa a estar sin coincidencia y necesita reparación en Importaciones pendientes.",
  "title.changeFolderConfirm": "Cambiar carpeta",
  "title.changeFolderApplying": "Cambiando la carpeta…",
  "title.changeFolderApplyFailed":
    "No se pudo cambiar la coincidencia de carpeta.",
  "title.changeFolderOutcomeAssigned": "{{name}} ahora posee {{folder}}.",
  "title.changeFolderOutcomeSwapped":
    "{{name}} y {{other}} intercambiaron sus carpetas.",
  "title.changeFolderOutcomeAlreadyOwned":
    "{{name}} ya poseía esa carpeta; no se cambió nada.",
  "title.changeFolderDetachedMedia":
    "Se desvincularon {{count}} asociaciones de medios.",
  "title.changeFolderScanSummary":
    "Escaneo: {{scanned}} escaneados • {{matched}} coincidentes • {{imported}} importados • {{unmatched}} sin coincidencia",
  "title.changeFolderDisplacedNote":
    "{{name}} perdió {{folder}} y ahora está sin coincidencia. Repárelo en Importaciones pendientes, donde aparece con el motivo «Propiedad de la carpeta cambiada por el usuario».",
  "pendingImports.reason.folder_ownership_changed_by_user":
    "Propiedad de la carpeta cambiada por el usuario",
  "pendingImports.folderOwnershipChangedHelp":
    "Esta carpeta se asignó a otro título, por lo que este título ya no tiene ninguna. Abra el título y use Cambiar carpeta para apuntarlo a la carpeta correcta, o use Ignorar para ocultar este elemento.",
  "pendingImports.ownershipConflictHelp":
    "Este título está asignado a {{folder}}. Mueve allí los archivos de esta carpeta o elimina la carpeta duplicada y vuelve a escanear.",
  "pendingImports.bindEpisodes": "Vincular episodios",
  "pendingImports.bindPreviewLoadFailed":
    "No se pudo cargar la vista previa de la vinculación",
  "pendingImports.bindFailed": "No se pudo vincular la importación pendiente.",
  "pendingImports.selectAtLeastOneEpisode": "Selecciona al menos un episodio.",
  "pendingImports.loadingEpisodeBindings":
    "Cargando vinculaciones de episodios...",
  "pendingImports.parsedHints": "Pistas analizadas:",
  "pendingImports.parsedHintSeason": " temporada {{season}}",
  "pendingImports.parsedHintEpisodes": " • episodios {{episodes}}",
  "pendingImports.parsedHintAbsolute": " • absoluto {{absolute}}",
  "pendingImports.useSuggested": "Usar la sugerencia",
  "pendingImports.specials": "Especiales",
  "pendingImports.seasonNumber": "Temporada {{number}}",
  "pendingImports.selectSeason": "Seleccionar temporada",
  "pendingImports.bindSelectedEpisodes": "Vincular los episodios seleccionados",
  "pendingImports.episodeNumberLabel": "Episodio {{number}}",
  "pendingImports.title": "Importaciones pendientes",
  "pendingImports.description":
    "Resuelva los elementos en disco no coincidentes para {{facet}} seleccionando la coincidencia de metadatos correcta.",
  "pendingImports.unresolvedCountOne": "1 sin resolver",
  "pendingImports.unresolvedCountOther": "{{count}} sin resolver",
  "pendingImports.loading": "Cargando importaciones pendientes…",
  "pendingImports.loadFailed":
    "No se pudieron cargar las importaciones pendientes.",
  "pendingImports.empty": "No hay importaciones pendientes para esta faceta.",
  "pendingImports.path": "Ruta",
  "pendingImports.searchPlaceholder": "Buscar títulos de metadatos",
  "pendingImports.searchYearLabel": "Año",
  "pendingImports.searchYearPlaceholder": "Año",
  "pendingImports.searchYearClear": "Borrar el año",
  "pendingImports.searchYearHint":
    "El año procede del escaneo. Bórralo para ampliar la búsqueda cuando el año del nombre de archivo sea incorrecto.",
  "pendingImports.searching": "Buscando metadatos…",
  "pendingImports.searchFailed": "No se pudo buscar metadatos.",
  "pendingImports.searchRequestFailed":
    "La búsqueda de metadatos falló: {{error}}",
  "pendingImports.noSearchResults":
    "No se encontraron coincidencias de metadatos.",
  "pendingImports.searchAction": "Buscar y combinar",
  "pendingImports.match": "Asignar",
  "pendingImports.alreadyInLibrary": "Ya está en esta biblioteca",
  "pendingImports.attachToExistingTitle": "Asociar a un título existente",
  "pendingImports.attachSuccess": "Importación pendiente asociada a {{name}}.",
  "pendingImports.ignoredSection": "Importaciones ignoradas",
  "pendingImports.ignore": "Ignorar",
  "pendingImports.ignoreConfirmTitle": "¿Ignorar la importación?",
  "pendingImports.selectItem": "Seleccionar {{name}}",
  "pendingImports.selectAll": "Seleccionar todas las importaciones",
  "pendingImports.bulkIgnoreConfirmTitle":
    "¿Ignorar las importaciones seleccionadas?",
  "pendingImports.bulkIgnoreConfirmDescription":
    "¿Mover {{count}} importaciones seleccionadas a Importaciones ignoradas?",
  "pendingImports.bulkIgnoreResult":
    "Se ignoraron {{ignored}} importaciones; {{failed}} fallaron.",
  "pendingImports.ignoreSuccess": "Se ignoró la importación de {{name}}.",
  "pendingImports.ignoreFailed": "No se pudo ignorar la importación pendiente.",
  "pendingImports.resolveSuccess":
    "Resuelto pendiente de importación para {{name}}.",
  "pendingImports.resolveFailed":
    "No se pudo resolver la importación pendiente.",
  "pendingImports.prev": "Anterior",
  "pendingImports.next": "Próximo",
  "pendingImports.pageRange": "{{start}}–{{end}} / {{total}}",
  "pendingImports.library": "Biblioteca:",
  "pendingImports.knownTitle": "Título conocido:",
  "pendingImports.reason.invalid_title_folder_ownership":
    "La carpeta del título necesita recuperación",
  "pendingImports.invalidOwnershipHelp":
    "Este título reclama por error una raíz de biblioteca o su carpeta superior. Revisa la recuperación de carpetas de títulos en Actividad. Los archivos originales se conservan; no muevas archivos a la raíz registrada.",
  "pendingImports.reason.title_already_owns_another_folder":
    "El título ya posee otra carpeta",
  "pendingImports.reason.metadata_id_lookup_unresolved":
    "La búsqueda de metadatos no pudo resolver el id externo de esta carpeta; el próximo escaneo lo reintenta",
  "tvdb.searchResults": "Resultados de búsqueda en TVDB",
  "tvdb.searchPrompt": "Busca en TVDB introduciendo un título arriba.",
  "tvdb.searchByTvdb": "Buscar en TVDB",
  "nzb.searchResultsFor": "Resultados NZB para {{name}}",
  "nzb.audioLanguagePreferred": "Idioma preferido",
  "nzb.audioLanguagePreferredRank": "Idioma preferido n.º {{rank}}",
  "nzb.audioLanguageNotPreferred": "Sin idioma preferido",
  "nzb.audioLanguageOptionalHits": "+{{count}} opcionales",
  "nzb.audioLanguageHint":
    "Cómo se clasifica este lanzamiento según las preferencias de idioma de audio",
  "nzb.noResultsYet": "Aún no hay coincidencias de lanzamientos.",
  "nzb.currentFile": "Archivo actual",
  "nzb.searchFailed": "Error al buscar lanzamientos.",
  "nzb.queue": "Cola",
  "nzb.movieAvailabilityWarning":
    "La búsqueda automática está esperando: {{reason}}",
  "nzb.queueAdditionalFile": "Encolar como archivo adicional",
  "nzb.noConsideredResults": "Ningún lanzamiento pasó el perfil de calidad.",
  "nzb.showScoringLog": "Mostrar registro de puntuación",
  "nzb.hideScoringLog": "Ocultar registro de puntuación",
  "nzb.score": "Puntuación",
  "nzb.recommended": "Recomendado",
  "nzb.size": "Tamaño",
  "nzb.scoringLog": "Registro de puntuación",
  "nzb.total": "Total",
  "media.posterAlt": "Póster de {{name}}",
  "activity.filterBarLabel": "Filtro de actividad de descargas",
  "activity.import": "Importación",
  "activity.activity": "Actividad",
  "media.posterCountdown.leavingToday": "Se va hoy",
  "media.posterCountdown.leavingTomorrow": "Se va mañana",
  "media.posterCountdown.leavingInDays": "Se va en {{count}} días",
  "media.posterCountdown.leavingInDays.one": "Se va en {{count}} día",
  "activity.history": "Historial",
  "activity.importFilter.pending": "Pendientes",
  "activity.importFilter.blocked": "Bloqueadas",
  "activity.importFilter.failed": "Fallidas",
  "activity.activityFilter.downloading": "Descargando",
  "activity.activityFilter.queued": "En cola",
  "activity.activityFilter.paused": "En pausa",
  "activity.activityFilter.postProcessing": "Posprocesamiento",
  "activity.activityFilter.seeding": "Sembrando",
  "activity.activityFilter.warning": "Advertencia",
  "activity.historyFilter.all": "Todo",
  "activity.scryerSubmitted": "Enviado por Scryer",
  "activity.selectAllImportItems":
    "Seleccionar todos los elementos de importación",
  "activity.selectImportItem": "Seleccionar elemento de importación",
  "activity.selectedImportCount": "{{count}} seleccionados",
  "activity.importEmpty": "No hay elementos de importación.",
  "activity.activityEmpty": "No hay descargas activas.",
  "activity.queueStale":
    "Los datos de la cola están desactualizados; se muestra la última actualización correcta.",
  "queue.title": "Título",
  "queue.client": "Cliente",
  "queue.status": "Estado",
  "queue.source": "Origen",
  "queue.progress": "Progreso",
  "queue.size": "Tamaño",
  "queue.state.queued": "En cola",
  "queue.state.downloading": "Descargando",
  "queue.state.verifying": "Verificando",
  "queue.state.repairing": "Reparando",
  "queue.state.extracting": "Extrayendo",
  "queue.state.postProcessing": "Post-procesamiento",
  "queue.state.paused": "Pausado",
  "queue.state.completed": "Completado",
  "queue.state.importedSeeding": "Importado · Sembrando",
  "queue.state.importing": "Importando",
  "queue.state.importPending": "Importación pendiente",
  "queue.state.waitingForDiskSpace": "Esperando espacio en disco",
  "activity.refreshTimedOut": "La actualización agotó el tiempo de espera",
  "activity.refreshBehind":
    "La actualización de la cola no llegó a la última novedad. Reintenta.",
  "activity.retry": "Reintentar",
  "activity.loadMore": "Cargar más",
  "activity.staleData":
    "Se muestra el último resultado correcto. La actualización falló.",
  "activity.countUnknown":
    "El recuento de importaciones que requieren atención aún no está disponible",
  "activity.runningJobs": "Tareas de larga duración: {{count}}",
  "activity.countStale":
    "El recuento de importaciones que requieren atención puede estar desactualizado",
  "queue.state.importBlocked": "Importación bloqueada",
  "queue.state.warning": "Advertencia",
  "queue.state.failed": "Fallido",
  "queue.state.ignored": "Ignorado",
  "queue.state.unknown": "Desconocido",
  "queue.manualImport": "Importar manualmente",
  "queue.manualImporting": "Añadiendo a la cola…",
  "queue.transfer.copying": "Copiando",
  "queue.transfer.extracting": "Extrayendo",
  "queue.transfer.finalizing": "Finalizando",
  "queue.manualImportQueued": "Importación manual en cola.",
  "queue.manualImportFailed": "Error en la importación manual.",
  "queue.manualImportMultipleEpisodes": "Varios episodios en este archivo",
  "queue.manualImportMultipleEpisodesLabel":
    "Asignar varios episodios a este archivo",
  "queue.manualImportApplySuggestions": "Aplicar sugerencias a todos",
  "queue.manualImportApplySuggestionsSelected":
    "Aplicar sugerencias a la selección",
  "queue.manualImportSelectAll": "Seleccionar todo",
  "queue.manualImportSelectNone": "No seleccionar nada",
  "queue.manualImportSelectInvert": "Invertir selección",
  "queue.manualImportSelectMatching": "Seleccionar coincidencias",
  "queue.manualImportSelectMatchingLabel": "El nombre de archivo contiene…",
  "queue.manualImportSelectedCount": "{{count}} seleccionados",
  "queue.manualImportSkipSelected": "Omitir selección",
  "queue.manualImportAssignSelected": "Asignar destino a la selección…",
  "queue.manualImportVerdict.UPGRADE": "Mejora",
  "queue.manualImportVerdict.EQUAL": "Misma calidad",
  "queue.manualImportVerdict.DOWNGRADE": "Empeora",
  "queue.manualImportVerdict.NO_CURRENT_FILE": "Archivo nuevo",
  "queue.manualImportVerdictEstimated": "estimado",
  "queue.removeFailed": "Error al eliminar",
  "queue.manualImportTooltip":
    "La importación manual está disponible para elementos de la cola que requieren atención.",
  "queue.releaseTitle": "Lanzamiento",
  "queue.blockReason": "Motivo del bloqueo",
  "queue.blockReasonFallbackUnassigned":
    "La importación automática no pudo identificar un título de la biblioteca. Asigne un título para continuar.",
  "queue.blockReasonFallbackEpisodic":
    "La importación automática no pudo determinar una asignación única de temporada y episodio. Abra Importación manual y asigne la temporada y el episodio correctos.",
  "queue.blockReasonFallbackReview":
    "La importación automática requiere revisión del operador. Abra Importación manual y confirme la asignación del archivo para continuar.",
  "queue.seeding.stateSeeding": "Sembrando",
  "queue.seeding.stateGoalMet": "Objetivo de siembra cumplido",
  "queue.seeding.stateHeldPrivate": "Sembrando · privado",
  "queue.seeding.stateNeverRemove": "Sembrando para siempre",
  "queue.seeding.ratio": "Ratio {{value}}",
  "queue.seeding.seedTime": "Sembrado {{value}}",
  "queue.seeding.private": "Tracker privado",
  "queue.seeding.privateTooltip":
    "Tracker privado. Scryer nunca quita este torrent del cliente por su cuenta a menos que se cumpla el objetivo de un perfil de siembra.",
  "queue.errorCode": "Código de error",
  "queue.showDetails": "Mostrar detalles",
  "queue.hideDetails": "Ocultar detalles",
  "queue.assignTitle": "Asignar título",
  "queue.reassignTitle": "Cambiar título",
  "queue.assignTitleTitle": "Asignar título de descarga",
  "queue.assignTitleDescription":
    "Elija el título de la biblioteca al que pertenece esta descarga bloqueada. Scryer volverá a verificar la importación después de la asignación.",
  "queue.assignTitlePlaceholder": "Buscar títulos…",
  "queue.assignTitleResults": "Títulos coincidentes",
  "queue.assignTitleEmpty": "No se encontraron títulos coincidentes.",
  "queue.assignTitleSearchHint": "Escribe el nombre de un título para buscar…",
  "queue.assignTitleQueued": "Título asignado. La importación será reevaluada.",
  "queue.assignTitleFailed": "No se pudo asignar el título.",
  "queue.assignTitleBeforeImport":
    "Asigne un título antes de iniciar la importación manual.",
  "queue.ignore": "Ignorar",
  "queue.dismissImportWarning": "Descartar advertencia y seguir sembrando",
  "queue.resumeImportTracking": "Reanudar el seguimiento de la importación",
  "queue.state.importDismissed": "Advertencia de importación descartada",
  "activity.importFilter.dismissed": "Advertencias descartadas",
  "queue.importTrackingFailed":
    "No se pudo cambiar el seguimiento de la importación.",
  "queue.importDismissedSuccess":
    "Advertencia descartada. La entrada del cliente de descarga, la siembra y los archivos no se modificaron. Búscala en Advertencias descartadas para reanudar el seguimiento.",
  "queue.importTrackingResumed":
    "Seguimiento de la importación reanudado. Siguen aplicándose las comprobaciones de importación normales.",
  "error.reason.INTEGRATION_IMPORT_TRACKING_STATE_NOT_ELIGIBLE":
    "Solo se puede descartar una importación bloqueada, y solo se puede reanudar una importación descartada. Actualiza la cola e inténtalo de nuevo.",
  "error.reason.INTEGRATION_DOWNLOAD_NOT_GRABBED":
    "Esta descarga no tiene historial de captura verificado de Scryer. No se añadió a la lista de bloqueo ni se eliminó, y no se solicitó ninguna búsqueda de reemplazo.",
  "error.reason.INTEGRATION_IMPORT_TRACKING_DOWNLOAD_CHANGED":
    "Este elemento del cliente pertenece ahora a otra descarga. Actualiza la cola e inténtalo de nuevo.",
  "error.reason.INTEGRATION_IMPORT_TRACKING_ALREADY_RESOLVED":
    "Esta descarga ya se importó, falló o se ignoró, así que su advertencia ya no puede cambiar.",
  "queue.ignoreSuccess": "Descarga ignorada.",
  "queue.ignoreFailed": "No se pudo ignorar la descarga.",
  "queue.releaseHeldSources": "Liberar fuentes retenidas",
  "queue.releaseHeldSourcesConfirmTitle": "¿Liberar fuentes retenidas?",
  "queue.releaseHeldSourcesConfirmDescription":
    "{{download}} en {{client}} terminó de importarse, pero sus fuentes siguen retenidas. Al liberarlas se quita la retención de cada importación de esta descarga. Las carpetas temporales de extracción solo se eliminan si cada vídeo que contienen se importó y nada más las usa.",
  "queue.releaseHeldSourcesClientRemoves":
    "{{client}} está configurado para eliminar las descargas completadas. Cuando Scryer confirme la importación, esta descarga y sus archivos se eliminarán del cliente de descargas.",
  "queue.releaseHeldSourcesClientKeeps":
    "{{client}} está configurado para conservar las descargas completadas, así que esta descarga permanecerá en el cliente de descargas.",
  "queue.releaseHeldSourcesSuccess": "Fuentes retenidas liberadas.",
  "queue.releaseHeldSourcesFailed":
    "No se pudieron liberar las fuentes retenidas.",
  "queue.releaseHeldSourcesReasonSubtitlesPending":
    "Las fuentes se conservan por subtítulos que aún requieren atención. Al liberarlas se deja de esperar y se borra la advertencia.",
  "queue.releaseHeldSourcesReasonSourceCleanupIncomplete":
    "Las fuentes se conservan porque no terminó la eliminación de los archivos que esta importación reemplazó.",
  "queue.releaseHeldSourcesReasonArchiveExtractionFailed":
    "La extracción de archivos falló para esta descarga y sus archivos comprimidos sin extraer nunca se importaron. Liberarla solo marca la descarga como importada, lo que permite que el cliente de descargas la elimine, si se demuestra que se importó cada archivo esperado; todo lo que nunca se importó se elimina con ella.",
  "queue.releaseHeldSourcesReasonUnknown":
    "Scryer no tiene registro de por qué se retienen estas fuentes. Liberarla solo marca la descarga como importada, lo que permite que el cliente de descargas la elimine, si se demuestra que se importó cada archivo esperado; todo lo que nunca se importó se elimina con ella.",
  "queue.releaseHeldSourcesTitles": "Esta liberación incluye: {{titles}}",
  "queue.releaseHeldSourcesClientRemovesAfterSeeding":
    "{{client}} elimina las descargas completadas cuando se cumplen sus requisitos de siembra. Cuando Scryer confirme la importación, esta descarga y sus archivos se eliminarán al terminar la siembra.",
  "queue.releaseHeldSourcesClientPolicyUnknown":
    "Scryer no pudo determinar qué hará {{client}} con esta descarga tras liberarla.",
  "queue.releaseHeldSourcesAwaitingImport":
    "Fuentes retenidas liberadas. La descarga no está importada por completo, así que volvió a importación y no se eliminó nada.",
  "queue.releaseHeldSourcesNotSettled":
    "Fuentes retenidas liberadas, pero no se pudo actualizar la descarga. Vuelve a liberarlas para terminar.",
  "queue.releaseHeldSourcesUnproven":
    "Fuentes retenidas liberadas, pero nada demuestra que se importara cada archivo de la descarga, así que no se marcó como importada ni se limpió nada. Importa el resto o elimínala tú mismo.",
  "queue.releaseHeldSourcesNotSettledNothingCleaned":
    "Fuentes retenidas liberadas, pero la descarga no se resolvió y no se limpió nada.",
  "queue.releaseHeldSourcesWorkspacesPreserved":
    "Se conservaron algunas carpetas temporales de extracción: {{reasons}}.",
  "queue.releaseHeldSourcesPreservedNotOwned":
    "no se pudo confirmar la propiedad",
  "queue.releaseHeldSourcesPreservedUnsafe": "contenido inesperado o ilegible",
  "queue.releaseHeldSourcesPreservedHoldsUnimportedVideo":
    "contiene un vídeo que nunca se importó",
  "queue.releaseHeldSourcesPreservedInUse": "otra importación aún lo necesita",
  "queue.releaseHeldSourcesPreservedUnverified":
    "no se pudieron confirmar los archivos importados",
  "queue.releaseHeldSourcesPreservedRemovalFailed": "falló la eliminación",
  "queue.releaseHeldSourcesPreservedDownloadNotImported":
    "no se confirmó que la descarga se importara",
  "queue.releaseHeldSourcesPreservedLookupIncomplete":
    "no se pudieron comprobar todas las carpetas",
  "queue.markFailedSearchAgain":
    "Bloquear, eliminar los datos y volver a buscar",
  "queue.markFailedOnly": "Bloquear y eliminar los datos",
  "queue.markFailedSearchSuccess":
    "Se solicitó el bloqueo y la eliminación de los datos; readquisición activada.",
  "queue.markFailedOnlySuccess":
    "Se solicitó el bloqueo y la eliminación de los datos sin readquisición.",
  "queue.markFailedFailed": "No se pudo marcar la descarga como fallida.",
  "queue.bulkIgnoreSuccess": "Se ignoraron {{count}} descargas.",
  "queue.bulkIgnorePartial":
    "Se ignoraron {{count}} descargas; {{failed}} fallaron.",
  "queue.bulkIgnoreFailed":
    "No se pudieron ignorar las descargas seleccionadas.",
  "queue.pause": "Pausar",
  "queue.pauseSuccess": "Descarga pausada.",
  "queue.pauseFailed": "Error al pausar la descarga.",
  "queue.resume": "Reanudar",
  "queue.resumeSuccess": "Descarga reanudada.",
  "queue.passwordRetryAccepted": "Contraseña actualizada y reintento aceptado.",
  "queue.passwordRetryRefused":
    "El cliente de descarga rechazó el reintento. La descarga se ha conservado.",
  "queue.passwordRetryUncertain":
    "El resultado del reintento es incierto. La descarga se conserva a la espera de la conciliación; no se ha enviado otro reintento.",
  "queue.passwordRetryFailed":
    "No se pudo iniciar el reintento con contraseña. Actualiza la tarea para comprobar su estado actual.",
  "queue.resumeFailed": "Error al reanudar la descarga.",
  "queue.deleting": "Eliminando…",
  "queue.deleteQueued": "Eliminación del descargador en cola.",
  "queue.deleteFailed": "Error al eliminar la descarga del descargador.",
  "queue.removeFromDownloader": "Eliminar del descargador",
  "queue.deleteConfirmTitle": "Eliminar del descargador",
  "queue.deleteConfirmDescription":
    "¿Eliminar esta descarga del descargador? Se ignorará cuando el descargador confirme la eliminación.",
  "queue.bulkDeleteQueued":
    "Eliminación del descargador en cola para {{count}} descargas.",
  "queue.bulkDeletePartial":
    "Eliminación en cola para {{count}} descargas; {{failed}} fallaron.",
  "queue.bulkDeleteFailed":
    "No se pudieron eliminar las descargas seleccionadas.",
  "queue.bulkDeleteConfirmTitle": "Quitar las seleccionadas del descargador",
  "queue.bulkDeleteConfirmDescription":
    "¿Quitar {{count}} descargas seleccionadas del descargador? Se ignorarán cuando la eliminación se complete.",
  "queue.manualUnavailableForResult":
    "La cola manual no está disponible para este resultado.",
  "queue.belowMinimumSeeders":
    "Muy pocos seeders para el mínimo de este indexador.",
  "importHistory.retry": "Reintentar importación",
  "importHistory.retryHelp":
    "Vuelve a evaluar los archivos descargados con la asignación y el perfil de calidad actuales. No vuelve a descargarlos.",
  "importHistory.retryWithPassword": "Reintentar importación con contraseña",
  "importHistory.passwordRequired": "Contraseña requerida",
  "importHistory.passwordPlaceholder": "Contraseña del archivo",
  "importHistory.showPassword": "Mostrar contraseña",
  "importHistory.hidePassword": "Ocultar contraseña",
  "importHistory.retrySuccess": "Reintento de importación iniciado",
  "system.title": "Estado del sistema",
  "system.diagnosticsBundle.download": "Descargar paquete de diagnóstico",
  "system.diagnosticsBundle.preparing": "Preparando el diagnóstico…",
  "system.diagnosticsBundle.helper":
    "Registros, métricas y un resumen de la configuración en un solo archivo para el mantenedor. El paquete se depura en la medida de lo posible y se puede compartir con seguridad en un ticket de Discord, pero no se recomienda compartirlo en issues de GitHub ni en canales públicos de Discord.",
  "system.diagnosticsBundle.failed":
    "No se pudo descargar el paquete de diagnóstico.",
  "system.diagnosticsBundle.refusal.authenticationRequired":
    "Vuelve a iniciar sesión para descargar el diagnóstico.",
  "system.diagnosticsBundle.refusal.permissionDenied":
    "Descargar el diagnóstico requiere el permiso de configuración del sistema.",
  "system.diagnosticsBundle.refusal.failed":
    "No se pudo generar el paquete de diagnóstico. Consulta el registro del servidor para más detalles.",
  "system.jobsTitle": "Tareas",
  "system.auditTitle": "Auditoría",
  "system.auditLoaded": "Registro de auditoría cargado.",
  "system.auditEmpty": "No se encontraron eventos de auditoría.",
  "system.auditTarget": "Objetivo",
  "system.auditStream": "Flujo",
  "system.loaded": "Estado del sistema cargado.",
  "system.notReady": "El servicio no está listo.",
  "system.serviceReady": "Servicio listo",
  "system.monitoredTitlesLabel": "Títulos monitorizados",
  "system.dbPathLabel": "Ruta de la BD",
  "system.totalTitlesLabel": "Total de títulos",
  "system.usersLabel": "Usuarios",
  "system.facetLabel": "Tipos",
  "system.recentEventSample": "Muestra de eventos recientes",
  "system.sourcesTitle": "Fuentes de datos",
  "system.sourcesSupport":
    "Si estos servicios ayudan a alimentar tu biblioteca, por favor considera apoyarlos con una donación si puedes.",
  "system.sourceTvdbName": "TheTVDB",
  "system.sourceTmdbName": "The Movie Database (TMDB)",
  "system.sourceMalName": "MyAnimeList",
  "system.sourceAniBridgeName": "AniBridge",
  "settings.knownUsers": "Usuarios conocidos",
  "settings.user": "Usuario",
  "settings.createUser": "Crear usuario",
  "settings.username": "Usuario",
  "settings.password": "Contraseña",
  "settings.passwordMinLengthError":
    "La contraseña debe tener al menos {{min}} caracteres.",
  "settings.permissions": "Permisos",
  "settings.noUsers": "No hay usuarios cargados.",
  "settings.temporaryPassword": "Contraseña temporal",
  "settings.resetPassword": "Restablecer contraseña",
  "settings.setTemporaryPassword": "Establecer contraseña temporal",
  "settings.temporaryPasswordHelp":
    "El usuario debe sustituir esta contraseña tras iniciar sesión localmente. Envíasela por un canal seguro independiente.",
  "settings.passwordChangeRequired": "Cambio de contraseña obligatorio",
  "settings.temporaryPasswordResetTitle":
    "¿Establecer una contraseña temporal?",
  "settings.temporaryPasswordResetDescription":
    "Esto revoca las sesiones activas de {{name}} y le obliga a elegir una contraseña nueva tras iniciar sesión localmente.",
  "settings.apiKey": "Clave API",
  "settings.existingIndexers": "Indexadores existentes",
  "settings.indexerProvider": "Proveedor",
  "settings.indexerInteractiveSearch": "Interactiva",
  "settings.indexerAutoSearch": "Automática",
  "settings.indexerStatus": "Estado",
  "settings.indexerDisabledUntil": "En espera {{time}}",
  "settings.indexerCoolingDownUntil": "En pausa · se reanuda {{time}}",
  "settings.indexerCoolingDownHelp":
    "El indexador pidió a Scryer que redujera el ritmo. La búsqueda se reanuda automáticamente.",
  "settings.indexerLastError": "Error {{time}}",
  "settings.indexerLastSearched": "Buscado {{time}}",
  "settings.indexerNoActivity": "Sin actividad",
  "settings.indexerSyncNow": "Sincronizar ahora",
  "settings.indexerUpdate": "Actualizar indexador",
  "settings.indexerCreate": "Crear indexador",
  "settings.indexerCreateNew": "Conectar un indexador",
  "settings.indexerManagedParentHint":
    "Las configuraciones principales de Prowlarr son solo de gestión. Los modos de búsqueda vienen de los indexadores secundarios sincronizados.",
  "settings.indexerConfirmDiscardTitle":
    "¿Descartar las ediciones actuales del indexador?",
  "settings.indexerConfirmDiscardDescription":
    "Se perderán las ediciones actuales del indexador.",
  "settings.indexerFilterPlaceholder": "Filtrar por tipo de proveedor",
  "settings.noIndexersFound": "No se encontraron indexadores.",
  "settings.indexerConfig": "Configuración del plugin",
  "settings.indexerDynamicFieldsLoading":
    "Cargando los campos de esta selección…",
  "settings.indexerDynamicFieldsError":
    "No se pudieron cargar los campos de esta selección: {{error}}",
  "settings.indexerLoginChallengeLoading":
    "Cargando la imagen de inicio de sesión…",
  "settings.indexerLoginChallengeImageAlt": "Imagen de inicio de sesión",
  "settings.indexerLoginChallengeError":
    "No se pudo cargar la imagen de inicio de sesión: {{error}}",
  "settings.indexerLoginChallengeRefresh": "Nueva imagen",
  "settings.indexerLoginChallengeRefusal.malformed":
    "No se pudo leer la imagen de inicio de sesión del plugin.",
  "settings.indexerLoginChallengeRefusal.kindUnsupported":
    "Este indexador pide un tipo de verificación de inicio de sesión que Scryer no puede mostrar.",
  "settings.indexerLoginChallengeRefusal.imageTypeUnsupported":
    "La imagen de inicio de sesión tiene un formato que Scryer no muestra.",
  "settings.indexerLoginChallengeRefusal.imageTooLarge":
    "La imagen de inicio de sesión es demasiado grande para mostrarla.",
  "settings.advancedConfig": "Avanzado",
  "settings.managedIndexerBadge": "Gestionado",
  "settings.managedByIndexer": "Gestionado por {{name}}",
  "settings.managedByParent": "Gestionado por el principal",
  "settings.managesIndexerCount": "Gestiona {{count}} indexadores",
  "settings.managedIndexerReadOnly":
    "Los indexadores gestionados los controla la sincronización de su principal y no se pueden editar directamente.",
  "settings.indexerRateLimits": "Límites de frecuencia",
  "settings.indexerDownloadClient": "Cliente de descarga",
  "settings.indexerDownloadClientLabel": "Cliente de descarga de {{name}}",
  "settings.indexerDownloadClientAutomatic": "Automático",
  "settings.indexerDownloadClientLoading": "Cargando clientes de descarga…",
  "settings.indexerDownloadClientLoadRetry":
    "Reintentar la carga de clientes de descarga",
  "settings.indexerDownloadClientCatalogStale":
    "Las opciones de clientes de descarga pueden estar desactualizadas.",
  "settings.indexerDownloadClientSelectionInvalid":
    "Elige Automático o un cliente de descarga compatible con este indexador.",
  "settings.indexerDownloadClientNotApplicable": "No aplicable",
  "settings.indexerDownloadClientDisabled": "Desactivado",
  "settings.indexerDownloadClientDisabledWarning":
    "{{name}} está desactivado. Las capturas fallarán hasta que se active.",
  "settings.indexerDownloadClientChooseAutomatic": "Elegir Automático",
  "settings.indexerDownloadClientInvalidOption": "No válido: {{name}}",
  "settings.indexerDownloadClientInvalidMissing":
    "Falta el cliente de descarga asignado. Elige un cliente válido o Automático.",
  "settings.indexerDownloadClientInvalidIncompatible":
    "El cliente de descarga asignado no es compatible con este indexador.",
  "settings.indexerDownloadClientInvalidUnavailable":
    "El cliente de descarga asignado no está disponible. Elige un cliente válido o Automático.",
  "settings.downloadClientDeleteConfirmDescription":
    "¿Eliminar {{name}}? Los indexadores asignados a él volverán a Automático.",
  "settings.mfa": "MFA",
  "settings.passkey": "Llave de acceso",
  "settings.setUp": "Configurado",
  "settings.notSetUp": "Sin configurar",
  "settings.resetMfa": "Restablecer factores de autenticación",
  "settings.resetMfaConfirm":
    "¿Restablecer los factores de autenticación de {{name}}? Se revocarán todas las sesiones activas y los factores de autenticación registrados. Necesitará de nuevo sus credenciales principales. Si la política de inicio de sesión exige MFA, tendrá que registrar una nueva llave de acceso o un autenticador; si no, su próximo inicio de sesión con contraseña funcionará sin registro.",
  "settings.loginEnabled": "Inicio de sesión activado",
  "settings.loginDisabled": "Inicio de sesión desactivado",
  "settings.accountOrigin.scryer": "Cuenta de Scryer",
  "settings.accountOrigin.mediaServerLogin":
    "Creada por el inicio de sesión con {{provider}}",
  "settings.accountOrigin.mediaServerLoginUnknown":
    "Creada por el inicio de sesión con el servidor multimedia",
  "settings.linkedMediaServer": "Vinculada a {{provider}}",
  "settings.enableLogin": "Activar inicio de sesión",
  "settings.disableLogin": "Desactivar inicio de sesión",
  "settings.disableLoginConfirm":
    "¿Desactivar el inicio de sesión de {{name}}? Sus credenciales y factores se conservarán, pero se revocarán las sesiones existentes.",
  "settings.rules": "Reglas personalizadas",
  "settings.noRulesFound": "No hay reglas personalizadas configuradas.",
  "settings.trashPacksTitle": "Packs de idioma de TRaSH Guides",
  "settings.trashPacksHelp":
    "Packs de solo puntuación derivados de TRaSH Guides. Selecciona un pack para aplicar su política de idioma predefinida.",
  "settings.trashPackFrenchConflict":
    "«{{name}}» ya está activado. Desactívalo antes de activar otro pack francés.",
  "settings.ruleCreate": "Crear regla",
  "settings.ruleCreateNew": "Crear nueva regla",
  "settings.ruleCopyAsCustom": "Copiar como regla personalizada",
  "settings.ruleUpdate": "Actualizar regla",
  "settings.ruleApplyTemplate": "Aplicar plantilla",
  "settings.ruleConfirmDiscardTitle":
    "¿Descartar las ediciones actuales de la regla?",
  "settings.ruleConfirmDiscardDescription":
    "Se perderán las ediciones actuales de la regla.",
  "settings.ruleDescription": "Descripción",
  "settings.ruleRegoSource": "Código Rego",
  "settings.ruleAppliedFacets": "Tipos aplicados",
  "settings.ruleAppliedFacetsHelp":
    "Dejar vacío para aplicar a todos los tipos de medios.",
  "settings.ruleValidating": "Validando…",
  "settings.ruleValid": "La regla es válida.",
  "settings.ruleValidationRequired":
    "El nombre y el código Rego son obligatorios.",
  "settings.ruleLibrary": "Biblioteca de reglas",
  "settings.ruleLibraryDescription":
    "Reglas predefinidas que puedes añadir con un clic. Selecciona una plantilla para rellenar el editor.",
  "settings.ruleLibraryAll": "Todas",
  "settings.scoringNavRules": "Reglas",
  "settings.scoringNavCommunity": "Comunidad",
  "settings.communityRulePacks": "Paquetes de reglas disponibles",
  "settings.communityRulePacksAllInstalled":
    "Todos los paquetes de reglas de la comunidad ya están instalados.",
  "settings.rulePackAuthor": "Autor",
  "settings.rulePackInstall": "Instalar",
  "settings.rulePackInstalling": "Instalando…",
  "settings.rulePackTagFilter": "Filtro de etiquetas",
  "settings.rulePackTagFilterAll": "Todos los títulos",
  "settings.ruleLibraryCommunityEmpty":
    "No hay paquetes de reglas comunitarias disponibles. Actualice el registro de complementos para buscar nuevos paquetes.",
  "settings.arrImportAction": "Importar desde Arr",
  "settings.ruleAiPrompt": "Prompt de IA",
  "settings.ruleAiPromptTitle": "Crear una regla con IA",
  "settings.ruleAiPromptDescription":
    "Describe el resultado que quieres y copia el prompt en un asistente de IA.",
  "settings.ruleAiPromptOutcome": "Resultado deseado",
  "settings.ruleAiPromptOutcomePlaceholder":
    "Por ejemplo: da 100 puntos a los lanzamientos con audio en japonés.",
  "settings.ruleAiPromptCopy": "Copiar prompt",
  "settings.ruleAiPromptCopied": "Copiado",
  "settings.arrImportTitle": "Importar formatos personalizados de Arr",
  "settings.arrImportSource": "Aplicación de origen",
  "settings.arrImportJson": "JSON de formatos personalizados",
  "settings.arrImportJsonPlaceholder":
    "Pega un formato personalizado o un array de formatos personalizados.",
  "settings.arrImportReviewAction": "Revisar formatos",
  "settings.arrImportReview":
    "{{count}} formato(s) personalizado(s) listos para traducir",
  "settings.arrImportNoFormats":
    "No se encontró ningún formato personalizado válido en este JSON.",
  "settings.arrImportInvalidJson":
    "Pega un JSON válido exportado por Sonarr o Radarr.",
  "settings.arrImportRefusalTooLarge":
    "Pega como máximo {{maxBytes}} bytes de JSON.",
  "settings.arrImportRefusalEmpty": "Pega al menos un formato personalizado.",
  "settings.arrImportRefusalTooMany":
    "Pega como máximo {{maxFormats}} formatos personalizados a la vez.",
  "settings.arrImportReviewFailed":
    "No se pudieron revisar estos formatos personalizados.",
  "settings.arrImportScore": "Puntuación",
  "settings.arrImportScoreRequired":
    "Introduce una puntuación entera para {{name}} antes de traducir.",
  "settings.arrImportSuggestedScore": "Puntuación sugerida: {{score}}.",
  "settings.arrImportUseSuggestion": "Usar la sugerencia",
  "settings.arrImportScoreReasonExported":
    "Usa la puntuación incluida en la exportación.",
  "settings.arrImportScoreReasonDefault":
    "Usa la puntuación predeterminada de la exportación; abajo hay otras opciones de perfil.",
  "settings.arrImportScoreReasonPreference":
    "El nombre del formato expresa una preferencia.",
  "settings.arrImportScoreReasonPenalty":
    "El nombre del formato identifica algo no deseado.",
  "settings.arrImportScoreReasonExtras":
    "El formato parece identificar extras o muestras.",
  "settings.arrImportAmbiguousScore":
    "Este formato tiene más de una puntuación sugerida. Elige la puntuación que quieres aplicar.",
  "settings.arrImportTranslate": "Traducir a Rego",
  "settings.arrImportTranslationFailed":
    "La traducción falló. El JSON que pegaste sigue disponible para revisarlo o reintentar.",
  "settings.arrImportResultSummary":
    "{{translated}} traducidos; {{disabled}} desactivados para reparación manual.",
  "settings.arrImportDraftName": "Formatos personalizados de Arr importados",
  "settings.arrImportDraftDescription":
    "Importado desde JSON de formatos personalizados de Arr.",
  "settings.arrImportDiagnostics": "Notas de traducción",
  "settings.arrImportApply": "Usar el borrador importado",
  "settings.arrImportDialogDescription":
    "Importa formatos personalizados de Sonarr o Radarr como reglas de puntuación.",
  "settings.arrImportTabConnect": "Conectar",
  "settings.arrImportTabPaste": "Pegar JSON",
  "settings.arrImportBaseUrl": "URL base",
  "settings.arrImportApiKey": "Clave de API",
  "settings.arrImportStart": "Iniciar importación",
  "settings.arrImportStartAnother": "Importar de nuevo",
  "settings.arrImportRunning": "Importando formatos personalizados…",
  "settings.arrImportRunFailed":
    "La importación se detuvo antes de poder guardar ninguna regla.",
  "settings.arrImportCounts":
    "{{total}} formatos personalizados: {{saved}} guardados, {{review}} por revisar, {{skipped}} omitidos, {{failed}} fallidos",
  "settings.arrImportStateSaved": "Guardado, desactivado",
  "settings.arrImportStateNeedsReview":
    "Guardado, desactivado, requiere revisión",
  "settings.arrImportStateSavedFailedTranslation": "Guardado sin traducción",
  "settings.arrImportStateSkipped": "Ya existe, omitido",
  "settings.arrImportStatePending": "Pendiente",
  "settings.arrImportStateFailed": "No importado",
  "settings.arrImportUnmatchedProfiles":
    "Perfiles de calidad sin un perfil de Scryer con el mismo nombre: {{names}}",
  "settings.arrImportDuplicateProfiles":
    "Nombres de perfiles de calidad que el origen repite con puntuaciones distintas: {{names}}",
  "settings.arrImportDiagnosticAt": "{{message}} ({{location}})",
  "settings.maintainerrImportAction": "Migrar desde Maintainerr",
  "settings.maintainerrImportTitle": "Migrar desde Maintainerr",
  "settings.maintainerrImportDescription":
    "Scryer lee los grupos de reglas de un Maintainerr en ejecución y guarda cada uno como una regla de ciclo de vida.",
  "settings.maintainerrImportBaseUrl": "URL de Maintainerr",
  "settings.maintainerrImportStart": "Iniciar importación",
  "settings.maintainerrImportStartAnother": "Importar de nuevo",
  "settings.maintainerrImportRunning": "Importando grupos de reglas…",
  "settings.maintainerrImportRunningCount":
    "Importando grupos de reglas… {{done}} de {{total}}",
  "settings.maintainerrImportRunFailed":
    "La importación se detuvo antes de guardar todos los grupos de reglas.",
  "settings.maintainerrImportCounts":
    "{{total}} grupo(s) de reglas: {{saved}} guardados, {{untranslated}} guardados sin traducir, {{skipped}} omitidos, {{failed}} no importados",
  "settings.maintainerrImportStateSaved": "Guardado, desactivado",
  "settings.maintainerrImportStateSavedFailedTranslation":
    "Guardado sin traducir, desactivado",
  "settings.maintainerrImportStateSkipped": "Ya existe, omitido",
  "settings.maintainerrImportStatePending": "Pendiente",
  "settings.maintainerrImportStateFailed": "No importado",
  "settings.maintainerrImportSeverityError": "No traducido",
  "settings.maintainerrImportSeverityWarning": "Revisar",
  "settings.maintainerrImportDiagnostic": "{{severity}}: {{message}}",
  "settings.maintainerrImportDiagnosticAtRule":
    "{{severity}}: {{message}} (regla {{rule}})",
  "settings.maintainerrImportCode.groupInvalid":
    "Las reglas del grupo, tal como las combina Maintainerr, nunca pueden coincidir.",
  "settings.maintainerrImportCode.groupRulesDisabled":
    "El grupo no usa reglas.",
  "settings.maintainerrImportCode.groupRulesEmpty": "El grupo no tiene reglas.",
  "settings.maintainerrImportCode.groupRulesTooMany":
    "El grupo tiene más reglas de las que caben en una regla de ciclo de vida.",
  "settings.maintainerrImportCode.groupMediaTypeUnsupported":
    "El tipo de contenido del grupo no es uno sobre el que actúe Scryer.",
  "settings.maintainerrImportCode.ruleInvalid": "Una regla está mal formada.",
  "settings.maintainerrImportCode.ruleSecondValueMissing":
    "Una regla se compara con otra propiedad que falta.",
  "settings.maintainerrImportCode.ruleUsernameMissing":
    "Una regla por usuario no indica ningún usuario.",
  "settings.maintainerrImportCode.applicationUnknown":
    "Una regla lee una aplicación que Maintainerr no lista, normalmente una a la que no está conectado.",
  "settings.maintainerrImportCode.propertyUnknown":
    "Una regla lee una propiedad que Maintainerr no lista.",
  "settings.maintainerrImportCode.propertyUnmapped":
    "Una regla lee una propiedad para la que Scryer no tiene un dato equivalente.",
  "settings.maintainerrImportCode.propertyCollectionUnsupported":
    "Una regla lee colecciones, listas de reproducción o etiquetas del servidor multimedia.",
  "settings.maintainerrImportCode.propertyLevelUnsupported":
    "Una regla lee una propiedad que Scryer solo tiene para otro tipo de contenido.",
  "settings.maintainerrImportCode.comparatorUnsupported":
    "La comparación de una regla no se puede expresar exactamente en Scryer.",
  "settings.maintainerrImportCode.comparatorDateEqualityUnsupported":
    "Una regla compara fechas por igualdad, lo que depende de la zona horaria de Maintainerr.",
  "settings.maintainerrImportCode.comparatorPartialListWidens":
    "Una regla lee una lista de la que Scryer solo tiene una parte, de forma que podría coincidir con títulos con los que Maintainerr no coincidiría.",
  "settings.maintainerrImportCode.comparatorAbsenceWidens":
    "Una regla coincide cuando falta un valor, y a Scryer le puede faltar donde Maintainerr lo tiene.",
  "settings.maintainerrImportCode.comparatorDateDriftWidens":
    "Una regla compara una fecha que Scryer puede registrar de forma distinta a Maintainerr, en un sentido que podría coincidir con títulos con los que Maintainerr no coincidiría.",
  "settings.maintainerrImportCode.usernameUnknownWidens":
    "Una regla indica un usuario que no se llama como ningún usuario de Scryer, y coincidiría con todos los títulos sin reproducciones suyas.",
  "settings.maintainerrImportCode.scopeAllLibraries":
    "El grupo se aplica a una biblioteca del servidor multimedia en Maintainerr; la regla importada se aplica a todas las bibliotecas de Scryer.",
  "settings.maintainerrImportCode.customValueInvalid":
    "El valor de una regla no se puede leer como lo lee Maintainerr.",
  "settings.maintainerrImportCode.actionMissing": "El grupo no tiene acción.",
  "settings.maintainerrImportCode.actionUnsupported":
    "La acción del grupo no tiene equivalente en Scryer para su tipo de contenido.",
  "settings.maintainerrImportCode.qualityProfileUnresolved":
    "El perfil de calidad del grupo no es uno que liste Sonarr o Radarr.",
  "settings.maintainerrImportCode.qualityProfileNotInScryer":
    "Ningún perfil de calidad de Scryer tiene el nombre del perfil de calidad del grupo.",
  "settings.maintainerrImportCode.sourceTooLarge":
    "La regla traducida es más grande de lo que puede ser una regla de ciclo de vida.",
  "settings.maintainerrImportCode.sourceInvalid":
    "La regla traducida no superó la validación de reglas de ciclo de vida.",
  "settings.maintainerrImportCode.usernameUnknown":
    "Una regla indica un usuario que no se llama como ningún usuario de Scryer, así que no coincide con nada para ese usuario.",
  "settings.maintainerrImportCode.factApproximate":
    "Una regla lee un dato de Scryer que difiere ligeramente del de Maintainerr.",
  "settings.maintainerrImportCode.actionApproximate":
    "La acción del grupo se asigna a acciones de Scryer que difieren ligeramente de las de Maintainerr.",
  "settings.arrImportDiagnosticAtCondition":
    "{{message}} (condición {{number}})",
  "settings.refTitle": "Referencia del contexto de entrada",
  "settings.refSubtitle":
    "Haz clic para ampliar la referencia completa de todos los campos disponibles para tus reglas Rego.",
  "settings.refIntro":
    "Cada regla recibe un objeto input con cinco documentos de nivel superior. Tu código Rego accede a ellos mediante input.release, input.profile, input.context, input.builtin_score e input.file. input.file es null cuando se puntúa un resultado de indexador, y se rellena siempre que se ha analizado el propio archivo: en la comprobación de importación tras la descarga y cuando se vuelve a puntuar un archivo que ya está en la biblioteca.",
  "settings.refColField": "Campo",
  "settings.refColType": "Tipo",
  "settings.refColDescription": "Descripción",
  "settings.refColFunction": "Función",
  "settings.refColReturns": "Devuelve",
  "settings.refSectionRelease": "— Metadatos del lanzamiento analizados",
  "settings.refReleaseRawTitle":
    "Título original sin analizar del lanzamiento, tal como lo da el indexador",
  "settings.refReleaseQuality":
    "Nivel de calidad detectado, en minúsculas (p. ej. 2160p, 1080p, 720p)",
  "settings.refReleaseSource":
    "Origen del contenido según el nombre (p. ej. WEB-DL, WEBRip, BluRay, HDTV). scryer.normalize_source da la forma en mayúsculas (WEBDL, WEBRIP, BLURAY)",
  "settings.refReleaseVideoCodec": "Códec de vídeo (p. ej. H.265, H.264, AV1)",
  "settings.refReleaseAudio":
    "Códec de audio principal (p. ej. DDP, AAC, TRUEHD, DTSMA)",
  "settings.refReleaseAudioCodecs":
    "Todos los códecs de audio detectados, como array",
  "settings.refReleaseNormalizedTokens":
    "Tokens normalizados y ordenados que produce el analizador de lanzamientos",
  "settings.refReleaseAudioChannels":
    "Configuración de canales de audio (p. ej. 5.1, 7.1, 2.0)",
  "settings.refReleaseLangsAudio":
    "Códigos de idioma de audio ISO 639-3 (p. ej. eng, jpn). Incluye los idiomas que informó el listado del indexador, fijados cuando se capturó el lanzamiento, y los idiomas que deduce Scryer: un marcador dual-audio o MULTi añade el idioma original del título (y eng cuando no se indica ningún idioma), y un lanzamiento sin etiquetar añade el idioma original cuando el perfil exige idiomas de audio. Los archivos escaneados, adoptados o importados antes de que se guardaran instantáneas de listados solo aportan lo que muestran el nombre y el archivo",
  "settings.refReleaseIndexerLanguages":
    "Códigos de idioma de audio ISO 639-3 que informó el propio listado del indexador, fijados cuando se capturó el lanzamiento. Nunca se deducen del nombre ni del título; vacío cuando el indexador no dijo nada",
  "settings.refReleaseLangsSub": "Códigos de idioma de subtítulos ISO 639-3",
  "settings.refReleaseIsDualAudio":
    "True cuando el nombre del lanzamiento lleva un marcador dual-audio",
  "settings.refReleaseIsAtmos": "True cuando hay audio Dolby Atmos",
  "settings.refReleaseIsDV": "True cuando se detectan metadatos Dolby Vision",
  "settings.refReleaseHasHdrFallback":
    "True cuando el analizador de lanzamientos detecta una capa HDR de respaldo",
  "settings.refReleaseDetectedHdr": "True cuando se detecta HDR (no DV)",
  "settings.refReleaseIsRemux":
    "True para un remux completo (sin transcodificar)",
  "settings.refReleaseIsBdDisk": "True para origen en disco Blu-ray",
  "settings.refReleaseStereoscopy":
    "Presentación que declara el nombre del lanzamiento; null significa desconocida",
  "settings.refSectionStereoscopy": "— Presentación estereoscópica",
  "settings.refStereoPresentation":
    "two_d, three_d o mixed_2d_3d; son declaraciones del nombre, no propiedades verificadas del flujo",
  "settings.refStereoLayout":
    "side_by_side, top_bottom, frame_sequential, row_interleaved, column_interleaved, checkerboard o anaglyph; null cuando no se especifica, es contradictorio o es mixto",
  "settings.refStereoSampling":
    "half o full para side-by-side o top/bottom; null cuando se desconoce",
  "settings.refStereoEncoding":
    "mvc cuando lo corrobora explícitamente un marcador 3D; null cuando se desconoce",
  "settings.refReleaseStereoscopyTokens":
    "Tokens estéreo canónicos: stereo:two_d, stereo:three_d, stereo:mixed_2d_3d, stereo:has_3d, stereo:layout:<layout>, stereo:sampling:half/full, stereo:encoding:mvc y stereo:<field>_conflict. Vacío significa desconocido. Los normalized_tokens sin procesar conservan su significado original.",
  "settings.refReleaseRevision":
    "Revisión numérica del lanzamiento: 0 para el original, 1 para PROPER/REPACK/RERIP, 2 para REPACK2, etc.",
  "settings.refReleaseIsProper":
    "True cuando el lanzamiento está etiquetado como Proper",
  "settings.refReleaseIsRepack":
    "True cuando el lanzamiento está etiquetado como Repack",
  "settings.refReleaseIsAiEnhanced":
    "True cuando el analizador detectó un marcador de codificación mejorada con IA",
  "settings.refReleaseIsHardcodedSubs":
    "True cuando se detectan subtítulos incrustados en el nombre del lanzamiento",
  "settings.refReleaseIsPasswordProtected":
    "True cuando el listado del indexador marcó el lanzamiento como protegido con contraseña. Es un dato del listado del indexador fijado cuando se capturó el lanzamiento; null cuando el indexador no lo indicó, y null para archivos escaneados, adoptados o importados antes de que se guardaran instantáneas de listados",
  "settings.refReleaseIsHdr10Plus":
    "True cuando se detecta HDR10+ en los metadatos del lanzamiento",
  "settings.refReleaseIsHlg":
    "True cuando se detecta HLG en los metadatos del lanzamiento",
  "settings.refReleaseIs10Bit":
    "True cuando se detecta vídeo de 10 bits en los metadatos del lanzamiento",
  "settings.refReleaseIsUncensored":
    "True cuando el lanzamiento está etiquetado como sin censura",
  "settings.refReleaseIsDubsOnly":
    "True cuando el lanzamiento está etiquetado como solo doblaje",
  "settings.refReleaseHasReleaseGroup":
    "True cuando se analizó un grupo de lanzamiento no vacío",
  "settings.refReleaseIsObfuscated":
    "True cuando el nombre del lanzamiento parece ofuscado",
  "settings.refReleaseIsRetagged":
    "True cuando el nombre del lanzamiento parece reetiquetado o republicado",
  "settings.refReleaseStreamingService":
    "Etiqueta del servicio de streaming detectado, si existe",
  "settings.refReleaseEdition":
    "Etiqueta de edición como extended, IMAX o criterion",
  "settings.refReleaseAnimeVersion":
    "Número de versión de anime como v2 o v3, si existe",
  "settings.refReleaseEpisodeReleaseType":
    "Tipo de empaquetado de episodios como single_episode, multi_episode, season_pack o unknown",
  "settings.refReleaseIsSeasonPack":
    "True cuando el lanzamiento parece contener un paquete de temporada completo o parcial",
  "settings.refReleaseIsMultiEpisode":
    "True cuando el lanzamiento parece contener varios episodios",
  "settings.refReleaseGroup":
    "Nombre del grupo de lanzamiento o de quien lo subió",
  "settings.refReleaseYear": "Año del lanzamiento",
  "settings.refReleaseParseConf":
    "Puntuación de confianza del análisis (de 0.0 a 1.0)",
  "settings.refReleaseSizeBytes":
    "Tamaño del archivo en bytes (usa scryer.size_gib() para convertirlo)",
  "settings.refReleaseAgeDays":
    "Días completos desde la hora de publicación del indexador hasta que se capturó el lanzamiento. Es un dato del listado del indexador fijado en la captura: la antigüedad al capturar, que no cambia después. Un lanzamiento aún no capturado se data con el momento actual. Null cuando se desconoce la hora de publicación, y null para archivos escaneados, adoptados o importados antes de que se guardaran instantáneas de listados",
  "settings.refReleaseThumbsUp":
    "Votos positivos del indexador. Es un dato del listado del indexador fijado cuando se capturó el lanzamiento; null cuando el indexador no informó de votos, y null para archivos escaneados, adoptados o importados antes de que se guardaran instantáneas de listados",
  "settings.refReleaseThumbsDown":
    "Votos negativos del indexador. Es un dato del listado del indexador fijado cuando se capturó el lanzamiento; null cuando el indexador no informó de votos, y null para archivos escaneados, adoptados o importados antes de que se guardaran instantáneas de listados",
  "settings.refReleaseExtra":
    "Atributos del listado específicos del indexador (valores simples y listas de valores), legibles como input.release.extra.<key>. Son datos del listado del indexador fijados cuando se capturó el lanzamiento; un objeto vacío para archivos escaneados, adoptados o importados antes de que se guardaran instantáneas de listados, así que toda consulta input.release.extra.<key> es undefined (no null) y una comparación como == null no coincide",
  "settings.refReleaseProtocol":
    "Protocolo de descarga: usenet, torrent o http; null cuando se desconoce. Se fija desde el listado para la importación y las repuntuaciones posteriores. Los archivos históricos siguen siendo desconocidos salvo que su listado conservara los metadatos del protocolo.",
  "settings.ruleTestListingProtocol": "Protocolo de descarga",
  "settings.ruleTestModeLabel": "Qué probar",
  "settings.ruleTestModeRelease": "Nombre del lanzamiento",
  "settings.ruleTestModeStoredFile": "Probar un archivo guardado",
  "settings.ruleTestStoredFile": "Archivo guardado",
  "settings.ruleTestStoredFileHelp":
    "Se puntúa con el tamaño propio del archivo y los datos del listado del indexador fijados cuando se capturó.",
  "settings.ruleTestStoredFileSelectTitle":
    "Selecciona primero un título de la biblioteca",
  "settings.ruleTestStoredFileLoading": "Cargando archivos…",
  "settings.ruleTestStoredFilePlaceholder": "Selecciona un archivo",
  "settings.ruleTestStoredFileNone":
    "No hay archivos para este título o episodio",
  "settings.ruleTestStoredFileFilter": "Filtrar archivos",
  "settings.ruleTestStoredFileLoadFailed":
    "No se pudieron cargar los archivos de este título.",
  "settings.ruleTestListingFacts": "Datos del listado",
  "settings.ruleTestListingFactsHelp":
    "Datos opcionales del listado del indexador. Lo que quede vacío es desconocido (null) para las reglas. La antigüedad del lanzamiento se calcula desde su hora de publicación hasta ahora.",
  "settings.ruleTestListingPublishedAt": "Publicado el",
  "settings.ruleTestListingPublishedAtPlaceholder":
    "2024-01-31, 2024-01-31T12:00:00Z o Wed, 31 Jan 2024 12:00:00 +0000",
  "settings.ruleTestListingThumbsUp": "Votos positivos",
  "settings.ruleTestListingThumbsDown": "Votos negativos",
  "settings.ruleTestListingPasswordProtected": "Protegido con contraseña",
  "settings.ruleTestListingUnknown": "Desconocido",
  "settings.ruleTestListingYes": "Sí",
  "settings.ruleTestListingNo": "No",
  "settings.ruleTestListingIndexerLanguages":
    "Idiomas del indexador (separados por comas)",
  "settings.ruleTestListingExtra": "Atributos adicionales (objeto JSON)",
  "settings.ruleTestListingPublishedAtInvalid":
    "Publicado el debe ser una fecha (2024-01-31), una hora RFC 3339 con segundos y zona (2024-01-31T12:00:00Z) o una fecha RFC 2822 (Wed, 31 Jan 2024 12:00:00 +0000).",
  "settings.ruleTestListingVotesInvalid":
    "Los votos deben ser números enteros iguales o mayores que cero.",
  "settings.ruleTestListingExtraInvalid":
    "Los atributos adicionales deben ser un objeto JSON.",
  "settings.ruleTestResultRelease": "Lanzamiento puntuado",
  "settings.ruleTestResultListingUnknown":
    "Datos del listado desconocidos: este archivo se escaneó, adoptó o importó antes de que se guardaran instantáneas de listados, así que todos los datos del listado son null para las reglas.",
  "settings.ruleTestResultAgeDays": "Antigüedad (días)",
  "settings.ruleTestResultAgeAtGrab": "{{days}} al capturar",
  "settings.ruleTestResultCapturedAt": "Registrado",
  "settings.refSectionProfile": "— Configuración del perfil de calidad activo",
  "settings.refProfileId": "Identificador único del perfil",
  "settings.refProfileName": "Nombre visible del perfil",
  "settings.refProfileMain":
    "Si este es el perfil de calidad principal del título; false para un perfil de calidad añadido",
  "settings.refProfileQualityTiers":
    "Lista ordenada de niveles de calidad aceptables",
  "settings.refProfileArchivalQuality":
    "Nivel de calidad más alto que se considera de archivo",
  "settings.refProfileAllowUnknown": "Si se aceptan calidades no reconocidas",
  "settings.refProfileSourceAllow":
    "Orígenes permitidos (vacío significa que se permiten todos)",
  "settings.refProfileSourceBlock": "Orígenes bloqueados",
  "settings.refProfileVCodecAllow":
    "Códecs de vídeo permitidos (vacío significa que se permiten todos)",
  "settings.refProfileVCodecBlock": "Códecs de vídeo bloqueados",
  "settings.refProfileACodecAllow":
    "Códecs de audio permitidos (vacío significa que se permiten todos)",
  "settings.refProfileACodecBlock": "Códecs de audio bloqueados",
  "settings.refProfileAtmosPreferred":
    "El perfil prefiere Dolby Atmos cuando está disponible",
  "settings.refProfileDVAllowed": "Se aceptan lanzamientos Dolby Vision",
  "settings.refProfileHdrAllowed": "Se aceptan lanzamientos HDR",
  "settings.refProfilePreferRemux":
    "El perfil prefiere lanzamientos remux completos",
  "settings.refProfileAllowBdDisk": "Se aceptan orígenes en disco Blu-ray",
  "settings.refProfileAllowUpgrades":
    "Se permite mejorar los archivos existentes",
  "settings.refProfilePreferDualAudio":
    "El perfil prefiere lanzamientos dual-audio",
  "settings.refProfileRequiredLangs":
    "Idiomas de audio obligatorios (códigos ISO 639-3)",
  "settings.refProfileScoringPersona":
    "Perfil de puntuación resuelto: balanced, audiophile, efficient o compatible",
  "settings.refProfileScoringOverrides":
    "Opciones explícitas del perfil; null deja sin cambiar el valor predeterminado del perfil de puntuación",
  "settings.refSectionScoringOverrides": "— Anulaciones de puntuación",
  "settings.refOverrideX265":
    "Permitir HEVC no 4K; null hereda el valor predeterminado del perfil de puntuación",
  "settings.refOverrideDolbyVision":
    "Rechazar Dolby Vision sin respaldo; null hereda el valor predeterminado del perfil de puntuación",
  "settings.refOverrideCompact":
    "Preferir codificaciones compactas; null hereda el valor predeterminado del perfil de puntuación",
  "settings.refOverrideLossless":
    "Preferir audio sin pérdida; null hereda el valor predeterminado del perfil de puntuación",
  "settings.refOverrideUpscaled":
    "Penalizar lanzamientos reescalados; null hereda el valor predeterminado del perfil de puntuación",
  "settings.refCtxCoverageTotalRuntime":
    "Duración combinada en minutos de lo que cubre el lanzamiento, cuando se conoce",
  "settings.refCtxCoverageMemberRuntime":
    "Duración en minutos de un miembro cubierto, cuando se conoce",
  "settings.refCtxCoverageMemberCount":
    "Número de miembros cubiertos, cuando se conoce",
  "settings.refSectionContext": "— Contexto del título y de la búsqueda",
  "settings.refCtxTitleId":
    "Id interno del título en Scryer cuando ya se conoce un título concreto",
  "settings.refCtxLibraryName":
    "Nombre de la biblioteca resuelta cuando la evaluación se limita a una biblioteca concreta",
  "settings.refCtxMediaType":
    "Tipo de contenido que se evalúa, normalmente movie, series o anime",
  "settings.refCtxCategory":
    "Pista de categoría usada para la puntuación y la evaluación de reglas",
  "settings.refCtxOriginalLanguage":
    "Idioma original normalizado del título, cuando lo aportan los metadatos",
  "settings.refCtxOriginalCountry":
    "País original normalizado del título, cuando lo aportan los metadatos",
  "settings.refCtxInferredOriginalAudioLanguage":
    "Idioma de audio original normalizado deducido para lanzamientos sin etiquetar",
  "settings.refCtxTags":
    "Etiquetas definidas por el usuario en el título, en minúsculas, del registro de etiquetas que mantiene un administrador en Ajustes; se excluyen las entradas de ajustes reservadas scryer:",
  "settings.refCtxHasExisting":
    "True cuando un archivo ya ocupa este hueco. Solo se establece en la comprobación de importación tras la descarga; siempre false cuando se puntúa un resultado de indexador",
  "settings.refCtxExistingScore":
    "Puntuación completa del archivo que ya ocupa el hueco, reglas incluidas. Solo se establece en la comprobación de importación tras la descarga; null en otro caso",
  "settings.refCtxSearchMode":
    "Dónde se usa la puntuación: canonical (búsqueda, captura y puntuación de la biblioteca) o post_download (la comprobación de importación del archivo descargado)",
  "settings.refCtxRuntimeMin":
    "Duración en minutos de lo que se puntúa; se suma entre episodios para un lanzamiento de varios episodios o de temporada",
  "settings.refCtxIsAnime":
    "True cuando el título está categorizado como anime",
  "settings.refCtxIsFiller":
    "True cuando el episodio está marcado como relleno",
  "settings.refSectionBuiltinScore":
    "— Resultados del motor de puntuación integrado",
  "settings.refBuiltinTotal":
    "Puntuación total del motor de puntuación integrado. Cuando existen reglas base, las reglas posteriores ven aquí el subtotal base, y una regla base ve 0",
  "settings.refBuiltinBlocked":
    "True cuando las reglas integradas bloquearon este lanzamiento",
  "settings.refBuiltinCodes":
    "Lista de códigos de puntuación aplicados (p. ej. quality_resolution_1080p). Cuando existen reglas base, se incluyen sus códigos",
  "settings.refSectionFile":
    "— Metadatos del archivo analizado (null cuando se puntúa un resultado de indexador)",
  "settings.refFileVideoCodec":
    "Códec de vídeo verificado por el análisis multimedia",
  "settings.refFileVideoWidth": "Anchura de vídeo verificada en píxeles",
  "settings.refFileVideoHeight": "Altura de vídeo verificada en píxeles",
  "settings.refFileVideoBitrateKbps":
    "Tasa de bits de vídeo verificada en kbps",
  "settings.refFileVideoBitDepth": "Profundidad de bits de vídeo verificada",
  "settings.refFileVideoHdrFormat":
    "Formato HDR verificado como Dolby Vision, HDR10, HDR10+ o HLG",
  "settings.refFileDoviProfile": "Número de perfil Dolby Vision, si existe",
  "settings.refFileDoviBlCompatId":
    "Id de compatibilidad de la capa base de Dolby Vision, si existe",
  "settings.refFileVideoFrameRate":
    "Cadena de velocidad de fotogramas verificada por el análisis multimedia",
  "settings.refFileVideoProfile":
    "Perfil de códec verificado como Main 10 o High",
  "settings.refFileAudioCodec": "Códec de audio principal verificado",
  "settings.refFileAudioProfile":
    "Perfil o etiqueta de extensión de audio principal verificado, como LC, Dolby TrueHD + Dolby Atmos o DTS-HD MA + DTS:X IMAX",
  "settings.refFileAudioChannels":
    "Número de canales de audio principal verificado",
  "settings.refFileAudioBitrateKbps":
    "Tasa de bits de audio principal verificada en kbps",
  "settings.refFileAudioLanguages":
    "Todos los idiomas de audio detectados en el archivo real",
  "settings.refFileAudioStreams":
    "Detalles por flujo de audio; consulta input.file.audio_streams[] más abajo",
  "settings.refFileSubtitleLanguages":
    "Todos los idiomas de subtítulos detectados en el archivo real",
  "settings.refFileSubtitleCodecs":
    "Todos los códecs de subtítulos detectados en el archivo real",
  "settings.refFileSubtitleStreams":
    "Detalles por flujo de subtítulos; consulta input.file.subtitle_streams[] más abajo",
  "settings.refFileHasMultiAudio":
    "True cuando el archivo real contiene varios flujos de audio",
  "settings.refFileDurationSeconds": "Duración verificada en segundos",
  "settings.refFileNumChapters":
    "Número de capítulos verificado cuando el contenedor expone capítulos",
  "settings.refFileContainerFormat":
    "Formato de contenedor verificado como matroska o mp4",
  "settings.refSectionAudioStreams": "— Entradas anidadas de flujos de audio",
  "settings.refAudioStreamCodec": "Códec de audio del flujo",
  "settings.refAudioStreamProfile":
    "Perfil o etiqueta de extensión de audio verificado del flujo",
  "settings.refAudioStreamChannels": "Número de canales del flujo",
  "settings.refAudioStreamLanguage": "Código de idioma del flujo",
  "settings.refAudioStreamName":
    "Título de la pista de audio del flujo, si existe",
  "settings.refAudioStreamBitrateKbps": "Tasa de bits del flujo en kbps",
  "settings.refSectionSubtitleStreams":
    "— Entradas anidadas de flujos de subtítulos",
  "settings.refSubtitleStreamCodec": "Códec de subtítulos del flujo",
  "settings.refSubtitleStreamLanguage": "Código de idioma del flujo",
  "settings.refSubtitleStreamName":
    "Título de la pista de subtítulos del flujo, si existe",
  "settings.refSubtitleStreamForced":
    "True cuando el flujo de subtítulos está marcado como forzado",
  "settings.refSubtitleStreamDefault":
    "True cuando el flujo de subtítulos está marcado como predeterminado",
  "settings.refSectionBuiltins": "Funciones personalizadas de Scryer",
  "settings.refBuiltinsIntro":
    "Estas funciones auxiliares están disponibles en tus reglas Rego además de los builtins básicos de Rego, regex y time. Otros grupos de builtins de OPA, como encoding, glob, semver, net y http, no están disponibles.",
  "settings.subtitles": "Subtítulos",
  "settings.subtitlesDescription":
    "Configura los idiomas de subtítulos, los umbrales de coincidencia, el comportamiento de sincronización y las conexiones con proveedores.",
  "settings.existingSubtitleProviders":
    "Proveedores de subtítulos configurados",
  "settings.subtitleProviderType": "Proveedor",
  "settings.subtitleProviderStatus": "Estado",
  "settings.subtitleProviderFacets": "Tipos de contenido",
  "settings.subtitleProviderFacetsHelp":
    "Scryer solo busca en este proveedor para los tipos de contenido seleccionados. Las recomendaciones del plugin fijan estos valores predeterminados, pero no limitan tus opciones.",
  "settings.subtitleProviderEmpty":
    "Aún no hay proveedores de subtítulos configurados.",
  "settings.subtitleProviderCreate": "Añadir proveedor de subtítulos",
  "settings.subtitleProviderCreateNew": "Crear nuevo proveedor de subtítulos",
  "settings.subtitleProviderEdit": "Editar proveedor de subtítulos",
  "settings.subtitleProviderConfirmDiscardTitle":
    "¿Descartar las ediciones actuales del proveedor de subtítulos?",
  "settings.subtitleProviderConfirmDiscardDescription":
    "Se perderán las ediciones actuales del proveedor de subtítulos.",
  "settings.subtitleProviderNamePlaceholder": "OpenSubtitles",
  "settings.subtitleProviderCreated": "Proveedor de subtítulos creado.",
  "settings.subtitleProviderUpdated": "Proveedor de subtítulos actualizado.",
  "settings.subtitleProviderDeleted": "{{name}} eliminado.",
  "settings.subtitleProviderNoActivity": "Aún sin actividad",
  "settings.subtitleProviderDisabledUntil": "Desactivado hasta {{time}}",
  "settings.subtitleProviderLastError": "Último error {{time}}",
  "settings.subtitleProviderUnknownType":
    "Este tipo de proveedor está instalado, pero su esquema de campos aún no está disponible.",
  "settings.subtitleProviderSecretStored":
    "El valor guardado se conserva salvo que se sustituya",
  "settings.sub.languages": "Idiomas de subtítulo",
  "settings.sub.languagePickerAriaLabel": "Seleccionar idiomas de subtítulos",
  "settings.sub.languagePickerSelect": "Seleccionar idiomas...",
  "settings.sub.languagePickerSearch": "Buscar idiomas...",
  "settings.sub.languagePickerEmpty": "No se encontraron idiomas",
  "settings.sub.languagePickerRemove": "Eliminar {{language}}",
  "settings.sub.hiPreference": "Personas con discapacidad auditiva",
  "settings.sub.forcedOnly": "Sólo subtítulos forzados",
  "settings.sub.minScoreSeries": "Puntuación mínima para series",
  "settings.sub.minScoreMovie": "Puntuación mínima para películas",
  "settings.sub.minScoreHelp":
    "Los subtítulos con puntuación inferior se omiten. Las series necesitan un umbral más alto porque la coincidencia a nivel de episodio debe ser exacta.",
  "settings.sub.searchInterval": "Intervalo de búsqueda (horas)",
  "settings.sub.autoDownload": "Descarga automática al importar",
  "settings.sub.excludeAi": "Excluir subtítulos traducidos por IA",
  "settings.sub.excludeMachine":
    "Excluir subtítulos traducidos automáticamente",
  "settings.sub.syncEnabled":
    "Corregir automáticamente el sincronismo de subtítulos",
  "settings.sub.syncEnabledHelp":
    "Usa análisis de audio para corregir desfases de sincronismo en subtítulos descargados.",
  "settings.sub.syncThresholdSeries":
    "Autocorrección debajo de esta puntuación (serie)",
  "settings.sub.syncThresholdMovie":
    "Corrección automática debajo de esta puntuación (películas)",
  "settings.sub.syncThresholdHelp":
    "Es más probable que los subtítulos con puntuaciones bajas tengan problemas de sincronización. Se supone que los subtítulos por encima de esta puntuación están en el momento oportuno.",
  "settings.sub.syncMaxOffset": "Corrección máxima (segundos)",
  "settings.sub.syncMaxOffsetHelp":
    "Omita cambios de tiempo mayores que este valor para evitar dañar un subtítulo que probablemente ya esté lo suficientemente cerca.",
  "settings.sub.syncPluginRequiredTitle":
    "Se necesita la sincronización avanzada de subtítulos",
  "settings.sub.syncPluginRequiredDescription":
    "Instala {{plugin}} para desbloquear los ajustes de corrección automática de tiempos.",
  "settings.sub.syncPluginLoadingCatalog":
    "Comprobando el catálogo de plugins...",
  "settings.sub.syncPluginInstall": "Instalar plugin",
  "settings.sub.syncPluginInstalling": "Instalando...",
  "settings.sub.syncPluginUnavailable":
    "Enhanced Subtitle Sync no está disponible en el catálogo de plugins.",
  "settings.sub.syncPluginBlocked":
    "No se puede instalar Enhanced Subtitle Sync: {{reason}}",
  "settings.sub.syncPluginDisabled":
    "Enhanced Subtitle Sync está instalado pero desactivado. Actívalo en Plugins para usar la corrección de tiempos.",
  "settings.sub.syncPluginInstalled": "{{plugin}} instalado",
  "settings.sub.syncPluginLoadFailed":
    "No se pudo cargar el catálogo de plugins.",
  "settings.sub.syncPluginInstallFailed":
    "No se pudo instalar {{plugin}}: {{error}}",
  "settings.postProcessing": "Post-procesamiento",
  "settings.pp.title": "Scripts de posprocesamiento",
  "settings.pp.description":
    "Los scripts se ejecutan automáticamente después de importar los medios. Los scripts de bloqueo se ejecutan en orden de prioridad. Los scripts de activación y olvido se ejecutan en paralelo sin retrasar el proceso de importación.",
  "settings.pp.noScripts": "No se han configurado scripts de posprocesamiento.",
  "settings.pp.name": "Nombre del guión",
  "settings.pp.namePlaceholder": "p.ej. Notificar a Plex",
  "settings.pp.descriptionLabel": "Descripción",
  "settings.pp.descriptionPlaceholder": "¿Qué hace este guión?",
  "settings.pp.scriptType": "Tipo de guión",
  "settings.pp.filePath": "Ruta del archivo",
  "settings.pp.filePathHelp": "Ruta a un script ejecutable en el servidor.",
  "settings.pp.blocking": "Bloqueo",
  "settings.pp.fireAndForget": "Dispara y olvida",
  "settings.pp.executionMode": "Modo de ejecución",
  "settings.pp.timeout": "Tiempo de espera (segundos)",
  "settings.pp.timeoutLabel": "Tiempo de espera",
  "settings.pp.priority": "Prioridad",
  "settings.pp.priorityHelp": "El número más bajo se ejecuta primero.",
  "settings.pp.facets": "Se aplica a",
  "settings.pp.debug": "Capturar la salida del script",
  "settings.pp.runHistory": "Historial de ejecución",
  "settings.pp.noRuns": "Aún no hay ejecuciones.",
  "settings.pp.outputNotCaptured":
    "Salida no capturada. Habilite el modo de depuración en este script para ver el resultado.",
  "settings.pp.envHeading": "Variables de entorno",
  "settings.pp.envDescription":
    "Los scripts reciben un contenido JSON en SCRYER_METADATA, además de las variables de conveniencia que se muestran abajo. Los valores pueden ser null cuando Scryer no los tiene.",
  "settings.pp.created": "Guión creado.",
  "settings.pp.updated": "Guión actualizado.",
  "settings.pp.deleted": "Guión eliminado.",
  "settings.pp.toggled": "Guión {{state}}.",
  "settings.pp.createNewScript": "Crear nuevo script",
  "settings.pp.confirmDiscardTitle":
    "¿Descartar las ediciones actuales del script de posprocesamiento?",
  "settings.pp.confirmDiscardDescription":
    "Se perderán las ediciones actuales del script de posprocesamiento.",
  "settings.pp.inlineShellConfirmTitle": "¿Permitir script de shell en línea?",
  "settings.pp.inlineShellConfirmDescription":
    "Los scripts de posprocesamiento en línea se ejecutan en la shell del servidor tras las importaciones. Guarda solo scripts que hayas revisado y en los que confíes.",
  "settings.pp.inlineShellConfirm": "Permitir shell en línea",
  "settings.plugins": "Plugins",
  "settings.scripts": "Scripts",
  "settings.pluginRuntimeMemoryEstimate":
    "Uso estimado de memoria del entorno de ejecución de plugins",
  "settings.pluginsRefresh": "Actualizar registro",
  "settings.pluginAutoUpdateEnabled":
    "Actualizar automáticamente los parches de plugins",
  "settings.pluginAutoUpdateEnabledHelp":
    "Cuando está activado, la tarea programada «Plugin Catalog Refresh» (o su ejecución manual) actualiza los plugins oficiales a su última versión de parche, p. ej. 1.0.1 → 1.0.2, e instala compilaciones optimizadas de la versión instalada cuando hay alguna disponible. Las versiones menores y mayores siguen bajo control del operador.",
  "settings.pluginsUpdateAll": "Actualizar todos",
  "settings.pluginsUpdatingAll": "Actualizando todos…",
  "settings.host": "Host",
  "settings.port": "Puerto",
  "settings.baseUrl": "URL base",
  "settings.externalUrl": "URL externa",
  "settings.externalUrlHint":
    "URL de cara al navegador que se usa para los enlaces de reproducción de Jellyfin o Emby.",
  "label.watchIn": "Ver en",
  "settings.pluginsInstalled": "Instalados",
  "settings.pluginsAvailable": "Disponibles",
  "settings.pluginsNoInstalled": "No hay plugins instalados.",
  "settings.pluginsNoAvailable": "Ningún plugin coincide con el filtro actual.",
  "settings.pluginsNoPlugins":
    "No se encontraron plugins. Actualiza el registro para verificar la disponibilidad.",
  "settings.pluginAllCategories": "Todas las categorías",
  "settings.pluginCategoryIndexer": "Indexador",
  "settings.pluginCategoryUsenetIndexer": "Indexador Usenet",
  "settings.pluginCategoryTorrentIndexer": "Indexador Torrent",
  "settings.pluginCategoryDownloadClient": "Cliente de descarga",
  "settings.pluginCategoryArchiveExtractor": "Extracción de archivos",
  "settings.pluginCategoryNotification": "Notificación",
  "settings.pluginCategorySubtitleProvider": "Proveedor de subtítulos",
  "settings.pluginOfficialOnly": "Solo oficiales",
  "settings.pluginInstall": "Instalar",
  "settings.pluginInstalling": "Instalando…",
  "settings.pluginInstallDownloading": "Descargando",
  "settings.pluginInstallVerifying": "Verificando",
  "settings.pluginInstallInstalling": "Instalando",
  "settings.pluginUninstall": "Desinstalar",
  "settings.pluginRevertToBundled": "Volver a la integrada",
  "settings.pluginRevert": "Revertir",
  "settings.pluginUninstallWarning":
    "Desinstalar este plugin elimina permanentemente todos sus ajustes. Para conservar tus ajustes, desactiva el plugin en su lugar.",
  "settings.pluginRevertToBundledWarning":
    "Esto elimina la sobrescritura descargada de '{{name}}' y vuelve al plugin integrado.",
  "settings.pluginBuiltin": "Integrado",
  "settings.pluginInstalled": "Instalado",
  "settings.pluginOfficial": "Oficial",
  "settings.pluginVerifiedCommunity": "Comunidad verificada",
  "settings.pluginUnverified": "Sin verificar",
  "settings.pluginOverride": "Sobrescritura",
  "settings.pluginVersion": "v{{version}}",
  "settings.pluginUpdateAvailable": "Actualización: v{{version}}",
  "settings.pluginUpgrade": "Actualizar a v{{version}}",
  "settings.pluginOptimizedBuildAvailable": "Build optimizada disponible",
  "settings.pluginInstallOptimizedBuild": "Instalar build optimizada",
  "status.pluginInstalled": "Plugin '{{name}}' instalado.",
  "status.pluginInstallAlreadyInProgress":
    "El plugin '{{name}}' ya se está instalando o actualizando.",
  "status.pluginInstallFailedWithReason":
    "No se pudo instalar el plugin '{{name}}': {{reason}}",
  "status.pluginRevertedToBundled":
    "El plugin '{{name}}' volvió a la versión integrada.",
  "status.pluginUninstalled": "Plugin '{{name}}' desinstalado.",
  "status.pluginUpgraded": "Plugin '{{name}}' actualizado a v{{version}}.",
  "status.pluginsUpgradeQueued":
    "Actualizaciones en cola para {{count}} plugins.",
  "status.pluginAutoUpdateSettingsSaved":
    "Configuración de actualización automática de plugins guardada.",
  "status.pluginToggled": "Plugin '{{name}}' {{state}}.",
  "status.catalogRefreshed": "Catálogo de plugins actualizado.",
  "form.indexerNamePlaceholder": "Mi indexador Newznab",
  "form.indexerRateLimitSeconds": "Segundos mínimos entre consultas",
  "form.indexerRateLimitSecondsPlaceholder": "Sin retraso",
  "form.indexerRateLimitSecondsInvalid":
    "Los segundos mínimos entre consultas deben ser un número entero, o estar vacíos para no tener retraso.",
  "form.indexerMaxQueriesPerMinute": "Máximo de consultas por minuto",
  "form.indexerMaxQueriesPerMinutePlaceholder": "Sin límite",
  "form.indexerMaxQueriesPerMinuteInvalid":
    "El máximo de consultas por minuto debe ser un número entero de al menos 1, o estar vacío para no tener límite.",
  "form.indexerMaxRequestsPerMonth": "Máximo de solicitudes al mes",
  "form.indexerMaxGrabsPerMonth": "Máximo de capturas al mes",
  "form.indexerMonthlyLimitPlaceholder": "Sin límite",
  "form.indexerMonthlyLimitHelp":
    "Solo cuenta el tráfico que observa esta instancia de Scryer. Una captura se reserva antes de obtener el lanzamiento y sigue contando si su resultado es incierto. Los límites se reinician a las 00:00 UTC del día 1 de cada mes.",
  "form.indexerMaxRequestsPerMonthInvalid":
    "El máximo de solicitudes al mes debe ser un número entero de al menos 1, o estar vacío para no tener límite.",
  "form.indexerMaxGrabsPerMonthInvalid":
    "El máximo de capturas al mes debe ser un número entero de al menos 1, o estar vacío para no tener límite.",
  "form.providerTypePlaceholder": "Tipo de proveedor",
  "form.subtitleProviderValidation":
    "El nombre y el tipo de proveedor son obligatorios.",
  "form.subtitleProviderFacetsRequired":
    "Selecciona al menos un tipo de contenido. Scryer nunca busca en un proveedor que no tenga ninguno.",
  "form.apiKeyInputPlaceholder": "clave API",
  "form.apiKeyStoredPlaceholder": "almacenada (dejar en blanco para mantener)",
  "form.usernamePlaceholder": "nombre de usuario",
  "form.passwordPlaceholder": "contraseña",
  "form.newPasswordPlaceholder": "nueva contraseña",
  "form.indexerValidation":
    "El nombre, tipo de proveedor y URL base son obligatorios.",
  "qualityProfile.noProfilesFound": "No se encontraron perfiles.",
  "qualityProfile.createNewProfile": "Crear nuevo perfil de calidad",
  "qualityProfile.editProfile": "Editar perfil de calidad",
  "qualityProfile.confirmDiscardTitle":
    "¿Descartar las ediciones actuales del perfil de calidad?",
  "qualityProfile.confirmDiscardDescription":
    "Se perderán las ediciones actuales del perfil de calidad.",
  "qualityProfile.profileNameLabel": "Nombre del perfil",
  "qualityProfile.qualityTiersAndArchival":
    "Niveles de calidad y calidad de archivo",
  "qualityProfile.qualityPreference": "Preferencia de calidad",
  "qualityProfile.noQualityTiersSelected":
    "No se han seleccionado niveles de calidad.",
  "qualityProfile.removeQualityTier": "Eliminar nivel de calidad {{value}}",
  "qualityProfile.addQualityTier": "Añadir {{value}} a la selección",
  "qualityProfile.availableQualityTiers": "Niveles de calidad disponibles",
  "qualityProfile.allQualityTiersSelected":
    "Todos los niveles de calidad conocidos seleccionados.",
  "qualityProfile.archivalQuality": "Calidad de archivo",
  "qualityProfile.archivalQualityInfo":
    "El nivel de calidad a conservar para retención a largo plazo. Scryer puede descargar primero una calidad superior si aún no existe la calidad de archivo, y reemplazarla después cuando se encuentre.",
  "qualityProfile.qualityTiers": "Niveles de calidad",
  "qualityProfile.allowHdr": "HDR",
  "qualityProfile.detectedHdrAllowed": "HDR permitido",
  "qualityProfile.detectedHdrAllowedInfo":
    "Permitir lanzamientos detectados como HDR (HDR10, HLG, Dolby Vision, etc.). Nota: muchos nombres de lanzamiento no incluyen explícitamente HDR, por lo que esto no garantiza filtrar todos los lanzamientos HDR.",
  "qualityProfile.allowUnknownQuality": "Calidad desconocida permitida",
  "qualityProfile.allowUnknownQualityInfo":
    "Permitir lanzamientos donde la calidad no puede ser identificada. Esto puede ayudar con encodes inusuales pero puede permitir coincidencias de menor confianza.",
  "qualityProfile.dolbyVisionAllowed": "Dolby Vision",
  "qualityProfile.dolbyVisionInfo":
    "Permitir lanzamientos Dolby Vision. Algunas pantallas no pueden reproducir contenido Dolby Vision correctamente.",
  "qualityProfile.preferRemux": "Remux preferido",
  "qualityProfile.preferRemuxInfo":
    "Los remux son copias de calidad completa de medios físicos. Útil principalmente con el perfil Audiophile.",
  "qualityProfile.allowBdDisk": "Disco BD",
  "qualityProfile.allowBdDiskInfo":
    "Permitir lanzamientos de imagen de disco BD/Blu-ray (estilo ISO) que pasen el perfil.",
  "qualityProfile.allowDv": "Dolby Vision",
  "qualityProfile.allowUpgrades": "Mejoras permitidas",
  "qualityProfile.allowUpgradesInfo":
    "Permitir que las copias gestionadas sean reemplazadas por una mejor coincidencia, pero nunca por encima de la calidad de archivo seleccionada.",
  "qualityProfile.sourceAllowlist": "Fuentes",
  "qualityProfile.videoCodecAllowlist": "Códecs de video",
  "qualityProfile.audioCodecAllowlist": "Códecs de audio",
  "qualityProfile.sourceAllowlistInfo":
    "Solo permitir lanzamientos que coincidan con uno de los valores de fuente seleccionados (ej. WEB-DL, HDTV).",
  "qualityProfile.sourceBlocklistDefault":
    "Sin bloqueos de fuente por defecto.",
  "qualityProfile.videoCodecAllowlistInfo":
    "Solo permitir lanzamientos codificados con uno de estos códecs de video.",
  "qualityProfile.videoCodecBlocklistDefault":
    "Sin códecs de video bloqueados por defecto.",
  "qualityProfile.audioCodecAllowlistInfo":
    "Solo permitir lanzamientos con códecs de audio coincidentes.",
  "qualityProfile.audioCodecBlocklistDefault":
    "Sin códecs de audio bloqueados por defecto.",
  "qualityProfile.noSelectedItems": "Ninguno seleccionado.",
  "qualityProfile.aboutSection": "Acerca de {{title}}",
  "qualityProfile.useDefaultQualityFallback":
    "Usar calidad predeterminada como respaldo",
  "qualityProfile.defaultCategoryProfiles":
    "Perfiles de categoría predeterminados",
  "qualityProfile.scoringAndPreferences": "Puntuación y preferencias",
  "qualityProfile.scoringAndPreferencesInfo":
    "Controla cómo se clasifican y filtran los lanzamientos. Establece un perfil de puntuación, preferencias y comportamiento de mejora.",
  "qualityProfile.facetPersonaUseDefault": "Usar predeterminado",
  "qualityProfile.scoringPersona": "Perfil de puntuación",
  "qualityProfile.scoringPersonaInfo":
    "Pesos de puntuación preestablecidos que priorizan diferentes cualidades. Balanced es recomendado para la mayoría.",
  "qualityProfile.personaBalanced": "Equilibrado",
  "qualityProfile.personaAudiophile": "Audiófilo",
  "qualityProfile.personaEfficient": "Eficiente",
  "qualityProfile.personaCompatible": "Compatible",
  "qualityProfile.scoringOverrides": "Anulaciones de puntuación",
  "qualityProfile.scoringOverridesInfo":
    "Anular comportamientos de puntuación específicos independientemente del perfil seleccionado. Dejar como 'Predeterminado' para usar la configuración del perfil.",
  "qualityProfile.overrideAllowX265Non4k": "Permitir x265 en no-4K",
  "qualityProfile.overrideAllowX265Non4kInfo":
    "Permitir lanzamientos x265/HEVC codificados a resoluciones inferiores a 4K. Algunos dispositivos tienen problemas con x265 a resoluciones bajas.",
  "qualityProfile.overrideBlockDvNoFallback": "Bloquear DV sin respaldo",
  "qualityProfile.overrideBlockDvNoFallbackInfo":
    "Bloquear lanzamientos Dolby Vision sin capa de respaldo HDR10, que pueden verse verde/púrpura en pantallas sin DV.",
  "qualityProfile.overridePreferCompact": "Preferir encodes compactos",
  "qualityProfile.overridePreferCompactInfo":
    "Bonificar encodes más pequeños y eficientes en ancho de banda. Útil para almacenamiento limitado o streaming lento.",
  "qualityProfile.overridePreferLossless": "Preferir audio sin pérdida",
  "qualityProfile.overridePreferLosslessInfo":
    "Dar puntos extra a lanzamientos con audio sin pérdida (TrueHD, FLAC, DTS-HD MA).",
  "qualityProfile.overrideBlockUpscaled": "Bloquear upscaled con IA",
  "qualityProfile.overrideBlockUpscaledInfo":
    "Bloquear lanzamientos que hayan sido upscaled con IA. Suelen tener artefactos y no son resolución nativa real.",
  "qualityProfile.cutoffTier": "Nivel de corte",
  "qualityProfile.cutoffTierInfo":
    "Dejar de mejorar una vez que se haya descargado este nivel de calidad (o mejor). Evita re-descargas innecesarias.",
  "qualityProfile.cutoffNone": "Sin corte",
  "qualityProfile.minScoreToGrab": "Puntuación mínima para descargar",
  "qualityProfile.minScoreToGrabInfo":
    "Solo descargar lanzamientos que alcancen o superen este umbral. Dejar vacío para sin mínimo.",
  "qualityProfile.minScorePlaceholder": "Sin mínimo",
  "qualityProfile.confirmDeleteTitle": "Eliminar perfil de calidad",
  "qualityProfile.confirmDeleteDescription":
    '¿Está seguro de que desea eliminar el perfil de calidad "{{name}}"? Esto no se puede deshacer.',
  "qualityProfile.deleteDisabledInUse":
    "Este perfil está en uso. Elimínelo de todos los títulos y categorías predeterminadas antes de eliminarlo.",
  "episode.details": "Detalles",
  "episode.search": "Buscar",
  "episode.blocklist": "Lista de bloqueo",
  "episode.overview": "Vista general",
  "episode.fileOnDisk": "Archivo en disco",
  "episode.airDate": "Fecha de emisión",
  "episode.numberLabel": "Episodio",
  "episode.quality": "Calidad",
  "episode.missing": "Faltante",
  "episode.noBlockedReleases":
    "No hay lanzamientos bloqueados registrados para este episodio.",
  "episode.untitledRelease": "Lanzamiento sin título",
  "episode.filler": "Relleno",
  "episode.recap": "Recapitulación",
  "episode.titleTba": "Por anunciar",
  "episode.special": "Especial",
  "episode.ova": "OVA",
  "episode.ona": "ONA",
  "episode.alternate": "Alternativo",
  "seasonSection.seasonSearchResults": "Resultados de búsqueda de {{season}}",
  "seasonSection.noEpisodeRecords":
    "No hay registros de episodios para esta temporada.",
  "seriesOverview.selectColumn": "Seleccionar",
  "seriesOverview.layoutSeasonOther": "Otros episodios",
  "seriesOverview.officialEpisodeNumber": "Número oficial: {{number}}",
  "seriesOverview.selectEpisodeForDelete": "Seleccionar {{name}}",
  "seriesOverview.selectSeasonForDelete":
    "Seleccionar todos los episodios de {{name}}",
  "seriesOverview.deleteSelectedEpisodeFiles":
    "Eliminar {{count}} seleccionados",
  "seriesOverview.deleteEpisodeFilesTitle":
    "Eliminar los archivos de los episodios seleccionados",
  "seriesOverview.deleteEpisodeFilesDescription":
    "Esto elimina de forma permanente los archivos del disco de los episodios seleccionados. Los registros de los episodios se conservan.",
  "seriesOverview.deleteEpisodeFilesSummary":
    "{{files}} archivos en {{episodes}} episodios",
  "seriesOverview.deleteEpisodeFilesPreviewFailures":
    "No se pudieron previsualizar {{count}} archivos y puede que no se eliminen.",
  "mediaFile.pendingScan": "Escaneo pendiente",
  "mediaFile.scanFailed": "Escaneo fallido",
  "mediaFile.reviewRequired": "Requiere revisión",
  "mediaFile.discReviewInventory":
    "Títulos de la última inspección. La selección guardada y las asignaciones de episodios se mantienen hasta que guardes una elección validada.",
  "scoring.current": "Puntuación actual",
  "scoring.score": "Puntuación",
  "scoring.previous": "Puntuación anterior",
  "scoring.change": "Cambio",
  "scoring.decision": "Decisión",
  "scoring.manualOverride": "Selección manual",
  "scoring.needsRefresh": "Requiere actualización",
  "scoring.timeSensitive": "Depende del tiempo",
  "scoring.customRule": "Regla personalizada",
  "scoring.systemRule": "Regla del sistema",
  "scoring.rejected": "Rechazado",
  "scoring.refreshOne": "Actualizar puntuación",
  "scoring.refreshSelected": "Actualizar puntuaciones",
  "scoring.refreshFailed":
    "No se pudieron actualizar las puntuaciones. Revisa tu selección y tus permisos.",
  "mediaFile.primary": "Principal",
  "mediaFile.additional": "Adicional",
  "mediaFile.makePrimary": "Hacer principal",
  "mediaFile.audioCount": "{{count}} audio",
  "mediaFile.commentary": "Comentarios",
  "mediaFile.audioDescription": "Audiodescripción",
  "mediaFile.hearingImpaired": "Para personas con discapacidad auditiva",
  "mediaFile.program": "Programa {{id}}",
  "mediaFile.discTitle": "Título de reproducción del disco",
  "mediaFile.discReviewAction": "El disco requiere atención",
  "mediaFile.discOutcomeAutomatic":
    "Se reproduce el título {{id}} ({{duration}}), elegido automáticamente como el título completo más largo.",
  "mediaFile.discOutcomeManual":
    "Se reproduce el título {{id}} ({{duration}}), elegido por ti. La selección automática está desactivada para este disco.",
  "mediaFile.discOutcomeUnselected":
    "No se pudo elegir ningún título reproducible. Elige uno abajo.",
  "mediaFile.discOutcomeIncomplete":
    "La inspección del título elegido no se completó ({{status}}). Elige un título completo o vuelve a comprobar el archivo.",
  "mediaFile.discChooseTitle": "Qué título debe reproducirse",
  "mediaFile.discAutomaticCurrent": "Actualmente el título {{id}}",
  "mediaFile.discTitleChapterCount": "{{count}} capítulo(s)",
  "mediaFile.discTitleAudioCount": "{{count}} pista(s) de audio",
  "mediaFile.discTitleNotSelectable": "Inspección {{status}}",
  "mediaFile.discTitleMissing": "Ya no está en el disco",
  "mediaFile.discPlaying": "Reproduciéndose",
  "mediaFile.discUseTitle": "Usar este título",
  "mediaFile.discStreamsAndChapters": "Flujos y capítulos",
  "mediaFile.discTechnicalDetails": "Detalles técnicos",
  "mediaFile.discTitleIdentity": "Título {{id}}",
  "mediaFile.discInspectTitles":
    "Inspeccionar los flujos y capítulos de los títulos",
  "mediaFile.discAngleInventory":
    "{{count}} ángulo(s). La inspección multimedia cubre el primer ángulo cuando está disponible.",
  "mediaFile.discTitleAliases": "ID de títulos equivalentes: {{ids}}",
  "mediaFile.discTitleBudgetExhausted":
    "La inspección de este título alcanzó su presupuesto de sondeo.",
  "mediaFile.discTitleStreams": "Flujos del título",
  "mediaFile.discTitleStreamsUnknown":
    "No se recuperaron metadatos de flujos para este título.",
  "mediaFile.discTitleChapters": "Capítulos del título",
  "mediaFile.discTitleChaptersUnknown":
    "No se recuperaron metadatos de capítulos para este título.",
  "mediaFile.discChapterIdentity": "Capítulo {{id}}",
  "mediaFile.discEpisodeMapping": "Asignar títulos del disco a episodios",
  "mediaFile.discMappingScope":
    "Elige un episodio para cada título de reproducción creado. Los títulos sin asignar no ponen episodios a disposición. La ISO sigue siendo un solo archivo.",
  "mediaFile.discMappingSave": "Guardar las asignaciones de episodios",
  "mediaFile.discMappingFailed":
    "No se pudieron guardar las asignaciones de episodios",
  "mediaFile.discMappingLoading": "Cargando episodios…",
  "mediaFile.discMappingNone": "Ningún episodio",
  "mediaFile.discAutomatic": "Título válido más largo automático",
  "mediaFile.discSaving": "Inspeccionando el título…",
  "mediaFile.discSelectionFailed":
    "No se pudo guardar la selección de título del disco",
  "mediaFile.analysisHeading": "Inspección multimedia {{status}}",
  "mediaFile.analysisLatestInspection":
    "Última inspección {{status}} a las {{time}}",
  "mediaFile.analysisPreviousRetained":
    "Se conserva la inspección guardada anterior.",
  "mediaFile.analysisNoneSaved":
    "No se ha guardado ninguna inspección para este archivo.",
  "mediaFile.analysisBudgetExhausted": "Se agotó el presupuesto de inspección.",
  "mediaFile.analysisSummary":
    "Duración {{duration}} · total {{overall}} · vídeo {{video}}",
  "mediaFile.analysisBudgetStopped":
    "La inspección se detuvo al alcanzar su presupuesto de sondeo.",
  "mediaFile.analysisProgram": "Programa {{id}}",
  "mediaFile.analysisProgramStreams": "flujos {{ids}}",
  "mediaFile.analysisSelected": "seleccionado",
  "mediaFile.analysisChapters": "Capítulos",
  "mediaFile.analysisAttachments": "Adjuntos",
  "mediaFile.analysisUnknownType": "tipo desconocido",
  "mediaFile.analysisBytes": "{{count}} bytes",
  "mediaFile.analysisCaptionService":
    "Servicio de subtítulos {{standard}} {{number}} · {{language}}",
  "mediaFile.analysisUnknownLanguage": "idioma desconocido",
  "mediaFile.streamUnknownCodec": "códec desconocido",
  "mediaFile.streamLanguage": "Idioma",
  "mediaFile.streamProfileLevel": "Perfil / nivel",
  "mediaFile.streamBitrate": "Tasa de bits",
  "mediaFile.streamEstimatedBitrate": "Tasa de bits estimada",
  "mediaFile.streamDimensions": "Dimensiones",
  "mediaFile.streamPixelFormat": "Formato de píxel / profundidad",
  "mediaFile.streamFieldOrder": "Orden de campos",
  "mediaFile.streamAspectRotation": "Relación de aspecto / rotación",
  "mediaFile.streamDeclaredFrameRate": "Velocidad de fotogramas declarada",
  "mediaFile.streamObservedFrameRate": "Velocidad de fotogramas observada",
  "mediaFile.streamVfrUnknown": "velocidad de fotogramas variable desconocida",
  "mediaFile.streamVfrObserved": "velocidad de fotogramas variable observada",
  "mediaFile.streamVfrNotObserved": "velocidad de fotogramas constante",
  "mediaFile.streamHdr": "Señales HDR",
  "mediaFile.streamNoHdr": "ninguna",
  "mediaFile.streamColor": "Primarios de color / transferencia / matriz",
  "mediaFile.streamContentLight": "MaxCLL / MaxFALL",
  "mediaFile.streamMasteringLuminance": "Luminancia de masterización",
  "mediaFile.streamDolbyVision": "Perfil / compatibilidad de Dolby Vision",
  "mediaFile.streamChannels": "Canales / disposición",
  "mediaFile.streamSampleRate": "Frecuencia de muestreo / formato",
  "mediaFile.streamSampleDepth": "Profundidad de muestra",
  "mediaFile.streamUnknownLayout": "disposición desconocida",
  "mediaFile.diagnose": "Inspeccionar cabeceras estructurales",
  "mediaFile.diagnosing": "Inspeccionando cabeceras…",
  "mediaFile.diagnosticsFailed": "No se pudo inspeccionar este archivo",
  "mediaFile.diagnosticsScope":
    "El muestreo limitado de cabeceras no valida cada paquete ni el contenido de imagen y audio decodificado.",
  "mediaFile.diagnosticsRead": "{{bytes}} bytes leídos en {{milliseconds}} ms",
  "mediaFile.diagnosticsSamples":
    "Se muestrearon {{packets}} paquetes de transporte y {{frames}} cabeceras de fotograma",
  "mediaFile.diagnosticsCoverage":
    "Se inspeccionó el {{percent}} % de los bytes de origen",
  "mediaFile.diagnosticsRanges": "Rangos de bytes inspeccionados",
  "mediaFile.diagnosticsTruncated":
    "Se omitieron algunos rangos o advertencias porque se alcanzó el límite del informe.",
  "mediaFile.subtitleCount": "{{count}} subtítulos",
  "mediaFile.delete": "Eliminar archivo",
  "mediaFile.markBad": "Marcar como defectuoso",
  "mediaFile.markBadFile": "Marcar como defectuoso: {{file}}",
  "mediaFile.numberedVersion": "Versión de archivo {{number}}",
  "mediaFile.markBadDescription":
    "Informa de que {{file}} está defectuoso. Las reglas de informes o un operador deciden qué ocurre después.",
  "mediaFile.markBadOnly": "Solo marcar como defectuoso",
  "mediaFile.markBadOnlyHint":
    "Conserva el archivo en el disco y lo marca como defectuoso, para que el mismo archivo no se vuelva a importar para este título.",
  "mediaFile.markBadDeleteSearch": "Marcar como defectuoso, eliminar y buscar",
  "mediaFile.markBadDeleteSearchHint":
    "También pide a un operador que elimine el archivo y busque un reemplazo.",
  "mediaFile.markBadReason": "¿Qué le pasa a este archivo?",
  "mediaIssue.reasonLabel": "Motivo",
  "mediaIssue.reason.corrupted": "No se reproduce o se reproduce dañado",
  "mediaIssue.reason.wrongContent": "Película o episodio equivocado",
  "mediaIssue.reason.wrongLanguage": "Idioma de audio equivocado",
  "mediaIssue.reason.audioOutOfSync": "Audio desincronizado",
  "mediaIssue.reason.poorQuality": "Mucho peor de lo que indica su calidad",
  "mediaIssue.reason.other": "Otra cosa",
  "mediaFile.submitBadReport": "Enviar informe",
  "mediaFile.markBadSubmitted": "Informe de multimedia defectuoso enviado",
  "mediaFile.markBadSubmitFailed":
    "No se pudo enviar el informe. Comprueba que esta versión sigue disponible e inténtalo de nuevo.",
  "mediaIssue.reviewTitle": "Revisión de multimedia defectuoso",
  "mediaIssue.reviewHint":
    "Un archivo marcado como defectuoso se puede desmarcar desde los lanzamientos bloqueados de su título.",
  "mediaIssue.library": "Biblioteca",
  "mediaIssue.reviewStatus": "Estado de la revisión",
  "mediaIssue.pending": "Pendiente de revisión",
  "mediaIssue.approved": "Aceptado",
  "mediaIssue.rejected": "Rechazado",
  "mediaIssue.canceled": "Cancelado",
  "mediaIssue.allReports": "Todos los informes",
  "mediaIssue.noPending":
    "No hay informes pendientes de revisión en esta biblioteca.",
  "mediaIssue.noReports":
    "No hay informes de multimedia defectuoso en esta biblioteca.",
  "mediaIssue.reportsFailed":
    "No se pudieron cargar los informes. Actualiza para volver a intentarlo.",
  "mediaIssue.previousPage": "Página anterior",
  "mediaIssue.nextPage": "Página siguiente",
  "mediaIssue.viewReport": "Ver informe",
  "mediaIssue.hideReport": "Ocultar informe",
  "mediaIssue.episodes": "Episodios",
  "mediaIssue.requestedAction": "Acción solicitada",
  "mediaIssue.approvedAction": "Acción realizada",
  "mediaIssue.executionError": "Error de ejecución",
  "mediaIssue.notStarted": "Ninguna acción iniciada",
  "mediaIssue.blocked": "Marcado como defectuoso",
  "mediaIssue.deleting": "Eliminando",
  "mediaIssue.deleteFailed": "La eliminación falló",
  "mediaIssue.noEligibleRelease": "Ningún lanzamiento de reemplazo apto",
  "mediaIssue.downloadQueued": "Descarga de reemplazo en cola",
  "mediaIssue.replacementImported": "Reemplazo importado",
  "mediaIssue.searching": "Búsqueda de reemplazo",
  "mediaIssue.delete": "Eliminar",
  "mediaIssue.deleteTitle": "¿Eliminar este archivo y volver a buscar?",
  "mediaIssue.deleteHint":
    "El archivo se marca como defectuoso y se elimina, junto con cualquier copia que quede en su carpeta de descarga. Después Scryer busca un reemplazo.",
  "mediaIssue.deleteRecycleHint":
    "El archivo se marca como defectuoso y se mueve a la papelera de reciclaje, junto con cualquier copia que quede en su carpeta de descarga. Después Scryer busca un reemplazo.",
  "mediaIssue.deletePermanentHint":
    "La papelera de reciclaje está desactivada. El archivo se marca como defectuoso y se elimina de forma permanente, junto con cualquier copia que quede en su carpeta de descarga. Después Scryer busca un reemplazo.",
  "mediaIssue.deleteAndSearch": "Eliminar y buscar",
  "mediaIssue.markBadKeepFile": "Marcar como defectuoso y conservar el archivo",
  "mediaIssue.markBadTitle": "¿Marcar este archivo como defectuoso?",
  "mediaIssue.markBadHint":
    "El archivo se queda en el disco. El mismo archivo no se vuelve a importar para este título.",
  "mediaIssue.rejectTitle": "¿Rechazar este informe?",
  "mediaIssue.hardLinkedPair":
    "Este archivo tiene un enlace duro con su copia de la carpeta de descarga, así que ambos nombres apuntan a los mismos datos. Eliminarlo solo libera espacio si desaparecen los dos nombres. Elimina ambos nombres o cancela.",
  "mediaIssue.deleteBothNames": "Eliminar ambos nombres",
  "mediaIssue.unexpectedPreviewScope":
    "La vista previa no identifica exactamente un archivo multimedia, así que este archivo no se puede eliminar.",
  "mediaIssue.reviewSaved":
    "Revisión guardada. Cambia a Todos los informes para ver su estado de ejecución.",
  "mediaIssue.recycleBinUnavailable":
    "La papelera de reciclaje está activada pero no se puede usar, así que no se eliminó nada. Revisa sus ajustes, o marca el archivo como defectuoso y consérvalo.",
  "mediaIssue.remediationUnavailable":
    "Este informe no es apto para la acción seleccionada.",
  "mediaIssue.reportedFileChanged":
    "El archivo informado ya no coincide con el informe. Pide un informe nuevo sobre el archivo actual.",
  "mediaIssue.reject": "Rechazar",
  "mediaIssue.rejectHint":
    "El archivo no se marca como defectuoso y no cambia nada en el disco.",
  "subtitle.batchProgress":
    "Buscando subtítulos: {{completed}} de {{total}} procesados.",
  "subtitle.batchCompleted":
    "Búsqueda de subtítulos terminada: {{downloaded}} descargados, {{warnings}} elementos con advertencias.",
  "subtitle.batchRunFailed":
    "La búsqueda de subtítulos falló. Revisa los detalles de la tarea y reintenta.",
  "subtitle.batchSearch": "Buscar subtítulos",
  "subtitle.batchQueued": "Búsqueda de subtítulos en cola en segundo plano.",
  "subtitle.batchFailed": "No se pudo poner en cola la búsqueda de subtítulos.",
  "subtitle.batchSelectionInvalid":
    "Selecciona entre uno y 1000 episodios de la misma serie.",
  "subtitle.batchLanguagesRequired":
    "Configura los idiomas de subtítulos deseados antes de buscar.",
  "subtitle.batchAlreadyRunning":
    "Ya hay un lote de subtítulos de episodios en ejecución.",
  "subtitle.search": "Buscar subtítulos",
  "subtitle.searching": "Buscando...",
  "subtitle.download": "Descargar",
  "subtitle.downloading": "Descargando...",
  "subtitle.noResults": "No se encontraron subtítulos",
  "subtitle.score": "Puntuación",
  "subtitle.scoreWithValue": "Puntuación: {{score}}",
  "subtitle.hearingImpaired": "Discapacidad auditiva",
  "subtitle.forced": "Forzado",
  "subtitle.aiTranslated": "Traducido por IA",
  "subtitle.machineTranslated": "Traducido automáticamente",
  "subtitle.external": "Externo",
  "subtitle.manualSearch": "Búsqueda manual",
  "subtitle.providersRequiredTitle": "Se necesita un proveedor de subtítulos",
  "subtitle.providersRequiredBody":
    "Añade y activa al menos un proveedor de subtítulos antes de buscar subtítulos.",
  "subtitle.providersRequiredAction": "Abrir proveedores de subtítulos",
  "subtitle.providerUnavailableTitle": "Servicio de subtítulos no disponible",
  "subtitle.providerUnavailableBody":
    "El servicio de subtítulos no está disponible para este archivo en este momento.",
  "subtitle.subtitlesDisabledTitle":
    "Las descargas de subtítulos están desactivadas",
  "subtitle.subtitlesDisabledBody":
    "Activa las descargas de subtítulos en los ajustes de subtítulos antes de buscar subtítulos.",
  "subtitle.blocklist": "Lista de bloqueo",
  "subtitle.blocklisted": "Subtítulo añadido a la lista de bloqueo",
  "subtitle.deleted": "Subtítulo eliminado",
  "subtitle.onDisk": "En disco",
  "subtitle.releaseInfo": "Lanzamiento",
  "subtitle.provider": "Proveedor",
  "subtitle.flags": "Indicadores",
  "subtitle.synced": "Sincronizado",
  "settings.fillerPolicyLabel": "Política de episodios de relleno",
  "settings.fillerPolicyDownloadAll": "Descargar todos los episodios",
  "settings.fillerPolicySkipFiller": "Omitir episodios de relleno",
  "settings.recapPolicyLabel": "Política de episodios de recapitulación",
  "settings.recapPolicyDownloadAll": "Descargar todos los episodios",
  "settings.recapPolicySkipRecap": "Omitir episodios de recapitulación",
  "settings.releaseNumberingLabel": "Numeración de lanzamientos",
  "settings.releaseNumberingAuto": "Automática",
  "settings.releaseNumberingOfficial": "Orden oficial",
  "settings.releaseNumberingAlternate": "Orden alternativo",
  "settings.releaseNumberingDvd": "Orden de DVD",
  "settings.releaseNumberingHelper":
    "Cómo se leen los números de episodio en los nombres de lanzamiento.",
  "settings.libraryNumberingLabel": "Numeración de la biblioteca",
  "settings.libraryNumberingOfficial": "Temporadas oficiales",
  "settings.libraryNumberingCommunity": "Temporadas de la comunidad",
  "settings.libraryNumberingSameAsOfficial":
    "Igual que la oficial para esta serie",
  "settings.libraryNumberingSwitchTitle":
    "Renombrar los archivos para la nueva numeración de la biblioteca",
  "settings.libraryNumberingSwitched": "Numeración de la biblioteca cambiada",
  "settings.monitorSpecialsLabel": "Monitorizar especiales y OVAs",
  "settings.monitorSpecialsDescription":
    "Monitorizar automáticamente episodios especiales y OVAs al añadir anime",
  "settings.interSeasonMoviesLabel": "Películas entre temporadas",
  "settings.interSeasonMoviesDescription":
    "Crear entradas narrativas para películas canónicas entre temporadas",
  "settings.monitorFillerMoviesLabel": "Monitorear películas de relleno",
  "settings.monitorFillerMoviesDescription":
    "Incluir películas clasificadas como de relleno en la cola de descargas",
  "settings.importModeLabel": "Modo de importación",
  "settings.importModeDescription":
    "Elige si Scryer conserva el archivo del lado de la descarga o lo quita tras una importación verificada a la biblioteca.",
  "settings.importModeHardlinkCopy": "Enlace duro / Copia",
  "settings.importModeMove": "Mover",
  "settings.setPermissionsLinuxLabel": "Establecer permisos Unix",
  "settings.setPermissionsLinuxDescription":
    "Aplica el modo de archivo y el grupo configurados en las importaciones en Unix. Los grupos numéricos se tratan como GID.",
  "settings.fileChmodLabel": "chmod de archivos",
  "settings.folderChmodLabel": "chmod de carpetas",
  "settings.chownGroupLabel": "Grupo propietario",
  "settings.fileChmodDeriveFromFolder": "Derivar del chmod de carpetas",
  "settings.chmodPresetOwnerWriteEveryoneRead":
    "Escritura del propietario, lectura del resto",
  "settings.chmodPresetOwnerGroupWriteOtherRead":
    "Escritura del propietario y el grupo, lectura de otros",
  "settings.chmodPresetOwnerGroupWrite": "Escritura del propietario y el grupo",
  "settings.chmodPresetOwnerWriteGroupRead":
    "Escritura del propietario, lectura del grupo",
  "settings.chmodPresetEveryoneWrite": "Escritura de todos",
  "settings.chmodPresetCustom": "Personalizado",
  "settings.sidecarFilesTitle": "Archivos sidecar",
  "settings.libraryFullHashBackfillTitle": "Hash en segundo plano",
  "settings.libraryFullHashBackfillLabel":
    "Calcular hash de los archivos cada noche",
  "settings.libraryFullHashBackfillDescription":
    "Lee cada archivo de esta biblioteca una vez, durante la noche, para guardar su hash de contenido completo. Desactívalo en bibliotecas cuyos discos mantienes detenidos; el hash de un archivo solo se leerá cuando un movimiento, una importación o una comprobación lo necesite.",
  "settings.libraryFullHashBackfillDisableTitle":
    "¿Desactivar el hash nocturno?",
  "settings.libraryFullHashBackfillDisableWarning":
    "Desactivar esto reduce la capacidad de Scryer de garantizar que ciertos movimientos de archivos sean 100 % seguros.",
  "settings.libraryFullHashBackfillDisableConfirm": "Desactivar",
  "settings.libraryFullHashBackfillEnabledStatus":
    "Hash nocturno activado para esta biblioteca.",
  "settings.libraryFullHashBackfillDisabledStatus":
    "Hash nocturno desactivado para esta biblioteca.",
  "settings.identityStorageTitle": "Identidad y almacenamiento",
  "settings.mediaProfilesTitle": "Perfiles multimedia",
  "settings.mediaProfilesHelp":
    "Deja Heredar el predeterminado del catálogo para seguir el catálogo, o anúlalo por biblioteca. El valor resuelto se muestra bajo cada control.",
  "settings.importBehaviorTitle": "Comportamiento de importación",
  "settings.libraryUnsavedChanges": "Cambios sin guardar",
  "settings.nfoWriteOnImportLabel": "Escribir NFO al importar",
  "settings.nfoWriteOnImportDescription":
    "Escribir archivos de metadatos .nfo compatibles con Kodi/Jellyfin/Emby junto al medio importado; nunca se sobrescribe un archivo .nfo existente",
  "settings.plexmatchWriteOnImportLabel": "Escribir .plexmatch al importar",
  "settings.plexmatchWriteOnImportDescription":
    "Escribir archivos de pistas de Plex para coincidencia precisa de series sin adivinar nombres",
  "settings.minAvailabilityLabel": "Disponibilidad mínima",
  "settings.minAvailability.default": "Usar el predeterminado de la biblioteca",
  "settings.minAvailability.announced": "Anunciada",
  "settings.minAvailability.in_cinemas": "En cines",
  "settings.minAvailability.released": "Estrenada",
  "status.titleRequired": "El título es obligatorio.",
  "status.facetRequired": "El tipo es obligatorio.",
  "status.catalogAddSuccess": "{{name}} añadido al catálogo.",
  "status.catalogAddSuccessAutoSearch":
    "{{name}} añadido al catálogo. Búsqueda automática en cola.",
  "status.requestSubmitted": "Solicitud enviada para {{name}}.",
  "status.queueSuccess": "{{name}} en cola",
  "status.primaryMovieFileUpdated": "Archivo principal de película actualizado",
  "status.blocklistEntryCleared": "Lanzamiento bloqueado quitado",
  "status.episodeFilesDeleteQueued":
    "Eliminación de {{count}} archivos de episodios en cola",
  "status.episodeFilesDeleted": "Se eliminaron {{count}} archivos de episodios",
  "status.mediaFileDeleteQueued": "Eliminación del archivo multimedia en cola",
  "status.mediaFileDeleted": "Se eliminó el archivo multimedia",
  "status.queuedLatest": "Último lanzamiento puesto en cola para {{name}}",
  "status.nothingFound": "No se encontraron resultados.",
  "status.searchingTvdb": 'Buscando metadatos de TVDB para "{{query}}".',
  "status.foundTvdb": "{{count}} resultado(s) encontrado(s) en TVDB.",
  "status.foundNzb": "{{count}} resultado(s) encontrado(s) en NZBGeek.",
  "status.renamePreviewGenerated":
    "Vista previa de renombrado lista: {{renamable}} de {{total}} archivo(s) pueden ser renombrados.",
  "status.renameQueued":
    "Renombrando en segundo plano; el progreso aparece en Actividad.",
  "status.releaseMissingCandidateToken":
    "La versión seleccionada no tiene un token de candidato verificado.",
  "status.searchResultsExpired":
    "Los resultados de búsqueda caducaron; vuelve a buscar",
  "status.deleteCatalogConfirm":
    "¿Eliminar {{name}} del catálogo? Usa la opción de abajo para eliminar también los archivos locales.",
  "status.bulkMonitorSuccess": "Se monitorizaron {{count}} títulos.",
  "status.bulkMonitorPartial":
    "Se monitorizaron {{count}} títulos; {{failed}} fallaron.",
  "status.bulkMonitorFailed":
    "No se pudieron monitorizar los títulos seleccionados.",
  "status.bulkUnmonitorSuccess": "Se dejaron de monitorizar {{count}} títulos.",
  "status.bulkUnmonitorPartial":
    "Se dejaron de monitorizar {{count}} títulos; {{failed}} fallaron.",
  "status.bulkUnmonitorFailed":
    "No se pudieron dejar de monitorizar los títulos seleccionados.",
  "status.bulkTitleUpdateSuccess": "Se actualizaron {{count}} títulos.",
  "status.bulkTitleUpdatePartial":
    "Se actualizaron {{count}} títulos; {{failed}} fallaron.",
  "status.bulkTitleUpdateFailed":
    "No se pudieron actualizar los títulos seleccionados.",
  "status.bulkDeletePreviewFailed":
    "No se pudo preparar la vista previa de eliminación de {{failed}} títulos seleccionados.",
  "status.bulkTitleDeleteFailed":
    "No se pudieron eliminar los títulos seleccionados.",
  "status.bulkRenamePreviewFailed":
    "No se pudo previsualizar el renombrado de {{failed}} títulos.",
  "status.bulkRenameFailed":
    "No se pudieron renombrar los títulos seleccionados.",
  "status.bulkRenameQueued":
    "Renombrando {{count}} títulos en segundo plano; el progreso aparece en Actividad.",
  "status.bulkRenameForbidden":
    "No tienes permiso para renombrar títulos en todas las bibliotecas seleccionadas.",
  "status.titleMatchUpdated": "Coincidencia actualizada para {{name}}.",
  "status.languageChanged": "Idioma de la interfaz cambiado a {{language}}.",
  "status.languageSaveFailed":
    "No se pudo guardar el idioma en tu perfil; los demás navegadores mantienen su idioma actual.",
  "status.catalogViewSaveFailed":
    "No se pudo guardar este diseño en tu perfil; solo se aplica en este navegador.",
  "status.editingIndexer": "Editando indexador {{name}}",
  "status.editingDownloadClient": "Editando cliente de descarga {{name}}",
  "status.editingSubtitleProvider":
    "Editando el proveedor de subtítulos {{name}}",
  "status.deletingUser": "¿Eliminar usuario {{name}}?",
  "status.deletingUserListsWarning":
    "Las listas que sigue este usuario y su historial de sincronización también se eliminan.",
  "status.userDeleted": "Usuario {{name}} eliminado.",
  "status.userLoginEnabled": "Inicio de sesión activado para {{name}}.",
  "status.userLoginDisabled": "Inicio de sesión desactivado para {{name}}.",
  "status.deletingIndexer": "¿Eliminar indexador {{name}}?",
  "status.deletingSubtitleProvider":
    "¿Eliminar el proveedor de subtítulos {{name}}?",
  "status.userRequired":
    "El nombre de usuario y la contraseña son obligatorios.",
  "status.passwordRequired": "La contraseña es obligatoria.",
  "status.failedToCreate": "Error al crear el elemento.",
  "status.failedToDelete": "Error al eliminar el elemento.",
  "status.failedToLoad": "Error al cargar los datos.",
  "status.failedToUpdate": "Error al actualizar el elemento.",
  "status.managePermissionsRequired":
    "Se necesita Gestionar permisos para editar permisos.",
  "status.indexerCreated": "Indexador guardado.",
  "status.indexerUpdated": "Indexador actualizado.",
  "status.indexerSynced": "Indexadores gestionados por {{name}} sincronizados.",
  "status.mismatchRecoveryQueued":
    "Se pusieron en cola {{count}} elemento(s) de recuperación de discrepancias.",
  "status.titleScanSuccess":
    "Escaneo completo. {{imported}} importados, {{skipped}} omitidos, {{unmatched}} sin coincidencia.",
  "status.titleMonitoringEnabled": "Monitorización del título habilitada.",
  "status.titleMonitoringDisabled": "Monitorización del título deshabilitada.",
  "status.indexerDeleted": "Indexador {{name}} eliminado.",
  "plugins.failure.invalidConfig":
    "El plugin no pudo usar esta configuración. Revísala e inténtalo de nuevo.",
  "plugins.failure.authFailed":
    "El servicio rechazó los datos de acceso. Revisa la clave API, el usuario o la contraseña.",
  "plugins.failure.rateLimited":
    "El servicio pidió a Scryer que fuera más despacio. Inténtalo de nuevo dentro de un rato.",
  "plugins.failure.upstreamUnavailable":
    "No se pudo contactar con el servicio o no respondió. Revisa la dirección e inténtalo de nuevo.",
  "plugins.failure.unsupported": "El plugin no admite esta operación.",
  "plugins.failure.temporary":
    "El plugin tuvo un problema temporal. Inténtalo de nuevo dentro de un rato.",
  "plugins.failure.permanent":
    "El plugin no pudo completar esta solicitud. Volver a intentarlo no servirá hasta que algo cambie.",
  "plugins.failure.hostFailure":
    "El plugin se detuvo de forma inesperada. El registro de Scryer tiene los detalles.",
  "plugins.failure.timedOut": "El plugin tardó demasiado en responder.",
  "plugins.failure.resourceLimit": "El plugin se quedó sin memoria.",
  "plugins.failure.withDetail": "{{reason}} Detalles: {{detail}}",
  "plugins.failure.invalidUsernamePassword":
    "El servicio rechazó el usuario o la contraseña. Revisa ambos e inténtalo de nuevo.",
  "plugins.failure.invalidApiKey":
    "El servicio rechazó la clave API. Revisa la clave e inténtalo de nuevo.",
  "plugins.failure.invalidPasskey":
    "El servicio rechazó la passkey. Revisa la passkey e inténtalo de nuevo.",
  "plugins.failure.invalidCookie":
    "El servicio rechazó la cookie de sesión. Copia una cookie nueva desde tu navegador e inténtalo de nuevo.",
  "plugins.failure.captchaRequired":
    "El servicio pide un CAPTCHA. Inicia sesión una vez en su sitio web y vuelve a intentarlo.",
  "plugins.failure.twoFactorRequired":
    "El servicio exige un código de verificación en dos pasos para este inicio de sesión. Usa una clave API o una contraseña de aplicación.",
  "plugins.failure.accountBanned":
    "El servicio ha bloqueado esta cuenta. Ponte en contacto con el servicio para resolverlo.",
  "plugins.failure.accountDisabled":
    "El servicio ha desactivado esta cuenta. Revisa la cuenta en el sitio web del servicio.",
  "plugins.failure.endpointNotFound":
    "No se encontró el servicio en esta dirección. Revisa la URL y la ruta base.",
  "plugins.failure.tlsError":
    "No se pudo establecer una conexión segura con el servicio. Revisa la dirección y su certificado.",
  "plugins.failure.invalidResponse":
    "El servicio envió una respuesta que el plugin no pudo leer. Comprueba que la dirección apunte al servicio correcto.",
  "plugins.failure.quotaExceeded":
    "La cuenta agotó su cuota en el servicio. Espera a que se restablezca o aumenta el límite.",
  "plugins.failure.itemNotFound": "El servicio ya no tiene este elemento.",
  "plugins.failure.downloadRejected":
    "El cliente de descargas rechazó esta descarga.",
  "plugins.failure.pathNotWritable":
    "El plugin no pudo escribir en la carpeta configurada. Comprueba que exista y que se pueda escribir en ella.",
  "plugins.failure.unknown": "El plugin informó de un problema: {{code}}.",
  "status.testingIndexerConnection": "Probando conexión…",
  "status.indexerConnectionTestPassed":
    "Prueba de conexión del indexador exitosa.",
  "status.indexerConnectionTestFailed":
    "Prueba de conexión del indexador fallida.",
  "status.testingSubtitleProviderConnection":
    "Probando la conexión con el proveedor de subtítulos…",
  "status.subtitleProviderConnectionTestPassed":
    "La prueba de conexión con el proveedor de subtítulos se superó.",
  "status.subtitleProviderConnectionTestFailed":
    "La prueba de conexión con el proveedor de subtítulos falló.",
  "status.ruleCreated": "Regla guardada.",
  "status.ruleUpdated": "Regla actualizada.",
  "status.ruleDeleted": "Regla {{name}} eliminada.",
  "status.ruleToggled": "Regla {{name}} {{state}}.",
  "status.editingRule": "Editando regla {{name}}",
  "status.deletingRule": "¿Eliminar regla {{name}}?",
  "status.mediaServerCreated": "Conexión con el servidor multimedia guardada.",
  "status.mediaServerRefreshSubscriptionFailed":
    "Conexión con el servidor multimedia guardada, pero no se crearon estas suscripciones de actualización de biblioteca: {{events}}. {{reason}}",
  "status.mediaServerUpdated":
    "Conexión con el servidor multimedia actualizada.",
  "status.mediaServerDeleted": "Servidor multimedia {{name}} eliminado.",
  "status.plexServersDiscovered": "Servidores Plex cargados.",
  "status.editingMediaServer": "Editando el servidor multimedia {{name}}",
  "status.deletingMediaServer": "¿Eliminar el servidor multimedia {{name}}?",
  "status.testingMediaServerConnection": "Probando la conexión con {{server}}…",
  "status.mediaServerConnectionTestPassed":
    "La prueba de conexión con {{server}} se superó.",
  "status.mediaServerConnectionTestFailed":
    "La prueba de conexión con {{server}} falló.",
  "status.downloadClientCreated": "Cliente de descarga guardado.",
  "status.downloadClientUpdated": "Cliente de descarga actualizado.",
  "status.downloadClientDeletedWithMappings":
    "Cliente de descarga {{name}} eliminado. {{count}} indexador(es) volvieron a Automático.",
  "status.indexerDownloadClientMappingSaving":
    "Guardando el enrutamiento de clientes de descarga…",
  "status.indexerDownloadClientMappingSaved":
    "Enrutamiento de clientes de descarga guardado para {{name}}.",
  "status.testingDownloadClient": "Probando conexión de {{client}}…",
  "status.downloadClientConnectionTestPassed":
    "Prueba de conexión de {{client}} exitosa.",
  "status.downloadClientConnectionTestFailed":
    "Prueba de conexión de {{client}} fallida.",
  "status.autoSearchNoCandidates":
    "No se encontró ninguna release para {{name}}: ningún indexador devolvió candidatos. Revisa las categorías de enrutamiento y el estado de los indexadores.",
  "status.autoSearchAllRejected":
    "No se encontró ninguna release para {{name}}: la búsqueda automática rechazó los {{count}} candidatos. {{reasons}}",
  "status.queueFailed": "La operación de cola falló.",
  "status.grabFailed": "La captura falló.",
  "status.grabResultUnavailable":
    "La captura terminó, pero su resultado ya no está disponible. Revisa la cola de descargas.",
  "status.grabOutcomeUnknown":
    "No se pudo seguir la captura hasta el final. Revisa la cola de descargas.",
  "status.apiError": "La solicitud falló",
  "status.permissionDenied": "No tienes permiso para esta acción.",
  "user.created": "Usuario {{name}} creado.",
  "user.permissionsUpdated": "Permisos actualizados para {{name}}.",
  "user.passwordUpdated": "Contraseña actualizada para {{name}}.",
  "user.mfaReset": "Factores de autenticación de {{name}} restablecidos.",
  "profile.accountInfo": "Cuenta",
  "profile.appearance": "Aspecto",
  "profile.facetVisibility": "Tipos de contenido",
  "profile.facetVisibilityDescription":
    "Elige qué tipos de contenido aparecen en la navegación, el descubrimiento, la búsqueda y los selectores. Los títulos que ya tienes siguen accesibles.",
  "profile.facetVisibilityLastVisible":
    "Al menos un tipo de contenido debe seguir visible.",
  "profile.facetVisibilityDisabledByAdmin":
    "Un administrador desactivó este tipo de contenido para todos.",
  "profile.facetVisibilitySaved": "Preferencia de tipos de contenido guardada.",
  "profile.appearanceDescription":
    "Personaliza el aspecto de Scryer para tu cuenta.",
  "profile.highlightColor": "Color de resaltado",
  "profile.highlightColorHelp":
    "Se usa en la selección, la navegación activa, las insignias y las acciones principales.",
  "profile.highlightColorCustom": "Color personalizado",
  "profile.highlightColorModel": "Modelo de color",
  "profile.highlightColorApply": "Aplicar color",
  "profile.highlightColorCancel": "Cancelar",
  "profile.highlightColorSaved": "Color de resaltado actualizado.",
  "profile.highlightColorSaveFailed":
    "No se pudo actualizar el color de resaltado.",
  "color.indigo": "Índigo",
  "color.violet": "Violeta",
  "color.sky": "Cielo",
  "color.teal": "Verde azulado",
  "color.emerald": "Esmeralda",
  "color.green": "Verde",
  "color.cyan": "Cian",
  "color.rose": "Rosa",
  "color.red": "Rojo",
  "color.fuchsia": "Fucsia",
  "profile.changePassword": "Cambiar contraseña",
  "profile.currentPassword": "Contraseña actual",
  "profile.newPassword": "Nueva contraseña",
  "profile.confirmPassword": "Confirmar contraseña",
  "profile.passwordMismatch": "Las contraseñas no coinciden",
  "profile.passwordUpdated": "Contraseña actualizada correctamente.",
  "profile.passkeys": "Llaves de acceso",
  "profile.passkeysDescription":
    "Añade o elimina llaves de acceso para iniciar sesión más rápido en tus dispositivos.",
  "profile.passkeyAdd": "Añadir llave de acceso",
  "profile.passkeyAdding": "Añadiendo llave de acceso…",
  "profile.passkeyLabel": "Llave de acceso",
  "profile.passkeyCreatedAt": "Creada",
  "profile.passkeyLastUsedAt": "Último uso",
  "profile.passkeyNeverUsed": "Nunca usada",
  "profile.passkeyAdded": "Llave de acceso añadida.",
  "profile.passkeyDeleted": "Llave de acceso eliminada.",
  "profile.passkeyDeleteConfirmTitle": "¿Eliminar la llave de acceso?",
  "profile.passkeyDeleteConfirmDescription":
    "Esta llave de acceso ya no podrá iniciar sesión en tu cuenta.",
  "profile.passkeyDeleteFailed": "No se pudo eliminar la llave de acceso.",
  "profile.passkeyOperationFailed": "La solicitud de llave de acceso falló.",
  "profile.totp": "Aplicación de autenticación",
  "profile.totpDescription":
    "Usa un código de un solo uso de 1Password u otro autenticador para la verificación reforzada.",
  "profile.totpStartEnrollment": "Configurar autenticador",
  "profile.totpOpenSetupLink": "Abrir enlace de configuración",
  "profile.totpSecret": "Clave de configuración",
  "profile.totpCode": "Código de un solo uso",
  "profile.totpVerifyAndEnable": "Verificar y activar",
  "profile.totpEnabled": "Aplicación de autenticación activada.",
  "profile.totpDisabled": "Aplicación de autenticación desvinculada.",
  "profile.totpEnabledAt": "Activada",
  "profile.totpLastUsedAt": "Último uso",
  "profile.totpRecoveryRemaining": "Códigos de recuperación restantes",
  "profile.totpRecoveryCodes": "Códigos de recuperación",
  "profile.totpActionDescription":
    "Introduce un código del autenticador para gestionar este autenticador.",
  "profile.totpDisable": "Desvincular autenticador",
  "profile.totpRegenerateRecoveryCodes": "Nuevos códigos de recuperación",
  "profile.totpRecoveryCodesRegenerated":
    "Códigos de recuperación regenerados.",
  "profile.totpOperationFailed": "La solicitud al autenticador falló.",
  "profile.linkedAccountsEmpty": "Aún no hay cuentas externas vinculadas.",
  "profile.linkedAccountsLoadFailed":
    "No se pudieron cargar las cuentas vinculadas.",
  "profile.linkAccountLoadFailed":
    "No se pudieron cargar las opciones de vinculación.",
  "profile.linkedAccountConnection": "Conexión",
  "profile.linkedAccountUnknownConnection": "Conexión desconocida",
  "profile.linkedAccountStatus": "Estado",
  "profile.linkJellyfinAccount": "Vincular Jellyfin / Silo",
  "profile.linkPlexAccount": "Vincular Plex",
  "profile.linkAccountConnection": "Conexión",
  "profile.linkAccountUsername": "Nombre de usuario",
  "profile.linkAccountChooseAccount": "Elige una cuenta",
  "profile.linkAccountAlreadyLinked": "{{username}} (ya vinculada)",
  "profile.linkAccountPassword": "Contraseña",
  "profile.linkAccountPasswordlessHint":
    "Déjalo en blanco si esta cuenta de Jellyfin no tiene contraseña. Las cuentas sin contraseña se pueden vincular, pero no se pueden usar para iniciar sesión en Scryer.",
  "profile.linkAccountSubmit": "Vincular cuenta",
  "profile.linkAccountCancel": "Cancelar",
  "profile.linkAccountNoConnections":
    "No hay ninguna conexión apta disponible.",
  "profile.linkAccountLinked": "Cuenta externa vinculada.",
  "profile.linkAccountFailed": "No se pudo vincular la cuenta externa.",
  "profile.signInWithPlexToLink": "Iniciar sesión con Plex",
  "profile.unlinkAccount": "Desvincular",
  "profile.linkedAccountUnlinked": "Cuenta vinculada quitada.",
  "profile.linkedAccountUnlinkFailed": "No se pudo desvincular la cuenta.",
  "auth.signIn": "Iniciar sesión",
  "auth.signingIn": "Iniciando sesión…",
  "auth.username": "Usuario",
  "auth.password": "Contraseña",
  "auth.totpCode": "Código de un solo uso",
  "auth.signInFailedGeneric":
    "El inicio de sesión falló. Revisa tus datos de inicio de sesión e inténtalo de nuevo.",
  "auth.signInRateLimited":
    "Demasiados intentos de inicio de sesión. Espera un momento e inténtalo de nuevo.",
  "auth.signInWithScryerPassword": "Iniciar sesión con la contraseña de Scryer",
  "auth.signInWithJellyfin": "Iniciar sesión con Jellyfin / Silo",
  "auth.jellyfinFailed": "El inicio de sesión con Jellyfin falló.",
  "auth.signInWithPlex": "Iniciar sesión con Plex",
  "auth.plexFailed": "El inicio de sesión con Plex falló.",
  "auth.plexPinFlowPending":
    "Completa el inicio de sesión en la ventana de Plex.",
  "auth.passkeySigningIn": "Iniciando sesión con llave de acceso…",
  "auth.passkeyUnsupported": "Este navegador no admite llaves de acceso.",
  "auth.passkeyCancelled": "Se canceló la solicitud de llave de acceso.",
  "auth.totpCodeRequired":
    "Introduce tu código de un solo uso de Scryer para terminar de iniciar sesión.",
  "auth.mfaSetupTitle": "Configurar MFA de Scryer",
  "auth.mfaSetupDescription":
    "El inicio de sesión funcionó. Configura ahora los códigos de un solo uso de Scryer para que los próximos inicios de sesión se puedan verificar.",
  "auth.mfaSetupStartFailed": "No se pudo iniciar la configuración de MFA.",
  "auth.mfaSetupCompleteFailed":
    "No se pudo completar la configuración de MFA.",
  "auth.mfaSetupCancel": "Volver a iniciar sesión",
  "auth.mfaRecoveryCodesDescription":
    "Guarda estos códigos de recuperación en un lugar seguro. Cada código se puede usar una vez si no puedes acceder a tu autenticador.",
  "auth.continue": "Continuar",
  "auth.logoutButton": "Cerrar sesión",
  "nav.wanted": "Buscados",
  "wanted.title": "Elementos buscados",
  "wanted.refreshing": "Actualizando…",
  "wanted.filterTitle": "Filtro de títulos",
  "wanted.filterTitlePlaceholder": "Filtrar títulos…",
  "wanted.colLatestDecision": "Última decisión",
  "wanted.totalCount": "{{count}} elementos",
  "wanted.colTitle": "Título",
  "wanted.colType": "Tipo",
  "wanted.colStatus": "Estado",
  "wanted.colConvergence": "Convergencia",
  "wanted.colLastSearch": "Última búsqueda",
  "wanted.colIndexers": "Indexadores",
  "wanted.convergence.searching": "Buscando {{covered}}/{{routed}}",
  "wanted.convergence.converged": "Vigilando RSS",
  "wanted.convergence.convergedHint":
    "Se buscó en todos los indexadores; los nuevos lanzamientos llegan por RSS. Ejecuta una búsqueda para volver a comprobar.",
  "wanted.convergence.deferred": "Esperando cuota del indexador",
  "wanted.convergence.deferredHint":
    "Todos los indexadores restantes están en enfriamiento o sin cuota; la búsqueda se reanuda automáticamente.",
  "wanted.convergence.queuedHot": "En cola · reciente",
  "wanted.convergence.queuedCold": "En cola · fondo de catálogo",
  "wanted.searchJobStarted": "Búsqueda iniciada.",
  "wanted.searchJobProgress":
    "{{processed}}/{{total}} pasos de búsqueda completados. {{title}}",
  "wanted.searchNoEligibleWork":
    "Ningún elemento monitorizado necesita descargarse ni mejorarse.",
  "wanted.searchNoAcceptableReleases":
    "Búsqueda completada; no se encontraron lanzamientos aceptables.",
  "wanted.searchSnapshotMissing":
    "La respuesta de la búsqueda estaba incompleta. Revisa Actividad antes de volver a intentarlo.",
  "wanted.searchInvalidSeason":
    "No se pudo identificar esta temporada. Actualiza el título e inténtalo de nuevo.",
  "wanted.searchJobComplete":
    "Búsqueda finalizada: {{processed}} buscados, {{grabbed}} capturados, {{failed}} fallidos.",
  "wanted.searchJobCancelled":
    "Búsqueda cancelada tras {{processed}} elementos; {{grabbed}} capturados.",
  "wanted.colPhase": "Fase",
  "wanted.colScore": "Puntuación",
  "wanted.searchNow": "Buscar ahora",
  "wanted.pause": "Pausar",
  "wanted.resume": "Reanudar",
  "wanted.actionRecoverMismatch": "Recuperar discrepancia",
  "wanted.status.wanted": "Pendiente",
  "wanted.status.grabbed": "Capturado",
  "wanted.status.completed": "Completado",
  "wanted.status.paused": "Pausado",
  "wanted.type.movie": "Película",
  "wanted.type.episode": "Episodio",
  "wanted.type.seriesMovie": "Película de serie",
  "wanted.decision.eligible": "Apto",
  "wanted.decision.titleMismatch": "Título no coincide",
  "wanted.decision.titleYearMismatch": "Año distinto",
  "wanted.decision.episodicReleaseForMovie": "Episodios, no una película",
  "wanted.decision.episodeMismatch": "El episodio no coincide",
  "wanted.decision.categoryMismatch": "La categoría no coincide",
  "wanted.decision.ambiguousIdentity": "Identidad ambigua",
  "wanted.decision.qualityBlocked": "Bloqueado por calidad",
  "wanted.decision.episodeAvailabilityBlocked": "Esperando la fecha de emisión",
  "wanted.decision.minimumSeeders": "Muy pocos seeders",
  "wanted.decision.packBelowMissingThreshold":
    "Paquete por debajo del umbral de faltantes",
  "wanted.decision.packForSingleEpisode": "Paquete para un solo episodio",
  "wanted.decision.upgradeRejected": "Actualización rechazada",
  "wanted.decision.pendingDelay": "Retraso pendiente",
  "wanted.decision.alreadyActive": "Ya activo",
  "wanted.decision.queuedItemBlocksUpgrade": "Esperando a la descarga actual",
  "wanted.decision.acceptInitial": "Aceptar inicial",
  "wanted.decision.acceptUpgrade": "Aceptar mejora",
  "wanted.decision.rejectInsufficientDelta": "Diferencia insuficiente",
  "wanted.decision.rejectCooldown": "En enfriamiento",
  "wanted.decision.rejectNotAllowed": "No permitido",
  "wanted.loadingDecisions": "Cargando decisiones de lanzamiento…",
  "wanted.noDecisions": "No se han registrado decisiones de lanzamiento aún.",
  "wanted.noItems": "No se encontraron elementos buscados.",
  "wanted.context.movie": "Artículo buscado de película",
  "wanted.context.episode": "Artículo buscado del episodio",
  "wanted.context.seasonEpisode":
    "Artículo buscado del episodio de la temporada {{seasonNumber}}",
  "wanted.context.seriesMovie": "Artículo buscado de película de serie.",
  "wanted.prev": "Anterior",
  "wanted.next": "Siguiente",
  "wanted.timeNow": "ahora",
  "wanted.timeHoursMinutes": "{{hours}}h {{minutes}}m",
  "wanted.timeMinutes": "{{minutes}}m",
  "wanted.decRelease": "Lanzamiento",
  "wanted.decDecision": "Decisión",
  "wanted.decScore": "Puntuación",
  "wanted.decDelta": "Delta",
  "wanted.decSize": "Tamaño",
  "wanted.decDate": "Fecha",
  "wanted.scoreBreakdown": "Desglose de la puntuación",
  "wanted.tabWanted": "Elementos buscados",
  "wanted.tabCutoff": "Límite no alcanzado",
  "wanted.tabWaiting": "En espera de disponibilidad",
  "waiting.title": "En espera de disponibilidad",
  "waiting.noItems":
    "Ninguna película monitorizada está esperando su disponibilidad.",
  "cutoff.title": "Mejoras",
  "cutoff.searchAll": "Buscar todos",
  "cutoff.searchProgress": "Buscando {{current}} de {{total}}…",
  "cutoff.colTitleEpisode": "Título / Episodio",
  "cutoff.colCurrentQuality": "Actual",
  "cutoff.colTargetQuality": "Objetivo",
  "cutoff.noItems":
    "Todas las películas y episodios monitorizados cumplen el límite de su perfil de calidad.",
  "cutoff.totalCount": "{{count}} elementos por debajo del límite",
  "cutoff.filterFacet": "Tipo",
  "cutoff.allFacets": "Todos los tipos",
  "settings.notifications": "Notificaciones",
  "settings.notificationChannels": "Canales",
  "settings.notificationSubscriptions": "Suscripciones",
  "settings.notificationChannelCreate": "Añadir canal",
  "settings.notificationChannelCreateNew": "Crear nuevo canal",
  "settings.notificationChannelUpdate": "Actualizar canal",
  "settings.notificationSubscriptionCreate": "Añadir suscripción",
  "settings.notificationSubscriptionCreateNew": "Crear nueva suscripción",
  "settings.notificationSubscriptionUpdate": "Actualizar suscripción",
  "settings.notificationChannelConfirmDiscardTitle":
    "¿Descartar las ediciones actuales del canal?",
  "settings.notificationChannelConfirmDiscardDescription":
    "Se perderán las ediciones actuales del canal de notificaciones.",
  "settings.notificationSubscriptionConfirmDiscardTitle":
    "¿Descartar las ediciones actuales de la suscripción?",
  "settings.notificationSubscriptionConfirmDiscardDescription":
    "Se perderán las ediciones actuales de la suscripción de notificaciones.",
  "settings.notificationNoChannels":
    "No hay canales de notificación configurados.",
  "settings.notificationNoSubscriptions":
    "No hay suscripciones de notificación configuradas.",
  "settings.notificationEventType": "Tipo de evento",
  "settings.notificationScope": "Alcance",
  "settings.notificationScope.global": "Global",
  "settings.notificationScope.facet": "Faceta",
  "settings.notificationScope.title": "Título",
  "settings.notificationScopeId": "ID de alcance",
  "settings.notificationScopeIdPlaceholderTitle": "ID del título",
  "settings.notificationChannel": "Canal",
  "settings.notificationTest": "Probar",
  "settings.notificationTestSuccess":
    "Notificación de prueba enviada correctamente.",
  "settings.notificationTestFailed": "La notificación de prueba falló.",
  "settings.notificationProviderType": "Tipo de proveedor",
  "settings.notificationNoProviders":
    "No hay plugins de notificación instalados. Instala un plugin de notificación desde la página de Plugins.",
  "settings.notificationJellyfinSubscriptionHint":
    "Importación completada es el disparador habitual del escaneo de Jellyfin / Silo tras la importación. Aquí solo están disponibles los eventos de Jellyfin / Silo que pueden actualizar la biblioteca.",
  "settings.notificationEvent.grab": "Lanzamiento capturado",
  "settings.notificationEvent.download": "La descarga falló",
  "settings.notificationEvent.upgrade": "Actualización importada",
  "settings.notificationEvent.importComplete": "Importar Completados",
  "settings.notificationEvent.importRejected": "Importación bloqueada",
  "settings.notificationEvent.rename": "Archivo renombrado",
  "settings.notificationEvent.titleAdded": "Título añadido",
  "settings.notificationEvent.titleDeleted": "Título eliminado",
  "settings.notificationEvent.titleMoved": "Título movido",
  "settings.notificationEvent.fileDeleted": "Archivo eliminado",
  "settings.notificationEvent.fileRestored": "Archivo restaurado",
  "settings.notificationEvent.fileDeletedForUpgrade":
    "Archivo eliminado para actualización",
  "settings.notificationEvent.postProcessingCompleted":
    "Postprocesamiento completado",
  "settings.notificationEvent.subtitleDownloaded": "Subtítulo descargado",
  "settings.notificationEvent.subtitleSearchFailed":
    "Error en la búsqueda de subtítulos",
  "settings.notificationEvent.mediaRequestSubmitted":
    "Solicitud de medios enviada",
  "settings.notificationEvent.mediaRequestApproved":
    "Solicitud de medios aprobada",
  "settings.notificationEvent.mediaRequestRejected":
    "Solicitud de medios rechazada",
  "settings.notificationEvent.mediaRequestCanceled":
    "Solicitud de medios cancelada",
  "settings.notificationEvent.healthIssue": "Problema de salud",
  "settings.notificationEvent.healthRestored": "Salud restaurada",
  "settings.notificationEvent.applicationUpdate":
    "Actualización de la aplicación",
  "settings.notificationEvent.manualInteractionRequired":
    "Interacción manual requerida",
  "settings.notificationEvent.test": "Notificación de prueba",
  "settings.notificationEvent.listTitleAdded": "Título añadido por lista",
  "settings.notificationEvent.listRequestSubmitted":
    "Solicitud de lista enviada",
  "settings.notificationEvent.listItemHeld": "Elemento de lista retenido",
  "settings.notificationEvent.listTitleLeft": "Título salió de la lista",
  "settings.notificationEvent.listSyncFailed":
    "Falló la sincronización de lista",
  "settings.notificationEvent.listUnfollowed": "Lista dejada de seguir",
  "status.notificationChannelCreated": "Canal de notificación guardado.",
  "status.notificationChannelUpdated": "Canal de notificación actualizado.",
  "status.notificationChannelDeleted":
    "Canal de notificación {{name}} eliminado.",
  "status.notificationSubscriptionCreated":
    "Suscripción de notificación guardada.",
  "status.notificationSubscriptionUpdated":
    "Suscripción de notificación actualizada.",
  "status.notificationSubscriptionDeleted":
    "Suscripción de notificación eliminada.",
  "status.editingNotificationChannel": "Editando canal {{name}}",
  "status.deletingNotificationChannel":
    "¿Eliminar canal de notificación {{name}}?",
  "status.editingNotificationSubscription": "Editando suscripción",
  "status.deletingNotificationSubscription":
    "¿Eliminar esta suscripción de notificación?",
  "wanted.tabPending": "Pendientes",
  "pending.title": "Lanzamientos pendientes",
  "pending.noItems": "Sin lanzamientos pendientes.",
  "pending.colRelease": "Lanzamiento",
  "pending.colScore": "Puntuación",
  "pending.colSize": "Tamaño",
  "pending.colIndexer": "Indexador",
  "pending.colAddedAt": "Añadido",
  "pending.colDelayUntil": "Disponible",
  "pending.colReason": "Motivo",
  "pending.colRole": "Rol",
  "pending.role.primary": "Principal",
  "pending.role.fallback": "Alternativa",
  "pending.status.needsReview": "Requiere revisión",
  "pending.phase.needsReview": "Revisión",
  "pending.forceGrab": "Descargar ahora",
  "pending.dismiss": "Descartar",
  "pending.grabbed": "Lanzamiento descargado.",
  "pending.grabRejected":
    "Captura rechazada: el lanzamiento está bloqueado o no está disponible.",
  "pending.dismissed": "Lanzamiento descartado.",
  "setup.welcomeTitle": "Bienvenido a Scryer",
  "setup.welcomeDescription": "Configuremos lo esencial para empezar.",
  "setup.freshSetup": "Configurar desde cero",
  "setup.freshSetupDescription":
    "Configura rutas de medios, instala proveedores como qBittorrent, y añade clientes e indexadores paso a paso.",
  "setup.importSetup": "Importar desde Sonarr / Radarr",
  "setup.importSetupDescription": "Trae tu configuración existente a Scryer.",
  "setup.restoreSetup": "Restaurar desde una copia de seguridad",
  "setup.restoreSetupDescription":
    "Sube un paquete de copia de seguridad de Scryer y restaura esta instancia nueva.",
  "setup.stepPersona": "Perfil",
  "setup.stepMediaPaths": "Rutas de medios",
  "setup.stepPlugins": "Plugins",
  "setup.stepDownloadClient": "Cliente de descarga",
  "setup.stepIndexer": "Indexador",
  "setup.stepSummary": "Resumen",
  "setup.stepConnect": "Conectar",
  "setup.stepRestore": "Restaurar",
  "setup.restoreTitle": "Restaurar desde un paquete de copia de seguridad",
  "setup.restoreDropTargetTitle":
    "Arrastra y suelta aquí un paquete de copia de seguridad",
  "setup.restoreDropTargetFormats":
    "Solo se admiten copias de seguridad cifradas .enc.",
  "setup.restoreSelectFile": "Seleccionar archivo",
  "setup.restoreClearFile": "Borrar la selección",
  "setup.restoreNoFile":
    "Elige un paquete de copia de seguridad para continuar.",
  "setup.restorePasswordRequired":
    "Introduce la contraseña del paquete antes de continuar.",
  "setup.restoreInspect": "Inspeccionar paquete",
  "setup.restoreApply": "Restaurar ahora",
  "setup.restoreChooseAnother": "Elegir otro paquete",
  "setup.restoreSummaryTitle": "Contenido del paquete",
  "setup.restoreConfirmDescription":
    "Esto sustituye la base de datos de la configuración nueva, escribe los secretos de la instancia restaurada y reinicia Scryer en la instancia restaurada.",
  "setup.restoreRefusal.deadlineExceeded":
    "La restauración superó su límite de una hora y se detuvo de forma segura. Inténtalo de nuevo.",
  "setup.restoreRefusal.maintenanceActive":
    "Ya hay una restauración o recuperación en curso. Espera a que termine.",
  "setup.restoreRefusal.interrupted":
    "La restauración se interrumpió antes de terminar. Inténtalo de nuevo.",
  "setup.restoreRefusal.attemptNotFound":
    "Este intento de restauración ya no existe. Vuelve a iniciar la restauración.",
  "setup.restoreRefusal.recoveryRequired":
    "No se pudo confirmar que la restauración fuera segura. Revisa los registros del servidor antes de volver a intentarlo.",
  "setup.restoreRefusal.operationInvalid":
    "Las solicitudes de restauración deben enviarse por separado. Recarga la página e inténtalo de nuevo.",
  "setup.restoreRefusal.restartFailed":
    "La restauración se preparó, pero Scryer no pudo reiniciarse en ella. Reintentar la restauración vuelve a ejecutar el reinicio sin preparar la copia de seguridad dos veces, o reinicia Scryer para terminar.",
  "setup.restoreCreatedAt": "Creada",
  "setup.restoreSourceVersion": "Versión de origen",
  "setup.restoreSourceEngine": "Motor de origen",
  "setup.restoreMigrationKey": "Clave de migración de origen",
  "setup.restoreTotalRows": "Total de filas",
  "setup.personaTitle": "Preferencias de calidad",
  "setup.personaDescription":
    "Elige un objetivo de calidad y enfoque de puntuación para cada tipo de contenido.",
  "setup.facetMovies": "Películas",
  "setup.facetSeries": "Series",
  "setup.facetAnime": "Anime",
  "setup.qualityTarget": "Calidad",
  "setup.scoringFocus": "Perfil",
  "setup.personaBalancedDesc":
    "Valores predeterminados razonables para la mayoría. Buena calidad sin perseguir remux.",
  "setup.personaAudiophileDesc":
    "Máxima fidelidad. Prioriza BluRay, remux, audio sin pérdida, HDR y archivos grandes.",
  "setup.personaEfficientDesc":
    "Mejor calidad por GB. Prefiere x265, WEB-DL, encodes compactos.",
  "setup.personaCompatibleDesc":
    "Funciona en todo. H.264 sobre H.265, evita Dolby Vision, amplia compatibilidad.",
  "setup.pluginsTitle": "Instala los proveedores que quieras usar",
  "setup.pluginsDescription":
    "Algunos servicios, como qBittorrent, se añaden como plugins antes de poder configurarlos en Scryer.",
  "setup.pluginsBuiltInTitle": "Ya incluidos",
  "setup.pluginsBuiltInDescription":
    "NZBGet y SABnzbd están listos para configurar sin instalar nada extra.",
  "setup.pluginsAvailableHint":
    "Instala los plugins oficiales que planeas usar en este host. Puedes cambiarlos después en Ajustes.",
  "setup.pluginsNoneFound":
    "No se encontraron plugins. Actualiza el registro o continúa con los proveedores integrados.",
  "setup.recommendedHeading": "Recomendados",
  "setup.recommendedHint":
    "Los plugins que necesitan la mayoría de configuraciones. Instala los que encajen con cómo usas Scryer.",
  "setup.recommendedArchiveTitle": "Extracción de archivos comprimidos",
  "setup.recommendedArchiveReason":
    "Instálalo si usas torrents o descargas subtítulos. Ambos suelen llegar empaquetados en archivos comprimidos RAR o ZIP.",
  "setup.recommendedQbittorrentTitle": "qBittorrent",
  "setup.recommendedSubtitlesTitle": "Subtítulos",
  "setup.recommendedSubtitlesReason":
    "Instálalo si Scryer gestiona tus subtítulos. Enhanced Sync alinea los subtítulos con tu vídeo, OpenSubtitles cubre películas y TV, y Jimaku y AnimeTosho cubren el anime.",
  "setup.recommendedAdvancedIndexersTitle": "Indexadores avanzados",
  "setup.recommendedAdvancedIndexersReason":
    "Instálalo si usas los indexadores más complejos de Prowlarr, los que se basan en su motor Cardigann.",
  "setup.recommendedMediaServerTitle": "Servidor multimedia",
  "setup.recommendedMediaServerReason":
    "Actualiza tu servidor multimedia cuando Scryer importa algo. Elige el que uses.",
  "setup.rulePacksHeading": "Paquetes de reglas",
  "setup.rulePacksHint":
    "Reglas de puntuación de la comunidad que ayudan a Scryer a elegir el mejor lanzamiento. Puedes ajustarlas más tarde en Ajustes → Reglas.",
  "setup.rulePackTrashTitle": "TRaSH Guides",
  "setup.rulePackTrashReason":
    "Puntúa los lanzamientos según las recomendaciones de TRaSH Guides sobre grupos de lanzamiento, audio, HDR, tamaño y lanzamientos no deseados.",
  "setup.rulePackSeadexTitle": "SeaDex",
  "setup.rulePackSeadexReason":
    "Actívalo si coleccionas anime. Prefiere los lanzamientos que SeaDex lista como los mejores disponibles.",
  "setup.rulePackUnavailable":
    "No disponible en este momento. Actualiza el registro para volver a intentarlo.",
  "setup.otherPluginsHeading": "Más plugins",
  "setup.mediaPathsTitle": "¿Dónde se almacenan tus medios?",
  "setup.mediaPathsDescription":
    "Establece las carpetas raíz donde Scryer organizará tus películas y series.",
  "setup.moviesPath": "Ruta de películas",
  "setup.seriesPath": "Ruta de series",
  "setup.animePath": "Ruta de anime",
  "setup.optional": "(opcional)",
  "setup.browse": "Explorar",
  "setup.addMediaFolder": "Añadir carpeta",
  "setup.removeMediaFolder": "Quitar carpeta",
  "setup.mediaPathsNoneChosen":
    "No se eligió ninguna carpeta, así que esta biblioteca mantiene las carpetas que tiene.",
  "setup.mediaPathNotReachable": "Aún no accesible",
  "setup.mediaPathsNotReachableWarning":
    "Algunas rutas de medios aún no son accesibles. Se guardaron y pueden cambiarse después en Ajustes.",
  "setup.mediaPathsStoredRootsLoaded":
    "Se cargaron las carpetas guardadas de tus bibliotecas y sustituyeron la lista. Revisa las carpetas y pulsa Siguiente de nuevo.",
  "setup.mediaPathsVerificationUnavailable":
    "No se pudieron verificar estas rutas. Puedes continuar y cambiarlas después en Ajustes.",
  "setup.downloadClientTitle": "Añadir un cliente de descarga",
  "setup.downloadClientDescription":
    "Scryer envía las descargas a tu cliente preferido. Los plugins instalados en el paso anterior aparecerán aquí.",
  "setup.indexerTitle": "Añadir un indexador",
  "setup.indexerDescription":
    "Los indexadores proporcionan la base de datos de lanzamientos que Scryer consulta.",
  "setup.summaryTitle": "Todo listo",
  "setup.summaryDescription":
    "Esto es lo que configuraste. Puedes cambiar cualquier cosa después en Ajustes.",
  "setup.summaryPersona": "Perfil",
  "setup.summaryMediaPaths": "Rutas de medios",
  "setup.summaryDownloadClient": "Cliente de descarga",
  "setup.summaryIndexer": "Indexador",
  "setup.next": "Siguiente",
  "setup.back": "Atrás",
  "setup.finish": "Finalizar configuración",
  "setup.importOnly": "Solo importar",
  "setup.importAndScan": "Importar y escanear",
  "setup.connectionSuccess": "Conexión exitosa",
  "setup.connectionFailed": "Conexión fallida",
  "setup.saved": "Guardado",
  "setup.required": "Este campo es obligatorio",
  "setup.skip": "Omitir",
  "setup.skipSetup": "Omitir configuración completa",
  "setup.skipping": "Omitiendo…",
  "setup.findApiKey": "Encuentra tu clave API",
  "setup.connectAndScan": "Conectar y escanear",
  "setup.connectError": "Conexión fallida",
  "setup.connected": "conectado",
  "setup.notSupported": "No soportado",
  "setup.importing": "Importando…",
  "setup.summaryImportedClients": "Clientes de descarga importados",
  "setup.summaryImportedIndexers": "Indexadores importados",
  "setup.monitorWarmupTitle":
    "Preparando la importación del estado de monitorización",
  "setup.monitorWarmupDescription":
    "Scryer está obteniendo el estado de monitorización en segundo plano para que el paso final de importación sea más rápido.",
  "setup.monitorWarmupQueued": "Esperando los detalles del progreso…",
  "setup.monitorWarmupLoadingIndexers": "Detectando indexadores",
  "setup.monitorWarmupLoadingMovies": "Cargando películas",
  "setup.monitorWarmupLoadingSeries": "Cargando series",
  "setup.monitorWarmupLoadingEpisodes": "Cargando episodios",
  "setup.monitorWarmupBuildingSnapshot": "Creando la instantánea",
  "setup.monitorWarmupReady": "Listo",
  "setup.monitorWarmupFailed":
    "La preparación en segundo plano encontró un error. Scryer lo reintentará cuando inicies la importación.",
  "setup.monitorWarmupCanceled":
    "La preparación en segundo plano se canceló. Scryer la reiniciará si hace falta.",
  "setup.importFinalizeFailed":
    "Scryer no pudo terminar de preparar el estado de monitorización para esta importación.",
  "setup.apiKeyMasked":
    "Sonarr/Radarr oculta esta clave API. Introdúcela manualmente para continuar con la importación:",
  "setup.stepLibraries": "Bibliotecas",
  "setup.stepQuality": "Calidad",
  "setup.stepSources": "Orígenes",
  "setup.continue": "Continuar",
  "setup.finishImport": "Terminar la importación",
  "setup.connectMultiTitle": "Conectar con Sonarr, Radarr y Prowlarr",
  "setup.connectMultiDescription":
    "Añade la URL y la clave de API de cada instancia de la que deba importar Scryer. Puedes conectar más de una de cada; se necesita al menos una.",
  "setup.librariesTitle": "Bibliotecas y asignación",
  "setup.librariesDescription":
    "Crea una biblioteca para cada forma en que quieras ordenar el contenido y luego asigna cada raíz de origen a una.",
  "setup.qualityPersonaTitle": "Calidad y perfil de puntuación",
  "setup.qualityPersonaDescription":
    "Elige el perfil de calidad y el perfil de puntuación de cada biblioteca que asignaste.",
  "setup.sourcesTitle": "Clientes e indexadores",
  "setup.sourcesDescription":
    "Elige qué clientes de descarga e indexadores traer.",
  "setup.importReadyTitle": "Listo para importar",
  "setup.importReadyDescription": "Revisa todo antes de que Scryer lo importe.",
  "setup.addInstance": "Añadir {{product}}",
  "setup.instanceName": "Nombre de la instancia",
  "setup.unnamedInstance": "Instancia sin nombre",
  "setup.removeInstance": "Quitar instancia",
  "setup.testing": "Probando…",
  "setup.couldntConnect": "No se pudo conectar",
  "setup.enterUrlAndKey": "Introduce la URL y la clave de API para verificar",
  "setup.apiKeyHelpHint": "Ajustes → General",
  "setup.secretDraftOtherUserWarning":
    "Otro usuario tiene un borrador de importación guardado. Introducir aquí tus propias claves sustituirá sus credenciales guardadas.",
  "setup.sourceRoots": "Raíces de origen",
  "setup.addSourceRoot": "Añadir raíz de origen",
  "setup.chooseFolder": "Elegir carpeta…",
  "setup.unmappedCountOne": "1 sin asignar",
  "setup.unmappedCountMany": "{{count}} sin asignar",
  "setup.allRootsMapped":
    "Todas las raíces de origen están asignadas; arrastra una de vuelta aquí para desasignarla",
  "setup.dragRootIntoLibrary": "Arrastra cada raíz a una biblioteca",
  "setup.dropRootsHere": "Suelta las raíces aquí",
  "setup.removeSourceRoot": "Quitar raíz de origen",
  "setup.manualRootPathAria": "Ruta manual de la raíz de origen",
  "setup.renameLibraryAria": "Renombrar {{name}}",
  "setup.previewLoading": "Cargando las raíces de origen de tus instancias…",
  "setup.previewError": "No se pudieron cargar las raíces de origen.",
  "setup.retry": "Reintentar",
  "setup.noCompatibleLibrary": "Aún no hay ninguna biblioteca compatible.",
  "setup.createFacetLibrary": "Crear una biblioteca de {{facet}}",
  "setup.addLibrary": "Añadir biblioteca",
  "setup.newLibraryFor": "Nueva biblioteca para…",
  "setup.cancel": "Cancelar",
  "setup.renameLibrary": "Renombrar",
  "setup.renameInstance": "Renombrar",
  "setup.deleteLibrary": "Eliminar biblioteca",
  "setup.remap": "Reasignar",
  "setup.assignToLibrary": "Asignar a una biblioteca",
  "setup.moveToAnotherLibrary": "Mover a otra biblioteca",
  "setup.assignSheetTitle": "Asignar a una biblioteca",
  "setup.moveToUnassigned": "Mover a sin asignar",
  "setup.noPathSet": "(sin ruta establecida)",
  "setup.remapTitle": "Reasignar ruta",
  "setup.remapExplain":
    "Scryer conserva la ruta que informa {{instance}} como procedencia, para poder volver a aplicar correctamente el estado de monitorización. Si esos archivos están en otra ruta en el host de Scryer, indícala abajo.",
  "setup.remapAsReported": "Según informa el origen",
  "setup.remapScryerHostPath": "Ruta en el host de Scryer",
  "setup.remapResetToSource": "Restablecer al origen",
  "setup.remapSave": "Guardar reasignación",
  "setup.mappedPathValidationChecking":
    "Comprobando que Scryer puede acceder a todas las rutas de origen asignadas…",
  "setup.invalidMappedPathTitle":
    "Scryer no puede acceder a esta ruta de origen asignada",
  "setup.invalidMappedPathsTitle":
    "Scryer no puede acceder a {{count}} rutas de origen asignadas",
  "setup.invalidMappedPathsHelp":
    "Estas raíces están asignadas, pero Scryer no ve sus rutas. Reasigna cada una a la carpeta equivalente en el host de Scryer antes de continuar.",
  "setup.remapInvalidRootAria": "Reasignar {{name}} desde {{path}}",
  "setup.library": "Biblioteca",
  "setup.qualityProfile": "Perfil de calidad",
  "setup.persona": "Perfil de puntuación",
  "setup.qualityNoLibraries":
    "Asigna al menos una raíz de origen a una biblioteca para fijar su calidad.",
  "setup.persona.balanced.name": "Equilibrado",
  "setup.persona.balanced.desc": "Calidad sólida con un tamaño razonable",
  "setup.persona.audiophile.name": "Audiófilo",
  "setup.persona.audiophile.desc": "Máxima fidelidad, archivos más grandes",
  "setup.persona.efficient.name": "Eficiente",
  "setup.persona.efficient.desc": "Codificaciones más pequeñas, ahorra disco",
  "setup.persona.compatible.name": "Compatible",
  "setup.persona.compatible.desc":
    "Apto para reproducción directa, amplia compatibilidad",
  "setup.downloadClients": "Clientes de descarga",
  "setup.indexers": "Indexadores",
  "setup.merged": "FUSIONADO",
  "setup.from": "DE",
  "setup.passwordRequired": "La contraseña es obligatoria.",
  "setup.indexerApiKeyHelpLink": "Encuentra la clave de API de tu indexador",
  "setup.provenanceSource": "Origen",
  "setup.provenanceScryer": "Scryer",
  "setup.sourcesLoading": "Cargando clientes e indexadores…",
  "setup.duplicatesMerged": "Duplicados fusionados entre instancias",
  "setup.summaryLibraries": "Bibliotecas",
  "setup.summaryLibrariesDetail": "En Películas, Series y Anime",
  "setup.summaryInstancesConnected": "Instancias conectadas",
  "setup.summaryInstancesConnectedDetail":
    "{{sonarr}} Sonarr · {{radarr}} Radarr",
  "setup.summaryRootsMapped": "Raíces de origen asignadas",
  "setup.summaryRootsMappedDetail": "Dirigidas a una biblioteca de Scryer",
  "setup.summaryPathsRemapped": "Rutas reasignadas",
  "setup.summaryPathsRemappedDetail":
    "Procedencia conservada para el estado de monitorización",
  "setup.summaryClientsMerged": "Fusionados entre instancias",
  "setup.summaryIndexersEnabled": "Compatibles y activados",
  "settings.runSetupWizard": "Ejecutar asistente de configuración",
  "history.title": "Historial",
  "history.empty": "Sin eventos en el historial",
  "history.loadError": "No se pudo cargar el historial.",
  "history.retry": "Reintentar",
  "history.event": "Evento",
  "history.initial": "Inicial",
  "history.upgrade": "Mejora",
  "history.prospectiveEpisodes": "Episodios previstos",
  "history.titleColumn": "Título",
  "history.date": "Fecha",
  "history.actor": "Actor",
  "history.allEvents": "Todos los eventos",
  "history.eventTypes": "Tipos de evento",
  "history.eventTypesSelected": "{{count}} tipos de evento",
  "history.grabbed": "Capturado",
  "history.downloadFailed": "Descarga fallida",
  "history.blocklisted": "Bloqueado",
  "history.scanned": "Escaneado",
  "history.imported": "Importado",
  "history.importFailed": "Importación fallida",
  "history.importSkipped": "Importación omitida",
  "history.importRejectedByRule": "Rechazada por regla",
  "history.downloadCompleted": "Descargado",
  "history.fileUpgraded": "Mejorado",
  "history.fileRecycled": "Enviado a la papelera",
  "history.fileDeleted": "Eliminado",
  "history.fileRestored": "Restaurado",
  "history.fileRenamed": "Renombrado",
  "history.titleMoved": "Movido",
  "history.rematched": "Reasignado",
  "history.seedingStarted": "Compartiendo",
  "history.seedingCompleted": "Compartición completa",
  "history.subtitleDownloaded": "Subtítulo descargado",
  "history.subtitleFailed": "Subtítulo fallido",
  "history.subtitleDeleted": "Subtítulo eliminado",
  "history.subtitleBlocklisted": "Subtítulo bloqueado",
  "history.downloadIgnored": "Ignorado",
  "history.downloadMissing": "No visible en el cliente",
  "history.actions": "Acciones",
  "history.expandDetails": "Expandir detalles del evento",
  "history.collapseDetails": "Contraer detalles del evento",
  "history.collectionId": "ID de colección",
  "history.episodeCountSingle": "1 episodio",
  "history.episodeCountMultiple": "{{count}} episodios",
  "history.unknownEvent": "Desconocido",
  "history.noMore": "No hay más eventos",
  "history.pageRange": "{{start}}–{{end}}",
  "history.loadMore": "Cargar más",
  "history.placement": "Colocación",
  "history.placementHardLink": "Enlazado con enlace duro",
  "history.placementCopy": "Copiado",
  "history.placementSymlink": "Enlazado con enlace simbólico",
  "history.placementRenamed": "Movido a su sitio",
  "history.placementAlreadyPresent": "Ya estaba en la biblioteca",
  "history.linkFallbackFailed": "Copiado porque el enlace duro falló",
  "history.linkFallbackNotPossible":
    "Copiado porque aquí no es posible un enlace duro",
  "history.linkFallbackUnverifiable":
    "Copiado porque no se pudo verificar el enlace duro",
  "history.linkFallbackError": "error {{code}}",
  "indexerErrors.title": "Historial de errores de indexadores",
  "indexerErrors.scopedTitle": "{{indexer}}: historial de errores",
  "indexerErrors.history": "Historial de errores",
  "indexerErrors.refresh": "Actualizar",
  "indexerErrors.retry": "Reintentar",
  "indexerErrors.loading": "Cargando errores de indexadores…",
  "indexerErrors.loadingResponse": "Cargando la respuesta capturada…",
  "indexerErrors.loadMore": "Cargar más",
  "indexerErrors.noMore": "No hay más respuestas capturadas",
  "indexerErrors.loadError":
    "No se pudo cargar el historial de errores de indexadores.",
  "indexerErrors.detailLoadError": "No se pudo cargar la respuesta capturada.",
  "indexerErrors.detailMissing":
    "Esta respuesta capturada ya no está disponible.",
  "indexerErrors.empty":
    "No se registraron errores de indexadores en los últimos 30 días.",
  "indexerErrors.retentionNotice":
    "Los errores de indexadores se conservan durante 30 días. Las respuestas HTTP incluyen las cabeceras y el cuerpo capturados; los fallos de transporte solo conservan diagnósticos.",
  "indexerErrors.occurred": "Ocurrido",
  "indexerErrors.indexer": "Indexador",
  "indexerErrors.operation": "Operación",
  "indexerErrors.http": "HTTP",
  "indexerErrors.classification": "Clasificación",
  "indexerErrors.message": "Mensaje",
  "indexerErrors.contentType": "Tipo de contenido",
  "indexerErrors.providerCode": "Código del proveedor {{code}}",
  "indexerErrors.expand": "Expandir la respuesta capturada",
  "indexerErrors.collapse": "Contraer la respuesta capturada",
  "indexerErrors.response": "Respuesta HTTP capturada",
  "indexerErrors.noHttpResponse":
    "No se recibió ninguna respuesta HTTP; este fallo de transporte solo tiene detalles de diagnóstico.",
  "indexerErrors.headers": "Cabeceras de la respuesta",
  "indexerErrors.noHeaders": "No se capturaron cabeceras de respuesta.",
  "indexerErrors.body": "Cuerpo de la respuesta",
  "indexerErrors.formatted": "Con formato",
  "indexerErrors.raw": "Sin procesar",
  "indexerErrors.redacted": "[ocultado antes de guardarse]",
  "indexerErrors.base64Value": "Base64",
  "indexerErrors.previewTruncated":
    "Vista previa limitada al primer MiB de {{size}}. Descarga el cuerpo completo para inspeccionar todos los bytes capturados.",
  "indexerErrors.emptyBody": "El cuerpo de la respuesta está vacío.",
  "indexerErrors.binaryBody":
    "Esta respuesta de {{size}} no es UTF-8 válido. Descárgala para inspeccionar los bytes capturados.",
  "indexerErrors.downloadFullBody": "Descargar el cuerpo completo",
  "settings.autoBackupsTitle": "Copias de seguridad automáticas",
  "settings.autoBackupsDisabledMissingKeyToastTitle":
    "Se desactivaron las copias de seguridad automáticas",
  "settings.autoBackupsDisabledMissingKeyToastDescription":
    "Las copias de seguridad automáticas ahora necesitan una clave de copia de seguridad guardada. Abre Copias de seguridad para establecer una clave y volver a activarlas.",
  "settings.autoBackupsDisabledMissingKeyToastAction":
    "Abrir Copias de seguridad",
  "settings.autoBackupsTime": "Hora de la copia de seguridad diaria",
  "settings.autoBackupsHour": "Hora",
  "settings.autoBackupsMinute": "Minuto",
  "settings.autoBackupsNextRun": "Próxima copia de seguridad automática",
  "settings.autoBackupsNextRunNeedsKey":
    "Desactivada (guarda primero la contraseña)",
  "settings.autoBackupsKeyLabel": "Clave de copia de seguridad automática",
  "settings.autoBackupsKeyHelpLabel":
    "Acerca de la clave de copia de seguridad automática",
  "settings.autoBackupsSetKey":
    "Establecer la clave de copia de seguridad automática",
  "settings.autoBackupsKeyAlreadySetHint":
    "(clave de copia de seguridad ya establecida)",
  "settings.autoBackupsKeyCleared": "Clave de copia de seguridad borrada.",
  "settings.autoBackupsClearKeyTitle":
    "¿Borrar la clave de copia de seguridad?",
  "settings.autoBackupsClearKeyConfirm":
    "Se quitará la clave de copia de seguridad automática guardada. Las copias de seguridad existentes hechas con ella la siguen necesitando para restaurarse.",
  "settings.autoBackupsClearKeyConfirmBackupsOff":
    "Se quitará la clave de copia de seguridad automática guardada y las copias de seguridad automáticas se desactivarán hasta que se guarde una nueva clave. Las copias de seguridad existentes hechas con ella la siguen necesitando para restaurarse.",
  "settings.autoBackupsKeyClearedBackupsOff":
    "Clave de copia de seguridad borrada. Las copias de seguridad automáticas están desactivadas hasta que se guarde una nueva clave.",
  "settings.autoBackupsKeyHelp":
    "Deja el campo en blanco para mantener la clave guardada. Introduce un valor nuevo de al menos {{count}} caracteres que no sean espacios para sustituirla.",
  "settings.autoBackupsKeyRequired":
    "Las copias de seguridad automáticas necesitan una clave de copia de seguridad guardada de al menos {{count}} caracteres que no sean espacios.",
  "settings.autoBackupsKeyTooShort":
    "Las claves de copia de seguridad automática deben tener al menos {{count}} caracteres que no sean espacios.",
  "settings.autoBackupsShowKey":
    "Mostrar la clave de copia de seguridad automática",
  "settings.autoBackupsHideKey":
    "Ocultar la clave de copia de seguridad automática",
  "settings.autoBackupsSaved":
    "Ajustes de copia de seguridad automática guardados.",
  "settings.backupLocationTitle": "Ubicación de las copias de seguridad",
  "settings.backupLocationCustomPath": "Carpeta de copias de seguridad",
  "settings.backupLocationBrowse": "Examinar",
  "settings.backupLocationEffectivePath":
    "Las copias de seguridad se guardan en",
  "settings.backupLocationReset": "Usar el predeterminado",
  "settings.backupLocationResetTitle":
    "¿Usar la carpeta de copias de seguridad predeterminada?",
  "settings.backupLocationResetConfirm":
    "Las copias de seguridad nuevas se guardarán en {{path}}. Las existentes se quedan donde están y se ocultan hasta que vuelvas a cambiar.",
  "settings.backupLocationPickerTitle":
    "Seleccionar carpeta de copias de seguridad",
  "settings.backupLocationSaved":
    "Ubicación de las copias de seguridad guardada.",
  "settings.backupsEmpty": "Aún no se han creado copias de seguridad.",
  "settings.backupsCreate": "Crear copia de seguridad",
  "settings.backupsCreateTitle": "Crear paquete de copia de seguridad",
  "settings.backupsCreateDescription":
    "Protege esta copia de seguridad con una contraseña. La misma contraseña se necesita al restaurar.",
  "settings.backupsConfirmPassword": "Confirmar contraseña",
  "settings.backupsPasswordMismatch": "Las contraseñas no coinciden",
  "settings.backupsQueued":
    "La creación de la copia de seguridad empezó en segundo plano.",
  "settings.backupsDeletedCount":
    "Se eliminaron {{count}} copia(s) de seguridad.",
  "settings.backupsDeleteFailedCount":
    "No se pudieron eliminar {{count}} copia(s) de seguridad.",
  "settings.backupsCreating": "Creándose",
  "settings.backupsReady": "Lista",
  "settings.backupsInvalid": "No válida",
  "settings.backupsFailed": "Fallida",
  "settings.backupsEncrypted": "Cifrada",
  "settings.backupsPlaintext": "Sin cifrar",
  "settings.backupsManual": "Manual",
  "settings.backupsAutomatic": "Automática",
  "settings.backupsDownload": "Descargar",
  "settings.backupsDelete": "Eliminar",
  "settings.backupsDeleteConfirm":
    "¿Eliminar este paquete de copia de seguridad del servidor? Las copias descargadas no se verán afectadas.",
  "settings.backupsDeleteSelected": "Eliminar las seleccionadas",
  "settings.backupsDeleteSelectedConfirm":
    "¿Eliminar {{count}} paquetes de copia de seguridad seleccionados del servidor? Las copias descargadas no se verán afectadas.",
  "settings.backupsSelect": "Seleccionar {{name}}",
  "settings.backupsSelectAll": "Seleccionar todas las copias de seguridad",
  "settings.unsavedBackupChangesTitle":
    "Ajustes de copia de seguridad sin guardar",
  "settings.unsavedBackupChangesConfirm":
    "Tienes cambios sin guardar en los ajustes de copia de seguridad. ¿Salir sin guardar?",
  "settings.recycleBin": "Papelera de reciclaje",
  "settings.recycleBinEnabled": "Activar papelera de reciclaje",
  "settings.recycleBinEnabledHelp":
    "Los archivos multimedia eliminados y reemplazados se mueven a la papelera antes de la eliminación permanente.",
  "settings.recycleBinEnabledReadonly":
    "El estado de la papelera lo controlan los usuarios que pueden administrar la configuración.",
  "settings.recycleBinPath": "Carpeta de la papelera de reciclaje",
  "settings.recycleBinPathPlaceholder":
    ".scryer-recycle en cada raíz de biblioteca",
  "settings.recycleBinPathHelp":
    "Déjalo en blanco para usar una carpeta .scryer-recycle dentro de cada raíz de biblioteca. Una carpeta personalizada debe ser una ruta absoluta fuera de todas las raíces de biblioteca.",
  "settings.recycleBinPathFilesystemWarning":
    "Mantén la carpeta en el mismo sistema de archivos que tu multimedia. En otro sistema de archivos, enviar a la papelera copia cada archivo y luego elimina el original, lo que es más lento y rompe los enlaces duros compartidos con tu cliente de descarga.",
  "settings.recycleBinSection": "Administrar archivos multimedia reciclados",
  "settings.recycleBinLibraryFilter": "Bibliotecas",
  "settings.recycleBinEmpty": "La papelera de reciclaje está vacía.",
  "settings.recycleBinNoManageableLibraries":
    "No hay bibliotecas disponibles para administrar elementos de la papelera.",
  "settings.recycleBinRestore": "Restaurar",
  "settings.recycleBinDelete": "Eliminar",
  "settings.recycleBinEmptyAll": "Vaciar la papelera de reciclaje",
  "settings.recycleBinEmptyConfirm":
    "¿Eliminar permanentemente {{count}} elementos de la vista actual de la papelera? Esto no se puede deshacer.",
  "settings.recycleBinReason": "Motivo",
  "settings.recycleBinSize": "Tamaño",
  "settings.recycleBinRecycled": "Reciclado",
  "settings.recycleBinScheduledDeletion": "Eliminación programada",
  "settings.recycleBinFilterPlaceholder":
    "Filtrar por nombre de archivo o de título",
  "settings.recycleBinFilterAria":
    "Filtrar los archivos de la papelera de reciclaje por nombre de archivo o de título",
  "settings.recycleBinSelectedCount": "{{count}} seleccionados",
  "settings.recycleBinRestoreSelected": "Restaurar los seleccionados",
  "settings.recycleBinDeleteSelected": "Eliminar los seleccionados",
  "settings.recycleBinClearSelection": "Borrar la selección",
  "settings.recycleBinNoFilterMatches":
    "Ningún archivo de la papelera de reciclaje coincide con este filtro.",
  "settings.recycleBinSelectAllFiltered":
    "Seleccionar todos los archivos filtrados de la papelera de reciclaje",
  "settings.recycleBinSelectTitle": "Seleccionar {{title}}",
  "settings.recycleBinSelectFile": "Seleccionar {{name}}",
  "settings.recycleBinUnassociatedFiles": "Archivos sin asociar",
  "settings.recycleBinHistory": "Historial del título relacionado",
  "settings.recycleBinHistoryFor":
    "Mostrar el historial relacionado de {{name}}",
  "settings.recycleBinHistoryEmpty":
    "No hay historial vinculado disponible en esta instancia. Puede que falten el título o los eventos, o que la entrada sea anterior a los vínculos de archivos y adquisiciones que se conservan.",
  "settings.recycleBinHistoryTruncated":
    "Este resumen muestra hasta 50 eventos relacionados de los últimos 5.000 eventos de adquisición y de archivos del título. Puede que no se incluya historial relacionado más antiguo.",
  "settings.recycleBinFileCountOne": "{{count}} archivo",
  "settings.recycleBinFileCountOther": "{{count}} archivos",
  "settings.recycleBinBatchLimit":
    "Selecciona como máximo {{count}} archivos de la papelera de reciclaje a la vez.",
  "settings.recycleBinRestoreQueuedOne":
    "Restauración en cola para {{count}} archivo de la papelera de reciclaje.",
  "settings.recycleBinRestoreQueuedOther":
    "Restauración en cola para {{count}} archivos de la papelera de reciclaje.",
  "settings.recycleBinDeleteQueuedOne":
    "Eliminación en cola para {{count}} archivo de la papelera de reciclaje.",
  "settings.recycleBinDeleteQueuedOther":
    "Eliminación en cola para {{count}} archivos de la papelera de reciclaje.",
  "settings.recycleBinRestoreSelectedTitle":
    "Restaurar archivos de la papelera de reciclaje",
  "settings.recycleBinRestoreOccupiedOne":
    "{{count}} destino está ocupado. Elige si conservar ambos archivos o mover el archivo actual a la papelera de reciclaje antes de restaurar.",
  "settings.recycleBinRestoreOccupiedOther":
    "{{count}} destinos están ocupados. Elige si conservar ambos archivos o mover el archivo actual a la papelera de reciclaje antes de restaurar.",
  "settings.recycleBinRestoreDescriptionOne":
    "Restaura {{count}} archivo seleccionado a su ruta original.",
  "settings.recycleBinRestoreDescriptionOther":
    "Restaura {{count}} archivos seleccionados a sus rutas originales.",
  "settings.recycleBinRestoreBadFileOne":
    "1 elemento es un archivo marcado como defectuoso para su título.",
  "settings.recycleBinRestoreBadFileOther":
    "{{count}} elementos son archivos marcados como defectuosos para sus títulos.",
  "settings.recycleBinRestoreClearBadFiles":
    "Restáuralos de todos modos y desmárcalos. Esto necesita permiso para gestionar esos títulos.",
  "settings.recycleBinDeleteSelectedConfirmOne":
    "Elimina de forma permanente {{count}} archivo seleccionado de la papelera de reciclaje. Esto no se puede deshacer.",
  "settings.recycleBinDeleteSelectedConfirmOther":
    "Elimina de forma permanente {{count}} archivos seleccionados de la papelera de reciclaje. Esto no se puede deshacer.",
  "settings.recycleBinKeepBothAndRestore": "Conservar ambos y restaurar",
  "settings.recycleBinReplaceExistingAndRestore":
    "Sustituir el existente y restaurar",
  "settings.recycleBinKeepBoth": "Conservar ambos",
  "settings.recycleBinKeepBothDescription":
    "Restaura los archivos en conflicto con el sufijo -restored.",
  "settings.recycleBinReplaceExisting": "Sustituir el existente",
  "settings.recycleBinReplaceExistingDescription":
    "Mueve cada archivo actual a la papelera de reciclaje y luego restaura el archivo seleccionado en su lugar.",
  "status.recycleBinSettingsSaved": "Configuración de papelera guardada.",
  "settings.recycleBinPathExistingItems":
    "Al cambiar la carpeta, los elementos ya reciclados se mueven a la nueva carpeta. Un elemento que no se pueda mover permanece en la carpeta anterior y se muestra aquí después de guardar.",
  "settings.recycleBinRetentionDays":
    "Conservar los archivos de la papelera durante (días)",
  "settings.recycleBinRetentionDaysHelp":
    "Los archivos de la papelera se eliminan de forma permanente tras este número de días.",
  "settings.recycleBinRetentionDaysInvalid":
    "Introduce un número entero de días entre {{min}} y {{max}}.",
  "settings.recycleBinEffectivePaths": "Los archivos eliminados van ahora a:",
  "settings.recycleBinNoEffectivePaths":
    "Aún no hay raíces de biblioteca configuradas.",
  "settings.recycleBinValidationError":
    "La limpieza automática está en pausa hasta que se corrija esto: {{error}}",
  "settings.recycleBinRelocatedOne":
    "Se movió {{count}} elemento reciclado a la nueva carpeta.",
  "settings.recycleBinRelocatedOther":
    "Se movieron {{count}} elementos reciclados a la nueva carpeta.",
  "settings.recycleBinRelocationFailedOne":
    "No se pudo mover {{count}} elemento reciclado:",
  "settings.recycleBinRelocationFailedOther":
    "No se pudieron mover {{count}} elementos reciclados:",
  "status.recycleBinSettingsSavedWithRelocationFailures":
    "Configuración de papelera guardada, pero algunos elementos reciclados no se pudieron mover.",
  "appUpgrade.title": "Actualización de la aplicación",
  "appUpgrade.subtitle": "Versión y gestión de actualizaciones",
  "appUpgrade.upgradeNow": "Actualizar ahora",
  "appUpgrade.confirmTitle": "¿Actualizar la aplicación?",
  "appUpgrade.confirmDescription": "¿Actualizar a {{version}}?",
  "appUpgrade.confirmAction": "Iniciar actualización",
  "appUpgrade.restartNotice":
    "Scryer se reiniciará durante esta actualización.",
  "appUpgrade.uacNotice": "Windows mostrará un aviso local de elevación.",
  "appUpgrade.startFailed": "No se pudo iniciar la actualización.",
  "appUpgrade.targetChanged":
    "La actualización disponible cambió. Revísala e inténtalo de nuevo.",
  "appUpgrade.loading": "Cargando estado de actualización…",
  "appUpgrade.currentVersion": "Versión actual",
  "appUpgrade.availableVersion": "Versión disponible",
  "appUpgrade.noUpdate": "No hay actualización disponible",
  "appUpgrade.installationKind": "Tipo de instalación",
  "appUpgrade.managementOwner": "Gestor de actualización",
  "appUpgrade.owner.inApp": "Scryer",
  "appUpgrade.owner.operator": "Operador",
  "appUpgrade.eligibility": "Elegibilidad de actualización",
  "appUpgrade.eligibility.eligible":
    "Esta instalación puede actualizarse desde la aplicación.",
  "appUpgrade.eligibility.managed_by_docker":
    "Esta instalación está gestionada por Docker.",
  "appUpgrade.eligibility.managed_by_homebrew":
    "Esta instalación está gestionada por Homebrew.",
  "appUpgrade.eligibility.managed_by_winget":
    "Esta instalación está gestionada por winget.",
  "appUpgrade.eligibility.windows_supervised":
    "Esta instalación de Windows se gestiona externamente.",
  "appUpgrade.eligibility.disabled_by_operator":
    "El operador desactivó las actualizaciones desde la aplicación.",
  "appUpgrade.eligibility.unsupported_layout":
    "Este diseño de instalación no es compatible.",
  "appUpgrade.eligibility.install_dir_not_writable":
    "El directorio de instalación no permite escritura.",
  "appUpgrade.eligibility.app_bundle_translocated":
    "macOS está ejecutando Scryer desde una copia temporal. Mueve Scryer a la carpeta Aplicaciones y ábrelo desde allí.",
  "appUpgrade.eligibility.app_bundle_read_only_volume":
    "Scryer se está ejecutando desde un volumen de solo lectura. Arrastra Scryer a la carpeta Aplicaciones y ábrelo desde allí.",
  "appUpgrade.eligibility.app_bundle_not_tray_supervised":
    "Esta aplicación no la inició la app de Scryer, así que no puede reiniciarse después de una actualización.",
  "appUpgrade.eligibility.unknown":
    "La elegibilidad de actualización no está disponible.",
  "appUpgrade.rebootRequired":
    "Reinicie Windows para terminar esta actualización.",
  "appUpgrade.activeRun": "Actualización en curso",
  "appUpgrade.latestRun": "Última actualización",
  "appUpgrade.runStatusLabel": "Estado: {{status}}",
  "appUpgrade.runStatus.queued": "En cola",
  "appUpgrade.runStatus.discovering": "Preparando",
  "appUpgrade.runStatus.running": "En ejecución",
  "appUpgrade.runStatus.completed": "Completada",
  "appUpgrade.runStatus.warning": "Completada con advertencias",
  "appUpgrade.runStatus.failed": "Fallida",
  "appUpgrade.phase.checking": "Comprobando",
  "appUpgrade.phase.downloading": "Descargando",
  "appUpgrade.phase.verifying": "Verificando",
  "appUpgrade.phase.staging": "Preparando",
  "appUpgrade.phase.applying": "Aplicando",
  "appUpgrade.phase.awaiting_elevation": "Esperando elevación",
  "appUpgrade.phase.restarting": "Reiniciando",
  "appUpgrade.phase.reboot_required": "Reinicio requerido",
  "appUpgrade.phase.unknown": "En proceso",
  "appUpgrade.downloadProgress": "Descargados {{downloaded}} de {{total}}",
  "appUpgrade.downloadedBytes": "Descargados {{downloaded}}",
  "appUpgrade.operatorGuidance": "Actualización gestionada por el operador",
  "appUpgrade.guidance.winget": "Ejecute este comando en una terminal elevada.",
  "appUpgrade.guidance.wingetCommand": "winget upgrade ScryerMedia.Scryer",
  "appUpgrade.guidance.docker":
    "Obtenga la nueva imagen y vuelva a crear el contenedor con su configuración de despliegue.",
  "appUpgrade.guidance.homebrew": "Ejecute este comando en una terminal.",
  "appUpgrade.guidance.homebrewCommand": "brew upgrade scryer",
  "appUpgrade.guidance.disabled":
    "Las actualizaciones desde la aplicación están desactivadas por una variable de entorno.",
  "appUpgrade.guidance.disabledVariable": "SCRYER_DISABLE_SELF_UPGRADE",
  "appUpgrade.guidance.other":
    "Use el método de actualización proporcionado por el operador de esta instalación.",
  "appUpgrade.installationKind.portable": "Portable",
  "appUpgrade.installationKind.directMsi": "MSI directo",
  "appUpgrade.installationKind.macosAppBundle": "Aplicación de macOS",
  "appUpgrade.installationKind.docker": "Docker",
  "appUpgrade.installationKind.homebrew": "Homebrew",
  "appUpgrade.installationKind.winget": "winget",
  "appUpgrade.installationKind.windowsSupervised": "Windows supervisado",
  "appUpgrade.installationKind.disabled": "Desactivado",
  "appUpgrade.installationKind.unsupported": "No compatible",
  "appUpgrade.success": "Actualizado a {{version}}",
  "appUpgrade.failed": "La actualización falló.",
  // ── Lifecycle rules ──
  "settings.lifecycleRules": "Reglas de ciclo de vida",
  "nav.rules": "Reglas",
  "settings.rulesScoring": "Reglas de puntuación",
  "settings.lifecycleNavRules": "Reglas",
  "settings.lifecycleNavTry": "Probar una regla",
  "settings.lifecycleNavHistory": "Historial",
  "settings.lifecycleRuleAction": "Acción",
  "settings.lifecycleActionSequence": "Secuencia de acciones",
  "settings.lifecycleSequenceObserveOnly": "Solo simulación",
  "settings.lifecycleSequenceHistoryWaiting": "esperando a un paso anterior",
  "settings.lifecycleSequenceHistorySearchRequested": "búsqueda solicitada",
  "settings.lifecycleSequenceHistorySearchAccepted": "aceptada",
  "settings.lifecycleSequenceHistoryJob": "tarea {{id}}",
  "settings.lifecycleSequenceStepUnmonitor": "Dejar de monitorizar",
  "settings.lifecycleSequenceStepDeleteFiles": "Eliminar archivos",
  "settings.lifecycleSequenceStepChangeQualityProfile":
    "Cambiar el perfil de calidad",
  "settings.lifecycleSequenceStepSearch": "Buscar",
  "settings.lifecycleSequenceStepAddTags": "Añadir etiquetas",
  "settings.lifecycleSequenceStepRemoveTags": "Quitar etiquetas",
  "settings.lifecycleSequenceStepDeleteTitleAndFiles":
    "Eliminar el título y los archivos",
  "settings.lifecycleRuleView": "Ver",
  "settings.lifecycleRuleViewTitle": "Ver regla integrada",
  "settings.lifecycleRuleSystemOwnedNote":
    "Esta regla viene con Scryer y no se puede editar. Cambia su estado desde la lista de reglas.",
  "settings.lifecycleSwitchEnabled": "Ciclo de vida",
  "settings.lifecycleSwitchEnabledHelp":
    "Evalúa las reglas y muestra sus candidatos en esta instancia.",
  "settings.lifecycleSwitchActionsPaused": "Pausar todas las acciones",
  "settings.lifecycleSwitchActionsPausedHelp":
    "Mientras está en pausa, las reglas activadas siguen registrando candidatos, pero no se deja de monitorizar, se cambia ni se elimina nada.",
  "settings.lifecycleSwitchesLocked":
    "Leer los interruptores del ciclo de vida requiere permiso de ajustes del sistema. Pregunta a un administrador si las reglas de ciclo de vida están activadas y si las acciones están en pausa.",
  "settings.lifecycleSwitchesUpdated":
    "Ajustes del ciclo de vida actualizados.",
  "settings.lifecycleUnpauseConfirmTitle":
    "¿Reanudar las acciones del ciclo de vida?",
  "settings.lifecycleUnpauseConfirmBody":
    "Las reglas activadas actuarán sobre sus candidatos a medida que transcurra cada periodo de gracia, incluidas las reglas que eliminan archivos.",
  "settings.lifecycleUnpauseConfirmAction": "Reanudar acciones",
  "settings.lifecycleCandidatesEmptyLifecycleOff":
    "Las reglas de ciclo de vida no están activadas en esta instancia, así que no se muestran candidatos.",
  "settings.lifecycleCandidatesEmptyAllDisabled":
    "Todas las reglas están desactivadas, así que no se evalúa nada. Pon primero una regla en Simulación.",
  "settings.lifecycleArmDestructiveIntro":
    "{{name}} elimina archivos. Una vez activada, actúa sobre los candidatos de abajo a medida que transcurre cada periodo de gracia, salvo que las acciones estén en pausa.",
  "settings.lifecycleArmDestructiveTitle":
    "¿Activar una regla que elimina archivos?",
  "settings.lifecycleRuleGraceDays": "Días de gracia",
  "settings.lifecycleRuleGraceDaysHelp":
    "Días desde la primera coincidencia de la regla hasta que se ejecutaría la acción (todavía no se ejecuta ninguna acción).",
  "settings.lifecycleRuleScheduleHelp":
    "Cada regla se ejecuta con su propia programación. Una ejecución evalúa la regla y luego aplica sus candidatos cuyo periodo de gracia ha terminado. Cambiar la programación conserva el estado de la regla. Las horas diarias, semanales y cron usan la hora local del servidor.",
  "settings.lifecycleRuleScheduleManualHelp":
    "Esta regla nunca se ejecuta por sí sola. Iníciala desde Ejecuciones e historial.",
  "settings.lifecycleRuleLibraries": "Alcance de bibliotecas",
  "settings.lifecycleRuleLibrariesHelp":
    "Deja todas las bibliotecas sin marcar para aplicar la regla a toda la colección.",
  "settings.lifecycleRuleLibrariesAll": "Todas las bibliotecas",
  "settings.lifecycleRuleCreate": "Crear regla de ciclo de vida",
  "settings.lifecycleRuleUpdate": "Actualizar regla de ciclo de vida",
  "settings.lifecycleRuleCopy": "Copiar como nueva regla",
  "settings.lifecycleRuleCreateNew": "Crear una nueva regla de ciclo de vida",
  "settings.lifecycleRuleValidationRequired":
    "El nombre, el código del comparador y una acción son obligatorios.",
  "settings.lifecycleRuleConfirmDiscardTitle":
    "¿Descartar los cambios sin guardar?",
  "settings.lifecycleRuleConfirmDiscardDescription":
    "El editor de reglas de ciclo de vida tiene cambios sin guardar que se perderán.",
  "settings.lifecycleRuleDeleting":
    "¿Eliminar la regla de ciclo de vida {{name}}?",
  "settings.noLifecycleRulesFound": "Todavía no hay reglas de ciclo de vida.",
  "settings.lifecycleActionDoNothing": "No hacer nada",
  "settings.lifecycleActionUnmonitorScopeKeepFiles":
    "Dejar de seguir el alcance, conservar archivos",
  "settings.lifecycleActionDeleteTitleAndFiles":
    "Eliminar el título y sus archivos",
  "settings.lifecycleActionUnmonitorTitleDeleteAllFiles":
    "Dejar de seguir el título, eliminar todos los archivos",
  "settings.lifecycleActionUnmonitorShowDeleteExistingFiles":
    "Dejar de seguir la serie, eliminar los archivos existentes",
  "settings.lifecycleActionUnmonitorScopeDeleteFiles":
    "Dejar de seguir el alcance, eliminar sus archivos",
  "settings.lifecycleActionUnmonitorSeasonDeleteFilesThenDeleteShowIfEmpty":
    "Dejar de seguir la temporada, eliminar sus archivos y luego eliminar la serie si queda vacía",
  "settings.lifecycleActionUnmonitorSeasonThenUnmonitorShowIfEmpty":
    "Dejar de seguir la temporada y luego dejar de seguir la serie si queda vacía",
  "settings.lifecycleActionChangeQualityProfileAndSearchIfChanged":
    "Cambiar el perfil de calidad y buscar si cambió",
  "settings.lifecyclePreviewTitle": "Vista previa",
  "settings.lifecyclePreviewSubtitle":
    "Ejecuta el comparador sobre títulos reales. La vista previa solo lee: informa de lo que coincidiría y no cambia nada.",
  "settings.lifecyclePreviewLibrary": "Biblioteca",
  "settings.lifecyclePreviewLibraryPlaceholder": "Selecciona una biblioteca",
  "settings.lifecyclePreviewLimit": "Títulos",
  "settings.lifecyclePreviewLimitHelp": "Hasta {{max}} títulos por ejecución.",
  "settings.lifecyclePreviewRun": "Ejecutar vista previa",
  "settings.lifecyclePreviewRunning": "Ejecutando la vista previa...",
  "settings.lifecyclePreviewNoTitles": "No se evaluó ningún título.",
  "settings.lifecyclePreviewColOutcome": "Resultado",
  "settings.lifecyclePreviewColReasons": "Códigos de motivo",
  "settings.lifecyclePreviewOutcomeMatch": "COINCIDE",
  "settings.lifecyclePreviewOutcomeNoMatch": "NO COINCIDE",
  "settings.lifecyclePreviewOutcomeUnknown": "DESCONOCIDO",
  "settings.lifecyclePreviewOutcomeError": "ERROR",
  "settings.lifecyclePreviewMeta": "Evaluado {{time}} · comparador {{hash}}",
  "settings.lifecyclePreviewRuleSelect": "Regla",
  "settings.lifecyclePreviewRuleSelectPlaceholder":
    "Selecciona una regla guardada",
  "settings.lifecycleRuleUpdated": "Regla de ciclo de vida actualizada.",
  "settings.lifecycleRuleCreated":
    "Regla de ciclo de vida creada y guardada como desactivada.",
  "settings.lifecycleRuleDeleted": "Regla de ciclo de vida {{name}} eliminada.",
  "settings.lifecycleRuleState": "Estado",
  "settings.lifecycleRuleStateHelp":
    "Las reglas desactivadas nunca se evalúan. La simulación registra candidatos sin actuar sobre ellos. Las reglas activadas actúan sobre sus candidatos cuando transcurre cada periodo de gracia.",
  "settings.lifecycleRuleStateUpdated": "{{name}} actualizada.",
  "settings.lifecycleRuleStateDisabled": "Desactivada",
  "settings.lifecycleRuleStateDisabledHelp": "Nunca se evalúa.",
  "settings.lifecycleRuleStateDryRun": "Simulación",
  "settings.lifecycleRuleStateDryRunHelp":
    "Registra candidatos; no realiza ninguna acción.",
  "settings.lifecycleRuleStateEnabled": "Activada",
  "settings.lifecycleRuleStateEnabledHelp":
    "Actúa sobre los candidatos cuando transcurre su periodo de gracia.",
  "settings.lifecycleRuleEditedSinceEnabled":
    "Se editó después de activarla. Revisa los candidatos y vuelve a activarla.",
  "settings.lifecycleRuleSystemOwned": "Integrada",

  // ── Reglas de ciclo de vida — estado de la instancia ──

  // ── Reglas de ciclo de vida — compuertas de la instancia ──

  // ── Reglas de ciclo de vida — modo y armado ──
  "settings.lifecycleArmDestructiveLoading":
    "Contando los candidatos que esta regla ya mantiene…",
  "settings.lifecycleArmDestructiveCount":
    "Se podría actuar sobre {{count}} candidatos.",
  "settings.lifecycleArmDestructiveNoCandidates":
    "Esta regla no mantiene ahora mismo ningún candidato sobre el que se pueda actuar.",
  "settings.lifecycleArmDestructiveCountChanged":
    "La cifra cambió mientras leías: esta regla mantiene ahora {{count}}. Revisa el número y confírmalo de nuevo.",
  "settings.lifecycleArmDestructiveAcknowledge":
    "Entiendo que esta regla puede borrar archivos de {{count}} títulos.",
  "settings.lifecycleArmDestructiveConfirm": "Activar",
  "settings.lifecycleCandidatesTitle": "Salen pronto",
  "settings.lifecycleCandidatesSubtitle":
    "Títulos que ha encontrado una regla, primero los que vencen antes. Aún no se ha actuado sobre nada de lo que aparece aquí.",

  // ── Reglas de ciclo de vida — candidatos ──
  "settings.lifecycleCandidatesFilterRule": "Regla",
  "settings.lifecycleCandidatesFilterState": "Estado",
  "settings.lifecycleCandidatesFilterLibrary": "Biblioteca",
  "settings.lifecycleCandidatesAllRules": "Todas las reglas",
  "settings.lifecycleCandidatesAllStates": "Todos los estados",
  "settings.lifecycleCandidatesAllLibraries": "Todas las bibliotecas",
  "settings.lifecycleCandidatesColRule": "Regla",
  "settings.lifecycleCandidatesColState": "Estado",
  "settings.lifecycleCandidatesColFirstMatched": "Primera coincidencia",
  "settings.lifecycleCandidatesColDue": "Vence",
  "settings.lifecycleCandidatesHeldSince": "Retenido desde {{time}}",
  "settings.lifecycleCandidatesEmpty":
    "Ningún candidato coincide con estos filtros.",
  "settings.lifecycleCandidateExclude": "Excluir este título",
  "settings.lifecycleCandidateStateObserving": "Observando",
  "settings.lifecycleCandidateStatePendingAction": "Acción pendiente",
  "settings.lifecycleCandidateStateDue": "Vencido",
  "settings.lifecycleCandidateStateExecuting": "Ejecutando",
  "settings.lifecycleCandidateStateSucceeded": "Correcto",
  "settings.lifecycleCandidateStateFailed": "Fallido",
  "settings.lifecycleCandidateStateCanceled": "Cancelado",
  "settings.lifecycleCandidateStateExcluded": "Excluido",
  "settings.lifecycleCandidateStateBlocked": "Bloqueado",
  "settings.lifecycleCountdownDueNow": "Vence ahora",
  "settings.lifecycleCountdownInMinutes": "en {{count}} min",
  "settings.lifecycleCountdownInHours": "en {{count}} h",
  "settings.lifecycleCountdownInDays": "en {{count}} d",
  "settings.lifecycleCountdownOverdueMinutes": "{{count}} min de retraso",
  "settings.lifecycleCountdownOverdueHours": "{{count}} h de retraso",
  "settings.lifecycleCountdownOverdueDays": "{{count}} d de retraso",

  // ── Reglas de ciclo de vida — ejecuciones e historial ──
  "settings.lifecycleRunScope": "Alcance",
  "settings.lifecycleRunScopeAll": "Todas las reglas",
  "settings.lifecycleRunEvaluationNow": "Evaluar ahora",
  "settings.lifecycleRunEvaluationRunning": "Evaluando…",
  "settings.lifecycleRunActionsNow": "Ejecutar acciones ahora",
  "settings.lifecycleRunActionsRunning": "Ejecutando acciones…",
  "settings.lifecycleRunActionsNeedsRule":
    "Elige una regla de arriba para actuar con ella ahora.",
  "settings.lifecycleRunActionsHeldHelp":
    "Actuar ahora evalúa primero la regla, como hace cada ejecución programada, así que vuelve a revisar los títulos retenidos. Un título que la evaluación añada y que ya haya vencido, por ejemplo con una regla sin periodo de gracia, se procesa en la misma ejecución, eliminaciones incluidas.",
  "error.reason.LIFECYCLE_ACTION_RUN_RULE_REQUIRED":
    "Elige la regla con la que actuar. Las reglas solo actúan por sí mismas, así que actuar ahora necesita una regla.",
  "settings.lifecycleRunStarted": "Ejecución iniciada.",
  "settings.lifecycleRunNotStarted": "No se inició nada: {{message}}",
  "settings.lifecycleEvaluationRunsTitle": "Ejecuciones de evaluación",
  "settings.lifecycleEvaluationRunsEmpty":
    "Todavía no se ha registrado ninguna ejecución de evaluación.",
  "settings.lifecycleActionRunsTitle": "Ejecuciones de acción",
  "settings.lifecycleActionRunsEmpty":
    "Todavía no se ha registrado ninguna ejecución de acción.",
  "settings.lifecycleRunColStarted": "Inicio",
  "settings.lifecycleRunColStatus": "Estado",
  "settings.lifecycleRunColCounts": "Recuentos",
  "settings.lifecycleRunColDuration": "Duración",
  "settings.lifecycleRunCounts":
    "{{evaluated}} evaluados · {{matched}} coincidentes · {{noMatch}} sin coincidencia · {{unknown}} desconocidos · {{errors}} errores",
  "settings.lifecycleRunDuration": "{{seconds}} s",
  "settings.lifecycleRunRevision": "rev. {{revision}}",
  "settings.lifecycleRunStatusRunning": "En curso",
  "settings.lifecycleRunStatusSucceeded": "Correcta",
  "settings.lifecycleRunStatusFailed": "Fallida",
  "settings.lifecycleRunStatusHeld": "Retenida",
  "settings.lifecycleRunStatusAlreadySatisfied": "Ya satisfecha",
  "settings.lifecycleRunStatusSkipped": "Omitida",
  "settings.lifecycleActionRunColAttempt": "Intento",

  // ── Reglas de ciclo de vida — exclusiones ──
  "settings.lifecycleExclusionsTitle": "Exclusiones",
  "settings.lifecycleExclusionsSubtitle":
    "Títulos sobre los que una regla de ciclo de vida nunca debe actuar. Una exclusión global se aplica a todas las reglas.",
  "settings.lifecycleExclusionsEmpty": "Sin exclusiones.",
  "settings.lifecycleExclusionColScope": "Alcance",
  "settings.lifecycleExclusionColReason": "Motivo",
  "settings.lifecycleExclusionColCreated": "Añadida",
  "settings.lifecycleExclusionScopeGlobal": "Todas las reglas",
  "settings.lifecycleExclusionRemove": "Quitar exclusión",
  "settings.lifecycleExclusionRemoved": "Exclusión de {{title}} eliminada.",
  "settings.lifecycleExclusionRemoving": "¿Quitar la exclusión de {{title}}?",
  "settings.lifecycleExcludeTitle": "Excluir de las reglas de ciclo de vida",
  "settings.lifecycleExcludeBody":
    "{{title}} quedará excluido a partir de la próxima evaluación, y su candidato pasará a excluido.",
  "settings.lifecycleExcludeScope": "Alcance",
  "settings.lifecycleExcludeScopeGlobal": "Todas las reglas",
  "settings.lifecycleExcludeReason": "Motivo",
  "settings.lifecycleExcludeReasonPlaceholder":
    "Por qué se excluye este título (opcional)",
  "settings.lifecycleExcludeConfirm": "Excluir",
  "settings.lifecycleExcluded":
    "{{title}} excluido de las reglas de ciclo de vida.",
  "settings.refLifecycleTitle": "Referencia de la entrada del ciclo de vida",
  "settings.refLifecycleIntro":
    "Cada regla de ciclo de vida recibe un objeto input por sujeto: input.subject identifica lo que se evalúa, input.library indica dónde está, input.facts contiene la instantánea de datos y el envoltorio de evaluación está en el propio input. Un dato es un valor simple y la clave simplemente falta cuando no hay nada que informar, así que escribe input.facts.monitored, no una comprobación de estado. Si una regla lee un dato que Scryer no pudo observar para ese sujeto, Scryer retiene el sujeto por ti; nunca tienes que escribir esa protección tú mismo.",
  "settings.refLifecycleOutputTitle": "Salida de la regla",
  "settings.refLifecycleOutputIntro":
    "Una regla indica qué hacer definiendo actions, además de los opcionales unknown y reasons. Un sujeto coincide cuando al menos una acción se cumple para él. Una decisión que no tenga exactamente esta forma se rechaza en lugar de forzarse.",
  "settings.refLifecycleOutputUnknown":
    "unknown: booleano. Establécelo cuando la propia regla no vea lo suficiente para decidir; unknown siempre prevalece sobre una coincidencia. Los datos que Scryer no pudo observar ya se gestionan por ti, así que esto es solo para tus propios juicios.",
  "settings.refLifecycleOutputReasons":
    "reasons: una lista o conjunto de hasta 32 códigos de máquina cortos, cada uno de 120 caracteres como máximo, que explican la decisión. Se guardan en el candidato y se muestran en la vista previa.",
  "settings.refLifecycleOutputNoPackage":
    "No escribas una línea package ni import. Scryer añade ambas al guardar la regla y las quita de nuevo para el editor.",
  "settings.refLifecycleSectionInput": "— El envoltorio de evaluación",
  "settings.refLifecycleInputSchemaVersion":
    "Versión del documento de entrada del ciclo de vida para la que está escrita esta regla",
  "settings.refLifecycleInputEvaluationTime":
    "Instante RFC3339 capturado una vez por ejecución, para que todos los sujetos se comparen con el mismo reloj. Úsalo para cálculos de fechas: time.now_ns() existe, pero haría que el mismo sujeto decidiera distinto en un reintento.",
  "settings.refLifecycleSectionSubject":
    "— El título, la temporada o el episodio que se evalúa",
  "settings.lifecycleFileSummary": "{{count}} archivos · {{size}}",
  "settings.lifecycleTestTitle": "Elige un título para probar",
  "settings.lifecyclePreviewExcluded": "Excluido de las acciones",
  "settings.lifecyclePreviewEstimatedDue": "Si coincidiera ahora: {{time}}",
  "settings.lifecyclePreviewDue": "Fin del periodo de gracia: {{time}}",
  "settings.lifecyclePreviewSubject": "Sujeto de prueba",
  "settings.lifecyclePreviewSample": "Muestra de la biblioteca",
  "settings.lifecycleRuleTemplate": "Plantilla",
  "settings.lifecycleRuleTemplatePlaceholder": "Empezar desde una plantilla",
  "settings.lifecycleFileDeleted": "Eliminado",
  "settings.lifecycleFilePending": "Pendiente",
  "settings.lifecycleFileColPath": "Archivo",
  "settings.lifecycleFileResults": "Resultados de archivos",
  "settings.lifecycleFileProgress":
    "{{completed}} eliminados · {{remaining}} restantes",
  "settings.refLifecycleSubjectId":
    "ID de título, colección o episodio de Scryer para el ámbito seleccionado",
  "settings.refLifecycleCollectionId":
    "ID de la colección de temporada a la que pertenecen los sujetos de temporada y episodio, cuando se conoce",
  "settings.refLifecycleSubjectKind":
    "Granularidad que se evalúa: title, season o episode",
  "settings.refLifecycleSubjectTitleId":
    "Identificador de Scryer del título al que pertenece el sujeto",
  "settings.refLifecycleSubjectSeasonNumber":
    "Número de temporada para sujetos de temporada y episodio, cuando se conoce",
  "settings.refLifecycleSubjectEpisodeId":
    "Identificador del episodio; solo presente para sujetos de episodio",
  "settings.refLifecycleSubjectFacet":
    "Tipo de contenido del título (movie, series, anime)",
  "settings.refLifecycleSubjectName":
    "Etiqueta visible del título, la temporada o el episodio",
  "settings.refLifecycleSubjectYear":
    "Año de estreno del título, cuando se conoce",
  "settings.refLifecycleSectionLibrary":
    "— La biblioteca en la que está el sujeto",
  "settings.refLifecycleLibraryId":
    "Identificador de la biblioteca que contiene el sujeto",
  "settings.refLifecycleLibraryName": "Nombre visible de esa biblioteca",
  "settings.refLifecycleSectionQualityProfile":
    "— El perfil de calidad al que corresponde esta evaluación",
  "settings.refLifecycleQualityProfileId":
    "ID del perfil de calidad, si se conoce",
  "settings.refLifecycleQualityProfileName":
    "Nombre del perfil de calidad, si se conoce",
  "settings.refLifecycleQualityProfileMain":
    "Si es el perfil de calidad principal del título",
  "settings.refLifecycleQualityProfileEvaluation":
    '"title" decide las acciones de todo el título sobre todos los archivos; "quality_profile" decide las acciones de archivos, búsqueda, perfil de calidad y subtítulos solo para los archivos de este perfil',
  "settings.refLifecycleSectionSeason":
    "Temporada (solo cabeceras de temporada)",
  "settings.refLifecycleSeasonId": "ID de la temporada que se está decidiendo.",
  "settings.refLifecycleSeasonFacts":
    "Los datos propios de la temporada, que leen cabeceras de temporada como delete_season_files.",
  "settings.refLifecycleSeasonObservations":
    "Envoltorios de observación de los datos de la temporada.",
  "settings.refLifecycleSectionEpisode":
    "Episodio (solo cabeceras de episodio)",
  "settings.refLifecycleEpisodeId": "ID del episodio que se está decidiendo.",
  "settings.refLifecycleEpisodeNumber":
    "Número del episodio dentro de su temporada, cuando se conoce.",
  "settings.refLifecycleEpisodeFacts":
    "Los datos propios del episodio, que leen cabeceras de episodio como delete_episode_files.",
  "settings.refLifecycleEpisodeObservations":
    "Envoltorios de observación de los datos del episodio.",
  "settings.refLifecycleFactsStorageRoots":
    "Una entrada por cada raíz configurada en la que están los archivos del sujeto, con el espacio libre de esa raíz. Desconocido cuando no se puede leer alguna de esas raíces.",
  "settings.refLifecycleSectionStorageRoots": "Raíz de almacenamiento",
  "settings.refLifecycleStorageRootId": "ID de la raíz configurada.",
  "settings.refLifecycleStorageRootPath": "Ruta de la raíz configurada.",
  "settings.refLifecycleStorageRootAvailableBytes":
    "Bytes libres en el volumen de la raíz.",
  "settings.refLifecycleStorageRootTotalBytes":
    "Bytes totales del volumen de la raíz.",
  "settings.refLifecycleStorageRootAvailablePercent":
    "Espacio libre en el volumen de la raíz, como porcentaje de su total.",
  "settings.refLifecycleFactsStorageRootsValue":
    "Las raíces en las que están los archivos del sujeto, cuando se conocen.",
  "settings.refLifecycleSectionFacts":
    "— La instantánea de datos; cada dato es un valor simple y la clave falta cuando el dato está ausente o no se pudo observar",
  "settings.refLifecycleFactsMonitored": "Si el sujeto está monitorizado",
  "settings.refLifecycleFactsTags":
    "Etiquetas definidas por el usuario heredadas del título al que pertenece, en minúsculas, del registro de etiquetas que mantiene un administrador en Ajustes; se excluyen las entradas de ajustes reservadas scryer:",
  "settings.refLifecycleFactsQualityProfileId":
    "Perfil de calidad heredado del título al que pertenece",
  "settings.refLifecycleFactsAddedAt":
    "Cuándo se añadió el sujeto a la biblioteca",
  "settings.refLifecycleFactsAddedByUserId":
    "Qué usuario añadió el sujeto; ausente cuando lo creó un escaneo o el descubrimiento",
  "settings.refLifecycleFactsAddedByUsername":
    "Nombre del usuario que añadió el sujeto",
  "settings.refLifecycleFactsRequested":
    "Si una solicitud de contenido creó el sujeto",
  "settings.refLifecycleFactsRequestedByUserIds":
    "Usuarios que solicitaron el sujeto: quien lo envió más los solicitantes adicionales",
  "settings.refLifecycleFactsRequestedByUsernames":
    "Nombres de esos solicitantes",
  "settings.refLifecycleFactsRequestedAt":
    "Cuándo se solicitó el título por primera vez",
  "settings.refLifecycleFactsFirstImportedAt":
    "Cuándo se importó por primera vez un archivo para el sujeto",
  "settings.refLifecycleFactsLastUpgradedAt":
    "Cuándo recibió el sujeto su última mejora. Aún no se recopila, así que siempre es desconocido.",
  "settings.refLifecycleFactsHasFile":
    "Si el sujeto tiene al menos un archivo en el disco",
  "settings.refLifecycleFactsFileCount":
    "Cuántos archivos tiene el sujeto en el disco",
  "settings.refLifecycleFactsTotalFileSizeBytes":
    "Tamaño combinado en disco de los archivos del sujeto",
  "settings.refLifecycleFactsFiles":
    "Los archivos del sujeto, con detalle multimedia por archivo",
  "settings.refLifecycleFactsEpisodeCount":
    "Cuántos episodios abarca el sujeto",
  "settings.refLifecycleFactsEpisodeFileCount":
    "Cuántos de esos episodios tienen archivo",
  "settings.refLifecycleFactsMonitoredEpisodeCount":
    "Cuántos de esos episodios están monitorizados",
  "settings.refLifecycleFactsPolicySkippedEpisodeCount":
    "Cuántos de esos episodios no están monitorizados porque la política de relleno o de recapitulación los omite",
  "settings.refLifecycleFactsEpisodePositionByAirDate":
    "Posición del episodio por fecha de emisión dentro de su serie",
  "settings.refLifecycleFactsSeasonPositionByAirDate":
    "Posición de la temporada según su episodio descargado apto más reciente",
  "settings.refLifecycleFactsActiveDownloads":
    "Si el sujeto tiene una descarga en curso. Aún no se recopila, así que siempre es desconocido.",
  "settings.refLifecycleFactsWatchedByUserIds":
    "Usuarios que vieron el sujeto. Para una temporada o una serie entera, solo los usuarios que vieron todos sus episodios emitidos, incluidos los que no tienen archivo. Los episodios futuros se excluyen; las fechas de emisión sin resolver o las señales incompletas son desconocidas. Una temporada o serie sin episodios emitidos nunca está completada.",
  "settings.refLifecycleFactsLastWatchedAt":
    "Cuándo reprodujo alguien el sujeto por última vez",
  "settings.refLifecycleFactsWatchedByUsernames":
    "Nombres de los usuarios que vieron el sujeto",
  "settings.refLifecycleFactsWatchedByUsers":
    "Cada usuario que vio el sujeto, con su última reproducción y cuántas veces lo reprodujo",
  "settings.refLifecycleFactsWatchedByAnyRequester":
    "Si al menos uno de los solicitantes del sujeto lo ha reproducido",
  "settings.refLifecycleFactsWatchedByAllRequesters":
    "Si todos los solicitantes del sujeto lo han reproducido",
  "settings.refLifecycleFactsRequestLeaseState":
    "Estado agregado de las concesiones de solicitud del sujeto: none, dormant, active o expired",
  "settings.refLifecycleFactsRequestLeaseExpiresAt":
    "Cuándo vence la última concesión vigente sobre el sujeto",
  "settings.refLifecycleFactsActiveRetentionClaims":
    "Cuántas concesiones de solicitud siguen reteniendo el sujeto",
  "move.dialogTitle": "Mover títulos",
  "move.destinationLibrary": "Biblioteca de destino",
  "move.destinationRoot": "Raíz de destino",
  "move.destinationRootPlaceholder": "Elige una raíz",
  "move.actionHeading": "Mover a…",
  "move.actionDescription":
    "Mueve los archivos de este título a otra carpeta raíz o a otra biblioteca.",
  "move.actionButton": "Mover a…",
  "move.kindRootHeading": "Mover a otra raíz",
  "move.kindLibraryHeading": "Mover a otra biblioteca",
  "move.noOtherRoots":
    "Esta biblioteca no tiene otra carpeta raíz a la que mover. Añade una a la biblioteca o mueve el título a otra biblioteca.",
  "move.back": "Atrás",
  "move.next": "Siguiente",
  "move.destinationNoSelection": "No hay títulos seleccionados.",
  "move.destinationMixedSourceLibraries":
    "La selección abarca varias bibliotecas; mueve una biblioteca a la vez.",
  "move.destinationCrossLibraryNotice":
    "Estos títulos salen de su biblioteca actual y pasan a formar parte de {{library}}.",
  "move.transferIntoLibrary": "Se transfiere a {{library}}.",
  "move.sameNameWarning":
    "{{library}} ya tiene un título llamado «{{title}}». Scryer nunca fusiona por nombre, así que esta transferencia deja dos títulos con ese nombre.",
  "move.ambiguousDestinationHelp":
    "Varios títulos de la biblioteca de destino comparten la identidad de este título y Scryer no adivinará entre ellos. Resuelve primero la identidad en la biblioteca de destino y vuelve a mover este título.",
  "move.ambiguousCandidateShared": "Comparte {{identities}}",
  "move.mergeStatement":
    "Se fusiona con «{{title}}». Los dos pasan a ser un solo título: la identidad de este título se absorbe y prevalecen los ajustes de «{{title}}».",
  "move.mergeSummaryHeading": "Qué hace esta fusión",
  "move.mergeNoDetails": "Esta fusión no traslada nada más.",
  "move.mergeBlockedHeading":
    "Esta fusión no puede ejecutarse: estos registros no se pueden trasladar.",
  "move.mergeCarried":
    "{{files}} archivo(s) multimedia y {{history}} entradas de historial vienen con él.",
  "move.mergeDropped":
    "{{count}} otro(s) registro(s) del título fusionado no se conservan y se retiran con él.",
  "move.mergeRoleChangesHeading":
    "{{demotions}} archivo(s) pasan a ser copias adicionales",
  "move.mergeRoleChangesHeadingPlain": "Roles de los archivos",
  "move.mergeRoleGroup.DESTINATION_PRIMARY_RETAINED":
    "“{{title}}” ya tiene un archivo principal para estos episodios. Los archivos entrantes se conservan como copias adicionales y no se reemplaza nada de lo que ya existe.",
  "move.mergeRoleGroup.DESTINATION_PRIMARY_RETAINED_TITLE":
    "“{{title}}” ya tiene un archivo principal. El archivo entrante se conserva como copia adicional y no se reemplaza nada de lo que ya existe.",
  "move.mergeRoleGroup.SOURCE_PRIMARY_ALREADY_CLAIMED":
    "Otro archivo de este movimiento ya es el principal para estos episodios, así que estos se conservan como copias adicionales.",
  "move.mergeRoleGroup.SOURCE_PRIMARY_ALREADY_CLAIMED_TITLE":
    "Otro archivo de este movimiento ya es el principal, así que este se conserva como copia adicional.",
  "move.mergeRoleGroup.COLLAPSED_SOURCE_EPISODES":
    "Estos archivos figuran aquí bajo dos episodios que en el destino son uno solo. Allí cada uno figura una sola vez.",
  "move.mergeRoleUnnamedFile": "archivo {{id}}",
  "move.catalogOnlyFastPath":
    "Estos títulos no tienen archivos en disco, así que es una reasignación solo de catálogo: no se mueve nada y no hace falta elegir modo.",
  "move.selectDestinationPrompt": "Elige una raíz de destino para ver el plan.",
  "move.previewLoading": "Creando el plan…",
  "move.gatheringInfo": "Recopilando toda la información...",
  "move.methodManaged": "Scryer mueve los archivos",
  "move.methodManual": "Yo moveré los archivos",
  "move.manualLoading": "Cargando las instrucciones de carpetas...",
  "move.manualInstructions":
    "Mueve los archivos, luego vuelve y haz clic en Siguiente.",
  "move.changeDestination": "Cambiar destino",
  "move.manualMappingChanged":
    "Las ubicaciones del catálogo han cambiado. Revisa las carpetas actualizadas antes de volver a hacer clic en Siguiente.",
  "move.manualStructure":
    "Usa las carpetas de destino de abajo, conservando los nombres de archivo y los directorios relativos. Siguiente actualiza el catálogo y confía en que hayas movido los archivos; Scryer no los comprobará ni los cambiará.",
  "move.manualSource": "Carpeta actual",
  "move.manualDestination": "Mover a la carpeta",
  "move.retryInstructions": "Volver a cargar las instrucciones",
  "move.previewFailed": "No se pudo previsualizar el movimiento.",
  "move.planChanged":
    "El plan cambió desde que lo previsualizaste. Revisa el plan actualizado antes de confirmar.",
  "move.rePreview": "Previsualizar de nuevo",
  "move.summaryTitles": "Títulos",
  "move.summaryFiles": "Archivos",
  "move.summarySize": "Tamaño total",
  "move.sampledItems": "muestra",
  "move.blockedHeading": "{{count}} título(s) todavía no pueden moverse",
  "move.blockedHelp":
    "Deselecciónalos para mover el resto o espera a que termine su trabajo.",
  "move.deselect": "Deseleccionar",
  "move.deselectedCount": "{{count}} título(s) retirados de este movimiento.",
  "move.restoreSelection": "Restaurar selección",
  "move.titleFileSummary": "{{files}} archivo(s) · {{size}}",
  "move.freeSpaceRequired":
    "Necesita {{required}} en el destino; {{available}} libres.",
  "move.freeSpaceUnknown": "desconocido",
  "move.freeSpaceInsufficient": "El destino no tiene suficiente espacio libre.",
  "move.startRefusedNoSpace":
    "El destino no tiene suficiente espacio libre para este movimiento. Libera espacio o mueve menos títulos y vuelve a intentarlo.",
  "move.freeSpaceNotProbed": "No se pudo medir el volumen de destino.",
  "move.freeSpaceRecycleOtherVolume":
    "La papelera está en otro volumen y necesita {{required}}.",
  "move.typedConfirmationPrompt": "Escribe la frase para confirmar",
  "move.confirm": "Iniciar movimiento",
  "move.startFailed": "No se pudo iniciar el movimiento.",
  "move.operationLoading": "Cargando la operación…",
  "move.operationLoadFailed": "No se pudo cargar la operación.",
  "move.operationMissing": "Esa operación ya no existe.",
  "move.operationProgress":
    "Títulos {{titles}} · Archivos {{files}} · {{bytes}}",
  "move.transferShowMore": "Mostrar más",
  "move.groupShowing": "Mostrando {{shown}} de {{total}}",
  "move.groupShowMore": "Mostrar {{count}} más",
  "move.transferFilesForTitle": "Mostrar archivos de {{title}}",
  "move.transferFilePath": "Archivo",
  "move.transferCopyProgress": "Colocación",
  "move.transferPlacementAwaitingComparison": "Esperando la comparación",
  "move.transferVerifyProgress": "Verificación",
  "move.transferNoFiles": "No hay transferencias de archivos para este título.",
  "move.transferFileState.QUEUED": "En cola",
  "move.transferFileState.WAITING_FOR_STORAGE":
    "Esperando al almacenamiento · se comprueba cada 2 min",
  "move.transferFileState.DUPLICATE": "Duplicado (sin copia)",
  "move.transferFileState.MOVING": "Moviendo",
  "move.transferFileState.VERIFYING": "Verificando",
  "move.transferFileState.COMPARING": "Comparando archivos",
  "move.transferFileState.RECORDING": "Registrando el resultado",
  "move.transferFileState.DONE": "Hecho",
  "move.transferFileState.FAILED": "Error",
  "move.transferFileState.BLOCKED": "Bloqueado",
  "move.transferFileState.CANCELED": "Cancelado",
  "move.transferFileState.NOT_PROCESSED": "Sin procesar",
  "move.transferShowLess": "Mostrar menos",
  "move.transferOverallProgress": "Progreso total",
  "move.transferEstimating": "Estimando…",
  "move.transferDisconnected": "Reconectando…",
  "move.transferEta": "Quedan unos {{minutes}} min",
  "move.transferColumnTitle": "Título",
  "move.transferColumnStatus": "Estado",
  "move.transferColumnFiles": "Archivos hechos/total",
  "move.transferColumnCurrentFile": "Archivo actual",
  "move.transferColumnProgress": "Progreso",
  "move.transferRange": "{{from}}–{{to}} de {{total}}",
  "move.transferPrevious": "Anterior",
  "move.transferNext": "Siguiente",
  "move.transferActive": "{{copying}} moviendo · {{verifying}} verificando",
  "move.transferActiveRecording":
    "{{copying}} moviendo · {{verifying}} verificando · {{recording}} registrando",
  "move.transferTitleRecording": "Registrando los resultados",
  "move.transferDetailPending": "No hay más detalles disponibles.",
  "move.assetRenamedAs": "{{from}} → {{to}}",
  "move.assetDeduplicatedAgainst": "{{from}} deduplicado frente a {{to}}",
  "move.cancelAction": "Cancelar operación",
  "move.cancelRequested":
    "Cancelación solicitada; la operación se detiene en el siguiente título.",
  "move.cancelNotPossible": "Esta operación ya ha terminado.",
  "move.cancelFailed": "No se pudo solicitar la cancelación.",
  "move.cancelDraining": "Deteniéndose en el siguiente título",
  "move.resumeAction": "Reanudar",
  "move.resumeRequested": "Reanudando desde el último punto verificado.",
  "move.resumeNotPossible": "Esta operación no se puede reanudar.",
  "move.resumeFailed": "No se pudo reanudar la operación.",
  "move.retryAction": "Reintentar",
  "move.retryRequested":
    "Reintentando desde el último punto de control verificado.",
  "move.retryNotPossible": "Esta operación no se puede reintentar.",
  "move.retryFailed": "No se pudo reintentar la operación.",
  "move.abandonAction": "Abandonar",
  "move.abandonRequested":
    "Abandonada. Sus títulos y raíces quedan liberados; los títulos terminados no cambian, y Reintentar mueve el resto cuando vuelva el almacenamiento.",
  "move.abandonNotPossible": "Esta operación ya se ha detenido.",
  "move.abandonFailed": "No se pudo abandonar la operación.",
  "move.stalledNoRunner": "Sin ejecutor",
  "move.stalledGuidance":
    "Ningún ejecutor está trabajando en esta operación. Si el almacenamiento ha vuelto, pulsa Reanudar. Si no va a volver, pulsa Abandonar para liberar sus títulos y raíces; después podrás usar Reintentar.",
  "move.planAgainAction": "Planificar de nuevo",
  "move.planAgainTitleAction": "Planificar de nuevo este título",
  "move.planAgainFailed": "No se pudo abrir el diálogo de movimiento.",
  "move.planAgainCatalogBlocked":
    "{{count}} título(s) quedan fuera de Planificar de nuevo porque su actualización del catálogo no terminó después de verificar los archivos; Reintentar los termina.",
  "move.reason.ownership_conflict":
    "Otra operación sigue siendo propietaria de algunos de estos títulos o raíces. Espera a que termine (o cancélala) y vuelve a intentarlo.",
  "move.reason.storage_error":
    "No se pudo leer o escribir un archivo. No se quitó nada del origen. Corrige el problema de almacenamiento (espacio libre, permisos, el montaje) y vuelve a intentarlo; los archivos ya verificados no se vuelven a copiar.",
  "move.reason.verification_mismatch":
    "Un archivo copiado no coincidía con su origen. El origen no se ha tocado y la copia no es de confianza. Vuelve a intentarlo; si el mismo archivo vuelve a fallar, revisa el disco de destino.",
  "move.reason.stale_plan":
    "Algo cambió bajo el plan después de tomar la vista previa. Los títulos completados son coherentes. Vuelve a planificar el movimiento para continuar con una vista previa nueva.",
  "move.reason.merge_unavailable":
    "Este título ya no se puede fusionar con su destino. Corrige el título de destino (o desmárcalo) y vuelve a planificar el movimiento.",
  "move.reason.catalog_write_failed":
    "Los archivos se copiaron y verificaron, pero falló la actualización del catálogo. No se quitó nada del origen. Reintenta para terminar la actualización del catálogo; no planifiques un movimiento nuevo para este título hasta que se complete.",
  "move.reason.source_cleanup_failed":
    "El movimiento terminó, pero no se pudo quitar la copia antigua. Reintenta para quitarla, o confirma que el título se reproduce desde su nueva ubicación y elimina tú mismo la carpeta antigua.",
  "move.reason.stranded":
    "Esta operación se aceptó pero nunca se ejecutó. Reinténtala o vuelve a planificar el movimiento.",
  "move.reason.canceled":
    "Cancelada en el límite de un título. Los títulos completados no cambian; reintenta para mover el resto.",
  "move.reason.abandoned":
    "Abandonada. Los títulos completados no cambian. Reintenta cuando vuelva el almacenamiento.",
  "move.reason.root_unavailable":
    "Una raíz que necesita esta operación no está disponible. Reanuda cuando vuelva a estar montada, o abandona la operación para liberar sus títulos.",
  "move.class.ROOT_MOVE": "Moviendo a la raíz de destino",
  "move.class.CROSS_LIBRARY_TRANSFER": "Transfiriendo a otra biblioteca",
  "move.class.CATALOG_ONLY": "Solo catálogo (sin archivos en disco)",
  "move.class.NO_OP": "Ya está en el destino",
  "move.class.NEEDS_RESOLUTION": "Necesita una decisión",
  "move.class.INCOMPATIBLE": "No puede ir ahí",
  "move.planKind.MOVE": "Movimientos",
  "move.planKind.RENAME": "Renombrados",
  "move.planKind.MERGE": "Fusiones",
  "move.planKind.DEDUP": "Posible fusión de archivos idénticos",
  "move.planKind.CATALOG_CHANGE": "Cambios de catálogo",
  "move.planKind.ROLE_CHANGE": "Cambios de rol",
  "move.planKind.NO_OP": "Sin cambios",
  "move.planKind.BLOCKED": "Bloqueados",
  "move.planKind.UNMANAGED_CONTENT": "Contenido no gestionado",
  "move.planKind.WARNING": "Avisos",
  "move.operationState.QUEUED": "En cola",
  "move.operationState.PREPARING": "Preparando",
  "move.operationState.MOVING": "Moviendo",
  "move.operationState.VERIFYING": "Verificando",
  "move.transferDismiss": "Descartar",
  "move.operationState.RECONCILING": "Reconciliando",
  "move.operationState.CLEANING_UP": "Limpiando",
  "move.operationState.COMPLETED": "Completado",
  "move.operationState.COMPLETED_WITH_WARNINGS": "Completado con avisos",
  "move.operationState.CANCELED": "Cancelado",
  "move.operationState.FAILED": "Fallido",
  "move.checkpointState.PENDING": "Pendiente",
  "move.checkpointState.MOVING": "Moviendo",
  "move.checkpointState.VERIFYING": "Verificando",
  "move.checkpointState.RECONCILING": "Reconciliando",
  "move.checkpointState.CLEANING_UP": "Limpiando",
  "move.checkpointState.COMPLETED": "Completado",
  "move.checkpointState.COMPLETED_WITH_WARNINGS": "Completado con avisos",
  "move.checkpointState.SKIPPED": "Omitido",
  "move.checkpointState.BLOCKED": "Bloqueado",
  "move.checkpointState.FAILED": "Fallido",
  "move.operationType.TITLE_FOLDER_RECOVERY":
    "Recuperación de carpetas de títulos (se conservan los originales)",
  "move.operationType.FOLDER_REASSIGNMENT": "Reasignación de carpeta",
  "move.operationType.ROOT_MOVE": "Movimiento de raíz",
  "move.operationType.ROOT_CHANGE": "Cambio de raíz",
  "move.operationType.ROOT_CONSOLIDATION": "Consolidación de raíces",
  "move.operationType.CROSS_LIBRARY_TRANSFER":
    "Transferencia entre bibliotecas",
  "move.toastPreparing": "Preparando…",
  "move.toastTitlesProgress": "{{current}} / {{total}} títulos",
  "move.toastDoneSubtitle": "Movimiento completado · {{count}} títulos",
  "move.toastWarningsSubtitle": "Completado con avisos · {{count}} títulos",
  "move.toastWarningsChip": "Algunos títulos requieren revisión en Actividad.",
  "move.toastFailedSubtitle": "Movimiento fallido",
  "move.toastCanceledSubtitle": "Movimiento cancelado",
  "move.startedHeading":
    "El movimiento ha comenzado. Sigue su progreso en Actividad.",
  "move.viewInActivity": "Ver en Actividad",
  "rootChange.rowAction": "Cambiar raíz",
  "rootChange.unavailableWhileUnsaved":
    "Guarda o descarta primero los cambios pendientes en las raíces.",
  "rootChange.dialogTitle": "Cambiar raíz",
  "rootChange.dialogDescription":
    "Todo lo que hay en {path} se mueve. Una operación sobre toda la raíz no puede dejar atrás ningún título.",
  "rootChange.destinationHeading": "Adónde va esta raíz",
  "rootChange.destinationNewPath": "Una ruta nueva",
  "rootChange.destinationNewPathHelp":
    "La raíz conserva su identidad y sus asignaciones de títulos; solo cambia su ruta.",
  "rootChange.destinationExistingRoot": "Otra raíz de esta biblioteca",
  "rootChange.destinationExistingRootHelp":
    "Esta raíz se integra en la que elijas y su configuración se retira.",
  "rootChange.destinationNoOtherRoots":
    "Esta biblioteca no tiene otra raíz en la que integrarse.",
  "rootChange.destinationPathPlaceholder": "/mnt/disco-nuevo/peliculas",
  "rootChange.planChanged":
    "El plan ha cambiado desde la vista previa. Vuelve a previsualizar antes de confirmar.",
  "rootChange.previewFailed": "No se pudo previsualizar este cambio de raíz.",
  "rootChange.previewing": "Leyendo toda la raíz.",
  "rootChange.preview": "Vista previa",
  "rootChange.confirm": "Iniciar",
  "rootChange.startFailed": "No se pudo iniciar este cambio de raíz.",
  "rootChange.startedHeading":
    "El cambio de raíz ha comenzado. Síguelo en Actividad.",
  "rootChange.viewInActivity": "Ver en Actividad",
  "rootChange.identityKeepsRoot":
    "Esta raíz conserva su identidad y las {titles} asignaciones de títulos que tiene.",
  "rootChange.identityKeepsDefault":
    "Sigue siendo la raíz predeterminada de esta biblioteca.",
  "rootChange.identityLosesDefault":
    "Ya no es la raíz predeterminada de esta biblioteca.",
  "rootChange.consolidationStatement":
    "Los {titles} títulos de esta raíz se mueven a la raíz que has elegido.",
  "rootChange.consolidationRetiresConfiguration":
    "La configuración de la raíz de origen se retira cuando todo haya llegado y haya terminado todo el reciclaje.",
  "rootChange.defaultTransfers":
    "La raíz de destino pasa a ser la predeterminada de esta biblioteca, así que el contenido nuevo irá allí.",
  "rootChange.defaultStays":
    "La raíz predeterminada de esta biblioteca no cambia.",
  "rootChange.accountingHeading": "Todos los títulos de esta raíz",
  "rootChange.accountingAssigned": "Asignados",
  "rootChange.accountingRelocating": "Se mueven",
  "rootChange.accountingCatalogOnly": "Solo catálogo",
  "rootChange.accountingBlocked": "Bloqueados",
  "rootChange.accountingDoesNotClose":
    "Las cifras no suman el total. No confirmes este plan.",
  "rootChange.blockedTitlesHeading":
    "{count} títulos no pueden entrar en esta operación.",
  "rootChange.blockedTitlesNoExclude":
    "Repáralos antes de empezar. Una operación sobre toda la raíz no puede dejar atrás ningún título.",
  "rootChange.groupsHeading": "Qué hace esta consolidación",
  "rootChange.group.movingIntoUnusedFolders": "A carpetas libres",
  "rootChange.group.mergingWithDestinationTitles": "Se fusionan",
  "rootChange.group.folderNameCollisions": "Nombre de carpeta ocupado",
  "rootChange.group.mediaCollisions": "Nombre de medio ocupado",
  "rootChange.group.dedupEligibleFiles": "Posiblemente idénticos",
  "rootChange.group.companionCollisions":
    "Nombre de archivo acompañante ocupado",
  "rootChange.group.untrackedSourceEntries": "Sin seguimiento en el origen",
  "rootChange.renamedFoldersHeading": "Carpetas que cambian de nombre",
  "rootChange.renamedFoldersSampled":
    "Aquí solo se listan las primeras carpetas.",
  "rootChange.contentHeading": "Qué hay en esta raíz",
  "rootChange.contentManaged": "Medios con seguimiento",
  "rootChange.contentCompanions": "Archivos acompañantes",
  "rootChange.contentUnknown": "Sin explicar",
  "rootChange.contentSampled": "Aquí solo se listan las primeras entradas.",
  "rootChange.unknownContentHelp":
    "{bytes} de contenido que nada rastrea. Nunca se mueve, nunca se borra, y mantiene en pie la ubicación antigua.",
  "rootChange.retirementHeading": "La ubicación antigua después",
  "rootChange.retirementEmptyDirectoriesOnly":
    "Solo se eliminan directorios vacíos: {count} de ellos.",
  "rootChange.retirementVerificationFirst":
    "No se elimina nada del origen antes de verificar su copia en el destino.",
  "rootChange.retirementRetainedHeading": "Se mantienen con su contenido:",
  "rootChange.retirementBlockedHeading":
    "La ubicación antigua se mantiene hasta que se resuelva esto:",
  "rootChange.retirementPermitted": "Nada impide retirar la ubicación antigua.",
  "rootChange.verificationStatement":
    "{files} archivos ({bytes}) se verifican por completo en el destino antes de reciclar ningún origen.",
  "rootChange.insufficientSpace":
    "El destino no tiene los {required} que esto necesita.",
  "rootChange.typedConfirmationPrompt": "Escribe la frase para confirmar",
  "rootChange.reason.root_identity_retained":
    "La raíz conserva su identidad; solo cambia su ruta.",
  "rootChange.reason.catalog_only_root_change":
    "Sin archivos con seguimiento, así que es una reasignación solo de catálogo.",
  "rootChange.reason.title_blocked_for_root_change":
    "Este título todavía no puede entrar en el cambio de raíz.",
  "rootChange.reason.unknown_root_content":
    "Contenido en la raíz que ningún título explica.",
  "rootChange.reason.source_retirement_blocked":
    "La ubicación antigua todavía no puede retirarse.",
  "rootChange.reason.file_outside_title_folder":
    "Un archivo con seguimiento que está fuera de la carpeta de su título.",
  "rootChange.reason.hardlinked_source":
    "El archivo de origen tiene otros enlaces duros, que no siguen al movimiento.",
  "rootChange.reason.roots_consolidated":
    "Todos los títulos de esta raíz se mueven a la raíz de destino.",
  "rootChange.reason.default_root_transferred":
    "La raíz de destino pasa a ser la predeterminada de esta biblioteca.",
  "rootChange.reason.moves_into_unused_folder":
    "Se mueve a una carpeta que nadie ocupa.",
  "rootChange.reason.merges_with_destination_title":
    "Se fusiona con un título de destino con el que comparte identidad.",
  "rootChange.reason.folder_name_uniqued":
    "El nombre de carpeta está ocupado en el destino, así que esta se renombra.",
  "rootChange.reason.catalog_only_consolidation":
    "Sin archivos con seguimiento, así que es una reasignación solo de catálogo.",
  "rootChange.reason.destination_folder_exists":
    "La carpeta de destino ya existe.",
  "rootChange.retirementBlocker.blocked_titles":
    "Algunos títulos no pueden entrar en la operación.",
  "rootChange.retirementBlocker.unexplained_source_content":
    "Contenido en el origen que nada explica.",
  "rootChange.refusal.root_change_path_not_absolute":
    "Indica una ruta absoluta.",
  "rootChange.refusal.root_change_paths_overlap":
    "La ruta nueva está dentro de la antigua, o al revés.",
  "rootChange.refusal.root_change_source_root_is_symlink":
    "Esta raíz es un enlace simbólico. Apúntala primero al directorio real.",
  "rootChange.refusal.root_change_source_root_unavailable":
    "Esta raíz no se puede leer ahora mismo, así que no se puede planificar su contenido.",
  "rootChange.refusal.root_change_destination_not_empty":
    "La ruta nueva ya tiene contenido. Elige un directorio vacío o nuevo.",
  "rootChange.refusal.root_change_destination_parent_missing":
    "El directorio padre de la ruta nueva no existe.",
  "rootChange.refusal.root_change_destination_is_configured_root":
    "Esa ruta ya está configurada como raíz de otra biblioteca.",
  "rootChange.refusal.root_change_destination_conflicts_with_recycle_bin":
    "Esa ruta se superpone con la papelera de reciclaje personalizada: no puede contener la papelera ni estar dentro de ella.",
  "rootChange.refusal.root_change_mode_not_supported":
    "Un cambio de raíz siempre mueve los archivos; «los archivos ya están ahí» no se ofrece aquí.",
  "rootChange.refusal.root_consolidation_path_not_absolute":
    "Indica una ruta absoluta.",
  "rootChange.refusal.root_consolidation_same_root":
    "Una raíz no puede integrarse en sí misma.",
  "rootChange.refusal.root_consolidation_paths_overlap":
    "Una de estas raíces está dentro de la otra.",
  "rootChange.refusal.root_consolidation_source_root_is_symlink":
    "Esta raíz es un enlace simbólico. Apúntala primero al directorio real.",
  "rootChange.refusal.root_consolidation_source_root_unavailable":
    "Esta raíz no se puede leer ahora mismo, así que no se puede planificar su contenido.",
  "rootChange.refusal.root_consolidation_destination_root_unavailable":
    "La raíz de destino no se puede leer ahora mismo, así que no se puede planificar contra lo que ya contiene.",
  "rootChange.refusal.root_consolidation_mode_not_supported":
    "Una consolidación siempre mueve los archivos; «los archivos ya están ahí» no se ofrece aquí.",
  "indexerSearch.queryPlaceholder":
    "Buscar un lanzamiento en todos los indexadores…",
  "indexerSearch.scope.indexers": "Indexadores",
  "indexerSearch.scope.indexersAll": "Todos ({{count}})",
  "indexerSearch.scope.indexersSome": "{{count}} seleccionados",
  "indexerSearch.scope.indexersAllOption": "Todos los indexadores",
  "indexerSearch.scope.categories": "Categorías",
  "indexerSearch.advanced": "Avanzado",
  "indexerSearch.advanced.minSize": "Tamaño mín.",
  "indexerSearch.advanced.maxSize": "Tamaño máx.",
  "indexerSearch.advanced.minSeeders": "Seeders mín.",
  "indexerSearch.advanced.maxAge": "Antigüedad máx.",
  "indexerSearch.advanced.limit": "Límite de resultados",
  "indexerSearch.page.next": "Página siguiente",
  "indexerSearch.page.localSort":
    "La ordenación y los filtros se aplican a esta página. Cada página nueva sigue el orden del servidor, de más reciente a más antiguo.",
  "indexerSearch.page.pending":
    "Algunos indexadores siguen buscando. Continúa para comprobar si hay más resultados.",
  "indexerSearch.error.capacity":
    "La caché de búsqueda está llena. Inicia una búsqueda nueva cuando terminen otras búsquedas.",
  "indexerSearch.error.cursor":
    "Un indexador repitió su cursor de página y no puede continuar esta búsqueda.",
  "indexerSearch.error.offset":
    "Esta continuación de búsqueda no es válida. Vuelve a iniciar la búsqueda.",
  "indexerSearch.error.cancelled": "Esta búsqueda se canceló.",
  "indexerSearch.error.expired":
    "Esta página ha caducado. Vuelve a iniciar la búsqueda.",
  "indexerSearch.error.limited":
    "Todos los indexadores seleccionados están en enfriamiento. Inténtalo de nuevo más tarde.",
  "indexerSearch.error.unavailable":
    "Ningún indexador seleccionado pudo responder a esta búsqueda.",
  "indexerSearch.unit.gib": "GiB",
  "indexerSearch.unit.days": "días",
  "indexerSearch.unit.perIndexer": "por indexador",
  "indexerSearch.saveSearch": "Guardadas",
  "indexerSearch.saveCurrentSearch": "Guardar búsqueda actual",
  "indexerSearch.savedSearchesEmpty": "Aún no hay búsquedas guardadas.",
  "indexerSearch.health.releases": "{{count}} lanzamientos",
  "indexerSearch.health.indexers": "{{answered}}/{{total}} indexadores",
  "indexerSearch.health.elapsed": "{{seconds}} s",
  "indexerSearch.health.stillSearching": "{{count}} de {{total}} aún buscando",
  "indexerSearch.health.failed": "falló",
  "indexerSearch.health.coolingDown": "en pausa",
  "indexerSearch.health.partial": "{{count}} · parcial",
  "indexerSearch.health.skipped": "omitido",
  "indexerSearch.skipReason.indexerDisabled": "El indexador está desactivado",
  "indexerSearch.skipReason.temporarilyDisabled": "Desactivado temporalmente",
  "indexerSearch.skipReason.temporarilyDisabledUntil":
    "Desactivado temporalmente hasta {{time}}",
  "indexerSearch.skipReason.backedOff": "En pausa tras fallos recientes",
  "indexerSearch.skipReason.backedOffUntil": "En pausa hasta {{time}}",
  "indexerSearch.skipReason.noTextSearch": "No admite búsqueda de texto",
  "indexerSearch.skipReason.queryBudget":
    "Por encima de su presupuesto de consultas",
  "indexerSearch.skipReason.queryBudgetUntil":
    "Por encima de su presupuesto de consultas hasta las {{time}}",
  "indexerSearch.skipReason.queryBudgetRetryAfter":
    "Por encima de su presupuesto de consultas; se le puede volver a preguntar en {{seconds}} s",
  "indexerSearch.queryBudget.partlySearched":
    "Búsqueda parcial: su presupuesto de consultas detuvo las peticiones restantes. Se conservan los resultados de las peticiones que envió.",
  "indexerSearch.caps.fresh": "Capacidades de la instantánea en caché",
  "indexerSearch.caps.managed": "Capacidades del indexador gestionado",
  "indexerSearch.caps.refreshed": "Capacidades actualizadas",
  "indexerSearch.caps.stale": "Usando las capacidades anteriores",
  "indexerSearch.caps.permissive":
    "Capacidades desconocidas; se intenta la búsqueda solicitada",
  "indexerSearch.caps.provider": "Capacidades declaradas por el proveedor",
  "indexerSearch.caps.unknown": "Origen de capacidades no disponible",
  "indexerSearch.caps.refreshFailed": "Falló la actualización de capacidades",
  "indexerSearch.caps.refreshDeferred": "Actualización de capacidades aplazada",
  "indexerSearch.caps.refreshUnavailable":
    "Actualización de capacidades no disponible",
  "indexerSearch.caps.retryAfter":
    "Espera de reintento del proveedor: {{seconds}} segundos",
  "indexerSearch.health.retryFailed": "Reintentar fallidos",
  "indexerSearch.refine.title": "Refinar",
  "indexerSearch.refine.reset": "Restablecer",
  "indexerSearch.facet.protocol": "Protocolo",
  "indexerSearch.facet.resolution": "Resolución",
  "indexerSearch.facet.source": "Fuente",
  "indexerSearch.facet.videoCodec": "Códec de vídeo",
  "indexerSearch.facet.audioCodec": "Códec de audio",
  "indexerSearch.facet.audioChannels": "Canales de audio",
  "indexerSearch.facet.audio": "Audio y HDR",
  "indexerSearch.facet.flags": "Etiquetas",
  "indexerSearch.facet.indexer": "Indexador",
  "indexerSearch.facet.size": "Tamaño",
  "indexerSearch.facet.usenet": "Usenet",
  "indexerSearch.facet.torrent": "Torrent",
  "indexerSearch.facet.atmos": "Atmos",
  "indexerSearch.facet.dolbyVision": "Dolby Vision",
  "indexerSearch.facet.hdr": "HDR",
  "indexerSearch.facet.freeleech": "Freeleech",
  "indexerSearch.facet.uploadFactor": "{{factor}}× subida",
  "indexerSearch.facet.proper": "Proper",
  "indexerSearch.sizeRange": "{{min}} – {{max}} GiB",
  "indexerSearch.results.matched": "{{count}} mostrados",
  "indexerSearch.sort.label": "Orden",
  "indexerSearch.column.release": "Lanzamiento",
  "indexerSearch.column.indexer": "Indexador",
  "indexerSearch.column.size": "Tamaño",
  "indexerSearch.column.age": "Antigüedad",
  "indexerSearch.column.peers": "Pares",
  "indexerSearch.row.select": "Seleccionar lanzamiento",
  "indexerSearch.row.grab": "Capturar",
  "indexerSearch.row.download": "Descargar archivo",
  "indexerSearch.download.unavailable":
    "Este lanzamiento es un enlace magnet y no tiene archivo que descargar",
  "indexerSearch.row.expand": "Ver detalles",
  "indexerSearch.row.collapse": "Ocultar detalles",
  "indexerSearch.row.grabs": "{{count}} capturas",
  "indexerSearch.row.swarm":
    "{{seeders}} seeders · {{leechers}} leechers · {{peers}} pares",
  "indexerSearch.protocol.nzb": "NZB",
  "indexerSearch.protocol.torrent": "Torrent",
  "indexerSearch.protocol.http": "HTTP",
  "indexerSearch.detail.title": "Detalle del lanzamiento",
  "indexerSearch.detail.publishDate": "Publicado",
  "indexerSearch.detail.releaseGroup": "Grupo de lanzamiento",
  "indexerSearch.detail.openOnIndexer": "Abrir en el indexador",
  "indexerSearch.detail.notAvailable": "No informado",
  "indexerSearch.detail.leechers": "Leechers",
  "indexerSearch.detail.volumeFactors": "Factor de descarga / subida",
  "indexerSearch.detail.minimumSeedRatio": "Ratio mínimo de siembra",
  "indexerSearch.detail.minimumSeedTime": "Tiempo mínimo de siembra",
  "indexerSearch.age.hours": "{{count}} h",
  "indexerSearch.age.days": "{{count}} d",
  "indexerSearch.age.months": "{{count}} me",
  "indexerSearch.age.years": "{{count}} a",
  "indexerSearch.footer.selected": "{{count}} seleccionados",
  "indexerSearch.footer.grabSelected": "Capturar seleccionados",
  "indexerSearch.footer.downloadSelected": "Descargar {{count}}",
  "indexerSearch.empty.prompt":
    "Escribe una consulta y busca en tus indexadores.",
  "indexerSearch.empty.searching": "Buscando en los indexadores…",
  "indexerSearch.empty.noResults": "Ningún lanzamiento coincide.",
  "grabDialog.title.one": "Capturar lanzamiento",
  "grabDialog.title.many": "Capturar {{count}} lanzamientos",
  "grabDialog.summary.mix": "MIX",
  "grabDialog.summary.mixed": "{{count}} lanzamientos seleccionados",
  "grabDialog.assign.label": "Asignar a un título",
  "grabDialog.assign.placeholder": "Busca títulos de tu biblioteca…",
  "grabDialog.assign.count": "{{shown}} de {{total}} títulos",
  "grabDialog.assign.loading": "Buscando títulos…",
  "grabDialog.assign.empty": "Ningún título de la biblioteca coincide.",
  "grabDialog.gap.missing": "faltan {{count}}",
  "grabDialog.gap.complete": "Completo",
  "grabDialog.gap.wanted": "Deseado",
  "grabDialog.season": "Temporada",
  "grabDialog.episode": "Episodio",
  "grabDialog.episodic.help":
    "Deja ambos campos vacíos y Scryer leerá la temporada y el episodio del nombre del lanzamiento.",
  "grabDialog.episodic.incomplete":
    "Indica temporada y episodio a la vez, o deja ambos vacíos.",
  "grabDialog.assign.suggested": "Títulos sugeridos",
  "grabDialog.routing.loading": "Resolviendo los clientes de descarga…",
  "grabDialog.routing.single": "1 lanzamiento",
  "grabDialog.routing.group": "{{count}} lanzamientos",
  "grabDialog.category": "Categoría",
  "grabDialog.category.default": "Predeterminada del cliente",
  "grabDialog.footer.partial": "{{count}} enviados",
  "grabDialog.cta.grab": "Capturar",
  "grabDialog.client": "Cliente de descarga",
  "grabDialog.client.placeholder": "Elige un cliente de descarga",
  "grabDialog.client.none": "No hay ningún cliente de descarga habilitado.",
  "grabDialog.option.replace":
    "Reemplazar el archivo existente por este lanzamiento",
  "grabDialog.option.acknowledge":
    "Entiendo que este lanzamiento fue rechazado por {{codes}}",
  "grabDialog.conflict": "{{name}} ya tiene una descarga en curso.",
  "grabDialog.status.unlinked": "{{name}} enviado a {{client}}",
  "grabDialog.status.failed": "{{name}}: {{reason}}",
  "grabDialog.error.expired":
    "Ese lanzamiento ya no está en una búsqueda activa. Vuelve a ejecutar la búsqueda.",
  "grabDialog.error.additionalScope":
    "{{name}} abarca más de un episodio, así que no se puede poner en cola como archivo adicional. Solo es posible con una película o un único episodio.",

  // ── Reglas de solicitudes ───────────────────────────────────────────
  "settings.requestRules": "Reglas de solicitudes",
  "settings.noRequestRulesFound": "Aún no hay reglas de solicitudes.",
  "settings.requestRulesDefault":
    "Sin ninguna regla activada, las solicitudes de miembros con Aprobar automáticamente se aprueban y todas las demás esperan revisión.",
  "settings.requestRuleEnabledUpdated": "{{name}} actualizado.",
  "settings.requestRuleRequesterFieldsHint":
    "Esta regla lee campos del solicitante y necesita Gestionar permisos para guardarse.",
  "settings.requestRuleLibraries": "Bibliotecas",
  "settings.requestRuleLibrariesAll": "Todas las bibliotecas",
  "settings.requestRuleLibrariesHelp":
    "Deje todas las casillas sin marcar para aplicar esta regla a las solicitudes de todas las bibliotecas.",
  "settings.requestRuleCopy": "Copiar regla",
  "settings.requestRuleCreate": "Crear regla",
  "settings.requestRuleUpdate": "Actualizar regla",
  "settings.requestRuleCreateNew": "Nueva regla de solicitudes",
  "settings.requestRuleCreated":
    "Regla de solicitudes creada. Queda desactivada hasta que la habilite.",
  "settings.requestRuleUpdated": "Regla de solicitudes actualizada.",
  "settings.requestRuleDeleted": "Regla de solicitudes {{name}} eliminada.",
  "settings.requestRuleDeleting":
    "¿Eliminar la regla de solicitudes {{name}}? Las decisiones registradas se conservan.",
  "settings.requestRuleValidationRequired":
    "Una regla de solicitudes necesita un nombre y un comparador.",
  "settings.requestRuleConfirmDiscardTitle":
    "¿Descartar los cambios sin guardar?",
  "settings.requestRuleConfirmDiscardDescription":
    "El comparador del editor no se ha guardado. Continuar lo reemplaza.",
  "settings.requestPreviewTitle": "Probar esta regla con una solicitud",
  "settings.requestPreviewSubtitle":
    "Ejecuta un comparador sobre una solicitud que usted describa. No se envía nada ni se registra nada.",
  "settings.requestPreviewRuleSelect": "Regla",
  "settings.requestPreviewRuleSelectPlaceholder": "Elija una regla",
  "settings.requestPreviewUser": "Solicitante",
  "settings.requestPreviewUserPlaceholder": "Elija una cuenta",
  "settings.requestPreviewLibrary": "Biblioteca",
  "settings.requestPreviewLibraryPlaceholder": "Elija una biblioteca",
  "settings.requestPreviewProfile": "Perfil de calidad",
  "settings.requestPreviewProfilePlaceholder": "Elija un perfil",
  "settings.requestPreviewMonitor": "Seguimiento",
  "settings.requestPreviewLease": "Conservar durante",
  "settings.requestPreviewLeaseDays": "Días",
  "settings.requestPreviewMedia": "Medio",
  "settings.requestPreviewMediaPlaceholder": "Buscar un título",
  "settings.requestPreviewMediaSelected": "Usando {{title}}.",
  "settings.requestPreviewRun": "Ejecutar vista previa",
  "settings.requestPreviewRunning": "Ejecutando…",
  "settings.requestPreviewMetadataPartial": "Metadatos incompletos",
  "settings.requestPreviewShowInput":
    "Mostrar la entrada que vio el comparador",
  "settings.requestPreviewHideInput": "Ocultar la entrada",
  "settings.requestPreviewInputUnavailable":
    "No se pudo releer el documento de entrada.",
  "settings.requestPreviewUndefinedTags":
    "Defínelas en Ajustes › Etiquetas antes de poder aplicarlas.",
  "settings.requestDecisionsTitle": "Decisiones recientes",
  "settings.requestNavRules": "Reglas",
  "settings.requestNavTry": "Probar una solicitud",
  "settings.requestNavDecisions": "Decisiones",
  "settings.requestDecisionsOutcomeFilter": "Resultado",
  "settings.requestDecisionsOutcomeAll": "Cualquier resultado",
  "settings.requestDecisionsColTime": "Evaluada",
  "settings.requestDecisionsColOutcome": "Resultado",
  "settings.requestDecisionsColVotes": "Votos",
  "settings.requestDecisionsColReasons": "Motivos",
  "settings.requestDecisionsEmpty": "Aún no se ha registrado ninguna decisión.",
  "settings.requestDecisionsPolicySaid": "Las reglas dijeron {{outcome}}.",
  "settings.requestDecisionNoVotes": "Ninguna regla votó.",
  "settings.requestDecisionOtherRules": "Otras reglas evaluadas: {{count}}",
  "settings.requestDecisionHeld": "retenida",
  "settings.requestTemplateGallery": "Reglas iniciales",
  "settings.requestTemplateGalleryTagNote":
    "Una plantilla que emite una etiqueta necesita esa etiqueta definida en Ajustes › Etiquetas; las no definidas se descartan al decidir una solicitud.",
  "settings.requestTemplateApply": "Cargar en el editor",
  "settings.requestTemplatePersonTargetedBadge": "Nombra a personas",
  "settings.requestTemplateNamedRequestersTitle":
    "Solicitantes concretos, contenido apto para la familia",
  "settings.requestTemplateNamedRequestersDescription":
    "Aprueba las solicitudes de tres personas concretas cuando la calificación es apta para la familia, y etiqueta la más familiar de ellas. Los nombres son marcadores: usa el selector de cuentas para sustituirlos antes de guardar.",
  "settings.requestTemplateShortLeaseTitle":
    "Concesiones cortas de una persona",
  "settings.requestTemplateShortLeaseDescription":
    "Aprueba las solicitudes de una persona concreta cuando pide conservar el contenido dos semanas o menos. Una solicitud para conservarlo para siempre no lleva número de días, así que aquí no se aprueba.",
  "settings.requestTemplateLowResolutionTitle":
    "Solicitudes de baja resolución",
  "settings.requestTemplateLowResolutionDescription":
    "Aprueba las solicitudes de una persona concreta cuando el perfil de calidad que eligió llega como máximo a 720p.",
  "settings.requestTemplateDenyAdultTitle": "Denegar contenido para adultos",
  "settings.requestTemplateDenyAdultDescription":
    "Deniega cualquier solicitud de contenido que los metadatos marcan como para adultos, y registra el motivo. No nombra a nadie, así que se aplica a todos los solicitantes.",
  "settings.requestTemplateMonthlyQuotaTitle": "Cuota mensual de aprobaciones",
  "settings.requestTemplateMonthlyQuotaDescription":
    "Envía una solicitud a revisión cuando al solicitante ya se le han aprobado cinco en los últimos treinta días. Nunca deniega; pide que una persona lo mire.",
  "settings.requestTemplateHoldApprovalListsTitle":
    "Retener solicitudes de listas de miembros con la política Requiere aprobación",
  "settings.requestTemplateHoldApprovalListsDescription":
    "Envía una solicitud de lista a revisión cuando el propietario de la lista tiene la política de listas Requiere aprobación. Las solicitudes manuales no se tocan.",
  "settings.requestTemplateDenyPersonalListAbove1080pTitle":
    "Denegar solicitudes de listas personales por encima de 1080p",
  "settings.requestTemplateDenyPersonalListAbove1080pDescription":
    "Deniega una solicitud de la lista personal de un miembro cuando su perfil de calidad supera 1080p. Las listas públicas y las solicitudes manuales no se tocan.",
  "settings.refReqTitle": "Referencia de la entrada de solicitudes",
  "settings.refReqIntro":
    "Una regla de solicitud lee un documento que describe la solicitud, la persona que la hizo, la biblioteca a la que va dirigida y lo que Scryer sabe del contenido. Los datos son valores simples. Un dato que Scryer no pudo observar simplemente falta, y una regla que lee un dato que falta retiene la solicitud para una persona en lugar de adivinar; nunca tienes que escribir tú esa protección.",
  "settings.refReqOutputTitle": "Qué define una regla de solicitud",
  "settings.refReqOutputIntro":
    "Una regla tiene que definir un voto, un valor que modifique la aprobación o add_tags; una que no defina ninguno de ellos se rechaza al guardarla. Las cabeceras con valor reciben literales simples con :=.",
  "settings.refReqOutputApprove":
    "approve: la solicitud se puede conceder sin que la vea una persona.",
  "settings.refReqOutputDeny":
    "deny: la solicitud se rechaza. Entre reglas, una denegación se impone a cualquier otro voto; dentro de una regla, manual se impone a deny.",
  "settings.refReqOutputManual":
    "manual: la solicitud pasa a una persona salvo que otra regla la deniegue. Una regla que falla o queda retenida cuenta como manual.",
  "settings.refReqOutputTags":
    'add_tags := ["…"]: etiquetas para el título, aplicadas solo al aprobar.',
  "settings.refReqOutputSetQualityProfile":
    'set_quality_profile := "Profile name": aprueba con este perfil de calidad en lugar del solicitado.',
  "settings.refReqOutputSetLeaseDays":
    "set_lease_days := 30: aprueba con esta concesión. 0 conserva el título para siempre; si no, de 1 a 3650 días.",
  "settings.refReqOutputSetMonitor":
    'set_monitor := "FUTURE_EPISODES": aprueba con esta monitorización: MONITORED o UNMONITORED para películas; FUTURE_EPISODES, MISSING_AND_FUTURE_EPISODES, ALL_EPISODES, PILOT, ALL_SEASON_PILOTS o NONE para series y anime.',
  "settings.refReqOutputSetMonitorSeasons":
    "set_monitor_seasons := [1]: aprueba monitorizando solo estas temporadas, para series y anime. Sustituye la monitorización solicitada y no se puede combinar con set_monitor.",
  "settings.refReqOutputSetAudioLanguages":
    'set_required_audio_languages := ["eng"] y set_preferred_audio_languages := ["jpn", "eng"]: sustituyen las listas de idiomas de audio solicitadas.',
  "settings.refReqOutputNotify": 'notify := "…": envía esta notificación.',
  "settings.refReqOutputShapingOutcome":
    "Una solicitud aprobada automáticamente recibe estos valores. Una solicitud retenida para revisión se los muestra al aprobador como sugerencias, y una denegada solo los lista en su traza. Cuando dos reglas definen valores distintos para lo mismo, la solicitud queda retenida para revisión.",
  "settings.refReqOutputNoSchedule":
    "Las reglas de solicitud no tienen programación: se ejecutan en cada solicitud y en la comprobación previa del solicitante.",
  "settings.refReqOutputReasons":
    'reasons contains "…": códigos estables que se muestran al solicitante.',
  "settings.refReqOutputNoPackage":
    "No escribas ninguna línea package ni import. Scryer genera ambas y las vuelve a quitar cuando pasa el comparador a este editor.",
  "search.keepFor": "Conservar durante",
  "search.keepForForever": "Para siempre",
  "search.keepForDays": "{{count}} días",
  "search.keepForCustom": "Un número de días…",
  "search.keepForCustomLabel": "Días de conservación",
  "search.keepForHelp":
    "Cuánto tiempo Scryer conserva este medio para usted. Cuando se agote, una regla de ciclo de vida puede eliminarlo; conservarlo para siempre nunca caduca.",
  "requests.preflightAutoApprove": "Se aprobará automáticamente",
  "requests.preflightManualReview": "Necesita aprobación",
  "requests.preflightDeny": "Se denegaría: {{reasons}}",
  "requests.preflightTags": "Se etiquetará con {{tags}}.",
  "requests.shapingTitle": "Una aprobación cambiaría a",
  "requests.shapingSetBy": "definido por {{rule}}",
  "requests.shapingConflict":
    "{{head}}: las reglas definen valores distintos, así que decide una persona",
  "requests.shapingSuggested": "Sugerido por la regla {{rule}}",
  "requests.shapingLeaseDays": "{{count}} días",
  "requests.shapingSeasons": "Temporadas {{seasons}}",
  "requests.fallbackShapingConflict":
    "Las reglas definen valores distintos para lo mismo, así que decide una persona.",
  "requests.fallbackShapingInvalid":
    "Las reglas aprobarían, pero un valor que definen no se puede aplicar a esta solicitud, así que decide una persona.",
  "requests.fallbackReportConflict":
    "Las reglas de informes no coinciden sobre este informe, así que decide una persona.",
  "settings.refReqSectionReport":
    "— El informe de archivo defectuoso que decide una regla de informes; absent para una solicitud de contenido",
  "settings.refReqReportReason":
    "corrupted, wrong_content, wrong_language, audio_out_of_sync, poor_quality u other",
  "settings.refReqReportRemediation":
    "Lo que pidió quien informó: mark_bad o recycle_and_search",
  "settings.refReqReportProvenance":
    "grabbed cuando el archivo procede de una captura conocida; si no, unknown",
  "settings.refReqReportHasDetails": "Si quien informó describió el problema",
  "settings.refReqReportTitleId": "El título del archivo notificado",
  "settings.refReqReportMediaFileId":
    "El archivo notificado; las rutas no se exponen",
  "settings.refReqReportAffectedEpisodeIds":
    "Episodios que contiene el archivo notificado",
  "settings.refReqReportAffectedSeriesMovieLinkIds":
    "Vínculos serie-película a los que sirve el archivo notificado",
  "settings.refReqSectionReportFacts":
    "— Lo que Scryer sabe de quien informó y del contenido",
  "settings.refReqSectionReportObservations":
    "— Si se conoce cada dato del informe",
  "settings.refReqReportFactsReporterRequestedMedia":
    "True cuando una solicitud aprobada de quien informó creó el título y abarcaba el contenido notificado",
  "settings.refReqReportFactsReporterRequestedMediaValue":
    "El valor del dato cuando se conoce",
  "settings.requestPreviewReportReview":
    "Enviar este informe de ejemplo lo dejaría pendiente de revisión.",
  "settings.requestPreviewReportReject":
    "Enviar este informe de ejemplo lo rechazaría.",
  "settings.requestPreviewReportMarkBad":
    "Enviar este informe de ejemplo marcaría el archivo como defectuoso. Una eliminación y búsqueda solicitadas seguirían esperando a un operador.",
  "requests.preflightReason": "Motivo: {{reason}}.",
  "requests.preflightMetadataPartial":
    "Scryer no pudo leer todo sobre este título, así que decidirá una persona.",
  "requests.leaseForever": "Se conserva para siempre",
  "requests.leaseRequested": "Se pidieron {{count}} días",
  "requests.leaseDormant": "{{count}} días desde la primera importación",
  "requests.leaseActive": "Se conserva hasta el {{date}}",
  "requests.leaseExpired": "Concesión vencida",
  "requests.leaseReleased": "Concesión liberada",
  "requests.decisionTitle": "Cómo se decidió",
  "requests.decisionPolicySaid":
    "Las reglas dijeron {{outcome}}; otra cosa decidió la solicitud.",
  "requests.decisionVotes": "Votos de las reglas",
  "requests.decisionNothingToShow":
    "Ninguna regla tuvo nada que decir sobre esta solicitud.",
  "requests.decisionOutcomeAutoApprove": "Aprobada por regla",
  "requests.decisionOutcomeManualReview": "Enviada a revisión",
  "requests.decisionOutcomeDeny": "Denegada por regla",
  "requests.denyReason": "Denegada porque: {{reasons}}",
  "requests.policyTagsLabel": "Se etiquetaría",
  "requests.voteApprove": "aprobar",
  "requests.voteDeny": "denegar",
  "requests.voteManual": "revisar",
  "requests.voteAbstain": "sin opinión",
  "requests.voteNone": "sin voto",
  "requests.voteFailed": "no se pudo ejecutar",
  "requests.fallbackRuleManual":
    "Una regla pidió que una persona revisara esto.",
  "requests.fallbackHeld":
    "Una regla no pudo decidir porque algo que lee era desconocido.",
  "requests.fallbackError":
    "Una regla no se pudo ejecutar, así que la solicitud pasó a una persona.",
  "requests.fallbackErrorRules":
    "{{rules}} no se pudieron ejecutar, así que la solicitud pasó a una persona.",
  "requests.fallbackNoRuleMatched":
    "Ninguna regla coincidió con esta solicitud.",
  "requests.fallbackLibraryPermission":
    "Aprobada por el permiso Aprobar solicitudes automáticamente del solicitante.",
  "requests.approvedLease": "Conservar durante",
  "requests.approvedLeaseKeepForever": "Para siempre, como se pidió",
  "requests.approvedLeaseKeepRequested": "{{count}} días, como se pidió",
  "requests.approvedAudioLanguages": "Idiomas de audio",
  "requests.approvedTags": "Etiquetas",
  "requests.approvedTagsHelp":
    "Se aplican al título cuando apruebas. Vienen rellenadas con lo que emitieron las reglas; añade o quita cualquier etiqueta que un administrador haya definido en Ajustes > Etiquetas.",
  "requests.approvedTagsNone": "No se aplicará ninguna etiqueta.",
  "requests.claimsShow": "Retención",
  "requests.claimsHide": "Ocultar retención",
  "requests.claimsEmpty": "Nada retiene este título.",
  "requests.claimExpiresAt": "Retenido hasta el {{date}}",
  "requests.claimDurationDays": "{{count}} días, desde la primera importación",
  "requests.claimReleasedReason": "Liberada: {{reason}}",
  "requests.claimStateDormant": "Esperando la importación",
  "requests.claimStateActive": "Reteniendo",
  "requests.claimStateExpired": "Vencida",
  "requests.claimStateReleased": "Liberada",
  "requests.claimStateConverted": "Sustituida",
  "requests.claimExtend": "Ampliar",
  "requests.claimExtendTitle": "Ampliar esta retención",
  "requests.claimExtendUntil": "Retener hasta",
  "requests.claimMakePermanent": "Conservar permanentemente",
  "requests.claimRelease": "Liberar",
  "requests.claimReleaseTitle": "Liberar esta retención",
  "requests.claimReleaseReason": "Motivo",
  "requests.claimReleaseReasonPlaceholder": "Por qué se levanta esta retención",
  "requests.claimReleaseReasonHelp":
    "El motivo es obligatorio; se registra junto a la retención.",
  "status.requestApprovedClaimFailed":
    "{{name}} aprobado, pero nada lo retiene: {{error}}",
  "status.claimExtended": "Retención ampliada.",
  "status.claimMadePermanent": "El título queda retenido permanentemente.",
  "status.claimReleased": "Retención liberada.",
  "settings.refReqSectionInput": "— La solicitud que se decide",
  "settings.refReqInputSchemaVersion":
    "Versión de la forma de este documento; solo cambia cuando se añaden campos",
  "settings.refReqInputEvaluationTime":
    "Marca de tiempo RFC3339 en que se evaluó la solicitud",
  "settings.refReqSectionNow":
    "— El reloj en el momento de la evaluación, para reglas que dependen de cuándo llega una solicitud",
  "settings.refReqNowWeekday":
    "Día de la semana en UTC, en minúsculas y en inglés (monday … sunday)",
  "settings.refReqNowHourUtc": "Hora del día en UTC, de 0 a 23",
  "settings.refReqSectionRequester":
    "— La persona que hizo la solicitud. Un comparador que lea cualquiera de estos campos necesita autoridad para gestionar permisos para guardarse",
  "settings.refReqRequesterUserId": "Identificador de la cuenta solicitante",
  "settings.refReqRequesterUsername":
    "Nombre de usuario de la cuenta solicitante",
  "settings.refReqRequesterAccountKind":
    "Cómo se creó la cuenta: local, o external_auto_provisioned para una cuenta creada en el primer inicio de sesión a través de un proveedor de identidad",
  "settings.refReqRequesterAppPermissions":
    "Permisos de toda la aplicación que tiene la cuenta",
  "settings.refReqRequesterLibraryPermissions":
    "Permisos que tiene la cuenta en la biblioteca desde la que se solicita",
  "settings.refReqRequesterLinkedProviders":
    "Proveedores de servidor multimedia y de identidad que la cuenta ha vinculado",
  "settings.refReqRequesterCreatedAt":
    "Cuándo se creó la cuenta; absent para una cuenta creada antes de que Scryer lo registrara",
  "settings.refReqRequesterLastLoginAt":
    "Cuándo inició sesión la cuenta por última vez; absent cuando Scryer no tiene registro de ningún inicio de sesión",
  "settings.refReqRequesterAccountAgeDays":
    "Días completos desde que se creó la cuenta; absent cuando la hora de creación lo está",
  "settings.refReqSectionLibrary":
    "— La biblioteca a la que va dirigida la solicitud",
  "settings.refReqLibraryId": "Identificador de la biblioteca",
  "settings.refReqLibraryName": "Nombre de la biblioteca",
  "settings.refReqLibraryFacet":
    "Tipo de contenido que contiene la biblioteca (movie, series o anime)",
  "settings.refReqLibraryIsDefault":
    "True cuando es la biblioteca predeterminada de su tipo",
  "settings.refReqSectionRequest": "— Lo que se pidió",
  "settings.refReqRequestOrigin":
    "De dónde vino la solicitud: manual, public_list o personal_list",
  "settings.refReqRequestTitle":
    "Título tal como figuraba en el momento de la solicitud",
  "settings.refReqRequestYear":
    "Año de estreno, cuando el proveedor lo conocía",
  "settings.refReqRequestExternalIds":
    "Identificadores del proveedor; consulta input.request.external_ids más abajo",
  "settings.refReqRequestQualityProfileId":
    "Identificador del perfil de calidad que eligió el solicitante",
  "settings.refReqRequestQualityProfileName": "Nombre de ese perfil",
  "settings.refReqRequestMonitorType":
    "Monitorización que pidió el solicitante, en minúsculas y sin espacios, guiones ni guiones bajos (por ejemplo allepisodes)",
  "settings.refReqRequestMonitorSelectionSeasonCount":
    "Cuántas temporadas indicó una selección de monitorización avanzada",
  "settings.refReqRequestMonitorSelectionSeasons":
    "Números de temporada que indicó una selección de monitorización avanzada, de menor a mayor; null cuando no hay selección",
  "settings.refReqRequestLeaseForever":
    "True cuando el solicitante pidió conservar el contenido para siempre",
  "settings.refReqRequestLeaseDays":
    "Cuántos días pidió conservarlo el solicitante; null cuando pidió para siempre",
  "settings.refReqRequestRequiredAudioLanguages":
    "Idiomas de audio que según el solicitante debe tener el título. null lo deja en manos de la biblioteca; una lista vacía no pide ningún requisito",
  "settings.refReqRequestPreferredAudioLanguages":
    "Idiomas de audio que prefiere el solicitante, por orden. null lo deja en manos de la biblioteca",
  "settings.refReqRequestList":
    "La lista que envió la solicitud; consulta input.request.list más abajo. Absent para una solicitud manual",
  "settings.refReqSectionExternalIds":
    "— Identificadores del proveedor en input.request.external_ids",
  "settings.refReqSectionRequestList":
    "— La lista detrás de una solicitud de lista, en input.request.list. Absent para una solicitud manual y cuando no se pudo leer la lista",
  "settings.refReqRequestListSubscriptionId": "Identificador de la lista",
  "settings.refReqRequestListName":
    "Nombre de la lista; absent para una lista personal, que nunca tiene nombre",
  "settings.refReqRequestListScope": "public o personal",
  "settings.refReqRequestListMode":
    "Qué hace la lista con sus elementos: add, hold, request o discover",
  "settings.refReqRequestListProvider": "El proveedor de la lista",
  "settings.refReqRequestListOwnerIsRequester":
    "True cuando el propietario de la lista es el solicitante",
  "settings.refReqRequestListOwnerListPolicy":
    "La política de listas del propietario: auto, approval o none; approval cuando no hay ninguna guardada",
  "settings.refReqRequestListRank":
    "La posición del elemento en la lista; absent cuando la lista no lo clasifica",
  "settings.refReqRequestListIsWatchlist":
    "True cuando la lista es la propia lista para ver más tarde del propietario en una cuenta vinculada",
  "settings.refReqRequestListSourceType":
    "El tipo de lista en el proveedor, en minúsculas (por ejemplo watchlist, plantowatch o list)",
  "settings.refReqExternalIdsTmdb":
    "Identificador de TMDB, cuando el proveedor tenía uno",
  "settings.refReqExternalIdsImdb":
    "Identificador de IMDb, cuando el proveedor tenía uno",
  "settings.refReqExternalIdsTvdb":
    "Identificador de TVDB, cuando el proveedor tenía uno",
  "settings.refReqSectionFacts":
    "— Lo que Scryer sabe del contenido y del historial de este solicitante. Un dato que Scryer no pudo observar falta, y leer un dato que falta retiene la solicitud para una persona",
  "settings.refReqFactsAgeRating": "Edad mínima que implica la calificación",
  "settings.refReqFactsCertifications":
    "Todas las calificaciones que llevan los metadatos; consulta input.facts.certifications[] más abajo",
  "settings.refReqFactsCertificationLabel":
    "Etiqueta de calificación de EE. UU. (por ejemplo G, PG, PG-13, R)",
  "settings.refReqFactsCertificationRank":
    "Esa etiqueta como número, de menor a mayor, para que las reglas puedan comparar en lugar de enumerar etiquetas",
  "settings.refReqFactsCommonsenseRecommended":
    "Si Common Sense Media recomienda el título para su franja de edad",
  "settings.refReqFactsGenres": "Nombres de géneros del título",
  "settings.refReqFactsCanonicalTagKeys":
    "Claves de etiqueta canónicas de Scryer para el título",
  "settings.refReqFactsThemes": "Nombres de temas del título",
  "settings.refReqFactsIsAdult":
    "Si los metadatos marcan el título como para adultos",
  "settings.refReqFactsRating": "Valoración combinada de los metadatos",
  "settings.refReqFactsRatingsBySource":
    "Las mismas valoraciones indexadas por el origen que las dio",
  "settings.refReqFactsTmdbVoteAverage": "Voto medio de TMDB",
  "settings.refReqFactsTmdbVoteCount": "De cuántos votos se compone esa media",
  "settings.refReqFactsPopularity": "Puntuación de popularidad del proveedor",
  "settings.refReqFactsRuntimeMinutes": "Duración en minutos",
  "settings.refReqFactsOriginalLanguage": "Código del idioma original",
  "settings.refReqFactsCountry": "País de origen",
  "settings.refReqFactsNetwork": "Cadena que lo emitió",
  "settings.refReqFactsStudio": "Estudio que lo hizo",
  "settings.refReqFactsContentStatus":
    "Estado del contenido según el proveedor (por ejemplo Continuing, Ended)",
  "settings.refReqFactsReleaseDate": "Fecha de estreno, para películas",
  "settings.refReqFactsFirstAired": "Fecha de primera emisión, para series",
  "settings.refReqFactsReleaseAgeDays":
    "Hace cuántos días se estrenó o se emitió por primera vez",
  "settings.refReqFactsAwardCount": "Cuántos premios registran los metadatos",
  "settings.refReqFactsQualityProfileTiers":
    "Nombres de niveles del perfil de calidad que eligió el solicitante",
  "settings.refReqFactsQualityProfileMaxResolution":
    "Resolución vertical máxima que permite ese perfil, en píxeles",
  "settings.refReqFactsQualityProfileAllowsUpgrades":
    "Si ese perfil sigue mejorando después de una primera captura",
  "settings.refReqFactsExistsInLibraryIds":
    "Bibliotecas que ya contienen este título",
  "settings.refReqFactsPreviousRequestCount":
    "Cuántas veces ha pedido alguien este título antes",
  "settings.refReqFactsPreviouslyDenied":
    "Si se denegó alguna de esas solicitudes anteriores",
  "settings.refReqFactsPreviouslyApproved":
    "Si se aprobó alguna de esas solicitudes anteriores",
  "settings.refReqFactsPendingRequestCount":
    "Cuántas solicitudes de este solicitante siguen esperando",
  "settings.refReqFactsApprovedLast30d":
    "Cuántas solicitudes de este solicitante se aprobaron en los últimos treinta días",
  "settings.refReqFactsDeniedLast30d":
    "Cuántas se denegaron en los últimos treinta días",
  "settings.refReqFactsTotalApproved":
    "Cuántas solicitudes de este solicitante se han aprobado en total",
  "settings.refReqFactsActiveLeaseCount":
    "Sobre cuántos títulos tiene actualmente una concesión este solicitante",
  "settings.refReqFactsDaysSinceLastRequest":
    "Días desde que este solicitante pidió algo por última vez",
  "settings.refReqFactsLibraryTitleCount":
    "Cuántos títulos contiene la biblioteca de destino",
  "settings.refReqFactsSeasonCount":
    "Cuántas temporadas tiene la serie, para series",
  "settings.refReqFactsEpisodeCount":
    "Cuántos episodios normales tiene la serie, para series",
  "settings.refReqFactsAiredEpisodeCount":
    "Cuántos de esos episodios se han emitido hasta el día de evaluación",
  "settings.refReqFactsUnairedEpisodeCount":
    "Cuántos de esos episodios aún no se han emitido",
  "settings.refReqFactsNextEpisodeAirDate":
    "Cuándo se emite el siguiente episodio",
  "settings.refReqFactsTheatricalReleaseDate":
    "Fecha de estreno en cines, para películas",
  "settings.refReqFactsDigitalReleaseDate":
    "Fecha de lanzamiento digital, para películas",
  "settings.refReqFactsPhysicalReleaseDate":
    "Fecha de lanzamiento físico (en disco), para películas",
  "settings.refReqFactsHomeReleaseAvailable":
    "Si la película ya está disponible en digital o en disco",
  "settings.refReqFactsDaysUntilRelease":
    "Días hasta el primer estreno de la película",
  "settings.refReqFactsOtherRequesterCount":
    "Cuántos otros miembros han pedido este título",
  "settings.refReqFactsPendingByOtherRequester":
    "Si hay esperando una solicitud de otro miembro para este título",
  "settings.refReqFactsOnRequesterWatchlist":
    "Si el título está en la propia lista de seguimiento del solicitante",
  "settings.refReqFactsRequesterWatchlistDays":
    "Cuánto tiempo lleva el título en la lista de seguimiento del solicitante",
  "settings.refReqFactsListExcluded":
    "Si una exclusión de lista cubre este título",
  "settings.refReqFactsRequesterTitlesInLibraryCount":
    "Cuántos títulos han añadido a la biblioteca de destino las solicitudes de este solicitante",
  "settings.refReqFactsStorageRootId":
    "La carpeta raíz en la que se guardaría el título",
  "settings.refReqFactsStorageAvailableBytes":
    "Espacio libre en esa raíz, en bytes",
  "settings.refReqFactsStorageTotalBytes":
    "Tamaño total del sistema de archivos de esa raíz, en bytes",
  "settings.refReqFactsStorageAvailablePercent":
    "Espacio libre en esa raíz, en porcentaje",
  "settings.refReqSectionCertifications":
    "— Una entrada por calificación en input.facts.certifications",
  "settings.refReqCertCountry": "País en el que se emitió la calificación",
  "settings.refReqCertValue": "La propia calificación (por ejemplo PG-13)",
  "settings.refReqCertSource": "De dónde procede la calificación",
  "settings.refReqSectionObservations":
    "— Los mismos datos como envoltorios completos, para reglas que necesitan distinguir absent de unknown o leer el motivo. Leer un dato aquí lo excluye de la retención automática: asumes la responsabilidad de la respuesta de tres valores.",
  "settings.refReqObsStatus":
    "known, absent o unknown. absent significa que el origen respondió y no hay valor; unknown significa que Scryer no pudo averiguarlo. Compruébalo antes de leer value: un dato unknown nunca se convierte en false, 0 ni una cadena vacía.",
  "settings.refReqObsObservedAt":
    "Cuándo se observó el valor, si el origen registró una hora",
  "settings.refReqObsReason":
    "Código de máquina estable que explica por qué el dato es unknown, o por qué un dato absent no tiene valor",
  "settings.refReqSectionObsCertifications":
    "— Una entrada por calificación en input.observations.certifications.value",
  "settings.refReqFactsAgeRatingValue":
    "Edad mínima que implica la calificación; absent con el motivo no_age_rating cuando los metadatos no dan ninguna",
  "settings.refReqFactsCertificationsValue":
    "Una entrada por calificación; consulta input.observations.certifications.value[] más abajo",
  "settings.refReqFactsCertificationLabelValue":
    "La etiqueta de calificación de EE. UU.; absent cuando los metadatos no llevan ninguna calificación de EE. UU.",
  "settings.refReqFactsCertificationRankValue":
    "Esa etiqueta como número, de menor a mayor; absent cuando Scryer no clasifica la etiqueta",
  "settings.refReqFactsCommonsenseRecommendedValue":
    "True cuando Common Sense Media recomienda el título para su franja de edad",
  "settings.refReqFactsGenresValue":
    "Nombres de géneros, sin duplicados; una lista vacía cuando los metadatos no nombran ninguno",
  "settings.refReqFactsCanonicalTagKeysValue":
    "Claves de etiqueta canónicas, sin duplicados",
  "settings.refReqFactsThemesValue": "Nombres de temas, sin duplicados",
  "settings.refReqFactsIsAdultValue":
    "True cuando los metadatos marcan el título como para adultos",
  "settings.refReqFactsRatingValue": "La valoración combinada como número",
  "settings.refReqFactsRatingsBySourceValue":
    "Un objeto indexado por nombre de origen, cada valor es la valoración de ese origen",
  "settings.refReqFactsTmdbVoteAverageValue": "Voto medio de TMDB como número",
  "settings.refReqFactsTmdbVoteCountValue":
    "De cuántos votos se compone esa media",
  "settings.refReqFactsPopularityValue":
    "La puntuación de popularidad como número",
  "settings.refReqFactsRuntimeMinutesValue": "Duración en minutos completos",
  "settings.refReqFactsOriginalLanguageValue": "Idioma original como código",
  "settings.refReqFactsCountryValue": "País de origen",
  "settings.refReqFactsNetworkValue": "Nombre de la cadena",
  "settings.refReqFactsStudioValue": "Nombre del estudio",
  "settings.refReqFactsContentStatusValue":
    "La cadena de estado del contenido del proveedor",
  "settings.refReqFactsReleaseDateValue":
    "Fecha de estreno tal como la da el origen, RFC3339 o AAAA-MM-DD",
  "settings.refReqFactsFirstAiredValue":
    "Fecha de primera emisión tal como la da el origen, RFC3339 o AAAA-MM-DD",
  "settings.refReqFactsReleaseAgeDaysValue":
    "Días completos desde el estreno o la primera emisión",
  "settings.refReqFactsAwardCountValue":
    "Número de premios registrados; un cero confirmado cuando no hay ninguno",
  "settings.refReqFactsAwards":
    "Todos los premios que ganó el título; consulta input.facts.awards[] más abajo",
  "settings.refReqFactsAwardsValue":
    "Una entrada por premio ganado; una lista vacía conocida cuando no ganó ninguno. Consulta input.observations.awards.value[] más abajo",
  "settings.refReqSectionAwards":
    "— Una entrada por premio ganado en input.facts.awards",
  "settings.refReqSectionObsAwards":
    "— Una entrada por premio ganado en input.observations.awards.value",
  "settings.refReqAwardName": "Nombre del premio",
  "settings.refReqAwardId": "ID de Wikidata del premio (por ejemplo Q102427)",
  "settings.refReqAwardYear": "Año en que se ganó el premio, cuando se conoce",
  "settings.refReqAwardRecipient":
    "Quién lo ganó: el propio título o la persona que lo ganó por el título",
  "settings.refReqAwardRecipientId": "ID de Wikidata del galardonado",
  "settings.refReqAwardGivenTo":
    "work cuando lo ganó el título, person cuando lo ganó una persona por el título",
  "settings.refReqFactsQualityProfileTiersValue":
    "Nombres de niveles del perfil elegido, en el orden del perfil",
  "settings.refReqFactsQualityProfileMaxResolutionValue":
    "Resolución vertical máxima que permite el perfil, en píxeles",
  "settings.refReqFactsQualityProfileAllowsUpgradesValue":
    "True cuando el perfil sigue mejorando después de una primera captura",
  "settings.refReqFactsExistsInLibraryIdsValue":
    "Identificadores de las bibliotecas que ya contienen el título; una lista vacía cuando ninguna lo contiene",
  "settings.refReqFactsPreviousRequestCountValue":
    "Número de solicitudes anteriores de cualquier solicitante para este título",
  "settings.refReqFactsPreviouslyDeniedValue":
    "True cuando se denegó alguna de esas solicitudes anteriores",
  "settings.refReqFactsPreviouslyApprovedValue":
    "True cuando se aprobó alguna de esas solicitudes anteriores",
  "settings.refReqFactsPendingRequestCountValue":
    "Número de solicitudes de este solicitante que siguen esperando una decisión",
  "settings.refReqFactsApprovedLast30dValue":
    "Número aprobado en los últimos treinta días, medido respecto a la hora de evaluación",
  "settings.refReqFactsDeniedLast30dValue":
    "Número denegado en los últimos treinta días, medido respecto a la hora de evaluación",
  "settings.refReqFactsTotalApprovedValue":
    "Número de solicitudes de este solicitante aprobadas en total",
  "settings.refReqFactsActiveLeaseCountValue":
    "Número de títulos sobre los que este solicitante tiene actualmente una concesión, incluidas las concesiones latentes",
  "settings.refReqFactsDaysSinceLastRequestValue":
    "Días completos desde la solicitud anterior del solicitante; absent con el motivo no_previous_request cuando es la primera",
  "settings.refReqFactsLibraryTitleCountValue":
    "Número de títulos de la biblioteca de destino",
  "settings.refReqFactsSeasonCountValue":
    "Número de temporadas; absent con el motivo not_a_series para una película, unknown con el motivo metadata_unavailable cuando la solicitud no lleva estructura de serie",
  "settings.refReqFactsEpisodeCountValue":
    "Número de episodios normales; absent y unknown como en season_count",
  "settings.refReqFactsAiredEpisodeCountValue":
    "Episodios emitidos cuando se hizo la solicitud, más los programados para el día de evaluación o antes",
  "settings.refReqFactsUnairedEpisodeCountValue":
    "episode_count menos aired_episode_count, nunca por debajo de cero",
  "settings.refReqFactsNextEpisodeAirDateValue":
    "AAAA-MM-DD del primer episodio después del día de evaluación; absent con el motivo no_scheduled_episode cuando no hay ninguno programado",
  "settings.refReqFactsTheatricalReleaseDateValue":
    "AAAA-MM-DD; absent con el motivo no_theatrical_release_date cuando no hay ninguna, con el motivo not_a_movie para una serie; unknown con el motivo not_yet_collected o metadata_unavailable cuando no se obtuvieron las fechas",
  "settings.refReqFactsDigitalReleaseDateValue":
    "AAAA-MM-DD; absent con el motivo no_digital_release_date cuando no hay ninguna; en lo demás, como theatrical_release_date",
  "settings.refReqFactsPhysicalReleaseDateValue":
    "AAAA-MM-DD; absent con el motivo no_physical_release_date cuando no hay ninguna; en lo demás, como theatrical_release_date",
  "settings.refReqFactsHomeReleaseAvailableValue":
    "True cuando una fecha digital o física es el día de evaluación o anterior",
  "settings.refReqFactsDaysUntilReleaseValue":
    "Días completos hasta la fecha conocida más temprana; absent con el motivo already_released una vez estrenada, o no_release_date cuando no se conoce ninguna fecha",
  "settings.refReqFactsOtherRequesterCountValue":
    "Número de otros solicitantes distintos; unknown con el motivo catalog_unavailable cuando Scryer no pudo leer sus solicitudes",
  "settings.refReqFactsPendingByOtherRequesterValue":
    "True cuando la solicitud de otro miembro sigue esperando una decisión; unknown como en other_requester_count",
  "settings.refReqFactsOnRequesterWatchlistValue":
    "True cuando una lista de seguimiento sincronizada que vinculó el solicitante contiene el título; absent con el motivo no_watchlist_linked cuando no vinculó ninguna; unknown con el motivo watchlist_not_synced, watchlist_stale o list_store_unreadable cuando no se puede confiar en las listas",
  "settings.refReqFactsRequesterWatchlistDaysValue":
    "Días completos desde que apareció allí por primera vez; absent con el motivo not_on_a_watchlist cuando no está en ninguna; en lo demás, como on_requester_watchlist",
  "settings.refReqFactsListExcludedValue":
    "True cuando una exclusión para todas las listas, o para la lista detrás de esta solicitud, nombra el título; unknown con el motivo list_exclusions_unavailable cuando no se pudieron leer",
  "settings.refReqFactsRequesterTitlesInLibraryCountValue":
    "Número de títulos de la biblioteca de destino creados a partir de las solicitudes de este solicitante; unknown con el motivo requester_titles_unavailable cuando no se pudieron contar",
  "settings.refReqFactsStorageRootIdValue":
    "Identificador de la raíz predeterminada de la biblioteca, o de su primera raíz; unknown con el motivo storage_root_unavailable cuando la biblioteca no tiene ninguna",
  "settings.refReqFactsStorageAvailableBytesValue":
    "Bytes libres la última vez que Scryer muestreó la raíz, como mucho diez minutos antes; observed_at indica cuándo. Unknown, nunca cero, con el motivo storage_not_sampled, storage_sample_stale o storage_capacity_unavailable",
  "settings.refReqFactsStorageTotalBytesValue":
    "Bytes totales de la misma muestra; unknown como en storage_available_bytes",
  "settings.refReqFactsStorageAvailablePercentValue":
    "Bytes disponibles por 100 divididos entre los bytes totales, de la misma muestra; unknown como en storage_available_bytes",
  // Title tags: the administrator-defined registry in Settings, the per-title
  // picker, the bulk pickers, and the catalog filter.
  "settings.titleTags": "Etiquetas",
  "settings.titleTagsExisting": "Etiquetas definidas",
  "settings.titleTagsHelp":
    "Solo las etiquetas definidas aquí pueden aplicarse a un título. Cambiar el nombre de una reescribe todos los títulos y perfiles de retraso que la llevan; eliminarla la quita de todos los títulos.",
  "settings.titleTagsNone": "Todavía no hay etiquetas definidas.",
  "settings.titleTagsLoadError": "No se pudieron cargar las etiquetas.",
  "settings.titleTagLabelLabel": "Etiqueta",
  "settings.titleTagLabelPlaceholder": "keep",
  "settings.titleTagLabelHelp":
    "Se guarda en minúsculas y sin espacios sobrantes. Hasta 64 caracteres.",
  "settings.titleTagDescriptionLabel": "Descripción",
  "settings.titleTagDescriptionPlaceholder":
    "Para qué sirve esta etiqueta (opcional)",
  "settings.titleTagTitleCount": "Títulos",
  "settings.titleTagCreate": "Definir etiqueta",
  "settings.titleTagCreateNew": "Definir una etiqueta nueva",
  "settings.titleTagEdit": "Editar etiqueta",
  "settings.titleTagSaved": "Etiqueta guardada.",
  "settings.titleTagSaveError": "No se pudo guardar la etiqueta.",
  "settings.titleTagDeleteError": "No se pudo eliminar la etiqueta.",
  "settings.titleTagDeleted": "{{label}} eliminada de {{count}} títulos.",
  "settings.titleTagDeleteConfirmTitle": "Eliminar etiqueta",
  "settings.titleTagDeleteConfirm":
    "{{label}} está en {{count}} títulos. Al eliminarla se quita de todos ellos y de cualquier perfil de retraso que filtre por ella. Las reglas que la nombran dejan de coincidir.",
  "settings.titleTagLabelRequired": "Escribe una etiqueta.",
  "settings.titleTagLabelReserved":
    "Una etiqueta no puede empezar por scryer:, prefijo reservado para los ajustes que escribe el propio Scryer.",
  "settings.titleTagLabelTooLong":
    "Una etiqueta puede tener como máximo 64 caracteres.",
  "settings.titleTagLabelInvalid":
    "Una etiqueta no puede contener caracteres de control.",
  "settings.titleTagRenameSummary":
    "Renombrada a {{label}}. Se reescribieron {{titles}} títulos, {{seriesMovies}} películas de serie y {{delayProfiles}} perfiles de retraso.",
  "settings.titleTagRenameWarning":
    "Las fuentes de las reglas nunca se reescriben, así que {{count}} referencias de reglas siguen nombrando la etiqueta antigua {{label}} y dejarán de coincidir: {{references}}.",
  "settings.titleTagReferenceLifecycleRuleSets":
    "{{count}} conjuntos de reglas de ciclo de vida",
  "settings.titleTagReferenceReleaseRuleSets":
    "{{count}} conjuntos de reglas de lanzamiento",
  "settings.titleTagReferenceManagedTagFilters":
    "{{count}} filtros de etiquetas gestionados",
  "settings.titleTagReferenceRequestRuleSets":
    "{{count}} conjuntos de reglas de solicitud",
  "title.tagsLabel": "Etiquetas",
  "title.tagsNone": "Sin etiquetas",
  "title.tagsAdd": "Añadir una etiqueta…",
  "title.tagsRemove": "Quitar {{label}}",
  "title.tagsEmptyRegistry":
    "Aún no hay etiquetas definidas. Un administrador las define en Ajustes > Etiquetas.",
  "title.bulkAddTags": "Añadir etiquetas",
  "title.bulkAddedQualityProfiles":
    "Perfiles de calidad añadidos",
  "title.bulkQualityProfileSkipped":
    "{{count}} títulos sin cambios: {{reason}}",
  "title.bulkQualityProfileSkippedOther":
    "El cambio no se aplica a ellos.",
  "title.bulkRemoveTags": "Quitar etiquetas",
  "title.catalogFilters.themes": "Temas",
  "title.catalogFilters.selectThemes": "Seleccionar temas...",
  "title.catalogFilters.userTags": "Etiquetas",
  "title.catalogFilters.selectUserTags": "Seleccionar etiquetas...",
  "title.catalogFilters.incompleteFiles": "Faltante o parcial",
  "title.catalogFilters.onDiskFiles": "Completo o requiere atención",
  "title.catalogFilters.presenceMissing": "Faltante",
  "title.catalogFilters.presenceMissingHint": "Nada en el disco.",
  "title.catalogFilters.presencePartial": "Parcial",
  "title.catalogFilters.presencePartialHint":
    "Algunos archivos en el disco y algunos episodios monitorizados ya emitidos sin archivo. Las películas tienen un único archivo, así que nunca son parciales.",
  "title.catalogFilters.presenceComplete": "Completo",
  "title.catalogFilters.presenceCompleteHint":
    "Todo lo monitorizado está en el disco: cada episodio monitorizado emitido tiene archivo, o el archivo de la propia película está presente.",
  "title.catalogFilters.needsAttention": "Requiere atención",
  "title.catalogFilters.needsAttentionHint":
    "Contiene un archivo cuyo escaneo falló o que requiere revisión, así que hay que revisar algo antes de que se pueda usar.",

  // Series-movie tags and the lifecycle tag actions (WP4). The long-form
  // sentences carry the English string where no translation is available yet,
  // the same way the WP3 block above does.
  "settings.titleTagSeriesMovieCount": "Películas de serie",
  "settings.lifecycleActionAddTags": "Añadir etiquetas",
  "settings.lifecycleActionRemoveTags": "Quitar etiquetas",
  "settings.lifecycleTemplateTaggedForRemovalTitle": "Marcado para eliminar",
  "settings.lifecycleTemplateTaggedForRemovalDescription":
    'Precaución: esta plantilla elimina el título y sus archivos. Coincide con todo lo que lleve la etiqueta "remove", tras una semana de gracia, así que etiquetar un título a mano es todo el disparador y quitarle la etiqueta dentro de esa semana cancela la eliminación. Define antes "remove" en Ajustes > Etiquetas.',
  "settings.lifecycleTemplateFlagForReviewTitle": "Marcar para revisión",
  "settings.lifecycleTemplateFlagForReviewDescription":
    "Añade la etiqueta needs-review a todo lo importado hace más de un año, para que una persona decida qué hacer con ello. No se elimina nada.",

  "mediaFile.allInfo": "Información",
  "mediaFile.noAnalysis":
    "Aún no hay ningún análisis nativo registrado para este archivo.",
  "mediaInfo.sectionFile": "Archivo",
  "mediaInfo.sectionVideo": "Vídeo",
  "mediaInfo.sectionAudio": "Pistas de audio",
  "mediaInfo.sectionSubtitles": "Pistas de subtítulos",
  "mediaInfo.sectionCaptions": "Servicios de subtítulos para sordos",
  "mediaInfo.sectionRelease": "Lanzamiento",
  "mediaInfo.sectionChapters": "Capítulos",
  "mediaInfo.sectionAttachments": "Adjuntos",
  "mediaInfo.path": "Ruta",
  "mediaInfo.size": "Tamaño",
  "mediaInfo.container": "Contenedor",
  "mediaInfo.duration": "Duración",
  "mediaInfo.chapterCount": "Capítulos",
  "mediaInfo.scanStatus": "Estado del escaneo",
  "mediaInfo.role": "Función",
  "mediaInfo.added": "Añadido",
  "mediaInfo.originalPath": "Ruta original",
  "mediaInfo.releaseHash": "Hash del lanzamiento",
  "mediaInfo.resolution": "Resolución",
  "mediaInfo.videoCodec": "Códec",
  "mediaInfo.profile": "Perfil",
  "mediaInfo.bitDepth": "Profundidad de bits",
  "mediaInfo.hdr": "HDR",
  "mediaInfo.threeD": "3D",
  "mediaInfo.frameRate": "Velocidad de fotogramas",
  "mediaInfo.videoBitrate": "Tasa de bits de vídeo",
  "mediaInfo.pixelFormat": "Formato de píxel",
  "mediaInfo.fieldOrder": "Orden de campos",
  "mediaInfo.aspectRatio": "Relación de aspecto",
  "mediaInfo.rotation": "Rotación",
  "mediaInfo.color": "Primarios de color / transferencia / matriz",
  "mediaInfo.contentLight": "Luz del contenido MaxCLL / MaxFALL",
  "mediaInfo.masteringDisplay": "Luminancia de la pantalla de masterización",
  "mediaInfo.dolbyVision": "Perfil de Dolby Vision",
  "mediaInfo.sceneName": "Nombre de escena",
  "mediaInfo.releaseGroup": "Grupo de lanzamiento",
  "mediaInfo.sourceType": "Origen",
  "mediaInfo.parsedResolution": "Resolución analizada",
  "mediaInfo.parsedVideoCodec": "Códec de vídeo analizado",
  "mediaInfo.parsedAudioCodec": "Códec de audio analizado",
  "mediaInfo.edition": "Edición",
  "mediaInfo.indexer": "Indexador",
  "mediaInfo.grabbedTitle": "Lanzamiento capturado",
  "mediaInfo.grabbedAt": "Capturado el",
  "mediaInfo.acquisitionScore": "Puntuación de adquisición",
  "mediaInfo.sectionReleaseListing": "Ficha del lanzamiento",
  "mediaInfo.listingPublishedAt": "Publicado",
  "mediaInfo.listingAgeAtGrab": "Antigüedad al capturar",
  "mediaInfo.listingAgeDay": "{{count}} día",
  "mediaInfo.listingAgeDays": "{{count}} días",
  "mediaInfo.listingThumbsUp": "Votos a favor",
  "mediaInfo.listingThumbsDown": "Votos en contra",
  "mediaInfo.listingPasswordProtected": "Protegido con contraseña",
  "mediaInfo.listingIndexerLanguages": "Idiomas del indexador",
  "mediaInfo.listingCapturedAt": "Registrado el",
  "mediaInfo.colIndex": "#",
  "mediaInfo.colLanguage": "Idioma",
  "mediaInfo.colCodec": "Códec",
  "mediaInfo.colProfile": "Perfil",
  "mediaInfo.colChannels": "Canales",
  "mediaInfo.colBitrate": "Tasa de bits",
  "mediaInfo.colSampleRate": "Frecuencia de muestreo",
  "mediaInfo.colSampleDepth": "Profundidad de muestra",
  "mediaInfo.colRoles": "Funciones",
  "mediaInfo.colName": "Nombre",
  "mediaInfo.inferredLanguageFootnote":
    "Inferido a partir del nombre de la pista porque la pista no tiene campo de idioma.",
  "mediaInfo.colForced": "Forzado",
  "mediaInfo.colDefault": "Predeterminado",
  "mediaInfo.colStart": "Inicio",
  "mediaInfo.colEnd": "Fin",
  "mediaInfo.colTitle": "Título",
  "mediaInfo.colType": "Tipo",
  "mediaInfo.colSize": "Tamaño",
  "mediaInfo.roleDefault": "Predeterminado",
  "mediaInfo.roleForced": "Forzado",
  "mediaInfo.roleOriginal": "Original",
  "nav.lists": "Listas",
  "lists.commandDescription":
    "Sigue listas y rankings públicos y añade sus títulos automáticamente.",
  "lists.tab.public": "Listas públicas",
  "lists.tab.exclusions": "Exclusiones",
  "lists.exclusions.commandDescription":
    "Títulos que ninguna lista puede añadir.",
  "lists.action.retry": "Reintentar",
  "lists.action.syncAll": "Sincronizar todo",
  "lists.action.syncNow": "Sincronizar ahora",
  "lists.action.unfollow": "Dejar de seguir",
  "lists.url.label": "Seguir una lista por URL",
  "lists.url.placeholder": "Pega la URL de una lista o ranking",
  "lists.url.submit": "Comprobar lista",
  "lists.url.help":
    "Pega la dirección de una lista de un proveedor compatible.",
  "lists.url.recognized": "{{provider}} · {{list}}",
  "lists.url.unrecognized":
    "Scryer no puede seguir esta dirección. Consulta el catálogo de proveedores más abajo para ver las listas compatibles.",
  "lists.followed.heading": "Listas seguidas",
  "lists.followed.empty": "Todavía no se sigue ninguna lista pública.",
  "lists.followed.emptyManager":
    "Aún no hay listas públicas. Pega una URL arriba o elige una del catálogo de abajo.",
  "lists.table.list": "Lista",
  "lists.table.coverage": "Cobertura",
  "lists.table.mode": "Modo",
  "lists.table.lastSync": "Última sincronización",
  "lists.table.neverSynced": "Sin sincronizar",
  "lists.catalog.heading": "Explorar listas",
  "lists.catalog.providers": "Proveedores de listas",
  "lists.catalog.empty": "No hay proveedores de listas instalados.",
  "lists.catalog.follow": "Seguir",
  "lists.catalog.followed": "Seguidas",
  "lists.catalog.every": "Se sincroniza cada {{interval}}",
  "lists.catalog.auth.memberAccount": "Cuenta de miembro",
  "lists.catalog.auth.serverKey": "Clave API del servidor",
  "lists.interval.minutes": "{{count}} min",
  "lists.interval.hours": "{{count}} h",
  "lists.interval.days": "{{count}} d",
  "lists.kind.movie": "Películas",
  "lists.kind.series": "Series",
  "lists.kind.anime": "Anime",
  "lists.mode.add": "Añadir",
  "lists.mode.hold": "Retener para aprobación",
  "lists.mode.request": "Solicitar",
  "lists.mode.discover": "Mostrar solo en Descubrir",
  "lists.modeHelp.add":
    "Añade los títulos nuevos con la monitorización elegida para cada tipo. Los títulos monitorizados se buscan; los demás no.",
  "lists.modeHelp.hold":
    "Crea una solicitud pendiente por cada título nuevo para que alguien la apruebe.",
  "lists.modeHelp.request": "Solicita títulos nuevos para un miembro.",
  "lists.modeHelp.discover":
    "Registra los títulos de la lista sin añadir nada.",
  "lists.mode.discoverUnavailable":
    "Disponible cuando las listas aparezcan en Descubrir.",
  "lists.onLeave.keep": "Conservar el título",
  "lists.onLeave.log": "Registrarlo",
  "lists.onLeave.unmonitor": "Dejar de monitorizar",
  "lists.onLeave.tag": "Etiquetar el título",
  "lists.syncState.ok": "Sincronizada",
  "lists.syncState.new": "Sin sincronizar",
  "lists.syncState.waiting": "Esperando la sincronización",
  "lists.syncState.fail": "Error de sincronización",
  "lists.syncState.off": "En pausa",
  "lists.membershipState.inLibrary": "En la biblioteca",
  "lists.membershipState.added": "Añadido",
  "lists.membershipState.requested": "Solicitado",
  "lists.membershipState.held": "Pendiente de aprobación",
  "lists.membershipState.rejected": "Rechazado",
  "lists.membershipState.filtered": "Filtrado",
  "lists.membershipState.excluded": "Excluido",
  "lists.membershipState.unresolved": "Sin coincidencia",
  "lists.membershipState.blockedPermission": "No permitido",
  "lists.membershipState.discover": "Solo Descubrir",
  "lists.membershipState.pending": "En espera",
  "lists.reason.mediaTypeNotIncluded":
    "Esta lista no está configurada para conservar este tipo de título.",
  "lists.reason.noRoute":
    "No se ha elegido ninguna biblioteca para este tipo de título.",
  "lists.reason.duplicateTarget":
    "Otra entrada de esta lista es el mismo título.",
  "lists.reason.specials": "Los especiales no se conservan de esta lista.",
  "lists.reason.filler": "Excluido por el ajuste de relleno.",
  "lists.reason.recap": "Excluido por el ajuste de resúmenes.",
  "lists.reason.rating": "Su valoración está por debajo del mínimo.",
  "lists.reason.missingRating":
    "No tiene valoración que comparar con el mínimo.",
  "lists.reason.genre": "Tiene un género o tema que esta lista excluye.",
  "lists.reason.missingGenre":
    "Aún no se conocen sus géneros, así que el filtro de géneros no puede dejarlo pasar.",
  "lists.reason.adult": "Es un título para adultos, que esta lista excluye.",
  "lists.reason.missingAdult":
    "Aún no se sabe si es un título para adultos, así que el filtro de adultos no puede dejarlo pasar.",
  "lists.reason.releaseYear": "Su año de estreno está fuera del rango.",
  "lists.reason.missingReleaseYear": "No se conoce su año de estreno.",
  "lists.reason.format": "Su formato no es uno de los que conserva esta lista.",
  "lists.reason.language":
    "Su idioma original no es uno de los que conserva esta lista.",
  "lists.reason.missingLanguage": "No se conoce su idioma original.",
  "lists.reason.streamingService": "Está en uno de tus servicios de streaming.",
  "lists.reason.unreleased": "Aún no se ha estrenado.",
  "lists.reason.missingReleaseDate": "No se conoce su fecha de estreno.",
  "lists.reason.directorCredit": "No es un crédito como director.",
  "lists.reason.sequelWithoutBase":
    "Es la secuela de un título que no está en la biblioteca.",
  "lists.reason.ambiguousSeriesMovie":
    "Podría ser más de una película de una serie, así que no se emparejó.",
  "lists.reason.notPermitted":
    "El propietario de la lista no tiene permiso para añadirlo ni solicitarlo.",
  "lists.reason.refused": "Se rechazó añadirlo.",
  "lists.reason.notFound": "No se pudo encontrar cuando se añadió.",
  "lists.reason.actionFailed":
    "No se pudo añadir. La próxima sincronización lo vuelve a intentar.",
  "lists.reason.requestRejected": "Se rechazó su solicitud.",
  "lists.runOutcome.succeeded": "Correcta",
  "lists.runOutcome.failed": "Fallida",
  "lists.runOutcome.skipped": "Omitida",
  "lists.counts.inLibrary": "En la biblioteca",
  "lists.counts.added": "Añadidos",
  "lists.counts.requested": "Solicitados",
  "lists.counts.held": "Retenidos",
  "lists.counts.filtered": "Filtrados",
  "lists.counts.excluded": "Excluidos",
  "lists.counts.unresolved": "Sin coincidencia",
  "lists.counts.empty": "Aún no se ha sincronizado nada",
  "lists.follow.title": "Seguir lista",
  "lists.follow.editTitle": "Editar lista",
  "lists.follow.submit": "Seguir lista",
  "lists.follow.sourceHeading": "Detalles de la lista",
  "lists.follow.order": "Orden de la lista",
  "lists.follow.orderHint": "Los títulos se leen de la lista en este orden.",
  "lists.follow.orderUnset": "Orden predeterminado",
  "lists.follow.order.rank": "Clasificación propia de la lista",
  "lists.follow.order.added": "Fecha de adición",
  "lists.follow.order.released": "Fecha de estreno",
  "lists.follow.name": "Nombre",
  "lists.follow.kinds": "Incluir",
  "lists.follow.modeHeading": "Cuando aparece un título nuevo",
  "lists.follow.routesHeading": "Adónde van los títulos",
  "lists.follow.filtersHeading": "Filtros",
  "lists.follow.syncHeading": "Sincronización",
  "lists.follow.maxPerSync": "Máximo de títulos por sincronización",
  "lists.follow.maxPerSyncPlaceholder": "Sin límite",
  "lists.follow.onLeave": "Cuando un título sale de la lista",
  "lists.follow.problem.name": "Ponle un nombre a la lista.",
  "lists.follow.problem.kinds": "Incluye al menos un tipo de título.",
  "lists.follow.problem.mode": "Elige qué pasa con los títulos nuevos.",
  "lists.follow.problem.route": "Elige una biblioteca para cada tipo incluido.",
  "lists.follow.problem.maxPerSync": "El límite debe ser al menos 1.",
  "lists.follow.problem.params":
    "Completa los detalles obligatorios de la lista.",
  "lists.route.heading": "{{kind}}",
  "lists.route.noLibrary":
    "No gestionas ninguna biblioteca para este tipo de título.",
  "lists.filter.rating": "Valoración mínima",
  "lists.filter.ratings": "Valoraciones",
  "lists.filter.all": "Todas",
  "lists.filter.any": "Al menos una",
  "lists.filter.match": "Cumplir los mínimos de valoración",
  "lists.filter.canonical": "Géneros/temas excluidos",
  "lists.filter.searchCanonical": "Buscar géneros y temas…",
  "lists.filter.vocabularyError":
    "Los géneros y temas canónicos no están disponibles.",
  "lists.filter.retry": "Reintentar",
  "lists.filter.unavailable": "No disponible: {{label}}",
  "lists.filter.unresolved": "Requiere corrección: {{label}}",
  "lists.filter.excludeAdult": "Excluir títulos para adultos",
  "lists.filter.excludeAdultHelp":
    "Excluye los títulos marcados como para adultos. Un título cuyos detalles aún no se conocen queda excluido hasta que se conozcan.",
  "title.tagsCreateSelect": "Crear “{{label}}” y seleccionar",
  "title.tagsSearch": "Buscar o crear una etiqueta…",
  "lists.filter.ratingScale": "Fuente de la valoración",
  "lists.filter.ratingPlaceholder": "Cualquiera",
  "lists.filter.scale.tmdb": "TMDB",
  "lists.filter.scale.imdb": "IMDb",
  "lists.filter.releaseYear": "Año de estreno",
  "lists.filter.yearFrom": "Desde",
  "lists.filter.yearTo": "Hasta",
  "lists.filter.excludeGenres": "Omitir géneros",
  "lists.filter.excludeGenresPlaceholder": "horror, documentary",
  "lists.filter.languages": "Idiomas originales",
  "lists.filter.languagesPlaceholder": "en, ja",
  "lists.filter.releasedOnly": "Solo títulos estrenados",
  "lists.filter.releasedOnlyHelp":
    "Omite los títulos que aún no se han estrenado. Se vuelven a comprobar en cada sincronización.",
  "lists.preview.heading": "Vista previa",
  "lists.preview.nextSyncHeading": "La próxima sincronización añadiría",
  "lists.preview.run": "Vista previa",
  "lists.preview.failed": "No se pudo generar la vista previa de esta lista.",
  "lists.preview.total": "En la lista",
  "lists.preview.inLibrary": "En la biblioteca",
  "lists.preview.wouldAdd": "Se añadirían",
  "lists.preview.filtered": "Filtrados",
  "lists.preview.excluded": "Excluidos",
  "lists.preview.unresolved": "Sin coincidencia",
  "lists.preview.unresolvedHelp":
    "{{count}} títulos aún no tienen coincidencia. Se reintentan en cada sincronización.",
  "lists.preview.wouldAddHeading":
    "Títulos que añadiría la próxima sincronización",
  "lists.preview.nothingToAdd": "No hay nada nuevo que añadir por ahora.",
  "lists.detail.coverage": "Cobertura",
  "lists.detail.settings": "Ajustes",
  "lists.detail.interval": "Calendario",
  "lists.detail.nextSync": "Próxima sincronización",
  "lists.detail.noCap": "Sin límite",
  "lists.detail.openAtProvider": "Abrir en el proveedor",
  "lists.detail.pausedUntil":
    "El proveedor pidió a Scryer que fuera más despacio. La sincronización se reanuda después de {{time}}.",
  "lists.detail.titles": "Títulos ({{count}})",
  "lists.detail.title": "Título",
  "lists.detail.state": "Estado",
  "lists.detail.noTitles": "Aún no hay títulos registrados.",
  "lists.detail.sourceRank": "Posición de origen",
  "lists.detail.pageRange": "Entradas {{from}}–{{to}} de {{total}}",
  "lists.detail.previousPage": "Anterior",
  "lists.detail.nextPage": "Siguiente",
  "lists.detail.history": "Historial de sincronización",
  "lists.detail.noRuns": "Aún no hay sincronizaciones.",
  "lists.detail.olderRuns": "Mostrar sincronizaciones anteriores",
  "lists.detail.runCounts":
    "{{total}} en la lista · {{added}} añadidos · {{held}} retenidos",
  "lists.unfollow.title": "¿Dejar de seguir {{name}}?",
  "lists.unfollow.description":
    "Scryer deja de sincronizar esta lista. Los títulos se quedan en tu biblioteca y las solicitudes pendientes siguen en Solicitudes.",
  "lists.status.followed": "Siguiendo {{name}}.",
  "lists.status.updated": "{{name}} guardada.",
  "lists.status.unfollowed": "Has dejado de seguir {{name}}.",
  "lists.status.syncQueued": "Sincronizando {{name}}.",
  "lists.status.syncAllQueued": "Sincronizando todas las listas.",
  "lists.refusal.alreadyFollowed": "Ya sigues esta lista.",
  "lists.refusal.sourceRequired":
    "Elige un proveedor y una lista, o pega un enlace.",
  "lists.refusal.linkNotRecognized":
    "Ese enlace no es una lista que Scryer pueda seguir.",
  "lists.refusal.providerNotInstalled":
    "Ese proveedor de listas no está instalado.",
  "lists.refusal.providerUnavailable":
    "Ese proveedor de listas no está disponible en este momento.",
  "lists.refusal.sourceNotOffered": "Ese proveedor no ofrece esta lista.",
  "lists.refusal.chartUnavailable": "Esa clasificación ya no está disponible.",
  "lists.refusal.memberAccountOnly":
    "Esa lista necesita la cuenta propia de un miembro y no se puede seguir para todos.",
  "lists.refusal.modeNotAllowed":
    "Esa acción no está disponible para este tipo de lista.",
  "lists.refusal.kindsRequired": "Elige al menos un tipo de título.",
  "lists.refusal.routeLibraryRequired":
    "Elige una biblioteca para cada tipo de título.",
  "lists.refusal.routeLibraryNotFound":
    "Una de las bibliotecas elegidas ya no existe.",
  "lists.exclusions.addHeading": "Excluir un título",
  "lists.exclusions.titleLabel": "Título",
  "lists.exclusions.titlePlaceholder": "Buscar un título",
  "lists.exclusions.yearLabel": "Año",
  "lists.exclusions.kindLabel": "Tipo",
  "lists.exclusions.idsLabel": "ID externos",
  "lists.exclusions.idsHelp": "Separados por comas, como fuente:id.",
  "lists.exclusions.scopeLabel": "Se aplica a",
  "lists.exclusions.scopeAll": "Todas las listas",
  "lists.exclusions.scopeList": "Solo {{name}}",
  "lists.exclusions.add": "Excluir",
  "lists.exclusions.added": "{{name}} está excluido de las listas.",
  "lists.exclusions.removed": "Las listas pueden volver a añadir {{name}}.",
  "lists.exclusions.empty": "No hay títulos excluidos.",
  "lists.exclusions.created": "Añadido",
  "lists.exclusions.remove": "Quitar la exclusión de {{name}}",
  "lists.exclusions.removeTitle": "¿Quitar la exclusión de {{name}}?",
  "lists.exclusions.removeDescription":
    "Las listas podrán volver a añadir este título en su próxima sincronización.",
  "lists.exclusions.deleteCheckbox": "Excluir también de las listas",
  "lists.exclusions.deleteNoIds":
    "{{name}} se eliminó, pero no tiene ID externos para excluirlo de las listas.",
  "lists.exclusions.deleteFailed":
    "{{name}} se eliminó, pero no se pudo excluir de las listas. Añade la exclusión en la página Listas.",
  "lists.exclusions.bulkDeleteNoIds":
    "{{count}} de los títulos quitados no tienen ID externos que excluir de las listas.",
  "lists.exclusions.bulkDeleteFailed":
    "No se pudieron excluir de las listas {{count}} de los títulos quitados. Añade esas exclusiones en la página Listas.",
  "lists.policy.heading": "Política de listas de miembros",
  "lists.policy.help":
    "Controla cómo las listas personales de los miembros se convierten en solicitudes.",
  "lists.policy.empty": "No hay miembros que mostrar.",
  "lists.policy.member": "Miembro",
  "lists.policy.requests30d": "Solicitudes de listas (30 días)",
  "lists.policy.policy": "Política",
  "lists.policy.policyFor": "Política de listas de {{name}}",
  "lists.policy.value.auto": "Aprobar automáticamente",
  "lists.policy.value.approval": "Requiere aprobación",
  "lists.policy.value.none": "Listas no permitidas",
  "settings.refLifecycleFactsListsAddedByList":
    "Si una lista, y no una persona, añadió el elemento a la biblioteca",
  "settings.refLifecycleFactsListsOnEnabledList":
    "Si alguna lista activada, pública o personal, aún incluye el elemento",
  "settings.refLifecycleFactsListsNames":
    "Nombres de las listas públicas activadas que aún incluyen el elemento",
  "settings.refLifecycleFactsListsLeftAll":
    "Si todas las listas que alguna vez incluyeron el elemento lo han quitado",
  "settings.refLifecycleFactsListsLeftAt":
    "Cuándo la última lista quitó el elemento",
  "settings.refLifecycleFactsListsLastListName":
    "La lista pública de la que el elemento salió más recientemente",
  "settings.refLifecycleFactsListsEnabledIds":
    "Identificadores de las listas activadas, públicas o personales, que aún incluyen el sujeto",
  "settings.refLifecycleFactsListsPublicCount":
    "Cuántas listas públicas aún incluyen el sujeto",
  "settings.refLifecycleFactsListsPersonalCount":
    "Cuántas listas personales aún incluyen el sujeto",
  "settings.refLifecycleFactsListsFirstSeenAt":
    "Cuándo lo incluyó por primera vez una lista que aún contiene el sujeto",
  "settings.refLifecycleFactsListsLastSeenAt":
    "Cuándo lo incluyó por última vez una lista que aún contiene el sujeto",
  "settings.refLifecycleFactsListsDaysOnList":
    "Días completos desde que una lista que aún contiene el sujeto lo incluyó por primera vez",
  "settings.refLifecycleFactsListsBestRank":
    "La mejor (más baja) posición que le da cualquier lista que aún contiene el sujeto",
  "settings.refLifecycleFactsListsOnLeave":
    "Qué hacen las listas activadas que contienen el sujeto cuando lo quitan",
  "settings.refLifecycleFactsListsLeftHandled":
    "Si a cada salida de una lista se le ha aplicado su acción de salida",
  "settings.refLifecycleFactsListsMembershipStates":
    "Estados del sujeto en las listas que aún lo contienen",
  "settings.refLifecycleFactsRequestOrigin":
    "De dónde vino la solicitud que creó el título",
  "settings.refLifecycleFactsRequestListName":
    "La lista pública que solicitó el título",
  "settings.refLifecycleObsStatus":
    "known, absent o unknown. absent significa que el origen respondió y no hay valor; unknown significa que Scryer no pudo averiguarlo. Compruébalo antes de leer value: un dato desconocido nunca se convierte en false, 0 ni una cadena vacía.",
  "settings.refLifecycleSectionObservations":
    "— Los mismos datos como envoltorios completos, para reglas que necesitan distinguir absent de unknown o leer el motivo. Leer aquí un dato excluye ese dato de la retención automática: asumes la responsabilidad de la respuesta de tres valores.",
  "settings.refLifecycleSectionObsFiles":
    "— Una entrada por archivo en input.observations.files.value",
  "settings.refLifecycleObsObservedAt":
    "Cuándo se observó el valor, si el origen registró una hora",
  "settings.refLifecycleObsReason":
    "Código de máquina estable que explica por qué el dato es desconocido, o por qué un dato ausente no tiene valor",
  "settings.refLifecycleFactsMonitoredValue":
    "True cuando el sujeto está monitorizado",
  "settings.refLifecycleFactsTagsValue":
    "Nombres de etiquetas definidas por el usuario en minúsculas del registro de etiquetas del administrador; nunca entradas de ajustes reservadas scryer:",
  "settings.refLifecycleFactsQualityProfileIdValue":
    "Identificador del perfil de calidad asignado",
  "settings.refLifecycleFactsAddedAtValue":
    "Marca de tiempo RFC3339 en que se añadió el sujeto",
  "settings.refLifecycleFactsAddedByUserIdValue":
    "Identificador del usuario que añadió el sujeto; el motivo es title_added_by_system cuando no lo añadió nadie",
  "settings.refLifecycleFactsAddedByUsernameValue":
    "Nombre de usuario de ese usuario; unknown con el motivo user_not_found cuando la cuenta ya no existe",
  "settings.refLifecycleFactsRequestedValue":
    "True cuando al menos una solicitud de contenido creó el sujeto; un false confirmado en otro caso",
  "settings.refLifecycleFactsRequestedByUserIdsValue":
    "Identificadores de los solicitantes, sin duplicados; una lista vacía cuando el sujeto no se solicitó",
  "settings.refLifecycleFactsRequestedByUsernamesValue":
    "Nombres de usuario de los solicitantes; unknown con el motivo user_not_found cuando alguna de esas cuentas ya no existe",
  "settings.refLifecycleFactsRequestedAtValue":
    "Hora RFC 3339 de la solicitud más antigua que creó el título; absent con el motivo title_not_requested cuando ninguna solicitud lo creó",
  "settings.refLifecycleFactsFirstImportedAtValue":
    "Marca de tiempo RFC3339 de la primera importación",
  "settings.refLifecycleFactsLastUpgradedAtValue":
    "Siempre unknown con el motivo not_yet_collected: Scryer aún no registra las mejoras, así que una regla que lo lea queda retenida",
  "settings.refLifecycleFactsHasFileValue":
    "True cuando hay al menos un archivo en el disco",
  "settings.refLifecycleFactsFileCountValue": "Número de archivos en el disco",
  "settings.refLifecycleFactsTotalFileSizeBytesValue":
    "Tamaño combinado de esos archivos en bytes",
  "settings.refLifecycleFactsFilesValue":
    "Una entrada por archivo; consulta input.observations.files.value[] más abajo",
  "settings.refLifecycleFactsEpisodeCountValue":
    "Número de episodios en el ámbito",
  "settings.refLifecycleFactsEpisodeFileCountValue":
    "Número de esos episodios que tienen archivo",
  "settings.refLifecycleFactsMonitoredEpisodeCountValue":
    "Número de esos episodios que están monitorizados",
  "settings.refLifecycleFactsPolicySkippedEpisodeCountValue":
    "Número de esos episodios que la política de relleno o de recapitulación deja sin monitorizar; siempre 0 para un título que no es anime",
  "settings.refLifecycleFactsEpisodePositionByAirDateValue":
    "La posición 1 es el episodio no especial emitido y descargado apto más reciente. Las fechas de emisión iguales usan los números de temporada y episodio y después los ID estables.",
  "settings.refLifecycleFactsSeasonPositionByAirDateValue":
    "La posición 1 es la temporada con el episodio no especial emitido y descargado apto más reciente. Los archivos protegidos siguen ocupando una posición.",
  "settings.refLifecycleFactsActiveDownloadsValue":
    "Siempre unknown con el motivo not_yet_collected: el estado de las descargas aún no se lee, así que una regla que lo lea queda retenida",
  "settings.refLifecycleFactsWatchedByUserIdsValue":
    "Identificadores de todos los que lo reprodujeron, ordenados y sin duplicados; una lista vacía significa que nadie lo ha hecho. Para una temporada o serie, una persona solo cuenta después de ver todos sus episodios emitidos, incluidos los archivos que faltan. Los episodios futuros se excluyen; el historial de episodios que falte o las fechas de emisión sin resolver son desconocidos. Los datos de visionado son desconocidos cuando no hay ningún servidor multimedia conectado (no_media_server_connection), cuando una conexión nunca se ha sincronizado sin errores (signal_sync_never_succeeded), cuando la última sincronización sin errores tiene más de 48 horas (signals_stale), cuando nadie tiene una cuenta de servidor multimedia vinculada y verificada (no_linked_participants), cuando hay cuentas vinculadas pero ninguna sincronización las ha leído aún (participants_not_yet_swept) y cuando una reproducción no se puede atribuir a un usuario de Scryer (signal_identity_missing).",
  "settings.refLifecycleFactsWatchedByUsernamesValue":
    "Nombres de usuario de watched_by_user_ids, en el mismo orden; unknown siempre que lo sean esos ids, y unknown con el motivo user_not_found cuando alguna de esas cuentas ya no existe",
  "settings.refLifecycleFactsWatchedByUsersValue":
    "Una entrada por usuario de watched_by_user_ids, en el mismo orden, agregada sobre todos los servidores multimedia observados; unknown siempre que lo sea watched_by_usernames",
  "settings.refLifecycleFactsLastWatchedAtValue":
    "Marca de tiempo RFC3339 de la reproducción más reciente; absent con el motivo never_watched cuando nadie lo ha reproducido, y unknown con el motivo play_time_missing cuando una reproducción no tiene hora registrada",
  "settings.refLifecycleFactsWatchedByAnyRequesterValue":
    "True cuando al menos un solicitante lo reprodujo; false conocido para una temporada o serie sin episodios emitidos; absent con el motivo title_not_requested cuando nadie solicitó el sujeto, y unknown con el motivo requester_not_linked cuando un solicitante no tiene cuenta de servidor multimedia vinculada, o requester_not_yet_swept cuando ninguna sincronización ha leído aún la cuenta vinculada de un solicitante",
  "settings.refLifecycleFactsWatchedByAllRequestersValue":
    "True cuando todos los solicitantes lo reprodujeron; false conocido para una temporada o serie sin episodios emitidos; absent con el motivo title_not_requested cuando nadie solicitó el sujeto, y unknown con el motivo requester_not_linked cuando un solicitante no tiene cuenta de servidor multimedia vinculada, o requester_not_yet_swept cuando ninguna sincronización ha leído aún la cuenta vinculada de un solicitante",
  "settings.refLifecycleFactsRequestLeaseStateValue":
    "none cuando nunca se escribió ninguna concesión de solicitud para el sujeto, dormant cuando una concesión espera a la primera importación, active mientras corre una concesión y expired cuando todas las concesiones han vencido. Una concesión liberada o convertida se retira en lugar de agotarse, así que no hace que el estado sea expired. El vencimiento se mide respecto a la hora de evaluación, así que una concesión figura como expired en cuanto se cierra su ventana.",
  "settings.refLifecycleFactsRequestLeaseExpiresAtValue":
    "Marca de tiempo RFC3339 del vencimiento más tardío entre las concesiones vigentes; absent con el motivo no_live_lease cuando nada retiene el sujeto",
  "settings.refLifecycleFactsActiveRetentionClaimsValue":
    "Número de concesiones que aún retienen el sujeto, incluidas las dormant",
  "settings.refLifecycleFactsListsAddedByListValue":
    "Verdadero cuando una sincronización de lista creó el título; desconocido con motivo list_store_unreadable si no se pudo leer el almacén de listas",
  "settings.refLifecycleFactsListsOnEnabledListValue":
    "Verdadero mientras al menos una lista activada incluya el elemento",
  "settings.refLifecycleFactsListsNamesValue":
    "Solo nombres de listas públicas, ordenados; nunca se nombra la lista personal de un miembro",
  "settings.refLifecycleFactsListsLeftAllValue":
    "Verdadero cuando todas las listas que incluían el elemento lo han quitado; falso mientras alguna lo incluya o si nunca estuvo en una lista",
  "settings.refLifecycleFactsListsLeftAtValue":
    "Marca de tiempo RFC3339; ausente con motivo not_left_every_list mientras alguna lista incluya el elemento",
  "settings.refLifecycleFactsListsLastListNameValue":
    "Nombre de esa lista pública; ausente con motivo no_public_list_left si el elemento nunca salió de una lista pública",
  "settings.refLifecycleFactsListsEnabledIdsValue":
    "Identificadores de listas, ordenados; nunca un nombre de lista",
  "settings.refLifecycleFactsListsPublicCountValue":
    "Número de listas públicas, activadas o en pausa",
  "settings.refLifecycleFactsListsPersonalCountValue":
    "Número de listas personales, activadas o en pausa",
  "settings.refLifecycleFactsListsFirstSeenAtValue":
    "Marca de tiempo RFC3339; absent con el motivo not_on_a_list cuando ninguna lista contiene el sujeto",
  "settings.refLifecycleFactsListsLastSeenAtValue":
    "Marca de tiempo RFC3339; absent con el motivo not_on_a_list cuando ninguna lista contiene el sujeto",
  "settings.refLifecycleFactsListsDaysOnListValue":
    "Días completos hasta la hora de evaluación; absent con el motivo not_on_a_list cuando ninguna lista contiene el sujeto",
  "settings.refLifecycleFactsListsBestRankValue":
    "Número de posición; absent con el motivo no_list_rank cuando ninguna lista que contiene el sujeto lo clasifica",
  "settings.refLifecycleFactsListsOnLeaveValue":
    "Valores ordenados de keep, log, unmonitor y tag",
  "settings.refLifecycleFactsListsLeftHandledValue":
    "True cuando se han gestionado todas las salidas; absent con el motivo no_list_left cuando ninguna lista quitó el sujeto",
  "settings.refLifecycleFactsListsMembershipStatesValue":
    "Estados ordenados como in_library, added, requested o held",
  "settings.refLifecycleFactsRequestOriginValue":
    "Uno de manual, public_list o personal_list; absent con el motivo title_not_requested cuando ninguna solicitud creó el título",
  "settings.refLifecycleFactsRequestListNameValue":
    "Nombre de esa lista pública; absent con el motivo no_public_request_list para solicitudes manuales y de listas personales, porque una lista personal nunca se nombra",
  "settings.refLifecycleSectionFiles":
    "— Una entrada por archivo en input.facts.files",
  "settings.refLifecycleFileSizeBytes": "Tamaño del archivo en bytes",
  "settings.refLifecycleFileQuality":
    "Calidad detectada del archivo (por ejemplo 2160P, 1080P)",
  "settings.refLifecycleFileVideoCodec":
    "Códec de vídeo del archivo (por ejemplo H.265, H.264)",
  "settings.refLifecycleFileIs3d":
    "True cuando los metadatos multimedia declaran vídeo 3D. False significa no detectado, incluidos los archivos aún no analizados.",
  "settings.refLifecycleFileVideoWidth": "Anchura del vídeo en píxeles",
  "settings.refLifecycleFileVideoHeight": "Altura del vídeo en píxeles",
  "settings.refLifecycleFactsRuntimeMinutes":
    "Duración en minutos, tal como la dio el proveedor de metadatos",
  "settings.refLifecycleFactsOriginalLanguage": "Idioma original del título",
  "settings.refLifecycleFactsSeriesStatus":
    "Estado de una serie tal como lo dio el proveedor de metadatos, como continuing o ended",
  "settings.refLifecycleFactsFirstAired":
    "Fecha en que se emitió la serie por primera vez (AAAA-MM-DD)",
  "settings.refLifecycleFactsNetwork": "Cadena que emite la serie",
  "settings.refLifecycleFactsStudio": "Estudio que hizo el título",
  "settings.refLifecycleFactsCountry": "País de origen",
  "settings.refLifecycleFactsPopularity":
    "Puntuación de popularidad del proveedor de metadatos",
  "settings.refLifecycleFactsReleaseDate":
    "Fecha de estreno de una película (AAAA-MM-DD)",
  "settings.refLifecycleFactsDaysSinceAdded":
    "Días completos desde que se añadió el sujeto",
  "settings.refLifecycleFactsMaxVideoHeight":
    "Flujo de vídeo más alto entre los archivos del sujeto, en píxeles",
  "settings.refLifecycleFactsSeasonCount":
    "Número de temporadas de la serie, sin contar los especiales",
  "settings.refLifecycleFactsAiredEpisodeCount":
    "Número de episodios normales de la serie que se han emitido",
  "settings.refLifecycleFactsUnairedEpisodeCount":
    "Número de episodios normales de la serie que no se han emitido",
  "settings.refLifecycleFactsMissingEpisodeCount":
    "Número de episodios emitidos y monitorizados de la serie sin archivo",
  "settings.refLifecycleFactsAiredEpisodeFilePercent":
    "Episodios emitidos con archivo, como porcentaje de los episodios emitidos",
  "settings.refLifecycleFactsLatestSeasonNumber":
    "Número de la última temporada de la serie",
  "settings.refLifecycleFactsLatestAiredEpisodeDate":
    "Fecha de emisión del episodio emitido más reciente de la serie (AAAA-MM-DD)",
  "settings.refLifecycleFactsNextEpisodeAirDate":
    "Fecha de emisión del próximo episodio programado de la serie (AAAA-MM-DD)",
  "settings.refLifecycleFactsGenres":
    "Nombres de géneros de los metadatos guardados del título",
  "settings.refLifecycleFactsRating":
    "El resumen de valoración guardado del título",
  "settings.refLifecycleFactsRatings":
    "Todas las valoraciones externas que hay detrás del resumen de valoración",
  "settings.refLifecycleFactsPlayCountTotal":
    "Reproducciones del sujeto por todas las cuentas en todos los servidores multimedia activados, sumadas; no nombra a nadie",
  "settings.refLifecycleFactsWatchlistedByUserIds":
    "Usuarios cuyas listas de seguimiento contienen el título",
  "settings.refLifecycleFactsWatchlistedByUsernames":
    "Nombres de usuario de los usuarios cuyas listas de seguimiento contienen el título",
  "settings.refLifecycleFactsWatchlistedByAnyone":
    "Si la lista de seguimiento de algún usuario contiene el título",
  "settings.refLifecycleFactsWatchlistedByAnyRequester":
    "Si la lista de seguimiento de alguno de los solicitantes del título lo contiene",
  "settings.refLifecycleFactsWatchlistAddedAt":
    "Cuándo vio Scryer por primera vez el título en alguna lista de seguimiento",
  "settings.refLifecycleFactsWatchlistOrigins":
    "Proveedores cuyas listas de seguimiento contienen ahora el título",
  "settings.refLifecycleFactsFavoritedByUserIds":
    "Usuarios que marcaron el sujeto como favorito en Jellyfin o Emby",
  "settings.refLifecycleFactsFavoritedByUsernames":
    "Nombres de usuario de los usuarios que marcaron el sujeto como favorito en Jellyfin o Emby",
  "settings.refLifecycleFactsFavoritedByAnyone":
    "Si algún usuario marcó el sujeto como favorito en Jellyfin o Emby",
  "settings.refLifecycleFactsFavoritedByAnyRequester":
    "Si alguno de los solicitantes del título marcó el sujeto como favorito en Jellyfin o Emby",
  "settings.refLifecycleFactsSeasonProgress":
    "Una entrada por temporada en el ámbito con hasta dónde han llegado quienes la ven, sin contar los especiales",
  "settings.refLifecycleFactsRequesterFurthestSeasonNumber":
    "Temporada del episodio más avanzado que uno de los solicitantes del título ha reproducido o está reproduciendo",
  "settings.refLifecycleFactsRequesterFurthestEpisodeNumber":
    "Número del episodio más avanzado que uno de los solicitantes del título ha reproducido o está reproduciendo, dentro de su temporada",
  "settings.refLifecycleFactsRequesterFurthestSeasonProgressPercent":
    "Proporción de los episodios emitidos de esa temporada más avanzada que ha reproducido el solicitante, de 0 a 100; desconocida cuando la temporada tiene un episodio cuya emisión no se puede determinar",
  "settings.refLifecycleFactsRequesterLastWatchedSeasonNumber":
    "Temporada del episodio que un solicitante reprodujo o está reproduciendo más recientemente",
  "settings.refLifecycleFactsRequesterLastWatchedEpisodeNumber":
    "Número del episodio que un solicitante reprodujo o está reproduciendo más recientemente, dentro de su temporada",
  "settings.refLifecycleFactsWatchProgressByUser":
    "Una entrada por usuario vinculado que reprodujo un episodio del ámbito, con hasta dónde ha llegado",
  "settings.refLifecycleFileAudioCodec":
    "Códec de audio del flujo de audio principal del archivo",
  "settings.refLifecycleFileAudioChannels": "Número de canales de audio",
  "settings.refLifecycleFileAudioBitrateKbps": "Tasa de bits de audio en kbps",
  "settings.refLifecycleFileVideoBitrateKbps": "Tasa de bits de vídeo en kbps",
  "settings.refLifecycleFileVideoBitDepth": "Profundidad de bits del vídeo",
  "settings.refLifecycleFileVideoHdrFormat":
    "Formato HDR del vídeo, como HDR10 o Dolby Vision",
  "settings.refLifecycleSectionRatings":
    "— Una entrada por valoración externa en input.facts.ratings",
  "settings.refLifecycleSectionObsRatings":
    "— Una entrada por valoración externa en input.observations.ratings.value",
  "settings.refLifecycleSectionWatchedByUsers":
    "— Una entrada por espectador en input.facts.watched_by_users",
  "settings.refLifecycleSectionObsWatchedByUsers":
    "— Una entrada por espectador en input.observations.watched_by_users.value",
  "settings.refLifecycleWatcherUserId": "ID del usuario de Scryer.",
  "settings.refLifecycleWatcherUsername":
    "Nombre de usuario del usuario de Scryer",
  "settings.refLifecycleWatcherLastPlayedAt":
    "Cuándo reprodujo el sujeto por última vez; null cuando una de sus reproducciones no tiene hora",
  "settings.refLifecycleWatcherPlayCount":
    "Cuántas veces reprodujo el sujeto, sumando todos los servidores multimedia",
  "settings.refLifecycleSectionSeasonProgress":
    "— Una entrada por temporada en input.facts.season_progress",
  "settings.refLifecycleSectionObsSeasonProgress":
    "— Una entrada por temporada en input.observations.season_progress.value",
  "settings.refLifecycleSectionWatchProgressByUser":
    "— Una entrada por espectador en input.facts.watch_progress_by_user",
  "settings.refLifecycleSectionObsWatchProgressByUser":
    "— Una entrada por espectador en input.observations.watch_progress_by_user.value",
  "settings.refLifecycleSeasonProgressSeasonNumber": "El número de temporada",
  "settings.refLifecycleSeasonProgressAiredEpisodeCount":
    "Episodios de la temporada que se han emitido; null cuando uno de sus episodios tiene una emisión que no se puede determinar",
  "settings.refLifecycleSeasonProgressRequesterWatchedEpisodeCount":
    "El máximo de episodios emitidos de la temporada que ha reproducido un mismo solicitante; null cuando nadie solicitó el título o el recuento de emitidos es null",
  "settings.refLifecycleSeasonProgressRequesterFurthestEpisodeNumber":
    "El episodio más alto de la temporada que un solicitante ha reproducido o está reproduciendo, sea cual sea su fecha de emisión; null cuando ninguno lo ha hecho",
  "settings.refLifecycleSeasonProgressAnyoneLinkedWatchedEpisodeCount":
    "Episodios emitidos de la temporada que ha reproducido cualquier usuario vinculado; null cuando el recuento de emitidos es null",
  "settings.refLifecycleWatchProgressUserId": "ID del usuario de Scryer.",
  "settings.refLifecycleWatchProgressUsername":
    "Nombre de usuario del usuario de Scryer",
  "settings.refLifecycleWatchProgressIsRequester":
    "Si el usuario solicitó el título",
  "settings.refLifecycleWatchProgressWatchedEpisodeCount":
    "Episodios del ámbito que ha reproducido el usuario, emitidos o no",
  "settings.refLifecycleWatchProgressFurthestSeasonNumber":
    "Temporada del episodio más avanzado que el usuario ha reproducido o está reproduciendo",
  "settings.refLifecycleWatchProgressFurthestEpisodeNumber":
    "Número del episodio más avanzado que el usuario ha reproducido o está reproduciendo, dentro de su temporada",
  "settings.refLifecycleWatchProgressLastWatchedSeasonNumber":
    "Temporada de la reproducción más reciente del usuario, incluido un episodio que se esté reproduciendo; null cuando una de sus reproducciones no tiene hora",
  "settings.refLifecycleWatchProgressLastWatchedEpisodeNumber":
    "Número de episodio de la reproducción más reciente del usuario, incluido un episodio que se esté reproduciendo; null cuando una de sus reproducciones no tiene hora",
  "settings.refLifecycleWatchProgressLastPlayedAt":
    "Cuándo reprodujo el usuario por última vez un episodio del ámbito, o cuándo se le vio reproduciendo uno por última vez; null cuando una de sus reproducciones no tiene hora",
  "settings.refLifecycleRatingSource": "Origen de la valoración",
  "settings.refLifecycleRatingValue":
    "La valoración en la escala propia del origen, cuando el origen la da",
  "settings.refLifecycleRatingNormalized":
    "La valoración en la escala común de Scryer, comparable entre orígenes",
  "settings.refLifecycleRatingVotes":
    "Número de votos detrás de la valoración, cuando el origen lo da",
  "settings.refLifecycleFactsRuntimeMinutesValue":
    "Duración en minutos; absent cuando el proveedor de metadatos no dio ningún valor",
  "settings.refLifecycleFactsOriginalLanguageValue":
    "Idioma original; absent cuando el proveedor de metadatos no dio ningún valor",
  "settings.refLifecycleFactsSeriesStatusValue":
    "Estado de la serie tal como lo dio el proveedor; absent para una película o cuando el proveedor no dio ningún valor",
  "settings.refLifecycleFactsFirstAiredValue":
    "Fecha de primera emisión (AAAA-MM-DD), una fecha y no una marca de tiempo; absent para una película o cuando el proveedor no dio ningún valor",
  "settings.refLifecycleFactsNetworkValue":
    "Nombre de la cadena; absent cuando el proveedor no dio ningún valor",
  "settings.refLifecycleFactsStudioValue":
    "Nombre del estudio; absent cuando el proveedor no dio ningún valor",
  "settings.refLifecycleFactsCountryValue":
    "País de origen; absent cuando el proveedor no dio ningún valor",
  "settings.refLifecycleFactsPopularityValue":
    "Puntuación de popularidad; absent cuando el proveedor no dio ningún valor",
  "settings.refLifecycleFactsReleaseDateValue":
    "Fecha de estreno (AAAA-MM-DD): la fecha de estreno más temprana que Scryer conoce para la película, de cualquier tipo y de cualquier mercado. Absent para una serie o cuando las fechas de estreno obtenidas no contienen ninguna; unknown con el motivo not_yet_collected mientras la película no tenga fecha y no se hayan obtenido sus fechas de estreno",
  "settings.refLifecycleFactsDaysSinceAddedValue":
    "Días completos desde que se añadió el sujeto, contados respecto al reloj de evaluación",
  "settings.refLifecycleFactsMaxVideoHeightValue":
    "Altura en píxeles del flujo de vídeo más alto entre los archivos; absent cuando ningún archivo informa de una. Unknown con el motivo not_yet_collected hasta que todos los archivos del título tengan un escaneo completado, incluido un archivo cuyo escaneo falló o requiere revisión",
  "settings.refLifecycleFactsSeasonCountValue":
    "Temporadas de la lista completa de episodios de la serie, sin contar los especiales, sea cual sea el sujeto; absent para películas, unknown con el motivo episode_store_unreadable cuando no se pudo leer el almacén de episodios, y con el motivo episode_list_empty cuando la serie aún no tiene ningún episodio normal guardado",
  "settings.refLifecycleFactsAiredEpisodeCountValue":
    "Episodios normales cuya fecha de emisión es el día de evaluación o anterior; un episodio sin fecha de emisión cuenta como no emitido. Absent para películas, unknown con el motivo episode_store_unreadable cuando no se pudo leer el almacén de episodios, y con el motivo episode_list_empty cuando la serie aún no tiene ningún episodio normal guardado",
  "settings.refLifecycleFactsUnairedEpisodeCountValue":
    "Episodios normales sin fecha de emisión o con una posterior al día de evaluación; absent para películas, unknown con el motivo episode_store_unreadable cuando no se pudo leer el almacén de episodios, y con el motivo episode_list_empty cuando la serie aún no tiene ningún episodio normal guardado",
  "settings.refLifecycleFactsMissingEpisodeCountValue":
    "Episodios normales que se han emitido, están monitorizados y no tienen archivo; absent para películas, unknown con el motivo episode_store_unreadable cuando no se pudo leer el almacén de episodios, y con el motivo episode_list_empty cuando la serie aún no tiene ningún episodio normal guardado",
  "settings.refLifecycleFactsAiredEpisodeFilePercentValue":
    "Porcentaje de episodios emitidos que tienen archivo; absent con el motivo no_aired_episode cuando no se ha emitido nada, unknown con el motivo episode_store_unreadable cuando no se pudo leer el almacén de episodios, y con el motivo episode_list_empty cuando la serie aún no tiene ningún episodio normal guardado",
  "settings.refLifecycleFactsLatestSeasonNumberValue":
    "Número de temporada normal más alto; absent para películas o una serie sin temporadas, unknown con el motivo episode_store_unreadable cuando no se pudo leer el almacén de episodios, y con el motivo episode_list_empty cuando la serie aún no tiene ningún episodio normal guardado",
  "settings.refLifecycleFactsLatestAiredEpisodeDateValue":
    "Fecha de emisión (AAAA-MM-DD) del episodio normal emitido más recientemente; absent con el motivo no_aired_episode cuando no se ha emitido nada, unknown con el motivo episode_store_unreadable cuando no se pudo leer el almacén de episodios, y con el motivo episode_list_empty cuando la serie aún no tiene ningún episodio normal guardado",
  "settings.refLifecycleFactsNextEpisodeAirDateValue":
    "Fecha de emisión más temprana (AAAA-MM-DD) posterior al día de evaluación; absent con el motivo no_scheduled_episode cuando no hay ninguno programado, unknown con el motivo episode_store_unreadable cuando no se pudo leer el almacén de episodios, y con el motivo episode_list_empty cuando la serie aún no tiene ningún episodio normal guardado",
  "settings.refLifecycleFactsGenresValue":
    "Nombres de géneros; unknown con el motivo metadata_unreadable cuando no se pudieron leer los metadatos guardados",
  "settings.refLifecycleFactsRatingValue":
    "Resumen de valoración; absent cuando ningún origen valoró el título, unknown con el motivo metadata_unreadable cuando no se pudo leer el almacén de valoraciones",
  "settings.refLifecycleFactsRatingsValue":
    "Una entrada por valoración externa; unknown con el motivo metadata_unreadable cuando no se pudo leer el almacén de valoraciones",
  "settings.refLifecycleFactsAgeRating":
    "Edad mínima según las clasificaciones por edades guardadas del título",
  "settings.refLifecycleFactsCertifications":
    "Todas las calificaciones de las clasificaciones por edades guardadas del título; consulta input.facts.certifications[] más abajo",
  "settings.refLifecycleFactsCertificationLabel":
    "Etiqueta de calificación de EE. UU. (por ejemplo G, PG, PG-13, R)",
  "settings.refLifecycleFactsCertificationRank":
    "Esa etiqueta como número, de menor a mayor, para que las reglas puedan comparar en lugar de enumerar etiquetas",
  "settings.refLifecycleFactsAwardCount":
    "Cuántos premios ganó el título, según sus metadatos guardados",
  "settings.refLifecycleFactsAwards":
    "Todos los premios que ganó el título; consulta input.facts.awards[] más abajo",
  "settings.refLifecycleFactsAgeRatingValue":
    "Edad mínima que dan las clasificaciones por edades guardadas, primero la de EE. UU.; absent con el motivo no_age_rating cuando ninguna la da, unknown con el motivo metadata_not_stored hasta que los metadatos del título se hayan guardado desde que Scryer empezó a conservarlos, o de nuevo tras una nueva coincidencia, y con el motivo metadata_unreadable cuando no se pudo leer el almacén",
  "settings.refLifecycleFactsCertificationsValue":
    "Una entrada por calificación; absent con el motivo no_certifications cuando no hay ninguna, unknown con el motivo metadata_not_stored hasta que los metadatos del título se hayan guardado desde que Scryer empezó a conservarlos, o de nuevo tras una nueva coincidencia, y con el motivo metadata_unreadable cuando no se pudo leer el almacén",
  "settings.refLifecycleFactsCertificationLabelValue":
    "La etiqueta de calificación de EE. UU.; absent con el motivo no_us_certification cuando no hay ninguna, unknown con el motivo metadata_not_stored hasta que los metadatos del título se hayan guardado desde que Scryer empezó a conservarlos, o de nuevo tras una nueva coincidencia, y con el motivo metadata_unreadable cuando no se pudo leer el almacén",
  "settings.refLifecycleFactsCertificationRankValue":
    "Esa etiqueta como número, de menor a mayor; absent con el motivo no_us_certification cuando no hay etiqueta de EE. UU. y unrankable_certification cuando Scryer no la clasifica, unknown con el motivo metadata_not_stored hasta que los metadatos del título se hayan guardado desde que Scryer empezó a conservarlos, o de nuevo tras una nueva coincidencia, y con el motivo metadata_unreadable cuando no se pudo leer el almacén",
  "settings.refLifecycleFactsAwardCountValue":
    "Número de premios ganados; un cero conocido cuando no ganó ninguno, unknown con el motivo metadata_not_stored hasta que los metadatos del título se hayan guardado desde que Scryer empezó a conservarlos, o de nuevo tras una nueva coincidencia, y con el motivo metadata_unreadable cuando no se pudo leer el almacén",
  "settings.refLifecycleFactsAwardsValue":
    "Una entrada por premio ganado; una lista vacía conocida cuando no ganó ninguno, unknown con el motivo metadata_not_stored hasta que los metadatos del título se hayan guardado desde que Scryer empezó a conservarlos, o de nuevo tras una nueva coincidencia, y con el motivo metadata_unreadable cuando no se pudo leer el almacén",
  "settings.refLifecycleSectionCertifications":
    "— Una entrada por calificación en input.facts.certifications",
  "settings.refLifecycleSectionObsCertifications":
    "— Una entrada por calificación en input.observations.certifications.value",
  "settings.refLifecycleSectionAwards":
    "— Una entrada por premio ganado en input.facts.awards",
  "settings.refLifecycleSectionObsAwards":
    "— Una entrada por premio ganado en input.observations.awards.value",
  "settings.refLifecycleCertCountry":
    "País en el que se emitió la calificación",
  "settings.refLifecycleCertValue":
    "La propia calificación (por ejemplo PG-13)",
  "settings.refLifecycleCertSource": "De dónde procede la calificación",
  "settings.refLifecycleAwardName": "Nombre del premio",
  "settings.refLifecycleAwardId":
    "ID de Wikidata del premio (por ejemplo Q102427)",
  "settings.refLifecycleAwardYear":
    "Año en que se ganó el premio, cuando se conoce",
  "settings.refLifecycleAwardRecipient":
    "Quién lo ganó: el propio título o la persona que lo ganó por el título",
  "settings.refLifecycleAwardRecipientId": "ID de Wikidata del galardonado",
  "settings.refLifecycleAwardGivenTo":
    "work cuando lo ganó el título, person cuando lo ganó una persona por el título",
  "settings.refLifecycleFactsPlayCountTotalValue":
    "Reproducciones de todas las cuentas en todos los servidores multimedia activados, vinculadas o no a un usuario de Scryer, sumadas. Unknown con el motivo audience_not_read hasta que se hayan leído recientemente todas las cuentas, y con los motivos habituales de los datos de visionado siempre que esos datos sean desconocidos.",
  "settings.refLifecycleFactsWatchlistedByUserIdsValue":
    "ID de los usuarios cuyas listas de seguimiento contienen el título. Una lista de seguimiento es la lista de seguimiento propia, activada y con sesión iniciada de Plex, Trakt, TMDb o MDBList de un usuario, su lista plan-to-watch de Simkl o MyAnimeList, o su lista planning de AniList. Unknown con el motivo watchlist_not_synced mientras alguna lista de seguimiento no se haya sincronizado nunca, haya fallado la última vez, esté desactivada, esté configurada para no sincronizar o haya perdido su cuenta, y con el motivo watchlist_stale mientras alguna no se haya sincronizado recientemente.",
  "settings.refLifecycleFactsWatchlistedByUsernamesValue":
    "Nombres de usuario de los usuarios cuyas listas de seguimiento contienen el título; unknown con el motivo user_not_found cuando uno de ellos ya no existe, y con el motivo watchlist_not_synced o watchlist_stale mientras alguna lista de seguimiento no se haya sincronizado recientemente",
  "settings.refLifecycleFactsWatchlistedByAnyoneValue":
    "True cuando la lista de seguimiento de algún usuario contiene el título; unknown con el motivo watchlist_not_synced o watchlist_stale mientras alguna lista de seguimiento no se haya sincronizado recientemente",
  "settings.refLifecycleFactsWatchlistedByAnyRequesterValue":
    "True cuando la lista de seguimiento de un solicitante contiene el título; absent con el motivo title_not_requested cuando nadie lo solicitó, unknown con el motivo watchlist_not_synced o watchlist_stale mientras alguna lista de seguimiento no se haya sincronizado recientemente",
  "settings.refLifecycleFactsWatchlistAddedAtValue":
    "Marca de tiempo RFC3339 de cuándo vio Scryer por primera vez el título en alguna lista de seguimiento; absent con el motivo not_on_a_watchlist cuando ninguna lista de seguimiento lo contiene, unknown con el motivo watchlist_not_synced o watchlist_stale mientras alguna lista de seguimiento no se haya sincronizado recientemente",
  "settings.refLifecycleFactsWatchlistOriginsValue":
    "Proveedores cuyas listas de seguimiento contienen ahora el título; unknown con el motivo watchlist_not_synced o watchlist_stale mientras alguna lista de seguimiento no se haya sincronizado recientemente",
  "settings.refLifecycleFactsFavoritedByUserIdsValue":
    "ID de los usuarios que marcaron el sujeto como favorito en un servidor Jellyfin o Emby activado. Un título cuenta todos sus favoritos; un favorito de serie o de temporada cuenta para todas las temporadas y episodios de la serie; un favorito de episodio cuenta para ese episodio, su temporada y la serie. Scryer no puede leer los favoritos de Plex: unknown con el motivo favorites_unsupported cuando todos los servidores activados son Plex, y con el motivo favorite_member_unobservable mientras un usuario vinculado solo se pueda ver a través de Plex. Unknown con el motivo favorites_member_not_read mientras los favoritos de un usuario vinculado no tengan una lectura completa reciente, y con el motivo favorites_unreadable cuando no se pudieron leer los favoritos guardados. Tras una actualización, los datos de favoritos siguen siendo desconocidos hasta que el primer barrido haya leído los favoritos.",
  "settings.refLifecycleFactsFavoritedByUsernamesValue":
    "Nombres de usuario de los usuarios que marcaron el sujeto como favorito, contados como en favorited_by_user_ids; unknown con el motivo user_not_found cuando uno de ellos ya no existe, y por los mismos motivos que favorited_by_user_ids.",
  "settings.refLifecycleFactsFavoritedByAnyoneValue":
    "True cuando un favorito leído de Jellyfin o Emby cubre el sujeto, contado como en favorited_by_user_ids, esté o no la cuenta vinculada a un usuario de Scryer. False cuando todas las cuentas de todos los servidores Jellyfin y Emby activados han tenido una lectura completa reciente de sus favoritos y ninguno cubre el sujeto. Unknown con el motivo audience_favorites_not_read mientras alguna cuenta de uno de esos servidores no tenga una lectura completa reciente, con el motivo audience_favorites_unsupported mientras haya un servidor Plex activado, ya que las cuentas de Plex podrían tener favoritos que Scryer no puede leer, y con el motivo favorites_unsupported, favorite_member_unobservable o favorites_unreadable como en favorited_by_user_ids.",
  "settings.refLifecycleFactsFavoritedByAnyRequesterValue":
    "True cuando un solicitante marcó el sujeto como favorito, contado como en favorited_by_user_ids; absent con el motivo title_not_requested cuando nadie lo solicitó, unknown con el motivo requester_not_linked cuando un solicitante no tiene cuenta de servidor multimedia vinculada, con el motivo favorites_member_not_read cuando los favoritos de un solicitante no tienen una lectura completa reciente, y con el motivo favorites_unsupported, favorite_member_unobservable o favorites_unreadable como en favorited_by_user_ids.",
  "settings.refLifecycleFactsSeasonProgressValue":
    "Una entrada por temporada en el ámbito, por número de temporada. Un episodio reproducido cuenta para lo lejos que llegó un espectador, diga lo que diga su fecha de emisión; una temporada con un episodio cuya emisión no se puede determinar tiene recuentos de emitidos y vistos null. Las cifras de solicitante son las del mejor solicitante individual, y null cuando nadie solicitó el título. Unknown con el motivo requester_not_linked o requester_not_yet_swept cuando no se puede observar a un solicitante. Unknown mientras las señales de visionado estén incompletas o desactualizadas, o mientras un elemento reproducido no tenga usuario vinculado; absent con el motivo not_a_series para una película.",
  "settings.refLifecycleFactsRequesterFurthestSeasonNumberValue":
    "La temporada y el episodio más altos que cualquier solicitante ha reproducido o está reproduciendo; volver a ver un episodio anterior nunca lo reduce. Absent con el motivo title_not_requested cuando nadie solicitó el título, y con el motivo never_watched cuando ningún solicitante ha reproducido ni está reproduciendo un episodio del ámbito; unknown con el motivo requester_not_linked o requester_not_yet_swept cuando no se puede observar a un solicitante. Unknown mientras las señales de visionado estén incompletas o desactualizadas, o mientras un elemento reproducido no tenga usuario vinculado; absent con el motivo not_a_series para una película.",
  "settings.refLifecycleFactsRequesterFurthestEpisodeNumberValue":
    "El número del episodio más avanzado de requester_furthest_season_number, dentro de su temporada. Absent con el motivo title_not_requested cuando nadie solicitó el título, y con el motivo never_watched cuando ningún solicitante ha reproducido ni está reproduciendo un episodio del ámbito; unknown con el motivo requester_not_linked o requester_not_yet_swept cuando no se puede observar a un solicitante. Unknown mientras las señales de visionado estén incompletas o desactualizadas, o mientras un elemento reproducido no tenga usuario vinculado; absent con el motivo not_a_series para una película.",
  "settings.refLifecycleFactsRequesterFurthestSeasonProgressPercentValue":
    "Los episodios emitidos de la temporada más avanzada que ha reproducido el solicitante que llegó a ella, como porcentaje de los episodios emitidos de la temporada. Un episodio en reproducción mueve la temporada más avanzada, pero solo cuenta como reproducido cuando un barrido ha registrado la reproducción. Unknown con el motivo episode_air_date_unresolved cuando esa temporada tiene un episodio cuya emisión no se puede determinar. Absent con el motivo title_not_requested cuando nadie solicitó el título, y con el motivo never_watched cuando ningún solicitante ha reproducido ni está reproduciendo un episodio del ámbito; unknown con el motivo requester_not_linked o requester_not_yet_swept cuando no se puede observar a un solicitante. Unknown mientras las señales de visionado estén incompletas o desactualizadas, o mientras un elemento reproducido no tenga usuario vinculado; absent con el motivo not_a_series para una película.",
  "settings.refLifecycleFactsRequesterLastWatchedSeasonNumberValue":
    "La temporada de la reproducción más reciente de un solicitante, incluido un episodio que se esté reproduciendo. Unknown con el motivo episode_play_time_missing cuando una de sus reproducciones no tiene hora. Absent con el motivo title_not_requested cuando nadie solicitó el título, y con el motivo never_watched cuando ningún solicitante ha reproducido ni está reproduciendo un episodio del ámbito; unknown con el motivo requester_not_linked o requester_not_yet_swept cuando no se puede observar a un solicitante. Unknown mientras las señales de visionado estén incompletas o desactualizadas, o mientras un elemento reproducido no tenga usuario vinculado; absent con el motivo not_a_series para una película.",
  "settings.refLifecycleFactsRequesterLastWatchedEpisodeNumberValue":
    "El número de episodio de la reproducción más reciente de un solicitante, incluido un episodio que se esté reproduciendo, dentro de su temporada. Unknown con el motivo episode_play_time_missing cuando una de sus reproducciones no tiene hora. Absent con el motivo title_not_requested cuando nadie solicitó el título, y con el motivo never_watched cuando ningún solicitante ha reproducido ni está reproduciendo un episodio del ámbito; unknown con el motivo requester_not_linked o requester_not_yet_swept cuando no se puede observar a un solicitante. Unknown mientras las señales de visionado estén incompletas o desactualizadas, o mientras un elemento reproducido no tenga usuario vinculado; absent con el motivo not_a_series para una película.",
  "settings.refLifecycleFactsWatchProgressByUserValue":
    "Una entrada por usuario vinculado que reprodujo un episodio del ámbito, por id de usuario. Unknown con el motivo user_not_found cuando uno de ellos ya no existe. Unknown mientras las señales de visionado estén incompletas o desactualizadas, o mientras un elemento reproducido no tenga usuario vinculado; absent con el motivo not_a_series para una película.",
  "settings.refLifecycleFileAudioLanguages":
    "Idiomas de audio presentes en el archivo",
  "settings.refLifecycleFileSubtitleLanguages":
    "Idiomas de subtítulos presentes en el archivo",
  "settings.refLifecycleFileAddedAt":
    "Marca de tiempo RFC3339 en que se añadió el archivo",
  "settings.refLifecycleFactsSeriesMovies":
    "Películas vinculadas a la cronología de esta serie, cada una con sus propias etiquetas. Solo presente para series: la clave falta por completo para un sujeto de película y es una lista vacía conocida para una serie sin películas vinculadas. add_tags y remove_tags nunca las escriben; actúan sobre el título del sujeto.",
  "settings.refLifecycleFactsSeriesMoviesValue":
    "Una entrada por película vinculada; consulta input.observations.series_movies.value[] más abajo",
  "settings.refLifecycleSectionSeriesMovies":
    "— Una entrada por película vinculada en input.facts.series_movies",
  "settings.refLifecycleSectionObsSeriesMovies":
    "— Una entrada por película vinculada en input.observations.series_movies.value",
  "settings.refLifecycleSeriesMovieLinkId":
    "Identificador del vínculo serie-película",
  "settings.refLifecycleSeriesMovieName": "Título de la película vinculada",
  "settings.refLifecycleSeriesMovieYear":
    "Año de estreno de la película vinculada, cuando se conoce",
  "settings.refLifecycleSeriesMovieMonitored":
    "Si la adquisición está activada para esta película vinculada",
  "settings.refLifecycleSeriesMovieHasFile":
    "Si esta película vinculada tiene un archivo en el disco",
  "settings.refLifecycleSeriesMovieTags":
    "Etiquetas definidas por el usuario en esta película vinculada, del mismo registro que las etiquetas de títulos. Una película de serie lleva sus propias etiquetas; no hereda las de la serie.",
  "settings.ruleBuilderModeLabel": "Editor",
  "settings.ruleBuilderModeSimple": "Sencillo",
  "settings.ruleBuilderUnavailable":
    "El código de esta regla se editó a mano o no procede del editor sencillo, así que solo se puede editar como Rego.",
  "settings.ruleBuilderEditAsRego": "Editar como Rego",
  "settings.ruleBuilderEditAsRegoTitle": "¿Editar esta regla como Rego?",
  "settings.ruleBuilderEditAsRegoIntro":
    "Una vez que edites el código, debe seguir siendo una regla avanzada y ya no se podrá abrir en el modo Sencillo, ni siquiera después de guardarla.",
  "settings.ruleBuilderIncomplete":
    "Hay opciones sin terminar. Corrige los elementos marcados en el editor y guarda.",
  "settings.ruleBuilderConditions": "Condiciones",
  "settings.ruleBuilderJoinAll": "Se cumplen todas las condiciones",
  "settings.ruleBuilderJoinAny": "Se cumple alguna condición",
  "settings.ruleBuilderAddCondition": "Añadir condición",
  "settings.ruleBuilderActionSubject": "Actúa sobre",
  "settings.ruleBuilderAction": "Acción",
  "settings.ruleBuilderActionPlaceholder": "Elige una acción",
  "settings.ruleBuilderActionConditions": "Solo cuando",
  "settings.ruleBuilderActionConditionsHelp":
    "Esta acción solo se ejecuta cuando también se cumplen estas condiciones, además de las de la regla. Las demás acciones no se ven afectadas.",
  "settings.ruleBuilderAddActionCondition":
    "Añadir una condición solo para esta acción",
  "settings.ruleBuilderAddAction": "Añadir acción",
  "settings.ruleBuilderProblemActionRequired": "Elige una acción.",
  "settings.ruleBuilderFact": "Dato",
  "settings.ruleBuilderFactPlaceholder": "Elige un dato",
  "settings.ruleBuilderOperator": "Comparación",
  "settings.ruleBuilderValue": "Valor",
  "settings.ruleBuilderDays": "Días",
  "settings.lifecycleBuilderActionsHelp":
    "Las acciones se ejecutan en el orden indicado. Las acciones que no se pueden combinar se desactivan en cuanto se elige una incompatible.",
  "settings.ruleBuilderOutputConflict": "No se puede combinar con {{outputs}}.",
  "settings.ruleBuilderQualityProfilePlaceholder": "Elige un perfil de calidad",
  "settings.ruleBuilderUserPlaceholder": "Elige un usuario",
  "settings.ruleBuilderListPlaceholder": "Elige una lista",
  "settings.lifecycleBuilderLibraryPlaceholder": "Elige una biblioteca",
  "settings.lifecycleBuilderRootPlaceholder": "Elige una carpeta raíz",
  "settings.ruleBuilderTagsPlaceholder": "Elige etiquetas",
  "settings.ruleBuilderNoTags": "Aún no se ha creado ninguna etiqueta.",
  "settings.ruleBuilderOpIsTrue": "es verdadero",
  "settings.ruleBuilderOpIsFalse": "es falso",
  "settings.ruleBuilderOpEquals": "es igual a",
  "settings.ruleBuilderOpNotEquals": "no es igual a",
  "settings.ruleBuilderOpGreaterThan": "es mayor que",
  "settings.ruleBuilderOpGreaterOrEqual": "es como mínimo",
  "settings.ruleBuilderOpLessThan": "es menor que",
  "settings.ruleBuilderOpLessOrEqual": "es como máximo",
  "settings.ruleBuilderOpContains": "contiene",
  "settings.ruleBuilderOpNotContains": "no contiene",
  "settings.ruleBuilderOpIsEmpty": "está vacío",
  "settings.ruleBuilderOpIsNotEmpty": "no está vacío",
  "settings.ruleBuilderOpMoreThanDaysAgo": "fue hace más de N días",
  "settings.ruleBuilderOpLessThanDaysAgo": "fue hace menos de N días",
  "settings.ruleBuilderOpHasValue": "tiene valor",
  "settings.ruleBuilderOpHasNoValue": "no tiene valor",
  "settings.ruleBuilderProblemNoConditions": "Añade al menos una condición.",
  "settings.ruleBuilderOpIsOneOf": "es uno de",
  "settings.ruleBuilderOpIsNotOneOf": "no es uno de",
  "settings.ruleBuilderOpContainsAny": "contiene alguno de",
  "settings.ruleBuilderOpContainsNone": "no contiene ninguno de",
  "settings.ruleBuilderValues": "Valores",
  "settings.ruleBuilderValuesPerLine": "Un valor por línea",
  "settings.ruleBuilderProblemNoOutputs": "Elige al menos un resultado.",
  "settings.ruleBuilderProblemFactRequired": "Elige un dato.",
  "settings.ruleBuilderProblemFactUnknown":
    "Este dato no está disponible para esta regla.",
  "settings.ruleBuilderProblemOperatorInvalid":
    "Elige una comparación para este dato.",
  "settings.ruleBuilderProblemValueRequired": "Introduce un valor.",
  "settings.ruleBuilderProblemValueNotNumber": "Introduce un número.",
  "settings.ruleBuilderProblemValueNotDays":
    "Introduce un número entero de días, hasta 100000.",
  "settings.ruleBuilderProblemValueUnrepresentable":
    "Este valor contiene caracteres que una regla no puede contener.",
  "settings.ruleBuilderProblemValueDuplicate":
    "Cada entrada solo se puede indicar una vez.",
  "settings.ruleBuilderProblemOutputNotInScope":
    "Esta opción no está disponible para esta regla.",
  "settings.ruleBuilderProblemOutputsConflict":
    "Esta opción no se puede combinar con otra opción elegida.",
  "settings.ruleBuilderProblemOutputRequired": "Elige una de: {{outputs}}.",
  "settings.ruleBuilderProblemValueNotWhole": "Introduce un número entero.",
  "settings.ruleBuilderProblemValueOutOfRange":
    "Este número está fuera del rango permitido.",
  "settings.ruleBuilderProblemValueNotOffered":
    "Elige uno de los valores ofrecidos.",
  "settings.ruleBuilderProblemValueInvalid":
    "Este valor tiene caracteres que no se permiten aquí.",
  "settings.ruleBuilderProblemValueTooLong": "Este valor es demasiado largo.",
  "settings.ruleBuilderProblemValueTooMany":
    "Esta lista tiene demasiadas entradas.",
  "settings.ruleBuilderProblemOutputUnknown":
    "Esta regla nombra una opción que esta versión no conoce.",
  "settings.ruleBuilderProblemOutputNeedsOther":
    "Esta opción también necesita {{outputs}}.",
  "settings.ruleBuilderProblemValueNotInCatalog":
    "Ya no se ofrece: {{values}}. La regla lo conserva hasta que elijas otro.",
  "settings.ruleBuilderSchemaLoading":
    "Cargando el editor sencillo. Mientras tanto, el editor Rego funciona.",
  "settings.ruleBuilderSchemaFailed":
    "No se pudo cargar el editor sencillo. Edita la regla como Rego o vuelve a abrir la página para intentarlo de nuevo.",
  "settings.scoringBuilderOutputs": "Puntuación",
  "settings.scoringBuilderOutputsHelp":
    "Elige una: sumar puntos a la puntuación del lanzamiento o bloquear el lanzamiento. El código da nombre a la entrada de puntuación en las trazas de decisión.",
  "settings.scoringBuilderAdjustScore": "Ajustar puntuación",
  "settings.scoringBuilderBlock": "Bloquear lanzamiento",
  "settings.scoringBuilderCode": "Código",
  "settings.scoringBuilderCodePlaceholder": "example_code",
  "settings.scoringBuilderPoints": "Puntos",
  "settings.requestBuilderOutputs": "Decisión y cambios",
  "settings.requestBuilderOutputsHelp":
    "Elige como máximo un voto: aprobar, denegar o retener para revisión. Una regla también puede cambiar lo que escribe una aprobación, añadir etiquetas o enviar una notificación, con o sin voto. Los códigos de motivo pueden acompañar a cualquiera de ellos.",
  "settings.requestBuilderMonitorPlaceholder": "Elige la monitorización",
  "settings.requestBuilderLanguagesPlaceholder": "Elige idiomas",
  "settings.requestDeclaredActionsTitle": "Qué puede hacer esta regla",
  "settings.requestDeclaredActionsNone": "Nada declarado",
  "settings.requestRuleWarningsTitle": "Advertencias",
  "settings.requestRuleWarningLocation": "Línea {{line}}, columna {{column}}:",
  "settings.requestBuilderOriginManual": "Solicitado a mano",
  "settings.requestBuilderOriginPublicList": "De una lista pública",
  "settings.requestBuilderOriginPersonalList": "De una lista personal",
  "settings.lifecycleDeclaredActionsNone": "Sin acciones",
  "settings.lifecycleDecidedActionsNone": "Sin acciones",
  "settings.lifecycleRuleWarningsTitle": "Advertencias",
  "settings.lifecycleRuleWarningLocation":
    "Línea {{line}}, columna {{column}}:",
  "settings.refLifecycleOutputFlagHeads":
    "Las acciones sin valor son booleanas: defínelas con if y la acción se aplica cuando el cuerpo se cumple. Para el título: unmonitor, monitor, search, fetch_subtitles, delete_files y delete_title. Para una temporada de una serie: monitor_season, unmonitor_season, delete_season_files y fetch_season_subtitles. Para un episodio: monitor_episode, unmonitor_episode, delete_episode_files y fetch_episode_subtitles.",
  "settings.refLifecycleOutputValueHeads":
    "Las acciones con valor asignan un literal con :=. set_quality_profile, move_to_library, move_to_root, notify, notify_season y notify_episode reciben una cadena; add_tags y remove_tags reciben una lista de cadenas. Una cadena else puede elegir entre literales; un valor calculado se rechaza.",
  "settings.refLifecycleOutputHelpers":
    "Cualquier otro nombre de regla es una regla auxiliar tuya. Solo tiene efecto cuando la usa una acción, unknown o reasons.",
  "settings.refLifecycleActionsTitle": "Acciones",
  "settings.refLifecycleActionsOrder":
    "Scryer aplica las acciones de un sujeto en este orden, sea cual sea el orden en que las lista el código: {{order}}.",
  "settings.refLifecycleActionsDaysSince":
    "days_since(timestamp) devuelve los días completos entre una marca de tiempo RFC3339 y la hora de evaluación, así que days_since(input.facts.added_at) > 180 significa añadido hace más de 180 días.",
  "settings.refLifecycleActionsNotify":
    "notify envía su mensaje una vez, después de que las demás acciones de la regla hayan cambiado algo de verdad, o de inmediato cuando notify es la única acción de la regla. No se envía nada cuando todas las acciones ya estaban aplicadas. Las vistas previas y las simulaciones nunca lo envían.",
  "settings.refLifecycleActionsConflicts":
    "Las acciones en conflicto quedan retenidas con un motivo en lugar de aplicar cualquiera de ellas. Eso abarca un mismo sujeto, como monitor con unmonitor o la misma etiqueta añadida y quitada, y también un título frente a sus temporadas o episodios y una temporada frente a sus episodios, como monitorizar una serie mientras se eliminan los archivos de una de sus temporadas.",
  "settings.refLifecycleTagActionsTitle": "Acciones de etiquetas",
  "settings.refLifecycleTagActionsNote":
    "add_tags y remove_tags escriben etiquetas de usuario en el título que coincide. Cada etiqueta tiene que existir en el registro de etiquetas que mantiene un administrador en Ajustes, y las etiquetas se guardan en minúsculas: una regla que nombre una etiqueta eliminada después queda retenida con tag_not_defined en lugar de escribirla.",
  "settings.refLifecycleTagOscillationNote":
    "Dos reglas que escriben el cambio opuesto para la misma etiqueta en el mismo título retienen ambos candidatos con tag_patch_conflict en lugar de dejar que gane la última que se ejecutó. Una regla que añade una etiqueta y otra que la quita en una ejecución posterior no se detectan así: es un error de diseño que hace que la etiqueta cambie de un lado a otro para siempre, así que limita el ámbito de ambas para que no puedan coincidir a la vez.",
  "settings.lifecycleTemplateGallery": "Plantillas iniciales",
  "settings.lifecycleTemplateApply": "Usar plantilla",
  "settings.lifecycleTemplateFacetMovie": "Películas",
  "settings.lifecycleTemplateFacetShow": "Series",
  "settings.lifecycleTemplateGraceBadge": "Gracia de {{count}} días",
  "settings.lifecycleTemplateNoGraceBadge": "Sin periodo de gracia",
  "settings.lifecycleTemplateNeedsProfileBadge": "Indica un perfil de destino",
  "settings.lifecycleTemplateDeadWantedTitle": "Entradas deseadas muertas",
  "settings.lifecycleTemplateDeadWantedDescription":
    "Títulos que sigues monitorizando para los que nunca llegó ningún archivo. Los datos son valores simples, así que un título cuya monitorización o estado de archivos Scryer no puede ver queda retenido en lugar de coincidir. Tras un periodo de gracia de 30 días, se deja de monitorizar el ámbito y no se toca lo que ya esté en el disco.",
  "settings.lifecycleTemplateLibraryAgingTitle":
    "Envejecimiento de la biblioteca",
  "settings.lifecycleTemplateLibraryAgingDescription":
    'Precaución: esta plantilla elimina el título y sus archivos. Todo lo que tenga un archivo caduca salvo que lleve la etiqueta "keep". Primero transcurre un periodo de gracia de 180 días, y los controles de la instancia y el armado propio de esta regla aún tienen que coincidir antes de quitar nada.',
  "settings.lifecycleTemplateAddedLongAgoTitle": "Añadido hace más de 180 días",
  "settings.lifecycleTemplateAddedLongAgoDescription":
    "Coincide con títulos añadidos hace más de 180 días. Se deja de monitorizar el ámbito y los archivos se quedan. Un título sin fecha de adición registrada no coincide.",
  "settings.lifecycleTemplateOversizedTitle": "Lanzamientos demasiado grandes",
  "settings.lifecycleTemplateOversizedDescription":
    'Títulos cuyos archivos suman más de 40 GB. Pasa el título a un perfil de calidad concreto y vuelve a buscar. Sustituye el marcador "Compact 1080p" por uno de tus perfiles antes de guardar.',
  "settings.lifecycleTemplateFourKPurgeTitle": "Purga de 4K",
  "settings.lifecycleTemplateFourKPurgeDescription":
    'Cualquier título que tenga un archivo 2160p. Tras un periodo de gracia de 7 días, pasa a un perfil de calidad concreto y vuelve a buscar. Sustituye el marcador "Compact 1080p" del código por uno de tus perfiles antes de guardar.',
  "settings.lifecycleTemplateRequestedExpiryTitle":
    "Caducidad del contenido solicitado",
  "settings.lifecycleTemplateRequestedExpiryDescription":
    'Precaución: esta plantilla elimina el título y sus archivos. Los títulos que llegaron por una solicitud caducan a los 120 días salvo que lleven la etiqueta "keep".',
  "settings.lifecycleTemplateDepartedRequesterTitle": "Solicitante que se fue",
  "settings.lifecycleTemplateDepartedRequesterDescription":
    'Precaución: esta plantilla elimina el título y sus archivos. Coincide con títulos solicitados por un usuario concreto: cambia el marcador "departed-user" por el nombre de usuario que quieras antes de guardar, o no coincidirá con nada.',
  "settings.lifecycleTemplateSystemAddedTitle":
    "Limpieza de lo añadido por el sistema",
  "settings.lifecycleTemplateSystemAddedDescription":
    "Títulos que descubrió un escaneo en lugar de añadirlos una persona, y que tienen un archivo. A los 60 días se deja de monitorizar el ámbito y los archivos se quedan donde están.",
  "settings.lifecycleTemplateWatchedRequestedTitle":
    "Visto por todos los que lo pidieron",
  "settings.lifecycleTemplateWatchedRequestedDescription":
    "Precaución: esta plantilla elimina el título y sus archivos. Coincide con películas solicitadas que todos sus solicitantes ya han reproducido, tras un periodo de gracia de 30 días. Solo películas: Scryer registra las reproducciones por película y por episodio, nunca por serie, así que una serie queda retenida en lugar de coincidir. También queda retenida siempre que un solicitante no tenga cuenta de servidor multimedia vinculada o que la última sincronización de señales tenga más de 48 horas: una imagen parcial de lo visto no es prueba suficiente para eliminar.",
  "settings.lifecycleTemplateExpiredLeasesTitle":
    "Concesiones de solicitud vencidas",
  "settings.lifecycleTemplateExpiredLeasesDescription":
    "Precaución: esta plantilla elimina el título y sus archivos. Coincide con títulos cuyas concesiones de solicitud han vencido todas, tras un periodo de gracia de 7 días. Una concesión que aún no ha empezado (el título no se ha importado) no se toca, y tampoco un título que nunca tuvo concesión.",
  "settings.lifecycleTemplateNoProfileTitle": "Sin perfil de calidad",
  "settings.lifecycleTemplateNoProfileDescription":
    "Títulos sin perfil de calidad asignado. Añade la etiqueta needs-review para que una persona elija un perfil; no cambia nada más.",
  "settings.lifecycleTemplateNewestEpisodesTitle":
    "Conservar los 3 episodios descargados más recientes",
  "settings.lifecycleTemplateNewestEpisodesDescription":
    "Precaución: esta plantilla de ámbito de episodio deja de monitorizar y elimina los episodios descargados que, por fecha de emisión, son más antiguos que los tres más recientes. Los especiales, los episodios futuros, los archivos que faltan y las fechas sin resolver no reciben posición, así que no coinciden. Los episodios protegidos siguen ocupando los huecos de los tres más recientes.",
  "settings.lifecycleTemplateNewestSeasonsTitle":
    "Conservar las 2 temporadas descargadas más recientes",
  "settings.lifecycleTemplateNewestSeasonsDescription":
    "Precaución: esta plantilla de ámbito de temporada deja de monitorizar y elimina los archivos de las temporadas más antiguas que las dos más recientes, según el episodio descargado apto más reciente de cada temporada. Los especiales, los episodios futuros, los archivos que faltan y las fechas sin resolver no reciben posición; las temporadas protegidas siguen ocupando huecos.",
  "settings.lifecycleTemplateLeftEveryListTitle": "Salió de todas las listas",
  "settings.lifecycleTemplateLeftEveryListDescription":
    "Títulos que han quitado todas las listas, públicas o personales, una vez gestionada cada salida y cuando la última tiene más de 30 días. Se deja de monitorizar el ámbito y los archivos se quedan donde están.",
  "settings.lifecycleTemplateListAddedUnwatchedTitle":
    "Añadido por una lista y nunca visto",
  "settings.lifecycleTemplateListAddedUnwatchedDescription":
    "Añade la etiqueta needs-review a los títulos que una lista añadió hace más de 90 días y que nadie ha reproducido. Queda retenido siempre que la imagen de lo visto esté incompleta. No se elimina nada.",
  "settings.lifecycleTemplateRollingSeasonsTitle":
    "Siguiente temporada cuando un solicitante llega al 80 %",
  "settings.lifecycleTemplateRollingSeasonsDescription":
    "Monitoriza una temporada cuando un solicitante ha llegado al 80 % de los episodios emitidos de la temporada anterior, como el episodio 8 de 10, lo que también la busca. Esto ocurre en unos 15 minutos desde que el solicitante empieza ese episodio. Solicita solo la primera temporada y cada una de las siguientes llegará a medida que se vea. Una temporada que el solicitante ya haya terminado no se toca. Queda retenido siempre que la imagen de lo visto esté incompleta. No se elimina nada.",
  "settings.lifecycleTemplatePulsarrPilotRollingTitle":
    "Pulsarr: Pilot Rolling",
  "settings.lifecycleTemplatePulsarrPilotRollingDescription":
    "Para series añadidas con el tipo de monitorización Episodio piloto. En cuanto cualquier espectador empieza el piloto, se monitoriza el resto de la temporada 1, y cada temporada posterior se monitoriza cuando cualquier espectador está a dos episodios del final de la temporada anterior. Monitorizar una temporada también la busca. Esto ocurre en unos 15 minutos desde que empieza ese episodio. Una temporada que alguien ya haya terminado no se toca. Queda retenido siempre que la imagen de lo visto esté incompleta. No se elimina nada.",
  "settings.lifecycleTemplatePulsarrFirstSeasonRollingTitle":
    "Pulsarr: First Season Rolling",
  "settings.lifecycleTemplatePulsarrFirstSeasonRollingDescription":
    "Para series añadidas con el tipo de monitorización Primera temporada. Cada temporada posterior se monitoriza cuando cualquier espectador está a dos episodios del final de la temporada anterior, lo que también la busca. Esto ocurre en unos 15 minutos desde que empieza ese episodio. Una temporada que ya esté totalmente monitorizada, o que alguien ya haya terminado, no se toca. Queda retenido siempre que la imagen de lo visto esté incompleta. No se elimina nada.",
  "settings.lifecycleTemplatePulsarrAllSeasonPilotRollingTitle":
    "Pulsarr: All Season Pilot Rolling",
  "settings.lifecycleTemplatePulsarrAllSeasonPilotRollingDescription":
    "Para series añadidas con el tipo de monitorización Primer episodio de cada temporada. En cuanto cualquier espectador empieza el primer episodio de una temporada, se monitoriza el resto de esa temporada, lo que también la busca. Esto ocurre en unos 15 minutos desde que empieza ese episodio. Una temporada que alguien ya haya terminado no se toca. Queda retenido siempre que la imagen de lo visto esté incompleta. No se elimina nada.",
  "lists.providerSettings.heading": "Ajustes del proveedor",
  "lists.providerSettings.copy":
    "Compartidos por todas las listas de este proveedor en este servidor.",
  "lists.providerSettings.required": "Obligatorio",
  "lists.providerSettings.secretStored": "Guardado",
  "lists.providerSettings.secretEmpty": "Sin definir",
  "lists.providerSettings.secretPlaceholder":
    "Déjalo en blanco para conservar el valor guardado",
  "lists.providerSettings.clearSecret": "Borrar",
  "lists.providerSettings.keepSecret": "Conservar",
  "lists.providerSettings.save": "Guardar ajustes",
  "lists.providerSettings.saved": "Ajustes del proveedor guardados.",
  "title.listProvenance.added": "Añadido por la lista {{name}}",
  "title.listProvenance.left": "Salió de la lista {{name}}",
  "script.editor.jobNamePlaceholder": "p. ej. Limpieza nocturna",
  "script.editor.inline": "En línea",
  "script.editor.interpreter": "Intérprete",
  "script.editor.interpreterHelp":
    "El intérprete que ejecuta el script. Define las rutas de los intérpretes en Ajustes > Scripts.",
  "script.editor.format": "Formatear sangría",
  "script.editor.formatHelp":
    "Vuelve a sangrar el script según el lenguaje seleccionado (Mayús+Alt+F).",
  "script.editor.assistanceHint":
    "Ctrl+Espacio: sugerencias · Tab: sangrar · Mayús+Alt+F: formatear sangría",
  "script.editor.injectedVariable": "Variable de entorno de Scryer",
  "script.editor.snippet": "Fragmento del lenguaje",
  "script.editor.env.SCRYER_METADATA":
    "Metadatos JSON que describen esta importación o tarea programada. Léelos del entorno y analízalos como JSON.",
  "script.editor.env.SCRYER_EVENT":
    "El evento que inició el script: post_import o scheduled_job.",
  "script.editor.env.SCRYER_FILE_PATH":
    "Ruta completa del archivo multimedia importado.",
  "script.editor.env.SCRYER_FACET":
    "La categoría de contenido del título importado: movie, series o anime.",
  "script.editor.env.SCRYER_TITLE_NAME": "Nombre del título importado.",
  "script.editor.env.SCRYER_TITLE_ID":
    "Identificador de Scryer del título importado.",
  "script.editor.env.SCRYER_JOB_ID":
    "Identificador de Scryer de la tarea programada.",
  "script.editor.env.SCRYER_JOB_NAME": "Nombre de la tarea programada.",
  "script.editor.env.SCRYER_RUN_ID":
    "Identificador de esta ejecución de la tarea programada.",
  "script.editor.env.SCRYER_TRIGGER_SOURCE":
    "Cómo se inició esta ejecución de la tarea, por ejemplo manual, startup o schedule.",
  "script.editor.inlineHelp":
    "El script se ejecuta con el lenguaje seleccionado arriba.",
  "script.editor.filePathHelp":
    "Ruta absoluta de un script en el host de Scryer.",
  "script.editor.selectFile": "Seleccionar archivo de script",
  "script.editor.fileRequired":
    "Selecciona un archivo de script antes de guardar.",
  "script.editor.required": "Se requieren un nombre y un script.",
  "script.editor.schedule": "Programación",
  "script.language.shell": "Shell",
  "script.language.python": "Python",
  "script.language.powershell": "PowerShell",
  "script.language.batch": "Batch",
  "script.language.go": "Go",
  "script.output.filter": "Flujo de salida",
  "script.output.filter.combined": "Combinado",
  "script.output.filter.stdout": "Stdout",
  "script.output.filter.stderr": "Stderr",
  "script.output.stream.stdout": "stdout",
  "script.output.stream.stderr": "stderr",
  "script.schedule.kind": "Se ejecuta",
  "script.schedule.kind.manual": "Manual",
  "script.schedule.kind.interval": "Intervalo",
  "script.schedule.kind.daily": "Diaria",
  "script.schedule.kind.weekly": "Semanal",
  "script.schedule.kind.cron": "Cron",
  "script.schedule.runOnStartup": "Ejecutar también cuando se inicia Scryer",
  "script.schedule.manualHelp":
    "La tarea solo se ejecuta cuando eliges Ejecutar ahora.",
  "script.schedule.every": "Cada",
  "script.schedule.unit": "Unidad",
  "script.schedule.unit.minutes": "Minutos",
  "script.schedule.unit.hours": "Horas",
  "script.schedule.unit.days": "Días",
  "script.schedule.minimumInterval": "El intervalo más corto es de un minuto.",
  "script.schedule.time": "Hora",
  "script.schedule.days": "Días",
  "script.schedule.day.monday": "lun",
  "script.schedule.day.tuesday": "mar",
  "script.schedule.day.wednesday": "mié",
  "script.schedule.day.thursday": "jue",
  "script.schedule.day.friday": "vie",
  "script.schedule.day.saturday": "sáb",
  "script.schedule.day.sunday": "dom",
  "script.schedule.cronExpression": "Expresión cron",
  "script.schedule.cronHelp":
    "Cinco campos: minuto, hora, día del mes, mes, día de la semana.",
  "script.schedule.cronUnreadable": "Esta expresión no se puede describir.",
  "script.schedule.invalid": "Programación no válida",
  "script.schedule.nextRuns": "Próximas ejecuciones",
  "script.schedule.describe.everySeconds": "Cada {{count}} segundos",
  "script.schedule.describe.everyMinute": "Cada minuto",
  "script.schedule.describe.everyMinutes": "Cada {{count}} minutos",
  "script.schedule.describe.everyHour": "Cada hora",
  "script.schedule.describe.everyHours": "Cada {{count}} horas",
  "script.schedule.describe.everyDay": "Cada día",
  "script.schedule.describe.everyDays": "Cada {{count}} días",
  "script.schedule.describe.daily": "Cada día a las {{time}}",
  "script.schedule.describe.weekly": "{{days}} a las {{time}}",
  "settings.scriptInterpreters.title": "Intérpretes de scripts",
  "settings.scriptInterpreters.description":
    "Programas que usa Scryer para ejecutar los scripts escritos en cada lenguaje. Deja un campo vacío para usar el programa que se encuentre en el PATH.",
  "settings.scriptInterpreters.python": "Python",
  "settings.scriptInterpreters.powershell": "PowerShell",
  "settings.scriptInterpreters.batch": "Batch",
  "settings.scriptInterpreters.go": "Go",
  "settings.scriptInterpreters.containerHelp":
    "La imagen de contenedor de Scryer no incluye intérpretes. Instala los que necesites y apunta estas rutas a ellos.",
  "settings.scriptInterpreters.powershellHelp":
    "Los scripts de PowerShell se ejecutan con pwsh, que es PowerShell 7.",
  "settings.scriptInterpreters.saved": "Rutas de intérpretes guardadas",
  "lists.tab.personal": "Personal",
  "lists.accounts.heading": "Tus cuentas",
  "lists.accounts.copy":
    "Conecta una cuenta para seguir tus listas privadas y de seguimiento. Solo tú puedes ver tus cuentas y listas personales.",
  "lists.accounts.connect": "Conectar",
  "lists.accounts.installProviders":
    "Instala y activa abajo un proveedor de listas personales y luego conecta tu cuenta aquí.",
  "lists.plugins.heading": "Plugins de proveedores de listas",
  "lists.accounts.askForProviders":
    "Pide a un administrador que instale y active un plugin de proveedor de listas para que puedas conectar tu cuenta y seguir listas privadas o listas de seguimiento.",
  "profile.listAccounts": "Cuentas de listas personales",
  "profile.mediaServerAccounts": "Cuentas de servidores multimedia",
  "lists.accounts.connected": "Conectada",
  "lists.accounts.reconnect": "Reconectar",
  "lists.accounts.connectAnother": "Conectar otra cuenta",
  "lists.accounts.connectAnotherHint":
    "El proveedor conecta la cuenta que tenga la sesión iniciada allí. Para añadir otra distinta, inicia sesión con ella en la ventana del proveedor.",
  "lists.accounts.notConnected": "No conectada",
  "lists.accounts.needsReconnect": "Hay que volver a conectarla",
  "lists.accounts.waiting":
    "Completa la autorización en la ventana del proveedor. La aprobación se comprueba automáticamente.",
  "lists.accounts.key.checking": "Comprobando la clave con el proveedor…",
  "lists.accounts.key.where": "Dónde encontrarla",
  "lists.accounts.key.private":
    "Tu clave se guarda cifrada en este servidor, solo se usa para tus propias listas y nunca se vuelve a mostrar.",
  "lists.accounts.key.replace":
    "Guardar una clave nueva sustituye la guardada para esta cuenta.",
  "lists.accounts.key.approval":
    "Cuando se acepte la clave, se abre una ventana del proveedor para que apruebes la conexión.",
  "lists.accounts.key.missing": "Introduce primero tu clave.",
  "lists.accounts.linkFailed":
    "No se pudo conectar la cuenta. Inicia de nuevo la conexión.",
  "lists.accounts.pollRetrying":
    "No se pudo comprobar la autorización ahora. Se seguirá intentando hasta que caduque la sesión.",
  "lists.accounts.originNotAllowed":
    "No se pueden conectar cuentas desde esta dirección. Si se accede a Scryer a través de un puerto de contenedor publicado, un proxy inverso o un nombre de host, pide a un administrador que configure la URL pública de Scryer; si no, abre Scryer en localhost o en la dirección en la que escucha.",
  "lists.accounts.linkExpired":
    "Esta sesión de conexión ha caducado. Inicia otra desde Listas.",
  "lists.accounts.popupBlocked":
    "Permite las ventanas emergentes para aprobar esta cuenta y vuelve a conectar.",
  "lists.accounts.finishing": "Completando la conexión de tu cuenta…",
  "lists.accounts.linked": "Cuenta conectada.",
  "lists.accounts.returnToLists": "Volver a tus listas personales",
  "lists.accounts.unlink": "Desvincular cuenta",
  "lists.accounts.confirmUnlink": "Confirmar desvinculación",
  "lists.accounts.unlinkHelp":
    "Desvincular elimina las suscripciones de esta cuenta. Los archivos de tu biblioteca se conservan.",
  "lists.accounts.unlinked": "Cuenta desvinculada.",
  "lists.providerApps.heading": "OAuth personalizado",
  "lists.providerApps.copy":
    "Las aplicaciones del proyecto funcionan sin registro. Puedes registrar tu propia aplicación de Trakt, AniList o MyAnimeList para conectar directamente desde esta instancia.",
  "lists.providerApps.simklDefault":
    "Simkl utiliza la aplicación del proyecto.",
  "lists.providerApps.useOwn": "Usar tu propia aplicación",
  "lists.providerApps.clientId": "ID de cliente",
  "lists.providerApps.clientSecret": "Secreto de cliente",
  "lists.providerApps.traktSecretHint":
    "Opcional para Trakt. Trakt inicia la sesión de los miembros con PKCE; solo las apps antiguas de Trakt necesitan un secreto.",
  "lists.providerApps.redirectUri": "URI de redirección",
  "lists.providerApps.redirectHelp":
    "Registra la URL /lists/oauth/callback de esta instancia con el proveedor. Deja el secreto vacío para conservar el valor guardado.",
  "episodeAssign.action": "Reasignar",
  "episodeAssign.dialogTitle": "Asignar a episodio",
  "episodeAssign.dialogDescription":
    "Elige el episodio al que pertenece {{name}}. Scryer cambia el nombre del archivo para ese episodio y lo mueve a su lugar.",
  "episodeAssign.pendingDescription":
    "Scryer no pudo determinar qué episodio es {{name}}. Elige el episodio y Scryer lo importará allí.",
  "episodeAssign.unnamed": "este archivo",
  "episodeAssign.targetLabel": "Episodio",
  "episodeAssign.loadingEpisodes": "Cargando episodios…",
  "episodeAssign.loadFailed": "No se pudieron cargar los episodios.",
  "episodeAssign.unchanged": "El archivo ya está asignado a este episodio.",
  "episodeAssign.apply": "Asignar y renombrar",
  "episodeAssign.originalReleaseName": "Nombre original del lanzamiento",
  "episodeAssign.applying": "Asignando…",
  "episodeAssign.replaceTitle": "Este episodio ya tiene un archivo",
  "episodeAssign.replaceDescription":
    "Al asignar este archivo pasa a ser el archivo principal del episodio. El archivo actual permanece en el disco como archivo adicional.",
  "episodeAssign.replaceApply": "Reemplazar y asignar",
  "episodeAssign.success": "Archivo asignado y renombrado.",
  "episodeAssign.failed": "No se pudo asignar el archivo.",
  "episodeAssign.seasonGroup": "Temporada {{season}}",
  "episodeAssign.filterPlaceholder": "Filtrar episodios…",
  "episodeAssign.filterLabel": "Filtrar episodios",
  "episodeAssign.listLabel": "Episodios",
  "episodeAssign.noMatches": "No hay episodios coincidentes.",
  "episodeAssign.selectPlaceholder": "Selecciona un episodio…",
  "episodeAssign.refusal.noEpisodes": "Elige al menos un episodio.",
  "episodeAssign.refusal.outsideTitle": "Ese episodio pertenece a otro título.",
  "episodeAssign.refusal.primaryConflict":
    "Este episodio ya tiene un archivo principal.",
  "episodeAssign.refusal.notEpisodic":
    "Solo los archivos de series y anime se pueden asignar a episodios.",
  "episodeAssign.refusal.unsupportedFile":
    "Este archivo no se puede mover entre episodios. Los archivos de películas de la serie y las imágenes de disco conservan su lugar.",
  "episodeAssign.refusal.destinationOccupied":
    "Otro archivo ya tiene el nombre que genera este episodio. Muévelo o elimínalo e inténtalo de nuevo.",
  "episodeAssign.refusal.renameRefused":
    "Scryer no pudo nombrar el archivo para este episodio. Revisa la carpeta de biblioteca y la plantilla de nombres del título.",
  "episodeAssign.refusal.renameFailed":
    "No se pudo mover el archivo a su nuevo nombre. El archivo y sus episodios quedaron como estaban.",
  "pendingImports.reason.anime_numbering_ambiguous":
    "La numeración de episodios es ambigua",
  "pendingImports.reason.library_layout_choice_required":
    "Estos archivos podrían seguir tanto las temporadas oficiales como las de la comunidad",
  "pendingImports.layoutChoice.official":
    "Los archivos usan temporadas oficiales",
  "pendingImports.layoutChoice.community":
    "Los archivos usan temporadas de la comunidad",
  "pendingImports.layoutChoice.failed":
    "No se pudo guardar la numeración de la biblioteca.",
  "settings.lifecycleExecutionReason.playbackHold":
    "En espera: este título se está reproduciendo en un servidor multimedia.",
  "settings.lifecycleExecutionReason.playbackUnknown":
    "En espera: no se pudo consultar a un servidor multimedia si algo se está reproduciendo.",
  "settings.lifecycleExecutionReason.watchRecheckNewerPlay":
    "En espera: el servidor multimedia muestra una reproducción más reciente que el historial guardado.",
  "settings.lifecycleExecutionReason.watchRecheckUncreditedPlay":
    "En espera: el historial del servidor multimedia muestra una reproducción de una cuenta que el historial de visualización no cuenta.",
  "settings.lifecycleExecutionReason.watchRecheckUnavailable":
    "En espera: el servidor multimedia no pudo confirmar el historial de visualización antes de actuar.",
  "settings.lifecycleExecutionReason.watchRecheckUnmapped":
    "En espera: un servidor multimedia conectado no tiene un elemento coincidente, por lo que no se pudo confirmar el historial de visualización antes de actuar.",
  "error.reason.LIFECYCLE_RULE_ARMED_WITHOUT_MAX_TITLES_PER_RUN":
    "Esta regla elimina, pero no tiene límite de títulos por ejecución, así que sus acciones no se ejecutan. Sigue evaluando y mostrando vistas previas; define un límite para que actúe.",
  "settings.lifecycleExecutionReason.watchRecheckNewerFavorite":
    "Retenido: desde la última lectura de favoritos, una cuenta del servidor multimedia marcó como favorito este elemento, o la serie o una temporada de los episodios comprobados.",
  "settings.lifecycleExecutionReason.ruleNotEligible":
    "Retenido: antes de ejecutar la acción, la regla se desactivó, se pasó a simulación o se desarmó, o su control de seguridad se cerró.",
  "settings.lifecycleExecutionReason.noMatchAtExecution":
    "Sin acción: al volver a comprobarlo justo antes de actuar, el título ya no coincide con la regla.",
  "settings.lifecycleExecutionReason.unknownAtExecution":
    "Retenido: al volver a comprobarlo justo antes de actuar, la regla no pudo decidir. Se vuelve a comprobar en la próxima ejecución.",
  "settings.lifecycleExecutionReason.activeAcquisition":
    "Retenido: el título tiene una captura, descarga o importación en curso.",
  "settings.lifecycleExecutionReason.acquisitionUnknown":
    "Retenido: Scryer no pudo saber si el título tiene una captura, descarga o importación en curso.",
  "settings.lifecycleExecutionReason.storageDeletionInProgress":
    "Retenido: una limpieza de espacio de almacenamiento está eliminando archivos. La acción espera a que termine.",
  "settings.lifecycleExecutionReason.actionNotFullySupported":
    "Retenido: esta acción no se puede ejecutar sobre este sujeto, como una acción de título completo sobre una temporada o un episodio.",
  "settings.lifecycleExecutionReason.titleMissing":
    "El título ya no está en la biblioteca, así que no se hizo nada.",
  "settings.lifecycleExecutionReason.locationOperationHold":
    "Retenido: los archivos del título se están moviendo o renombrando. La acción se ejecuta cuando termine.",
  "settings.lifecycleExecutionReason.passActionStepBudget":
    "Retenido por una ejecución anterior que había agotado sus pasos de acción. Las ejecuciones ya no tienen ese límite; la acción se ejecuta en la próxima ejecución.",
  "settings.lifecycleExecutionReason.passHighRiskStepBudget":
    "Retenido: las eliminaciones fallaron repetidamente en esta ejecución, así que las eliminaciones restantes esperan a la próxima ejecución.",
  "settings.lifecycleExecutionReason.actionSucceeded": "La acción se completó.",
  "settings.lifecycleExecutionReason.alreadySatisfied":
    "Nada que cambiar: el título ya estaba como lo dejaría la acción.",
  "settings.lifecycleExecutionReason.retryPending":
    "La acción falló por un motivo que puede ser pasajero. Se vuelve a intentar.",
  "settings.lifecycleExecutionReason.actionFailed":
    "La acción falló y no se vuelve a intentar. El historial de acciones contiene el error.",
  "settings.lifecycleExecutionReason.leaseReclaimed":
    "La acción se detuvo antes de terminar, por ejemplo cuando Scryer se reinició. Se liberó para volver a ejecutarse.",
  "settings.lifecycleExecutionReason.ambiguousEpisodeFileCoverage":
    "Retenido: algunos archivos no se pueden asignar a los episodios de esta temporada o episodio, así que eliminarlos no es seguro.",
  "settings.lifecycleExecutionReason.qualityProfileUnresolved":
    "Retenido: el perfil de calidad que define esta regla ya no corresponde exactamente a un perfil. Se renombró o se quitó, o dos perfiles comparten el nombre.",
  "settings.lifecycleExecutionReason.actionsNotRunnable":
    "Retenido: las acciones decididas para este sujeto no se pueden ejecutar juntas, como añadir y quitar la misma etiqueta.",
  "settings.lifecycleExecutionReason.actionsChangedAtExecution":
    "Retenido: al volver a comprobarlo justo antes de actuar, la regla ahora decide acciones distintas. La próxima evaluación sustituye a este candidato.",
  "settings.lifecycleExecutionReason.actionNotDeclared":
    "Retenido: este candidato lleva una acción que el código actual de la regla ya no declara, así que nunca se ejecuta.",
  "settings.lifecycleRuleMaxTitlesPerRun": "Títulos por ejecución",
  "settings.lifecycleRuleMaxTitlesPerRunHelp":
    "El máximo de títulos sobre los que actúa esta regla en una ejecución. Una regla que elimina archivos o títulos necesita este límite.",
  "settings.lifecycleRuleMaxTitlesPerRunNone": "Sin límite",
  "settings.lifecycleRuleLoadRefused":
    "Esta regla no se puede ejecutar tal como está guardada.",
  "settings.lifecycleSequenceStepMonitor": "Monitorizar",
  "settings.lifecycleSequenceStepFetchSubtitles": "Obtener subtítulos",
  "settings.lifecycleSequenceStepMoveToLibrary": "Mover a la biblioteca",
  "settings.lifecycleSequenceStepMoveToRoot": "Mover a la carpeta raíz",
  "settings.notificationEvent.lifecycleRuleNotified":
    "Notificación de regla de ciclo de vida",
  "settings.lifecycleExecutionReason.tagNotDefined":
    "Retenido: una etiqueta que escribe esta regla ya no está definida en Ajustes › Etiquetas.",
  "settings.lifecycleExecutionReason.tagPatchConflict":
    "Retenido: otra regla añadiría una etiqueta que esta regla quita, o quitaría una que añade.",
  "settings.lifecycleExecutionReason.monitoringConflict":
    "Retenido: otra regla hizo recientemente lo contrario con la monitorización de este título.",
  "settings.lifecycleExecutionReason.actionsConflict":
    "Retenido: la regla decidió acciones que no se pueden ejecutar juntas, así que no se aplicó nada.",
  "settings.lifecycleExecutionReason.moveLibraryUnresolved":
    "Retenido: la biblioteca que indica este movimiento ya no corresponde exactamente a una biblioteca.",
  "settings.lifecycleExecutionReason.moveLibraryFacetMismatch":
    "Retenido: la biblioteca que indica este movimiento contiene otro tipo de título.",
  "settings.lifecycleExecutionReason.moveRootNotInLibrary":
    "Retenido: la carpeta raíz que indica este movimiento no es una raíz de la biblioteca del título.",
  "settings.lifecycleExecutionReason.moveRefused":
    "Retenido: el movimiento se rechazó o su plan quedó desactualizado. Los archivos se quedan donde están y el movimiento se reintenta.",
  "settings.lifecycleExecutionReason.qualityProfileGone":
    "Sin acción: el perfil de calidad para el que se decidió ya no es del título. Se quitó o se desactivó.",
  "settings.lifecycleExecutionCause.qualityProfilePartialDeleteUnsupported":
    "Los archivos de una temporada o un episodio no se pueden eliminar para un perfil de calidad añadido. Solo se pueden eliminar los archivos de todo el título en ese perfil.",
  "settings.lifecycleExecutionCause.staleMovePlan":
    "El plan de movimiento cambió antes de poder empezar. Se vuelve a planificar en la próxima pasada.",
  "settings.lifecycleExecutionCause.blockedItems":
    "Algunos archivos necesitan una decisión antes de poder moverse.",
  "settings.lifecycleExecutionCause.insufficientSpace":
    "El destino no tiene espacio para estos archivos.",
  "error.ruleActionRequired":
    "Define al menos una acción, como unmonitor, delete_files o add_tags, para que esta regla pueda hacer algo.",
  "error.ruleActionHeadFunction":
    "Una acción no se puede escribir como función. Escríbela como regla.",
  "error.ruleMixesReportAndRequestHeads":
    "Una regla decide solicitudes de contenido o informes de archivos defectuosos, no ambas cosas. Mueve las cabeceras de informes (mark_bad, reject_report) a una regla propia.",
  "error.ruleForeignDataReference":
    "Esta regla lee datos fuera de su propio paquete. Usa input en su lugar.",
  "error.ruleWithTargetNotAllowed":
    'Esta regla no puede sustituir {{path}} con "with". Su decisión debe basarse en lo que Scryer observó.',
  "error.ruleHeadDefinedAsFunction":
    "{{path}} tiene un significado para Scryer y no puede ser una función. Escríbela como regla.",
  "error.ruleQualityProfileUnknown":
    "Ningún perfil de calidad tiene este nombre, así que la regla no puede aplicarlo.",
  "error.ruleQualityProfileAmbiguous":
    "Más de un perfil de calidad tiene este nombre. Renombra uno para que la regla indique un único perfil.",
  "error.ruleAddedQualityProfileUnknown":
    "Ninguna biblioteca a la que se aplica esta regla añade un perfil de calidad con este nombre, así que la regla no puede desactivarlo.",
  "error.ruleAddedQualityProfileAmbiguous":
    "Una biblioteca a la que se aplica esta regla añade más de un perfil de calidad con este nombre. Cambia el nombre de uno para que la regla nombre un solo perfil.",
  "error.ruleMonitorUnsupported":
    "Ninguna biblioteca a la que se aplica esta regla acepta este tipo de monitorización.",
  "error.ruleAudioLanguageUnknown": "Scryer no conoce este idioma de audio.",
  "error.lifecycleMaxTitlesPerRunRequiredNamed":
    "Define los títulos por ejecución. Estas acciones de la regla lo necesitan: {{actions}}.",
  "error.reason.LIFECYCLE_ACTION_HEAD_REQUIRED":
    "La regla no define ninguna acción, así que nunca podría hacer nada.",
  "error.reason.LIFECYCLE_MOVE_LIBRARY_FACET_MISMATCH":
    "La biblioteca que indica este movimiento contiene otro tipo de título que las bibliotecas de la regla.",
  "error.reason.LIFECYCLE_MOVE_LIBRARY_NOT_FOUND":
    "La biblioteca que indica este movimiento no existe.",
  "error.reason.LIFECYCLE_MOVE_ROOT_NOT_FOUND":
    "La carpeta raíz que indica este movimiento no es una raíz de biblioteca configurada.",
  "error.reason.LIFECYCLE_PREVIEW_NO_DECISION":
    "La regla no dio a este sujeto ni una decisión ni un error.",
  "error.reason.LIFECYCLE_QUALITY_PROFILE_NOT_FOUND":
    "El perfil de calidad que define esta regla no existe.",
  "error.reason.LIFECYCLE_RULE_MAX_TITLES_PER_RUN_INVALID":
    "Los títulos por ejecución deben ser al menos 1.",
  "error.reason.LIFECYCLE_RULE_MAX_TITLES_PER_RUN_REQUIRED":
    "Define los títulos por ejecución: esta regla puede eliminar.",
  "error.reason.LIFECYCLE_RULE_REVISION_CONFLICT":
    "Otro guardado cambió primero esta regla. No se guardó nada; vuelve a cargar la regla e inténtalo de nuevo.",
  "error.reason.LIFECYCLE_RULE_ACTIONS_UNREADABLE":
    "Esta regla se guardó antes de que las reglas declararan sus propias acciones, así que nunca se ejecuta. Sustituye su código para que vuelva a ejecutarse.",
  "settings.refLifecycleFactsWatchedByAnyone":
    "Si alguien con una cuenta en un servidor multimedia conectado lo ha reproducido, esté vinculado a Scryer o no; no nombra a nadie",
  "settings.refLifecycleFactsLastWatchedByAnyoneAt":
    "Cuándo lo reprodujo por última vez alguien con una cuenta en un servidor multimedia conectado",
  "settings.refLifecycleFactsWatchedByAnyoneValue":
    "True cuando cualquier cuenta de un servidor multimedia habilitado lo ha reproducido, esté o no vinculada a un usuario de Scryer; en temporadas y series cuenta cualquier episodio emitido. Desconocido con el motivo audience_not_read hasta que una sincronización de las últimas 48 horas haya leído todas las cuentas de todas las conexiones habilitadas, y con los motivos habituales siempre que los datos de visionado sean desconocidos.",
  "settings.refLifecycleFactsLastWatchedByAnyoneAtValue":
    "Marca de tiempo RFC3339 de la reproducción más reciente de cualquier cuenta; ausente con el motivo never_watched cuando nadie lo ha reproducido, y desconocida con el motivo play_time_missing (episode_play_time_missing en temporadas y series) cuando una reproducción no tiene hora registrada, o audience_not_read cuando no se han leído todas las cuentas",
  "settings.lifecyclePreviewFacts": "Datos que leyó la regla",
  "uiText.tables": "Tablas",
  "uiText.table": "Tabla",
  "uiText.rows": "Filas",
  "uiText.restoreWarnings": "Advertencias de la restauración",
  "uiText.libraryTitle": "Título de la biblioteca",
  "uiText.sizeGiBOptional": "Tamaño (GiB, opcional)",
  "uiText.inputsChangedResultIsStale":
    "Las entradas cambiaron; el resultado está desactualizado.",
  "uiText.incompleteScoringPreview": "Vista previa de puntuación incompleta",
  "uiText.thisResultIncludesEvaluationErrorsSoItCannotDetermineDownloadAdmission":
    "Este resultado incluye errores de evaluación, así que no puede determinar la admisión de la descarga.",
  "uiText.profile": "Perfil:",
  "uiText.context": "Contexto:",
  "uiText.tags": "Etiquetas:",
  "uiText.evaluationErrors": "Errores de evaluación",
  "uiText.createAnIntegrationAPIKeyInWeaver":
    "Crea una clave de API de integración en Weaver:",
  "uiText.openWeaverSecuritySettings":
    "abrir los ajustes de seguridad de Weaver",
  "uiText.finishTheWeaverURLAboveToGenerateTheLink":
    "completa la URL de Weaver de arriba para generar el enlace.",
  "uiText.discoveringProwlarrIndexers": "Descubriendo indexadores de Prowlarr…",
  "uiText.sponsor": "Patrocinar",
  "uiText.social": "Redes sociales",
  "uiText.kbps": "kbps",
  "uiText.forced": "[Forzado]",
  "uiText.default": "[Predeterminado]",
  "uiText.matchFilesToEpisodesOrSeriesMoviesFor":
    "Asignar archivos a episodios o películas de la serie para",
  "uiText.openDownloadClientsSettings":
    "Abrir los ajustes de Clientes de descarga",
  "uiText.thisDownloadContainsArchivesExtractThemBeforeMappingMediaFiles":
    "Esta descarga contiene archivos comprimidos. Extráelos antes de asignar los archivos multimedia.",
  "uiText.extractArchivesPreview":
    "Extraer archivos comprimidos y previsualizar",
  "uiText.theVideoFilesInThisDownloadDoNotHaveARecognizedExtension":
    "Los archivos de vídeo de esta descarga no tienen una extensión reconocida.",
  "uiText.queueing": "Poniendo en cola...",
  "uiText.more": "más",
  "uiText.noSubs": "Sin subtítulos",
  "uiText.mON": "Monitor.",
  "uiText.oAuthApplications": "Aplicaciones OAuth",
  "uiText.jellyfinPluginOAuth": "OAuth del plugin de Jellyfin",
  "uiText.createAStandaloneOAuthClientForTheJellyfinPluginThisDoesNotRequireAJellyfinMediaServerConnectionOrAccountLinking":
    "Crea un cliente OAuth independiente para el plugin de Jellyfin. No requiere una conexión con un servidor multimedia Jellyfin ni vincular cuentas.",
  "uiText.oAuthClient": "Cliente OAuth:",
  "uiText.automaticAccountLinking": "Vinculación automática de cuentas:",
  "uiText.accountLinkingCannotUseThisPublicURL":
    "La vinculación de cuentas no puede usar esta URL pública:",
  "uiText.thePluginStillSignsInItGrantsLibraryAccessOnlyUntilThisIsFixed":
    "El plugin sigue iniciando sesión; solo concede acceso a la biblioteca hasta que esto se corrija.",
  "uiText.moreThanOneOAuthClientIsRegisteredAsTheJellyfinPluginDeleteAllButOneBeforeThePluginSignsIn":
    "Hay más de un cliente OAuth registrado como el plugin de Jellyfin. Elimínalos todos menos uno antes de que el plugin inicie sesión.",
  "uiText.thisClientHasNoCallbackURLRegisteredEditItToAddThePluginCallback":
    "Este cliente no tiene ninguna URL de retorno registrada. Edítalo para añadir la URL de retorno del plugin.",
  "uiText.publicJellyfinBaseURL": "URL base pública de Jellyfin",
  "uiText.createJellyfinPluginClient": "Crear cliente del plugin de Jellyfin",
  "uiText.jellyfinPluginOAuthClientReconciliationPending":
    "Conciliación del cliente OAuth del plugin de Jellyfin pendiente",
  "uiText.retryClientList": "Reintentar la lista de clientes",
  "uiText.managedApplications": "Aplicaciones gestionadas",
  "uiText.managedByScryer": "Gestionado por Scryer",
  "uiText.customApplications": "Aplicaciones personalizadas",
  "uiText.noCustomOAuthApplicationsAreRegistered":
    "No hay aplicaciones OAuth personalizadas registradas.",
  "uiText.displayName": "Nombre visible",
  "uiText.hTTPSCallbackURLs": "URL de retorno HTTPS",
  "uiText.oneExactHTTPSURLPerLine": "Una URL HTTPS exacta por línea.",
  "uiText.multiFactorAuthentication": "Autenticación multifactor",
  "uiText.local": "· local",
  "uiText.theSelectedEmbyConnectUserMustBeALocalAdministratorForSetup":
    "El usuario de Emby Connect seleccionado debe ser administrador local para la configuración.",
  "uiText.embyConnectUsernameOrEmail":
    "Nombre de usuario o correo electrónico de Emby Connect",
  "uiText.embyServer": "Servidor Emby",
  "uiText.remote": "· remoto",
  "uiText.allowUsersToSignInThroughEmbyConnect":
    "Permitir que los usuarios inicien sesión a través de Emby Connect",
  "uiText.testConnect": "Probar Connect",
  "uiText.defaultPermissions": "Permisos predeterminados",
  "uiText.allowed": "Permitido",
  "uiText.denied": "Denegado",
  "uiText.aPIKeys": "Claves de API",
  "uiText.copyThisKeyNow": "Copia esta clave ahora",
  "uiText.forYourSecurityScryerWillNotDisplayItAgain":
    "Por tu seguridad, Scryer no la volverá a mostrar.",
  "uiText.copyKey": "Copiar clave",
  "uiText.aPIKeyCreationIsDisabledByTheCurrentSecurityPolicy":
    "La política de seguridad actual desactiva la creación de claves de API.",
  "uiText.loadingAPIKeys": "Cargando claves de API…",
  "uiText.noAPIKeysYet": "Aún no hay claves de API.",
  "uiText.expires": "Caduca",
  "uiText.sponsorButton": "Botón de patrocinio",
  "uiText.showTheSponsorLinkInTheNavigationFooter":
    "Mostrar el enlace de patrocinio en el pie de la navegación.",
  "uiText.connectedApps": "Aplicaciones conectadas",
  "uiText.oAuthIntegrationsAuthorizedToAccessScryerAsYou":
    "Integraciones OAuth autorizadas para acceder a Scryer en tu nombre.",
  "uiText.noConnectedApps": "No hay aplicaciones conectadas.",
  "uiText.authorized": "Autorizada:",
  "uiText.lastUsed": "Último uso:",
  "uiText.revoke": "Revocar",
  "uiText.linkEmbyAccount": "Vincular cuenta de Emby",
  "uiText.verifyAccountSecurity": "Verificar la seguridad de la cuenta",
  "uiText.verifyACurrentFactorBeforeManagingPasskeysTOTPOrRecoveryCodes":
    "Verifica un factor actual antes de gestionar llaves de acceso, TOTP o códigos de recuperación.",
  "uiText.tOTPOrRecoveryCode": "TOTP o código de recuperación",
  "uiText.verifyPassword": "Verificar contraseña",
  "uiText.verifyWithPasskey": "Verificar con llave de acceso",
  "uiText.verifyCode": "Verificar código",
  "uiText.thisAccountHasNoAvailableReauthenticationFactorSignOutAndSignInAgainThenRetryTheAccountSecurityChange":
    "Esta cuenta no tiene ningún factor de reautenticación disponible. Cierra sesión, vuelve a iniciarla y reintenta el cambio de seguridad de la cuenta.",
  "uiText.managedByThePackAuthor": "Gestionado por el autor del paquete.",
  "uiText.toNotifyAMediaServerIeJellyfinFirstCreateA":
    "Para notificar a un servidor multimedia (p. ej., Jellyfin), primero crea una",
  "uiText.mediaServerConnection": "conexión con un servidor multimedia",
  "uiText.enterDetailsManually": "Introducir los datos manualmente",
  "uiText.bundle": "Paquete",
  "uiText.filesystem": "Sistema de archivos",
  "uiText.serviceHealth": "Estado del servicio",
  "uiText.datastore": "Almacén de datos",
  "uiText.migration": "Migración",
  "uiText.indexerStatsLast24h": "Estadísticas de indexadores (últimas 24 h)",
  "uiText.countsCoverRequestsScryerSendsProwlarrChildCountsDoNotIncludeRequestsProwlarrMakesInternally":
    "Los recuentos abarcan las peticiones que envía Scryer. Los recuentos de los indexadores hijos de Prowlarr no incluyen las peticiones que Prowlarr hace internamente.",
  "uiText.lastQuery": "Última consulta:",
  "uiText.observedCallsToday": "Llamadas observadas hoy:",
  "uiText.since": "(desde",
  "uiText.observedSince": "Observado desde",
  "uiText.searchRuns": "Búsquedas ejecutadas:",
  "uiText.failed": "fallidas)",
  "uiText.providerAPIUsage": "Uso de la API del proveedor:",
  "uiText.providerGrabUsage": "Uso de capturas del proveedor:",
  "uiText.noIndexerActivityInTheLast24Hours":
    "Sin actividad de indexadores en las últimas 24 horas.",
  "uiText.eventsLoaded": "eventos cargados",
  "uiText.movie": "película",
  "uiText.wantedItem": "Elemento deseado",
  "uiText.confirmItSYou": "Confirma que eres tú",
  "uiText.completeAnEnrolledAuthenticationFactorToFinishSigningIn":
    "Completa un factor de autenticación registrado para terminar de iniciar sesión.",
  "uiText.useAnAuthenticatorOrRecoveryCodeInstead":
    "Usar en su lugar un autenticador o un código de recuperación",
  "uiText.canTUseYourPasskeyContactAnAdministratorToRecoverYourAccount":
    "¿No puedes usar tu llave de acceso? Contacta con un administrador para recuperar tu cuenta.",
  "uiText.backToSignIn": "Volver al inicio de sesión",
  "uiText.protectYourAccountWithAPasskeyOrAnAuthenticatorApp":
    "Protege tu cuenta con una llave de acceso o una aplicación de autenticación.",
  "uiText.createAPasskey": "Crear una llave de acceso",
  "uiText.useAnAuthenticatorAppInstead":
    "Usar en su lugar una aplicación de autenticación",
  "uiText.keepMeSignedIn": "Mantener la sesión iniciada",
  "uiText.signInWithEmby": "Iniciar sesión con Emby",
  "uiText.completingAuthorization": "Completando la autorización…",
  "uiText.scopes": "Ámbitos",
  "uiText.libraryAccess": "Acceso a la biblioteca",
  "uiText.jellyfinAccountLinking": "Vinculación de cuentas de Jellyfin",
  "uiText.accountLinkingNotGrantedNoEligibleJellyfinConnection":
    "Vinculación de cuentas no concedida: no hay ninguna conexión de Jellyfin apta.",
  "uiText.retryValidation": "Reintentar la validación",
  "uiText.deny": "Denegar",
  "uiText.isReadyToApply": "está listo para aplicarse.",
  "uiText.installedRulePacks": "Paquetes de reglas instalados",
  "uiText.pack": "Paquete",
  "uiText.lastUpdated": "Última actualización",
  "uiText.autoUpdate": "Actualización automática",
  "uiText.available": "disponible",
  "uiText.updateFailed": "Falló la actualización",
  "uiText.check": "Comprobar",
  "uiText.removedUpstream": "Quitado en el origen",
  "uiText.serviceIsRestarting": "El servicio se está reiniciando…",
  "uiText.noArt": "Sin imagen",
  "uiText.loadingView": "Cargando la vista…",
  "uiText.loadingLibrary": "Cargando la biblioteca...",
  "uiText.checkingYourTitlesAndLibrarySetup":
    "Comprobando tus títulos y la configuración de la biblioteca.",
  "uiText.currentDownload": "Descarga actual:",
  "uiText.state": "Estado:",
  "uiText.pageNotFound": "Página no encontrada",
  "uiText.thePageYouRequestedDoesNotExist":
    "La página que has pedido no existe.",
  "uiText.goToHome": "Ir a Inicio",
  "uiText.liveServiceOutput": "Salida del servicio en directo",
  "uiText.buffered": "en búfer",
  "uiText.line": "Línea",
  "uiText.shown": "mostradas ·",
  "uiText.matching": "coincidentes",
  "uiText.noLogsAvailableYet": "Aún no hay registros disponibles.",
  "uiText.thisLegacyTextLogLineHasNoJSONEventPayload":
    "Esta línea de registro de texto heredada no tiene contenido de evento JSON.",
  "uiText.aPIExplorerIsUnavailable": "El explorador de API no está disponible.",
  "uiText.home": "Inicio",
  "uiText.managedTRaSHGuides": "TRaSH Guides gestionadas",
  "uiText.scoreOnlyLocalePackFor": "paquete regional solo de puntuación para",
  "routeError.notFoundDetail": "La página que buscas no existe o se ha movido.",
  "routeError.requestFailed": "La petición falló",
  "routeError.serverStatus": "El servidor devolvió un error ({{status}}).",
  "routeError.somethingWrong": "Algo salió mal",
  "routeError.unexpected": "Error inesperado",
  "routeError.unknownDetail":
    "Se produjo un error desconocido al cargar esta página.",
  "auth.embyConnectMode": "Emby Connect",
  "rules.previewSavedSafety":
    "Solo vista previa de puntuación. No guarda esta regla, no admite ninguna descarga ni crea historial.",
  "rules.previewDraftSafety":
    "Solo vista previa de puntuación. No guarda este borrador, no admite ninguna descarga ni crea historial.",
  "uiAttr.18_and_over": "18 o más",
  "uiAttr.My_Indexer": "Mi indexador",
  "uiAttr.Select_provider": "Seleccionar proveedor",
  "uiAttr.My_Download_Client": "Mi cliente de descarga",
  "uiAttr.Social_links": "Enlaces sociales",
  "uiAttr.Cancel_import": "Cancelar importación",
  "uiAttr.This_stops_the_queued_or_active_import_Source_files_are_preserved_and_only_temporary_import_output_is_removed":
    "Esto detiene la importación en cola o activa. Los archivos de origen se conservan y solo se quita la salida temporal de la importación.",
  "uiAttr.Calendar_monitoring_filter":
    "Filtro de monitorización del calendario",
  "uiAttr.Calendar_media_types": "Tipos de contenido del calendario",
  "uiAttr.Refresh_requests": "Actualizar solicitudes",
  "uiAttr.Request_filters": "Filtros de solicitudes",
  "uiAttr.Level": "Nivel",
  "uiAttr.Filter_log_text": "Filtrar texto del registro...",
  "uiAttr.App": "Aplicación",
  "uiAttr.Replace_in_progress_download": "¿Sustituir la descarga en curso?",
  "uiAttr.API_explorer": "Explorador de API",
  "uiAttr.Search_movies_shows_and_anime": "Buscar películas, series y anime",
  "uiAttr.Library_title": "Título de la biblioteca",
  "uiAttr.Episode": "Episodio",
  "uiAttr.Unknown": "Desconocido",
  "uiAttr.New_API_key": "Nueva clave de API",
  "uiAttr.e_g_Home_automation": "p. ej. Domótica",
  "uiAttr.Expires": "Caduca",
  "uiAttr.Revoke_API_key": "¿Revocar la clave de API?",
  "uiAttr.Copy_Jellyfin_plugin_callback_URL":
    "Copiar la URL de retorno del plugin de Jellyfin",
  "uiAttr.Example_integration": "Integración de ejemplo",
  "uiAttr.Enabled": "Activado",
  "uiAttr.Disabling_immediately_revokes_all_existing_grants_and_tokens_for_this_application":
    "Desactivarla revoca de inmediato todas las concesiones y tokens existentes de esta aplicación.",
  "uiAttr.Delete_OAuth_application": "¿Eliminar la aplicación OAuth?",
  "uiAttr.Deleting_this_application_immediately_revokes_its_existing_OAuth_grants_and_tokens_This_cannot_be_undone":
    "Eliminar esta aplicación revoca de inmediato sus concesiones y tokens OAuth existentes. No se puede deshacer.",
  "uiAttr.Copy_OAuth_client_ID": "Copiar el ID de cliente OAuth",
  "uiAttr.Current_password": "Contraseña actual",
  "uiAttr.TOTP_or_recovery_code": "TOTP o código de recuperación",
  "uiAttr.Restrict_API_keys_to_system_settings_users":
    "Restringir las claves de API a usuarios con ajustes del sistema",
  "uiAttr.Require_MFA_for_Emby_login":
    "Exigir MFA para el inicio de sesión con Emby",
  "uiAttr.Show_Sponsor_button": "Mostrar el botón de patrocinio",
  "uiAttr.Permissions": "Permisos",
  "uiAttr.Block_releases_over_100_GiB":
    "Bloquear lanzamientos de más de 100 GiB",
  "uiAttr.My_Webhook": "Mi webhook",
  "uiAttr.Installed_rule_packs": "Paquetes de reglas instalados",
  "uiAttr.Apply_rule_pack_update":
    "Aplicar actualización del paquete de reglas",
  "uiAttr.Uninstall_rule_pack": "Desinstalar paquete de reglas",
  "uiAttr.Select_a_server": "Seleccionar un servidor",
  "uiAttr.Preparing_authorization": "Preparando la autorización",
  "uiAttr.Granted_scopes": "Ámbitos concedidos",
  "uiAttr.Authenticator_or_recovery_code":
    "Autenticador o código de recuperación",
  "uiAttr.Enter_a_code_from_your_authenticator_app_or_a_recovery_code":
    "Introduce un código de tu aplicación de autenticación o un código de recuperación.",
  "catalog.summary.movie": "{{formattedCount}} título",
  "catalog.summary.movies": "{{formattedCount}} títulos",
  "catalog.summary.series": "{{formattedCount}} series",
  "catalog.summary.anime": "{{formattedCount}} anime",
  "requests.queueTitle": "Cola de solicitudes",
  "requests.myTitle": "Mis solicitudes",
  "requests.status.dismissed": "Descartada",
  "label.movie": "Película",
  "label.all": "Todo",
  "calendar.locale": "es",
  "calendar.today": "Hoy",
  "calendar.month": "Mes",
  "calendar.week": "Semana",
  "calendar.type.anime": "Anime",
  "calendar.type.movie": "Película",
  "calendar.type.series": "Serie",
  "calendar.seasonEpisode": "Temporada {{season}}, episodio {{episode}}",
  "calendar.episode": "Episodio {{episode}}",
  "calendar.library": "Biblioteca: {{library}}",
  "calendar.typeLabel": "Tipo: {{type}}",
  "calendar.notMonitored": "(No monitorizado)",
  "calendar.dateAtTime": "{{date}} a las {{time}}",
  "oauth.ui.OAuth_application_updated": "Aplicación OAuth actualizada.",
  "oauth.ui.OAuth_application_created": "Aplicación OAuth creada.",
  "oauth.ui.Enter_a_valid_public_HTTPS_Jellyfin_base_URL":
    "Introduce una URL base pública HTTPS de Jellyfin válida.",
  "oauth.ui.Multiple_custom_OAuth_clients_use_this_exact_Jellyfin_callback_Remove_duplicates_before_continuing":
    "Varios clientes OAuth personalizados usan exactamente esta URL de retorno de Jellyfin. Quita los duplicados antes de continuar.",
  "oauth.ui.Jellyfin_plugin_OAuth_client_is_already_configured":
    "El cliente OAuth del plugin de Jellyfin ya está configurado.",
  "oauth.ui.The_create_result_is_uncertain_Reloading_OAuth_applications_before_another_create_is_allowed":
    "El resultado de la creación es incierto. Se vuelven a cargar las aplicaciones OAuth antes de permitir otra creación.",
  "oauth.ui.Jellyfin_plugin_OAuth_client_created":
    "Cliente OAuth del plugin de Jellyfin creado.",
  "oauth.ui.OAuth_application_deleted_and_its_grants_revoked":
    "Aplicación OAuth eliminada y sus concesiones revocadas.",
  "oauth.ui.reconciling_the_created_client": "conciliando el cliente creado",
  "oauth.ui.ambiguous_multiple_custom_clients_use_this_exact_callback_remove_duplicates_before_continuing":
    "ambiguo: varios clientes personalizados usan exactamente esta URL de retorno; quita los duplicados antes de continuar",
  "oauth.ui.not_configured_for_this_callback":
    "no configurado para esta URL de retorno",
  "oauth.ui.ambiguous_more_than_one_eligible_Jellyfin_connection_matches_this_public_URL":
    "ambiguo: más de una conexión de Jellyfin apta coincide con esta URL pública",
  "oauth.ui.connection_status_unavailable":
    "estado de la conexión no disponible",
  "oauth.ui.enter_a_public_HTTPS_URL_to_check_connection_binding":
    "introduce una URL pública HTTPS para comprobar la vinculación con la conexión",
  "oauth.ui.requires_exactly_one_enabled_Jellyfin_connection_with_linking_an_API_key_and_this_exact_public_URL":
    "requiere exactamente una conexión de Jellyfin activada con vinculación, una clave de API y exactamente esta URL pública",
  "oauth.ui.Enter_a_public_HTTPS_URL_to_derive_the_exact_callback":
    "Introduce una URL pública HTTPS para obtener la URL de retorno exacta.",
  "oauth.ui.Uses_Scryer_s_built_in_native_callback_policy":
    "Usa la política integrada de URL de retorno nativas de Scryer.",
  "oauth.ui.Register_an_application": "Registrar una aplicación",
  "oauth.ui.Save_application": "Guardar aplicación",
  "oauth.ui.Create_application": "Crear aplicación",
  "oauth.ui.Delete_application": "Eliminar aplicación",
  "rules.template.freeleech-bonus.title": "Impulsar lanzamientos freeleech",
  "rules.template.freeleech-bonus.description":
    "Suma 500 puntos a los lanzamientos freeleech de indexadores Torznab",
  "rules.template.halfleech-bonus.title": "Impulsar lanzamientos half-leech",
  "rules.template.halfleech-bonus.description":
    "Suma 200 puntos a los lanzamientos half-leech (50 % de descarga)",
  "rules.template.well-seeded-bonus.title":
    "Preferir torrents con muchos seeders",
  "rules.template.well-seeded-bonus.description":
    "Impulsa los lanzamientos con 10 o más seeders y penaliza los que tienen menos de 3. Los recuentos son los que mostraba el indexador cuando se encontró o capturó el lanzamiento",
  "rules.template.block-exe-torrents.title": "Sin torrents .exe",
  "rules.template.block-exe-torrents.description":
    "Penaliza mucho los torrents cuyo título nombra una extensión de archivo ejecutable",
  "rules.template.prefer-web-dl.title": "Preferir WEB-DL a WEBRip",
  "rules.template.prefer-web-dl.description":
    "Impulsa 100 puntos los lanzamientos con origen WEB-DL",
  "rules.template.prefer-hevc.title": "Preferir HEVC",
  "rules.template.prefer-hevc.description":
    "Impulsa 100 puntos los lanzamientos HEVC y penaliza 200 x264 en 4K",
  "rules.template.size-limits.title":
    "Preferir lanzamientos compactos, penalizar los demasiado grandes",
  "rules.template.size-limits.description":
    "Impulsa los lanzamientos de menos de 5 GiB; aplica -10000 por encima de 100 GiB",
  "rules.template.prefer-atmos-audio.title": "Preferir audio Atmos",
  "rules.template.prefer-atmos-audio.description":
    "Suma una pequeña bonificación a los lanzamientos Atmos y una ligera penalización cuando falta Atmos",
  "rules.template.release-group-scores.title": "Preferir grupos de lanzamiento",
  "rules.template.release-group-scores.description":
    "Impulsa los lanzamientos de los grupos que indiques; usa una puntuación negativa para penalizarlos",
  "rules.template.block-old-releases.title":
    "Penalizar lanzamientos de más de 1 año",
  "rules.template.block-old-releases.description":
    "Penaliza mucho los lanzamientos que tenían más de 365 días cuando se encontraron o capturaron. La antigüedad se congela en la captura, así que un archivo nunca envejece por estar en la biblioteca. Un lanzamiento de antigüedad desconocida no se penaliza",
  "rules.template.block-obfuscated-retagged.title":
    "Penalizar lanzamientos ofuscados o reetiquetados",
  "rules.template.block-obfuscated-retagged.description":
    "Penaliza mucho los lanzamientos con señales normalizadas de ofuscación o reetiquetado",
  "rules.template.block-hardcoded-subs.title":
    "Penalizar subtítulos incrustados",
  "rules.template.block-hardcoded-subs.description":
    "Penaliza mucho los lanzamientos con subtítulos incrustados (quemados en la imagen)",
  "rules.category.All": "Todas",
  "rules.category.Torrent": "Torrent",
  "rules.category.Quality": "Calidad",
  "rules.category.Size": "Tamaño",
  "rules.category.Audio": "Audio",
  "rules.category.Groups": "Grupos",
  "rules.category.Penalties": "Penalizaciones",
  "jobs.builtin.LibraryScanMovies.name": "Escaneo de biblioteca: películas",
  "jobs.builtin.LibraryScanMovies.description":
    "Escanea la biblioteca de películas e importa los archivos de película que faltan.",
  "jobs.builtin.LibraryScanSeries.name": "Escaneo de biblioteca: series",
  "jobs.builtin.LibraryScanSeries.description":
    "Escanea la biblioteca de series y concilia los archivos de episodios.",
  "jobs.builtin.LibraryScanAnime.name": "Escaneo de biblioteca: anime",
  "jobs.builtin.LibraryScanAnime.description":
    "Escanea la biblioteca de anime y concilia los archivos de episodios.",
  "jobs.builtin.BackgroundLibraryRefreshMovies.name":
    "Actualización de biblioteca en segundo plano: películas",
  "jobs.builtin.BackgroundLibraryRefreshMovies.description":
    "Actualización ligera de la biblioteca de películas para carpetas o archivos recién descubiertos.",
  "jobs.builtin.BackgroundLibraryRefreshSeries.name":
    "Actualización de biblioteca en segundo plano: series",
  "jobs.builtin.BackgroundLibraryRefreshSeries.description":
    "Actualización ligera de series que descubre carpetas nuevas y archivos añadidos.",
  "jobs.builtin.BackgroundLibraryRefreshAnime.name":
    "Actualización de biblioteca en segundo plano: anime",
  "jobs.builtin.BackgroundLibraryRefreshAnime.description":
    "Actualización ligera de anime que descubre carpetas nuevas y archivos añadidos.",
  "jobs.builtin.ProwlarrSync.name": "Sincronización de Prowlarr",
  "jobs.builtin.ProwlarrSync.description":
    "Sincroniza los Prowlarr principales gestionados y activados, y concilia los indexadores hijos.",
  "jobs.builtin.RssSync.name": "Sincronización RSS",
  "jobs.builtin.RssSync.description":
    "Obtiene los feeds RSS de los indexadores activados y evalúa los lanzamientos nuevos.",
  "jobs.builtin.SubtitleSearch.name": "Búsqueda de subtítulos",
  "jobs.builtin.SubtitleSearch.description":
    "Busca los subtítulos que faltan del contenido monitorizado.",
  "jobs.builtin.PluginRegistryRefresh.name":
    "Actualización del catálogo de plugins",
  "jobs.builtin.PluginRegistryRefresh.description":
    "Actualiza los metadatos del catálogo de plugins instalados.",
  "jobs.builtin.Housekeeping.name": "Mantenimiento",
  "jobs.builtin.Housekeeping.description":
    "Limpia los registros obsoletos y purga los artefactos caducados.",
  "jobs.builtin.HealthChecks.name": "Comprobaciones de estado",
  "jobs.builtin.HealthChecks.description":
    "Ejecuta las comprobaciones de estado del sistema configuradas.",
  "jobs.builtin.AutoBackup.name": "Copia de seguridad automática",
  "jobs.builtin.AutoBackup.description":
    "Crea una instantánea de copia de seguridad diaria y conserva las copias de seguridad automáticas correctas más recientes.",
  "jobs.builtin.PendingReleaseProcessing.name":
    "Procesamiento de lanzamientos pendientes",
  "jobs.builtin.PendingReleaseProcessing.description":
    "Tarea de compatibilidad; los lanzamientos pendientes se reevalúan durante la sincronización RSS.",
  "jobs.builtin.StagedNzbPrune.name": "Poda de NZB en preparación",
  "jobs.builtin.StagedNzbPrune.description":
    "Poda los artefactos NZB en preparación caducados.",
  "jobs.builtin.FullHashBackfill.name": "Completado de hashes completos",
  "jobs.builtin.FullHashBackfill.description":
    "Calcula poco a poco los hashes de contenido completo que faltan para que la detección de duplicados y la verificación de movimientos tengan algo que comparar.",
  "jobs.builtin.DiscoverySync.name": "Sincronización de Descubrir",
  "jobs.builtin.DiscoverySync.description":
    "Evalúa la vigencia local de Descubrir y actualiza las instantáneas de Descubrir de SMG.",
  "jobs.builtin.ArtworkEncoding.name": "Codificación de imágenes",
  "jobs.builtin.ArtworkEncoding.description":
    "Codifica las imágenes pendientes por la noche; Ejecutar ahora anula la ventana nocturna.",
  "jobs.builtin.TitleImageCacheRefresh.name":
    "Actualización de la caché de imágenes de títulos",
  "jobs.builtin.TitleImageCacheRefresh.description":
    "Actualiza las URL de imágenes remotas desde SMG y vuelve a generar las imágenes de títulos procesadas localmente.",
  "jobs.builtin.TitleDeletion.name": "Eliminación de títulos",
  "jobs.builtin.TitleDeletion.description":
    "Elimina los títulos seleccionados del catálogo.",
  "jobs.builtin.LibraryDeletion.name": "Eliminación de biblioteca",
  "jobs.builtin.LibraryDeletion.description":
    "Elimina una biblioteca y quita sus títulos del catálogo, dejando los archivos en el disco.",
  "jobs.builtin.TitleRename.name": "Renombrado de títulos",
  "jobs.builtin.TitleRename.description":
    "Renombra los archivos de los títulos seleccionados.",
  "jobs.builtin.MediaFileRescore.name": "Actualizar puntuaciones de archivos",
  "jobs.builtin.MediaFileRescore.description":
    "Evalúa los archivos seleccionados con las reglas de puntuación actuales.",
  "jobs.builtin.MediaFileDeletion.name": "Eliminación de archivos multimedia",
  "jobs.builtin.MediaFileDeletion.description":
    "Elimina un archivo multimedia del disco y del catálogo.",
  "jobs.builtin.RecycleBinRestore.name":
    "Restauración desde la papelera de reciclaje",
  "jobs.builtin.RecycleBinRestore.description":
    "Restaura un archivo de la papelera a su biblioteca.",
  "jobs.builtin.RecycleBinPurge.name": "Purga de la papelera de reciclaje",
  "jobs.builtin.RecycleBinPurge.description":
    "Elimina permanentemente los archivos seleccionados de la papelera.",
  "jobs.builtin.AcquisitionSearch.name": "Búsqueda de adquisición",
  "jobs.builtin.AcquisitionSearch.description":
    "Búsqueda de adquisición interactiva sobre los ámbitos de deseados/mejoras seleccionados.",
  "jobs.builtin.ReleaseGrab.name": "Captura de lanzamiento",
  "jobs.builtin.ReleaseGrab.description":
    "Entrega en segundo plano a un cliente de descarga un lanzamiento elegido por un operador.",
  "jobs.builtin.ApplicationUpgrade.name": "Actualización de la aplicación",
  "jobs.builtin.ApplicationUpgrade.description":
    "Descarga, verifica y aplica una actualización firmada de la aplicación.",
  "jobs.builtin.LifecycleRuleEvaluation.name":
    "Evaluación de reglas de ciclo de vida",
  "jobs.builtin.LifecycleRuleEvaluation.description":
    "Inicia y hace vencer las concesiones de solicitudes según la programación. Cada regla de ciclo de vida se evalúa según su propia programación; ejecutar esto ahora evalúa todas las reglas activadas y nunca ejecuta ninguna acción.",
  "jobs.builtin.MediaServerSignalSync.name":
    "Sincronización de señales de servidores multimedia",
  "jobs.builtin.MediaServerSignalSync.description":
    "Lee el estado de reproducción de las cuentas vinculadas verificadas en las conexiones de servidores multimedia activadas y lo guarda como señales de visionado normalizadas.",
  "jobs.builtin.ListSync.name": "Sincronización de listas",
  "jobs.builtin.ListSync.description":
    "Lee las suscripciones a listas pendientes y luego añade, solicita o registra sus títulos según los ajustes de cada lista.",
  "jobs.builtin.LocationOperation.name": "Operación de ubicación",
  "jobs.builtin.LocationOperation.description":
    "Mueve el contenido de los títulos y su ubicación en el catálogo entre raíces o bibliotecas.",
  "jobs.builtin.ExternalRuleImport.name": "Importación de reglas externas",
  "jobs.builtin.ExternalRuleImport.description":
    "Importa formatos personalizados de Sonarr o Radarr, o grupos de reglas de Maintainerr, como reglas desactivadas.",
  "jobs.builtin.CustomJob.name": "Tarea personalizada",
  "jobs.builtin.CustomJob.description":
    "Ejecuta un script definido por el usuario según su propia programación.",
  "jobs.builtinText.Manual_only": "Solo manual",
  "jobs.builtinText.Every_2_hours": "Cada 2 horas",
  "jobs.builtinText.Every_6_hours": "Cada 6 horas",
  "jobs.builtinText.Every_8_hours": "Cada 8 horas",
  "jobs.builtinText.Every_12_hours": "Cada 12 horas",
  "jobs.builtinText.Every_24_hours": "Cada 24 horas",
  "jobs.builtinText.Every_15_minutes": "Cada 15 minutos",
  "jobs.builtinText.Every_hour": "Cada hora",
  "jobs.builtinText.Daily_at_configured_local_time":
    "Diaria a la hora local configurada",
  "jobs.builtinText.Dynamic_discovery_evaluator_with_daily_backstop":
    "Evaluador dinámico de Descubrir con respaldo diario",
  "jobs.builtinText.Every_30_minutes_02_00_06_00_host_local_time":
    "Cada 30 minutos, de 02:00 a 06:00, hora local del host",
  "jobs.builtinText.Re_evaluated_during_RSS_sync":
    "Se reevalúa durante la sincronización RSS",
  "jobs.builtinText.Scheduler_paced_per_indexer_15_minute_target":
    "Ritmo del programador por indexador (objetivo de 15 minutos)",
  "jobs.builtinText.Based_on_subtitle_settings_interval":
    "Según el intervalo de los ajustes de subtítulos",
  "jobs.builtinText.Encode_pending_artwork_Run_now_overrides_the_nightly_window_Waiting_for_pending_artwork":
    "Codifica las imágenes pendientes. Ejecutar ahora anula la ventana nocturna. Esperando imágenes pendientes.",
  "providerConfig.Known_provider": "Proveedor conocido",
  "providerConfig.Base_URL": "URL base",
  "providerConfig.API_Key": "Clave de API",
  "providerConfig.API_key": "Clave de API",
  "providerConfig.API_Path": "Ruta de la API",
  "providerConfig.API_path": "Ruta de la API",
  "providerConfig.Host": "Host",
  "providerConfig.Hostname": "Nombre de host",
  "providerConfig.Port": "Puerto",
  "providerConfig.Username": "Nombre de usuario",
  "providerConfig.Password": "Contraseña",
  "providerConfig.Category": "Categoría",
  "providerConfig.Categories": "Categorías",
  "providerConfig.Tags": "Etiquetas",
  "providerConfig.Priority": "Prioridad",
  "providerConfig.Default": "Predeterminado",
  "providerConfig.Custom": "Personalizado",
  "providerConfig.None": "Ninguno",
  "providerConfig.Timeout": "Tiempo de espera",
  "providerConfig.Request_timeout": "Tiempo de espera de la petición",
  "providerConfig.Use_SSL": "Usar SSL",
  "providerConfig.Verify_SSL": "Verificar SSL",
  "providerConfig.Verify_SSL_certificate": "Verificar el certificado SSL",
  "providerConfig.URL_Base": "Base de URL",
  "providerConfig.URL_base": "Base de URL",
  "providerConfig.URL_Path": "Ruta de URL",
  "providerConfig.Download_directory": "Directorio de descargas",
  "providerConfig.Completed_directory": "Directorio de completadas",
  "providerConfig.Polling_interval": "Intervalo de sondeo",
  "providerConfig.Rate_limit": "Límite de frecuencia",
  "providerConfig.Search_limit": "Límite de búsqueda",
  "providerConfig.Page_size": "Tamaño de página",
  "providerConfig.Proxy": "Proxy",
  "providerConfig.Enable_RSS": "Activar RSS",
  "providerConfig.Enable_search": "Activar búsqueda",
  "providerConfig.Seed_ratio": "Ratio de siembra",
  "providerConfig.Seed_time": "Tiempo de siembra",
  "providerConfig.Minimum_seeders": "Seeders mínimos",
  "providerConfig.about": "Acerca de {{label}}",
  "providerConfig.browse": "Examinar {{label}}",
  "providerConfig.select": "Seleccionar {{label}}",
  "jobs.artworkWindow":
    "Diaria de {{start}} a {{end}}, hora local del host; ahora en el host: {{clock}}",
  "uiAttr.Replace_download": "Sustituir descarga",
  "uiAttr.Keep_current": "Mantener la actual",
  "uiAttr.Revoke_key": "Revocar clave",
  "uiAttr.Cancel": "Cancelar",
  "uiAttr.All": "Todo",
  "uiAttr.Global": "Global",
  "uiAttr.Apply_update": "Aplicar actualización",
  "uiAttr.Uninstall": "Desinstalar",
  "uiAttr.Back": "Atrás",
  "permissions.MANAGE_USERS": "Gestionar usuarios",
  "permissions.MANAGE_PERMISSIONS": "Gestionar permisos",
  "permissions.MANAGE_SYSTEM_SETTINGS": "Gestionar ajustes del sistema",
  "permissions.MANAGE_CATALOG_SETTINGS": "Gestionar ajustes del catálogo",
  "permissions.MANAGE_LISTS": "Gestionar listas",
  "permissions.VIEW": "Ver",
  "permissions.MANAGE_TITLES": "Gestionar títulos",
  "permissions.RESOLVE_IMPORTS": "Resolver importaciones",
  "permissions.MANAGE_LIBRARY": "Gestionar biblioteca",
  "permissions.REQUEST": "Solicitar",
  "permissions.AUTO_APPROVE_REQUESTS": "Aprobar solicitudes automáticamente",
  "permissions.MANAGE_SUBTITLES": "Gestionar subtítulos",
  "permissions.selectAll": "Seleccionar todo",
  "permissions.unselectAll": "Deseleccionar todo",
  "permissions.facet.MOVIE": "Película",
  "permissions.facet.SERIES": "Serie",
  "permissions.facet.ANIME": "Anime",
  "apiKeys.ui.Revoked": "Revocada",
  "apiKeys.ui.Expired": "Caducada",
  "apiKeys.ui.Policy_disabled": "Desactivada por la política",
  "apiKeys.ui.Active": "Activa",
  "apiKeys.ui.Enter_a_name_for_this_API_key":
    "Introduce un nombre para esta clave de API.",
  "apiKeys.ui.API_key_copied": "Clave de API copiada",
  "apiKeys.ui.Copy_API_key": "Copiar clave de API",
  "apiKeys.ui.30_days": "30 días",
  "apiKeys.ui.90_days": "90 días",
  "apiKeys.ui.1_year": "1 año",
  "apiKeys.ui.Never": "Nunca",
  "apiKeys.ui.Creating": "Creando…",
  "apiKeys.ui.Create_API_key": "Crear clave de API",
  "apiKeys.ui.Revoking": "Revocando…",
  "apiKeys.ui.Revoke": "Revocar",
  "jobs.artworkWait.nightly":
    "Codifica las imágenes pendientes. Ejecutar ahora anula la ventana nocturna. Esperando la ventana nocturna.",
  "jobs.artworkWait.scan":
    "Codifica las imágenes pendientes. Ejecutar ahora anula la ventana nocturna. Esperando los escaneos de biblioteca.",
  "auth.mfaVerify": "Verificar",
  "auth.mfaVerifying": "Verificando",
  "oauth.authorizeClient": "Autorizar {{name}}",
  "oauth.authorizeIntegration": "Autorizar integración",
  "oauth.ui.ready": "listo",
  "oauth.ui.exactCallback": "URL de retorno exacta: {{url}}",
  "oauth.ui.editApplication": "Editar {{name}}",
  "apiKeys.ui.Action": "Acción",
  "apiKeys.ui.Managed": "Gestionada",
  "apiKeys.ui.Actor": "Actor",
  "apiKeys.ui.Created": "Creada",
  "apiKeys.ui.Last_used": "Último uso",
  "apiKeys.ui.revokeDescription":
    "“{{label}}” dejará de funcionar de inmediato. No se puede deshacer.",
  "routeError.serverStatusText":
    "El servidor devolvió un error ({{status}} {{statusText}}).",
  "routeError.technicalDetails": "Detalles técnicos",
  "routeError.retry": "Reintentar",
  "mediaFile.bitDepthValue": "{{depth}} bits",
  "setup.sourceImportProgress": "Importando orígenes",
  "setup.sourceImportInvalidRequest":
    "Un origen seleccionado no está disponible. Actualiza la detección de orígenes y vuelve a seleccionarlo.",
  "setup.sourceImportSelectionChanged":
    "Las selecciones de orígenes enviadas son fijas. Reintenta los orígenes fallidos desde el Resumen.",
  "setup.sourceImportNotOwned":
    "Esta importación de orígenes no está disponible para tu cuenta.",
  "setup.sourceImportQueueFull":
    "La capacidad de importación de orígenes está llena. Inténtalo de nuevo cuando termine otra importación.",
  "setup.sourceImportActive": "Esta importación de orígenes sigue en curso.",
  "setup.sourceImportNotRetryable":
    "Solo se pueden reintentar u omitir los orígenes fallidos o interrumpidos.",
  "setup.sourceImportUnresolved":
    "Reintenta u omite explícitamente los orígenes pendientes antes de finalizar la configuración.",
  "setup.sourceImportCredentialRequired":
    "Introduce la credencial del origen antes de continuar.",
  "setup.sourceImportConfigConflict":
    "La configuración reservada cambió. Revisa el origen antes de reintentar.",
  "setup.sourceImportSourceNotReady":
    "Espera a que termine la detección de orígenes antes de continuar.",
  "setup.sourceImportResume": "Reconectar con el progreso",
  "setup.sourceImportLoading":
    "Cargando el progreso de la importación de orígenes",
  "setup.sourceImportCredential": "Credencial corregida para {{name}}",
  "setup.sourceImportRetry": "Reintentar orígenes fallidos",
  "setup.sourceImportSkip": "Omitir este origen",
  "setup.sourceImportItemFailed":
    "Comprueba la conexión y las credenciales y luego reintenta u omite.",
  "setup.sourceImportState.queued": "En cola",
  "setup.sourceImportState.installing": "Instalando proveedor",
  "setup.sourceImportState.checking": "Comprobando conexión",
  "setup.sourceImportState.saving": "Guardando configuración",
  "setup.sourceImportState.succeeded": "Importado",
  "setup.sourceImportState.failed": "Fallido",
  "setup.sourceImportState.interrupted": "Interrumpido",
  "setup.sourceImportState.skipped": "Omitido",
  "setup.fetchingMonitoredStatus": "Obteniendo el estado de monitorización…",
  "setup.fetchingMonitoredStatusDetail":
    "Obteniendo en segundo plano el estado de monitorización de cada título desde tus instancias.",
  "setup.monitoredStatusSynced": "Estado de monitorización sincronizado",
  "setup.monitoredStatusSyncedDetail":
    "Se obtuvo el estado de monitorización de todos los títulos desde tus instancias.",
  "setup.importGateHint":
    "La importación no puede terminar hasta que se complete la sincronización del estado de monitorización.",
  "setup.importGateDoneHint": "Hecho: ya puedes terminar la importación.",
  "setup.titlesFetched": "{{fetched}} / {{total}} títulos",
  "setup.importWarmupFailedTitle":
    "La sincronización del estado de monitorización falló",
  "setup.importWarmupFailedDetail":
    "Scryer no pudo terminar de obtener el estado de monitorización de tus instancias. Revisa las conexiones e inténtalo de nuevo.",
  "setup.importWarmupRetrying": "Reiniciando la sincronización…",
  "setup.importWarmupSessionExpiredTitle":
    "La preparación de la importación caducó",
  "setup.importWarmupSessionExpired":
    "La preparación de tu importación ya no está disponible: puede que Scryer se haya reiniciado o que haya estado inactiva demasiado tiempo. Vuelve a conectarte a tus instancias para empezar una importación nueva.",
  "setup.importReconnect": "Volver a conectar",
  "setup.applyingImport": "Aplicando la importación…",
  "setup.applyingImportDetail":
    "Escribiendo el estado de monitorización importado en tus bibliotecas. Sigue ejecutándose aunque salgas de la página.",
  "setup.importApplied": "Importación aplicada",
  "setup.importAppliedDetail":
    "El estado de monitorización de todos los títulos importados se escribió en tus bibliotecas.",
  "setup.importFinalizeFailedTitle": "No se pudo terminar la importación",
  "setup.importFileEvidence":
    "{{source}} aportó los detalles de lanzamiento de {{direct}} archivos directamente y de {{history}} más mediante el historial de descargas.",
  "setup.importFileEvidencePartial":
    "No se pudieron leer algunos detalles de archivos o parte del historial de descargas. El escaneo usará los detalles de lanzamiento disponibles.",
  "settings.libraryScanArrEvidence":
    "Los detalles de lanzamiento vinieron de archivos de Arr para {{direct}} archivos y del historial vinculado para {{history}} más. Conflictos omitidos: {{conflicts}}.",
  "setup.titlesApplied": "{{applied}} / {{total}} títulos",
  "setup.importUnmappedRootsNotice":
    "Algunas carpetas de origen detectadas aún necesitan una biblioteca. Vuelve al paso Bibliotecas para asignarlas antes de terminar.",
  "qualityProfile.decisionOrder": "Orden de decisión",
  "qualityProfile.decisionOrderInfo":
    "Cuando dos lanzamientos cumplen este perfil, Scryer revisa estos pasos desde arriba. Decide el primer paso que los distingue. La puntuación siempre decide al final.",
  "qualityProfile.decisionGateQualityTier": "Nivel de calidad",
  "qualityProfile.decisionGateQualityTierDescription":
    "Gana el lanzamiento del nivel situado más arriba en la preferencia de calidad de este perfil.",
  "qualityProfile.decisionGateRevision": "PROPER/REPACK",
  "qualityProfile.decisionGateRevisionDescription":
    "Dentro del mismo nivel y grupo de lanzamiento, gana un PROPER o REPACK más reciente.",
  "qualityProfile.decisionGatePreferredLanguage": "Idioma preferido",
  "qualityProfile.decisionGatePreferredLanguageDescription":
    "Gana el lanzamiento cuyo audio está más arriba en los idiomas de audio preferidos de la biblioteca.",
  "qualityProfile.decisionGateOptionalLanguages": "Idiomas opcionales",
  "qualityProfile.decisionGateOptionalLanguagesDescription":
    "Gana el lanzamiento que incluye más idiomas de audio opcionales de la biblioteca.",
  "qualityProfile.decisionGateUnknown": "Paso desconocido ({{value}})",
  "qualityProfile.decisionGateUnknownDescription":
    "Esta versión de la aplicación web no reconoce este paso. Se mantiene en su lugar.",
  "qualityProfile.decisionGateScore": "Puntuación",
  "qualityProfile.decisionGateScoreDescription":
    "Gana la puntuación más alta. La puntuación es siempre el último paso.",
  "qualityProfile.decisionScoreLocked": "Siempre al final",
  "qualityProfile.decisionStepRemove": "Quitar {{value}} del orden de decisión",
  "qualityProfile.decisionStepAdd": "Añadir {{value}} al orden de decisión",
  "qualityProfile.decisionAvailableSteps": "Pasos sin usar",
  "qualityProfile.decisionAllStepsInUse": "Todos los pasos están en uso.",
  "qualityProfile.decisionWarningTierAbsent":
    "Sin el paso de nivel de calidad, un lanzamiento de nivel inferior puede reemplazar un archivo de nivel superior y el nivel de corte no se aplica. Solo la puntuación de corte detiene la búsqueda de mejoras; sin ella, el perfil queda satisfecho en cuanto tiene un archivo.",
  "qualityProfile.decisionNoteTierBelowLanguage":
    "Un paso de idioma va antes del nivel de calidad, así que un lanzamiento de nivel inferior en un idioma preferido puede reemplazar un archivo de nivel superior.",
  "qualityProfile.decisionNoteRevisionAbsent":
    "Sin el paso PROPER/REPACK, los lanzamientos PROPER y REPACK no reciben preferencia automática. Las reglas de puntuación aún pueden premiarlos.",
  "qualityProfile.decisionNoteLanguageGates":
    "Los pasos de idioma solo tienen efecto si la biblioteca tiene idiomas de audio preferidos u opcionales configurados.",
  "qualityProfile.cutoffTierNotApplicable":
    "No se aplica sin el paso de nivel de calidad en el orden de decisión.",
  "error.reason.INTERFACE_QUALITY_PROFILE_DECISION_PIPELINE_DUPLICATE_GATE":
    "Cada paso solo puede aparecer una vez en el orden de decisión de un perfil de calidad.",
  "qualityProfile.qualityPreferenceHelp":
    "La preferencia más alta primero. Los lanzamientos se comparan según este orden en el paso de nivel de calidad del orden de decisión. Los niveles nuevos se añaden con la preferencia más baja.",
  "qualityProfile.moveQualityTierUp": "Subir {{value}}",
  "qualityProfile.moveQualityTierDown": "Bajar {{value}}",
  "qualityProfile.dragQualityTier": "Arrastra para reordenar {{value}}",
  "qualityProfile.decidedBy": "Decidido por: {{step}}",
  "qualityProfile.cutoffScore": "Puntuación de corte",
  "qualityProfile.cutoffScoreInfo":
    "Cuando el archivo en disco alcanza esta puntuación, el perfil deja de buscar mejoras. Déjalo vacío para no usar puntuación de corte.",
  "qualityProfile.cutoffScorePlaceholder": "Sin puntuación de corte",
  "qualityProfile.decisionStepDrag": "Arrastra para reordenar {{value}}",
  "qualityProfile.decisionStepMoveUp": "Subir {{value}}",
  "qualityProfile.decisionStepMoveDown": "Bajar {{value}}",
  "ruleOutput.lifecycle.add_tags": "Añadir etiquetas",
  "ruleOutput.lifecycle.remove_tags": "Quitar etiquetas",
  "ruleOutput.lifecycle.set_quality_profile": "Cambiar perfil de calidad",
  "ruleOutput.lifecycle.monitor": "Monitorizar",
  "ruleOutput.lifecycle.search": "Buscar",
  "ruleOutput.lifecycle.fetch_subtitles": "Obtener subtítulos",
  "ruleOutput.lifecycle.move_to_library": "Mover a la biblioteca",
  "ruleOutput.lifecycle.move_to_root": "Mover a la carpeta raíz",
  "ruleOutput.lifecycle.unmonitor": "Dejar de monitorizar",
  "ruleOutput.lifecycle.delete_files": "Eliminar archivos",
  "ruleOutput.lifecycle.delete_title": "Eliminar título y archivos",
  "ruleOutput.lifecycle.notify": "Notificar",
  "ruleOutput.lifecycle.monitor_season": "Monitorizar temporada",
  "ruleOutput.lifecycle.fetch_season_subtitles":
    "Obtener subtítulos de la temporada",
  "ruleOutput.lifecycle.unmonitor_season": "Dejar de monitorizar la temporada",
  "ruleOutput.lifecycle.delete_season_files":
    "Eliminar archivos de la temporada",
  "ruleOutput.lifecycle.notify_season": "Notificar sobre la temporada",
  "ruleOutput.lifecycle.monitor_episode": "Monitorizar episodio",
  "ruleOutput.lifecycle.fetch_episode_subtitles":
    "Obtener subtítulos del episodio",
  "ruleOutput.lifecycle.unmonitor_episode": "Dejar de monitorizar el episodio",
  "ruleOutput.lifecycle.delete_episode_files": "Eliminar archivos del episodio",
  "ruleOutput.lifecycle.notify_episode": "Notificar sobre el episodio",
  "ruleSubject.lifecycle.title": "Título",
  "ruleSubject.lifecycle.season": "Temporada",
  "ruleSubject.lifecycle.episode": "Episodio",
  "ruleOutput.lifecycle.notify.placeholder": "Texto de la notificación",
  "ruleOutput.request.approve": "Aprobar",
  "ruleOutput.request.deny": "Denegar",
  "ruleOutput.request.manual": "Retener para revisión",
  "ruleOutput.request.set_quality_profile": "Perfil de calidad",
  "ruleOutput.request.set_lease_days": "Concesión",
  "ruleOutput.request.set_lease_days.placeholder":
    "Días, o 0 para conservar para siempre",
  "ruleOutput.request.set_monitor": "Monitorización",
  "ruleOutput.request.set_monitor_seasons": "Temporadas monitorizadas",
  "ruleOutput.request.set_monitor_seasons.placeholder":
    "Números de temporada, separados por comas",
  "ruleOutput.request.set_required_audio_languages":
    "Idiomas de audio obligatorios",
  "ruleOutput.request.set_preferred_audio_languages":
    "Idiomas de audio preferidos",
  "ruleOutput.request.disable_quality_profiles":
    "Desactivar perfiles de calidad",
  "ruleOutput.request.add_tags": "Añadir etiquetas",
  "ruleOutput.request.notify": "Notificar",
  "ruleOutput.request.mark_bad": "Marcar archivo como defectuoso",
  "ruleOutput.request.reject_report": "Rechazar informe",
  "ruleOutput.request.notify.placeholder": "Texto de la notificación",
  "ruleOutput.request.reasons": "Códigos de motivo",
  "ruleOutput.request.reasons.placeholder": "Un código de motivo por línea",
  "settings.proxyReachThrough": "Acceder a través de",
  "settings.proxyReachThroughHelp":
    "Scryer envía sus solicitudes a este solucionador a través del proxy de transporte o túnel elegido. Directo accede al solucionador desde la propia red de Scryer.",
  "error.reason.INTEGRATION_PROXY_REACH_THROUGH_IS_SOLVER":
    "No se puede acceder a un solucionador de desafíos a través de otro solucionador de desafíos.",
  "error.reason.INTEGRATION_PROXY_REACH_THROUGH_SELF":
    "No se puede acceder a un solucionador de desafíos a través de sí mismo.",
  "error.reason.INTEGRATION_PROXY_REACH_THROUGH_NOT_FOUND":
    "No se encontró el proxy o túnel para acceder al solucionador.",
  "error.reason.INTEGRATION_PROXY_REACH_THROUGH_DISABLED":
    "El proxy o túnel para acceder al solucionador está desactivado.",
  "error.reason.INTEGRATION_PROXY_REACH_THROUGH_REQUIRES_SOLVER":
    "Solo se puede acceder a un solucionador de desafíos a través de otro proxy.",
  "error.reason.INTEGRATION_PROXY_CONFIG_REACHED_THROUGH_BY_SOLVERS":
    "Se accede a uno o más solucionadores de desafíos a través de este proxy. Cámbialos primero.",
  "tours.onboarding.welcome.title": "Te damos la bienvenida a Scryer",
  "tours.onboarding.welcome.body":
    "Scryer busca, descarga y organiza tus películas, series y anime. Aquí tienes un recorrido rápido; puedes omitirlo cuando quieras.",
  "tours.onboarding.search.title": "Busca cualquier cosa",
  "tours.onboarding.search.body":
    "Encuentra un título, un ajuste o una acción desde cualquier lugar. Pulsa ⌘K o Ctrl+K para abrir la búsqueda con el teclado.",
  "tours.onboarding.libraries.title": "Tus bibliotecas",
  "tours.onboarding.libraries.body":
    "Películas, series y anime tienen cada uno su biblioteca: lo que tienes, lo que falta y lo que está en camino.",
  "tours.onboarding.discover.title": "Descubre y solicita",
  "tours.onboarding.discover.body":
    "Explora sugerencias basadas en tus bibliotecas, solicita un título y sigue cada solicitud en Solicitudes.",
  "tours.onboarding.lists.title": "Listas",
  "tours.onboarding.lists.body":
    "Sigue listas de proveedores como Trakt o tu lista de seguimiento de Plex. Scryer las mantiene sincronizadas y añade o solicita sus títulos por ti.",
  "tours.onboarding.activity.title": "Actividad",
  "tours.onboarding.activity.body":
    "Descargas e importaciones en tiempo real, y todo lo que necesita una decisión tuya.",
  "tours.onboarding.indexers.title": "Indexadores y clientes de descarga",
  "tours.onboarding.indexers.body":
    "Scryer necesita al menos un indexador para encontrar lanzamientos y un cliente de descarga para obtenerlos. Los clientes de descarga están justo debajo.",
  "tours.onboarding.indexers.action": "Añadir un indexador",
  "tours.onboarding.qualityProfiles.title": "Perfiles de calidad",
  "tours.onboarding.qualityProfiles.body":
    "Un perfil de calidad define qué calidades puede tener un título y cuándo Scryer sigue buscando un lanzamiento mejor.",
  "tours.onboarding.rules.title": "Reglas",
  "tours.onboarding.rules.body":
    "Las reglas puntúan los lanzamientos para que Scryer prefiera los que quieres y descarte los que no.",
  "tours.onboarding.mediaServers.title": "Servidores multimedia",
  "tours.onboarding.mediaServers.body":
    "Conecta Jellyfin / Silo, Plex o Emby para que Scryer sepa lo que has visto. Para que tu servidor se actualice cuando Scryer importe algo, instala también el plugin de ese servidor en Plugins.",
  "tours.onboarding.notifications.title": "Notificaciones",
  "tours.onboarding.notifications.body":
    "Entérate de capturas, importaciones y todo lo que requiera atención, donde prefieras. Añade servicios desde este panel de Plugins. Jellyfin / Silo, Plex y Emby también están aquí: tu servidor solo se actualiza tras una importación cuando instalas su plugin desde este panel, aunque ya esté conectado en Servidores multimedia.",
  "tours.onboarding.plugins.title": "Plugins",
  "tours.onboarding.plugins.body":
    "Los plugins añaden indexadores, clientes de descarga y servicios de notificación. Instálalos y actualízalos aquí.",
  "tours.stepOf": "Paso {{current}} de {{total}}",
  "tours.skip": "Omitir recorrido",
  "tours.back": "Atrás",
  "tours.next": "Siguiente",
  "tours.done": "Listo",
  "tours.saveFailed":
    "No se pudo guardar el progreso del recorrido, así que podría volver a aparecer.",
  "error.reason.FILM_LINK_OTHER_TITLE_BUSY":
    "El otro título está ocupado con otro cambio. Inténtalo de nuevo cuando termine.",
  "error.reason.FILM_LINK_SHARING_UNKNOWN":
    "No se pudo saber si los dos nombres son un mismo archivo, así que no se cambió nada.",
  "error.reason.FILM_LINK_PERMISSION_DENIED":
    "No tienes permiso para cambiar el otro título.",
  "error.reason.FILM_LINK_NOT_FOUND":
    "El otro título o su archivo ya no existe.",
  "error.reason.FILM_LINK_UNEXPECTED_FAILURE":
    "No se pudo gestionar el archivo de película compartido por un error inesperado.",
  "error.reason.MEDIA_UPGRADE_REPLACES_BAD_FILE":
    "Esto reemplazaría un archivo marcado como defectuoso para el título, así que queda pendiente de revisión.",
  "error.reason.MEDIA_REMEDIATION_NOT_AVAILABLE":
    "Este informe no es apto para la acción seleccionada.",
  "error.reason.MEDIA_RECYCLE_FAILED": "No se pudo eliminar el archivo.",
  "error.reason.MEDIA_DETAILS_TOO_LONG":
    "Los detalles son demasiado largos. Usa como máximo 4096 caracteres.",
  "error.reason.MEDIA_REASON_REQUIRES_DETAILS":
    "Describe el problema cuando el motivo es Otra cosa.",
  "error.reason.MEDIA_REASON_UNKNOWN": "No se reconoce ese motivo de informe.",
  "error.reason.MEDIA_RECYCLE_HARDLINKED_FILE":
    "Este archivo tiene otros enlaces duros, así que eliminarlo no liberaría espacio. Márcalo como defectuoso en su lugar.",
  "error.reason.MEDIA_RECYCLE_HARDLINKED_DOWNLOAD_COPY":
    "Este archivo tiene un enlace duro con su copia de descarga. Elimina ambos nombres o cancela.",
  "error.reason.MEDIA_RECYCLE_UNSUPPORTED_PLATFORM":
    "Eliminar un archivo reportado no es compatible con esta plataforma. Márcalo como defectuoso en su lugar.",
  "error.reason.MEDIA_RESTORE_MATCHES_BAD_FILE":
    "Este elemento es un archivo marcado como defectuoso para su título. Confirma para restaurarlo y quitarle la marca.",
  "settings.posterOverlays.pushItemSeasons": "Pósteres de temporada:",
  "settings.posterOverlays.pushItemEpisodes": "Imágenes de episodio:",
  "settings.posterOverlays.pushItemBadged": "{{count}} con cuenta atrás",
  "settings.posterOverlays.pushItemUnsupported":
    "{{count}} no admitidos por el servidor",
  "settings.posterOverlays.pushItemSkipped": "{{count}} omitidos",
  "settings.posterOverlays.showDeletionDates":
    "Mostrar fechas de eliminación del ciclo de vida",
  "settings.posterOverlays.showDeletionDatesHelp":
    "Los títulos, temporadas y episodios que una regla de ciclo de vida va a eliminar muestran una insignia «se va en N días» en los servidores multimedia con el envío de pósteres activado y en Scryer. No hace falta activar las superposiciones de la biblioteca.",
  "error.reason.MEDIA_SERVER_SILO_API_URL_INVALID":
    "La dirección de la API de Silo debe ser una URL HTTP o HTTPS sin credenciales, consulta ni fragmento.",
  "error.reason.MEDIA_SERVER_SILO_NOT_DETECTED":
    "La dirección de la API de Silo no respondió como Silo.",
  "settings.mediaServerSiloApiUrl": "Dirección de la API de Silo",
  "settings.mediaServerSiloApiUrlHelp":
    "Para una conexión de Jellyfin servida por Silo: la dirección de la API propia de Silo, que Scryer usa para lo que la API de Jellyfin no permite, como enviar superposiciones de pósteres. Déjala vacía para Jellyfin.",
  "settings.mediaServerSiloDetected": "Silo detectado",
  "settings.posterOverlays.title": "Superposiciones de pósteres",
  "settings.posterOverlays.navTemplates": "Plantillas de biblioteca",
  "settings.posterOverlays.navCollections": "Listas y colecciones",
  "settings.posterOverlays.navSync": "Sincronización",
  "settings.posterOverlays.collectionsDescription":
    "Pósteres de las listas que se muestran en Plex como colecciones. Elige en la página Listas qué listas se convierten en colecciones y en qué orden.",
  "settings.posterOverlays.description":
    "Insignias de calidad (resolución, HDR, audio, edición) dibujadas sobre los pósteres a partir de los propios archivos multimedia de cada título. Los originales se conservan y los pósteres se regeneran automáticamente tras las importaciones y mejoras.",
  "settings.posterOverlays.loadError":
    "No se pudieron cargar los ajustes de superposiciones de pósteres.",
  "settings.posterOverlays.saveError": "No se pudo guardar el cambio.",
  "settings.posterOverlays.revertError":
    "No se pudieron restaurar los pósteres.",
  "settings.posterOverlays.validateError": "No se pudo comprobar la plantilla.",
  "settings.posterOverlays.statusTitle": "Estado",
  "settings.posterOverlays.counts":
    "{{rendered}} de {{total}} pósteres de las bibliotecas habilitadas llevan superposiciones.",
  "settings.posterOverlays.failedCount": "{{count}} no se pudieron dibujar.",
  "settings.posterOverlays.noArtworkCount":
    "{{count}} aún no tienen imagen de póster sobre la que dibujar; se dibujarán cuando los metadatos aporten un póster.",
  "settings.posterOverlays.rebuild": "Regenerar ahora",
  "settings.posterOverlays.rebuildQueued":
    "Regeneración de superposiciones iniciada. Los pósteres sin cambios se omiten.",
  "settings.posterOverlays.passRunning":
    "Regenerando: {{processed}} de {{total}} títulos comprobados, {{rendered}} redibujados.",
  "settings.posterOverlays.passQueued": "Regeneración en cola.",
  "settings.posterOverlays.pushTitle": "Servidores multimedia",
  "settings.posterOverlays.pushHelp":
    "Envía cada póster con superposición al elemento con el que su título está emparejado en el servidor. Los pósteres de Plex se bloquean, y Plex no se toca durante sus horas de mantenimiento programado. Una conexión de Jellyfin detectada como Silo recibe los pósteres mediante la API propia de Silo. Un póster que cambies después en el servidor no se toca. Al desactivar un servidor se le devuelve cada póster sin superposición.",
  "settings.posterOverlays.pushFor": "Enviar pósteres a {{server}}",
  "settings.posterOverlays.pushOn": "Los pósteres se enviarán a {{server}}.",
  "settings.posterOverlays.pushOff":
    "Los pósteres sin superposición se devolverán a {{server}}.",
  "settings.posterOverlays.pushCounts": "{{count}} al día",
  "settings.posterOverlays.pushChangedCount":
    "{{count}} cambiados allí y sin tocar",
  "settings.posterOverlays.pushFailedCount": "{{count}} con error",
  "settings.posterOverlays.pushUnavailable":
    "No accesible: la conexión está desactivada o no tiene credenciales.",
  "settings.posterOverlays.pushSilo": "Silo",
  "settings.posterOverlays.pushNoServers":
    "Aún no hay conexiones a servidores multimedia. Añade una en Servidores multimedia.",
  "settings.posterOverlays.pushLoadError":
    "No se pudieron cargar los servidores multimedia.",
  "settings.posterOverlays.refusal.unavailable":
    "Las superposiciones de pósteres no están disponibles en este servidor.",
  "settings.posterOverlays.refusal.reconcileIntervalTooShort":
    "Entre dos comprobaciones completas debe haber al menos 15 minutos.",
  "settings.posterOverlays.refusal.templateNameEmpty":
    "Ponle un nombre a la plantilla.",
  "settings.posterOverlays.refusal.previewFacetUnknown":
    "Los pósteres de vista previa proceden de bibliotecas de películas, series o anime.",
  "settings.posterOverlays.refusal.pushProviderUnsupported":
    "No se pueden enviar pósteres a este tipo de servidor.",
  "settings.posterOverlays.refusal.pushFormatUnsupported":
    "El servidor no acepta pósteres en este formato de imagen.",
  "settings.posterOverlays.refusal.pushImageTooLarge":
    "El póster siguió siendo demasiado grande para enviarlo tras reducirlo.",
  "settings.posterOverlays.refusal.plexCollectionsUnavailable":
    "Las colecciones de Plex no están disponibles en este servidor.",
  "settings.posterOverlays.refusal.collectionListNotPublic":
    "Solo las listas públicas pueden mostrarse en Plex como colecciones.",
  "settings.posterOverlays.refusal.collectionNotShown":
    "Primero muestra esta lista en Plex como colección.",
  "settings.posterOverlays.refusal.collectionProviderNotShown":
    "Ninguna lista de este proveedor se muestra en Plex.",
  "settings.posterOverlays.refusal.collectionColourInvalid":
    "Usa un color escrito como #rrggbb.",
  "settings.posterOverlays.refusal.collectionTextTooLong":
    "La etiqueta puede tener como máximo 60 caracteres.",
  "settings.posterOverlays.refusal.collectionLogoTooLarge":
    "El logotipo puede ocupar como máximo 2 MB.",
  "settings.posterOverlays.refusal.collectionLogoUnsupported":
    "Los logotipos pueden ser imágenes PNG, JPEG o WebP.",
  "settings.posterOverlays.refusal.collectionLogoSourceUnknown":
    "El logotipo debe venir del proveedor o de una subida, o quedar sin logotipo.",
  "settings.posterOverlays.revertAll": "Restaurar todo a los originales",
  "settings.posterOverlays.revertConfirmTitle":
    "¿Restaurar todos los pósteres?",
  "settings.posterOverlays.revertConfirm":
    "Las superposiciones se desactivan en todas las bibliotecas y cada póster vuelve a servirse desde su original. Las superposiciones dibujadas se eliminan; los originales se conservan.",
  "settings.posterOverlays.reverted":
    "{{count}} pósteres restaurados a sus originales.",
  "settings.posterOverlays.librariesTitle": "Bibliotecas",
  "settings.posterOverlays.library": "Biblioteca",
  "settings.posterOverlays.template": "Plantilla",
  "settings.posterOverlays.enabled": "Habilitado",
  "settings.posterOverlays.enableFor":
    "Superposiciones de pósteres para {{library}}",
  "settings.posterOverlays.builtinTemplate": "Integrada",
  "settings.posterOverlays.countdownTitle": "Cuenta atrás de eliminación",
  "settings.posterOverlays.countdownTemplate": "Plantilla de cuenta atrás",
  "settings.posterOverlays.countdownTemplateHelp": "Dibuja la insignia que indica cuándo se va un título, en los pósteres de Scryer y en los servidores multimedia. Las tarjetas de episodio mantienen la insignia integrada de una línea.",
  "settings.posterOverlays.countdownStyle.cornerRibbon": "Cinta de esquina, arriba a la derecha",
  "settings.posterOverlays.countdownStyle.cornerRibbonLeft": "Cinta de esquina, arriba a la izquierda",
  "settings.posterOverlays.countdownStyle.flag": "Banderín",
  "settings.posterOverlays.countdownStyle.bookmark": "Marcapáginas",
  "settings.posterOverlays.countdownStyle.badge": "Insignia",
  "settings.posterOverlays.newCountdownTemplate": "Nueva plantilla de cuenta atrás",
  "settings.posterOverlays.refusal.countdownTemplateUnknown": "Esa plantilla de cuenta atrás ya no existe. Elige otra.",
  "settings.posterOverlays.renderingTitle": "Dibujo",
  "settings.posterOverlays.reconcileHours": "Comprobación de seguridad (horas)",
  "settings.posterOverlays.reconcileHelp":
    "Con qué frecuencia se vuelve a comprobar cada póster en busca de cambios perdidos e imágenes nuevas. Las comprobaciones solo se hacen de noche, entre las 3 y las 9 de la mañana.",
  "settings.posterOverlays.settingsSaved":
    "Ajustes de superposiciones guardados.",
  "settings.posterOverlays.settingsInvalid":
    "Introduce un número en ambos ajustes.",
  "settings.posterOverlays.templatesTitle": "Plantillas",
  "settings.posterOverlays.newTemplate": "Nueva plantilla",
  "settings.posterOverlays.noTemplates":
    "No hay plantillas personalizadas. Las bibliotecas usan la plantilla integrada.",
  "settings.posterOverlays.templateName": "Nombre",
  "settings.posterOverlays.templateNameRequired":
    "Ponle un nombre a la plantilla.",
  "settings.posterOverlays.templateSvg": "SVG",
  "settings.posterOverlays.templateHelp":
    "Formato de plantilla versión {{version}}. Campos: {{fields}}.",
  "settings.posterOverlays.validate": "Comprobar plantilla",
  "settings.posterOverlays.addBadge": "Añadir insignia",
  "settings.posterOverlays.badges": "Insignias",
  "settings.posterOverlays.noBadges": "Aún no hay insignias. Añade una arriba.",
  "settings.posterOverlays.removeBadge": "Quitar insignia",
  "settings.posterOverlays.badgeKindResolution": "Resolución",
  "settings.posterOverlays.badgeKindHdr": "HDR",
  "settings.posterOverlays.badgeKindAudio": "Sonido",
  "settings.posterOverlays.badgeKindEdition": "Edición",
  "settings.posterOverlays.badgeKindStatus": "Estado de la serie",
  "settings.posterOverlays.badgeKindRatings": "Valoraciones",
  "settings.posterOverlays.ratingSources": "Fuentes",
  "settings.posterOverlays.ratingSourcesNone": "Elegir fuentes",
  "settings.posterOverlays.ratingsHelp":
    "Cada fuente tiene un recuadro con su logotipo y su puntuación. Los recuadros de fuentes de las que un título no tiene puntuación se omiten y el resto se junta. La vista previa muestra las puntuaciones del título de vista previa.",
  "settings.posterOverlays.ratingLayout": "Logotipo",
  "settings.posterOverlays.ratingLayoutAbove": "Encima de la puntuación",
  "settings.posterOverlays.ratingLayoutBeside": "Junto a la puntuación",
  "settings.posterOverlays.stackDirection": "Apilar",
  "settings.posterOverlays.stackDown": "Hacia abajo",
  "settings.posterOverlays.stackUp": "Hacia arriba",
  "settings.posterOverlays.stackRight": "Hacia la derecha",
  "settings.posterOverlays.stackLeft": "Hacia la izquierda",
  "settings.posterOverlays.stackGap": "Separación",
  "settings.posterOverlays.textFit": "Ajuste del texto",
  "settings.posterOverlays.textFitOff": "Tamaño fijo",
  "settings.posterOverlays.textFitShrink": "Reducir para que quepa",
  "settings.posterOverlays.textFitWrap": "Ajustar en hasta {{lines}} líneas",
  "settings.posterOverlays.formatLogos": "Mostrar logotipos de formato",
  "settings.posterOverlays.formatLogosHelp":
    "Dibuja Dolby Vision, HDR10+, HDR, Dolby Atmos, TrueHD, Digital Plus, DTS-HD e IMAX como sus logotipos, al tamaño del texto. Los demás valores quedan como texto.",
  "settings.posterOverlays.badgeKindCodec": "Códec de vídeo",
  "settings.posterOverlays.badgeKindSource": "Origen",
  "settings.posterOverlays.badgeKindCountdown": "Cuenta atrás de eliminación",
  "settings.posterOverlays.countdownToday": "Se va hoy",
  "settings.posterOverlays.countdownTomorrow": "Se va mañana",
  "settings.posterOverlays.countdownInDays": "Se va en {{count}} días",
  "settings.posterOverlays.previewOn": "Vista previa en un póster de",
  "settings.posterOverlays.previewOnMovies": "Películas",
  "settings.posterOverlays.previewOnSeries": "Series",
  "settings.posterOverlays.previewOnAnime": "Anime",
  "settings.posterOverlays.previewShuffle": "Aleatorio",
  "settings.posterOverlays.previewLibraryPosterTitle":
    "Mostrado sobre {{title}} de tu biblioteca.",
  "settings.posterOverlays.previewCatalogPosterTitle":
    "Mostrado sobre el póster pequeño de {{title}} de la biblioteca; el renderizado real usa el póster a tamaño completo.",
  "settings.posterOverlays.badgeKindCustom": "Texto",
  "settings.posterOverlays.badgeText": "Texto",
  "settings.posterOverlays.badgeTextHelp":
    "Texto fijo y marcadores de campo, por ejemplo {{example}}.",
  "settings.posterOverlays.showWhen": "Mostrar cuando",
  "settings.posterOverlays.hideWhen": "Ocultar cuando",
  "settings.posterOverlays.conditionHelp":
    "La insignia se muestra para los valores marcados en Mostrar cuando, salvo los marcados en Ocultar cuando. Ocultar tiene prioridad.",
  "settings.posterOverlays.conditionTextOnly":
    "Estas condiciones usan una sintaxis que los desplegables no pueden mostrar, así que se editan como texto: un campo (tiene valor), campo=a|b o campo!=a|b, con ; entre cláusulas.",
  "settings.posterOverlays.conditionField": "Mostrar para",
  "settings.posterOverlays.conditionFieldNone": "Siempre (sin condición)",
  "settings.posterOverlays.conditionAll": "Todos",
  "settings.posterOverlays.conditionNever": "Nunca",
  "settings.posterOverlays.editionValuesHelp":
    "Nombres de edición separados por comas, por ejemplo Director's Cut, Extended. Deja Mostrar cuando vacío para mostrarla en todas las ediciones. Ocultar tiene prioridad.",
  "settings.posterOverlays.positionX": "X",
  "settings.posterOverlays.positionY": "Y",
  "settings.posterOverlays.width": "Ancho",
  "settings.posterOverlays.height": "Alto",
  "settings.posterOverlays.fontSize": "Tamaño de fuente",
  "settings.posterOverlays.letterSpacing": "Espaciado entre letras",
  "settings.posterOverlays.cornerRadius": "Radio de las esquinas",
  "settings.posterOverlays.backgroundOpacity": "Opacidad del fondo (%)",
  "settings.posterOverlays.textColor": "Color del texto",
  "settings.posterOverlays.backgroundColor": "Color de fondo",
  "settings.posterOverlays.textAlign": "Alineación del texto",
  "settings.posterOverlays.alignLeft": "Izquierda",
  "settings.posterOverlays.alignCenter": "Centro",
  "settings.posterOverlays.alignRight": "Derecha",
  "settings.posterOverlays.coordinatesHelp":
    "Las posiciones y tamaños están en una cuadrícula de {{width}} x {{height}} que se adapta a cada póster. Arrastra una insignia en la vista previa para moverla.",
  "settings.posterOverlays.editAsSvg": "Editar como SVG",
  "settings.posterOverlays.unsupportedTemplate":
    "Esta plantilla usa SVG que el editor visual no puede mostrar, así que solo se puede editar como SVG abajo.",
  "settings.posterOverlays.resetToBuiltin":
    "Empezar de nuevo desde la plantilla integrada",
  "settings.posterOverlays.preview": "Vista previa",
  "settings.posterOverlays.previewRendering": "Dibujando vista previa",
  "settings.posterOverlays.previewLibraryPoster":
    "Mostrado sobre un póster de tu biblioteca.",
  "settings.posterOverlays.previewPlaceholder":
    "Mostrado sobre un marcador de posición: aún no hay ningún póster dibujado de este tipo de biblioteca.",
  "settings.posterOverlays.previewError": "No se pudo dibujar la vista previa.",
  "settings.posterOverlays.sampleTitle": "Valores de vista previa",
  "settings.posterOverlays.sampleChannels": "Canales",
  "settings.posterOverlays.sampleNone": "Ninguno",
  "settings.posterOverlays.sampleEditionDefault": "Montaje del director",
  "settings.posterOverlays.templateValid": "La plantilla es válida.",
  "settings.posterOverlays.deleteTemplateTitle": "¿Eliminar la plantilla?",
  "settings.posterOverlays.deleteTemplateConfirm":
    "Las bibliotecas que usan «{{name}}» pasan a la plantilla integrada y sus pósteres se regeneran.",
  "lists.plexCollection.heading": "Colección de Plex",
  "lists.plexCollection.toggle": "Mostrar esta lista en Plex como colección",
  "lists.plexCollection.help":
    "La colección lleva el nombre de la lista. Los títulos entran mientras están en la lista y salen cuando dejan de estarlo. Las colecciones que creaste en Plex nunca se modifican.",
  "lists.plexCollection.status":
    "{{pushed}} elementos de Plex están en la colección, de {{titles}} títulos de la lista.",
  "lists.plexCollection.failed":
    "No se pudieron actualizar {{count}} elementos: {{error}}",
  "lists.plexCollection.syncNow": "Sincronizar ahora las colecciones de Plex",
  "lists.plexCollection.syncQueued":
    "Sincronización de colecciones de Plex iniciada.",
  "lists.plexCollection.saveFailed":
    "No se pudo cambiar el ajuste de la colección de Plex.",
  "lists.plexCollection.syncFailed":
    "No se pudo iniciar una sincronización de colecciones de Plex.",
  "lists.plexCollection.sortTitle": "Se ordena en Plex como {{sortTitle}}",
  "lists.plexCollection.order": "Orden de las colecciones",
  "lists.plexCollection.orderTitle": "Orden de las colecciones de Plex",
  "lists.plexCollection.orderHelp":
    "Cada proveedor tiene un bloque de números, de !1000_ a !9000_, y sus listas se ordenan dentro de él. Mover una lista la mantiene en el bloque de su proveedor; mover un proveedor mueve todo su bloque. Los cambios hechos en Plex se sustituyen la próxima vez que el orden cambie aquí.",
  "lists.plexCollection.orderEmpty":
    "Aún no se muestra ninguna lista en Plex como colección.",
  "lists.plexCollection.moveUp": "Subir",
  "lists.plexCollection.moveDown": "Bajar",
  "lists.plexCollection.moveFailed":
    "No se pudo cambiar el orden de las colecciones.",
  "settings.collectionPosters.title": "Pósteres de colección",
  "settings.collectionPosters.list": "Lista",
  "settings.collectionPosters.poster": "Póster",
  "settings.collectionPosters.on": "Activado",
  "settings.collectionPosters.off": "Desactivado",
  "settings.collectionPosters.help":
    "Pósteres que Scryer dibuja para las listas que se muestran en Plex como colecciones: el logotipo del proveedor sobre el color que elijas, con el nombre de la lista o una etiqueta más corta. Scryer vuelve a subir un póster solo cuando cambias su diseño aquí; un póster cambiado en Plex no se toca hasta entonces.",
  "settings.collectionPosters.empty":
    "Aún no se muestra ninguna lista en Plex como colección. Activa una desde su lista en la página Listas.",
  "settings.collectionPosters.enabled": "Dibujar el póster de esta colección",
  "settings.collectionPosters.background": "Fondo",
  "settings.collectionPosters.label": "Etiqueta",
  "settings.collectionPosters.labelHelp":
    "Déjala vacía para mostrar el nombre de la lista.",
  "settings.collectionPosters.logoSource": "Logotipo",
  "settings.collectionPosters.logoSource.provider": "Logotipo del proveedor",
  "settings.collectionPosters.logoSource.custom": "Mi imagen",
  "settings.collectionPosters.logoSource.none": "Ninguno",
  "settings.collectionPosters.logoUpload": "Subir imagen",
  "settings.collectionPosters.logoReplace": "Sustituir imagen",
  "settings.collectionPosters.logoHelp":
    "PNG, JPEG o WebP de hasta 2 MB, escalada para caber encima de la etiqueta. Un fondo transparente queda mejor.",
  "settings.collectionPosters.logoMissing":
    "Aún no se ha subido ninguna imagen: PNG, JPEG o WebP de hasta 2 MB. Hasta entonces no se dibuja ningún logotipo.",
  "settings.collectionPosters.logoTooLarge": "Esa imagen ocupa más de 2 MB.",
  "settings.collectionPosters.logoUploaded":
    "Imagen subida; guarda el póster para usarla.",
  "settings.collectionPosters.logoUploadFailed": "No se pudo subir la imagen.",
  "settings.collectionPosters.noLogo":
    "Scryer no tiene logotipo para este proveedor.",
  "settings.collectionPosters.resetColour": "Color del proveedor",
  "settings.collectionPosters.save": "Guardar póster",
  "settings.collectionPosters.saved":
    "Póster guardado; llegará a Plex en la próxima sincronización de colecciones.",
  "settings.collectionPosters.saveFailed": "No se pudo guardar el póster.",
  "settings.collectionPosters.previewAlt":
    "Vista previa del póster de {{name}}",
  "filterBuilder.matchAria": "Cómo se combinan las condiciones de valoración",
  "filterBuilder.matchAll": "Todas",
  "filterBuilder.matchAny": "Cualquiera",
  "filterBuilder.exclude": "Excluir",
  "filterBuilder.not": "No",
  "filterBuilder.search": "Buscar...",
  "filterBuilder.any": "Cualquiera",
  "filterBuilder.excludeAria": "Excluir {{label}}",
  "filterBuilder.nothingExcluded": "Nada excluido",
  "filterBuilder.chipInclude": "Haz clic para incluir",
  "filterBuilder.chipIncluded": "Incluido; haz clic para excluir",
  "filterBuilder.chipExcluded": "Excluido; haz clic para quitar",
  "filterBuilder.legendInclude": "Incluir",
  "filterBuilder.legendExclude": "Excluir",
  "filterBuilder.legendCycle": "Vuelve a hacer clic para cambiar",
  "filterBuilder.removeCondition": "Quitar condición",
  "filterBuilder.atLeast": "al menos",
  "filterBuilder.atMost": "como máximo",
  "filterBuilder.exactly": "exactamente",
  "filterBuilder.between": "entre",
  "filterBuilder.inNext": "en los próximos",
  "filterBuilder.inLast": "en los últimos",
  "filterBuilder.notInNext": "no en los próximos",
  "filterBuilder.notInLast": "no en los últimos",
  "filterBuilder.before": "antes de",
  "filterBuilder.after": "después de",
  "filterBuilder.contains": "contiene",
  "filterBuilder.doesNotContain": "no contiene",
  "filterBuilder.startsWith": "empieza por",
  "filterBuilder.doesNotStartWith": "no empieza por",
  "filterBuilder.endsWith": "termina en",
  "filterBuilder.doesNotEndWith": "no termina en",
  "filterBuilder.is": "es",
  "filterBuilder.isNot": "no es",
  "filterBuilder.operatorAria": "Comparación",
  "filterBuilder.fieldAria": "Campo",
  "filterBuilder.value": "Valor",
  "filterBuilder.maximum": "Límite superior",
  "filterBuilder.to": "a",
  "filterBuilder.and": "y",
  "filterBuilder.days": "días",
  "filterBuilder.dayCount": "Número de días",
  "filterBuilder.date": "Fecha",
  "filterBuilder.endDate": "Fecha final",
  "filterBuilder.minimumVotes": "Añadir mínimo de votos",
  "filterBuilder.minimumVotesAria": "Mínimo de votos",
  "filterBuilder.votesSuffix": "votos o más",
  "filterBuilder.removeMinimumVotes": "Quitar mínimo de votos",
  "filterBuilder.unitMinutes": "min",
  "filterBuilder.yes": "Sí",
  "filterBuilder.no": "No",
  "title.catalogFilters.sectionRatings": "Valoraciones",
  "title.catalogFilters.ratingSource": "Fuente de valoración",
  "title.catalogFilters.addRating": "Añadir valoración",
  "title.catalogFilters.hideUnrated": "Ocultar títulos sin estas valoraciones",
  "title.catalogFilters.legacyMinimumRating": "Valoración mínima {{value}}",
  "title.catalogFilters.sectionAbout": "Información",
  "title.catalogFilters.originalLanguage": "Idioma original",
  "title.catalogFilters.country": "País",
  "title.catalogFilters.studio": "Estudio",
  "title.catalogFilters.network": "Cadena",
  "title.catalogFilters.ageRating": "Clasificación",
  "title.catalogFilters.sectionDates": "Fechas",
  "title.catalogFilters.addDate": "Añadir fecha",
  "title.catalogFilters.dateRelease": "Estreno",
  "title.catalogFilters.dateDigitalRelease": "Estreno digital",
  "title.catalogFilters.dateFirstAired": "Primera emisión",
  "title.catalogFilters.dateEpisodeAired": "Episodio emitido",
  "title.catalogFilters.dateAdded": "Añadido",
  "title.catalogFilters.sectionFiles": "Archivos",
  "title.catalogFilters.resolution": "Resolución",
  "title.catalogFilters.hdrFormat": "Formato HDR",
  "title.catalogFilters.audioCodec": "Códec de audio",
  "title.catalogFilters.sectionLibrary": "En mi biblioteca",
  "title.catalogFilters.qualityProfile": "Perfil de calidad",
  "title.catalogFilters.minimumAvailability": "Disponibilidad mínima",
  "title.catalogFilters.seasonsMonitored": "Temporadas monitorizadas",
  "title.catalogFilters.episodesMonitored": "Episodios monitorizados",
  "title.catalogFilters.monitoredAll": "Todas",
  "title.catalogFilters.monitoredSome": "Algunas",
  "title.catalogFilters.monitoredNone": "Ninguna",
  "title.catalogFilters.hasMissingSeason": "Falta una temporada",
  "title.catalogFilters.releaseGroup": "Grupo de lanzamiento",
  "title.catalogFilters.sectionNumbers": "Tamaños y recuentos",
  "title.catalogFilters.addNumber": "Añadir tamaño o recuento",
  "title.catalogFilters.sizeOnDisk": "Tamaño en disco",
  "title.catalogFilters.averageEpisodeSize": "Tamaño medio por episodio",
  "title.catalogFilters.seasonCount": "Número de temporadas",
  "title.catalogFilters.episodeProgress": "Episodios en disco",
  "title.catalogFilters.runtime": "Duración",
  "title.catalogFilters.sectionText": "Texto",
  "title.catalogFilters.addText": "Añadir texto",
  "title.catalogFilters.textTitle": "Título",
  "title.catalogFilters.textPath": "Ruta",
  "title.catalogFilters.textFileName": "Nombre de archivo",
  "savedFilters.mine": "Mis filtros guardados",
  "savedFilters.manage": "Gestionar",
  "savedFilters.loadFailed": "No se pudieron cargar los filtros guardados.",
  "savedFilters.none": "Sin filtro guardado",
  "savedFilters.defaultMarker": "Predeterminado",
  "savedFilters.save": "Guardar filtro",
  "savedFilters.saveTitle": "Guardar estos filtros",
  "savedFilters.saveHint":
    "Solo tú ves tus filtros guardados, en cualquier dispositivo donde inicies sesión.",
  "savedFilters.namePlaceholder": "Nombre del filtro",
  "savedFilters.openWithThis": "Abrir este catálogo con estos filtros",
  "savedFilters.keepView": "Conservar la vista y el orden actuales",
  "savedFilters.unsaved": "Estos filtros tienen cambios sin guardar.",
  "savedFilters.update": "Actualizar",
  "savedFilters.saveAsNew": "Guardar como nuevo",
  "savedFilters.revert": "Revertir",
  "savedFilters.saveFailed": "No se pudo guardar el filtro.",
  "savedFilters.title": "Filtros guardados",
  "savedFilters.description":
    "Filtros que guardaste en cualquier página. Cada uno funciona en todas las páginas que pueden usar sus condiciones. Solo tú puedes verlos.",
  "savedFilters.restoreLast":
    "Si un catálogo no tiene filtro predeterminado, abrirlo con los últimos filtros y orden que usé",
  "savedFilters.restoreFailed": "No se pudo guardar el ajuste.",
  "savedFilters.conditionCount": "Condiciones: {{count}}",
  "savedFilters.noConditions": "Sin condiciones",
  "savedFilters.keepsView": "Conserva vista y orden",
  "savedFilters.rename": "Renombrar",
  "savedFilters.renameAria": "Nombre del filtro guardado",
  "savedFilters.confirmDelete": "Eliminar filtro",
  "savedFilters.defaultFailed": "No se pudo cambiar el filtro predeterminado.",
  "savedFilters.deleteFailed": "No se pudo eliminar el filtro.",
  "savedFilters.empty":
    "Aún no tienes filtros guardados. Guarda uno desde el panel de filtros de cualquier página.",
  "error.reason.INTERFACE_FILTER_CONDITIONS_TOO_MANY":
    "Este filtro tiene más condiciones o valores de los que admite un filtro.",
  "error.reason.INTERFACE_FILTER_CONDITION_VALUE_TOO_LONG":
    "Un valor del filtro es demasiado largo.",
  "error.reason.INTERFACE_FILTER_RATING_SOURCE_UNKNOWN":
    "Elige una fuente de valoración de la lista.",
  "error.reason.INTERFACE_FILTER_CONDITION_RANGE_INVALID":
    "Revisa los números de este filtro: cada uno necesita un valor, ninguno puede ser negativo y un rango debe ir de menor a mayor.",
  "error.reason.INTERFACE_FILTER_DATE_INVALID":
    "Revisa las fechas de este filtro: cada una necesita una fecha o un número de días válidos, y un rango debe ir de antes a después.",
  "error.reason.SETTINGS_SAVED_FILTER_NAME_REQUIRED":
    "Introduce un nombre para el filtro guardado.",
  "error.reason.SETTINGS_SAVED_FILTER_NAME_TOO_LONG":
    "El nombre del filtro guardado es demasiado largo.",
  "error.reason.SETTINGS_SAVED_FILTER_NAME_TAKEN":
    "Ya tienes aquí un filtro guardado con este nombre.",
  "error.reason.SETTINGS_SAVED_FILTER_LIMIT_REACHED":
    "Has alcanzado el máximo de filtros guardados aquí. Elimina uno para guardar otro.",
  "error.reason.SETTINGS_SAVED_FILTER_NOT_FOUND":
    "Ese filtro guardado ya no existe.",
  "error.reason.SETTINGS_SAVED_FILTER_TOO_LARGE":
    "Este filtro es demasiado grande para guardarlo.",
  "error.reason.SETTINGS_SAVED_FILTER_INVALID":
    "No se pudo guardar este filtro porque su contenido no es válido.",
  "filterBuilder.listIncomplete":
    "Esta lista está incompleta: solo se muestran los primeros 2000 valores.",
  "title.catalogFilters.unknownProfile": "Perfil desconocido",
  "savedFilters.unreadable":
    "Guardado con una versión más reciente de Scryer; no se puede aplicar aquí.",
  "discovery.originalTitle": "Título original",
  "savedFilters.openDiscoverWithThis": "Abrir Descubrir con estos filtros",
  "pageFilters.button": "Filtros",
  "pageFilters.clearAll": "Borrar todo",
  "pageFilters.sectionItem": "Elemento",
  "pageFilters.itemType": "Tipo de elemento",
  "pageFilters.itemMovie": "Película",
  "pageFilters.itemEpisode": "Episodio",
  "pageFilters.itemSpecial": "Especial",
  "pageFilters.sectionEntry": "Entrada",
  "pageFilters.entryKind": "Tipo de entrada",
  "pageFilters.kindSeriesPremiere": "Estreno de la serie",
  "pageFilters.kindSeasonPremiere": "Estreno de temporada",
  "pageFilters.kindSeasonFinale": "Final de temporada",
  "pageFilters.kindSpecial": "Especial",
  "pageFilters.episodeTitle": "Título del episodio",
  "pageFilters.sectionEvent": "Evento",
  "pageFilters.startedBy": "Iniciado por",
  "pageFilters.actorUser": "Usuario",
  "pageFilters.actorAnonymous": "Anónimo",
  "pageFilters.actorSystem": "Sistema",
  "pageFilters.eventTime": "Hora del evento",
  "pageFilters.addEventTime": "Añadir hora del evento",
  "savedFilters.openPageWithThis": "Abrir esta página con estos filtros",
  "savedFilters.notApplicable":
    "Este filtro solo abarca tipos de contenido que aquí no puedes ver.",
  "error.reason.INTERFACE_FILTER_BLANK":
    "Las entradas del filtro no pueden estar en blanco.",
  "title.catalogFilters.minimumAge": "Edad mínima",
  "title.catalogFilters.certificationLevel": "Nivel de clasificación",
  "unit.years": "años",
  "filterBuilder.choose": "Elegir",
  "savedFilters.skippedHere": "Condiciones que no se aplican aquí: {{count}}",
  "savedFilters.savedOn": "Guardado en {{page}}",
  "savedFilters.defaultFor": "Predeterminado en:",
  "error.reason.IMPORT_QUALITY_PROFILE_NOT_ON_TITLE":
    "Este título no tiene ese perfil de calidad, o está desactivado para este título.",
  "error.reason.IMPORT_DESTINATION_OTHER_QUALITY_PROFILE":
    "El destino del archivo ya se guarda para otro perfil de calidad de este título, así que esta descarga espera una importación manual.",
  "error.reason.IMPORT_INCUMBENT_OTHER_QUALITY_PROFILE":
    "El archivo de la biblioteca que se reemplazaría se guarda para otro perfil de calidad de este título, así que se dejó donde estaba.",
  "error.reason.PROFILE_SLOTS_KEY_MISMATCH":
    "Eso pertenece a otro perfil de calidad de este título. Recarga la página e inténtalo de nuevo.",
  "error.reason.ACQUISITION_WANTED_ITEM_OTHER_TITLE":
    "Ese elemento buscado pertenece a otro título. Recarga la página e inténtalo de nuevo.",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_ADDED_PROFILE_REFERENCES":
    "No se puede eliminar este perfil de calidad porque una biblioteca lo añade junto a su perfil de calidad principal o un título guarda archivos para él.",
  "error.reason.INTERFACE_RELEASE_SEARCH_QUALITY_PROFILE_UNSUPPORTED":
    "Esta búsqueda no puede elegir un perfil de calidad. Usa la búsqueda interactiva en su lugar.",
  "error.reason.LIBRARY_TEMPLATE_QUALITY_PROFILE_TOKEN_AFTER_DOT":
    "La plantilla de renombrado pone {quality_profile}, o el grupo opcional que lo contiene, justo después de un punto. Pon un espacio o un guion delante en su lugar.",
  "error.reason.LIBRARY_TEMPLATE_QUALITY_PROFILE_TOKEN_REQUIRED":
    "Esta biblioteca añade perfiles de calidad, así que su plantilla de renombrado debe incluir {quality_profile}. Añade el token a la plantilla y vuelve a guardar.",
  "error.reason.LOCATION_CONFLICT_SPANS_QUALITY_PROFILES":
    "Estos archivos pertenecen a distintos perfiles de calidad del título, así que no se puede elegir un archivo principal entre ellos.",
  "error.reason.LOCATION_MERGE_QUALITY_PROFILE_NOT_ON_DESTINATION":
    "La fusión traería archivos de un perfil de calidad que la biblioteca del título de destino no añade. Añade primero ese perfil de calidad a la biblioteca de destino.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_DESTINATION_OCCUPIED":
    "Otro archivo en el disco ya tiene el nombre que este archivo tomaría con ese perfil de calidad.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_FILE_CHANGED":
    "El archivo cambió mientras se movía, así que no se movió nada. Inténtalo de nuevo.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_PROFILE_NOT_ON_TITLE":
    "Este título no tiene ese perfil de calidad, o está desactivado para este título.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_RENAME_FAILED":
    "No se pudo renombrar el archivo. El archivo quedó como estaba.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_RENAME_REFUSED":
    "No se pudo planificar un nombre para el archivo con ese perfil de calidad. Revisa la plantilla de renombrado de la biblioteca.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_SAME_PROFILE":
    "El archivo ya pertenece a ese perfil de calidad.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_SECOND_ROOT_UNSUPPORTED":
    "Ese perfil de calidad guarda sus archivos en otra carpeta raíz, y mover archivos allí aún no se admite.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_SHARED_FILM_FILE":
    "Este archivo se comparte con una película vinculada de otro título, así que no puede moverse a otro perfil de calidad.",
  "error.reason.PROFILE_SLOTS_DUPLICATE_PROFILE":
    "Esta biblioteca ya añade ese perfil de calidad.",
  "error.reason.PROFILE_SLOTS_INVALID_KEY":
    "No se encontró ese perfil de calidad. Recarga la página e inténtalo de nuevo.",
  "error.reason.PROFILE_SLOTS_LIBRARY_NOT_FOUND":
    "No se encontró la biblioteca.",
  "error.reason.PROFILE_SLOTS_MAIN_KEY_NOT_ADDED":
    "El perfil de calidad principal no se puede cambiar aquí.",
  "error.reason.PROFILE_SLOTS_REPLACEMENT_OTHER_PROFILE":
    "El archivo de reemplazo pertenece a un perfil de calidad distinto del archivo que reemplazaría.",
  "error.reason.PROFILE_SLOTS_SAME_AS_MAIN_PROFILE":
    "Ese ya es el perfil de calidad principal de la biblioteca. Elige otro.",
  "error.reason.PROFILE_SLOTS_SAME_FOLDER_TEMPLATE_LACKS_QUALITY_PROFILE":
    "Los archivos de cada perfil de calidad están en la carpeta del título, así que la plantilla de renombrado debe incluir {quality_profile} para darles nombres propios. Añade el token a la plantilla e inténtalo de nuevo.",
  "error.reason.PROFILE_SLOTS_SECOND_ROOT_UNAVAILABLE":
    "Guardar los archivos de un perfil de calidad en otra carpeta raíz aún no está disponible.",
  "error.reason.PROFILE_SLOTS_TITLE_NOT_FOUND": "No se encontró el título.",
  "error.reason.PROFILE_SLOTS_NOT_ADDED_BY_LIBRARY":
    "La biblioteca del título no añade este perfil de calidad.",
  "error.reason.PROFILE_SLOTS_TITLE_CHOSE_OTHER_PROFILE":
    "El título usa otro perfil de calidad en lugar de este.",
  "error.reason.PROFILE_SLOTS_BULK_TOO_MANY_TITLES":
    "Hay demasiados títulos seleccionados para cambiarlos a la vez. Selecciona menos títulos e inténtalo de nuevo.",
  "error.reason.PROFILE_SLOTS_UNKNOWN_KEY":
    "Ese perfil de calidad no está añadido a la biblioteca de este título. Recarga la página e inténtalo de nuevo.",
  "error.reason.PROFILE_SLOTS_UNKNOWN_PROFILE":
    "Ese perfil de calidad ya no existe.",
  "qualityProfiles.addedFallback": "Perfil de calidad adicional",
  "qualityProfiles.mainFallback": "Perfil de calidad principal",
  "qualityProfiles.wanted": "Pendiente",
  "qualityProfiles.noFileYet": "Aún no hay archivo.",
  "qualityProfiles.moveAction": "Mover a otro perfil de calidad",
  "qualityProfiles.import.asDownloaded": "Según la descarga",
  "qualityProfiles.import.fileLabel": "Perfil de calidad para {{file}}",
  "qualityProfiles.library.addLabel": "Añadir un perfil de calidad",
  "qualityProfiles.library.empty":
    "No hay perfiles de calidad adicionales. Los títulos guardan archivos solo para el perfil de calidad principal.",
  "qualityProfiles.library.heading": "Perfiles de calidad adicionales",
  "qualityProfiles.library.help":
    "Los títulos de esta biblioteca también guardan un archivo para cada perfil de calidad añadido aquí, junto al principal en la carpeta del título. La plantilla de renombrado debe incluir {quality_profile}.",
  "qualityProfiles.library.loadFailed":
    "No se pudieron cargar los perfiles de calidad adicionales.",
  "qualityProfiles.library.profileLabel": "Perfil de calidad",
  "qualityProfiles.library.remove": "Quitar {{name}}",
  "qualityProfiles.library.removeDescription":
    "Los títulos dejan de buscar {{name}}. Sus elementos buscados y lanzamientos pendientes se descartan, y una descarga aún en curso para él espera una importación manual. Los archivos ya guardados para él se quedan en el disco; no se elimina nada. Si lo vuelves a añadir más adelante, esos archivos no se le vuelven a asignar.",
  "qualityProfiles.library.removeTitle": "¿Quitar este perfil de calidad?",
  "qualityProfiles.library.saveFailed":
    "No se pudieron guardar los perfiles de calidad adicionales.",
  "qualityProfiles.merge.blockedHeading":
    "Estos archivos pertenecen a un perfil de calidad que la biblioteca del título de destino no añade:",
  "qualityProfiles.merge.planItemBlocked":
    "Pertenece a un perfil de calidad que la biblioteca del título de destino no añade.",
  "qualityProfiles.merge.unnamedFile": "Archivo sin nombre",
  "qualityProfiles.move.arrivedAsAdditional":
    "Ese perfil de calidad ya tenía un archivo principal, así que este se guarda como adicional.",
  "qualityProfiles.move.confirm": "Mover",
  "qualityProfiles.move.description":
    "Elige a qué perfil de calidad pertenece {{file}}. El archivo se renombra para que coincida.",
  "qualityProfiles.move.destination": "Perfil de calidad",
  "qualityProfiles.move.done": "{{file}} ahora pertenece a {{name}}.",
  "qualityProfiles.move.failed": "No se pudo mover el archivo.",
  "qualityProfiles.move.leftPrimary": "{{name}} ya no tiene archivo principal.",
  "qualityProfiles.move.nothingDeleted":
    "No se elimina nada. Solo cambian el perfil de calidad y el nombre de este archivo.",
  "qualityProfiles.move.title": "Mover a otro perfil de calidad",
  "qualityProfiles.refusal.importNotOnTitleNamed":
    "Este título no tiene el perfil de calidad {{name}}, o está desactivado para este título.",
  "qualityProfiles.refusal.moveNotOnTitleNamed":
    "Este título no tiene el perfil de calidad {{name}}, o está desactivado para este título.",
  "qualityProfiles.search.label": "Perfil de calidad que buscar",
  "qualityProfiles.title.heading": "Perfiles de calidad",
  "qualityProfiles.title.help":
    "Elige para qué perfiles de calidad añadidos guarda archivos este título. El perfil de calidad principal se aplica siempre.",
  "qualityProfiles.title.keepFiles": "Guardar archivos para {{name}}",
  "qualityProfiles.title.offConfirm": "Dejar de guardar",
  "qualityProfiles.title.offDescription":
    "Este título deja de buscar {{name}}. Sus elementos buscados y lanzamientos pendientes para él se descartan, y una descarga aún en curso para él espera una importación manual. Los archivos ya guardados para él se quedan en el disco; no se elimina nada.",
  "qualityProfiles.title.offTitle": "¿Dejar de guardar archivos para {{name}}?",
  "qualityProfiles.title.ownChoice": "Definido para este título",
  "qualityProfiles.title.saveFailed":
    "No se pudo guardar la elección de perfil de calidad.",
  "qualityProfiles.title.useLibrary": "Usar el ajuste de la biblioteca",
  "rename.blocked.qualityProfileNamesUnavailable":
    "No se pudieron leer los nombres de los perfiles de calidad de este título, así que sus archivos conservan sus nombres actuales.",
  "settings.renameFunctionQualityProfileTitle": "Perfil de calidad",
  "settings.renameQualityProfileGroupDescription":
    "{quality_profile} es el nombre del perfil de calidad añadido al que pertenece un archivo, y está vacío para el principal, así que el grupo desaparece de los nombres de los archivos principales. Las bibliotecas con perfiles de calidad adicionales necesitan este token.",
  "settings.renameTokenQualityProfile":
    "Perfil de calidad (solo perfiles adicionales)",
  "wanted.decision.heldForOtherProfile": "Retenido para otro perfil de calidad",
  "notifications.title": "Notificaciones",
  "notifications.titleWithCount": "Notificaciones ({{count}})",
  "notifications.empty": "Aún no hay nada",
  "notifications.emptyHint": "Aquí aparecen los mensajes descartados y las tareas enviadas a segundo plano.",
  "notifications.background": "En segundo plano",
  "notifications.recent": "Recientes",
  "notifications.clearAll": "Borrar todo",
  "transcoding.title": "Transcodificación",
  "transcoding.unavailable": "La transcodificación está disponible cuando las funciones experimentales están activadas.",
  "transcoding.previewNotice": "La transcodificación está en vista previa. Estos ajustes se guardan, pero todavía nada convierte ni elimina archivos.",
  "transcoding.tab.settings": "Ajustes",
  "transcoding.tab.profiles": "Perfiles",
  "transcoding.settings.addWindow": "Añadir franja",
  "transcoding.settings.allowedAlways": "La transcodificación puede ejecutarse ahora.",
  "transcoding.settings.allowedUntil": "La transcodificación puede ejecutarse ahora, hasta {{time}}.",
  "transcoding.settings.blockedOutsideWindow": "La transcodificación está ahora fuera de su horario.",
  "transcoding.settings.blockedPaused": "La transcodificación está en pausa.",
  "transcoding.settings.blockedUntil": "La transcodificación está fuera de su horario hasta {{time}}.",
  "transcoding.settings.noWindows": "Sin franjas: la transcodificación puede ejecutarse en cualquier momento.",
  "transcoding.settings.paused": "Pausar la transcodificación",
  "transcoding.settings.pausedHelp": "Las codificaciones en curso se pausan y las de la cola esperan hasta que lo desactives.",
  "transcoding.settings.removeWindow": "Quitar franja",
  "transcoding.settings.saved": "Ajustes de transcodificación guardados.",
  "transcoding.settings.schedule": "Horario",
  "transcoding.settings.scheduleHelp": "La transcodificación solo se ejecuta dentro de estas franjas, en la hora local de esta instancia.",
  "transcoding.settings.windowEnd": "Fin",
  "transcoding.settings.windowHelp": "Una franja cuyo fin no es posterior a su inicio pasa de la medianoche; el mismo inicio y fin significa el día entero.",
  "transcoding.settings.windowStart": "Inicio",
  "transcoding.profile.audio": "Audio",
  "transcoding.profile.audioCopied": "El audio se copia sin cambios.",
  "transcoding.profile.deleteHelp": "Se eliminará el perfil de transcodificación. No se puede deshacer.",
  "transcoding.profile.deleteTitle": "¿Eliminar {{name}}?",
  "transcoding.profile.edit": "Editar",
  "transcoding.profile.empty": "Todavía no hay perfiles de transcodificación.",
  "transcoding.profile.intro": "Un perfil de transcodificación indica cómo convertir un archivo. Elígelo en un perfil de calidad para usarlo.",
  "transcoding.profile.mkvNote": "Las codificaciones se escriben como archivos MKV.",
  "transcoding.profile.new": "Nuevo perfil",
  "transcoding.profile.notWholeNumber": "{{field}} debe ser un número entero.",
  "transcoding.profile.saved": "Perfil de transcodificación guardado.",
  "transcoding.profile.video": "Vídeo",
  "transcoding.profile.videoCopied": "El vídeo se copia sin cambios.",
  "transcoding.qualityProfile.help": "Convierte con un perfil de transcodificación los archivos que trae este perfil de calidad.",
  "transcoding.qualityProfile.noProfiles": "Todavía no hay perfiles de transcodificación. Crea uno en Automatización, Transcodificación.",
  "transcoding.qualityProfile.noTranscode": "No transcodificar",
  "transcoding.qualityProfile.original": "Archivo original",
  "transcoding.qualityProfile.profile": "Perfil de transcodificación",
  "transcoding.qualityProfile.saved": "Elección de transcodificación guardada.",
  "transcoding.original.KEEP": "Conservar el original",
  "transcoding.original.DELETE": "Eliminar el original",
  "transcoding.originalHelp.KEEP": "El archivo original se conserva después de que su codificación esté en la biblioteca.",
  "transcoding.originalHelp.DELETE": "Cuando su codificación esté en la biblioteca, se eliminará el archivo original.",
  "transcoding.mediaInfo.sectionSource": "Codificado a partir de",
  "transcoding.mediaInfo.kind": "Creado por",
  "transcoding.mediaInfo.kind.TRANSCODE": "Transcodificación de Scryer",
  "transcoding.mediaInfo.kind.EXTERNAL_ENCODE": "Codificación hecha fuera de Scryer",
  "transcoding.mediaInfo.sourceFile": "Archivo de origen",
  "transcoding.mediaInfo.quality": "Calidad",
  "transcoding.field.audioAction": "Pistas de audio",
  "transcoding.field.bitDepth": "Profundidad de bits",
  "transcoding.field.bitratePerChannel": "Tasa de bits por canal",
  "transcoding.field.channels": "Canales",
  "transcoding.field.effort": "Esfuerzo",
  "transcoding.field.encoder": "Codificador",
  "transcoding.field.ffmpegAudio": "Ajustes de audio de ffmpeg",
  "transcoding.field.ffmpegVideo": "Ajustes de vídeo de ffmpeg",
  "transcoding.field.format": "Formato",
  "transcoding.field.hardware": "Hardware",
  "transcoding.field.hdr": "HDR",
  "transcoding.field.languages": "Idiomas",
  "transcoding.field.level": "Nivel",
  "transcoding.field.lossless": "Audio sin pérdida",
  "transcoding.field.quality": "Calidad",
  "transcoding.field.qualityScale": "Calidad (de 1 a 10)",
  "transcoding.field.rav1e": "Ajustes de rav1e",
  "transcoding.field.resolution": "Resolución",
  "transcoding.help.effort": "Más esfuerzo produce un archivo más pequeño con la misma calidad, pero tarda más.",
  "transcoding.help.expertBlank": "Deja un campo vacío para usar el valor predeterminado del codificador.",
  "transcoding.help.qualityScale": "10 es la máxima calidad y el archivo más grande.",
  "transcoding.help.resolution": "«Igual que el origen» mantiene el tamaño de imagen original.",
  "transcoding.help.simpleVideo": "En Sencillo, el HDR se gestiona automáticamente y Scryer elige la profundidad de bits, el esfuerzo y el hardware.",
  "transcoding.encoder.REMOTE_WORKER": "Worker remoto",
  "transcoding.encoder.IN_SCRYER": "En Scryer",
  "transcoding.encoderHelp.REMOTE_WORKER": "Un worker que ejecutas en otra máquina codifica con ffmpeg y usa codificadores por hardware si los tiene.",
  "transcoding.encoderHelp.IN_SCRYER": "Scryer codifica AV1 por sí mismo, en la máquina donde se ejecuta.",
  "transcoding.level.SIMPLE": "Sencillo",
  "transcoding.level.INTERMEDIATE": "Intermedio",
  "transcoding.level.EXPERT": "Experto",
  "transcoding.levelHelp.SIMPLE": "Elige un ajuste de calidad; Scryer elige el resto.",
  "transcoding.levelHelp.INTERMEDIATE": "Fija la calidad de 1 a 10 y elige HDR, profundidad de bits, esfuerzo y hardware.",
  "transcoding.levelHelp.EXPERT": "Todo lo de Intermedio, más los ajustes propios del codificador.",
  "transcoding.videoFormat.AV_1": "AV1",
  "transcoding.videoFormat.HEVC": "HEVC (H.265)",
  "transcoding.resolution.SAME_AS_SOURCE": "Igual que el origen",
  "transcoding.resolution.P2160": "2160p (4K)",
  "transcoding.resolution.P1080": "1080p",
  "transcoding.resolution.P720": "720p",
  "transcoding.resolution.P480": "480p",
  "transcoding.qualityPreset.HIGH": "Alta calidad",
  "transcoding.qualityPreset.BALANCED": "Equilibrado",
  "transcoding.qualityPreset.SMALL_FILE": "Archivo más pequeño",
  "transcoding.hdr.AUTOMATIC": "Automático",
  "transcoding.hdr.TO_SDR": "Convertir a SDR",
  "transcoding.hdr.KEEP": "Mantener HDR",
  "transcoding.hdr.KEEP_DROP_DOLBY_VISION": "Mantener HDR, quitar Dolby Vision",
  "transcoding.bitDepth.TEN": "10 bits",
  "transcoding.bitDepth.EIGHT": "8 bits",
  "transcoding.bitDepth.SAME_AS_SOURCE": "Igual que el origen",
  "transcoding.effort.SLOW": "Lento (archivo más pequeño)",
  "transcoding.effort.NORMAL": "Normal",
  "transcoding.effort.FAST": "Rápido (archivo más grande)",
  "transcoding.hardware.PREFER_GPU": "Preferir GPU",
  "transcoding.hardware.GPU_ONLY": "Solo GPU",
  "transcoding.hardware.CPU_ONLY": "Solo CPU",
  "transcoding.audioAction.CONVERT_EVERY_TRACK": "Convertir todas las pistas",
  "transcoding.audioAction.ADD_STEREO_TRACK": "Añadir una pista estéreo",
  "transcoding.audioFormat.OPUS": "Opus",
  "transcoding.audioFormat.AAC": "AAC",
  "transcoding.audioChannels.STEREO": "Estéreo",
  "transcoding.audioChannels.SAME_AS_SOURCE": "Igual que el origen",
  "transcoding.audioChannels.SURROUND_51": "Envolvente 5.1",
  "transcoding.lossless.KEEP": "Mantener las pistas sin pérdida",
  "transcoding.lossless.CONVERT": "Convertir las pistas sin pérdida",
  "transcoding.audioLanguages.ALL": "Todos los idiomas",
  "transcoding.audioLanguages.ORIGINAL_AND_USER": "Idioma original e idiomas preferidos",
  "transcoding.rav1eTune.PSNR": "PSNR",
  "transcoding.rav1eTune.PSYCHOVISUAL": "Psicovisual",
  "transcoding.expert.encoder": "Codificador",
  "transcoding.expert.crf": "CRF (calidad constante)",
  "transcoding.expert.preset": "Ajuste predefinido",
  "transcoding.expert.filmGrain": "Grano de película",
  "transcoding.expert.tune": "Ajuste fino",
  "transcoding.expert.keyframeInterval": "Intervalo de fotogramas clave",
  "transcoding.expert.pixelFormat": "Formato de píxel",
  "transcoding.expert.toneMap": "Mapeo de tonos",
  "transcoding.expert.scaler": "Escalador",
  "transcoding.expert.encoderParams": "Parámetros del codificador",
  "transcoding.expert.extraArgs": "Argumentos extra de ffmpeg",
  "transcoding.expert.deinterlace": "Desentrelazar",
  "transcoding.expert.bitrateKbps": "Tasa de bits (kbps)",
  "transcoding.expert.vbr": "Modo VBR",
  "transcoding.expert.frameDuration": "Duración de trama",
  "transcoding.expert.application": "Tipo de aplicación",
  "transcoding.expert.downmix": "Mezcla descendente",
  "transcoding.expert.loudness": "Sonoridad",
  "transcoding.expert.trackRule": "Regla de pistas",
  "transcoding.expert.speed": "Velocidad",
  "transcoding.expert.quantizer": "Cuantificador",
  "transcoding.expert.tiles": "Mosaicos",
  "transcoding.expert.minKeyframeInterval": "Intervalo mínimo de fotogramas clave",
  "transcoding.expert.maxKeyframeInterval": "Intervalo máximo de fotogramas clave",
  "transcoding.expert.lowLatency": "Baja latencia",
  "transcoding.expert.encoderDefault": "Predeterminado del codificador",
  "transcoding.refusal.audioBitrateNotOffered": "Esa tasa de bits de audio no está disponible.",
  "transcoding.refusal.expertSettingsForOtherEncoder": "Estos ajustes de experto pertenecen al otro codificador.",
  "transcoding.refusal.expertValueInvalid": "{{field}} tiene un valor no permitido.",
  "transcoding.refusal.formatNotOffered": "Ese formato no está disponible para este codificador.",
  "transcoding.refusal.hardwareNotOffered": "Esa opción de hardware no está disponible para este codificador.",
  "transcoding.refusal.nameRequired": "Introduce un nombre.",
  "transcoding.refusal.nameTooLong": "El nombre es demasiado largo.",
  "transcoding.refusal.nothingToConvert": "Activa el vídeo o el audio: un perfil debe convertir algo.",
  "transcoding.refusal.profileInUse": "Un perfil de calidad usa este perfil de transcodificación. Quita esa elección primero.",
  "transcoding.refusal.profileNameTaken": "Ya existe un perfil de transcodificación con este nombre.",
  "transcoding.refusal.profileNotFound": "Este perfil de transcodificación ya no existe.",
  "transcoding.refusal.qualityOutOfRange": "La calidad debe estar entre 1 y 10.",
  "transcoding.refusal.qualityProfileNotFound": "Este perfil de calidad ya no existe.",
  "transcoding.refusal.qualityProfileNotSaved": "Guarda este perfil de calidad antes de elegirle un perfil de transcodificación.",
  "transcoding.refusal.settingNotAtLevel": "{{field}} no está disponible en este nivel.",
  "transcoding.refusal.settingRequired": "{{field}} es obligatorio.",
  "transcoding.refusal.tooManyWindows": "Un horario puede tener como máximo {{max}} franjas.",
  "transcoding.refusal.unnamedSetting": "Un ajuste",
  "transcoding.refusal.windowTimeInvalid": "La franja {{window}} tiene una hora de inicio o fin no válida.",
  "transcoding.refusal.windowWithoutDays": "La franja {{window}} no tiene días seleccionados.",
  "transcoding.refusal.workerAlreadyRevoked": "Este worker ya está revocado.",
  "transcoding.refusal.workerLimitReached": "Puedes registrar como máximo {{max}} workers.",
  "transcoding.refusal.workerNameTaken": "Ya existe un worker con este nombre.",
  "transcoding.refusal.workerNotFound": "Este worker ya no existe.",
  "transcoding.health.scratchNotWritable": "La carpeta temporal no superó la prueba de escritura.",
  "transcoding.health.scratchBelowFloor": "La carpeta temporal tiene menos espacio libre del que necesita el worker.",
  "transcoding.health.ffmpegMissing": "No se encontró ffmpeg.",
  "transcoding.health.noUsableEncoder": "El ffmpeg del worker no ofrece ningún codificador que Scryer pueda usar.",
  "transcoding.health.hardwareOnlyWithoutHardwareEncoder": "El worker está configurado para usar solo hardware, pero ningún codificador por hardware superó su prueba.",
  "transcoding.health.clockSkew": "El reloj del worker difiere del de Scryer más de lo que permite la conexión.",
  "transcoding.health.sourceGuardUnavailable": "El worker no pudo proteger cómo ffmpeg lee los archivos de origen, así que no acepta trabajos.",
  "transcoding.health.ffmpegTooOld": "El ffmpeg {{release}} del worker es anterior a {{minimum}}, la versión más antigua que usa Scryer, así que no recibe trabajos.",
  "transcoding.health.ffmpegReleaseUnknown": "El ffmpeg del worker no indica número de versión. Scryer necesita ffmpeg {{minimum}} o posterior, así que no recibe trabajos.",
  "transcoding.workers.title": "Workers",
  "transcoding.workers.help": "Un worker es una máquina que ejecuta codificaciones de ffmpeg para Scryer. Regístralo aquí y luego dale su token.",
  "transcoding.workers.empty": "No hay workers registrados.",
  "transcoding.workers.register": "Registrar worker",
  "transcoding.workers.registerHelp": "Ponle nombre al worker. Después Scryer muestra, una sola vez, un token para conectarlo.",
  "transcoding.workers.tokenTitle": "Token para {{name}}",
  "transcoding.workers.tokenHelp": "Dale este token al worker para conectarlo. Solo se muestra ahora, funciona una vez y caduca si no se usa.",
  "transcoding.workers.tokenExpires": "El token caduca el {{time}}",
  "transcoding.workers.lastSeen": "Visto por última vez el {{time}}",
  "transcoding.workers.busy": "Codificando",
  "transcoding.workers.idle": "Inactivo",
  "transcoding.workers.takesNoJobs": "No recibe trabajos",
  "transcoding.workers.rename": "Renombrar",
  "transcoding.workers.revoke": "Revocar",
  "transcoding.workers.revokeTitle": "¿Revocar {{name}}?",
  "transcoding.workers.revokeHelp": "El worker ya no podrá conectarse. Seguirá en esta lista hasta que lo quites.",
  "transcoding.workers.removeTitle": "¿Quitar {{name}}?",
  "transcoding.workers.removeHelp": "El worker sale de esta lista y ya no podrá conectarse.",
  "transcoding.workers.runtime": "Se ejecuta como",
  "transcoding.workers.runtime.CONTAINER": "Contenedor",
  "transcoding.workers.runtime.NATIVE": "Nativo",
  "transcoding.workers.runtime.UNKNOWN": "Desconocido",
  "transcoding.workers.status.REVOKED": "Revocado",
  "transcoding.workers.status.AWAITING_ENROLMENT": "Esperando conexión",
  "transcoding.workers.status.ENROLMENT_EXPIRED": "Token caducado",
  "transcoding.workers.status.NEVER_CONNECTED": "Conectado, aún no se ha reportado",
  "transcoding.workers.status.SEEN": "Reportado",
  "transcoding.workers.system": "Sistema",
  "transcoding.workers.cpu": "CPU",
  "transcoding.workers.cpuWithThreads": "{{model}} ({{threads}} hilos)",
  "transcoding.workers.memory": "Memoria",
  "transcoding.workers.scratch": "Espacio temporal",
  "transcoding.workers.scratchFreeOfTotal": "{{free}} libres de {{total}}",
  "transcoding.workers.ffmpeg": "ffmpeg",
  "transcoding.workers.ffmpegFound": "Encontrado",
  "transcoding.workers.ffmpegNotFound": "No encontrado",
  "transcoding.workers.ffmpegNoRelease": "Sin número de versión",
  "transcoding.workers.ffmpegSource.BUNDLED": "Incluido con el worker",
  "transcoding.workers.ffmpegSource.OPERATOR": "Elegido en la configuración del worker",
  "transcoding.workers.ffmpegSource.PATH": "Encontrado en la ruta del sistema",
  "transcoding.workers.ffmpegSource.JELLYFIN": "Compilación de Jellyfin",
  "transcoding.workers.ffmpegSource.UNKNOWN": "Origen desconocido",
  "transcoding.workers.encoders": "Codificadores",
  "transcoding.workers.hardwareEncoders": "Codificadores por hardware",
  "transcoding.workers.standing.current": "Actualizado",
  "transcoding.workers.standing.behind": "Actualización disponible: {{version}}",
  "transcoding.workers.standing.behindUnknown": "Actualización disponible",
  "transcoding.workers.standing.refused": "Demasiado antiguo para conectarse; actualízalo",
  "transcoding.workers.standing.tooNew": "Demasiado nuevo para este Scryer; actualiza Scryer",
  "transcoding.workers.standing.latestUnknown": "Última versión desconocida",
};

export default es;

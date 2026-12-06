import type { LocaleDictionary } from "../types";

const pt_BR: LocaleDictionary = {
  "settings.defaultMonitorType": "Monitoramento padrão para novos títulos",
  "settings.defaultMonitorTypeHelp":
    "Seleção inicial ao adicionar ou solicitar um título. Títulos existentes e assinaturas de listas não são alterados.",
  "settings.libraryDefaultTitleTags": "Tags para novos títulos",
  "settings.libraryDefaultTitleTagsHelp":
    "Adicionadas a todo título adicionado a esta biblioteca, manualmente, a partir de uma lista ou pela aprovação de uma solicitação. Títulos encontrados por uma verificação da biblioteca e títulos já existentes não são alterados.",
  "error.reason.ACQUISITION_PROWLARR_VERSION_UNSUPPORTED":
    "Esta versão do Prowlarr não é compatível. Atualize o Prowlarr para a 2.0 ou posterior.",
  "error.reason.ACQUISITION_PROXY_CONFIG_NOT_FOUND":
    "Não foi possível encontrar a configuração do proxy.",
  "error.reason.ACQUISITION_PROXY_REPOSITORY_UNAVAILABLE":
    "O cliente de download tem um proxy atribuído, mas o repositório de proxies não está configurado.",
  "error.reason.ACQUISITION_RECOVERY_SEARCH_JOB_NOT_FOUND":
    "A tarefa de busca de recuperação não foi encontrada.",
  "error.reason.ACQUISITION_RELEASE_DOWNLOAD_URL_INVALID":
    "A URL de download do lançamento é inválida.",
  "error.reason.ACQUISITION_RELEASE_FLAG_UNSUPPORTED":
    "Sinalizador de lançamento não compatível.",
  "error.reason.ACQUISITION_RELEASE_NAME_SOURCE_REQUIRED_INVALID":
    "O nome e a origem do lançamento são obrigatórios e devem ter tamanho limitado.",
  "error.reason.ACQUISITION_RELEASE_PROTOCOL_REQUIRED":
    "Um cliente selecionado exige um protocolo de lançamento.",
  "error.reason.ACQUISITION_RELEASE_SIZE_OUT_OF_RANGE":
    "O tamanho do lançamento não pode ser negativo.",
  "error.reason.ACQUISITION_RELEASE_URL_FLAG_LIST_EXCEEDS_INPUT_LIMIT":
    "A URL do lançamento ou a lista de sinalizadores excede o limite de entrada.",
  "error.reason.ACQUISITION_RELEASE_URL_INVALID":
    "A URL do lançamento deve usar HTTP, HTTPS ou um magnet válido.",
  "error.reason.ACQUISITION_REPLACEMENT_PASSWORD_REQUIRED":
    "A senha substituta é obrigatória.",
  "error.reason.ACQUISITION_RESOLVED_NZB_INVALID":
    "Os bytes do NZB resolvido são inválidos.",
  "error.reason.ACQUISITION_ROUTED_DOWNLOAD_CLIENT_NOT_FOUND":
    "Não foi possível encontrar o cliente de download roteado.",
  "error.reason.ACQUISITION_SABNZBD_CREDENTIALS_REQUIRED":
    "O SABnzbd exige uma chave de API ou usuário/senha.",
  "error.reason.ACQUISITION_SCOPE_NOT_FOUND":
    "Não foi possível encontrar este item procurado. Atualize a página.",
  "error.reason.ACQUISITION_SEARCH_ACTOR_DISABLED":
    "O autor da busca está desativado.",
  "error.reason.ACQUISITION_SEARCH_ACTOR_NO_LONGER_EXISTS":
    "O autor da busca não existe mais.",
  "error.reason.ACQUISITION_SEARCH_ACTOR_UNAVAILABLE":
    "O autor da busca não está disponível.",
  "error.reason.ACQUISITION_SEARCH_FACET_INVALID":
    "Tipo de mídia da busca salva inválido.",
  "error.reason.ACQUISITION_SEARCH_FACET_REQUIRED":
    "O tipo de mídia da busca é obrigatório.",
  "error.reason.ACQUISITION_SEARCH_FACET_UNSUPPORTED":
    "Tipo de mídia da busca não compatível.",
  "error.reason.ACQUISITION_SEARCH_RUNNING":
    "Uma busca de aquisição já está em andamento.",
  "error.reason.ACQUISITION_SEARCH_VERSION_UNSUPPORTED":
    "Versão de busca salva não compatível.",
  "error.reason.ACQUISITION_SEASON_EPISODE_INVALID":
    "Temporada e episódio devem incluir valores numéricos.",
  "error.reason.ACQUISITION_SEASON_EPISODE_REQUIRED":
    "Temporada e episódio são obrigatórios.",
  "error.reason.ACQUISITION_SEASON_INVALID":
    "A temporada deve ser um número inteiro.",
  "error.reason.ACQUISITION_SEASON_PACK_SEARCH_SUBJECT_NO_SEARCHABLE_TITLE_EXTERNAL_IDS":
    "O assunto da busca de pacote de temporada não tem título pesquisável nem IDs externos.",
  "error.reason.ACQUISITION_SEASON_VALUE_INVALID":
    "Valor de temporada inválido.",
  "error.reason.ACQUISITION_SEEDING_PROFILE_NAME_CONFLICT":
    "Já existe um perfil de semeadura com este nome.",
  "error.reason.ACQUISITION_SEEDING_PROFILE_NOT_FOUND":
    "Não foi possível encontrar o perfil de semeadura.",
  "error.reason.ACQUISITION_SELECTED_LIBRARY_UNAVAILABLE_INCOMPATIBLE_ENDPOINT":
    "A biblioteca selecionada não está disponível ou é incompatível com este endpoint.",
  "error.reason.ACQUISITION_SELECTED_SEASON_NO_LONGER_MATCHES_TITLE":
    "A temporada selecionada não corresponde mais a este título. Atualize o título e tente novamente.",
  "error.reason.ACQUISITION_SERIES_MOVIE_SEARCH_SUBJECT_NO_SEARCHABLE_TITLE":
    "O assunto da busca de filme da série não tem título pesquisável.",
  "error.reason.ACQUISITION_STAGED_PAYLOAD_TOO_LARGE":
    "O conteúdo excede o limite de tamanho da preparação.",
  "error.reason.ACQUISITION_TITLE_BEING_MOVED_SEARCH_UNAVAILABLE":
    "Este título está sendo movido. A busca ficará disponível quando a movimentação terminar.",
  "error.reason.ACQUISITION_TITLE_NOT_FOUND": "O título não foi encontrado.",
  "error.reason.ACQUISITION_TITLE_NO_LONGER_EXISTS_NOT_FOUND":
    "O título selecionado não foi encontrado.",
  "error.reason.ACQUISITION_TITLE_NO_NAME_EXTERNAL_IDS":
    "O título não tem nome nem IDs externos.",
  "error.reason.ACQUISITION_TRANSPORT_PROXY_INVALID":
    "A configuração do proxy de transporte atribuído é inválida.",
  "error.reason.ACQUISITION_WANTED_ITEM_NOT_FOUND":
    "O item procurado não foi encontrado.",
  "error.reason.ACQUISITION_WANTED_KIND_INVALID":
    "Tipo de item procurado salvo inválido.",
  "error.reason.ACQUISITION_WEAVER_JOB_IDENTITY_INVALID":
    "Identidade de tarefa do Weaver inválida.",
  "error.reason.ACQUISITION_WEAVER_JOB_ID_INVALID":
    "ID de tarefa do Weaver inválido.",
  "error.reason.ACQUISITION_WEAVER_VERSION_UNSUPPORTED":
    "Este Weaver é antigo demais para torrents. Atualize o Weaver para usá-lo com torrents.",
  "error.reason.API_KEY_API_KEYS_RESTRICTED_USERS_WHO_MANAGE_SYSTEM_SETTINGS":
    "As chaves de API são restritas a usuários que gerenciam as configurações do sistema.",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_DECLARATIONS_INVALID":
    "As declarações de chaves de API de desenvolvimento devem ter IDs de consulta únicos.",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_DECLARATION_INVALID":
    "Declaração de chave de API de desenvolvimento inválida.",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_LOOKUP_ID_COLLIDES_USER_MANAGED_KEY":
    "O ID de consulta da chave de API de desenvolvimento colide com uma chave gerenciada por usuário.",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_LOOKUP_ID_DIFFERENT_SECRET":
    "O ID de consulta da chave de API de desenvolvimento tem um segredo diferente.",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_OWNER_DOES_NOT_EXIST":
    "O dono da chave de API de desenvolvimento não existe.",
  "error.reason.API_KEY_ENVIRONMENT_SEEDED_API_KEYS_MANAGED_SCRYER_DEV_API_KEYS":
    "Chaves de API criadas pelo ambiente são gerenciadas por SCRYER_DEV_API_KEYS.",
  "error.reason.API_KEY_EXPIRED_REVOKED":
    "A chave de API expirou ou foi revogada.",
  "error.reason.API_KEY_LABEL_CONTROL_CHARACTER":
    "O rótulo da chave de API não pode conter caracteres de controle.",
  "error.reason.API_KEY_LABEL_REQUIRED":
    "O rótulo da chave de API é obrigatório.",
  "error.reason.API_KEY_LABEL_TOO_LONG":
    "O rótulo da chave de API não pode exceder 120 caracteres.",
  "error.reason.API_KEY_OWNER_DISABLED":
    "O dono da chave de API está desativado.",
  "error.reason.API_KEY_OWNER_NO_LONGER_EXISTS":
    "O dono da chave de API não existe mais.",
  "error.reason.API_KEY_VALUE_INVALID": "Chave de API inválida.",
  "error.reason.APPLICATION_UPGRADE_APPLICATION_UPDATE_NOTICE_UNAVAILABLE":
    "O aviso de atualização do aplicativo não está disponível.",
  "error.reason.APPLICATION_UPGRADE_BACKUP_ALREADY_EXISTS":
    "Sobrescrever um backup existente do aplicativo foi recusado.",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDTAG_DOES_NOT_MATCH_CURRENT_APPLICATION_UPDATE_NOTICE":
    "ExpectedTag não corresponde ao aviso de atualização atual do aplicativo.",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDTAG_REQUIRED":
    "ExpectedTag não pode estar vazio.",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDVERSION_DOES_NOT_MATCH_CURRENT_APPLICATION_UPDATE_NOTICE":
    "ExpectedVersion não corresponde ao aviso de atualização atual do aplicativo.",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDVERSION_INVALID":
    "ExpectedVersion deve ser estritamente mais nova que a versão em execução.",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDVERSION_REQUIRED":
    "ExpectedVersion não pode estar vazio.",
  "error.reason.APPLICATION_UPGRADE_INSTALLATION_UNAVAILABLE":
    "A instalação da atualização do aplicativo não é elegível.",
  "error.reason.APPLICATION_UPGRADE_INSTALLER_DIGEST_INVALID":
    "Digest do instalador inválido.",
  "error.reason.APPLICATION_UPGRADE_INSUFFICIENT_FREE_SPACE_APPLICATION_UPGRADE":
    "Não há espaço livre suficiente para a atualização do aplicativo.",
  "error.reason.APPLICATION_UPGRADE_JOB_ALREADY_RUNNING":
    "Uma tarefa de atualização do aplicativo já está em execução.",
  "error.reason.APPLICATION_UPGRADE_JOURNAL_PHASE_UNSUPPORTED":
    "O registro da atualização do aplicativo contém uma fase não compatível.",
  "error.reason.APPLICATION_UPGRADE_JOURNAL_SCHEMA_UNSUPPORTED":
    "O registro da atualização do aplicativo usa um esquema não compatível.",
  "error.reason.APPLICATION_UPGRADE_NO_APPLICATION_UPDATE_NOTICE_UNAVAILABLE":
    "Nenhum aviso de atualização do aplicativo está disponível.",
  "error.reason.APPLICATION_UPGRADE_RUNNING_EXECUTABLE_NO_PARENT_DIRECTORY":
    "O executável em execução não tem diretório pai.",
  "error.reason.APPLICATION_UPGRADE_RUN_NOT_FOUND":
    "A execução da atualização do aplicativo não foi encontrada.",
  "error.reason.APPLICATION_UPGRADE_UPGRADE_MANIFEST_TAG_DOES_NOT_MATCH_EXPECTEDTAG":
    "A tag do manifesto de atualização não corresponde a expectedTag.",
  "error.reason.APPLICATION_UPGRADE_UPGRADE_MANIFEST_VERSION_DOES_NOT_MATCH_EXPECTEDVERSION":
    "A versão do manifesto de atualização não corresponde a expectedVersion.",
  "error.reason.AUTHORIZATION_ACTION_PERMISSION_DENIED":
    "Você não tem permissão para realizar esta ação.",
  "error.reason.AUTHORIZATION_LIBRARY_ACCESS_DENIED":
    "Você não tem acesso a esta biblioteca.",
  "error.reason.CATALOG_ADDITIONAL_FILE_QUEUEING_CANNOT_REPLACE_EXISTING_MEDIA":
    "Enfileirar um arquivo adicional não pode substituir a mídia existente.",
  "error.reason.CATALOG_ADDITIONAL_FILE_QUEUEING_DOES_NOT_SUPPORT_COLLECTION_SCOPES_YET":
    "Enfileirar arquivos adicionais ainda não é compatível com escopos de coleção.",
  "error.reason.CATALOG_ADDITIONAL_FILE_QUEUEING_REQUIRES_TITLE_EPISODE_SCOPE":
    "Enfileirar arquivos adicionais exige um escopo de título ou de episódio.",
  "error.reason.CATALOG_ADDITIONAL_FILE_QUEUEING_SUPPORTS_ONLY_TITLE_SINGLE_EPISODE_SCOPES":
    "Enfileirar arquivos adicionais só é compatível com escopos de título e de episódio único.",
  "error.reason.CATALOG_ADDITIONAL_FILE_TITLE_QUEUEING_SUPPORTS_ONLY_MOVIE_TITLES":
    "Enfileirar arquivos adicionais por título só é compatível com títulos de filme.",
  "error.reason.CATALOG_BEST_RELEASE_SEARCH_UNSUPPORTED":
    "A busca pelo melhor lançamento não é compatível com escopos de coleção.",
  "error.reason.CATALOG_BLOCKLIST_ENTRY_NOT_FOUND":
    "A entrada da lista de bloqueio não foi encontrada.",
  "error.reason.CATALOG_CHANGING_TITLE_FACET_UNSUPPORTED":
    "Não é possível alterar o tipo de mídia de um título porque os títulos não podem passar de uma biblioteca para outra.",
  "error.reason.CATALOG_COLLECTION_FIELD_REQUIRED":
    "Informe pelo menos um campo da coleção.",
  "error.reason.CATALOG_COLLECTION_INDEX_REQUIRED":
    "O índice da coleção é obrigatório.",
  "error.reason.CATALOG_COLLECTION_NOT_FOUND": "A coleção não foi encontrada.",
  "error.reason.CATALOG_COLLECTION_TYPE_REQUIRED":
    "O tipo de coleção é obrigatório.",
  "error.reason.CATALOG_COLLECTION_TYPE_UNKNOWN":
    "Tipo de coleção desconhecido.",
  "error.reason.CATALOG_CONFIGURED_QUALITY_PROFILE_MISSING_CATALOG":
    "Um perfil de qualidade configurado está ausente do catálogo.",
  "error.reason.CATALOG_DELETE_PREVIEW_CONFIRMATION_REQUIRED_BEFORE_DELETING_FILES_DISK":
    "É necessário confirmar a prévia da exclusão antes de excluir arquivos do disco.",
  "error.reason.CATALOG_DOWNLOAD_ALREADY_QUEUED_TITLE":
    "Já há um download na fila para este título.",
  "error.reason.CATALOG_DOWNLOAD_CLIENT_DISABLED":
    "O cliente de download selecionado está desativado.",
  "error.reason.CATALOG_DOWNLOAD_CLIENT_DOES_NOT_EXIST":
    "O cliente de download selecionado não existe.",
  "error.reason.CATALOG_DOWNLOAD_CLIENT_UNAVAILABLE":
    "O cliente de download selecionado não é elegível.",
  "error.reason.CATALOG_EPISODE_FIELD_REQUIRED":
    "Informe pelo menos um campo do episódio.",
  "error.reason.CATALOG_EPISODE_MISSING_EPISODE_NUMBER":
    "O episódio não tem número de episódio.",
  "error.reason.CATALOG_EPISODE_MISSING_SEASON_NUMBER":
    "O episódio não tem número de temporada.",
  "error.reason.CATALOG_EPISODE_NOT_FOUND": "O episódio não foi encontrado.",
  "error.reason.CATALOG_EPISODE_SEARCHES_REQUIRE_SEASON":
    "Buscas de episódios exigem uma temporada.",
  "error.reason.CATALOG_EPISODE_TYPE_REQUIRED":
    "O tipo de episódio é obrigatório.",
  "error.reason.CATALOG_EPISODE_TYPE_UNKNOWN": "Tipo de episódio desconhecido.",
  "error.reason.CATALOG_EXISTING_DOWNLOAD_NO_LONGER_SAFE_REPLACE":
    "Não é mais seguro substituir o download existente.",
  "error.reason.CATALOG_ID_ALREADY_ASSIGNED_TITLE":
    "Este ID externo já está atribuído a outro título.",
  "error.reason.CATALOG_INDEXER_UNKNOWN":
    "Um dos indexadores selecionados é desconhecido.",
  "error.reason.CATALOG_INTERACTIVE_RELEASE_SEARCH_NOT_FOUND":
    "A busca interativa de lançamentos não foi encontrada.",
  "error.reason.CATALOG_LIBRARY_NOT_FOUND": "A biblioteca não foi encontrada.",
  "error.reason.CATALOG_LISTED_BOTH_ADD_REMOVE":
    "Uma tag está listada tanto para adicionar quanto para remover; escolha uma opção.",
  "error.reason.CATALOG_MAGNET_LINK_NO_FILE_DOWNLOAD":
    "Este lançamento é um link magnet e não tem arquivo para baixar.",
  "error.reason.CATALOG_MEDIA_FILE_DELETION_ALREADY_RUNNING":
    "Já há uma exclusão em andamento para este arquivo de mídia.",
  "error.reason.CATALOG_MEDIA_FILE_NOT_FOUND":
    "O arquivo de mídia não foi encontrado.",
  "error.reason.CATALOG_METADATA_LANGUAGE_INVALID":
    "O idioma dos metadados deve ser eng, spa, fra, deu, ita, por, kor, zho, jpn, nld, ces ou rus.",
  "error.reason.CATALOG_MINIMUM_AVAILABILITY_INVALID":
    "A disponibilidade mínima deve ser announced, in_cinemas ou released.",
  "error.reason.CATALOG_MINIMUM_AVAILABILITY_ONLY_VALID_MOVIE_TITLES":
    "A disponibilidade mínima só é válida para títulos de filme.",
  "error.reason.CATALOG_MOST_RELEASES_DOWNLOADED_ONCE":
    "No máximo 50 lançamentos podem ser baixados de uma vez.",
  "error.reason.CATALOG_MOVIE_ENTITY_NOT_FOUND":
    "A entidade de filme não foi encontrada.",
  "error.reason.CATALOG_MOVIE_METADATA_RESPONSE_MISSING_TITLE_NOT_FOUND":
    "O SMG não retornou metadados para este filme.",
  "error.reason.CATALOG_MOVIE_SEARCHES_CANNOT_INCLUDE_SEASON_EPISODE":
    "Buscas de filmes não podem incluir temporada nem episódio.",
  "error.reason.CATALOG_MOVIE_TITLE_DOES_NOT_CANONICAL_FOLDER_PATH":
    "O título de filme não tem um caminho de pasta canônico.",
  "error.reason.CATALOG_NOT_DEFINED_TAG":
    "Esta tag não está definida; um administrador precisa adicioná-la em Configurações antes que ela possa ser aplicada.",
  "error.reason.CATALOG_NO_QUALITY_PROFILE_NOT_CONFIGURED":
    "Nenhum perfil de qualidade está configurado; escolha um perfil global, de categoria, de biblioteca ou de título.",
  "error.reason.CATALOG_NO_USABLE_DOWNLOAD_SOURCE":
    "Este lançamento não tem uma origem de download utilizável.",
  "error.reason.CATALOG_PENDING_RENAME_REFERS_MISSING_TITLE_TAG":
    "Uma renomeação pendente se refere a uma tag de título que não existe mais.",
  "error.reason.CATALOG_PRIMARY_MOVIE_FILE_ONLY_SET_MOVIE_TITLES_SERIES_MOVIE_FILES_EPISODE_FILES":
    "O arquivo de filme principal só pode ser definido para títulos de filme, arquivos de filmes de série ou arquivos de episódio.",
  "error.reason.CATALOG_PROVIDE_EXACTLY_ONE_TITLE_ID_QUERY":
    "Informe exatamente um entre o ID do título e a consulta.",
  "error.reason.CATALOG_RELEASE_DOWNLOAD_REQUIRED":
    "Selecione pelo menos um lançamento para baixar.",
  "error.reason.CATALOG_RELEASE_NO_LONGER_SEARCH_NOT_FOUND":
    "Este lançamento não está mais nos resultados da pesquisa. Pesquise novamente.",
  "error.reason.CATALOG_RELEASE_NO_PROTOCOL": "O lançamento não tem protocolo.",
  "error.reason.CATALOG_RELEASE_NO_USABLE_DOWNLOAD_SOURCE":
    "O lançamento não tem uma origem de download utilizável.",
  "error.reason.CATALOG_RELEASE_SIZE_DOES_NOT_MATCH_SIGNED_CANDIDATE":
    "O tamanho do lançamento não corresponde ao candidato assinado.",
  "error.reason.CATALOG_ROOTFOLDERID_MUST_REFERENCE_ROOT_TITLE_LIBRARY":
    "RootFolderId deve fazer referência a uma raiz da biblioteca do título.",
  "error.reason.CATALOG_ROOT_REQUIRED":
    "A biblioteca do título deve ter pelo menos uma pasta raiz.",
  "error.reason.CATALOG_SEARCH_QUERY_REQUIRED":
    "A consulta de busca é obrigatória.",
  "error.reason.CATALOG_SELECTED_FILE_OUTSIDE_TITLE_S_CANONICAL_MOVIE_FOLDER":
    "O arquivo selecionado está fora da pasta de filme canônica do título.",
  "error.reason.CATALOG_SELECTED_RELEASE_FILES_EXCEED_64_MIB_DOWNLOAD_BUNDLE_LIMIT":
    "Os arquivos de lançamento selecionados excedem o limite de 64 MiB do pacote de download.",
  "error.reason.CATALOG_SERIES_MOVIE_DOES_NOT_BELONG_TITLE":
    "O filme da série não pertence ao título.",
  "error.reason.CATALOG_SERIES_MOVIE_LINK_NOT_FOUND":
    "O vínculo do filme da série não foi encontrado.",
  "error.reason.CATALOG_SERIES_MOVIE_NOT_FOUND":
    "O filme da série não foi encontrado.",
  "error.reason.CATALOG_SERIES_MOVIE_REQUIRED":
    "Informe pelo menos um filme da série.",
  "error.reason.CATALOG_SERIES_MOVIE_SEARCHES_CANNOT_INCLUDE_SEASON_EPISODE":
    "Buscas de filmes da série não podem incluir temporada nem episódio.",
  "error.reason.CATALOG_SMG_ID_OUT_OF_RANGE":
    "O ID do SMG deve ser um número positivo.",
  "error.reason.CATALOG_SMG_NO_SERIES_NOT_FOUND":
    "O SMG não tem série para este título.",
  "error.reason.CATALOG_SNAPSHOT_JSON_COLUMN_INVALID":
    "JSON do snapshot inválido.",
  "error.reason.CATALOG_SNAPSHOT_TITLE_MISSING_AMBIGUOUS":
    "O título do snapshot está ausente ou é ambíguo.",
  "error.reason.CATALOG_SNAPSHOT_TITLE_NO_LONGER_EXISTS":
    "O título do snapshot não existe mais.",
  "error.reason.CATALOG_TAG_ADD_REMOVE_REQUIRED":
    "Informe pelo menos uma tag para adicionar ou remover.",
  "error.reason.CATALOG_TITLES_NO_SERIES_METADATA":
    "Títulos deste tipo não têm metadados de série.",
  "error.reason.CATALOG_TITLE_CARRY_MOST_TAGS":
    "Um título pode ter no máximo 50 tags; esta alteração o deixaria com mais.",
  "error.reason.CATALOG_TITLE_FACET_UNSUPPORTED":
    "Tipo de mídia do título não compatível.",
  "error.reason.CATALOG_TITLE_FIELD_REQUIRED":
    "Informe pelo menos um campo do título.",
  "error.reason.CATALOG_TITLE_IDENTITY_REQUIRED":
    "Uma identidade de título é obrigatória.",
  "error.reason.CATALOG_TITLE_NAME_REQUIRED": "O nome do título é obrigatório.",
  "error.reason.CATALOG_TITLE_REQUIRED": "Informe pelo menos um título.",
  "error.reason.CATALOG_TITLE_TAG_CHANGED_WHILE_RENAME_PENDING":
    "Uma tag de título mudou enquanto a renomeação estava pendente.",
  "error.reason.CATALOG_TOO_MANY_CONCURRENT_INTERACTIVE_SEARCHES":
    "Há buscas interativas simultâneas demais.",
  "error.reason.CATALOG_TVDB_ID_INVALID": "O ID do TVDB deve ser um número.",
  "error.reason.CONFIGURATION_CANDIDATE_EXPECTED_STATES_REQUIRED":
    "Uma transição de candidato deve indicar os estados que espera.",
  "error.reason.CONFIGURATION_LIFECYCLE_ATTEMPT_RESULT_REQUIRED":
    "A conclusão de uma etapa de ação do ciclo de vida deve trazer um resultado de tentativa.",
  "error.reason.CONFIGURATION_LIFECYCLE_CANDIDATE_ALREADY_ACTIVE":
    "A regra de ciclo de vida já tem um candidato ativo para o título.",
  "error.reason.CONFIGURATION_LIFECYCLE_CANDIDATE_PAGE_TOO_LARGE":
    "O progresso da sequência do ciclo de vida aceita no máximo 100 candidatos por página.",
  "error.reason.CONFIGURATION_LIFECYCLE_DISPATCH_STATE_INVALID":
    "O despacho de uma tarefa genérica do ciclo de vida deve começar no estado de despacho.",
  "error.reason.CONFIGURATION_LIFECYCLE_FAILED_STEP_ID_REQUIRED":
    "O marcador de falha da sequência do ciclo de vida não tem o ID da etapa que falhou.",
  "error.reason.CONFIGURATION_LIFECYCLE_JOB_RUN_ID_REQUIRED":
    "Recibos aceitos de tarefas do ciclo de vida exigem um ID de execução de tarefa real.",
  "error.reason.CONFIGURATION_LIFECYCLE_MEMBERSHIP_TERMINAL":
    "A participação na sequência do ciclo de vida é terminal até uma não correspondência confirmada.",
  "error.reason.CONFIGURATION_LIFECYCLE_RECEIPT_EXPECTED_STATES_REQUIRED":
    "Uma transição de recibo de tarefa do ciclo de vida deve indicar os estados esperados.",
  "error.reason.CONFIGURATION_LIFECYCLE_RECEIPT_PAGE_TOO_LARGE":
    "A projeção de recibos da sequência do ciclo de vida aceita no máximo 700 etapas.",
  "error.reason.CONFIGURATION_LIFECYCLE_RETRY_ATTEMPT_NOT_ADVANCED":
    "Uma etapa de ação do ciclo de vida repetida deve avançar sua tentativa.",
  "error.reason.CONFIGURATION_LIFECYCLE_RULE_HAS_HISTORY":
    "Esta regra de ciclo de vida tem candidatos ativos ou histórico de ações; desative-a em vez disso.",
  "error.reason.CONFIGURATION_LIFECYCLE_SEQUENCE_IDENTITY_MISMATCH":
    "A etapa de ação do ciclo de vida não corresponde à identidade persistida da sua sequência.",
  "error.reason.CONFIGURATION_LIFECYCLE_STEP_ATTEMPT_INVALID":
    "A reivindicação de uma etapa de ação do ciclo de vida deve iniciar uma tentativa em execução não negativa.",
  "error.reason.CONFIGURATION_LIFECYCLE_STEP_PREFIX_MISMATCH":
    "O marcador de falha da sequência do ciclo de vida não preserva o prefixo das etapas.",
  "error.reason.CONFIGURATION_LIFECYCLE_STEP_TARGET_INVALID":
    "A reivindicação de uma etapa de ação do ciclo de vida tem uma identidade de alvo inválida.",
  "error.reason.CONFIGURATION_LIFECYCLE_SUCCESS_EVIDENCE_INCOMPLETE":
    "O marcador de sucesso da sequência do ciclo de vida não tem evidências completas das etapas.",
  "error.reason.CONFIGURATION_LIFECYCLE_TERMINAL_EVIDENCE_MISMATCH":
    "O marcador terminal do ciclo de vida não corresponde às evidências persistidas das etapas.",
  "error.reason.CONFIGURATION_LIFECYCLE_TERMINAL_STATE_MISMATCH":
    "O marcador terminal da sequência do ciclo de vida e o estado terminal do candidato divergem.",
  "error.reason.CONFIGURATION_LIFECYCLE_TERMINAL_STEP_IDS_INVALID":
    "O marcador terminal da sequência do ciclo de vida tem IDs de etapas esperadas inválidos.",
  "error.reason.CONFIGURATION_PLUGIN_NOT_INSTALLED":
    "O plugin não está mais instalado.",
  "error.reason.CONFIGURATION_PLUGIN_SETTINGS_PLUGIN_REQUIRED":
    "As configurações do plugin exigem um plugin instalado.",
  "error.reason.CONFIGURATION_QUALITY_PROFILE_REPLACEMENT_SCOPE_REQUIRED":
    "O escopo é obrigatório para substituir perfis de qualidade.",
  "error.reason.CONFIGURATION_QUALITY_PROFILE_SCOPE_REQUIRED":
    "O escopo é obrigatório para listar perfis de qualidade.",
  "error.reason.CONFIGURATION_RULE_COPY_SOURCE_NOT_USER_RULE":
    "Conjuntos de regras copiados devem ser regras de usuário comuns.",
  "error.reason.CONFIGURATION_RULE_PACK_OWNERSHIP_MISMATCH":
    "O conjunto de regras não pertence ao pacote solicitado.",
  "error.reason.CONFIGURATION_SETTING_DELETE_IDENTITY_REQUIRED":
    "O escopo e a chave da configuração são obrigatórios para excluir uma substituição de configuração.",
  "error.reason.CONFIGURATION_SETTING_KEY_AMBIGUOUS":
    "Esta chave de configuração existe em mais de uma categoria.",
  "error.reason.CONFIGURATION_SETTING_READ_IDENTITY_REQUIRED":
    "O escopo e a chave da configuração são obrigatórios para ler uma configuração.",
  "error.reason.CONFIGURATION_SETTING_UPDATE_IDENTITY_REQUIRED":
    "O escopo e a chave da configuração são obrigatórios para atualizar uma configuração.",
  "error.reason.CONFIGURATION_SETTING_VALUE_EMPTY":
    "O valor da configuração não pode estar vazio.",
  "error.reason.CONFIGURATION_SUBTITLE_PROVIDER_CONFIG_NOT_FOUND":
    "Não foi possível encontrar a configuração do provedor de legendas.",
  "error.reason.CONFIGURATION_SUBTITLE_PROVIDER_UPDATE_EMPTY":
    "Informe pelo menos um campo de configuração do provedor de legendas.",
  "error.reason.CONFIGURATION_UNKNOWN_SETTING_KEY":
    "Chave de configuração desconhecida.",
  "error.reason.DATASTORE_BACKUP_BLOB_BASE64_INVALID":
    "O conteúdo do blob do backup não é base64 válido.",
  "error.reason.DATASTORE_BACKUP_BLOB_BYTES_MISSING":
    "O conteúdo do blob do backup não tem os bytes em base64.",
  "error.reason.DATASTORE_BACKUP_BYTEA_UNSUPPORTED":
    "A linha do backup contém um valor bytea do PostgreSQL não compatível.",
  "error.reason.DATASTORE_BACKUP_FOREIGN_KEY_INVALID":
    "O banco de dados restaurado falhou na validação de chaves estrangeiras.",
  "error.reason.DATASTORE_BACKUP_INTEGER_OUT_OF_RANGE":
    "A linha do backup contém um inteiro fora do intervalo i64 do SQLite.",
  "error.reason.DATASTORE_BACKUP_NUMBER_UNSUPPORTED":
    "A linha do backup contém um valor numérico não compatível.",
  "error.reason.DATASTORE_BACKUP_REQUIRED_COLUMN_MISSING":
    "A linha do backup não tem uma coluna obrigatória.",
  "error.reason.DATASTORE_BACKUP_REQUIRED_COLUMN_NULL":
    "A linha do backup contém nulo em uma coluna obrigatória.",
  "error.reason.DATASTORE_BACKUP_ROW_IMPORT_FAILED":
    "Falha ao importar uma linha do backup de uma tabela.",
  "error.reason.DATASTORE_BACKUP_ROW_INVALID":
    "Linha do backup inválida em uma tabela.",
  "error.reason.DATASTORE_BACKUP_ROW_NOT_OBJECT":
    "A linha do backup deve ser um objeto.",
  "error.reason.DATASTORE_BACKUP_ROW_UNREADABLE":
    "Falha ao ler a linha do backup.",
  "error.reason.DATASTORE_BACKUP_TABLE_MISSING":
    "Falta o conteúdo de uma tabela no backup.",
  "error.reason.DATASTORE_BACKUP_TABLE_SET_MISMATCH":
    "O conjunto de tabelas do backup não corresponde ao catálogo de restauração atual.",
  "error.reason.DATASTORE_BACKUP_TIMESTAMP_BLANK":
    "A linha do backup contém um carimbo de data/hora obrigatório em branco.",
  "error.reason.DATASTORE_DATABASE_MIGRATION_CHECK_FAILED":
    "A verificação de migrações do banco de dados falhou; há migrações pendentes.",
  "error.reason.DATASTORE_DIRECTORY_RESTORE_ENGINE_UNSUPPORTED":
    "A restauração de um diretório de backup preparado só é compatível com PostgreSQL.",
  "error.reason.DATASTORE_PASSWORD_FILE_EMPTY":
    "SCRYER_DB_PASSWORD_FILE não continha uma senha.",
  "error.reason.DATASTORE_PASSWORD_FILE_UNREADABLE":
    "Falha ao ler SCRYER_DB_PASSWORD_FILE.",
  "error.reason.DATASTORE_POSTGRES_DATABASE_REQUIRED":
    "A URL do armazenamento de dados PostgreSQL deve incluir um nome de banco de dados.",
  "error.reason.DATASTORE_POSTGRES_HOST_REQUIRED":
    "A URL do armazenamento de dados PostgreSQL deve incluir um host.",
  "error.reason.DATASTORE_POSTGRES_PASSWORD_INVALID":
    "Falha ao definir a senha do PostgreSQL na URL do armazenamento de dados.",
  "error.reason.DATASTORE_POSTGRES_PASSWORD_REQUIRED":
    "O armazenamento de dados PostgreSQL exige SCRYER_DB_PASSWORD, SCRYER_DB_PASSWORD_FILE ou uma senha na URL.",
  "error.reason.DATASTORE_POSTGRES_SSLMODE_REQUIRED":
    "A URL do armazenamento de dados PostgreSQL deve incluir um sslmode explícito.",
  "error.reason.DATASTORE_POSTGRES_SSLMODE_UNSUPPORTED":
    "O modo SSL do PostgreSQL não é compatível.",
  "error.reason.DATASTORE_POSTGRES_USERNAME_INVALID":
    "Falha ao definir o usuário do PostgreSQL na URL do armazenamento de dados.",
  "error.reason.DATASTORE_POSTGRES_USERNAME_REQUIRED":
    "O armazenamento de dados PostgreSQL exige SCRYER_DB_USER ou um usuário na URL.",
  "error.reason.DATASTORE_RESTORED_EVENT_INVALID":
    "Falha ao codificar o conteúdo do evento de domínio restaurado.",
  "error.reason.DATASTORE_RESTORED_EXPLANATION_COMPACTION_FAILED":
    "Falha ao compactar a explicação de lançamento restaurada.",
  "error.reason.DATASTORE_RESTORED_EXPLANATION_INVALID":
    "Falha ao codificar a explicação de lançamento restaurada.",
  "error.reason.DATASTORE_RESTORED_EXPLANATION_NULL":
    "Uma explicação de lançamento restaurada presente foi codificada como nula.",
  "error.reason.DATASTORE_RESTORED_JSON_INVALID":
    "O valor restaurado contém JSON inválido.",
  "error.reason.DATASTORE_RESTORED_REQUIRED_VALUE_NULL":
    "Um valor restaurado obrigatório é nulo.",
  "error.reason.DATASTORE_RESTORED_TABLE_ROW_COUNT_MISMATCH":
    "A contagem de linhas da tabela restaurada não corresponde ao backup.",
  "error.reason.DATASTORE_URL_INVALID": "SCRYER_DB_URL inválida.",
  "error.reason.DATASTORE_URL_SCHEME_UNSUPPORTED":
    "A URL do armazenamento de dados deve usar SQLite ou PostgreSQL.",
  "error.reason.DISCOVERY_CONTEXT_CHANGE_TYPE_UNSUPPORTED":
    "Um tipo de alteração de contexto da descoberta não é compatível.",
  "error.reason.DISCOVERY_HOME_HERO_NOT_FOUND":
    "O destaque da página inicial da descoberta não foi encontrado.",
  "error.reason.DISCOVERY_INCREMENTAL_RELOAD_RESOLVES_CHANGED_SUBJECTS_ABOVE_SMG_LIMIT":
    "A recarga incremental da descoberta resolve mais de 250 assuntos alterados, acima do limite do SMG.",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_CHANGE_INVALID_PREVIOUS_SUBJECT_JSON":
    "Uma alteração pendente da descoberta tem JSON do assunto anterior inválido.",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_CHANGE_INVALID_RAW_SUBJECT_JSON":
    "Uma alteração pendente da descoberta tem JSON bruto do assunto inválido.",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_CHANGE_MISSING_RAW_SUBJECT_JSON":
    "Uma alteração pendente da descoberta não tem o JSON bruto do assunto.",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_CHANGE_MISSING_SUBJECT_KEY":
    "Uma alteração pendente da descoberta não tem a chave do assunto.",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_REMATCH_MISSING_PREVIOUS_SUBJECT_KEY":
    "Uma nova correspondência pendente da descoberta não tem a chave do assunto anterior.",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_REMOVAL_MISSING_SUBJECT_KEY":
    "Uma remoção pendente da descoberta não tem a chave do assunto.",
  "error.reason.DOWNLOAD_CLIENT_CONFIG_JSON_INVALID":
    "JSON de configuração do cliente de download inválido.",
  "error.reason.DOWNLOAD_PATH_MAPPING_DOWNLOAD_CLIENT_CONFIG_JSON_INVALID":
    "JSON de configuração do cliente de download inválido.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_INVALID":
    "Os mapeamentos de caminho remoto salvos não são válidos.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_DUPLICATES_EXISTING_REMOTE_PATH_ROOT":
    "Uma linha de mapeamento de caminho remoto repete um caminho remoto que já está mapeado.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_INVALID":
    "Cada linha de mapeamento de caminho remoto deve usar o formato REMOTE => LOCAL.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_LOCAL_PATH_INVALID":
    "O caminho local de um mapeamento de caminho remoto deve ser absoluto.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_REMOTE_PATH_CANNOT_END_WHITESPACE":
    "O caminho remoto de um mapeamento não pode terminar com espaço em branco.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_REMOTE_PATH_CANNOT_START_WHITESPACE":
    "O caminho remoto de um mapeamento não pode começar com espaço em branco.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_REQUIRES_LOCAL_PATH":
    "Uma linha de mapeamento de caminho remoto não tem o caminho local.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_REQUIRES_REMOTE_PATH":
    "Uma linha de mapeamento de caminho remoto não tem o caminho remoto.",
  "error.reason.EVENTS_ACTIVE_PLUGIN_INSTALL_PROGRESS_NOT_FOUND":
    "Não há instalação deste plugin em andamento.",
  "error.reason.EVENTS_EPISODE_NOT_FOUND": "O episódio não foi encontrado.",
  "error.reason.EVENTS_LIBRARY_ACCESS_DENIED":
    "Você não tem acesso a esta biblioteca.",
  "error.reason.EXTERNAL_ACCOUNT_IDENTITY_MISMATCH":
    "A conta externa já está vinculada a outra identidade do provedor.",
  "error.reason.EXTERNAL_ACCOUNT_LINKED_ELSEWHERE":
    "Esta conta já está vinculada a outro usuário.",
  "error.reason.EXTERNAL_IMPORT_API_VERSION_EXPECTED_ONE_UNSUPPORTED":
    "A versão da API do aplicativo externo não é compatível.",
  "error.reason.EXTERNAL_IMPORT_COULD_NOT_DETERMINE_VERSION":
    "Não foi possível determinar a versão do aplicativo externo.",
  "error.reason.EXTERNAL_IMPORT_DID_NOT_REPORT_API_VERSION":
    "O aplicativo externo não informou uma versão da API.",
  "error.reason.EXTERNAL_IMPORT_INVALID_HOST":
    "A URL de origem tem um host inválido.",
  "error.reason.EXTERNAL_IMPORT_SESSION_GONE":
    "A sessão de importação não existe mais. Conecte-se novamente.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_APPLICATION_MISMATCH":
    "A URL de origem pertence a outro aplicativo.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_URL_INVALID":
    "A URL de origem é inválida.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_URL_QUERY_OR_FRAGMENT":
    "A URL de origem não pode incluir uma query string nem um fragmento.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_UNREACHABLE":
    "Não foi possível acessar o aplicativo de origem. Verifique a URL e se ele está em execução.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_UNAUTHORIZED":
    "O aplicativo de origem recusou a chave de API.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_RATE_LIMITED":
    "Solicitações demais ao aplicativo de origem. Tente novamente em instantes.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_ENDPOINT_MISSING":
    "O aplicativo de origem não oferece a API esperada. Verifique a URL e o caminho base.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_UNEXPECTED_RESPONSE":
    "O aplicativo de origem retornou uma resposta que o Scryer não conseguiu ler.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_RESPONSE_TOO_LARGE":
    "O aplicativo de origem retornou mais dados do que o Scryer aceita.",
  "error.reason.RULE_IMPORT_INVALID_REQUEST":
    "Esta solicitação de importação de regras não é válida.",
  "error.reason.RULE_IMPORT_REQUEST_CHANGED":
    "Esta importação já foi iniciada com outra origem. Inicie uma nova importação.",
  "error.reason.RULE_IMPORT_NOT_OWNED":
    "Esta importação de regras não existe ou pertence a outro usuário.",
  "error.reason.RULE_IMPORT_QUEUE_FULL":
    "Há importações de regras demais em andamento. Aguarde uma terminar.",
  "error.reason.RULE_IMPORT_API_KEY_REQUIRED":
    "É necessária uma chave de API para esta origem.",
  "error.reason.RULE_IMPORT_TRANSLATOR_UNAVAILABLE":
    "O Scryer ainda não consegue converter regras desta origem.",
  "error.reason.RULE_IMPORT_FETCH_FAILED":
    "Não foi possível ler as regras do aplicativo de origem.",
  "error.reason.RULE_IMPORT_TOO_MANY_ITEMS":
    "A origem tem mais regras do que uma importação aceita.",
  "error.reason.RULE_IMPORT_INTERRUPTED":
    "A importação de regras foi interrompida antes de terminar.",
  "error.reason.RULE_IMPORT_ALREADY_EXISTS":
    "Já existe uma regra com este nome, então ela foi ignorada.",
  "error.reason.RULE_IMPORT_ITEM_FAILED":
    "Não foi possível importar esta regra.",
  "error.reason.RULE_IMPORT_PROFILES_UNAVAILABLE":
    "Não foi possível ler alguns perfis de qualidade da origem.",
  "error.reason.RULE_IMPORT_TOO_MANY_PROFILE_SOURCES":
    "A origem faz referência a mais aplicativos conectados do que uma importação lê.",
  "error.reason.RULE_IMPORT_FORMAT_UNTRANSLATABLE":
    "Este formato personalizado usa condições que o Scryer não consegue converter, então nenhuma regra foi salva.",
  "error.reason.RULE_IMPORT_FORMAT_UNREADABLE":
    "Não foi possível ler este formato personalizado, então nenhuma regra foi salva.",
  "error.reason.RULE_IMPORT_PROFILE_SCORES_UNMATCHED":
    "Os perfis de qualidade pontuam este formato de forma diferente, e o Scryer não consegue associar alguns deles a um único perfil de qualidade do Scryer. A regra pontua 0 até você revisá-la.",
  "error.reason.RULE_IMPORT_PLAN_FAILED":
    "O Scryer não conseguiu preparar a importação a partir das próprias configurações. Nenhuma regra foi salva.",
  "error.reason.RULE_IMPORT_PROFILE_SCORES_APPLIED":
    "A pontuação segue o perfil de qualidade do Scryer com o mesmo nome.",
  "error.reason.RULE_IMPORT_FORMAT_UNSCORED":
    "Todos os perfis de qualidade pontuam este formato com 0, então a regra pontua 0.",
  "error.reason.RULE_IMPORT_GROUP_UNTRANSLATABLE":
    "Não foi possível traduzir este grupo de regras, então ele foi salvo como uma regra inicial para ser concluída manualmente.",
  "error.reason.MAINTAINERR_IMPORT_JSON_TOO_LARGE":
    "O Maintainerr retornou mais dados do que uma importação lê.",
  "error.reason.MAINTAINERR_IMPORT_GROUPS_JSON_INVALID":
    "Não foi possível ler os grupos de regras do Maintainerr.",
  "error.reason.MAINTAINERR_IMPORT_CONSTANTS_JSON_INVALID":
    "Não foi possível ler o catálogo de regras do Maintainerr.",
  "error.reason.MAINTAINERR_IMPORT_GROUPS_TOO_MANY":
    "O Maintainerr tem mais grupos de regras do que uma importação aceita.",
  "error.reason.MAINTAINERR_IMPORT_PROFILES_JSON_INVALID":
    "Não foi possível ler os perfis de qualidade do Sonarr ou Radarr retornados pelo Maintainerr.",
  "error.reason.EXTERNAL_IMPORT_VERSION_EXPECTED_MAJOR_NEWER_UNSUPPORTED":
    "Esta versão do aplicativo externo não é compatível; é necessária uma versão principal mais nova.",
  "error.reason.FOLDER_OWNERSHIP_CANNOT_CLAIM_LIBRARY_ROOT_TITLE_FOLDER":
    "Não é possível reivindicar uma raiz da biblioteca como pasta de título.",
  "error.reason.FOLDER_OWNERSHIP_CANNOT_COMPARE_FOLDER_FOLDER_OWNED_TITLE":
    "Não é possível comparar a pasta com uma pasta que pertence a outro título.",
  "error.reason.FOLDER_OWNERSHIP_CANNOT_INSPECT_FOLDER_OWNED_ANOTHER_TITLE":
    "Não é possível inspecionar uma pasta que pertence a outro título.",
  "error.reason.FOLDER_OWNERSHIP_CANNOT_INSPECT_TITLE_FOLDER":
    "Não é possível inspecionar a pasta do título.",
  "error.reason.FOLDER_OWNERSHIP_CANNOT_RESOLVE_TITLE_FOLDER":
    "Não é possível resolver a pasta do título.",
  "error.reason.FOLDER_OWNERSHIP_FOLDER_ALREADY_OWNED_TITLE":
    "A pasta já pertence a outro título.",
  "error.reason.FOLDER_OWNERSHIP_FOLDER_NOT_TITLE_BOUNDARY":
    "A pasta registrada do título é uma raiz da biblioteca, não uma pasta de título; corrija a pasta do título primeiro.",
  "error.reason.FOLDER_OWNERSHIP_FOLDER_OVERLAPS_FOLDER_OWNED_TITLE":
    "A pasta se sobrepõe a uma pasta que pertence a outro título.",
  "error.reason.FOLDER_OWNERSHIP_PATH_OUTSIDE_LIBRARY_ROOT":
    "Não é possível reivindicar uma pasta de título fora das raízes da sua biblioteca.",
  "error.reason.FOLDER_OWNERSHIP_RECYCLE_RESTORE_DESTINATION_OVERLAPS_ANOTHER_TITLE_S_OWNED_FOLDER":
    "O destino da restauração da lixeira se sobrepõe à pasta de outro título; os arquivos da lixeira foram preservados.",
  "error.reason.FOLDER_OWNERSHIP_RECYCLE_RESTORE_PATH_OUTSIDE_TITLE_S_CURRENT_OWNED_FOLDER":
    "O caminho da restauração da lixeira está fora da pasta atual do título; resolva a mudança de pasta antes de restaurar.",
  "error.reason.FOLDER_OWNERSHIP_TITLE_ALREADY_OWNS_ANOTHER_FOLDER":
    "Este título já é dono de outra pasta.",
  "error.reason.FOLDER_OWNERSHIP_TITLE_FOLDER_CHANGED":
    "A pasta do título mudou enquanto isto era salvo. Recarregue e tente novamente.",
  "error.reason.FOLDER_OWNERSHIP_TITLE_FOLDER_INVALID":
    "A pasta do título deve ser um caminho absoluto sem referências ao diretório pai.",
  "error.reason.FOLDER_OWNERSHIP_TITLE_FOLDER_NO_EXISTING_ANCESTOR":
    "A unidade ou o volume da pasta do título está ausente.",
  "error.missingDriveNamed":
    "Não é possível acessar a pasta do título {{titleFolder}}: a unidade ou o volume {{missingDrive}} está ausente.",
  "error.weaverVersionUnsupportedNamed":
    "Torrents exigem o Weaver {{requiredVersion}} ou posterior; este Weaver informa a versão {{reportedVersion}}.",
  "error.unprovenLinkLeftBehindNamed":
    "Não foi possível provar que um link criado no destino é a origem nem removê-lo, então ele continua em {{leftBehindPath}}. A origem foi preservada; verifique esse caminho antes de tentar novamente.",
  "error.reason.FOLDER_OWNERSHIP_TITLE_FOLDER_PATH_REQUIRED":
    "O caminho da pasta do título é obrigatório.",
  "error.reason.FS_SAFETY_CONFIGURED_MEDIA_ROOT_EMPTY":
    "Uma raiz de mídia configurada está vazia.",
  "error.reason.FS_SAFETY_CONFIGURED_MEDIA_ROOT_NOT_DIRECTORY":
    "Uma raiz de mídia configurada não é um diretório.",
  "error.reason.FS_SAFETY_CONFIGURED_MEDIA_ROOT_SYMLINK":
    "Uma raiz de mídia configurada é um link simbólico.",
  "error.reason.FS_SAFETY_CONFIGURED_MEDIA_ROOT_UNAVAILABLE":
    "Uma raiz de mídia configurada não está disponível.",
  "error.reason.FS_SAFETY_CONFIGURED_MEDIA_ROOT_UNREADABLE":
    "Uma raiz de mídia configurada não pode ser lida.",
  "error.reason.HTTP_API_EXPLORER_DISABLED":
    "O explorador de API está desativado.",
  "error.reason.HTTP_API_EXPLORER_MODE_DUPLICATE":
    "Modo de acesso do explorador de API duplicado.",
  "error.reason.HTTP_API_EXPLORER_MODE_INVALID":
    "Modo de acesso do explorador de API inválido.",
  "error.reason.HTTP_API_EXPLORER_SESSION_CHANGED":
    "A sessão do explorador de API mudou.",
  "error.reason.HTTP_API_EXPLORER_WEB_SESSION_REQUIRED":
    "O explorador de API exige uma sessão web.",
  "error.reason.HTTP_AUTHORIZATION_HEADER_INVALID":
    "Cabeçalho de autorização inválido.",
  "error.reason.HTTP_BACKUP_BUNDLE_NOT_FOUND":
    "Não foi possível encontrar o pacote de backup.",
  "error.reason.HTTP_BACKUP_DOWNLOAD_AUTHORIZATION_INVALID":
    "A autorização de download do backup é inválida.",
  "error.reason.HTTP_BACKUP_DOWNLOAD_AUTHORIZATION_REQUIRED":
    "A autorização de download do backup é obrigatória.",
  "error.reason.HTTP_BACKUP_FILENAME_INVALID":
    "Nome de arquivo de backup inválido.",
  "error.reason.HTTP_BACKUP_METADATA_NOT_FOUND":
    "Não foi possível encontrar os metadados do backup.",
  "error.reason.HTTP_BACKUP_TICKET_QUERY_FORBIDDEN":
    "O tíquete de download do backup na query string não é aceito.",
  "error.reason.HTTP_RELEASE_DOWNLOAD_REQUEST_INVALID":
    "Solicitação de download de lançamento inválida.",
  "error.reason.IDENTITY_ADMINISTRATOR_BOOTSTRAP_SEED_STALE":
    "Os dados iniciais do administrador padrão mudaram durante a inicialização.",
  "error.reason.IDENTITY_API_KEY_NOT_ENVIRONMENT_MANAGED":
    "Uma chave de API com este ID de consulta não é gerenciada pelo ambiente.",
  "error.reason.IDENTITY_AUTHENTICATION_SESSION_INVALIDATED":
    "A sessão de autenticação foi invalidada.",
  "error.reason.IDENTITY_EMBY_ACCOUNT_DISABLED":
    "A conta do Emby está desativada.",
  "error.reason.IDENTITY_EMBY_API_KEY_LIST_ACCESS_DENIED":
    "O administrador do Emby não pode listar chaves de API.",
  "error.reason.IDENTITY_EMBY_AVATAR_ID_INVALID":
    "Identificador de avatar do Emby inválido.",
  "error.reason.IDENTITY_EMBY_BASE_URL_INVALID":
    "A URL base do Emby é inválida.",
  "error.reason.IDENTITY_EMBY_BASE_URL_PATH_FORBIDDEN":
    "A URL base do Emby não pode conter segmentos de caminho.",
  "error.reason.IDENTITY_EMBY_BASE_URL_UNSAFE":
    "A URL base do Emby deve ser uma URL HTTP(S) absoluta sem credenciais, query ou fragmento.",
  "error.reason.IDENTITY_EMBY_CONNECT_CREDENTIALS_INVALID":
    "Credenciais do Emby Connect inválidas.",
  "error.reason.IDENTITY_EMBY_CONNECT_SERVER_ACCESS_DENIED":
    "A conta do Emby Connect não pode acessar o servidor configurado.",
  "error.reason.IDENTITY_EMBY_CONNECT_SIGN_IN_FAILED":
    "Falha no login do Emby Connect.",
  "error.reason.IDENTITY_EMBY_CREDENTIALS_INVALID":
    "Credenciais do Emby inválidas.",
  "error.reason.IDENTITY_EMBY_CREDENTIAL_INVALID":
    "A credencial do Emby é inválida.",
  "error.reason.IDENTITY_EMBY_ENDPOINT_URL_INVALID":
    "A URL do endpoint do Emby é inválida.",
  "error.reason.IDENTITY_EMBY_LOCAL_ADMINISTRATOR_REQUIRED":
    "A conta do Emby deve ser de um administrador local.",
  "error.reason.IDENTITY_EMBY_SERVER_IDENTITY_MISMATCH":
    "A identidade do servidor Emby não corresponde à conexão salva.",
  "error.reason.IDENTITY_EMBY_SERVER_NOT_RECOGNIZED":
    "A URL informada não é de um servidor Emby.",
  "error.reason.IDENTITY_EMBY_USER_LIST_ACCESS_DENIED":
    "A chave de API do Emby é inválida ou não pode listar usuários.",
  "error.reason.IDENTITY_EMBY_USER_VERIFICATION_FAILED":
    "Falha na verificação do usuário do Emby.",
  "error.reason.IDENTITY_EXTERNAL_ACCOUNT_IDENTITY_REQUIRED":
    "A identidade da conta externa deve estar presente ao reivindicar.",
  "error.reason.IDENTITY_EXTERNAL_ACCOUNT_NOT_FOUND":
    "Não foi possível encontrar a conta externa.",
  "error.reason.IDENTITY_JELLYFIN_ADMINISTRATOR_REQUIRED":
    "A conta do Jellyfin deve ser de administrador para criar uma chave de API do Scryer.",
  "error.reason.IDENTITY_JELLYFIN_ADMIN_CREDENTIALS_INVALID":
    "Credenciais de administrador do Jellyfin inválidas.",
  "error.reason.IDENTITY_JELLYFIN_API_KEY_LIST_ACCESS_DENIED":
    "O token de administrador do Jellyfin não pode listar chaves de API.",
  "error.reason.IDENTITY_JELLYFIN_API_KEY_UNAVAILABLE":
    "A chave de API do Jellyfin não está disponível.",
  "error.reason.IDENTITY_JELLYFIN_API_KEY_URL_INVALID":
    "A URL da chave de API do Jellyfin é inválida.",
  "error.reason.IDENTITY_JELLYFIN_API_KEY_USER_LIST_ACCESS_DENIED":
    "A chave de API do Jellyfin é inválida ou não tem acesso à lista de usuários.",
  "error.reason.IDENTITY_JELLYFIN_AUTHENTICATION_URL_INVALID":
    "A URL de autenticação do Jellyfin é inválida.",
  "error.reason.IDENTITY_JELLYFIN_BASE_URL_INVALID":
    "A URL base do Jellyfin é inválida.",
  "error.reason.IDENTITY_JELLYFIN_BASE_URL_QUERY_FRAGMENT_FORBIDDEN":
    "A URL base da conexão com o Jellyfin não pode incluir query nem fragmento.",
  "error.reason.IDENTITY_JELLYFIN_CREDENTIALS_INVALID":
    "Credenciais do Jellyfin inválidas.",
  "error.reason.IDENTITY_JELLYFIN_SERVER_NOT_RECOGNIZED":
    "A URL informada não se identificou como um servidor Jellyfin.",
  "error.reason.IDENTITY_JELLYFIN_SYSTEM_INFO_URL_INVALID":
    "A URL de informações do sistema do Jellyfin é inválida.",
  "error.reason.IDENTITY_JELLYFIN_USERS_URL_INVALID":
    "A URL de usuários do Jellyfin é inválida.",
  "error.reason.IDENTITY_JELLYFIN_USER_ID_INVALID":
    "O ID de usuário do Jellyfin é inválido.",
  "error.reason.IDENTITY_JELLYFIN_USER_LIST_ACCESS_DENIED":
    "A chave de API do Jellyfin é inválida ou não pode listar usuários.",
  "error.reason.IDENTITY_JELLYFIN_USER_URL_INVALID":
    "A URL de usuário do Jellyfin é inválida.",
  "error.reason.IDENTITY_JELLYFIN_USER_VERIFICATION_FAILED":
    "Falha na verificação do usuário do Jellyfin.",
  "error.reason.IDENTITY_LAST_SIGN_IN_METHOD_REQUIRED":
    "Não é possível remover o último método de login disponível.",
  "error.reason.IDENTITY_LOGIN_VERIFICATION_CHALLENGE_NOT_FOUND":
    "Não foi possível encontrar o desafio de verificação de login.",
  "error.reason.IDENTITY_MEDIA_SERVER_BASE_URL_INVALID":
    "A URL base do servidor de mídia é inválida.",
  "error.reason.IDENTITY_MEDIA_SERVER_REFRESH_API_KEY_REQUIRED":
    "A atualização do servidor de mídia exige uma chave de API.",
  "error.reason.IDENTITY_MEDIA_SERVER_SCAN_API_KEY_REQUIRED":
    "A verificação do catálogo do servidor de mídia exige uma chave de API.",
  "error.reason.IDENTITY_MEDIA_SERVER_SIGNAL_USER_ID_REQUIRED":
    "A leitura de sinais do servidor de mídia precisa de um ID de usuário do provedor.",
  "error.reason.IDENTITY_OAUTH_CLIENT_DISABLED_UNAVAILABLE":
    "O cliente OAuth está desativado ou indisponível.",
  "error.reason.IDENTITY_OAUTH_GRANT_NOT_FOUND":
    "Não foi possível encontrar a concessão OAuth.",
  "error.reason.IDENTITY_PASSKEY_DELETION_SESSION_STALE":
    "A sessão de exclusão da passkey não é mais a atual.",
  "error.reason.IDENTITY_PASSKEY_ENROLLMENT_SESSION_STALE":
    "A sessão de cadastro da passkey não é mais a atual.",
  "error.reason.IDENTITY_PASSWORD_CHANGE_NOT_REQUIRED":
    "A troca de senha não é mais necessária.",
  "error.reason.IDENTITY_PLEX_AUTH_TOKEN_INVALID":
    "Token de autenticação do Plex inválido.",
  "error.reason.IDENTITY_PLEX_AUTH_TOKEN_REQUIRED":
    "O token de autenticação do Plex é obrigatório.",
  "error.reason.IDENTITY_PLEX_REFRESH_SERVER_REQUIRED":
    "A atualização do Plex exige um servidor selecionado.",
  "error.reason.IDENTITY_PLEX_SCAN_SERVER_REQUIRED":
    "A verificação do catálogo do Plex exige um servidor selecionado.",
  "error.reason.IDENTITY_PLEX_SERVER_ACCESS_DENIED":
    "A conta do Plex não tem acesso ao servidor configurado.",
  "error.reason.IDENTITY_PLEX_USER_LIST_ACCESS_DENIED":
    "O token do Plex é inválido ou não pode listar usuários.",
  "error.reason.IDENTITY_RECOVERY_CODE_SESSION_STALE":
    "A sessão de substituição dos códigos de recuperação não é mais a atual.",
  "error.reason.IDENTITY_TOTP_CHALLENGE_NOT_FOUND":
    "Não foi possível encontrar o desafio TOTP.",
  "error.reason.IDENTITY_TOTP_CREDENTIAL_NOT_FOUND":
    "Não foi possível encontrar a credencial TOTP.",
  "error.reason.IDENTITY_TOTP_DISABLEMENT_SESSION_STALE":
    "A sessão de desativação do TOTP não é mais a atual.",
  "error.reason.IDENTITY_TOTP_ENROLLMENT_SESSION_STALE":
    "A sessão de cadastro do TOTP não é mais a atual.",
  "error.reason.IDENTITY_USER_NOT_FOUND":
    "Não foi possível encontrar o usuário.",
  "error.reason.IDENTITY_USER_UI_SETTINGS_NOT_FOUND":
    "Não foi possível encontrar as configurações de interface do usuário.",
  "error.reason.IDENTITY_WEBAUTHN_CHALLENGE_NOT_FOUND":
    "Não foi possível encontrar o desafio WebAuthn.",
  "error.reason.IDENTITY_WEBAUTHN_CREDENTIAL_NOT_FOUND":
    "Não foi possível encontrar a credencial WebAuthn.",
  "error.reason.IMPORT_ACTIVE_IMPORT_STREAM_NOT_FOUND":
    "O fluxo de importação ativo não foi encontrado.",
  "error.reason.IMPORT_ARCHIVE_DISCOVERY_DIRECTORY_DEPTH_LIMIT_EXCEEDED":
    "Limite de diretórios ou de profundidade na descoberta de arquivos compactados excedido.",
  "error.reason.IMPORT_ARCHIVE_DISCOVERY_ENTRY_LIMIT_EXCEEDED":
    "Limite de entradas na descoberta de arquivos compactados excedido.",
  "error.reason.IMPORT_ARCHIVE_ENTRY_ESCAPES_EXTRACTION_DIRECTORY":
    "Uma entrada do arquivo compactado sai do diretório de extração.",
  "error.reason.ARCHIVE_EXTRACTION_IN_PROGRESS":
    "Os arquivos compactados do download estão sendo extraídos; a importação aguarda a extração.",
  "error.reason.ARCHIVE_EXTRACTION_WORKSPACE_OCCUPIED":
    "A pasta de extração do download contém algo que o Scryer não criou para ela; o conteúdo foi mantido. Limpe a pasta e tente a importação novamente.",
  "error.reason.ARCHIVE_EXTRACTION_WAITING":
    "Uma extração anterior dos arquivos compactados do download falhou; a próxima tentativa ainda não está programada.",
  "error.reason.ARCHIVE_EXTRACTION_FAILED":
    "Falha ao extrair os arquivos compactados do download; a importação tentará novamente mais tarde.",
  "error.reason.ARCHIVE_EXTRACTION_TIMED_OUT":
    "A extração dos arquivos compactados do download demorou demais; a importação tentará novamente mais tarde.",
  "error.reason.ARCHIVE_EXTRACTION_BLOCKED":
    "A extração dos arquivos compactados do download falhou em todas as tentativas; tente a importação novamente.",
  "error.reason.ARCHIVE_EXTRACTION_HELD":
    "A extração dos arquivos compactados do download foi bloqueada antes; tente a importação novamente.",
  "error.reason.BLOCKLIST_IMPORT_NOT_AN_UPGRADE":
    "Baixado, mas o arquivo não era melhor do que o que já está na biblioteca. Bloqueado em todos os indexadores para não ser baixado de novo.",
  "error.reason.IMPORT_ARCHIVE_EXTRACTION_REQUIRES_RESOLVED_IMPORT_DESTINATION_BEFORE_STAGING_OUTPUT":
    "A extração do arquivo compactado exige um destino de importação resolvido antes de preparar a saída.",
  "error.reason.IMPORT_ARCHIVE_HOLDS_ARCHIVES_NESTED_MORE_LEVELS_DEEP":
    "O arquivo compactado contém arquivos compactados aninhados a mais de 2 níveis de profundidade.",
  "error.reason.IMPORT_ARCHIVE_HOLDS_MORE_NESTED_ARCHIVES":
    "O arquivo compactado contém mais de 16 arquivos compactados aninhados.",
  "error.reason.IMPORT_ARCHIVE_MATCHED_TITLE_BUT_EXTRACTED_WORKSPACE_COULD_NOT_MOVED_WITHOUT_COPYING":
    "O arquivo compactado correspondeu a um título, mas os arquivos extraídos não puderam ser movidos para o destino do título sem cópia.",
  "error.reason.IMPORT_ARCHIVE_OUTPUT_DIRECTORY_NOT_INSIDE_STAGING_WORKSPACE":
    "O diretório de saída do arquivo compactado não está dentro da área de preparação.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_DOES_NOT_SUPPORT_EXTRACTION":
    "O plugin de arquivos compactados não permite extrair este formato.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_MANIFEST_OUTPUT_NOT_REGULAR_FILE":
    "A saída do manifesto do plugin de arquivos compactados não é um arquivo comum.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_MANIFEST_SIZE_MISMATCH":
    "O manifesto do plugin de arquivos compactados indica outro tamanho para um arquivo extraído.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_CONTAINS_SYMLINK":
    "A saída do plugin de arquivos compactados contém um link simbólico.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_CONTAINS_TOO_MANY_DIRECTORIES":
    "A saída do plugin de arquivos compactados contém diretórios demais.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_CONTAINS_TOO_MANY_ENTRIES":
    "A saída do plugin de arquivos compactados contém entradas demais.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_CONTAINS_TOO_MANY_FILES":
    "A saída do plugin de arquivos compactados contém arquivos demais.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_EXCEEDS_BYTES":
    "A saída do plugin de arquivos compactados excede o limite de 2 TiB.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_NOT_REGULAR_FILE":
    "A saída do plugin de arquivos compactados não é um arquivo comum.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_TOO_LARGE":
    "A saída do plugin de arquivos compactados é grande demais.",
  "error.reason.IMPORT_ARCHIVE_REEXTRACTION_FAILED":
    "O arquivo compactado correspondeu a um título, mas não pôde ser extraído novamente no destino do título.",
  "error.reason.IMPORT_ARCHIVE_SOURCE_LIES_INSIDE_OWN_EXTRACTION_OUTPUT":
    "A origem do arquivo compactado está dentro da sua própria saída de extração.",
  "error.reason.IMPORT_ARCHIVE_SOURCE_METADATA_ESCAPES_SOURCE_DIRECTORY":
    "Os metadados da origem do arquivo compactado saem do diretório de origem.",
  "error.reason.IMPORT_ARCHIVE_SOURCE_METADATA_EXCEEDS_ENTRY_LIMIT":
    "Os metadados da origem do arquivo compactado excedem o limite de entradas.",
  "error.reason.IMPORT_ARCHIVE_SOURCE_METADATA_MUST_IDENTIFY_REGULAR_FILE":
    "Os metadados da origem do arquivo compactado devem identificar um arquivo comum.",
  "error.reason.IMPORT_ARCHIVE_SOURCE_NOT_REGULAR_DIRECTORY":
    "A origem do arquivo compactado não é um diretório comum.",
  "error.reason.IMPORT_ARCHIVE_SOURCE_SYMLINK_FORBIDDEN":
    "A origem do arquivo compactado não pode ser um link simbólico.",
  "error.reason.IMPORT_ARCHIVE_STAGING_OUTPUT_DIRECTORY_NOT_EMPTY":
    "O diretório de saída da preparação do arquivo compactado não está vazio.",
  "error.reason.IMPORT_ARR_SOURCE_WARMUP_RESULT_NOT_FOUND":
    "Os resultados da verificação de importação do Sonarr ou Radarr não estão mais disponíveis. Inicie a verificação novamente.",
  "error.reason.IMPORT_CHANGED_WHILE_RETRY_REQUESTED":
    "A importação mudou enquanto a nova tentativa era solicitada; atualize o histórico.",
  "error.reason.IMPORT_CLEANUP_ATTRIBUTION_MISSING":
    "A limpeza registrada não tem uma atribuição de roteamento válida.",
  "error.reason.IMPORT_CLEANUP_LOCATOR_REUSED_IDENTITY_AMBIGUOUS":
    "O localizador da limpeza foi reutilizado ou a identidade é ambígua.",
  "error.reason.IMPORT_CLEANUP_STATE_INVALID":
    "O estado da limpeza registrada é inválido.",
  "error.reason.IMPORT_CLEANUP_TARGET_IS_OUTPUT_ROOT":
    "A exclusão da raiz de saída do cliente de download foi recusada.",
  "error.reason.IMPORT_CLEANUP_TARGET_OVERLAPS_LIBRARY_ROOT":
    "A exclusão do conteúdo do cliente de download foi recusada porque ele se sobrepõe a uma raiz de biblioteca configurada.",
  "error.reason.IMPORT_CLIENT_DOES_NOT_REPORT_COMPLETED_DOWNLOAD":
    "O cliente não informa um download concluído; a nova tentativa de importação não pode reiniciar um download com falha ou ativo.",
  "error.reason.IMPORT_CLIENT_JOB_ID_NOW_BELONGS_DIFFERENT_DOWNLOAD":
    "O ID da tarefa no cliente agora pertence a outro download; use a importação manual para os arquivos retidos.",
  "error.reason.IMPORT_CLIENT_REPORTED_SUBTITLE_NOT_REGULAR_FILE":
    "A legenda informada pelo cliente não é um arquivo comum.",
  "error.reason.IMPORT_CLIENT_REPORTED_SUBTITLE_REPARSE_POINT":
    "A legenda informada pelo cliente é um ponto de nova análise (reparse point).",
  "error.reason.IMPORT_CLIENT_RETURNED_DIFFERENT_DOWNLOAD_IDENTITY":
    "O cliente retornou outra identidade de download; atualize e tente novamente.",
  "error.reason.IMPORT_COMPLETED_DOWNLOAD_NOT_OBSERVED_YET":
    "O download concluído ainda não foi observado; libere novamente quando for.",
  "error.reason.IMPORT_COMPLETED_SOURCE_NO_TRUSTWORTHY_DOWNLOAD_IDENTITY":
    "A origem concluída não tem uma identidade de download confiável; use a importação manual.",
  "error.reason.IMPORT_COPY_KEPT_SOURCE_GONE":
    "A cópia foi mantida no destino porque a origem não contém mais o arquivo.",
  "error.reason.IMPORT_DESTINATION_ALIAS_UNKNOWN":
    "Não foi possível saber se o destino existente é o próprio arquivo de origem. Nada foi removido. Se um caminho mantido for exibido, a origem está nele em vez de no próprio nome.",
  "error.reason.IMPORT_DESTINATION_IS_SOURCE":
    "O destino existente é o próprio arquivo de origem, então remover a origem removeria a única cópia. Nada foi removido.",
  "error.reason.IMPORT_DESTINATION_OCCUPIED":
    "Um arquivo que esta importação não colocou já está no destino. Nada foi substituído.",
  "error.reason.IMPORT_DISC_IMPORT_TARGETS_INVALID":
    "Os alvos de importação do disco devem corresponder exatamente aos seus mapeamentos explícitos de episódios.",
  "error.reason.IMPORT_DISC_SELECTION_CANNOT_INCLUDE_SEPARATE_EPISODE_SERIES_MOVIE_TARGET":
    "A seleção de disco não pode incluir um alvo separado de episódio ou de filme da série.",
  "error.reason.IMPORT_DISC_SELECTION_MAPPING_LIMIT_EXCEEDED_INVALID":
    "Seleção de disco inválida ou limite de mapeamentos excedido.",
  "error.reason.IMPORT_DISC_TITLES_REQUIRE_DISTINCT_EXPLICIT_SINGLE_EPISODE_MAPPINGS":
    "Os títulos do disco exigem mapeamentos explícitos e distintos para episódios únicos.",
  "error.reason.IMPORT_DISK_FULL":
    "Não há espaço em disco suficiente para importar o arquivo.",
  "error.reason.IMPORT_DOWNLOAD_ALREADY_BEING_IMPORTED":
    "Este download já está sendo importado.",
  "error.reason.IMPORT_DOWNLOAD_ALREADY_SETTLED":
    "O download já foi resolvido; atualize o histórico.",
  "error.reason.IMPORT_DOWNLOAD_AWAITING_IMPORT_RETRY_RECONCILIATION":
    "Este download aguarda a reconciliação da nova tentativa de importação.",
  "error.reason.IMPORT_DOWNLOAD_BUSY_IMPORT_CHANGED":
    "O download está ocupado ou a importação mudou; atualize e tente novamente.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_COMPLETED_DOWNLOAD_NOT_FOUND":
    "O download concluído do cliente de download não está disponível para a limpeza do conteúdo.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_CONFIGURATION_NO_LONGER_MATCHES_SOURCE":
    "A configuração do cliente de download não corresponde mais a esta origem; use a importação manual.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_NOT_FOUND":
    "O cliente de download não foi encontrado.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PATH_MAPPING_UNUSABLE_LOCAL_ROOT":
    "O mapeamento de caminho do cliente de download tem uma raiz local inutilizável.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_CLEANUP_CHECKPOINT_NOT_DIRECTORY":
    "O ponto de verificação da limpeza do conteúdo do cliente de download não é um diretório.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_CLEANUP_REQUIRES_CONFIGURED_CLIENT_ID":
    "A limpeza do conteúdo do cliente de download exige um ID de cliente configurado.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_PATH_INVALID":
    "O caminho do conteúdo do cliente de download deve ser absoluto.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_PATH_NOT_FILE_DIRECTORY_SYMLINK":
    "O caminho do conteúdo do cliente de download não é um arquivo, diretório nem link simbólico.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_PATH_OUTSIDE_OUTPUT_ROOT":
    "O caminho do conteúdo do cliente de download está fora da raiz de saída do cliente.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_PATH_TRAVERSES_SYMLINK":
    "O caminho do conteúdo do cliente de download passa por um link simbólico.",
  "error.reason.IMPORT_DOWNLOAD_FAILED":
    "O download falhou; tente o download novamente antes de importar.",
  "error.reason.IMPORT_DOWNLOAD_HOLDS_MORE_ARCHIVE_SETS":
    "O download contém mais de 256 conjuntos de arquivos compactados.",
  "error.reason.IMPORT_DOWNLOAD_NO_STABLE_IDENTITY_YET":
    "Este download ainda não tem uma identidade estável; suas origens continuam retidas.",
  "error.reason.IMPORT_DOWNLOAD_NO_TITLE_AUTHORIZE_RELEASE_AGAINST":
    "Uma importação deste download não tem título para autorizar a liberação.",
  "error.reason.IMPORT_DOWNLOAD_PAYLOAD_DIRECTORY_NO_LONGER_REAL_DIRECTORY":
    "O diretório do conteúdo do download não é mais um diretório real.",
  "error.reason.IMPORT_DOWNLOAD_PAYLOAD_DIRECTORY_TOO_MANY_ENTRIES_INVENTORY_SAFELY":
    "O diretório do conteúdo do download tem entradas demais para ser inventariado com segurança.",
  "error.reason.IMPORT_DOWNLOAD_PAYLOAD_INVENTORY_ENTRY_NOT_SAFE_RELATIVE_PATH":
    "Uma entrada do inventário do conteúdo do download não é um caminho relativo seguro.",
  "error.reason.IMPORT_DOWNLOAD_STATE_UNAVAILABLE":
    "Não foi possível determinar o estado atual do download no cliente; tente novamente quando o histórico estiver disponível.",
  "error.reason.IMPORT_DOWNLOAD_STILL_BEING_IMPORTED":
    "Este download ainda está sendo importado; libere as origens quando terminar.",
  "error.reason.IMPORT_DO_NOT_ACCESS_ANY_LIBRARIES":
    "Você não tem acesso a nenhuma biblioteca.",
  "error.reason.IMPORT_EPISODE_LOOKUP_FAILED":
    "Não foi possível carregar o episódio.",
  "error.reason.IMPORT_EPISODE_NOT_FOUND": "O episódio não foi encontrado.",
  "error.reason.IMPORT_EPISODIC_DISCS_REQUIRE_PLAYBACK_TITLE_MAPPINGS":
    "Discos episódicos exigem mapeamentos de títulos de reprodução; discos de filme não podem mapear episódios.",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_DEDUPKEY_DUPLICATED":
    "A configuração de importação externa lista a mesma entrada mais de uma vez.",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_INSTANCEID_DUPLICATED":
    "instanceId duplicado na configuração de importação externa.",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_CANNOT_EMPTY":
    "O rascunho de segredo da configuração de importação externa não pode estar vazio; limpe o rascunho em vez disso.",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_OUT_OF_RANGE":
    "Um segredo da configuração de importação externa é longo demais.",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_REQUIRED":
    "Um segredo da configuração de importação externa não pode estar vazio.",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_SUPPORTS_MOST":
    "A configuração de importação externa aceita no máximo 500 substituições de cada tipo.",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_SUPPORTS_MOST_INSTANCE_API_KEYS":
    "A configuração de importação externa aceita no máximo 25 chaves de API de instância.",
  "error.reason.IMPORT_EXTRACTED_ARCHIVE_WORKSPACE_UNAVAILABLE":
    "A área de trabalho do arquivo compactado extraído não está acessível.",
  "error.reason.IMPORT_FILE_NOT_FOUND":
    "O arquivo de origem não foi encontrado.",
  "error.reason.IMPORT_FILE_PAYLOAD_CHANGED_SINCE_IMPORT":
    "O conteúdo do arquivo mudou desde a importação; a origem e a entrada no cliente foram mantidas.",
  "error.reason.IMPORT_FILE_PAYLOAD_CLEANUP_REQUIRES_DURABLE_JOB_OWNERSHIP":
    "A limpeza do conteúdo do arquivo exige a titularidade persistente da tarefa.",
  "error.reason.IMPORT_FILE_PAYLOAD_OWNERSHIP_UNVERIFIED":
    "A titularidade do conteúdo do arquivo não foi verificada; a origem e a entrada no cliente foram mantidas.",
  "error.reason.IMPORT_GRAB_DOWNLOAD_CAME_COULD_NOT_RESOLVED":
    "Não foi possível resolver a captura que originou este download; libere novamente quando for possível.",
  "error.reason.IMPORT_IMPORTED_VIDEO_NO_FILENAME_STEM":
    "O vídeo importado não tem nome de arquivo base.",
  "error.reason.IMPORT_IMPORTED_VIDEO_NO_PARENT_DIRECTORY":
    "O vídeo importado não tem diretório pai.",
  "error.reason.IMPORT_INSUFFICIENT_DISK_ALLOWANCE_SCENE_SUBTITLES":
    "Cota de disco insuficiente para as legendas scene; a área de trabalho foi preservada.",
  "error.reason.IMPORT_IO_FAILED": "A operação no sistema de arquivos falhou.",
  "error.reason.IMPORT_LIBRARY_ACCESS_DENIED":
    "Você não tem acesso a esta biblioteca.",
  "error.reason.IMPORT_MANUAL_IMPORT_CANDIDATE_IDS_INVALID":
    "Os IDs dos candidatos da importação manual devem ser únicos.",
  "error.reason.IMPORT_MANUAL_IMPORT_CANDIDATE_ID_REQUIRED":
    "O ID do candidato da importação manual é obrigatório.",
  "error.reason.IMPORT_MANUAL_IMPORT_CANDIDATE_REQUIRED":
    "É necessário pelo menos um candidato para a importação manual.",
  "error.reason.IMPORT_MANUAL_IMPORT_EPISODE_TARGET_DOES_NOT_BELONG_TITLE":
    "Um episódio alvo da importação manual não pertence a este título.",
  "error.reason.IMPORT_MANUAL_IMPORT_EPISODE_TARGET_UNAVAILABLE":
    "O episódio alvo da importação manual não está disponível.",
  "error.reason.IMPORT_MANUAL_IMPORT_FILE_INVALID":
    "O arquivo da importação manual deve ter um nome de arquivo.",
  "error.reason.IMPORT_MANUAL_IMPORT_FILE_OUTSIDE_TRUSTED_SOURCE_ROOT":
    "O arquivo da importação manual está fora da raiz de origem confiável.",
  "error.reason.IMPORT_MANUAL_IMPORT_FILE_PATH_OUTSIDE_TRUSTED_SOURCE_ROOT":
    "O caminho do arquivo da importação manual está fora da raiz de origem confiável.",
  "error.reason.IMPORT_MANUAL_IMPORT_FILE_UNAVAILABLE":
    "O arquivo da importação manual não está acessível.",
  "error.reason.IMPORT_MANUAL_IMPORT_MAPPING_CANNOT_INCLUDE_BOTH_EPISODE_ID_SERIES_MOVIE_LINK_ID":
    "Um mapeamento de importação manual pode apontar para um episódio ou para um filme vinculado, não para ambos.",
  "error.reason.IMPORT_MANUAL_IMPORT_MAPPING_REQUIRES_EPISODE_ID_SERIES_MOVIE_LINK_ID":
    "Um mapeamento de importação manual deve apontar para um episódio ou para um filme vinculado.",
  "error.reason.IMPORT_MANUAL_IMPORT_PATH_UNAVAILABLE":
    "O caminho da importação manual não está acessível.",
  "error.reason.IMPORT_MANUAL_IMPORT_REQUEST_ACTOR_NO_LONGER_EXISTS":
    "O autor da solicitação de importação manual não existe mais.",
  "error.reason.IMPORT_MANUAL_IMPORT_REQUEST_MISSING_ACTOR":
    "A solicitação de importação manual não tem um autor.",
  "error.reason.IMPORT_MANUAL_IMPORT_SERIES_MOVIE_TARGET_DOES_NOT_BELONG_TITLE":
    "Um filme da série alvo da importação manual não pertence a este título.",
  "error.reason.IMPORT_MANUAL_IMPORT_SERIES_MOVIE_TARGET_UNAVAILABLE":
    "O filme da série alvo da importação manual não está disponível.",
  "error.reason.IMPORT_MANUAL_IMPORT_SOURCE_CONFLICTING_CANONICAL_DOWNLOAD_IDENTITY":
    "A origem da importação manual tem uma identidade canônica de download conflitante.",
  "error.reason.IMPORT_MANUAL_IMPORT_SOURCE_NOT_FILE":
    "A origem da importação manual não é um arquivo.",
  "error.reason.IMPORT_MANUAL_IMPORT_SOURCE_ROOT_NOT_FILE_DIRECTORY":
    "A raiz de origem da importação manual não é um arquivo nem um diretório.",
  "error.reason.IMPORT_MANUAL_IMPORT_SOURCE_ROOT_REQUIRED":
    "A raiz de origem da importação manual é obrigatória.",
  "error.reason.IMPORT_MANUAL_IMPORT_SOURCE_ROOT_UNAVAILABLE":
    "A raiz de origem da importação manual não está acessível.",
  "error.reason.IMPORT_MANUAL_IMPORT_TITLE_DOES_NOT_MATCH_SCRYER_SUBMISSION_GRABBED_DOWNLOAD":
    "O título da importação manual não corresponde ao envio do Scryer que capturou este download.",
  "error.reason.IMPORT_MANUAL_TITLE_OUTSIDE_DURABLE_SCRYER_SUBMISSION_TITLE":
    "O título escolhido manualmente não é o título para o qual este download foi enviado.",
  "error.reason.IMPORT_MAPPED_DISC_EPISODE_NO_LONGER_BELONGS_IMPORT_TITLE":
    "Um episódio de disco mapeado não pertence mais ao título da importação.",
  "error.reason.IMPORT_MEDIA_FILE_CHANGED_BEFORE_IMPORT_METADATA_PUBLISHED":
    "O arquivo de mídia mudou antes de os metadados da importação serem publicados.",
  "error.reason.IMPORT_MEDIA_FILE_NOT_FOUND":
    "O arquivo de mídia não foi encontrado.",
  "error.reason.IMPORT_MEDIA_ROOT_REQUIRED":
    "Não é possível atualizar este arquivo com segurança porque nenhuma raiz de mídia configurada pôde ser resolvida.",
  "error.reason.IMPORT_MULTIPLE_SCENE_SUBTITLES_MAP_SAME_DESTINATION":
    "Várias legendas scene apontam para o mesmo destino; as origens foram preservadas.",
  "error.reason.IMPORT_NEWER_IMPORT_ATTEMPT_OWNS_DOWNLOAD":
    "Uma tentativa de importação mais recente é dona deste download; atualize o histórico.",
  "error.reason.IMPORT_NOT_HOLDING_SOURCES":
    "Esta importação não está retendo suas origens.",
  "error.reason.IMPORT_NO_COMPLETED_IMPORT_ATTEMPT_UNAVAILABLE":
    "Não há tentativa de importação concluída disponível para repetir; use a importação manual.",
  "error.reason.IMPORT_NZBGET_CLEANUP_IDENTITY_CHANGED":
    "A identidade da limpeza do NZBGet mudou.",
  "error.reason.IMPORT_NZBGET_HISTORY_REMOVAL_WOULD_DELETE_RETAINED_UNVERIFIED_DATA":
    "Remover do histórico do NZBGet excluiria dados retidos ou não verificados.",
  "error.reason.IMPORT_NZBGET_NATIVE_DELETION_PARENT_UNAVAILABLE":
    "O diretório pai da exclusão nativa do NZBGet não está disponível.",
  "error.reason.IMPORT_NZBGET_NATIVE_DELETION_PATH_UNVERIFIED":
    "O caminho da exclusão nativa do NZBGet não foi verificado.",
  "error.reason.IMPORT_NZBGET_TERMINAL_CLEANUP_METADATA_NOT_FOUND":
    "Os dados de limpeza do NZBGet deste download não estão mais disponíveis.",
  "error.reason.IMPORT_PATH_OUTSIDE_LIBRARY_ROOT":
    "A atualização foi recusada porque o arquivo antigo está fora das raízes de mídia atuais; mantenha a raiz antiga configurada até que os arquivos existentes sejam movidos, substituídos ou excluídos.",
  "error.reason.IMPORT_PAYLOAD_DIRECTORY_OWNERSHIP_UNVERIFIED":
    "A titularidade do diretório do conteúdo não foi verificada; a exclusão do diretório compartilhado foi recusada.",
  "error.reason.IMPORT_PAYLOAD_OVERLAPS_RECYCLE_ROOT":
    "O conteúdo se sobrepõe a uma raiz de lixeira.",
  "error.reason.IMPORT_PAYLOAD_PATH_UNSAFE":
    "O caminho do conteúdo do cliente de download não pode ser a raiz de um sistema de arquivos nem conter referências ao diretório pai.",
  "error.reason.IMPORT_PERMISSION_DENIED":
    "O sistema de arquivos negou acesso à importação.",
  "error.reason.IMPORT_PROWLARR_WARMUP_RESULT_NOT_FOUND":
    "Os resultados da verificação de importação do Prowlarr não estão mais disponíveis. Inicie a verificação novamente.",
  "error.reason.IMPORT_RECORD_CONFLICTS_COMPLETED_SOURCE_IDENTITY":
    "O registro da importação conflita com a identidade da origem concluída; use a importação manual.",
  "error.reason.IMPORT_RECYCLE_BIN_CONFIG_REQUIRED":
    "A atualização foi recusada porque não foi possível resolver as configurações de lixeira para a raiz do arquivo antigo.",
  "error.reason.IMPORT_REGULAR_FILE_REQUIRED":
    "A substituição do arquivo antigo durante a atualização foi recusada porque ele não é um arquivo comum.",
  "error.reason.IMPORT_RELEASING_THESE_SOURCES_ALSO_RELEASES_IMPORT_TITLE_MAY_NOT_RESOLVE_IMPORTS":
    "Liberar estas origens também libera uma importação de um título para o qual você não pode resolver importações.",
  "error.reason.IMPORT_RESOURCE_NOT_FOUND": "A importação não foi encontrada.",
  "error.reason.IMPORT_RETRY_ALREADY_RUNNING_AWAITING_RECONCILIATION":
    "Esta nova tentativa de importação já está em andamento ou aguardando reconciliação.",
  "error.reason.IMPORT_RETRY_IMPORT_RECORD_NOT_FOUND":
    "O registro de importação a repetir não foi encontrado.",
  "error.reason.IMPORT_RETRY_LIMIT_REACHED":
    "As novas tentativas automáticas de importação pararam: as tentativas repetidas não avançaram. Tente a importação novamente depois de corrigir a causa.",
  "error.reason.IMPORT_SAVED_DISC_SELECTION_CHANGED_BEFORE_IMPORT_METADATA_PUBLISHED":
    "A seleção de disco salva mudou antes de os metadados da importação serem publicados.",
  "error.reason.IMPORT_SCENE_SUBTITLE_AGGREGATE_SIZE_LIMIT_EXCEEDED":
    "Limite de tamanho total das legendas scene excedido; a área de trabalho foi preservada.",
  "error.reason.IMPORT_SCENE_SUBTITLE_DELIVERY_CONTEXT_UNAVAILABLE":
    "O contexto de entrega das legendas scene não está disponível.",
  "error.reason.IMPORT_SCENE_SUBTITLE_DESTINATION_ALREADY_EXISTS_DIFFERENT_CONTENTS":
    "O destino da legenda scene já existe com conteúdo diferente; a origem foi preservada.",
  "error.reason.IMPORT_SCENE_SUBTITLE_DIRECTORY_ENTRY_LIMIT_EXCEEDED":
    "Limite de entradas no diretório de legendas scene excedido.",
  "error.reason.IMPORT_SCENE_SUBTITLE_DIRECTORY_NESTING_LIMIT_EXCEEDED":
    "Limite de aninhamento de diretórios de legendas scene excedido.",
  "error.reason.IMPORT_SCENE_SUBTITLE_FILE_COUNT_LIMIT_EXCEEDED":
    "Limite de quantidade de arquivos de legendas scene excedido; a área de trabalho foi preservada.",
  "error.reason.IMPORT_SCENE_SUBTITLE_HANDLE_LIES_OUTSIDE_OWNED_WORKSPACE_REPARSE_POINT":
    "O identificador da legenda scene está fora da área de trabalho própria ou é um ponto de nova análise.",
  "error.reason.IMPORT_SCENE_SUBTITLE_HANDLE_PATH_INVALID_UTF_16":
    "O caminho do identificador da legenda scene não é UTF-16 válido.",
  "error.reason.IMPORT_SCENE_SUBTITLE_LIES_OUTSIDE_OWNED_WORKSPACE":
    "A legenda scene está fora da área de trabalho própria.",
  "error.reason.IMPORT_SCENE_SUBTITLE_NOT_BOUNDED_REGULAR_FILE":
    "A legenda scene não é um arquivo comum de tamanho limitado.",
  "error.reason.IMPORT_SCENE_SUBTITLE_NOT_REGULAR_FILE":
    "A legenda scene não é um arquivo comum.",
  "error.reason.IMPORT_SCENE_SUBTITLE_PATH_COMPONENT_INVALID":
    "Componente de caminho da legenda scene inválido.",
  "error.reason.IMPORT_SCENE_SUBTITLE_PATH_CONTAINS_SYMLINK":
    "O caminho da legenda scene contém um link simbólico.",
  "error.reason.IMPORT_SCENE_SUBTITLE_PATH_INVALID":
    "Caminho da legenda scene inválido.",
  "error.reason.IMPORT_SCENE_SUBTITLE_PATH_NO_FILENAME":
    "O caminho da legenda scene não tem nome de arquivo.",
  "error.reason.IMPORT_SCENE_SUBTITLE_SIZE_LIMIT_EXCEEDED":
    "Limite de tamanho da legenda scene excedido.",
  "error.reason.IMPORT_SCENE_SUBTITLE_STAGING_REQUIRES_OWNED_ARCHIVE_WORKSPACE":
    "A preparação de legendas scene exige uma área de trabalho de arquivo compactado própria.",
  "error.reason.IMPORT_SCENE_SUBTITLE_STAGING_WORKSPACE_UNAVAILABLE":
    "A área de preparação de legendas scene não está disponível.",
  "error.reason.IMPORT_SCENE_SUBTITLE_WORKSPACE_IDENTITY_CHANGED":
    "A identidade da área de trabalho das legendas scene mudou.",
  "error.reason.IMPORT_SCHEDULED_SCRIPTS_REQUIRE_SCHEDULE":
    "Scripts agendados exigem um agendamento.",
  "error.reason.IMPORT_SCRIPT_NOT_FOUND": "O script não foi encontrado.",
  "error.reason.IMPORT_SCRIPT_S_TRIGGER_CANNOT_CHANGED_AFTER_CREATED":
    "O gatilho de um script não pode ser alterado depois de criado.",
  "error.reason.IMPORT_SOURCE_JOB_FAILED": "O download de origem falhou.",
  "error.reason.IMPORT_SOURCE_UNAVAILABLE":
    "A origem da importação manual não está disponível.",
  "error.reason.IMPORT_STATUS_ONLY_FAILED_SKIPPED_IMPORTS_RETRIED":
    "Somente importações com falha ou ignoradas podem ser repetidas.",
  "error.reason.IMPORT_SYMLINK_REFUSED":
    "A substituição do arquivo antigo durante a atualização foi recusada porque ele é um link simbólico.",
  "error.reason.IMPORT_UNAVAILABLE":
    "A importação não pode mais ser cancelada.",
  "error.reason.IMPORT_UNSAFE_ARCHIVE_ENTRY_PATH":
    "Caminho de entrada do arquivo compactado inseguro.",
  "error.reason.IMPORT_UPGRADE_PREPARATION_FAILED":
    "O arquivo existente foi mantido porque a preparação do substituto falhou.",
  "error.reason.IMPORT_UPGRADE_RECYCLE_BIN_PATH_UNSAFE":
    "A atualização foi recusada porque o caminho da lixeira é inseguro.",
  "error.reason.INTEGRATION_ACTION_PERMISSION_DENIED":
    "Você não tem permissão para realizar esta ação.",
  "error.reason.INTEGRATION_API_KEY_APPEARS_MASKED_PLACEHOLDER_ENTER_REAL_KEY":
    "A chave de API parece ser um valor mascarado — informe a chave real.",
  "error.reason.INTEGRATION_ASSIGN_INDEXER_TEST_HTTP_3_CONNECT_THROUGH_DESTINATION":
    "Atribua um indexador para testar o HTTP/3 CONNECT pelo destino dele.",
  "error.reason.INTEGRATION_BASE_URL_CREDENTIALS_FORBIDDEN":
    "A URL base não pode incluir credenciais embutidas.",
  "error.reason.INTEGRATION_BASE_URL_HOST_REQUIRED":
    "A URL base deve incluir um host.",
  "error.reason.INTEGRATION_BASE_URL_INVALID":
    "A URL base deve usar http ou https.",
  "error.reason.INTEGRATION_CHALLENGE_SOLVER_PROXIES_DO_NOT_ACCEPT_USERNAME_PASSWORD":
    "Proxies solucionadores de desafios não aceitam usuário nem senha.",
  "error.reason.INTEGRATION_CLIENT_ID_REQUIRED":
    "O ID do cliente é obrigatório.",
  "error.reason.INTEGRATION_CLIENT_NAME_REQUIRED":
    "O nome do cliente não pode estar vazio.",
  "error.reason.INTEGRATION_CLIENT_TYPE_REQUIRED":
    "O tipo de cliente é obrigatório.",
  "error.reason.INTEGRATION_DOWNLOAD_ALREADY_BEING_PROCESSED":
    "Este download já está sendo processado.",
  "error.reason.INTEGRATION_DOWNLOAD_ALREADY_RESOLVED":
    "O download já foi resolvido; não há nada para ignorar.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_CONFIG_INVALID":
    "A configuração do cliente de download é inválida.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_CONFIG_NOT_FOUND":
    "A configuração do cliente de download não foi encontrada.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_DOES_NOT_SUPPORT_ALL_PROTOCOL_FAMILIES_REQUIRED_INDEXER":
    "O cliente de download não é compatível com todas as famílias de protocolo que o indexador exige.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_DOES_NOT_SUPPORT_PASSWORD_RETRIES":
    "Este cliente de download não permite novas tentativas de senha.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_FIELD_REQUIRED":
    "Informe pelo menos um campo do cliente de download.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_ITEM_ID_REQUIRED":
    "O ID do item no cliente de download é obrigatório.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_NAME_REQUIRED":
    "O nome do cliente de download é obrigatório.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_TYPE_UNSUPPORTED":
    "Este tipo de cliente de download não é compatível.",
  "error.reason.INTEGRATION_DOWNLOAD_NOT_STATE_IMPORTED_HAND_RIGHT_NOW":
    "Este download não está em um estado que permita importá-lo manualmente agora.",
  "error.reason.INTEGRATION_DOWNLOAD_SUBMISSION_NOT_FOUND":
    "O envio do download não foi encontrado.",
  "error.reason.INTEGRATION_DOWNLOAD_UNAVAILABLE":
    "O download não está mais disponível para importação manual.",
  "error.reason.INTEGRATION_ENABLE_PROXY_BEFORE_TESTING_OUTBOUND_ROUTE":
    "Ative este proxy antes de testar a rota de saída.",
  "error.reason.INTEGRATION_FIELD_REQUIRED": "Um campo obrigatório está vazio.",
  "error.reason.INTEGRATION_HELD_SOURCES_COULD_NOT_SETTLED":
    "Não foi possível resolver as origens retidas.",
  "error.reason.INTEGRATION_HTTP_3_CONNECT_ENDPOINT_INVALID":
    "O endpoint HTTP/3 CONNECT deve ser https://host[:porta] sem caminho, query ou fragmento.",
  "error.reason.INTEGRATION_HTTP_3_CONNECT_REQUIRES_HTTPS_ENDPOINT":
    "O HTTP/3 CONNECT exige um endpoint https.",
  "error.reason.INTEGRATION_HTTP_PROXY_BASE_URL_INVALID":
    "A URL base do proxy HTTP deve usar http ou https.",
  "error.reason.INTEGRATION_INDEXER_CONFIG_ID_REQUIRED":
    "O ID da configuração do indexador é obrigatório.",
  "error.reason.INTEGRATION_INDEXER_CONFIG_INVALID":
    "A configuração do indexador é inválida.",
  "error.reason.INTEGRATION_INDEXER_CONFIG_JSON_INVALID":
    "As configurações do indexador devem ser um objeto JSON.",
  "error.reason.INTEGRATION_INDEXER_CONFIG_NOT_FOUND":
    "A configuração do indexador não foi encontrada.",
  "error.reason.INTEGRATION_INDEXER_CONNECTION_TEST_DID_NOT_RETURN_VALID_NEWZNAB_CAPS_DOCUMENT":
    "O teste de conexão do indexador não retornou um documento de recursos (caps) Newznab válido.",
  "error.reason.INTEGRATION_INDEXER_CONNECTION_TEST_FAILED":
    "Falha no teste de conexão do indexador.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_CONNECTION_TEST_FAILED":
    "Falha no teste de conexão do cliente de download.",
  "error.reason.INTEGRATION_INDEXER_CONNECTION_UNREACHABLE":
    "Não foi possível acessar o indexador.",
  "error.reason.INTEGRATION_INDEXER_CONNECTION_URL_REQUIRED":
    "A URL de conexão do indexador é obrigatória.",
  "error.reason.INTEGRATION_INDEXER_DOES_NOT_SUPPORT_TORRENTS_SO_SEEDING_PROFILE_CANNOT_ASSIGNED":
    "Este indexador não é compatível com torrents, então não é possível atribuir um perfil de semeadura a ele.",
  "error.reason.INTEGRATION_INDEXER_FIELD_REQUIRED":
    "Informe pelo menos um campo do indexador.",
  "error.reason.INTEGRATION_INDEXER_ID_REQUIRED":
    "O ID do indexador é obrigatório.",
  "error.reason.INTEGRATION_INDEXER_NAME_REQUIRED":
    "O nome do indexador não pode estar vazio.",
  "error.reason.INTEGRATION_INDEXER_PROVIDER_DECLARES_MULTIPLE_CONNECTION_URL_CONFIG_FIELDS":
    "O plugin do indexador declara mais de um campo de URL de conexão.",
  "error.reason.INTEGRATION_INDEXER_PROVIDER_DOES_NOT_DECLARE_SUPPORTED_PROTOCOL_FAMILY":
    "O provedor do indexador não declara uma família de protocolo compatível.",
  "error.reason.INTEGRATION_INDEXER_PROVIDER_TYPE_UNSUPPORTED":
    "Este tipo de provedor de indexador não é compatível.",
  "error.reason.INTEGRATION_INDEXER_PROVIDER_UNAVAILABLE":
    "O provedor do indexador não está disponível.",
  "error.reason.INTEGRATION_INDEXER_REQUEST_REJECTED":
    "O indexador recusou a solicitação.",
  "error.reason.INTEGRATION_INDEXER_SETTINGS_CHANGED_DURING_VALIDATION":
    "As configurações do indexador mudaram durante a validação; recarregue e teste novamente.",
  "error.reason.INTEGRATION_LIBRARY_ACCESS_DENIED":
    "Você não tem acesso a esta biblioteca.",
  "error.reason.INTEGRATION_MANAGED_CHILD_INDEXERS_CANNOT_SYNCED_DIRECTLY":
    "Indexadores filhos gerenciados não podem ser sincronizados diretamente.",
  "error.reason.INTEGRATION_MANAGED_CHILD_INDEXERS_CONTROLLED_THEIR_PARENT_SYNC":
    "Indexadores filhos gerenciados são controlados pela sincronização do pai.",
  "error.reason.INTEGRATION_MANAGED_CHILD_INDEXERS_CONTROLLED_THEIR_PARENT_SYNC_CANNOT_EDITED_DIRECTLY":
    "Indexadores filhos gerenciados são controlados pela sincronização do pai e não podem ser editados diretamente.",
  "error.reason.INTEGRATION_MANAGED_CHILD_INDEXER_REQUIRES_CHILD_KEY":
    "O indexador filho gerenciado exige uma chave filha.",
  "error.reason.INTEGRATION_MANAGED_CHILD_INDEXER_REQUIRES_PARENT":
    "O indexador filho gerenciado exige um pai.",
  "error.reason.INTEGRATION_MANAGED_CHILD_PLAN_CONTAINS_DUPLICATE_CHILD_KEY":
    "O plano de filhos gerenciados lista a mesma chave filha mais de uma vez.",
  "error.reason.INTEGRATION_MANAGED_CHILD_PLAN_ENTRIES_REQUIRE_CHILD_KEY":
    "Cada entrada de indexador filho gerenciado precisa de uma chave filha.",
  "error.reason.INTEGRATION_MANAGED_CHILD_REQUIRES_NAME":
    "Um filho gerenciado exige um nome.",
  "error.reason.INTEGRATION_MANAGED_CHILD_REQUIRES_PROVIDER_TYPE":
    "Um filho gerenciado exige um tipo de provedor.",
  "error.reason.INTEGRATION_MANAGED_CHILD_ROUTING_CONTAINS_DUPLICATE_SCOPE":
    "O roteamento de filhos gerenciados lista o mesmo escopo mais de uma vez.",
  "error.reason.INTEGRATION_MANAGED_CHILD_ROUTING_SCOPE_UNSUPPORTED":
    "Um escopo de roteamento de filho gerenciado não é compatível.",
  "error.reason.INTEGRATION_MANAGED_INDEXERS_CANNOT_USE_PROXY":
    "Indexadores gerenciados não podem usar proxy; o aplicativo gerenciador cuida da solução de desafios.",
  "error.reason.INTEGRATION_MANUAL_IMPORT_CANDIDATE_UNAVAILABLE":
    "O candidato da importação manual não está disponível.",
  "error.reason.INTEGRATION_MANUAL_IMPORT_FILES_UNAVAILABLE":
    "Os arquivos da importação manual não estão mais disponíveis.",
  "error.reason.INTEGRATION_MANUAL_IMPORT_SELECTION_CHANGED":
    "A seleção da importação manual mudou; abra a janela de importação novamente.",
  "error.reason.INTEGRATION_MANUAL_IMPORT_SELECTION_TITLE_UNAVAILABLE":
    "O título da seleção da importação manual não está disponível.",
  "error.reason.INTEGRATION_MANUAL_IMPORT_SELECTION_UNAVAILABLE":
    "A seleção da importação manual não está disponível; abra a janela de importação novamente.",
  "error.reason.INTEGRATION_MANUAL_IMPORT_TITLE_DOES_NOT_MATCH_SCRYER_SUBMISSION_GRABBED_DOWNLOAD":
    "O título da importação manual não corresponde ao envio do Scryer que capturou este download.",
  "error.reason.INTEGRATION_MAPPED_DOWNLOAD_CLIENT_NO_LONGER_EXISTS":
    "Um cliente de download mapeado não existe mais.",
  "error.reason.INTEGRATION_MAX_QUERIES_PER_MINUTE_OUT_OF_RANGE":
    "O máximo de consultas por minuto deve ser pelo menos 1, ou vazio para não ter limite.",
  "error.reason.INTEGRATION_MAX_QUERIES_PER_MINUTE_SET_EACH_MANAGED_INDEXER_NOT_INDEXER_SYNCS_THEM":
    "O máximo de consultas por minuto é definido em cada indexador gerenciado, não no indexador que os sincroniza.",
  "error.reason.INDEXER_MONTHLY_QUOTA_REQUEST_LIMIT_REACHED":
    "O limite mensal de solicitações configurado localmente para este indexador foi atingido.",
  "error.reason.INDEXER_MONTHLY_QUOTA_GRAB_LIMIT_REACHED":
    "O limite mensal de capturas configurado localmente para este indexador foi atingido.",
  "error.reason.INDEXER_MONTHLY_QUOTA_ACCOUNTING_UNAVAILABLE":
    "Não foi possível verificar de forma persistente o uso mensal do indexador; a solicitação foi recusada.",
  "error.reason.INDEXER_MONTHLY_QUOTA_CONFIGURATION_INVALID":
    "Os limites mensais de solicitações e de capturas devem ser números inteiros positivos, ou vazios para não ter limite.",
  "error.reason.INTEGRATION_MINIMUM_SEEDERS_FLOOR_CANNOT_NEGATIVE":
    "O mínimo de seeders não pode ser negativo.",
  "error.reason.INTEGRATION_NOT_DNS_SERVER_ADDRESS":
    "Uma entrada de DNS não é um endereço de servidor DNS; a linha `DNS` aceita endereços IP.",
  "error.reason.INTEGRATION_NO_INDEXER_MANAGEMENT_CLIENT_AVAILABLE_PROVIDER_TYPE":
    "Nenhum cliente de gerenciamento de indexadores está disponível para este tipo de provedor.",
  "error.reason.INTEGRATION_NO_INDEXER_PROVIDER_AVAILABLE_PROVIDER_TYPE":
    "Nenhum provedor de indexador está disponível para este tipo de provedor.",
  "error.reason.INTEGRATION_ONLY_SSH_TUNNELS_TAKE_PRIVATE_KEY_PASSPHRASE":
    "Somente túneis SSH aceitam uma frase secreta de chave privada.",
  "error.reason.INTEGRATION_ONLY_SSH_TUNNEL_PROXIES_PIN_HOST_KEY":
    "Somente proxies de túnel SSH fixam uma chave de host.",
  "error.reason.INTEGRATION_ONLY_TUNNELS_TAKE_PRIVATE_KEY":
    "Somente túneis aceitam uma chave privada.",
  "error.reason.INTEGRATION_PASSWORD_RETRY_REQUIRES_EXACT_DOWNLOAD_CLIENT":
    "A nova tentativa de senha exige um cliente de download exato.",
  "error.reason.INTEGRATION_PLUGIN_RETURNED_INVALID_CONFIG_FIELDS":
    "O plugin retornou campos de configuração inválidos.",
  "error.reason.INTEGRATION_PRIVATE_KEY_INVALID":
    "A chave privada deve ser um bloco PEM que começa com -----BEGIN e termina com -----.",
  "error.reason.INTEGRATION_PROVIDER_TYPE_DOES_NOT_SUPPORT_MANAGED_CHILD_SYNC":
    "Este tipo de provedor não é compatível com a sincronização de filhos gerenciados.",
  "error.reason.INTEGRATION_PROVIDER_TYPE_REQUIRED":
    "O tipo de provedor não pode estar vazio.",
  "error.reason.INTEGRATION_PROWLARR_INDEXERS_CANNOT_USE_CHALLENGE_SOLVERS":
    "Indexadores do Prowlarr não podem usar solucionadores de desafios; o Prowlarr cuida dos desafios.",
  "error.reason.INTEGRATION_PROWLARR_MANAGEMENT_PARENTS_CANNOT_ASSIGNED_SEEDING_PROFILE":
    "Pais de gerenciamento do Prowlarr não podem receber um perfil de semeadura.",
  "error.reason.INTEGRATION_PROWLARR_MANAGEMENT_PARENTS_CANNOT_MAPPED_DOWNLOAD_CLIENT":
    "Pais de gerenciamento do Prowlarr não podem ser mapeados para um cliente de download.",
  "error.reason.INTEGRATION_PROXIES_DO_NOT_USE_CHALLENGE_SOLVER_PROTOCOL":
    "Proxies deste tipo não usam um protocolo de solucionador de desafios.",
  "error.reason.INTEGRATION_PROXY_BASE_URL_HOST_REQUIRED":
    "A URL base do proxy deve incluir um host.",
  "error.reason.INTEGRATION_PROXY_BASE_URL_INVALID":
    "A URL base do proxy não é válida. Informe uma URL completa com um esquema compatível, um host e uma porta.",
  "error.reason.INTEGRATION_PROXY_BASE_URL_REQUIRED":
    "A URL base do proxy é obrigatória.",
  "error.reason.INTEGRATION_PROXY_CONFIGURATION_NOT_FOUND":
    "A configuração do proxy não foi encontrada.",
  "error.reason.INTEGRATION_PROXY_CONFIG_ASSIGNED_ENABLED_DOWNLOAD_CLIENT_S":
    "O proxy está atribuído a clientes de download ativados.",
  "error.reason.INTEGRATION_PROXY_CONFIG_ASSIGNED_ENABLED_INDEXER_S":
    "O proxy está atribuído a indexadores ativados.",
  "error.reason.INTEGRATION_PROXY_CONFIG_ASSIGNED_ONE_MORE_DOWNLOAD_CLIENTS":
    "A configuração do proxy está atribuída a um ou mais clientes de download.",
  "error.reason.INTEGRATION_PROXY_CONFIG_ASSIGNED_ONE_MORE_INDEXERS":
    "A configuração do proxy está atribuída a um ou mais indexadores.",
  "error.reason.INTEGRATION_PROXY_CONFIG_ID_REQUIRED":
    "O ID da configuração do proxy é obrigatório.",
  "error.reason.INTEGRATION_PROXY_CONFIG_NOT_FOUND":
    "A configuração do proxy não foi encontrada.",
  "error.reason.INTEGRATION_PROXY_CREDENTIALS_INVALID":
    "As credenciais do proxy são inválidas.",
  "error.reason.INTEGRATION_PROXY_DISABLED_DOWNLOAD_CLIENT":
    "O proxy está desativado para este cliente de download.",
  "error.reason.INTEGRATION_PROXY_DISABLED_INDEXER":
    "O proxy está desativado para este indexador.",
  "error.reason.INTEGRATION_PROXY_FIELD_REQUIRED":
    "Informe pelo menos um campo do proxy.",
  "error.reason.INTEGRATION_PROXY_NAME_REQUIRED":
    "O nome do proxy é obrigatório.",
  "error.reason.INTEGRATION_PROXY_PASSWORD_REQUIRES_USERNAME":
    "A senha do proxy exige um usuário.",
  "error.reason.INTEGRATION_PROXY_TIMEOUT_OUT_OF_RANGE":
    "O tempo limite do proxy deve ficar entre 1 e 120 segundos.",
  "error.reason.INTEGRATION_PROXY_URL_CREDENTIALS_FORBIDDEN":
    "A URL base do proxy não pode embutir credenciais; use os campos de usuário e senha.",
  "error.reason.INTEGRATION_REMOTE_DNS_APPLIES_ONLY_SOCKS_PROXIES":
    "O DNS remoto só se aplica a proxies SOCKS.",
  "error.reason.INTEGRATION_SEEDING_PROFILE_FIELD_REQUIRED":
    "Informe pelo menos um campo do perfil de semeadura.",
  "error.reason.INTEGRATION_SEEDING_PROFILE_ID_REQUIRED":
    "O ID do perfil de semeadura é obrigatório.",
  "error.reason.INTEGRATION_SEEDING_PROFILE_NOT_FOUND":
    "O perfil de semeadura não foi encontrado.",
  "error.reason.INTEGRATION_SEEDING_PROFILE_STILL_ASSIGNED":
    "O perfil de semeadura ainda está atribuído a um indexador ou cliente de download.",
  "error.reason.INTEGRATION_SOCKS4_PROXIES_DO_NOT_CARRY_CREDENTIALS":
    "Proxies SOCKS4 não transportam credenciais; use SOCKS5 para um proxy autenticado.",
  "error.reason.INTEGRATION_SOCKS4_PROXY_BASE_URL_INVALID":
    "A URL base do proxy SOCKS4 deve usar socks4 ou socks4a.",
  "error.reason.INTEGRATION_SOCKS5H_SOCKS4A_RESOLVE_NAMES_PROXY":
    "Os esquemas socks5h:// e socks4a:// resolvem os nomes no proxy. Use socks5:// ou socks4:// para resolvê-los localmente.",
  "error.reason.INTEGRATION_SOCKS5_PROXY_BASE_URL_INVALID":
    "A URL base do proxy SOCKS5 deve usar socks5 ou socks5h.",
  "error.reason.INTEGRATION_SSH_PRIVATE_KEY_INVALID":
    "Não foi possível ler a chave privada SSH.",
  "error.reason.INTEGRATION_SSH_TUNNELS_DO_NOT_ACCEPT_PASSWORDS":
    "Túneis SSH não aceitam senhas; use uma chave privada Ed25519 ou ML-DSA.",
  "error.reason.INTEGRATION_SSH_TUNNELS_REQUIRE_ED25519_PRIVATE_KEY":
    "Túneis SSH exigem uma chave privada Ed25519 ou ML-DSA.",
  "error.reason.INTEGRATION_SSH_TUNNELS_REQUIRE_USERNAME":
    "Túneis SSH exigem um usuário.",
  "error.reason.INTEGRATION_SSH_TUNNEL_BASE_URL_INVALID":
    "A URL base do túnel SSH deve usar ssh.",
  "error.reason.INTEGRATION_STORED_PROXY_PROTOCOL_DOES_NOT_MATCH_PROVIDER":
    "O protocolo do proxy salvo não corresponde ao provedor.",
  "error.reason.INTEGRATION_TEST_URL_INVALID":
    "A URL de teste deve usar HTTP ou HTTPS e não pode conter credenciais.",
  "error.reason.INTEGRATION_TRACKED_DOWNLOAD_BUSY_PROCESSING":
    "Este download acompanhado está ocupado em processamento.",
  "error.reason.INTEGRATION_TRACKED_DOWNLOAD_NOT_FOUND":
    "O download acompanhado não foi encontrado.",
  "error.reason.INTEGRATION_TRACKED_DOWNLOAD_NOT_IGNORABLE":
    "Somente um download cuja importação está bloqueada ou falhou pode ser ignorado.",
  "error.reason.INTEGRATION_TUNNEL_MTU_OUT_OF_RANGE":
    "O MTU do túnel está fora do intervalo permitido.",
  "error.reason.INTEGRATION_WIREGUARD_ADDRESS_INVALID":
    "O endereço da interface WireGuard é inválido.",
  "error.reason.INTEGRATION_WIREGUARD_ADDRESS_REQUIRED":
    "Túneis WireGuard exigem pelo menos um endereço de interface; copie a linha `Address` da configuração do WireGuard (por exemplo, `10.6.0.2/32`).",
  "error.reason.INTEGRATION_WIREGUARD_BASE_URL_INVALID":
    "A URL base do WireGuard deve usar wireguard.",
  "error.reason.INTEGRATION_WIREGUARD_FIELDS_WRONG_TUNNEL_KIND":
    "Somente túneis WireGuard aceitam chave pública do peer, chave pré-compartilhada, endereços do túnel, servidores DNS, MTU ou keepalive.",
  "error.reason.INTEGRATION_WIREGUARD_KEYS_INVALID":
    "As chaves do WireGuard são inválidas.",
  "error.reason.INTEGRATION_WIREGUARD_TUNNELS_AUTHENTICATE_KEYS_NOT_USERNAME_PASSWORD":
    "Túneis WireGuard se autenticam com chaves, não com usuário ou senha.",
  "error.reason.INTEGRATION_WIREGUARD_TUNNELS_NO_HOST_KEY_RESET":
    "Túneis WireGuard não têm chave de host para redefinir.",
  "error.reason.INTEGRATION_WIREGUARD_TUNNELS_REQUIRE_PEER_S_PUBLIC_KEY_PEER_SECTION":
    "Túneis WireGuard exigem a chave pública do peer da seção `[Peer]`.",
  "error.reason.INTEGRATION_WIREGUARD_TUNNELS_REQUIRE_PRIVATE_KEY":
    "Túneis WireGuard exigem uma chave privada; as chaves do WireGuard têm 32 bytes em base64, exatamente como o `wg genkey` as exibe (44 caracteres terminando em `=`).",
  "error.reason.JOB_RELEASE_GRAB_JOBS_INVALID":
    "Tarefas de captura de lançamentos devem ser iniciadas pela mutation de captura.",
  "error.reason.JOB_TASK_FAILED":
    "A tarefa em segundo plano solicitada falhou.",
  "error.reason.JOB_ACQUISITION_SEARCH_JOBS_INVALID":
    "Tarefas de busca de aquisição devem ser iniciadas pela mutation de busca de aquisição.",
  "error.reason.JOB_ACTION_PERMISSION_DENIED":
    "Você não tem permissão para realizar esta ação.",
  "error.reason.JOB_ALREADY_RUNNING": "Esta tarefa já está em execução.",
  "error.reason.JOB_APPLICATION_UPGRADE_JOBS_INVALID":
    "Tarefas de atualização do aplicativo devem ser iniciadas pela mutation de atualização do aplicativo.",
  "error.reason.JOB_ARTWORK_ENCODING_SHUTTING_DOWN":
    "A codificação de artes está sendo encerrada.",
  "error.reason.JOB_BACKGROUND_LIBRARY_REFRESH_TEMPORARILY_DISABLED":
    "A atualização da biblioteca em segundo plano está temporariamente desativada.",
  "error.reason.JOB_CUSTOM_JOB_RUN_DOES_NOT_NAME_SCRIPT":
    "A execução da tarefa personalizada não indica um script.",
  "error.reason.JOB_CUSTOM_JOB_RUN_NEEDS_ID_SCHEDULED_SCRIPT_RUN":
    "Uma execução de tarefa personalizada precisa do ID do script agendado a executar.",
  "error.reason.JOB_DISCOVERY_INCREMENTAL_REQUIRES_ACTIVE_GENERATION":
    "A descoberta incremental exige uma geração ativa.",
  "error.reason.JOB_DISCOVERY_INCREMENTAL_REQUIRES_PREVIOUS_FINGERPRINT":
    "A descoberta incremental exige uma impressão digital anterior.",
  "error.reason.JOB_EMPTYING_RECYCLE_BIN_ALREADY_RUNNING":
    "O esvaziamento da lixeira já está em andamento.",
  "error.reason.JOB_FULL_HASH_BACKFILL_SHUTTING_DOWN":
    "O preenchimento de hashes completos está sendo encerrado.",
  "error.reason.JOB_LIBRARY_ACCESS_DENIED":
    "Você não tem acesso a esta biblioteca.",
  "error.reason.JOB_LIBRARY_DELETION_JOBS_INVALID":
    "Tarefas de exclusão de biblioteca devem ser iniciadas excluindo a biblioteca.",
  "error.reason.JOB_LOCATION_OPERATIONS_INVALID":
    "Operações de local devem ser iniciadas pela mutation de operação de local.",
  "error.reason.JOB_IMPORT_JOBS_INVALID":
    "As importações começam quando um download termina ou uma importação manual entra na fila.",
  "error.reason.JOB_SERVICE_PASS_JOBS_INVALID":
    "Esta passada começa quando o serviço em segundo plano dela a executa.",
  "error.reason.JOB_OWN_FLOW_JOBS_INVALID":
    "Esta tarefa começa na própria tela, não na lista de tarefas.",
  "error.reason.JOB_MEDIA_FILE_DELETION_JOBS_INVALID":
    "Tarefas de exclusão de arquivos de mídia devem ser iniciadas pela mutation de exclusão de arquivo de mídia.",
  "error.reason.JOB_NO_LIBRARIES":
    "Esta tarefa não tem bibliotecas para processar.",
  "error.reason.JOB_ONLY_RUN_CONFIGURED_SCHEDULE":
    "Esta tarefa só pode ser executada no agendamento configurado.",
  "error.reason.JOB_PATH_OUTSIDE_LIBRARY_ROOT":
    "A restauração desta entrada da lixeira foi recusada porque o caminho original está fora das raízes da biblioteca.",
  "error.reason.JOB_RECYCLE_BIN_BATCHES_CANNOT_INCLUDE_SAME_ITEM_MORE_ONCE":
    "Lotes da lixeira não podem incluir o mesmo item mais de uma vez.",
  "error.reason.JOB_RECYCLE_BIN_BATCHES_LIMITED_ITEMS":
    "Lotes da lixeira são limitados a 250 itens.",
  "error.reason.JOB_RECYCLE_BIN_ITEM_REQUIRED":
    "Selecione pelo menos um item da lixeira.",
  "error.reason.JOB_RECYCLE_ENTRY_NOT_FOUND":
    "A entrada da lixeira não foi encontrada.",
  "error.reason.JOB_RECYCLE_OPERATION_ALREADY_RUNNING":
    "Já há uma operação em andamento para esta entrada da lixeira.",
  "error.reason.JOB_RECYCLE_PURGE_JOBS_INVALID":
    "Tarefas de limpeza da lixeira devem ser iniciadas pela mutation da lixeira.",
  "error.reason.JOB_RECYCLE_RESTORE_ALREADY_RUNNING":
    "Já há uma restauração em andamento para esta entrada da lixeira.",
  "error.reason.JOB_RECYCLE_RESTORE_ALREADY_RUNNING_ONE_SELECTED_DESTINATIONS":
    "Já há uma restauração da lixeira em andamento para um dos destinos selecionados.",
  "error.reason.JOB_RECYCLE_RESTORE_JOBS_INVALID":
    "Tarefas de restauração da lixeira devem ser iniciadas pela mutation de restauração da lixeira.",
  "error.reason.JOB_RECYCLE_RESTORE_PREVIEW_STALE":
    "A prévia da restauração da lixeira está desatualizada; revise novamente a escolha do conflito.",
  "error.reason.JOB_REGULAR_FILE_REQUIRED":
    "A substituição do destino da restauração foi recusada porque ele não é um arquivo comum.",
  "error.reason.JOB_REPLACE_RECYCLE_BIN_UNAVAILABLE":
    "A substituição do arquivo foi recusada porque a lixeira não está disponível.",
  "error.reason.JOB_RESTORE_DESTINATION_CHANGED_AFTER_CONFIRMATION":
    "O destino da restauração mudou após a confirmação; gere a prévia e tente este item novamente.",
  "error.reason.JOB_SCHEDULED_SCRIPT_ALREADY_RUNNING":
    "Este script agendado já está em execução.",
  "error.reason.JOB_SCHEDULED_SCRIPT_DISABLED":
    "Este script agendado está desativado.",
  "error.reason.JOB_SCHEDULED_SCRIPT_NO_LONGER_EXISTS":
    "Este script agendado não existe mais.",
  "error.reason.JOB_SCRIPT_NOT_FOUND": "O script não foi encontrado.",
  "error.reason.JOB_SCRIPT_NOT_SCHEDULED_SCRIPT":
    "Este script não é um script agendado.",
  "error.reason.JOB_SELECTED_RECYCLE_ENTRIES_CANNOT_SHARE_SAME_RESTORE_DESTINATION":
    "As entradas da lixeira selecionadas não podem compartilhar o mesmo destino de restauração.",
  "error.reason.JOB_SELECT_FILES_SEASONS_TITLES_REFRESH_SCORES":
    "Selecione arquivos, temporadas ou títulos para atualizar as pontuações.",
  "error.reason.JOB_SYMLINK_REFUSED":
    "A substituição do destino da restauração foi recusada porque ele é um link simbólico.",
  "error.reason.JOB_TITLE_DELETION_JOBS_INVALID":
    "Tarefas de exclusão de títulos devem ser iniciadas pela mutation de exclusão de título.",
  "error.reason.JOB_TITLE_RENAME_JOBS_INVALID":
    "Tarefas de renomeação de títulos devem ser iniciadas pela mutation de renomeação.",
  "error.reason.JOB_VIEW_RECYCLE_BIN_PERMISSION_DENIED":
    "Você não tem permissão para ver a lixeira.",
  "error.reason.LIBRARY_AUTOMATIC_TITLE_DISCOVERY_DEPTH_LIMIT_REACHED":
    "Limite de profundidade da descoberta automática de títulos atingido.",
  "error.reason.LIBRARY_BATCH_SIZE_OUT_OF_RANGE":
    "O tamanho do lote deve ser positivo.",
  "error.reason.LIBRARY_COLLECTION_DOES_NOT_BELONG_TITLE":
    "A coleção não pertence a este título.",
  "error.reason.LIBRARY_CONFIGURED_ROOT_FOLDER_INVALID":
    "Uma pasta raiz configurada é inválida.",
  "error.reason.LIBRARY_DEFAULT_LIBRARIES_CANNOT_DELETED":
    "Bibliotecas padrão não podem ser excluídas.",
  "error.reason.LIBRARY_DEFAULT_LIBRARY_NOT_FOUND":
    "Este tipo de mídia não tem biblioteca padrão.",
  "error.reason.LIBRARY_DEFAULT_MONITOR_TYPE_INVALID":
    "Escolha um monitoramento padrão compatível com esta biblioteca.",
  "error.reason.LIBRARY_DELETE_TARGET_NOT_FILE":
    "A exclusão de um diretório a partir da exclusão de um único arquivo foi recusada.",
  "error.reason.LIBRARY_DELETE_TARGET_OUTSIDE_ROOTS":
    "A exclusão deste caminho foi recusada porque ele está fora das pastas raiz configuradas.",
  "error.reason.LIBRARY_DELETE_TARGET_PARENT_REQUIRED":
    "A exclusão deste caminho foi recusada porque ele não tem diretório pai.",
  "error.reason.LIBRARY_DELETION_ALREADY_RUNNING":
    "Esta biblioteca já está sendo excluída.",
  "error.reason.LIBRARY_DESTINATION_FOLDER_CONTAINS_INDEPENDENT_UNRESOLVED_TITLE_BOUNDARY":
    "A pasta de destino contém o limite de um título independente ou não resolvido.",
  "error.reason.LIBRARY_DESTINATION_OCCUPIED":
    "A restauração deste arquivo da lixeira foi recusada porque o destino está ocupado.",
  "error.reason.LIBRARY_EPISODE_FOLDER_OPTIONAL_GROUP_INVALID":
    "Grupo opcional da pasta de episódios inválido.",
  "error.reason.LIBRARY_EPISODE_FOLDER_PATTERN_INVALID":
    "Padrão da pasta de episódios inválido.",
  "error.reason.LIBRARY_EPISODE_ID_REQUIRED":
    "É necessário pelo menos um ID de episódio.",
  "error.reason.LIBRARY_EPISODE_SELECTION_REQUIRED":
    "Selecione pelo menos um episódio.",
  "error.reason.LIBRARY_EXTERNAL_SUBTITLE_NOT_FOUND":
    "A legenda externa não foi encontrada.",
  "error.reason.LIBRARY_FAILED_ATTACH_PENDING_IMPORT_FILE_SELECTED_MOVIE":
    "Falha ao associar o arquivo de importação pendente ao filme selecionado.",
  "error.reason.LIBRARY_FAILED_BIND_PENDING_IMPORT_FILE_SELECTED_EPISODES":
    "Falha ao vincular o arquivo de importação pendente aos episódios selecionados.",
  "error.reason.LIBRARY_FOLDER_NOT_TITLE_BOUNDARY":
    "A pasta de destino já contém outras pastas de títulos; ela é uma pasta de organização, não uma pasta de título.",
  "error.reason.LIBRARY_FOLDER_OWNERSHIP_CONFLICT":
    "Conflitos de titularidade de pasta não podem ser vinculados nem adotados.",
  "error.reason.LIBRARY_LINKED_FOLDER_REQUIRES_EXPLICIT_OWNERSHIP_RESOLUTION_BEFORE_SCANNING":
    "A pasta vinculada exige uma resolução explícita de titularidade antes da verificação.",
  "error.reason.LIBRARY_LIFECYCLE_DELETION_FILE_CHANGED":
    "O arquivo da exclusão do ciclo de vida mudou; é necessária uma nova avaliação.",
  "error.reason.LIBRARY_LIFECYCLE_DELETION_FINGERPRINT_CHANGED":
    "A impressão digital da exclusão do ciclo de vida mudou.",
  "error.reason.LIBRARY_LIFECYCLE_DELETION_TARGETS_CHANGED":
    "Os alvos da exclusão do ciclo de vida mudaram; é necessária uma nova avaliação.",
  "error.reason.LIBRARY_MEDIA_FILE_NOT_FOUND":
    "O arquivo de mídia não foi encontrado.",
  "error.reason.LIBRARY_MEDIA_IDENTITY_CONFLICTS_PROPOSED_TITLE_FOLDER":
    "A identidade da mídia conflita com a pasta de título proposta.",
  "error.reason.LIBRARY_MEDIA_ROOT_REQUIRED":
    "A exclusão ou restauração deste arquivo foi recusada porque nenhuma raiz de mídia configurada está disponível.",
  "error.reason.LIBRARY_NAME_REQUIRED": "O nome da biblioteca é obrigatório.",
  "error.reason.LIBRARY_NO_ROOT_FOLDERS_UNAVAILABLE":
    "Nenhuma pasta raiz configurada está disponível para exclusão segura.",
  "error.reason.LIBRARY_NUMBERING_CHANGE_REQUIRES_RENAME":
    "Este título tem arquivos, então a numeração da biblioteca só muda junto com a renomeação que os move.",
  "error.reason.LIBRARY_NUMBERING_CHOICE_NOT_PENDING":
    "Esta importação pendente não está aguardando uma escolha de numeração da biblioteca.",
  "error.reason.LIBRARY_NUMBERING_SWITCH_PLAN_BLOCKED":
    "Alguns arquivos não podem ser movidos para a nova numeração, então ela não foi alterada.",
  "error.reason.LIBRARY_LAYOUT_NOT_WRITTEN":
    "Não foi possível salvar a disposição de episódios desta numeração, então a numeração e os arquivos ficaram como estavam.",
  "error.reason.LIBRARY_NUMBERING_RESTORE_FAILED":
    "A numeração foi alterada, mas não foi possível salvar a disposição de episódios nem restaurar a numeração anterior. Nenhum arquivo foi movido.",
  "error.reason.LIBRARY_ONE_MORE_SELECTED_EPISODES_DO_NOT_BELONG_TARGET_TITLE":
    "Um ou mais episódios selecionados não pertencem ao título de destino.",
  "error.reason.LIBRARY_ONLY_PROVIDER_BACKED_DOWNLOADED_SUBTITLES_BLOCKLISTED":
    "Somente legendas baixadas de um provedor podem ser incluídas na lista de bloqueio.",
  "error.reason.LIBRARY_OWNED_FOLDER_UNAVAILABLE":
    "A pasta própria não está disponível.",
  "error.reason.LIBRARY_PATH_CANNOT_ESCAPE_ROOT":
    "O caminho não pode sair da sua raiz.",
  "error.reason.LIBRARY_PATH_COMPONENT_INVALID":
    "O caminho ou o modelo de nomenclatura contém um componente de caminho inválido; use apenas componentes relativos e não vazios diferentes de . e ..",
  "error.reason.LIBRARY_PATH_INVALID": "O caminho deve ser absoluto.",
  "error.reason.LIBRARY_PATH_NOT_DIRECTORY":
    "O caminho da biblioteca não é um diretório.",
  "error.reason.LIBRARY_PATH_OUTSIDE_LIBRARY_ROOT":
    "A exclusão ou restauração deste caminho foi recusada porque ele está fora das raízes de mídia configuradas.",
  "error.reason.LIBRARY_PENDING_IMPORT_ALREADY_BEING_RESOLVED":
    "Esta importação pendente já está sendo resolvida.",
  "error.reason.LIBRARY_PENDING_IMPORT_DIRECTORY_CONTAINS_NO_FILES_ATTACH":
    "O diretório da importação pendente não contém arquivos para associar.",
  "error.reason.LIBRARY_PENDING_IMPORT_DOES_NOT_KNOWN_TITLE":
    "A importação pendente não tem um título conhecido.",
  "error.reason.LIBRARY_PENDING_IMPORT_FILE_UNAVAILABLE":
    "O arquivo da importação pendente não está disponível.",
  "error.reason.LIBRARY_PENDING_IMPORT_ID_REQUIRED":
    "O ID da importação pendente é obrigatório.",
  "error.reason.LIBRARY_PENDING_IMPORT_IGNORE_BATCH_TOO_LARGE":
    "Importações pendentes demais para ignorar de uma vez.",
  "error.reason.LIBRARY_PENDING_IMPORT_NOT_FOUND":
    "A importação pendente não foi encontrada.",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_FOLDER_NOT_FILE_SO_CANNOT_BOUND_EPISODES":
    "O caminho da importação pendente é uma pasta, não um arquivo, então não pode ser vinculado a episódios; o vínculo desatualizado com o título foi removido, então recarregue as importações pendentes e associe a pasta a um título novamente.",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_INVALID":
    "O caminho da importação pendente está ausente ou é inválido.",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_NOT_FILE":
    "O caminho da importação pendente não é um arquivo.",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_NOT_FILE_DIRECTORY":
    "O caminho da importação pendente não é um arquivo nem um diretório.",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_NO_PARENT_FOLDER":
    "O caminho da importação pendente não tem pasta pai.",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_UNAVAILABLE":
    "O caminho da importação pendente não está disponível.",
  "error.reason.LIBRARY_PENDING_IMPORT_REQUIRES_EXPLICIT_EPISODE_BINDING":
    "A importação pendente exige um vínculo explícito com episódios.",
  "error.reason.LIBRARY_RECORDED_MEDIA_PATH_NO_FOLDER":
    "O caminho de mídia registrado não tem pasta.",
  "error.reason.LIBRARY_RECORDED_MEDIA_PATH_OUTSIDE_TITLE_S_OWNED_FOLDER":
    "O caminho de mídia registrado está fora da pasta própria do título.",
  "error.reason.LIBRARY_RECORDED_SUBTITLE_PATH_OUTSIDE_TITLE_S_OWNED_FOLDER":
    "O caminho de legenda registrado está fora da pasta própria do título.",
  "error.reason.LIBRARY_RECYCLE_BIN_PATH_UNSAFE":
    "O envio deste arquivo para a lixeira foi recusado porque o caminho da lixeira é inseguro.",
  "error.reason.LIBRARY_RECYCLE_ENTRY_ID_NOT_VALID_OPAQUE_ID":
    "O ID da entrada da lixeira não é um ID opaco válido.",
  "error.reason.LIBRARY_REGULAR_FILE_REQUIRED":
    "A exclusão ou restauração deste arquivo foi recusada porque ele não é um arquivo comum.",
  "error.reason.LIBRARY_RENAMER_DISABLED":
    "A renomeação está desativada para este tipo de mídia.",
  "error.reason.LIBRARY_RENAME_ALREADY_RUNNING":
    "Já há uma renomeação em andamento para este título.",
  "error.reason.LIBRARY_RENAME_FOLDERS_OVERLAP":
    "As pastas de título selecionadas se sobrepõem.",
  "error.reason.LIBRARY_RENAME_PATH_OUTSIDE_ROOT":
    "O caminho de renomeação proposto fica fora da raiz da biblioteca.",
  "error.reason.LIBRARY_RENAME_STALE_PLAN":
    "Os arquivos mudaram depois da prévia da renomeação. Gere a prévia novamente.",
  "error.reason.LIBRARY_REQUESTED_FACET_DOES_NOT_MATCH_TITLE_FACET":
    "O tipo de mídia solicitado não corresponde ao tipo de mídia do título.",
  "error.reason.LIBRARY_RESOURCE_NOT_FOUND": "A biblioteca não foi encontrada.",
  "error.reason.LIBRARY_ROOTS_NOT_CONFIGURED":
    "Nenhuma raiz de biblioteca está configurada para este tipo de mídia.",
  "error.reason.LIBRARY_ROOT_ALREADY_ASSIGNED":
    "Esta raiz de biblioteca já é usada por outra biblioteca.",
  "error.reason.LIBRARY_ROOT_CANNOT_USED":
    "Esta raiz de biblioteca não pode ser usada.",
  "error.reason.LIBRARY_ROOT_DUPLICATED":
    "As raízes devem ser únicas dentro de uma biblioteca.",
  "error.reason.LIBRARY_ROOT_ID_DUPLICATED":
    "A mesma raiz está listada duas vezes. Mantenha uma entrada para cada raiz.",
  "error.reason.LIBRARY_ROOT_REMOVAL_MISMATCH":
    "As raízes confirmadas para remoção não correspondem mais ao que está sendo salvo. Recarregue a biblioteca e tente novamente.",
  "error.reason.LIBRARY_ROOT_REMOVAL_NOT_ACKNOWLEDGED":
    "Salvar removeria raízes que não foram confirmadas. Recarregue a biblioteca e revise as raízes antes de salvar.",
  "error.reason.LIBRARY_ROOT_ID_REQUIRED":
    "Essa pasta já é uma raiz desta biblioteca. Mantenha a raiz existente em vez de adicioná-la de novo.",
  "error.reason.LIBRARY_ROOT_REQUIRED":
    "As bibliotecas exigem pelo menos uma pasta raiz.",
  "error.reason.LIBRARY_ROOT_TITLES_BUSY":
    "Um título em uma raiz que está sendo removida está ocupado com uma movimentação ou exclusão. Tente novamente quando terminar.",
  "error.reason.LIBRARY_SCAN_ALREADY_RUNNING":
    "Uma verificação da biblioteca já está em andamento.",
  "error.reason.LIBRARY_SCAN_CANCEL_UNAVAILABLE":
    "A sessão de verificação da biblioteca não pode ser cancelada.",
  "error.reason.LIBRARY_SCAN_FOLDER_BOUNDARY_INVALID":
    "A pasta não é um limite de título válido para a verificação.",
  "error.reason.LIBRARY_SCAN_SESSION_NOT_FOUND":
    "A sessão de verificação da biblioteca não foi encontrada.",
  "error.reason.LIBRARY_SCAN_UNSUPPORTED":
    "A verificação da biblioteca não é compatível com este tipo de mídia.",
  "error.reason.LIBRARY_SCOPED_POLICY_DELETION_CANNOT_REMOVE_DIRECTORIES":
    "A exclusão por política com escopo não pode remover diretórios.",
  "error.reason.LIBRARY_SELECTED_FOLDER_ORGANIZING_FOLDER_MIXED_TITLE_LAYOUT":
    "A pasta selecionada é uma pasta de organização ou tem uma disposição mista de títulos; selecione a pasta do título que contém a mídia.",
  "error.reason.LIBRARY_SYMLINK_REFUSED":
    "A exclusão ou restauração deste arquivo foi recusada porque ele é um link simbólico.",
  "error.reason.LIBRARY_TEMPLATE_BRACES_UNBALANCED":
    "O modelo de nomenclatura contém uma chave sem par.",
  "error.reason.LIBRARY_TEMPLATE_IDENTITY_TOKEN_REQUIRED":
    "O modelo de nomenclatura deve incluir um token de identidade.",
  "error.reason.LIBRARY_TEMPLATE_OPTIONAL_GROUP_INVALID":
    "O grupo opcional do modelo é inválido.",
  "error.reason.LIBRARY_TEMPLATE_REQUIRED":
    "O modelo de renomeação é obrigatório.",
  "error.reason.LIBRARY_TEMPLATE_TOKEN_UNSUPPORTED":
    "O modelo de nomenclatura usa um token não compatível.",
  "error.reason.LIBRARY_TITLE_ALREADY_EXISTS_LIBRARY":
    "O título já existe nesta biblioteca.",
  "error.reason.LIBRARY_TITLE_DIRECTORY_NOT_DIRECTORY":
    "O diretório do título não é um diretório.",
  "error.reason.LIBRARY_TITLE_FOLDER_OVERLAPS_ANOTHER_TITLE":
    "A pasta do título se sobrepõe a outro título; a exclusão de mídia foi recusada.",
  "error.reason.LIBRARY_TITLE_IDENTITY_REQUIRED":
    "Uma identidade de título é obrigatória.",
  "error.reason.LIBRARY_TITLE_ID_RENAME_REQUEST_DUPLICATED":
    "ID de título duplicado na solicitação de renomeação.",
  "error.reason.LIBRARY_TITLE_LIBRARY_SCAN_ONLY_SUPPORTED_EPISODIC_TITLES":
    "A verificação da biblioteca por título só é compatível com títulos episódicos.",
  "error.reason.LIBRARY_TITLE_NO_OWNED_FOLDER":
    "O título não tem pasta própria.",
  "error.reason.LIBRARY_TITLE_NO_RECORDED_MEDIA":
    "O título não tem mídia registrada.",
  "error.reason.LIBRARY_TITLE_REQUIRED":
    "É necessário pelo menos um título para renomear.",
  "error.reason.LIBRARY_UNCLOSED_EPISODE_FOLDER_TOKEN":
    "Token de pasta de episódios não fechado.",
  "error.reason.LIST_ACCOUNT_DISABLED": "A conta está desativada.",
  "error.reason.LIST_ACCOUNT_LINK_NOT_FOUND":
    "O vínculo da conta da lista não foi encontrado.",
  "error.reason.LIST_ACCOUNT_NOT_FOUND": "A conta da lista não foi encontrada.",
  "error.reason.LIST_ADD_SEARCH_NEED_TITLE_MANAGEMENT_PERMISSION":
    "Adicionar e buscar exigem permissão de gerenciamento de títulos.",
  "error.reason.LIST_COULD_NOT_START_ACCOUNT_LINK":
    "Não foi possível iniciar a vinculação da conta.",
  "error.reason.LIST_DEPARTURE_CHANGES_NEED_TITLE_MANAGEMENT_PERMISSION":
    "Alterações de saída exigem permissão de gerenciamento de títulos.",
  "error.reason.LIST_EXCLUSION_NOT_FOUND":
    "A exclusão da lista não foi encontrada.",
  "error.reason.LIST_OWNER_DISABLED": "O dono da lista está desativado.",
  "error.reason.LIST_OWNER_NOT_FOUND": "O dono da lista não foi encontrado.",
  "error.reason.LIST_PERSONAL_LISTS_NOT_ALLOWED_MEMBER":
    "Listas pessoais não são permitidas para este membro.",
  "error.reason.LIST_PROVIDER_NOT_FOUND":
    "O provedor da lista não foi encontrado.",
  "error.reason.LIST_SUBSCRIPTION_CHANGED_NOT_FOUND":
    "A conta desta lista mudou durante a solicitação. Atualize a página e tente novamente.",
  "error.reason.LIST_SUBSCRIPTION_NOT_FOUND":
    "A assinatura da lista não foi encontrada.",
  "error.reason.LIST_TITLE_NOT_FOUND": "O título não foi encontrado.",
  "error.reason.LIST_USER_NOT_FOUND": "O usuário não foi encontrado.",
  "error.reason.LOCATION_CATALOG_CANNOT_MAP_FILE_OUTSIDE_RECORDED_FOLDER":
    "O catálogo não pode mapear um arquivo fora da pasta registrada do título. Corrija primeiro o mapeamento da pasta.",
  "error.reason.LOCATION_CATALOG_PATH_AMBIGUOUS":
    "O caminho do catálogo deste título é ambíguo. Corrija o mapeamento da pasta antes de movê-lo.",
  "error.reason.LOCATION_CONFIRMED_PLAN_NO_INSTRUCTIONS_TITLE":
    "O plano confirmado não tem instruções para este título.",
  "error.reason.LOCATION_COULD_NOT_COMPARE":
    "Não foi possível comparar os arquivos. Verifique se eles podem ser lidos e tente novamente; a origem foi preservada.",
  "error.reason.LOCATION_DESTINATION_CHANGED_DURING_COMPARISON":
    "O destino mudou durante a comparação. A origem foi preservada; tente novamente quando os arquivos não estiverem mais mudando.",
  "error.reason.LOCATION_DESTINATION_COPY_NO_LONGER_HOLDS_CONTENT_MOVE_PROVED_IDENTICAL_SOURCE":
    "A cópia no destino não contém mais o conteúdo que esta movimentação comprovou ser idêntico à origem. A origem foi preservada; tente novamente para comparar os arquivos de novo.",
  "error.reason.LOCATION_DESTINATION_NO_SPACE":
    "O destino não tem espaço livre suficiente para este arquivo. A origem foi preservada; libere espaço lá e tente novamente.",
  "error.reason.LOCATION_DESTINATION_OCCUPIED":
    "O caminho de preparação no destino está ocupado por um arquivo que esta movimentação não gravou. Os dois arquivos foram preservados; mova ou remova esse arquivo e tente novamente.",
  "error.reason.LOCATION_DESTINATION_PERMISSION_DENIED":
    "O Scryer não tem permissão para gravar este arquivo no destino. A origem foi preservada; verifique as permissões da pasta e tente novamente.",
  "error.reason.LOCATION_DESTINATION_REQUIRED":
    "Escolha uma biblioteca ou raiz de destino.",
  "error.reason.LOCATION_DESTINATION_TITLE_NOT_FOUND":
    "O título de destino não foi encontrado.",
  "error.reason.LOCATION_EXISTING_PATH_NOT_REGULAR_FILE":
    "Um caminho existente não é um arquivo comum. Resolva o caminho conflitante e tente novamente; a origem foi preservada.",
  "error.reason.LOCATION_FILE_CHANGED_BEFORE_SOURCE_CLEANUP":
    "Um arquivo mudou antes da limpeza da origem. A origem foi preservada; tente novamente para compará-lo de novo.",
  "error.reason.LOCATION_FILE_CHANGED_WHILE_BEING_COMPARED":
    "Um arquivo mudou enquanto era comparado. A origem foi preservada; tente novamente quando os arquivos não estiverem mais mudando.",
  "error.reason.LOCATION_FILE_CHANGED_WHILE_HASHING":
    "O arquivo mudou durante o cálculo do hash.",
  "error.reason.LOCATION_FOLDER_ALREADY_OWNED_TITLE":
    "A pasta já pertence a outro título; escolha trocar ou assumir.",
  "error.reason.LOCATION_FOLDER_NOT_INSIDE_ROOT_LIBRARY":
    "A pasta não está dentro de uma raiz desta biblioteca.",
  "error.reason.LOCATION_FOLDER_NOT_OWNED_ANOTHER_TITLE":
    "A pasta não pertence a outro título, então esta resolução não se aplica.",
  "error.reason.LOCATION_FOLDER_NOT_TITLE_BOUNDARY":
    "A pasta é uma raiz da biblioteca, não uma pasta de título.",
  "error.reason.LOCATION_FOLDER_PATH_REQUIRED":
    "O caminho da pasta é obrigatório.",
  "error.reason.LOCATION_FULL_HASH_BACKFILL_ALREADY_RUNNING":
    "O preenchimento de hashes completos já está em andamento.",
  "error.reason.LOCATION_FULL_HASH_BACKFILL_CANCELLED":
    "Preenchimento de hashes completos cancelado.",
  "error.reason.LOCATION_LIBRARY_NOT_FOUND": "A biblioteca não foi encontrada.",
  "error.reason.LOCATION_LIBRARY_ROOT_NOT_FOUND":
    "A raiz da biblioteca não foi encontrada.",
  "error.reason.LOCATION_MERGE_TITLE_INTO_BLOCKED":
    "A mesclagem destes títulos está bloqueada.",
  "error.reason.LOCATION_MERGE_UNAVAILABLE":
    "A mesclagem não tem um mapeamento de identidade válido.",
  "error.reason.LOCATION_MORE_ONE_CATALOG_RECORD_WOULD_POINT":
    "Mais de um registro do catálogo apontaria para o mesmo caminho. Resolva esse conflito do catálogo antes de confirmar a movimentação manual.",
  "error.reason.LOCATION_OPERATION_NOT_FOUND":
    "A operação de local não foi encontrada.",
  "error.reason.LOCATION_OPERATION_SOURCE_LIBRARIES_UNAVAILABLE":
    "As bibliotecas de origem da operação de local não estão disponíveis.",
  "error.reason.LOCATION_OPERATION_STILL_RUNNING":
    "Esta operação de local ainda está em andamento; cancele-a ou aguarde que ela pare primeiro.",
  "error.reason.LOCATION_OWNERSHIP_BUSY":
    "Uma operação de local controla estes itens no momento.",
  "error.reason.LOCATION_PATH_COMPONENT_INVALID":
    "A pasta não pode conter componentes . ou ..",
  "error.reason.LOCATION_PATH_NOT_FOUND": "O caminho não foi encontrado.",
  "error.reason.LOCATION_PATH_OUTSIDE_LIBRARY_ROOT":
    "A pasta selecionada resolve para fora da raiz da biblioteca.",
  "error.reason.LOCATION_RECORDED_FOLDER_LIBRARY_ROOT_NOT_FOLDER_SWAP":
    "A pasta registrada do título é uma raiz da biblioteca, não uma pasta para trocar; assuma a pasta em vez disso.",
  "error.reason.LOCATION_RECOVERY_ALREADY_RUNNING":
    "A recuperação já está em andamento.",
  "error.reason.LOCATION_RECOVERY_COMMIT_RECEIPT_REQUIRED":
    "A recuperação já foi confirmada; um recibo ausente não pode autorizar outra cópia.",
  "error.reason.LOCATION_RECOVERY_CONTENT_DISCOVERY_LIMIT_REACHED":
    "Limite de descoberta de conteúdo atingido.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_ANCESTOR_NOT_FOUND":
    "Nenhuma das pastas superiores do destino da recuperação existe.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_BOUNDARY_INVALID":
    "O destino da recuperação não é uma pasta de título válida.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_CHANGED":
    "O destino mudou durante a descoberta de conteúdo.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_CLAIM_FAILED":
    "Não foi possível reivindicar o destino; os arquivos originais e preparados foram preservados.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_CONTENT_MISMATCH":
    "O conteúdo do destino não corresponde; os dois arquivos foram preservados.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_HASH_AMBIGUOUS":
    "Vários arquivos de destino correspondem ao hash da origem ausente.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_HASH_NOT_FOUND":
    "Nenhum arquivo de destino corresponde ao hash do conteúdo completo da origem ausente.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_NAME_SIZE_AMBIGUOUS":
    "Mais de um arquivo de destino tem o nome e o tamanho da origem ausente.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_NAME_SIZE_NOT_FOUND":
    "Nenhum arquivo de destino tem o nome e o tamanho da origem ausente.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_INVENTORY_LIMIT_REACHED":
    "Limite de inventário do destino gerado excedido.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_NOT_FOUND":
    "O plano de recuperação não tem destino.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_OUTSIDE_LIBRARY":
    "O destino está fora da biblioteca do título.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_OWNERSHIP_CONFLICT":
    "Outro título é dono de uma pasta de destino sobreposta.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_PARENT_NOT_DIRECTORY":
    "O pai do destino da recuperação não é um diretório.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_PARENT_REQUIRED":
    "O destino não tem pai.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_PATH_INVALID":
    "Os destinos dos arquivos da recuperação colidem ou saem da pasta do título.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_RECORD_CONFLICT":
    "Um destino já está associado a outro registro de mídia.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_ROOT_UNPROVEN":
    "Nenhuma raiz de destino comprovada.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_UNPROVEN":
    "Nenhum destino comprovado.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_UNRELATED_CONTENT":
    "O destino gerado contém conteúdo não relacionado; a titularidade continua sem resolução.",
  "error.reason.LOCATION_RECOVERY_DOT_SEGMENT_PATH_FORBIDDEN":
    "A recuperação não segue caminhos com segmentos de ponto.",
  "error.reason.LOCATION_RECOVERY_FILE_IDENTITY_UNAVAILABLE":
    "A identidade no sistema de arquivos não está disponível.",
  "error.reason.LOCATION_RECOVERY_FILE_IDENTITY_UNSUPPORTED":
    "A identidade no sistema de arquivos não é compatível.",
  "error.reason.LOCATION_RECOVERY_FILE_NOT_IN_PLAN":
    "O arquivo da recuperação não está no plano persistido.",
  "error.reason.LOCATION_RECOVERY_FILE_OWNERSHIP_CONFLICT":
    "Outro título acompanha um arquivo de origem ou de destino.",
  "error.reason.LOCATION_RECOVERY_FOLDER_DISCOVERY_LIMIT_REACHED":
    "Limite de descoberta de pastas atingido; nenhum reparo automático.",
  "error.reason.LOCATION_RECOVERY_FOLDER_IDENTITY_AMBIGUOUS":
    "Várias pastas identificam este título.",
  "error.reason.LOCATION_RECOVERY_FOLDER_IDENTITY_CHANGED":
    "A identidade exata da pasta mudou; a titularidade continua sem resolução.",
  "error.reason.LOCATION_RECOVERY_FOLDER_OWNERSHIP_UNPROVEN":
    "Nenhuma mídia ou pasta com ID exato estabelece a titularidade.",
  "error.reason.LOCATION_RECOVERY_FOLDER_TITLE_IDENTITY_MISMATCH":
    "A identidade da pasta acompanhada contradiz o título.",
  "error.reason.LOCATION_RECOVERY_FULL_HASH_REQUIRED": "Hash completo ausente.",
  "error.reason.LOCATION_RECOVERY_GENERATED_DESTINATION_IDENTITY_MISMATCH":
    "O destino gerado não é a pasta registrada desta recuperação.",
  "error.reason.LOCATION_RECOVERY_GENERATED_DESTINATION_NOT_DIRECTORY":
    "O destino gerado não é um diretório.",
  "error.reason.LOCATION_RECOVERY_GENERATED_DESTINATION_UNCLAIMED":
    "O destino gerado já existe sem evidência de titularidade.",
  "error.reason.LOCATION_RECOVERY_IDENTITY_EVIDENCE_CONFLICT":
    "As evidências de identidade da pasta conflitam.",
  "error.reason.LOCATION_RECOVERY_IDENTITY_SIDECAR_INVALID":
    "O arquivo auxiliar de identidade não é compatível ou é grande demais.",
  "error.reason.LOCATION_RECOVERY_INDEPENDENT_COPY_REQUIRED":
    "A recuperação exige uma cópia independente no destino, não um hard link.",
  "error.reason.LOCATION_RECOVERY_MEDIA_NOT_LOOSE_AT_ANCESTOR":
    "A mídia não está solta no ancestral corrompido.",
  "error.reason.LOCATION_RECOVERY_MEDIA_PARENT_REQUIRED":
    "A mídia não tem pasta pai.",
  "error.reason.LOCATION_RECOVERY_NATIVE_ABSOLUTE_PATH_REQUIRED":
    "A recuperação exige um caminho absoluto nativo do sistema de arquivos.",
  "error.reason.LOCATION_RECOVERY_OWNERSHIP_CHANGED":
    "A titularidade do título mudou; os originais foram preservados.",
  "error.reason.LOCATION_RECOVERY_PATH_UNAVAILABLE":
    "O caminho da recuperação não está disponível.",
  "error.reason.LOCATION_RECOVERY_PLAN_NOT_FOUND":
    "O plano de recuperação não foi encontrado.",
  "error.reason.LOCATION_RECOVERY_PLAN_UNSUPPORTED":
    "Plano de recuperação não compatível.",
  "error.reason.LOCATION_RECOVERY_RECYCLE_STORAGE_OVERLAP":
    "O destino da recuperação se sobrepõe ao armazenamento da lixeira configurado.",
  "error.reason.LOCATION_RECOVERY_REGULAR_FILE_REQUIRED":
    "A recuperação exige um arquivo comum.",
  "error.reason.LOCATION_RECOVERY_REPARSE_POINT_FORBIDDEN":
    "A recuperação não segue pontos de nova análise.",
  "error.reason.LOCATION_RECOVERY_ROOTS_CHANGED":
    "As raízes da biblioteca mudaram; a recuperação precisa de um novo plano.",
  "error.reason.LOCATION_RECOVERY_ROOTS_REQUIRED":
    "A biblioteca do título não tem raízes configuradas.",
  "error.reason.LOCATION_RECOVERY_ROOT_CORRUPTION_REQUIRED":
    "A titularidade do título não é um caso de raiz corrompida.",
  "error.reason.LOCATION_RECOVERY_ROOT_NOT_FOUND":
    "A raiz da biblioteca desta recuperação não está mais configurada.",
  "error.reason.LOCATION_RECOVERY_SELECTED_ROOT_NOT_FOUND":
    "A raiz selecionada não foi encontrada.",
  "error.reason.LOCATION_RECOVERY_SELECTED_ROOT_OUTSIDE_ANCESTOR":
    "A raiz selecionada não está abaixo do ancestral corrompido.",
  "error.reason.LOCATION_RECOVERY_SOURCE_AND_DESTINATION_NOT_FOUND":
    "Tanto a origem quanto o destino estão ausentes.",
  "error.reason.LOCATION_RECOVERY_SOURCE_CHANGED":
    "A origem mudou durante a verificação.",
  "error.reason.LOCATION_RECOVERY_SOURCE_CONTENT_PROOF_REQUIRED":
    "A origem ausente não tem prova do conteúdo completo.",
  "error.reason.LOCATION_RECOVERY_SOURCE_FILENAME_REQUIRED":
    "O nome do arquivo de origem não está disponível.",
  "error.reason.LOCATION_RECOVERY_SOURCE_FULL_HASH_REQUIRED":
    "A origem ausente não tem um hash completo atestado.",
  "error.reason.LOCATION_RECOVERY_SOURCE_LOCATION_UNPROVEN":
    "A origem acompanhada não está na pasta comprovada nem solta no ancestral corrompido.",
  "error.reason.LOCATION_RECOVERY_SOURCE_PARENT_UNAVAILABLE":
    "O pai da origem não está disponível.",
  "error.reason.LOCATION_RECOVERY_SYMLINK_FORBIDDEN":
    "A recuperação não segue links simbólicos.",
  "error.reason.LOCATION_RECOVERY_TITLE_CHANGED":
    "O título mudou durante a recuperação; os mapeamentos originais foram preservados.",
  "error.reason.LOCATION_RECOVERY_TITLE_NOT_FOUND":
    "O título não foi encontrado.",
  "error.reason.LOCATION_RECOVERY_TRACKED_MEDIA_CHANGED":
    "A mídia acompanhada mudou; os originais foram preservados.",
  "error.reason.LOCATION_RELATED_MEDIA_FILE_COULD_NOT_TRANSFERRED":
    "Não foi possível transferir o arquivo de mídia relacionado. Os arquivos que o acompanham foram preservados.",
  "error.reason.LOCATION_RELATED_MEDIA_TRANSFER_INTERRUPTED":
    "A transferência da mídia relacionada foi interrompida. A origem foi preservada.",
  "error.reason.LOCATION_ROOT_MOVE_SPANS_ONE_LIBRARY":
    "Uma movimentação de raiz abrange uma biblioteca; escolha uma biblioteca de destino para uma seleção que abranja várias.",
  "error.reason.LOCATION_ROOT_NEW_PATH_REQUIRED":
    "Escolha um novo caminho para esta raiz.",
  "error.reason.LOCATION_ROOT_NOT_FOUND":
    "Esta pasta raiz não é uma raiz configurada da biblioteca.",
  "error.reason.LOCATION_SELECTED_FOLDER_OVERLAPS_ANOTHER_TITLE_S_FOLDER":
    "A pasta selecionada se sobrepõe à pasta de outro título; nenhuma titularidade foi alterada.",
  "error.reason.LOCATION_SELECTION_NOTHING_MOVE":
    "Esta seleção não tem nada para mover.",
  "error.reason.LOCATION_SET_ASIDE_SOURCE_NOT_PUT_BACK":
    "Uma limpeza separou a origem para distingui-la da cópia, e não foi possível devolvê-la ao próprio nome. Ela foi mantida onde foi separada, e nada foi removido.",
  "error.setAsideSourceKeptNamed":
    "Uma limpeza separou a origem para distingui-la da cópia, e não foi possível devolvê-la ao próprio nome. Ela foi mantida em {{leftBehindPath}}, e nada foi removido.",
  "error.reason.LOCATION_SOURCE_CHANGED_BEFORE_CLEANUP":
    "A origem mudou antes da limpeza; ela foi preservada.",
  "error.reason.LOCATION_SOURCE_CHANGED_DURING_FILE_PLACEMENT":
    "A origem mudou durante a colocação do arquivo.",
  "error.reason.LOCATION_SOURCE_CHANGED_DURING_TRANSFER":
    "A origem mudou durante a transferência. Ela foi preservada; tente novamente quando o arquivo não estiver mais mudando.",
  "error.reason.LOCATION_SOURCE_DESTINATION_CHANGED_BEFORE_CLEANUP":
    "A origem ou o destino mudou antes da limpeza.",
  "error.reason.LOCATION_SOURCE_DESTINATION_SAME_PATH":
    "A origem e o destino são o mesmo caminho.",
  "error.reason.LOCATION_STALE_PLAN": "O plano mudou. Gere a prévia novamente.",
  "error.reason.LOCATION_TITLE_OWNS_NO_FOLDER_SWAP":
    "Este título não tem pasta para trocar; assuma a pasta em vez disso.",
  "error.reason.LOCATION_TITLE_SELECTION_REQUIRED":
    "Selecione pelo menos um título para mover.",
  "error.reason.LOCATION_TRANSFERRED_FILE_NEEDS_VERIFIED_AGAIN_BEFORE_CATALOG_ENTRY_UPDATED":
    "O arquivo transferido precisa ser verificado novamente antes que sua entrada no catálogo possa ser atualizada.",
  "error.reason.LOCATION_TRANSFERRED_FILE_NOT_FINISHED_VERIFICATION":
    "O arquivo transferido não terminou a verificação. Sua entrada no catálogo não foi alterada.",
  "error.reason.LOCATION_UNPROVEN_LINK_NOT_REMOVED":
    "Não foi possível provar que um link criado no destino é a origem nem removê-lo, então ele continua lá. A origem foi preservada; verifique esse caminho antes de tentar novamente.",
  "error.reason.LOCATION_VERIFICATION_FAILED":
    "A verificação do arquivo transferido falhou.",
  "error.reason.LOCATION_VERIFICATION_MISMATCH":
    "O destino não passou na verificação.",
  "error.reason.LIFECYCLE_RULE_DELETE_HAS_ACTION_HISTORY":
    "Esta regra já executou ações na sua biblioteca, e excluí-la apagaria o registro do que ela fez. Defina-a como Desativada: a regra para imediatamente e o histórico é mantido.",
  "error.reason.LIFECYCLE_FILE_COVERAGE_AMBIGUOUS":
    "Cobertura de arquivos do ciclo de vida ambígua.",
  "error.reason.LIFECYCLE_ARM_COUNT_MISMATCH":
    "A contagem de candidatos mudou. Revise a contagem atual antes de armar.",
  "error.reason.LIFECYCLE_CHILD_DELETION_SUBJECT_REQUIRED":
    "A exclusão de filho exige um episódio ou uma temporada.",
  "error.reason.LIFECYCLE_RULE_DELETE_HAS_ACTIVE_CANDIDATES":
    "Esta regra está acompanhando títulos no momento, e excluí-la os descartaria sem deixar rastro. Defina-a como Desativada ou limpe os candidatos primeiro.",
  "error.reason.LIFECYCLE_DELETE_FILES_UNMONITOR_STEP_MISMATCH":
    "DeleteFiles tem um pré-requisito Unmonitor incompatível.",
  "error.reason.LIFECYCLE_DELETE_FILES_UNMONITOR_STEP_MISSING":
    "DeleteFiles exige uma etapa Unmonitor anterior.",
  "error.reason.LIFECYCLE_EXCLUSION_NOT_FOUND":
    "A exclusão do ciclo de vida não foi encontrada.",
  "error.reason.LIFECYCLE_FIELD_REQUIRED": "Um campo obrigatório está vazio.",
  "error.reason.LIFECYCLE_FILE_OWNERSHIP_CHANGED":
    "A titularidade dos arquivos do ciclo de vida mudou.",
  "error.reason.LIFECYCLE_FILE_TARGETS_CHANGED":
    "Os arquivos alvo do ciclo de vida mudaram; é necessária outra avaliação.",
  "error.reason.LIFECYCLE_GRACE_PERIOD_INVALID":
    "O período de carência deve ser de zero ou mais dias.",
  "error.reason.LIFECYCLE_GRACE_PERIOD_OUT_OF_RANGE":
    "O período de carência deve ser de no máximo 3650 dias (dez anos).",
  "error.reason.LIFECYCLE_MOVIE_HAS_NO_EPISODES":
    "Títulos de filme não têm inventário de episódios.",
  "error.reason.LIFECYCLE_PERSON_TARGETING_PERMISSION_REQUIRED":
    "Esta regra lê dados sobre pessoas específicas, então salvá-la exige permissão para gerenciar permissões. Peça a um administrador que a salve ou reescreva a regra sem esses dados.",
  "error.reason.LIFECYCLE_PREVIEW_TITLE_LIMIT_EXCEEDED":
    "A prévia aceita no máximo 50 títulos.",
  "error.reason.LIFECYCLE_PREVIEW_SUBJECT_COUNT_OUT_OF_RANGE":
    "A prévia exige entre um e cinquenta assuntos.",
  "error.reason.LIFECYCLE_PREVIEW_SUBJECT_OUTSIDE_LIBRARIES":
    "O assunto da prévia está ausente, fora das bibliotecas da regra ou não pertence aos títulos e ao escopo selecionados.",
  "error.reason.LIFECYCLE_RULE_CHANGED_WHILE_CONFIRMING":
    "A regra mudou durante a confirmação; revise-a novamente antes de armar a exclusão.",
  "error.reason.LIFECYCLE_ARM_CONFIRMATION_STALE":
    "A configuração da regra precisa ser revisada novamente antes de armar a exclusão; abra a confirmação de novo.",
  "error.reason.LIFECYCLE_RULE_EVALUATION_FAILED":
    "A avaliação da regra falhou.",
  "error.reason.LIFECYCLE_RULE_COMPILE_FAILED":
    "A compilação da regra de ciclo de vida falhou.",
  "error.reason.LIFECYCLE_RULE_SET_NOT_FOUND":
    "O conjunto de regras de ciclo de vida não foi encontrado.",
  "error.reason.LIFECYCLE_SYSTEM_RULE_READ_ONLY":
    "Esta regra vem com o Scryer e não pode ser editada. Ela pode ser visualizada, e o estado dela pode ser alterado.",
  "error.reason.LIFECYCLE_SYSTEM_RULE_DELETE_REFUSED":
    "Esta regra vem com o Scryer e não pode ser excluída. Defina-a como Desativada.",
  "error.reason.LIFECYCLE_SYSTEM_RULE_RENAME_REFUSED":
    "Esta regra vem com o Scryer e não pode ser renomeada.",
  "error.reason.LIFECYCLE_RULE_SOURCE_INVALID":
    "O código-fonte da regra de ciclo de vida é inválido.",
  "error.reason.LIFECYCLE_RULE_HAS_NO_EFFECT":
    "A ação desta regra nunca altera nada, então ela só pode ser executada como simulação.",
  "error.reason.LIFECYCLE_RULE_VALIDATION_FAILED":
    "A validação da regra falhou.",
  "error.reason.LIFECYCLE_SEQUENCE_STEP_PARAMETERS_INVALID":
    "Os parâmetros da etapa da sequência do ciclo de vida são inválidos.",
  "error.reason.LIFECYCLE_SUBJECT_ID_REQUIRED":
    "O ID do assunto do ciclo de vida é obrigatório.",
  "error.reason.LIFECYCLE_SUBJECT_KIND_INVALID":
    "Tipo de assunto do ciclo de vida inválido.",
  "error.reason.LIFECYCLE_SUBJECT_NOT_FOUND":
    "O assunto do ciclo de vida não foi encontrado ou não pertence mais a este título.",
  "error.reason.LIFECYCLE_CANDIDATE_TITLE_MISMATCH":
    "A identidade do candidato a deixar de ser monitorado pelo ciclo de vida não corresponde ao título.",
  "error.reason.MEDIA_ANALYSIS_INVALID":
    "O resultado da análise de mídia é inválido.",
  "error.reason.MEDIA_ARTWORK_WORKER_COUNT_INVALID":
    "A quantidade de workers de arte deve ser dois ou quatro.",
  "error.reason.MEDIA_CACHED_AVIF_INVALID":
    "O codificador de JPEG em cache retornou um AVIF inválido.",
  "error.reason.MEDIA_CACHED_IMAGE_NOT_JPEG":
    "A imagem em cache não é um JPEG.",
  "error.reason.MEDIA_CACHED_JPEG_DECODE_FAILED":
    "Falha ao decodificar o JPEG em cache.",
  "error.reason.MEDIA_CACHED_JPEG_DIMENSIONS_INVALID":
    "Tamanho do JPEG em cache ou largura de destino inválidos.",
  "error.reason.MEDIA_CACHED_JPEG_KIND_UNSUPPORTED":
    "Tipo de JPEG em cache não compatível.",
  "error.reason.MEDIA_CACHED_JPEG_TOO_LARGE":
    "O JPEG em cache excede o limite de tamanho da origem.",
  "error.reason.MEDIA_CLAIM_EXTENSION_NOT_FUTURE":
    "A extensão da reivindicação deve estar no futuro.",
  "error.reason.MEDIA_CLAIM_EXTENSION_NOT_LONGER":
    "A extensão da reivindicação deve prolongar uma concessão finita ativa.",
  "error.reason.MEDIA_COLLECTION_NOT_FOUND":
    "Não foi possível encontrar a coleção.",
  "error.reason.MEDIA_COLLECTION_UPDATE_EMPTY":
    "Informe pelo menos um campo da coleção.",
  "error.reason.MEDIA_DESTINATION_LIBRARY_NOT_FOUND":
    "Não foi possível encontrar a biblioteca de destino.",
  "error.reason.MEDIA_DISC_ANALYSIS_REQUIRES_REVIEW_BEFORE_EPISODES_MADE_AVAILABLE":
    "A análise do disco precisa ser revisada antes que os episódios fiquem disponíveis.",
  "error.reason.MEDIA_DISC_EPISODE_MAPPINGS_REQUIRE_ISO_IMAGE":
    "Mapeamentos de episódios de disco exigem uma imagem ISO.",
  "error.reason.MEDIA_DISC_EPISODE_MAPPING_DUPLICATE":
    "Mapeamento de episódio de disco duplicado.",
  "error.reason.MEDIA_DISC_EPISODE_MAPPING_INVALID":
    "Mapeamento de episódio de disco inválido ou incompleto.",
  "error.reason.MEDIA_DISC_EPISODE_MAPPING_LIMIT_EXCEEDED":
    "Limite de mapeamentos de episódios de disco excedido.",
  "error.reason.MEDIA_DISC_EPISODE_TITLE_MISMATCH":
    "O episódio de disco pertence a outro título ou não existe mais.",
  "error.reason.MEDIA_DISC_SELECTION_REQUIRES_ISO_IMAGE":
    "A seleção de disco exige uma imagem ISO.",
  "error.reason.MEDIA_DISC_TITLE_RUNTIME_SECONDS_IMPLAUSIBLE_EPISODE":
    "A duração de um título do disco não é plausível para o episódio ao qual ele está mapeado.",
  "error.reason.MEDIA_EACH_EPISODE_DISTINCT_PLAYBACK_TITLE_OCCUR_ONLY_ONE_MAPPING":
    "Cada episódio e cada título de reprodução distinto só podem aparecer em um mapeamento.",
  "error.reason.MEDIA_EPISODE_MAPPINGS_REQUIRE_SERIES_TITLE":
    "Mapeamentos de episódios exigem um título de série.",
  "error.reason.MEDIA_EPISODE_NOT_FOUND":
    "Não foi possível encontrar o episódio.",
  "error.reason.MEDIA_EPISODE_UPDATE_EMPTY":
    "Informe pelo menos um campo do episódio.",
  "error.reason.MEDIA_EXTERNAL_ID_AMBIGUOUS":
    "Os IDs externos já correspondem a vários títulos.",
  "error.reason.MEDIA_FACET_LIBRARY_NOT_FOUND":
    "Não foi possível encontrar a biblioteca deste tipo de mídia.",
  "error.reason.MEDIA_FILE_NOT_FOUND": "O arquivo de mídia não foi encontrado.",
  "error.reason.MEDIA_FILE_OWNERSHIP_CHANGED":
    "A titularidade do arquivo de mídia mudou.",
  "error.reason.MEDIA_IMAGE_DECODE_FAILED": "Falha ao decodificar a imagem.",
  "error.reason.MEDIA_IMAGE_DIMENSIONS_EMPTY":
    "As dimensões da imagem devem ser diferentes de zero.",
  "error.reason.MEDIA_IMAGE_DIMENSIONS_TOO_LARGE":
    "Esta imagem tem mais pixels do que uma arte pode ter.",
  "error.reason.MEDIA_IMAGE_FORMAT_DETECTION_FAILED":
    "Falha ao detectar o formato da imagem.",
  "error.reason.MEDIA_IMAGE_FORMAT_UNSUPPORTED":
    "Formato de imagem não compatível.",
  "error.reason.MEDIA_IMAGE_NO_RECOGNIZED_DISC_TITLES":
    "A imagem não tem títulos de disco reconhecidos.",
  "error.reason.MEDIA_IMAGE_PROXY_CONTENT_TYPE_MISMATCH":
    "Os bytes da resposta do proxy de imagens não correspondem ao tipo de conteúdo da imagem.",
  "error.reason.MEDIA_IMAGE_PROXY_CONTENT_TYPE_UNSUPPORTED":
    "Tipo de conteúdo do proxy de imagens não compatível.",
  "error.reason.MEDIA_IMAGE_PROXY_RESPONSE_TOO_LARGE":
    "A resposta do proxy de imagens é grande demais.",
  "error.reason.MEDIA_IMAGE_PROXY_SOURCE_UNAPPROVED":
    "Origem do proxy de imagens não aprovada.",
  "error.reason.MEDIA_IMAGE_SOURCE_REJECTED":
    "A origem da imagem não passou na validação de URL HTTP pública.",
  "error.reason.MEDIA_LIBRARY_NOT_FOUND":
    "Não foi possível encontrar a biblioteca.",
  "error.reason.MEDIA_LIBRARY_PATH_NOT_DIRECTORY":
    "O caminho da biblioteca deve ser um diretório.",
  "error.reason.MEDIA_LIBRARY_PATH_UNAVAILABLE":
    "Erro no caminho da biblioteca.",
  "error.reason.MEDIA_LIBRARY_ROOT_ALREADY_CONFIGURED":
    "Esta raiz de biblioteca já está configurada.",
  "error.reason.MEDIA_LIBRARY_ROOT_NOT_FOUND":
    "Não foi possível encontrar a raiz da biblioteca.",
  "error.reason.MEDIA_LIBRARY_ROOT_ID_REQUIRED":
    "Essa pasta já é uma raiz desta biblioteca. Mantenha a raiz existente em vez de adicioná-la de novo.",
  "error.reason.MEDIA_LIBRARY_ROOT_PATH_EMPTY":
    "O caminho de uma raiz de biblioteca não pode ficar vazio.",
  "error.reason.MEDIA_LIBRARY_ROOT_REFERENCED":
    "A raiz da biblioteca não pode ser removida enquanto houver títulos que a referenciam.",
  "error.reason.MEDIA_LIFECYCLE_CLAIM_NOT_LIVE":
    "A reivindicação do ciclo de vida não está mais ativa.",
  "error.reason.MEDIA_LIST_ACCOUNT_NOT_FOUND":
    "Não foi possível encontrar a conta da lista.",
  "error.reason.MEDIA_LIST_EXCLUSION_NOT_FOUND":
    "Não foi possível encontrar a exclusão da lista.",
  "error.reason.MEDIA_LIST_MOVIE_SELECTION_MISSING":
    "A seleção de filme da lista está ausente.",
  "error.reason.MEDIA_LIST_SUBSCRIPTION_NOT_FOUND":
    "Não foi possível encontrar a assinatura da lista.",
  "error.reason.MEDIA_LOCATION_OPERATION_NOT_FOUND":
    "Não foi possível encontrar a operação de local.",
  "error.reason.MEDIA_MAPPED_DISC_TITLE_INCOMPLETE_UNSUPPORTED_ANALYSIS":
    "Um título de disco mapeado tem uma análise incompleta ou não compatível.",
  "error.reason.MEDIA_MAPPED_DISC_TITLE_NO_ESTABLISHED_RUNTIME":
    "Um título de disco mapeado não tem duração estabelecida.",
  "error.reason.MEDIA_MAPPED_DISC_TITLE_NO_LONGER_EXISTS":
    "Um título de disco mapeado não existe mais; revise o mapeamento.",
  "error.reason.MEDIA_MAPPED_EPISODE_DOES_NOT_BELONG_TITLE":
    "O episódio mapeado não pertence a este título.",
  "error.reason.MEDIA_MAP_EACH_COMPLETE_DISC_TITLE_ONE_EPISODE":
    "Mapeie cada título de disco completo para um episódio; episódios combinados exigem títulos de reprodução separados criados para isso.",
  "error.reason.MEDIA_MOST_SEARCH_LANGUAGES_ALLOWED":
    "São permitidos no máximo 16 idiomas de busca.",
  "error.reason.MEDIA_MOVIE_IDENTITY_UNSUPPORTED":
    "O filme selecionado não tem uma identidade compatível.",
  "error.reason.MEDIA_NATIVE_DIAGNOSTICS_NOT_COMPILED_INTO_TARGET":
    "Os diagnósticos nativos não foram compilados para esta plataforma.",
  "error.reason.MEDIA_NUMERIC_DISC_TITLE_IDENTITY_INVALID":
    "Identidade numérica de título de disco inválida.",
  "error.reason.MEDIA_PENDING_IMPORT_UNRESOLVED":
    "Não foi possível resolver a importação pendente para o título.",
  "error.reason.MEDIA_PLAYBACK_CONNECTION_MISMATCH":
    "O ID de conexão do mapeamento de reprodução não corresponde ao alvo de persistência.",
  "error.reason.MEDIA_RECOVERY_CANCELED_BEFORE_COMMIT":
    "Recuperação cancelada antes da confirmação no catálogo; os mapeamentos originais foram preservados.",
  "error.reason.MEDIA_RECOVERY_CATALOG_EVIDENCE_LIMIT_EXCEEDED":
    "Limite de evidências do catálogo da recuperação excedido; nada foi alterado.",
  "error.reason.MEDIA_RECOVERY_IDENTITY_CHANGED":
    "A identidade da recuperação mudou.",
  "error.reason.MEDIA_RECOVERY_MEDIA_CHANGED":
    "A mídia mudou durante a recuperação.",
  "error.reason.MEDIA_RECOVERY_NOT_REPLANNABLE":
    "A recuperação não pode ser replanejada no estado atual.",
  "error.reason.MEDIA_RECOVERY_OPERATION_INVALID":
    "Operação de recuperação inválida.",
  "error.reason.MEDIA_RECOVERY_OPERATION_NOT_FOUND":
    "Não foi possível encontrar a operação de recuperação.",
  "error.reason.MEDIA_RECOVERY_PLAN_UNRESOLVED":
    "O plano de recuperação mudou ou continua sem resolução.",
  "error.reason.MEDIA_RECOVERY_ROOT_MISSING": "Raiz de recuperação ausente.",
  "error.reason.MEDIA_RECOVERY_STAGING_EVIDENCE_LIMIT_EXCEEDED":
    "Limite de evidências da preparação da recuperação excedido.",
  "error.reason.MEDIA_RECOVERY_TITLE_NOT_FOUND":
    "Não foi possível encontrar o título da recuperação.",
  "error.reason.MEDIA_RECOVERY_VERIFICATION_MISMATCH":
    "A recuperação exige recibos de verificação completa correspondentes.",
  "error.reason.MEDIA_RECOVERY_VERIFICATION_RECEIPT_REQUIRED":
    "O arquivo da recuperação não tem um recibo de verificação persistente.",
  "error.reason.MEDIA_REGISTERED_MEDIA_PATH_CHANGED_BEFORE_INSPECTION":
    "O caminho de mídia registrado mudou antes da inspeção.",
  "error.reason.MEDIA_RENAME_TARGET_PATH_REQUIRED":
    "O caminho de destino da renomeação é obrigatório para ações de movimentação.",
  "error.reason.MEDIA_REQUESTED_DISC_TITLE_COULD_NOT_ESTABLISHED":
    "Não foi possível estabelecer o título de disco solicitado; revise o status da inspeção.",
  "error.reason.MEDIA_REQUESTED_DISC_TITLE_DOES_NOT_EXIST":
    "O título de disco solicitado não existe.",
  "error.reason.MEDIA_REQUEST_ADVANCED_MONITORING_ONLY_VALID_SERIES_ANIME_TITLES":
    "O monitoramento avançado só vale para títulos de séries e animes.",
  "error.reason.MEDIA_REQUEST_APPROVAL_TITLE_CHANGED":
    "O título da solicitação mudou durante a aprovação; tente novamente.",
  "error.reason.MEDIA_REQUEST_APPROVED_QUALITY_PROFILE_NAME_REQUIRED":
    "O nome do perfil de qualidade aprovado é obrigatório.",
  "error.reason.MEDIA_REQUEST_APPROVED_QUALITY_PROFILE_REQUIRED":
    "O perfil de qualidade aprovado é obrigatório.",
  "error.reason.MEDIA_REQUEST_CLAIM_EXTENSION_MUST_LENGTHEN_FINITE_LEASE_INTO_FUTURE":
    "A extensão da reivindicação deve prolongar uma concessão finita para o futuro.",
  "error.reason.MEDIA_REQUEST_DO_NOT_OWN_MEDIA_REQUEST":
    "Esta solicitação de mídia não é sua.",
  "error.reason.MEDIA_REQUEST_EXTERNAL_IDS_MAP_MULTIPLE_TITLES":
    "Os IDs externos correspondem a vários títulos.",
  "error.reason.MEDIA_REQUEST_ID_REQUIRED":
    "O ID da solicitação de mídia é obrigatório.",
  "error.reason.MEDIA_REQUEST_LIBRARY_FACET_DOES_NOT_MATCH_REQUESTED_MEDIA_FACET":
    "O tipo de mídia da biblioteca não corresponde ao tipo de mídia solicitado.",
  "error.reason.MEDIA_REQUEST_LIBRARY_NOT_FOUND":
    "A biblioteca não foi encontrada.",
  "error.reason.MEDIA_REQUEST_LIFECYCLE_CLAIM_NOT_FOUND":
    "A reivindicação do ciclo de vida não foi encontrada.",
  "error.reason.MEDIA_REQUEST_LIST_MOVIE_APPROVAL_MUST_RETAIN_SELECTED_MOVIE":
    "A aprovação de um filme de lista deve manter o filme selecionado.",
  "error.reason.MEDIA_REQUEST_LIST_MOVIE_REQUEST_MUST_RETAIN_SELECTED_MOVIE":
    "A solicitação de um filme de lista deve manter o filme selecionado.",
  "error.reason.MEDIA_REQUEST_MEDIA_REQUESTS_INVALID":
    "Solicitações de mídia devem incluir um identificador do SMG pesquisável.",
  "error.reason.MEDIA_REQUEST_MONITORING_TARGET_REQUIRED":
    "O monitoramento avançado exige pelo menos uma temporada ou um filme da série.",
  "error.reason.MEDIA_REQUEST_MOVIE_METADATA_RESPONSE_MISSING_TITLE_NOT_FOUND":
    "O SMG não retornou metadados para este filme.",
  "error.reason.MEDIA_REQUEST_NOT_DISMISSED":
    "Somente uma solicitação de mídia dispensada pode ser reaberta.",
  "error.reason.MEDIA_REQUEST_NOT_FOUND":
    "Não foi possível encontrar a solicitação.",
  "error.reason.MEDIA_REQUEST_NOT_PENDING":
    "A solicitação não está mais pendente.",
  "error.reason.MEDIA_REQUEST_NO_LONGER_PENDING":
    "A solicitação de mídia não está mais pendente.",
  "error.reason.MEDIA_REQUEST_ONLY_DISMISSED_MEDIA_REQUEST_REOPENED":
    "Somente uma solicitação de mídia dispensada pode ser reaberta.",
  "error.reason.MEDIA_REQUEST_QUALITY_PROFILE_ID_REQUIRED":
    "O ID do perfil de qualidade é obrigatório.",
  "error.reason.MEDIA_REQUEST_QUALITY_PROFILE_UNKNOWN":
    "O perfil de qualidade selecionado é desconhecido.",
  "error.reason.MEDIA_REQUEST_RELEASE_REASON_REQUIRED":
    "É necessário informar um motivo para a liberação.",
  "error.reason.MEDIA_REQUEST_REQUESTED_QUALITY_PROFILE_NOT_ALLOWED_LIBRARY":
    "O perfil de qualidade solicitado não é permitido nesta biblioteca.",
  "error.reason.MEDIA_REQUEST_REQUEST_MONITOR_TYPE_UNSUPPORTED":
    "O tipo de monitoramento da solicitação não é compatível.",
  "error.reason.MEDIA_REQUEST_REQUEST_TITLE_REQUIRED":
    "O título da solicitação é obrigatório.",
  "error.reason.MEDIA_REQUEST_RESOURCE_NOT_FOUND":
    "A solicitação de mídia não foi encontrada.",
  "error.reason.MEDIA_REQUEST_STATE_NOT_PENDING":
    "A solicitação de mídia não está mais pendente.",
  "error.reason.MEDIA_REQUEST_TITLE_ALREADY_EXISTS_TARGET_LIBRARY":
    "O título já existe na biblioteca de destino.",
  "error.reason.MEDIA_REQUEST_TITLE_BEING_MODIFIED":
    "O título está sendo modificado; tente aprovar novamente.",
  "error.reason.MEDIA_REQUEST_TITLE_CHANGED_DURING_APPROVAL":
    "O título mudou durante a aprovação; tente novamente.",
  "error.reason.MEDIA_REQUEST_TITLE_NOT_FOUND": "O título não foi encontrado.",
  "error.reason.MEDIA_SCAN_BATCH_SIZE_INVALID":
    "O tamanho do lote deve ser maior que 0.",
  "error.reason.MEDIA_SEARCH_LANGUAGE_CHOOSE_LANGUAGE_OFFERED_SEARCH_LANGUAGE_PICKER_UNKNOWN":
    "Um idioma de busca é desconhecido; escolha um idioma oferecido pelo seletor de idiomas de busca.",
  "error.reason.MEDIA_SELECTED_ROOT_CHANGED": "A raiz selecionada mudou.",
  "error.reason.MEDIA_SERIES_MOVIE_LINK_NOT_FOUND":
    "Não foi possível encontrar o vínculo entre a série e o filme.",
  "error.reason.MEDIA_SERVER_ACCOUNT_LISTING_REQUIRES_JELLYFIN_OR_EMBY_CONNECTION":
    "Só é possível escolher contas de um servidor Jellyfin ou Emby; contas do Plex são vinculadas entrando com o Plex.",
  "error.reason.MEDIA_SERVER_BASE_URL_INVALID":
    "A URL base do servidor de mídia deve ser uma URL HTTP ou HTTPS.",
  "error.reason.MEDIA_SERVER_BASE_URL_QUERY_OR_FRAGMENT":
    "A URL base do servidor de mídia não deve incluir query nem fragmento.",
  "error.reason.MEDIA_SERVER_BASE_URL_REQUIRED":
    "A URL base do servidor de mídia é obrigatória.",
  "error.reason.MEDIA_SERVER_BOTH_EMBY_ADMINISTRATOR_USERNAME_PASSWORD_REQUIRED":
    "O nome de usuário e a senha do administrador do Emby são obrigatórios.",
  "error.reason.MEDIA_SERVER_BOTH_JELLYFIN_ADMIN_USERNAME_PASSWORD_REQUIRED":
    "O nome de usuário e a senha do administrador do Jellyfin são obrigatórios.",
  "error.reason.MEDIA_SERVER_CANNOT_CHANGE_PROVIDER_CONNECTION_LINKED_ACCOUNTS":
    "Não é possível trocar o provedor de uma conexão com contas vinculadas.",
  "error.reason.MEDIA_SERVER_CHANGING_EMBY_SERVER_URL_REQUIRES_STORED_API_KEY":
    "Alterar a URL de um servidor Emby exige uma chave de API armazenada.",
  "error.reason.MEDIA_SERVER_CHOOSE_EITHER_EMBY_API_KEY_LOCAL_ADMINISTRATOR_CREDENTIALS_NOT_BOTH":
    "Escolha uma chave de API do Emby ou credenciais de administrador local, não as duas.",
  "error.reason.MEDIA_SERVER_CHOOSE_EITHER_JELLYFIN_API_KEY_JELLYFIN_ADMIN_LOGIN_CREDENTIALS_NOT_BOTH":
    "Escolha uma chave de API do Jellyfin ou credenciais de login de administrador do Jellyfin, não as duas.",
  "error.reason.MEDIA_SERVER_CONNECTION_ID_REQUIRED":
    "O ID da conexão do servidor de mídia é obrigatório.",
  "error.reason.MEDIA_SERVER_CONNECTION_NOT_FOUND":
    "Não foi possível encontrar a conexão do servidor.",
  "error.reason.MEDIA_SERVER_CONNECTION_REFERENCED_LINKED_ACCOUNTS":
    "A conexão do servidor de mídia é referenciada por contas vinculadas; desative-a em vez disso.",
  "error.reason.MEDIA_SERVER_CONNECTION_REFERENCED_NOTIFICATION_CHANNELS":
    "A conexão do servidor de mídia é referenciada por canais de notificação; desative-a em vez disso.",
  "error.reason.MEDIA_SERVER_DISCOVER_SELECT_PLEX_SERVER_BEFORE_ENABLING_LOGIN_LINKING_AUTO_ADD":
    "Descubra e selecione um servidor Plex antes de ativar o login, a vinculação ou a adição automática.",
  "error.reason.MEDIA_SERVER_EMBY_API_KEY_REQUIRED":
    "A chave de API do Emby é obrigatória.",
  "error.reason.MEDIA_SERVER_EMBY_AVATAR_NOT_FOUND":
    "O avatar do Emby não foi encontrado.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECTION_NO_VERIFIED_SERVER_IDENTITY":
    "A conexão do Emby não tem uma identidade de servidor verificada.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECTION_REQUIRES_VERIFIED_INTEGRATION_API_KEY":
    "A conexão do Emby exige uma chave de API de integração verificada.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECTION_TEST_REQUIRES_SAVED_INTEGRATION_API_KEY":
    "O teste da conexão do Emby exige uma chave de API de integração salva.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_LOCAL_CREDENTIALS_FORBIDDEN":
    "A configuração do Emby Connect não aceita uma chave de API colada nem credenciais de administrador local.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_LOGIN_REQUIRES_VERIFIED_SERVER_IDENTITY":
    "O login do Emby Connect exige uma identidade de servidor verificada.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_PASSWORD_REQUIRED":
    "A senha do Emby Connect é obrigatória.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_SIGN_DISABLED_CONNECTION":
    "O login com Emby Connect está desativado para esta conexão.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_TEST_REQUIRES_EMBY_CONNECTION":
    "O teste do Emby Connect exige uma conexão do Emby.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_USERNAME_EMAIL_REQUIRED":
    "O nome de usuário ou e-mail do Emby Connect é obrigatório.",
  "error.reason.MEDIA_SERVER_EMBY_SERVER_IDENTITY_DOES_NOT_MATCH_SAVED_CONNECTION":
    "A identidade do servidor Emby não corresponde à conexão salva.",
  "error.reason.MEDIA_SERVER_EMBY_USER_LISTING_REQUIRES_EMBY_CONNECTION":
    "A listagem de usuários do Emby exige uma conexão do Emby.",
  "error.reason.MEDIA_SERVER_EMBY_USER_LISTING_REQUIRES_SAVED_INTEGRATION_API_KEY":
    "A listagem de usuários do Emby exige uma chave de API de integração salva.",
  "error.reason.MEDIA_SERVER_ENABLED_EMBY_CONNECTION_MUST_RETAIN_VERIFIED_API_KEY":
    "Uma conexão do Emby ativada deve manter uma chave de API verificada.",
  "error.reason.MEDIA_SERVER_EPISODE_NOT_FOUND":
    "O episódio não foi encontrado.",
  "error.reason.MEDIA_SERVER_EXTERNAL_URL_CREDENTIALS_FORBIDDEN":
    "A URL externa do servidor de mídia não deve incluir credenciais.",
  "error.reason.MEDIA_SERVER_EXTERNAL_URL_INVALID":
    "A URL externa do servidor de mídia deve ser uma URL HTTP ou HTTPS.",
  "error.reason.MEDIA_SERVER_EXTERNAL_URL_QUERY_OR_FRAGMENT":
    "A URL externa do servidor de mídia não deve incluir query nem fragmento.",
  "error.reason.MEDIA_SERVER_JELLYFIN_USER_LISTING_REQUIRES_JELLYFIN_CONNECTION":
    "A listagem de usuários do Jellyfin exige uma conexão do Jellyfin.",
  "error.reason.MEDIA_SERVER_JELLYFIN_USER_LISTING_REQUIRES_SAVED_API_KEY":
    "A listagem de usuários do Jellyfin exige uma chave de API salva; salve uma chave de API para carregar os usuários do Jellyfin.",
  "error.reason.MEDIA_SERVER_LOCAL_EMBY_SETUP_DOES_NOT_ACCEPT_EMBY_CONNECT_CREDENTIALS":
    "A configuração local do Emby não aceita credenciais do Emby Connect.",
  "error.reason.MEDIA_SERVER_PATH_MAPPINGS_INVALID":
    "Os mapeamentos de caminho do servidor de mídia devem ter caminhos de origem únicos.",
  "error.reason.MEDIA_SERVER_PLEX_ACCOUNT_DOES_NOT_ACCESS_SELECTED_SERVER":
    "A conta do Plex não tem acesso ao servidor selecionado.",
  "error.reason.MEDIA_SERVER_PLEX_DID_NOT_RETURN_ANY_ACCESSIBLE_SERVERS_ACCOUNT":
    "O Plex não retornou nenhum servidor acessível para essa conta.",
  "error.reason.MEDIA_SERVER_SELECTED_EMBY_CONNECT_SERVER_IDENTITY_DOES_NOT_MATCH_REACHABLE_SERVER":
    "A identidade do servidor Emby Connect selecionado não corresponde ao servidor acessível.",
  "error.reason.MEDIA_SERVER_SELECTED_PLEX_SERVER_NOT_RETURNED_PLEX_DISCOVERY":
    "O servidor Plex selecionado não foi retornado pela descoberta do Plex.",
  "error.reason.MEDIA_SERVER_SELECT_EMBY_CONNECT_SERVER":
    "Selecione um servidor Emby Connect.",
  "error.reason.MEDIA_SERVER_SELECT_PLEX_SERVER_BEFORE_SAVING_CONNECTION":
    "Selecione um servidor Plex antes de salvar esta conexão.",
  "error.reason.MEDIA_SERVER_SIGN_PLEX_BEFORE_SELECTING_PLEX_SERVER":
    "Entre com o Plex antes de selecionar um servidor Plex.",
  "error.reason.MEDIA_SERVER_SIGN_PLEX_TEST_CONNECTION":
    "Entre com o Plex para testar esta conexão.",
  "error.reason.MEDIA_SOURCE_CHANGED_DURING_INSPECTION":
    "A origem da mídia mudou durante a inspeção.",
  "error.reason.MEDIA_SOURCE_SELECTION_CHANGED_DURING_INSPECTION":
    "A origem da mídia ou a seleção mudou durante a inspeção; atualize e tente novamente.",
  "error.reason.MEDIA_SOURCE_SELECTION_CHANGED_DURING_MAPPING":
    "A origem da mídia ou a seleção mudou durante o mapeamento; atualize e tente novamente.",
  "error.reason.MEDIA_TITLE_FACET_CHANGE_UNSUPPORTED":
    "Não é possível alterar o tipo de mídia de um título, porque títulos não podem passar de uma biblioteca para outra.",
  "error.reason.MEDIA_TITLE_IMAGE_CONTENT_TYPE_UNSUPPORTED":
    "Tipo de conteúdo da imagem do título não compatível.",
  "error.reason.MEDIA_TITLE_IMAGE_HOST_UNAPPROVED":
    "O host da imagem do título não é um provedor de artes aprovado.",
  "error.reason.MEDIA_TITLE_IMAGE_REDIRECT_FORBIDDEN":
    "Redirecionamentos de imagens de título não são permitidos.",
  "error.reason.MEDIA_TITLE_IMAGE_TOO_LARGE":
    "A imagem do título é maior que o tamanho máximo permitido.",
  "error.reason.MEDIA_TITLE_IMAGE_URL_CREDENTIALS_FORBIDDEN":
    "A URL da imagem do título não deve incluir credenciais.",
  "error.reason.MEDIA_TITLE_IMAGE_URL_EMPTY":
    "A URL da imagem do título não pode ficar vazia.",
  "error.reason.MEDIA_TITLE_IMAGE_URL_HOST_REQUIRED":
    "A URL da imagem do título deve incluir um host.",
  "error.reason.MEDIA_TITLE_IMAGE_URL_INVALID":
    "URL da imagem do título inválida.",
  "error.reason.MEDIA_TITLE_IMAGE_URL_SCHEME_UNSUPPORTED":
    "A URL da imagem do título deve usar http ou https.",
  "error.reason.MEDIA_TITLE_MERGE_BLOCKED":
    "Os títulos selecionados não podem ser mesclados.",
  "error.reason.MEDIA_TITLE_NAME_EMPTY":
    "O nome do título não pode ficar vazio.",
  "error.reason.MEDIA_TITLE_SLUG_AMBIGUOUS":
    "O slug do título corresponde a vários títulos.",
  "error.reason.MEDIA_TITLE_TAG_LIMIT_EXCEEDED":
    "O título atingiu o limite de tags.",
  "error.reason.MEDIA_TITLE_TAG_NOT_FOUND":
    "Não foi possível encontrar a tag do título.",
  "error.reason.MEDIA_TITLE_UPDATE_EMPTY":
    "Informe pelo menos um campo do título.",
  "error.reason.MEDIA_TRANSFER_DESTINATION_REQUIRED":
    "Uma transferência precisa de uma biblioteca de destino e de uma raiz de destino.",
  "error.reason.MEDIA_VIDEO_NOT_FOUND":
    "Nenhum fluxo de vídeo foi encontrado na mídia selecionada.",
  "error.reason.NOTIFICATION_CHANNELS_CANNOT_REFERENCE_MEDIA_SERVER_CONNECTIONS":
    "Canais de notificação não podem referenciar conexões de servidores de mídia.",
  "error.reason.NOTIFICATION_CHANNEL_DISABLED":
    "O canal de notificação está desativado.",
  "error.reason.NOTIFICATION_CHANNEL_MEDIA_SERVER_CONNECTION_PROVIDER_DOES_NOT_MATCH_CHANNEL_TYPE":
    "O provedor da conexão do servidor de mídia do canal de notificação não corresponde ao tipo do canal.",
  "error.reason.NOTIFICATION_CHANNEL_NAME_REQUIRED":
    "O nome do canal não pode ficar vazio.",
  "error.reason.NOTIFICATION_CHANNEL_NOT_FOUND":
    "Não foi possível encontrar o canal.",
  "error.reason.NOTIFICATION_CHANNEL_TYPE_INVALID": "Tipo de canal inválido.",
  "error.reason.NOTIFICATION_CONFIGURATION_INVALID":
    "A configuração de notificação deve ser um objeto JSON.",
  "error.reason.NOTIFICATION_EVENT_TYPE_NOT_SUBSCRIBABLE":
    "Não é possível assinar este tipo de evento de notificação.",
  "error.reason.NOTIFICATION_EVENT_TYPE_UNKNOWN":
    "Tipo de evento de notificação desconhecido.",
  "error.reason.NOTIFICATION_MEDIA_SERVER_CONNECTION_DISABLED":
    "A conexão do servidor de mídia está desativada.",
  "error.reason.NOTIFICATION_MEDIA_SERVER_CONNECTION_NOT_FOUND":
    "A conexão do servidor de mídia não foi encontrada.",
  "error.reason.NOTIFICATION_MEDIA_SERVER_NOTIFICATION_PROVIDERS_INVALID":
    "Provedores de notificação de servidores de mídia devem ser usados por meio de conexões de servidores de mídia.",
  "error.reason.NOTIFICATION_MEDIA_SERVER_NOTIFICATION_TARGETS_INVALID":
    "Os alvos de notificação de servidores de mídia devem ser gerenciados em Servidores de mídia.",
  "error.reason.NOTIFICATION_MEDIA_SERVER_PROVIDER_INVALID":
    "O provedor do servidor de mídia é inválido.",
  "error.reason.NOTIFICATION_PLEX_MEDIA_SERVER_BASE_URL_INVALID":
    "A URL base do servidor de mídia Plex é inválida.",
  "error.reason.NOTIFICATION_PLUGIN_CHANNEL_TYPE_NOT_FOUND":
    "Nenhum plugin de notificação instalado oferece suporte a este tipo de canal.",
  "error.reason.NOTIFICATION_PROVIDER_DOES_NOT_SUPPORT_EVENT":
    "Este provedor de notificações não é compatível com um dos eventos selecionados.",
  "error.reason.NOTIFICATION_PROVIDER_DOES_NOT_SUPPORT_TEST_NOTIFICATIONS":
    "Este provedor de notificações não é compatível com notificações de teste.",
  "error.reason.NOTIFICATION_PROVIDER_REQUIRES":
    "Falta uma configuração obrigatória neste provedor de notificações.",
  "error.reason.NOTIFICATION_PROVIDER_UNAVAILABLE":
    "Este provedor de notificações não está disponível.",
  "error.reason.NOTIFICATION_SUBSCRIPTION_NOT_FOUND":
    "Não foi possível encontrar a assinatura.",
  "error.reason.NOTIFICATION_SUBSCRIPTION_TARGET_REQUIRED":
    "O alvo da assinatura de notificação é obrigatório.",
  "error.reason.NOTIFICATION_TARGET_ID_REQUIRED_TARGET_KIND":
    "Um ID de alvo de notificação é obrigatório para este tipo de alvo.",
  "error.reason.NOTIFICATION_TARGET_KIND_INVALID":
    "Tipo de alvo de notificação inválido.",
  "error.reason.NOTIFICATION_TARGET_KIND_REQUIRED_WHEN_TARGET_ID_PROVIDED":
    "O tipo de alvo de notificação é obrigatório quando um ID de alvo é informado.",
  "error.reason.OAUTH_AUTHLESS_AUTHORIZATION_CODE_NO_LONGER_ALLOWED":
    "O código de autorização sem autenticação não é mais permitido.",
  "error.reason.OAUTH_AUTHLESS_REFRESH_GRANT_NO_LONGER_ALLOWED":
    "A concessão de renovação sem autenticação não é mais permitida.",
  "error.reason.OAUTH_AUTHORIZATION_CODE_BINDING_MISMATCH":
    "O vínculo do código de autorização não corresponde.",
  "error.reason.OAUTH_AUTHORIZATION_CODE_EXPIRED_ALREADY_USED":
    "O código de autorização expirou ou já foi usado.",
  "error.reason.OAUTH_AUTHORIZATION_CODE_INVALID":
    "O código de autorização é inválido.",
  "error.reason.OAUTH_AUTHORIZATION_CODE_SESSION_UNAVAILABLE":
    "A sessão do código de autorização não é mais válida.",
  "error.reason.OAUTH_AUTHORIZATION_CODE_UNAVAILABLE":
    "O código de autorização não é mais válido.",
  "error.reason.OAUTH_CLIENT_DISABLED_UNAVAILABLE":
    "O cliente OAuth está desativado ou indisponível.",
  "error.reason.OAUTH_CLIENT_DISPLAY_NAME_REQUIRED":
    "O nome de exibição do cliente OAuth é obrigatório.",
  "error.reason.OAUTH_CLIENT_DISPLAY_NAME_TOO_LONG":
    "O nome de exibição do cliente OAuth não pode ter mais de 120 caracteres.",
  "error.reason.OAUTH_CLIENT_NOT_FOUND":
    "Não foi possível encontrar o cliente OAuth.",
  "error.reason.OAUTH_CLIENT_UNKNOWN": "Cliente OAuth desconhecido.",
  "error.reason.OAUTH_CODE_CHALLENGE_INVALID":
    "O parâmetro code_challenge deve ser um valor S256 base64url válido.",
  "error.reason.OAUTH_CODE_CHALLENGE_METHOD_INVALID":
    "O parâmetro code_challenge_method deve ser S256.",
  "error.reason.OAUTH_CODE_VERIFIER_INVALID":
    "O parâmetro code_verifier deve ter de 43 a 128 caracteres não reservados conforme a RFC 7636.",
  "error.reason.OAUTH_CUSTOM_OAUTH_REDIRECT_URIS_INVALID":
    "URIs de redirecionamento OAuth personalizadas devem ser URLs HTTPS absolutas sem credenciais.",
  "error.reason.OAUTH_GRANT_REVOKED_UNAVAILABLE":
    "A concessão OAuth foi revogada ou está indisponível.",
  "error.reason.OAUTH_INVALID_SCOPE":
    "O escopo de autorização solicitado não é compatível.",
  "error.reason.OAUTH_JELLYFIN_CONNECTION_AMBIGUOUS":
    "Mais de uma conexão do Jellyfin corresponde. Escolha uma conexão.",
  "error.reason.OAUTH_PKCE_VERIFICATION_FAILED": "A verificação PKCE falhou.",
  "error.reason.OAUTH_REDIRECT_URIS_INVALID":
    "As URIs de redirecionamento OAuth devem ser únicas.",
  "error.reason.OAUTH_REDIRECT_URI_FRAGMENT_FORBIDDEN":
    "O parâmetro redirect_uri não deve conter um fragmento.",
  "error.reason.OAUTH_REDIRECT_URI_INVALID":
    "URI de redirecionamento OAuth inválida.",
  "error.reason.OAUTH_REDIRECT_URI_NOT_ALLOWED_OAUTH_CLIENT":
    "Este redirect_uri não é permitido para este cliente OAuth.",
  "error.reason.OAUTH_REDIRECT_URI_REQUIRED":
    "É necessária pelo menos uma URI de redirecionamento OAuth.",
  "error.reason.OAUTH_REFRESH_TOKEN_CLIENT_MISMATCH":
    "O cliente do token de renovação não corresponde.",
  "error.reason.OAUTH_REFRESH_TOKEN_INVALID":
    "O token de renovação é inválido.",
  "error.reason.OAUTH_REFRESH_TOKEN_REUSED":
    "O token de renovação foi reutilizado.",
  "error.reason.OAUTH_REFRESH_TOKEN_REVOKED":
    "O token de renovação foi revogado.",
  "error.reason.OAUTH_REFRESH_TOKEN_SESSION_UNAVAILABLE":
    "A sessão do token de renovação não é mais válida.",
  "error.reason.OAUTH_TOKEN_MALFORMED": "O token OAuth está malformado.",
  "error.reason.OAUTH_USER_NO_LONGER_EXISTS":
    "O usuário OAuth não existe mais.",
  "error.reason.PLUGIN_ALREADY_INSTALLED": "Este plugin já está instalado.",
  "error.reason.PLUGIN_ALREADY_VERSION_SELECTED_RELEASE":
    "O plugin já está na versão do lançamento selecionado.",
  "error.reason.PLUGIN_ARCHIVE_EXTRACTOR_CONFLICT":
    "Vários plugins de extração de arquivos compactados ativados são compatíveis com este formato. Desative um deles em Configurações → Plugins.",
  "error.reason.PLUGIN_ARCHIVE_PATH_OUTSIDE_ROOT":
    "O caminho do plugin de arquivos compactados está fora da raiz permitida.",
  "error.reason.PLUGIN_ARCHIVE_PATH_UNSAFE":
    "O caminho do plugin de arquivos compactados não é um caminho relativo seguro.",
  "error.reason.PLUGIN_ARTIFACT_DIGEST_REQUIRED":
    "O artefato do plugin deve incluir pelo menos um digest.",
  "error.reason.PLUGIN_ARTIFACT_REDIRECTS_NOT_ALLOWED":
    "Redirecionamentos não são permitidos para este artefato de plugin.",
  "error.reason.PLUGIN_ARTIFACT_REDIRECT_DID_NOT_INCLUDE_LOCATION_HEADER":
    "Um redirecionamento do artefato do plugin não incluiu um cabeçalho Location.",
  "error.reason.PLUGIN_ARTIFACT_REDIRECT_INCLUDED_INVALID_LOCATION_HEADER":
    "Um redirecionamento do artefato do plugin incluiu um cabeçalho Location inválido.",
  "error.reason.PLUGIN_ARTIFACT_REDIRECT_INCLUDED_INVALID_LOCATION_URL":
    "Um redirecionamento do artefato do plugin incluiu uma URL de Location inválida.",
  "error.reason.PLUGIN_ARTIFACT_REDIRECT_LIMIT_EXCEEDED":
    "O download do artefato do plugin foi redirecionado vezes demais.",
  "error.reason.PLUGIN_ARTIFACT_UNTRUSTED":
    "Não foi possível confiar no artefato do plugin.",
  "error.reason.PLUGIN_BLOCKED_VERSION_SCRYER_SO_CANNOT_TESTED":
    "Este plugin está bloqueado nesta versão do Scryer, então não pode ser testado.",
  "error.reason.PLUGIN_BROTLI_DECOMPRESSION_NOT_COMPILED_INTO_TARGET":
    "A descompressão brotli de plugins não foi compilada para esta plataforma.",
  "error.reason.PLUGIN_BUNDLED_PLUGIN":
    "Este é um plugin incluído; desinstale qualquer substituição baixada antes de enviar um build local.",
  "error.reason.PLUGIN_CANNOT_REVERT_BUILT_PLUGIN_NO_BUNDLED_DEFINITION_UNAVAILABLE":
    "Não é possível reverter este plugin integrado porque nenhuma definição incluída está disponível.",
  "error.reason.PLUGIN_CANNOT_UNINSTALL_BUILT_PLUGINS":
    "Não é possível desinstalar plugins integrados; desative-os em vez disso.",
  "error.reason.PLUGIN_CATALOG_ARTIFACTS_MISSING":
    "O redirecionamento do catálogo de plugins não continha nenhum artefato.",
  "error.reason.PLUGIN_CATALOG_REDIRECT_CATALOG_VERSION_OUT_OF_RANGE":
    "O catalog_version de um redirecionamento do catálogo de plugins deve ser maior que zero.",
  "error.reason.PLUGIN_CATALOG_REDIRECT_DID_NOT_YIELD_USABLE_CATALOG":
    "O redirecionamento do catálogo de plugins não produziu um catálogo utilizável.",
  "error.reason.PLUGIN_CATALOG_REDIRECT_JSON_INVALID":
    "JSON de redirecionamento do catálogo de plugins inválido.",
  "error.reason.PLUGIN_CATALOG_REDIRECT_OUT_OF_RANGE":
    "O redirecionamento do catálogo de plugins deve incluir pelo menos um artefato.",
  "error.reason.PLUGIN_CATALOG_REDIRECT_SCHEMA_UNSUPPORTED":
    "O redirecionamento do catálogo de plugins usa um esquema não compatível.",
  "error.reason.PLUGIN_CATALOG_SCHEMA_UNSUPPORTED":
    "O catálogo de plugins usa um esquema não compatível.",
  "error.reason.PLUGIN_CATALOG_V3_JSON_INVALID":
    "JSON do catálogo de plugins v3 inválido.",
  "error.reason.PLUGIN_CATALOG_VERSION_INVALID":
    "A versão do catálogo é inválida.",
  "error.reason.PLUGIN_CATALOG_VERSION_OUT_OF_RANGE":
    "A versão do catálogo de plugins deve ser maior que zero.",
  "error.reason.PLUGIN_CHANGED_WHILE_RUNTIME_BEING_PREPARED":
    "O plugin mudou enquanto seu runtime era preparado.",
  "error.reason.PLUGIN_CLIENT_CONFIG_JSON_INVALID":
    "As configurações do cliente de download não são válidas.",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_APPROVED_TIER_INVALID":
    "O nível aprovado de uma fonte de catálogo da comunidade deve ser verified_community.",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_MUST_PUBLISH_EXACTLY_ONE_PLUGIN":
    "Uma fonte de catálogo da comunidade deve publicar exatamente um plugin.",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_PUBLISHED_PLUGIN":
    "A fonte de catálogo da comunidade publicou um plugin diferente daquele para o qual foi aprovada.",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_SIGNER_REPO_DOES_NOT_MATCH_APPROVED_REPO":
    "O repositório do assinante da fonte de catálogo da comunidade não corresponde ao repositório aprovado.",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_SOURCE_REPO_DOES_NOT_MATCH_APPROVED_REPO":
    "O repositório de origem da fonte de catálogo da comunidade não corresponde ao repositório aprovado.",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_SUPPORT_TIER_DOES_NOT_MATCH_APPROVED_TIER":
    "O nível de suporte da fonte de catálogo da comunidade não corresponde ao nível aprovado.",
  "error.reason.PLUGIN_COMMUNITY_RULE_PACK_PUBLISH_FORBIDDEN":
    "Uma fonte de catálogo da comunidade não deve publicar pacotes de regras.",
  "error.reason.PLUGIN_COMMUNITY_SOURCE_ID_PLUGIN_CATALOG_DUPLICATED":
    "O catálogo de plugins lista o mesmo ID de fonte da comunidade mais de uma vez.",
  "error.reason.PLUGIN_COMMUNITY_SOURCE_NESTING_FORBIDDEN":
    "Uma fonte de catálogo da comunidade não deve publicar fontes da comunidade aninhadas.",
  "error.reason.PLUGIN_COMMUNITY_SOURCE_SUPPORT_TIER_INVALID":
    "O nível de suporte de uma fonte da comunidade deve ser verified_community.",
  "error.reason.PLUGIN_COMPONENT_DESCRIPTOR_DIFFERS_PERSISTED_METADATA":
    "O descritor do componente difere dos metadados persistidos.",
  "error.reason.PLUGIN_COMPONENT_DESCRIPTOR_MISMATCH":
    "O descritor do componente inicializado difere dos metadados incorporados.",
  "error.reason.PLUGIN_COMPONENT_REPLACEMENT_CHANGED_PLUGIN_IDENTITY":
    "A substituição do componente alterou a identidade do plugin.",
  "error.reason.PLUGIN_COMPONENT_UPGRADE_BLOCKED":
    "A atualização do plugin está bloqueada por componentes instalados.",
  "error.reason.PLUGIN_DECOMPRESSED_PAYLOAD_EXCEEDS_MAXIMUM_SIZE_BYTES":
    "O conteúdo descompactado excede o tamanho máximo.",
  "error.reason.PLUGIN_DECOMPRESSED_SIZE_LIMIT_EXCEEDS_PLATFORM_S_MAXIMUM_BUFFER_SIZE":
    "O limite de tamanho descompactado excede o tamanho máximo de buffer desta plataforma.",
  "error.reason.PLUGIN_DESCRIPTOR_ID_MISMATCH":
    "O ID do descritor do plugin baixado não corresponde ao ID do registro.",
  "error.reason.PLUGIN_DIGEST_ALGORITHM_REQUIRED":
    "O algoritmo do digest está ausente.",
  "error.reason.PLUGIN_DIGEST_MISMATCH":
    "O digest blake3 do artefato do plugin não corresponde.",
  "error.reason.PLUGIN_DIGEST_STRING_INVALID": "A string do digest é inválida.",
  "error.reason.PLUGIN_DIGEST_VALUE_INVALID":
    "O valor do digest deve ser hexadecimal.",
  "error.reason.PLUGIN_DIGEST_VALUE_REQUIRED":
    "O valor do digest está ausente.",
  "error.reason.PLUGIN_DOES_NOT_INCLUDE_BLAKE3_DIGEST":
    "O artefato do plugin não inclui um digest blake3.",
  "error.reason.PLUGIN_DOWNLOADED_PLUGIN_PLUGIN_TYPE_BUT_REGISTRY_EXPECTS":
    "O tipo de plugin do plugin baixado não corresponde ao que o registro espera.",
  "error.reason.PLUGIN_DOWNLOADED_PLUGIN_PROVIDER_TYPE_BUT_REGISTRY_EXPECTS":
    "O tipo de provedor do plugin baixado não corresponde ao que o registro espera.",
  "error.reason.PLUGIN_DOWNLOADED_PLUGIN_SDK_VERSION_BUT_SELECTED_RELEASE":
    "A versão do SDK do plugin baixado não corresponde ao lançamento selecionado.",
  "error.reason.PLUGIN_DOWNLOADED_PLUGIN_VERSION_BUT_SELECTED_RELEASE":
    "A versão do plugin baixado não corresponde ao lançamento selecionado.",
  "error.reason.PLUGIN_FIELD_REQUIRED": "Um campo obrigatório está vazio.",
  "error.reason.PLUGIN_GITHUB_OWNER_REQUIRED": "O dono no GitHub está ausente.",
  "error.reason.PLUGIN_GITHUB_REPOSITORY_INVALID":
    "O repositório do GitHub deve incluir o dono e o repositório.",
  "error.reason.PLUGIN_GITHUB_REPOSITORY_URL_INVALID":
    "URL de repositório do GitHub inválida.",
  "error.reason.PLUGIN_GITHUB_REPO_NAME_REQUIRED":
    "O nome do repositório no GitHub está ausente.",
  "error.reason.PLUGIN_ID_PLUGIN_CATALOG_DUPLICATED":
    "O catálogo de plugins lista o mesmo ID de plugin mais de uma vez.",
  "error.reason.PLUGIN_INDEXER_HOST_FORBIDDEN":
    "O host do indexador não é permitido nesta instância.",
  "error.reason.PLUGIN_INSTALLED_PACK_VERSION_INVALID":
    "Versão do pacote instalado inválida.",
  "error.reason.PLUGIN_INSTALLED_PLUGIN_SETTINGS_DESCRIPTOR_UNAVAILABLE":
    "O descritor de configurações do plugin instalado não está disponível.",
  "error.reason.PLUGIN_INSTALLED_VERSION_INVALID":
    "A versão instalada é inválida.",
  "error.reason.PLUGIN_INVALID_PERSISTED_DESCRIPTOR_JSON":
    "O descritor armazenado do plugin é inválido.",
  "error.reason.PLUGIN_LIST_LINKED_ACCOUNT_REQUIRED":
    "O provedor de listas lê somente as listas do próprio membro e precisa da conta vinculada desse membro.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_CATALOG_NOT_UTF_8":
    "O catálogo de plugins manual não está em UTF-8.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_CATALOG_SOURCE_MISSING_GITHUB_REPO":
    "A fonte do catálogo de plugins manual não tem o repositório do GitHub.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_MISSING_SOURCE_REPO":
    "O plugin manual não tem o repositório de origem.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_REPOSITORIES_INVALID":
    "Repositórios de plugins manuais devem estar hospedados em github.com.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_REPO_MUST_PUBLISH_EXACTLY_ONE_PLUGIN_ENTRY":
    "Um repositório de plugin manual deve publicar exatamente uma entrada de plugin.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_REPO_NO_SDK_COMPATIBLE_RELEASE":
    "O repositório do plugin manual não tem um lançamento compatível com o SDK.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_REPO_PUBLISHED_PLUGIN_SOURCE_REPO":
    "O repositório do plugin manual publicou um plugin de outro repositório de origem.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_UPLOAD_FILE_NAME_REQUIRED":
    "O nome do arquivo do envio de plugin manual é obrigatório.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_UPLOAD_INVALID":
    "O envio de plugin manual deve ser um arquivo .wasm ou .wasm.zst.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_UPLOAD_PAYLOAD_INVALID":
    "O conteúdo do envio de plugin manual não é base64 válido.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_UPLOAD_REQUIRES_EXPLICIT_RISK_ACKNOWLEDGEMENT":
    "O envio de plugin manual exige a confirmação explícita do risco.",
  "error.reason.PLUGIN_MISSING_PERSISTED_DESCRIPTOR_JSON":
    "O plugin não tem o descritor armazenado.",
  "error.reason.PLUGIN_MISSING_PERSISTED_WASM_DIGEST_ALGORITHM":
    "O plugin não tem o algoritmo do digest WASM armazenado.",
  "error.reason.PLUGIN_MISSING_PERSISTED_WASM_DIGEST_VALUE":
    "O plugin não tem o valor do digest WASM armazenado.",
  "error.reason.PLUGIN_MISSING_PERSISTED_WASM_PAYLOAD":
    "O plugin não tem o conteúdo WASM armazenado.",
  "error.reason.PLUGIN_MISSING_USABLE_BLAKE3_DIGEST":
    "O artefato do plugin não tem um digest blake3 utilizável.",
  "error.reason.PLUGIN_MUST_USE_SUPPORTED_ALGORITHM_HEX_DIGEST":
    "Um digest deve usar um formato <algorithm>:<hex> compatível.",
  "error.reason.PLUGIN_NETWORK_ENDPOINT_RESOLUTION_FAILED":
    "Não foi possível resolver os endpoints configurados do indexador.",
  "error.reason.PLUGIN_NEWZNAB_PROFILE_INVALID":
    "O perfil de provedor Newznab selecionado é inválido.",
  "error.reason.PLUGIN_NOT_AVAILABLE_PLUGIN_CATALOG_NOT_FOUND":
    "Este plugin não está disponível no catálogo de plugins.",
  "error.reason.PLUGIN_NO_LONGER_HOST_COMPATIBLE_RELEASE_SCRYER_VERSION":
    "O plugin não tem mais um lançamento compatível com esta versão do Scryer.",
  "error.reason.PLUGIN_NO_LONGER_INSTALLED_NOT_FOUND":
    "Este plugin não está mais instalado.",
  "error.reason.PLUGIN_OFFICIAL_NZBGEEK_PLUGIN_NOT_AVAILABLE_BUILTIN_MIGRATION_NOT_FOUND":
    "O plugin oficial do NZBgeek não está disponível para a migração do indexador integrado.",
  "error.reason.PLUGIN_PAYLOAD_EXCEEDS_MAXIMUM_SIZE_BYTES":
    "O conteúdo excede o tamanho máximo.",
  "error.reason.PLUGIN_PAYLOAD_TOO_LARGE_VALIDATE_DECOMPRESSED_SIZE":
    "O conteúdo é grande demais para validar o tamanho descompactado.",
  "error.reason.PLUGIN_PROVIDER_TYPE_RESERVED_FIRST_PARTY_CODE":
    "Este tipo de provedor é reservado para código próprio.",
  "error.reason.PLUGIN_PROXY_CONFIGURATION_NOT_FOUND":
    "A configuração de proxy não foi encontrada.",
  "error.reason.PLUGIN_PROXY_DISABLED_DOWNLOAD_CLIENT":
    "O proxy está desativado para este cliente de download.",
  "error.reason.PLUGIN_RELEASE_ARTIFACT_BYTES_OUT_OF_RANGE":
    "O tamanho de um artefato de lançamento de plugin deve ser maior que zero.",
  "error.reason.PLUGIN_RELEASE_ARTIFACT_INVALID":
    "Um artefato de lançamento de plugin deve incluir wasm_digests.",
  "error.reason.PLUGIN_RELEASE_DUPLICATE_ARTIFACT_VARIANT_ENCODING_ROWS":
    "Um lançamento de plugin tem linhas duplicadas de variante e codificação de artefato.",
  "error.reason.PLUGIN_RELEASE_INVALID_MAX_SCRYER_VERSION":
    "Um lançamento de plugin tem um max_scryer_version inválido.",
  "error.reason.PLUGIN_RELEASE_INVALID_MIN_SCRYER_VERSION":
    "Um lançamento de plugin tem um min_scryer_version inválido.",
  "error.reason.PLUGIN_RELEASE_MIN_SCRYER_VERSION_GREATER_MAX_SCRYER_VERSION":
    "Um lançamento de plugin tem um min_scryer_version maior que o max_scryer_version.",
  "error.reason.PLUGIN_RELEASE_OUT_OF_RANGE":
    "Um lançamento deve incluir pelo menos um artefato.",
  "error.reason.PLUGIN_RELEASE_VERSION_INVALID":
    "A versão do lançamento do plugin é inválida.",
  "error.reason.PLUGIN_RELEASE_VERSION_PLUGIN_DUPLICATED":
    "Um plugin lista a mesma versão de lançamento mais de uma vez.",
  "error.reason.PLUGIN_REQUESTS_HOST_PROCESS_CAPABILITY_WHICH_RESERVED_OFFICIAL_PLUGINS":
    "O plugin solicita a capacidade host-process, que é reservada para plugins oficiais.",
  "error.reason.PLUGIN_REQUIRED_PLUGIN_SETTING_REQUIRED":
    "Uma configuração obrigatória do plugin está ausente.",
  "error.reason.PLUGIN_RESOURCE_NOT_FOUND": "Este plugin não está instalado.",
  "error.reason.PLUGIN_RULE_PACK_CATALOG_CHANGED_DURING_DOWNLOAD":
    "O catálogo de pacotes de regras mudou durante o download.",
  "error.reason.PLUGIN_RULE_PACK_CONTAINS_DUPLICATE_RULE_ID":
    "O pacote de regras contém um ID de regra duplicado.",
  "error.reason.PLUGIN_RULE_PACK_CONTAINS_NO_RULES":
    "O pacote de regras não contém regras.",
  "error.reason.PLUGIN_RULE_PACK_CONTAINS_RULE_REQUIRED_FIELDS_MISSING":
    "O pacote de regras contém uma regra com campos obrigatórios ausentes.",
  "error.reason.PLUGIN_RULE_PACK_DOES_NOT_MATCH_CATALOG_ID_VERSION":
    "O pacote de regras não corresponde ao ID e à versão do catálogo.",
  "error.reason.PLUGIN_RULE_PACK_EMPTY":
    "O pacote de regras tem um campo obrigatório vazio.",
  "error.reason.PLUGIN_RULE_PACK_ID_PLUGIN_CATALOG_DUPLICATED":
    "O catálogo de plugins lista o mesmo ID de pacote de regras mais de uma vez.",
  "error.reason.PLUGIN_RULE_PACK_INVALID_MIN_SCRYER_VERSION":
    "Um pacote de regras tem um min_scryer_version inválido.",
  "error.reason.PLUGIN_RULE_PACK_NOT_FOUND":
    "O pacote de regras não foi encontrado.",
  "error.reason.PLUGIN_RULE_PACK_NO_COMPATIBLE_ARTIFACT":
    "O pacote de regras não tem um artefato compatível.",
  "error.reason.PLUGIN_RULE_PACK_RELEASE_INVALID":
    "Um lançamento de pacote de regras deve incluir rule_pack_digests.",
  "error.reason.PLUGIN_RULE_PACK_RELEASE_VERSION_DUPLICATED":
    "Um pacote de regras lista a mesma versão de lançamento mais de uma vez.",
  "error.reason.PLUGIN_RULE_PACK_SELECTED_ARTIFACT_UNSUPPORTED_ENCODING":
    "O artefato selecionado do pacote de regras tem uma codificação não compatível.",
  "error.reason.PLUGIN_RULE_PACK_USES_UNSUPPORTED_SCHEMA_VERSION":
    "O pacote de regras usa uma versão de esquema não compatível.",
  "error.reason.PLUGIN_SDK_CONSTRAINT_PLUGIN_INVALID":
    "Um plugin tem um sdk_constraint inválido.",
  "error.reason.PLUGIN_SELECTED_ARTIFACT_BYTES_MISMATCH":
    "O artefato selecionado do plugin não tem o tamanho indicado no catálogo.",
  "error.reason.PLUGIN_SELECTED_ARTIFACT_TOO_LARGE_VALIDATE_BYTES":
    "O artefato selecionado do plugin é grande demais para ser validado.",
  "error.reason.PLUGIN_SELECTED_ARTIFACT_UNSUPPORTED_ENCODING":
    "O artefato selecionado do plugin tem uma codificação não compatível.",
  "error.reason.PLUGIN_SETTING_UNKNOWN": "Configuração de plugin desconhecida.",
  "error.reason.PLUGIN_SETTING_VALUE_INVALID":
    "Valor de configuração de plugin inválido.",
  "error.reason.PLUGIN_SIGNATURE_VERIFICATION_NOT_COMPILED_INTO_TARGET":
    "A verificação de assinatura de plugins não foi compilada para esta plataforma.",
  "error.reason.PLUGIN_SIGNER_REPO_DOES_NOT_MATCH_SOURCE_REPO":
    "O repositório do assinante do plugin não corresponde ao repositório de origem.",
  "error.reason.PLUGIN_SUBTITLE_CONFIG_NOT_OBJECT":
    "As configurações do provedor de legendas devem ser um objeto JSON.",
  "error.reason.PLUGIN_SUBTITLE_HOST_BINDING_REQUIRED":
    "Falta um vínculo de host obrigatório no provedor de legendas.",
  "error.reason.PLUGIN_SUBTITLE_INPUT_FILENAME_REQUIRED":
    "O caminho de entrada da legenda deve indicar um arquivo.",
  "error.reason.PLUGIN_SUBTITLE_INPUT_TOO_LARGE":
    "A entrada da legenda excede o limite de tamanho.",
  "error.reason.PLUGIN_SUBTITLE_INPUT_TOO_LONG":
    "A entrada da legenda excede o limite de duração.",
  "error.reason.PLUGIN_SUBTITLE_SYNC_FILENAME_REQUIRED":
    "O caminho de sincronização da legenda deve indicar um arquivo.",
  "error.reason.PLUGIN_SUBTITLE_SYNC_OUTPUT_NOT_FILE":
    "A saída do plugin de sincronização de legendas não é um arquivo comum.",
  "error.reason.PLUGIN_SUBTITLE_SYNC_OUTPUT_OUTSIDE_DIRECTORY":
    "A saída do plugin de sincronização de legendas sai do diretório de saída.",
  "error.reason.PLUGIN_SUBTITLE_SYNC_OUTPUT_PATH_MISMATCH":
    "O plugin de sincronização de legendas retornou um caminho de saída inesperado.",
  "error.reason.PLUGIN_SUBTITLE_SYNC_OUTPUT_TOO_LARGE":
    "A saída da sincronização de legendas excede o limite de tamanho.",
  "error.reason.PLUGIN_TEST_CONNECTION_UNSUPPORTED":
    "O teste de conexão não é compatível com este tipo de cliente.",
  "error.reason.PLUGIN_TYPE_BUILT_PREPARATION_UNSUPPORTED":
    "Este tipo de plugin não é compatível com a preparação integrada.",
  "error.reason.PLUGIN_TYPE_BUILT_RESTORE_UNSUPPORTED":
    "Este tipo de plugin não é compatível com a restauração integrada.",
  "error.reason.PLUGIN_TYPE_RUNTIME_REMOVAL_UNSUPPORTED":
    "Este tipo de plugin não é compatível com a remoção em tempo de execução.",
  "error.reason.PLUGIN_TYPE_RUNTIME_UPSERT_UNSUPPORTED":
    "Este tipo de plugin não é compatível com instalação ou atualização em tempo de execução.",
  "error.reason.PLUGIN_URL_INVALID":
    "A URL é inválida; ela deve usar http ou https.",
  "error.reason.PLUGIN_USES_UNSUPPORTED_DIGEST_ALGORITHM":
    "O digest usa um algoritmo não compatível.",
  "error.reason.PLUGIN_WASM_ARTIFACT_TOO_LARGE":
    "O artefato WASM do plugin excede o limite de 128 MiB.",
  "error.reason.PLUGIN_ZSTD_COMPRESSION_NOT_COMPILED_INTO_TARGET":
    "A compressão zstd de plugins não foi compilada para esta plataforma.",
  "error.reason.PLUGIN_ZSTD_DECOMPRESSION_NOT_COMPILED_INTO_TARGET":
    "A descompressão zstd de plugins não foi compilada para esta plataforma.",
  "error.reason.PORTS_ARTIFACT_DOWNLOAD_UNSUPPORTED":
    "Este cliente não é compatível com o download de artefatos.",
  "error.reason.PORTS_CACHED_JPEG_ENCODING_UNAVAILABLE":
    "A codificação de JPEG em cache não está disponível.",
  "error.reason.PORTS_CATEGORY_OUT_OF_RANGE":
    "A categoria deve ter no máximo 255 bytes, sem caracteres de controle.",
  "error.reason.PORTS_CLIENT_ROUTING_DISCOVERY_UNSUPPORTED":
    "A descoberta de roteamento do cliente não é compatível.",
  "error.reason.PORTS_DISC_TITLE_SELECTION_UNSUPPORTED_ANALYZER":
    "Este analisador não é compatível com a seleção de títulos de disco.",
  "error.reason.PORTS_INDEXER_CONFIGURATION_NOT_FOUND":
    "A configuração do indexador não foi encontrada.",
  "error.reason.PORTS_INDEXER_SETTINGS_CHANGED_DURING_VALIDATION":
    "As configurações do indexador mudaram durante a validação; recarregue e tente novamente.",
  "error.reason.PORTS_MULTIPLE_TITLES_FOUND_SLUG_LOOKUP":
    "Vários títulos encontrados na busca pelo slug.",
  "error.reason.PORTS_SELECT_DOWNLOAD_CLIENT":
    "Selecione um cliente de download.",
  "error.reason.PORTS_STRUCTURAL_DIAGNOSTICS_UNSUPPORTED_ANALYZER":
    "Este analisador não é compatível com diagnósticos estruturais.",
  "error.reason.QUALITY_FILE_NOT_FOUND":
    "O arquivo selecionado não foi encontrado.",
  "error.reason.QUALITY_FILE_SCORE_EVALUATION_FAILED":
    "A avaliação da pontuação do arquivo falhou; a avaliação anterior foi mantida.",
  "error.reason.QUALITY_FILE_SCORING_INPUTS_CHANGED":
    "Os dados de pontuação do arquivo mudaram; atualize novamente.",
  "error.reason.QUALITY_MEDIA_FILE_NOT_FOUND":
    "O arquivo de mídia não foi encontrado.",
  "error.reason.QUALITY_MEDIA_TITLE_NOT_FOUND":
    "O título de mídia não foi encontrado.",
  "error.reason.QUALITY_SCORE_REFRESH_BELONGS_ANOTHER_USER":
    "A atualização de pontuação pertence a outro usuário.",
  "error.reason.QUALITY_SCORE_REFRESH_QUEUE_FULL":
    "A fila de atualização de pontuações está cheia.",
  "error.reason.QUALITY_SCORE_REFRESH_USER_NO_LONGER_EXISTS":
    "O usuário da atualização de pontuação não existe mais.",
  "error.reason.QUALITY_SEASON_NOT_FOUND":
    "A temporada selecionada não foi encontrada.",
  "error.reason.QUALITY_SELECT_BETWEEN_1_1000_FILES_SEASONS_TITLES":
    "Selecione entre 1 e 1000 arquivos, temporadas ou títulos.",
  "error.reason.QUALITY_TITLE_NOT_FOUND":
    "O título selecionado não foi encontrado.",
  "error.reason.RELEASE_TOKEN_EXPIRED":
    "Os resultados da busca expiraram. Busque novamente.",
  "error.reason.RELEASE_TOKEN_INVALID":
    "Não foi possível verificar a seleção do lançamento. Busque novamente.",
  "error.reason.REQUEST_RULE_ENGINE_BUILD_FAILED":
    "Falha ao montar o mecanismo de regras de solicitação.",
  "error.reason.REQUEST_RULE_FIELD_REQUIRED":
    "Um campo obrigatório está vazio.",
  "error.reason.REQUEST_RULE_LEASE_OUT_OF_RANGE":
    "Uma concessão deve ser de 1 a 3650 dias (dez anos), ou para sempre.",
  "error.reason.REQUEST_RULE_LIBRARY_FACET_MISMATCH":
    "O tipo de mídia da biblioteca não corresponde ao tipo de mídia solicitado.",
  "error.reason.REQUEST_RULE_LIBRARY_NOT_FOUND":
    "A biblioteca não foi encontrada.",
  "error.reason.REQUEST_RULE_DECISION_READ_FORBIDDEN":
    "Você não pode ler a decisão desta solicitação.",
  "error.reason.REQUEST_RULE_MEDIA_REQUESTS_INVALID":
    "Solicitações de mídia devem incluir identificadores externos do SMG.",
  "error.reason.REQUEST_RULE_MEDIA_REQUEST_ID_REQUIRED":
    "O ID da solicitação de mídia é obrigatório.",
  "error.reason.REQUEST_RULE_MEDIA_REQUEST_NOT_FOUND":
    "A solicitação de mídia não foi encontrada.",
  "error.reason.REQUEST_RULE_PERSON_TARGETING_PERMISSION_REQUIRED":
    "Esta regra lê dados sobre pessoas específicas, então salvá-la exige permissão para gerenciar permissões. Peça a um administrador que a salve ou reescreva a regra sem esses dados.",
  "error.reason.REQUEST_RULE_TAG_LIMIT_EXCEEDED":
    "Uma solicitação pode ter no máximo 16 tags.",
  "error.reason.REQUEST_RULE_RULE_EVALUATION_FAILED":
    "A avaliação da regra falhou.",
  "error.reason.REQUEST_RULE_COMPILE_FAILED": "A compilação da regra falhou.",
  "error.reason.REQUEST_RULE_RULE_VALIDATION_FAILED":
    "A validação da regra falhou.",
  "error.reason.REQUEST_RULE_SAMPLE_LIBRARY_NOT_FOUND":
    "A biblioteca de exemplo não foi encontrada.",
  "error.reason.REQUEST_RULE_SAMPLE_REQUESTER_NOT_FOUND":
    "O solicitante de exemplo não foi encontrado.",
  "error.reason.REQUEST_RULE_SET_NOT_FOUND":
    "O conjunto de regras de solicitação não foi encontrado.",
  "error.reason.REQUEST_RULE_TAG_TOO_LONG":
    "Uma tag pode ter no máximo 64 caracteres.",
  "error.reason.REQUEST_RULE_TAG_CONTAINS_UNSUPPORTED_CHARACTER":
    "Uma tag contém um caractere não compatível; use letras, dígitos, '.', '_', '-' ou espaços.",
  "error.reason.REQUEST_RULE_TAG_REQUIRED": "A tag não pode ficar vazia.",
  "error.reason.REQUEST_RULE_TAG_USES_RESERVED_PREFIX":
    "Uma tag não pode começar com o prefixo reservado 'scryer:'.",
  "error.reason.RULE_AUTOMATIC_RULE_PACK_UPDATES_REQUIRE_STABLE_PATCH_INSTALLED_MAJOR_MINOR":
    "Atualizações automáticas de pacotes de regras exigem um patch estável na versão major/minor instalada.",
  "error.reason.RULE_BUNDLED_RULE_PACK_INSTALLATION_CONFLICTED_ANOTHER_CHANGE":
    "A instalação do pacote de regras incluído entrou em conflito com outra alteração.",
  "error.reason.RULE_BUNDLED_TRASH_PACK_CONTAINS_NO_TEMPLATES":
    "O pacote TRaSH incluído não contém modelos.",
  "error.reason.RULE_BUNDLED_TRASH_PACK_INVALID":
    "Pacote TRaSH incluído inválido.",
  "error.reason.RULE_BUNDLED_TRASH_PACK_UNSUPPORTED_IDENTITY_SCHEMA":
    "O pacote TRaSH incluído tem uma identidade ou um esquema não compatível.",
  "error.reason.RULE_CANNOT_ADOPT_DUPLICATE_LEGACY_LOCALE_RULES":
    "Não é possível adotar regras de localidade legadas duplicadas para este modelo.",
  "error.reason.RULE_COPYING_TRACKED_RULE_REQUIRES_DISABLING_SOURCE":
    "Copiar uma regra acompanhada exige desativar a origem.",
  "error.reason.RULE_COPY_DISABLES_SOURCE_REQUIRES_COPY_SOURCE_RULE_SET":
    "Desativar a regra original exige uma regra da qual copiar.",
  "error.reason.RULE_ENABLED_TEMPLATES_INVALID":
    "Os modelos ativados devem ser membros únicos do pacote selecionado.",
  "error.reason.RULE_EPISODE_CANNOT_SELECTED_WHEN_TESTING_MOVIE_RULE":
    "Não é possível selecionar um episódio ao testar uma regra de filme.",
  "error.reason.RULE_EPISODE_DOES_NOT_BELONG_TITLE":
    "O episódio não pertence a este título.",
  "error.reason.RULE_EPISODE_NOT_FOUND": "O episódio não foi encontrado.",
  "error.reason.RULE_EPISODE_REQUIRED_WHEN_TESTING_SERIES_ANIME_RULE":
    "É necessário um episódio ao testar uma regra de série ou anime.",
  "error.reason.RULE_FAILED_BUILD_RULES_ENGINE":
    "Falha ao montar o mecanismo de regras.",
  "error.reason.RULE_INDEXER_LANGUAGES_TOO_LARGE_SCORING_PREVIEW":
    "Os idiomas do indexador são grandes demais para uma prévia de pontuação.",
  "error.reason.RULE_INPUT_RETIRED":
    "A regra usa um campo de entrada descontinuado.",
  "error.reason.RULE_MANAGED_CONVENIENCE_SETTING":
    "Esta regra é gerenciada por uma configuração de conveniência. Altere a configuração em vez de editar a regra diretamente.",
  "error.reason.RULE_MANAGED_LOCALE_FILTER_FORBIDDEN":
    "Pacotes de localidade gerenciados do TRaSH Guides usam a política de localidade predefinida e não podem ser filtrados.",
  "error.reason.RULE_MANAGED_TRACKED_RULES_INVALID":
    "Regras gerenciadas ou acompanhadas devem ser copiadas antes da edição.",
  "error.reason.RULE_MEDIA_FILE_DOES_NOT_COVER_EPISODE":
    "O arquivo de mídia não cobre este episódio.",
  "error.reason.RULE_MEDIA_FILE_NOT_FOUND":
    "Este arquivo de mídia não foi encontrado no título.",
  "error.reason.RULE_ONLY_ONE_ENABLED_RULE_MAY_USE_EXCLUSIVE_GROUP":
    "Somente uma regra ativada pode usar um grupo exclusivo.",
  "error.reason.RULE_PACK_ALREADY_INSTALLED":
    "Este pacote de regras já está instalado.",
  "error.reason.RULE_PACK_FACET_INVALID":
    "O tipo de mídia do pacote de regras é inválido.",
  "error.reason.RULE_PACK_INSTALLATION_CONFLICTED_ANOTHER_CHANGE":
    "A instalação do pacote de regras entrou em conflito com outra alteração.",
  "error.reason.RULE_PACK_PRIORITY_TEMPLATE_ID_DUPLICATED":
    "ID de modelo de prioridade do pacote de regras duplicado.",
  "error.reason.RULE_PACK_SETTINGS_REFERENCE_UNKNOWN_REMOVED_TEMPLATE":
    "As configurações do pacote de regras referenciam um modelo desconhecido ou removido.",
  "error.reason.RULE_PACK_TEMPLATE_ID_DUPLICATED":
    "ID de modelo do pacote de regras duplicado.",
  "error.reason.RULE_PACK_UPDATE_INVALID":
    "A atualização do pacote de regras deve ser uma versão mais recente.",
  "error.reason.RULE_PACK_UP_TO_DATE": "O pacote de regras já está atualizado.",
  "error.reason.RULE_PACK_VERSION_DIGEST_DID_NOT_MATCH_VERIFIED_CATALOG_RELEASE":
    "A versão ou o digest do pacote de regras não correspondeu ao lançamento verificado do catálogo.",
  "error.reason.RULE_PREVIEW_CANNOT_EDIT_COPY_RULE_SAME_TIME":
    "Uma prévia não pode editar e copiar uma regra ao mesmo tempo.",
  "error.reason.RULE_PREVIEW_REQUIRES_EITHER_DRAFT_SAVED_RULE_SET":
    "Uma prévia exige um rascunho ou um conjunto de regras salvo.",
  "error.reason.RULE_PUBLISHED_INVALID":
    "A data de publicação deve ser um carimbo de data/hora RFC 2822 ou RFC 3339.",
  "error.reason.RULE_RELEASE_NAME_TOO_LARGE_SCORING_PREVIEW":
    "O nome do lançamento é grande demais para uma prévia de pontuação.",
  "error.reason.RULE_RULES_PACK_CANNOT_COPIED":
    "As regras deste pacote não podem ser copiadas.",
  "error.reason.RULE_SET_FIELD_REQUIRED":
    "Informe pelo menos um campo do conjunto de regras.",
  "error.reason.RULE_SET_NOT_FOUND": "O conjunto de regras não foi encontrado.",
  "error.reason.RULE_SET_NOT_TRACKED_RULE_PACK":
    "O conjunto de regras não é acompanhado por um pacote de regras.",
  "error.reason.RULE_SIZE_BYTES_CANNOT_NEGATIVE":
    "O tamanho em bytes não pode ser negativo.",
  "error.reason.RULE_SOURCE_INVALID": "O código-fonte da regra é inválido.",
  "error.reason.RULE_SOURCE_USES_RETIRED_FIELDS":
    "O código-fonte da regra usa campos descontinuados.",
  "error.reason.RULE_STORED_MEDIA_FILE_SCORED_OWN_SIZE_LISTING_FACTS":
    "Um arquivo de mídia armazenado é pontuado pelo próprio tamanho e pelos dados da listagem; entradas de tamanho e de listagem se aplicam somente a um nome de lançamento.",
  "error.reason.RULE_TAG_FILTER_ONLY_APPLIES_MANAGED_RULE_SETS":
    "Um filtro de tags só se aplica a conjuntos de regras gerenciados.",
  "error.reason.RULE_TARGETS_PERSON":
    "Regras de solicitação não podem ter uma pessoa como alvo.",
  "error.reason.RULE_TESTING_SAVED_RULE_CANNOT_INCLUDE_DRAFT_EDIT_COPY_CONTEXT":
    "O teste de uma regra salva não pode incluir um contexto de rascunho, edição ou cópia.",
  "error.reason.RULE_TEST_EITHER_RELEASE_NAME_STORED_MEDIA_FILE_NOT_BOTH":
    "Teste um nome de lançamento ou um arquivo de mídia armazenado, não os dois.",
  "error.reason.RULE_TITLE_EITHER_RELEASE_NAME_STORED_MEDIA_FILE_REQUIRED":
    "São obrigatórios o título e um nome de lançamento ou um arquivo de mídia armazenado.",
  "error.reason.RULE_TITLE_REQUIRED": "Um título é obrigatório.",
  "error.reason.RULE_TRACKED_COMMUNITY_PACK":
    "Esta regra é acompanhada por um pacote da comunidade. Altere as configurações dela pelo pacote acompanhado para que as revisões de participação continuem atômicas, ou copie-a para personalizar o conteúdo.",
  "error.reason.RULE_TRACKED_RULE_PACK_AUTOMATIC_UPDATES_DISABLED":
    "As atualizações automáticas do pacote de regras acompanhado estão desativadas.",
  "error.reason.RULE_TRACKED_RULE_PACK_CHANGED":
    "O pacote de regras acompanhado mudou; recarregue e tente novamente.",
  "error.reason.RULE_TRACKED_RULE_PACK_NOT_FOUND":
    "O pacote de regras acompanhado não foi encontrado.",
  "error.reason.RULE_TRACKED_RULE_REQUIRED":
    "Uma regra acompanhada está ausente.",
  "error.reason.RULE_VALIDATION_ERROR": "Erro de validação da regra.",
  "error.reason.RULE_VALIDATION_FAILED": "A validação da regra falhou.",
  "error.reason.RULE_VERSION_INVALID":
    "A versão não é uma versão semântica válida.",
  "error.reason.RULE_VOTES_CANNOT_NEGATIVE":
    "Os votos não podem ser negativos.",
  "error.reason.SCRIPTS_SCHEDULE_INVALID":
    "O agendamento do script é inválido.",
  "error.reason.STANDBY_NOT_FOUND": "Este candidato salvo não existe mais.",
  "error.reason.STANDBY_NOT_AVAILABLE":
    "Este candidato salvo não está mais disponível. Atualize a lista e tente novamente.",
  "error.reason.STANDBY_NOT_QUEUEABLE":
    "O release salvo não pôde ser enfileirado. Ele continua disponível para nova tentativa.",
  "error.reason.STANDBY_RELEASE_BLOCKLISTED":
    "Este release está na lista de bloqueio do título. Remova-o da lista de bloqueio para enfileirá-lo.",
  "error.reason.STANDBY_ALREADY_ACTIVE":
    "Este release já está na fila de downloads.",
  "error.reason.STANDBY_TITLE_BUSY":
    "Outra busca ou ação de fila está em andamento neste título. Tente novamente quando terminar.",
  "error.reason.SECURITY_ACCOUNT_NO_PASSWORD_SET":
    "A conta não tem senha definida.",
  "error.reason.SECURITY_ACTOR_CAPABILITY_CLAIM_UNKNOWN":
    "Declaração de capacidade do ator desconhecida.",
  "error.reason.SECURITY_ADMIN_DISABLED_SCRYER_DISABLE_DEFAULT_ADMIN":
    "O usuário admin está desativado por SCRYER_DISABLE_DEFAULT_ADMIN; remova essa configuração e reinicie antes de usar o administrador padrão.",
  "error.reason.SECURITY_ADMIN_PASSWORD_REQUIRED":
    "A senha do administrador é obrigatória.",
  "error.reason.SECURITY_ADMIN_RESET_PASSWORD_REQUIRED":
    "SCRYER_ADMIN_PASSWORD_RESET exige SCRYER_ADMIN_PASSWORD ou SCRYER_ADMIN_PASSWORD_FILE.",
  "error.reason.SECURITY_ADMIN_USERNAME_REQUIRED":
    "O nome de usuário do administrador é obrigatório.",
  "error.reason.SECURITY_ALTERNATIVE_LOCAL_ADMIN_REQUIRED":
    "SCRYER_DISABLE_DEFAULT_ADMIN exige outro administrador completo local ativado com uma senha utilizável.",
  "error.reason.SECURITY_ANONYMOUS_RESERVED_AUTHLESS_AUDIT_ATTRIBUTION":
    "Anonymous é reservado para a atribuição de auditoria sem autenticação.",
  "error.reason.SECURITY_AUTHENTICATION_SESSION_INVALIDATED":
    "A sessão de autenticação foi invalidada.",
  "error.reason.SECURITY_BACKUP_BUNDLE_ENCRYPTED_REQUIRES_PASSWORD":
    "Este pacote de backup está criptografado e exige uma senha.",
  "error.reason.SECURITY_BACKUP_BUNDLE_ENTRY_TYPE_UNSUPPORTED":
    "Este backup contém algo além de arquivos e pastas, então não pode ser restaurado.",
  "error.reason.SECURITY_BACKUP_BUNDLE_INVALID":
    "O pacote de backup é inválido.",
  "error.reason.SECURITY_BACKUP_BUNDLE_NOT_FOUND":
    "O pacote de backup não foi encontrado.",
  "error.reason.SECURITY_BACKUP_BUNDLE_SCRATCH_SPACE_LOW":
    "Não há espaço livre em disco suficiente para descompactar este backup para a restauração.",
  "error.reason.SECURITY_BACKUP_BUNDLE_STILL_BEING_CREATED":
    "O pacote de backup ainda está sendo criado.",
  "error.reason.SECURITY_BACKUP_BUNDLE_TABLE_SET_DOES_NOT_MATCH_CURRENT_RESTORE_CATALOG":
    "As tabelas do backup não correspondem ao que esta versão do Scryer consegue restaurar.",
  "error.reason.SECURITY_BACKUP_BUNDLE_TOO_MANY_ENTRIES":
    "Este backup contém mais entradas do que um backup do Scryer tem, então não pode ser restaurado.",
  "error.reason.SECURITY_BACKUP_CHECKSUM_MANIFEST_INCOMPLETE":
    "O manifesto de checksums do backup está incompleto.",
  "error.reason.SECURITY_BACKUP_CHECKSUM_MISMATCH":
    "Um checksum do backup não corresponde.",
  "error.reason.SECURITY_BACKUP_CREATION_FAILED":
    "Não foi possível criar o backup.",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_SUBJECT_UNKNOWN":
    "Titular do download do backup desconhecido.",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_TOKEN_FILENAME_DOES_NOT_MATCH_REQUEST":
    "O nome de arquivo do token de download do backup não corresponde à solicitação.",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_TOKEN_INVALID":
    "Token de download do backup inválido.",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_TOKEN_KIND_INVALID":
    "Tipo de token de download do backup inválido.",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_TOKEN_SUBJECT_DOES_NOT_MATCH_ACTOR":
    "O titular do token de download do backup não corresponde ao ator.",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_TOKEN_SUBJECT_EMPTY":
    "O titular do token de download do backup está vazio.",
  "error.reason.SECURITY_BACKUP_ENCRYPTION_METADATA_INVALID":
    "Os metadados de criptografia do backup são inválidos.",
  "error.reason.SECURITY_BACKUP_EXPORT_REQUIRES_CONFIGURED_ENCRYPTION_MASTER_KEY":
    "A exportação de backup exige uma chave mestra de criptografia configurada.",
  "error.reason.SECURITY_BACKUP_EXPORT_REQUIRES_NON_EMPTY_PASSWORD":
    "A exportação de backup exige uma senha não vazia.",
  "error.reason.SECURITY_BACKUP_FILENAME_INVALID":
    "Nome de arquivo de backup inválido.",
  "error.reason.SECURITY_BACKUP_FORMAT_VERSION_UNSUPPORTED":
    "Esta versão de formato de backup não é compatível.",
  "error.reason.SECURITY_BACKUP_MANIFEST_INVALID":
    "O manifesto do backup é inválido.",
  "error.reason.SECURITY_BACKUP_MANIFEST_MISSING":
    "O manifesto do backup está ausente.",
  "error.reason.SECURITY_BACKUP_METADATA_NOT_FOUND":
    "Os metadados do backup não foram encontrados.",
  "error.reason.SECURITY_BACKUP_PART_PATH_ESCAPES_BUNDLE_ROOT":
    "O caminho de uma parte do backup sai da raiz do pacote.",
  "error.reason.SECURITY_BACKUP_PART_PATH_INVALID":
    "O caminho de uma parte do backup deve ser um arquivo comum.",
  "error.reason.SECURITY_BACKUP_PART_PATH_UNREADABLE":
    "O caminho de uma parte do backup não pode ser lido.",
  "error.reason.SECURITY_BACKUP_PASSWORD_REQUIRED_FULL_BACKUPS":
    "A senha do backup é obrigatória para backups completos.",
  "error.reason.SECURITY_BACKUP_SECRETS_PAYLOAD_INVALID":
    "O conteúdo de segredos do backup é inválido.",
  "error.reason.SECURITY_BACKUP_SECRETS_PAYLOAD_MISSING":
    "O conteúdo de segredos do backup está ausente.",
  "error.reason.SECURITY_BOOTSTRAP_ADMINISTRATOR_NO_USABLE_CREDENTIALS":
    "O administrador inicial não tem credenciais utilizáveis.",
  "error.reason.SECURITY_BOOTSTRAP_ADMIN_PASSWORD_REQUIRED":
    "Um novo administrador inicial exige SCRYER_ADMIN_PASSWORD ou SCRYER_ADMIN_PASSWORD_FILE.",
  "error.reason.SECURITY_CANNOT_CHANGE_LOGIN_STATUS_CURRENT_USER":
    "Não é possível alterar o status de login do usuário atual.",
  "error.reason.SECURITY_CANNOT_CREATE_ADMIN_WHILE_SCRYER_DISABLE_DEFAULT_ADMIN_TRUE":
    "Não é possível criar o usuário admin enquanto SCRYER_DISABLE_DEFAULT_ADMIN for true.",
  "error.reason.SECURITY_CANNOT_DELETE_CURRENT_USER":
    "Não é possível excluir o usuário atual.",
  "error.reason.SECURITY_CANNOT_DELETE_DEFAULT_ADMIN":
    "Não é possível excluir o administrador padrão; desative o login dele em vez disso.",
  "error.reason.SECURITY_CANNOT_DELETE_LAST_FULL_ADMINISTRATOR":
    "Não é possível excluir o último administrador completo.",
  "error.reason.SECURITY_CANNOT_DEMOTE_LAST_FULL_ADMINISTRATOR":
    "Não é possível rebaixar o último administrador completo.",
  "error.reason.SECURITY_CANNOT_DISABLE_ADMIN_WITHOUT_ANOTHER_USABLE_ADMINISTRATOR":
    "Não é possível desativar o usuário admin sem outro administrador utilizável.",
  "error.reason.SECURITY_CANNOT_DISABLE_LAST_USABLE_FULL_ADMINISTRATOR":
    "Não é possível desativar o último administrador completo utilizável.",
  "error.reason.SECURITY_CANNOT_PROVISION_SELECT_ADMIN_WHILE_SCRYER_DISABLE_DEFAULT_ADMIN_TRUE":
    "Não é possível provisionar nem selecionar o usuário admin enquanto SCRYER_DISABLE_DEFAULT_ADMIN for true.",
  "error.reason.SECURITY_CANNOT_REMOVE_OWN_USER_MANAGEMENT_PERMISSION_MANAGEMENT_ACCESS":
    "Não é possível remover seu próprio acesso ao gerenciamento de usuários ou de permissões.",
  "error.reason.SECURITY_CANNOT_RESET_OWN_AUTHENTICATION_FACTORS":
    "Não é possível redefinir seus próprios fatores de autenticação.",
  "error.reason.SECURITY_CANNOT_RESOLVE_BACKUP_DOWNLOAD_SIGNING_KEY_ACTOR":
    "Não é possível resolver a chave de assinatura de download de backup deste usuário.",
  "error.reason.SECURITY_CANNOT_RESOLVE_RELEASE_CANDIDATE_SIGNING_KEY_ACTOR":
    "Não é possível resolver a chave de assinatura de candidatos de lançamento deste usuário.",
  "error.reason.SECURITY_CONNECTION_DISABLED":
    "Esta conexão de login está desativada.",
  "error.reason.SECURITY_CONNECTION_NOT_CONFIGURED":
    "Esta conexão de login não está configurada para login externo.",
  "error.reason.SECURITY_COULD_NOT_ALLOCATE_SCRYER_USERNAME_EXTERNAL_ACCOUNT":
    "Não foi possível alocar um nome de usuário do Scryer para a conta externa.",
  "error.reason.SECURITY_CREDENTIALS_INVALID": "Credenciais inválidas.",
  "error.reason.SECURITY_CREDENTIALS_UNAVAILABLE": "Credenciais indisponíveis.",
  "error.reason.SECURITY_CURRENT_PASSWORD_INCORRECT":
    "A senha atual está incorreta.",
  "error.reason.SECURITY_CURRENT_PASSWORD_INVALID": "Senha atual inválida.",
  "error.reason.SECURITY_CURRENT_PASSWORD_REQUIRED":
    "A senha atual é obrigatória.",
  "error.reason.SECURITY_CURRENT_PASSWORD_REQUIRED_REAUTHENTICATION":
    "A senha atual é obrigatória para a reautenticação.",
  "error.reason.SECURITY_DISCOVERABLE_PASSKEY_CREDENTIAL_CHANGED_DURING_AUTHENTICATION":
    "A credencial de passkey detectável mudou durante a autenticação.",
  "error.reason.SECURITY_DISCOVERABLE_PASSKEY_CREDENTIAL_DOES_NOT_BELONG_RESOLVED_USER":
    "A credencial de passkey detectável não pertence ao usuário identificado.",
  "error.reason.SECURITY_DISCOVERABLE_PASSKEY_CREDENTIAL_NOT_FOUND":
    "A credencial de passkey detectável não foi encontrada.",
  "error.reason.SECURITY_EMBY_ACCOUNT_ALREADY_LINKED_INVITED":
    "A conta do Emby já está vinculada ou convidada.",
  "error.reason.SECURITY_EMBY_CONNECTION_NO_VERIFIED_SERVER_IDENTITY":
    "A conexão do Emby não tem uma identidade de servidor verificada.",
  "error.reason.SECURITY_EMBY_CONNECT_SIGN_DISABLED_CONNECTION":
    "O login com Emby Connect está desativado para esta conexão.",
  "error.reason.SECURITY_EMBY_INVITES_REQUIRE_SAVED_INTEGRATION_API_KEY":
    "Convites do Emby exigem uma chave de API de integração salva.",
  "error.reason.SECURITY_EMBY_INVITES_REQUIRE_SELECTING_EMBY_USER_PICKER":
    "Convites do Emby exigem selecionar um usuário do Emby no seletor.",
  "error.reason.SECURITY_EMBY_SIGN_FAILED": "O login com Emby falhou.",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_HEADER_TRUNCATED":
    "O cabeçalho do backup criptografado está truncado.",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_METADATA_HEADER_TRUNCATED":
    "O cabeçalho de metadados do backup criptografado está truncado.",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_METADATA_TRUNCATED":
    "Os metadados do backup criptografado estão truncados.",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_PAYLOAD_LENGTH_INVALID":
    "O tamanho do conteúdo do backup criptografado é inválido.",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_PAYLOAD_LENGTH_TRUNCATED":
    "O tamanho do conteúdo do backup criptografado está truncado.",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_PAYLOAD_TRUNCATED_INVALID":
    "O conteúdo do backup criptografado está truncado ou é inválido.",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_VERSION_UNSUPPORTED":
    "Esta versão de backup criptografado não é compatível.",
  "error.reason.SECURITY_EXTERNALLY_MANAGED_USERS_CANNOT_SET_SCRYER_PASSWORD":
    "Usuários gerenciados externamente não podem definir uma senha do Scryer.",
  "error.reason.SECURITY_EXTERNAL_ACCOUNT_DISABLED":
    "A conta externa está desativada.",
  "error.reason.SECURITY_EXTERNAL_ACCOUNT_DISABLED_INVALID":
    "A conta externa está desativada e precisa ser reparada por um administrador.",
  "error.reason.SECURITY_EXTERNAL_ACCOUNT_NOT_FOUND":
    "A conta externa não foi encontrada.",
  "error.reason.SECURITY_EXTERNAL_ACCOUNT_NOT_INVITED":
    "A conta externa não foi convidada.",
  "error.reason.SECURITY_FAILED_COMPUTE_NEXT_BACKUP_DAY":
    "Falha ao calcular o dia do próximo backup.",
  "error.reason.SECURITY_FAILED_DECRYPT_BACKUP_BUNDLE":
    "Falha ao descriptografar o pacote de backup: senha incorreta ou dados corrompidos.",
  "error.reason.SECURITY_FAILED_DERIVE_BACKUP_ENCRYPTION_KEY_PASSWORD":
    "Falha ao derivar a chave de criptografia do backup a partir da senha.",
  "error.reason.SECURITY_FAILED_FINISH_DISCOVERABLE_PASSKEY_AUTHENTICATION":
    "Falha ao concluir a autenticação com passkey detectável.",
  "error.reason.SECURITY_FAILED_FINISH_PASSKEY_AUTHENTICATION":
    "Falha ao concluir a autenticação com passkey.",
  "error.reason.SECURITY_FAILED_FINISH_PASSKEY_REGISTRATION":
    "Falha ao concluir o registro da passkey.",
  "error.reason.SECURITY_FAILED_IDENTIFY_DISCOVERABLE_PASSKEY_AUTHENTICATION":
    "Falha ao identificar a autenticação com passkey detectável.",
  "error.reason.SECURITY_FAILED_RESOLVE_CONFIGURED_LOCAL_BACKUP_TIME":
    "Falha ao resolver o horário local de backup configurado.",
  "error.reason.SECURITY_FAILED_START_DISCOVERABLE_PASSKEY_AUTHENTICATION":
    "Falha ao iniciar a autenticação com passkey detectável.",
  "error.reason.SECURITY_FAILED_START_PASSKEY_AUTHENTICATION":
    "Falha ao iniciar a autenticação com passkey.",
  "error.reason.SECURITY_FAILED_START_PASSKEY_REGISTRATION":
    "Falha ao iniciar o registro da passkey.",
  "error.reason.SECURITY_JELLYFIN_ACCOUNT_ALREADY_LINKED_INVITED":
    "A conta do Jellyfin já está vinculada ou convidada.",
  "error.reason.SECURITY_JELLYFIN_CONNECTION_AUTHORIZATION_CHANGED":
    "A autorização da conexão do Jellyfin mudou.",
  "error.reason.SECURITY_JELLYFIN_CONNECTION_UNAVAILABLE":
    "A conexão do Jellyfin não está disponível.",
  "error.reason.SECURITY_JELLYFIN_CREDENTIALS_INVALID":
    "Credenciais do Jellyfin inválidas.",
  "error.reason.SECURITY_JELLYFIN_INVITES_REQUIRE_SELECTING_JELLYFIN_USER_PICKER":
    "Convites do Jellyfin exigem selecionar um usuário do Jellyfin no seletor.",
  "error.reason.SECURITY_JELLYFIN_INVITE_API_KEY_REQUIRED":
    "Convites do Jellyfin exigem uma chave de API do Jellyfin salva para que o Scryer possa resolver o ID imutável do usuário.",
  "error.reason.SECURITY_JELLYFIN_LINK_AUTHORIZATION_CHANGED":
    "A autorização do vínculo do Jellyfin mudou.",
  "error.reason.SECURITY_JELLYFIN_USER_ID_INVALID":
    "O ID de usuário do Jellyfin é inválido.",
  "error.reason.SECURITY_JELLYFIN_USER_VERIFICATION_FAILED":
    "A verificação do usuário do Jellyfin falhou.",
  "error.reason.SECURITY_LAST_EXTERNAL_LOGIN_REMOVAL_FORBIDDEN":
    "Não é possível desvincular o último login externo sem uma senha local ou uma passkey.",
  "error.reason.SECURITY_LOGIN_VERIFICATION_CHALLENGE_ALREADY_USED":
    "O desafio de verificação de login já foi usado.",
  "error.reason.SECURITY_LOGIN_VERIFICATION_CHALLENGE_EXPIRED":
    "O desafio de verificação de login expirou.",
  "error.reason.SECURITY_LOGIN_VERIFICATION_CHALLENGE_INVALIDATED":
    "O desafio de verificação de login foi invalidado.",
  "error.reason.SECURITY_LOGIN_VERIFICATION_CHALLENGE_UNAVAILABLE":
    "O desafio de verificação de login não está disponível.",
  "error.reason.SECURITY_LOGIN_VERIFICATION_USER_UNAVAILABLE":
    "O usuário da verificação de login não está disponível.",
  "error.reason.SECURITY_MALFORMED_BACKUP_DOWNLOAD_TOKEN":
    "Token de download do backup malformado.",
  "error.reason.SECURITY_MALFORMED_TOKEN": "Token malformado.",
  "error.reason.SECURITY_MANUAL_BACKUP_ALREADY_RUNNING":
    "Um backup manual já está em andamento.",
  "error.reason.SECURITY_NEW_PASSWORD_MUST_DIFFER_TEMPORARY_PASSWORD":
    "A nova senha deve ser diferente da senha temporária.",
  "error.reason.SECURITY_NOT_ENABLED":
    "Este provedor de login não está ativado para este uso.",
  "error.reason.SECURITY_OAUTH_CLIENT_UNAVAILABLE":
    "O cliente OAuth não está disponível.",
  "error.reason.SECURITY_OAUTH_GRANT_UNAVAILABLE":
    "A concessão OAuth não é elegível para a vinculação com o Jellyfin.",
  "error.reason.SECURITY_OAUTH_TOKENS_CANNOT_CARRY_ACTOR_CAPABILITIES":
    "Tokens OAuth não podem carregar capacidades de ator.",
  "error.reason.SECURITY_OAUTH_TOKENS_CANNOT_CARRY_APP_PERMISSIONS":
    "Tokens OAuth não podem carregar permissões do aplicativo.",
  "error.reason.SECURITY_OAUTH_TOKEN_CLAIMS_INVALID":
    "Declarações do token OAuth inválidas.",
  "error.reason.SECURITY_PASSKEY_AUTHENTICATION_NOT_CONFIGURED":
    "A autenticação com passkey não está configurada.",
  "error.reason.SECURITY_PASSKEY_AUTHENTICATION_RESPONSE_PAYLOAD_INVALID":
    "Conteúdo da resposta de autenticação com passkey inválido.",
  "error.reason.SECURITY_PASSKEY_AUTHENTICATION_UNAVAILABLE_WHILE_FORM_LOGIN_DISABLED":
    "A autenticação com passkey não está disponível enquanto o login por formulário estiver desativado.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_DOES_NOT_BELONG_CURRENT_USER":
    "O desafio da passkey não pertence ao usuário atual.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_DOES_NOT_BELONG_LOGIN_VERIFICATION":
    "O desafio da passkey não pertence a esta verificação de login.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_EXPIRED":
    "O desafio da passkey expirou.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_NOT_ACTOR_BOUND":
    "O desafio da passkey não está vinculado a um ator.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_NOT_AUTHENTICATION_CEREMONY":
    "O desafio da passkey não é uma cerimônia de autenticação.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_NOT_FOUND":
    "O desafio da passkey não foi encontrado.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_NOT_REGISTRATION_CEREMONY":
    "O desafio da passkey não é uma cerimônia de registro.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_SESSION_INVALIDATED":
    "A sessão do desafio da passkey foi invalidada.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_STORED_AUTHENTICATION_CEREMONY":
    "O desafio da passkey armazenou uma cerimônia de autenticação.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_STORED_REGISTRATION_CEREMONY":
    "O desafio da passkey armazenou uma cerimônia de registro.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_UNEXPECTED_AUTHENTICATION_PURPOSE":
    "O desafio da passkey tem uma finalidade de autenticação inesperada.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_UNEXPECTED_REGISTRATION_PURPOSE":
    "O desafio da passkey tem uma finalidade de registro inesperada.",
  "error.reason.SECURITY_PASSKEY_CREDENTIAL_CHANGED_DURING_AUTHENTICATION":
    "A credencial da passkey mudou durante a autenticação.",
  "error.reason.SECURITY_PASSKEY_CREDENTIAL_DOES_NOT_BELONG_CHALLENGE_USER":
    "A credencial da passkey não pertence ao usuário do desafio.",
  "error.reason.SECURITY_PASSKEY_CREDENTIAL_DOES_NOT_BELONG_LOGIN_VERIFICATION":
    "A credencial da passkey não pertence a esta verificação de login.",
  "error.reason.SECURITY_PASSKEY_CREDENTIAL_ID_ALREADY_REGISTERED":
    "Uma passkey com este ID de credencial já está registrada.",
  "error.reason.SECURITY_PASSKEY_CREDENTIAL_NOT_FOUND":
    "A credencial da passkey não foi encontrada.",
  "error.reason.SECURITY_PASSKEY_FACTOR_UNAVAILABLE":
    "O fator de passkey não está mais disponível.",
  "error.reason.SECURITY_PASSKEY_REAUTHENTICATION_CHALLENGE_BELONGS_ANOTHER_USER":
    "O desafio de reautenticação com passkey pertence a outro usuário.",
  "error.reason.SECURITY_PASSKEY_REAUTHENTICATION_UNAVAILABLE_ACCOUNT":
    "A reautenticação com passkey não está disponível para esta conta.",
  "error.reason.SECURITY_PASSKEY_REGISTRATION_RESPONSE_PAYLOAD_INVALID":
    "Conteúdo da resposta de registro da passkey inválido.",
  "error.reason.SECURITY_PASSWORD_CHANGE_ENROLLMENT_TOKEN_CLAIMS_INVALID":
    "Declarações do token de inscrição para troca de senha inválidas.",
  "error.reason.SECURITY_PASSWORD_HASH_VERSION_UNSUPPORTED":
    "Versão de hash de senha não compatível.",
  "error.reason.SECURITY_PASSWORD_OUT_OF_RANGE":
    "A senha deve ter pelo menos {{minLength}} caracteres.",
  "error.passwordLengthRequirement":
    "A senha não atende ao requisito de tamanho configurado.",
  "error.reason.SECURITY_PASSWORD_REAUTHENTICATION_UNAVAILABLE_ACCOUNT":
    "A reautenticação com senha não está disponível para esta conta.",
  "error.reason.SECURITY_PASSWORD_REQUIRED": "A senha é obrigatória.",
  "error.reason.SECURITY_PLEX_ACCOUNT_ALREADY_LINKED_INVITED":
    "A conta do Plex já está vinculada ou convidada.",
  "error.reason.SECURITY_PLEX_INVITES_REQUIRE_SELECTING_PLEX_USER_PICKER":
    "Convites do Plex exigem selecionar um usuário do Plex no seletor.",
  "error.reason.SECURITY_PLEX_INVITE_TOKEN_REQUIRED":
    "Convites do Plex exigem um token do Plex salvo para que o Scryer possa resolver o ID imutável do usuário.",
  "error.reason.SECURITY_PLEX_SERVER_DISCOVERY_REQUIRED_BEFORE_USING_PLEX_AUTH":
    "É necessário descobrir o servidor Plex antes de usar o Plex para autenticação.",
  "error.reason.SECURITY_PREPARED_BACKUP_DIRECTORY_CONTAINS_UNSUPPORTED_ENTRY":
    "O diretório de backup preparado contém uma entrada não compatível.",
  "error.reason.SECURITY_RECOVERY_ADMIN_LOGIN_MANAGED_ENVIRONMENT":
    "O login de recovery-admin é gerenciado pelo ambiente.",
  "error.reason.SECURITY_RECOVERY_ADMIN_USER_EXTERNALLY_MANAGED_CANNOT_REPAIRED_LOCAL_LOGIN":
    "O usuário de recuperação de administrador é gerenciado externamente e não pode ser reparado para login local.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_EXPIRED":
    "O candidato de lançamento expirou; busque novamente.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_EMPTY_EPISODE_SET_SCOPE":
    "O token do candidato de lançamento tem um escopo de conjunto de episódios vazio.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_KIND_INVALID":
    "Tipo de token de candidato de lançamento inválido.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_MISSING_COLLECTION_SCOPE_ID":
    "O token do candidato de lançamento não tem o ID do escopo de coleção.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_MISSING_EPISODE_SCOPE_ID":
    "O token do candidato de lançamento não tem o ID do escopo de episódio.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_MISSING_EPISODE_SET_SCOPE_ID":
    "O token do candidato de lançamento não tem o ID do escopo de conjunto de episódios.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_MISSING_SERIES_MOVIE_SCOPE_ID":
    "O token do candidato de lançamento não tem o ID do escopo de filme da série.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_REQUIRES_SOURCE_HINT":
    "O token do candidato de lançamento exige uma dica de origem.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_REQUIRES_SOURCE_TITLE":
    "O token do candidato de lançamento exige um título de origem.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_SCOPE_DOES_NOT_MATCH_REQUEST":
    "O escopo do token do candidato de lançamento não corresponde à solicitação.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_SUBJECT_DOES_NOT_MATCH_ACTOR":
    "O titular do token do candidato de lançamento não corresponde ao ator.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_TITLE_DOES_NOT_MATCH_REQUEST":
    "O título do token do candidato de lançamento não corresponde à solicitação.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_UNKNOWN_SCOPE":
    "O token do candidato de lançamento tem um escopo desconhecido.",
  "error.reason.SECURITY_RELEASE_REPORTS_SEEDERS_BELOW_MINIMUM_INDEXER":
    "O lançamento informa menos seeders do que o mínimo deste indexador.",
  "error.reason.SECURITY_REQUESTED_LOGIN_VERIFICATION_FACTOR_UNAVAILABLE":
    "O fator de verificação de login solicitado não está disponível.",
  "error.reason.SECURITY_RESERVED_INSTANCE_RECOVERY":
    "O nome de usuário recovery-admin é reservado para a recuperação da instância.",
  "error.reason.SECURITY_RESTRICTED_AUTHENTICATION_TOKENS_CANNOT_CARRY_ACTOR_CAPABILITIES":
    "Tokens de autenticação restritos não podem carregar capacidades de ator.",
  "error.reason.SECURITY_SCRYER_ADMIN_USERNAME_CONFLICTS_EXISTING_USERNAME":
    "SCRYER_ADMIN_USERNAME conflita com um nome de usuário existente; use a grafia exata armazenada.",
  "error.reason.SECURITY_SCRYER_ADMIN_USERNAME_MUST_NAME_NON_RESERVED_LOCAL_ADMINISTRATOR":
    "SCRYER_ADMIN_USERNAME deve indicar um administrador local não reservado.",
  "error.reason.SECURITY_SELECTED_BOOTSTRAP_ACCOUNT_MUST_ALREADY_ENABLED_LOCAL_FULL_ADMINISTRATOR":
    "A conta inicial selecionada já deve ser um administrador completo local ativado; use a recuperação em caso de bloqueio.",
  "error.reason.SECURITY_SELECTED_EMBY_USER_NOT_FOUND_CONFIGURED_SERVER":
    "O usuário do Emby selecionado não foi encontrado no servidor configurado.",
  "error.reason.SECURITY_SELECTED_JELLYFIN_USER_NOT_FOUND_CONFIGURED_SERVER":
    "O usuário do Jellyfin selecionado não foi encontrado no servidor configurado.",
  "error.reason.SECURITY_SELECTED_PLEX_USER_NOT_FOUND_CONFIGURED_ACCOUNT":
    "O usuário do Plex selecionado não foi encontrado na conta configurada.",
  "error.reason.SECURITY_SESSION_DURATION_OUT_OF_RANGE":
    "A duração da sessão deve ser entre 1 e 365 dias.",
  "error.reason.SECURITY_TOKEN_INVALID": "Token inválido.",
  "error.reason.SECURITY_TOKEN_SUBJECT_NO_LONGER_EXISTS":
    "O titular do token não existe mais.",
  "error.reason.SECURITY_TOKEN_SUBJECT_UNKNOWN":
    "Titular do token desconhecido.",
  "error.reason.SECURITY_TOTP_ALREADY_ENABLED": "O TOTP já está ativado.",
  "error.reason.SECURITY_TOTP_CHALLENGE_NOT_FOUND":
    "O desafio TOTP expirou ou não existe. Entre novamente.",
  "error.reason.SECURITY_TOTP_ENROLLMENT_CHALLENGE_EXPIRED":
    "O desafio de inscrição do TOTP expirou.",
  "error.reason.SECURITY_USERNAME_REQUIRED": "O nome de usuário é obrigatório.",
  "error.reason.SECURITY_USER_ALREADY_EXISTS": "Este usuário já existe.",
  "error.reason.SECURITY_USER_NOT_FOUND": "O usuário não foi encontrado.",
  "error.reason.SECURITY_USE_CHANGE_OWN_PASSWORD_UPDATE_OWN_PASSWORD":
    "Altere sua própria senha no seu perfil, não no gerenciamento de usuários.",
  "error.reason.SECURITY_V2_PASSWORD_HASH_INVALID":
    "Hash de senha v2 inválido.",
  "error.reason.SECURITY_VERIFIED_EXTERNAL_IDENTITY_CONNECTION_DID_NOT_MATCH_REQUESTED_CONNECTION":
    "A conexão da identidade externa verificada não correspondeu à conexão solicitada.",
  "error.reason.SECURITY_VERIFIED_EXTERNAL_IDENTITY_PROVIDER_DID_NOT_MATCH_REQUESTED_PROVIDER":
    "O provedor da identidade externa verificada não correspondeu ao provedor solicitado.",
  "error.reason.SERVICES_ACTION_PERMISSION_DENIED":
    "Você não tem permissão para executar esta ação.",
  "error.reason.SERVICES_COMPLETED_DOWNLOAD_NOT_FOUND":
    "O download concluído não foi encontrado.",
  "error.reason.SERVICES_DOWNLOAD_CLIENT_ASSIGNED_PROXY_WHICH_DISABLED":
    "O cliente de download está atribuído a um proxy desativado.",
  "error.reason.SERVICES_DOWNLOAD_CLIENT_ITEM_ID_REQUIRED":
    "O ID do item no cliente de download é obrigatório.",
  "error.reason.SERVICES_DOWNLOAD_CLIENT_REFERENCES_PROXY_CONFIGURATION_WHICH_NOT_FOUND":
    "Este cliente de download usa um proxy que não existe mais. Escolha outro proxy para ele.",
  "error.reason.SERVICES_LIBRARY_ACCESS_DENIED":
    "Você não tem acesso a esta biblioteca.",
  "error.reason.SERVICES_MAINTENANCE_OPERATION_PROGRESS":
    "Operação de manutenção em andamento.",
  "error.reason.SERVICES_MOVIE_METADATA_RESPONSE_MISSING_TITLE_NOT_FOUND":
    "O SMG não retornou metadados para este filme.",
  "error.reason.SERVICES_TITLE_IDENTITY_REQUIRED":
    "Uma identidade de título é obrigatória.",
  "error.reason.SERVICES_TITLE_IDS_OUT_OF_RANGE":
    "Os IDs de títulos devem ser positivos.",
  "error.reason.SETTINGS_ACQUISITION_POLL_INTERVAL_OUT_OF_RANGE":
    "O intervalo de consulta da aquisição deve ser de pelo menos 1 segundo.",
  "error.reason.SETTINGS_ACQUISITION_THRESHOLDS_CANNOT_NEGATIVE":
    "Os limites da aquisição não podem ser negativos.",
  "error.reason.SETTINGS_ACQUISITION_WALK_INTERVAL_OUT_OF_RANGE":
    "O intervalo de varredura da aquisição deve ser de pelo menos 1 segundo.",
  "error.reason.SETTINGS_ANIME_SPECIFIC_SETTINGS_REQUIRE_ANIME_LIBRARY":
    "Configurações específicas de anime exigem uma biblioteca de anime.",
  "error.reason.SETTINGS_ANIME_SPECIFIC_SETTINGS_REQUIRE_SCOPE_ANIME":
    "Configurações específicas de anime exigem o escopo anime.",
  "wanted.standby": "Reserva · {{count}}",
  "wanted.standbyTooltip":
    "{{count}} candidatos salvos serão tentados se a captura atual falhar.",
  "wanted.standbyScopeNote":
    "Conta as linhas deste escopo; pacotes de temporada são contados no episódio âncora da temporada.",
  "wanted.loadingStandby": "Carregando candidatos salvos…",
  "wanted.standbyCandidates": "Candidatos de reserva · {{count}}",
  "wanted.downloadStandby": "Baixar",
  "wanted.downloadStandbyLabel": "Baixar {{name}}",
  "wanted.standbyConflictTitle": "Downloads já em andamento",
  "wanted.standbyConflictDescription":
    "Enfileirar {{name}} junto com esses downloads, ou cancelá-los e enfileirá-lo no lugar.",
  "wanted.standbyQueue": "Enfileirar",
  "wanted.standbyQueuedRefreshFailed":
    "O release foi enfileirado, mas a lista não pôde ser atualizada. Recarregue a página para ver o status atual.",
  "wanted.standbyCancelAndQueue": "Cancelar e enfileirar",
  "wanted.standbyQueuedCancelFailed":
    "O release foi enfileirado, mas {{count}} download(s) em conflito não puderam ser cancelados e continuam em andamento.",
  "wanted.standbyRank": "Posição {{rank}}",
  "wanted.standbyIndexer": "Indexador",
  "wanted.standbySize": "Tamanho",
  "wanted.standbySeeders": "Seeders",
  "wanted.standbyScore": "Pontuação",
  "wanted.standbyAge": "Idade",
  "wanted.seasonPack": "Pacote de temporada",
  "wanted.noStandbyCandidates": "sem candidatos de reserva",
  "settings.oauthJellyfinCallbackCopied": "URL de retorno do Jellyfin copiada.",
  "settings.oauthClientIdCopied": "ID do cliente OAuth copiado.",
  "status.copyFailedSelected":
    "Não foi possível copiar. O texto está selecionado; pressione Ctrl+C ou ⌘C.",
  "status.copyFailed":
    "Não foi possível copiar: o navegador recusou o acesso à área de transferência.",
  "pendingImports.conflict.returnToConflicts": "Voltar aos conflitos de pasta",
  "error.reason.LIBRARY_RENAME_ADDITIONAL_FOLDER_MOVE_BLOCKED":
    "Esta renomeação de pasta deixaria um arquivo de filme adicional fora da pasta do título. Mantenha o nome da pasta ou mova o título com seus arquivos adicionais antes de renomear.",
  "pendingImports.conflict.taskMissing":
    "Esta tarefa de resolução não está mais disponível. Verifique em Atividade as operações de local dela ou feche este painel de progresso.",
  "pendingImports.conflict.hideProgress": "Ocultar progresso",
  "pendingImports.conflict.showFiles": "Mostrar arquivos",
  "pendingImports.conflict.sampledFiles":
    "Apenas uma amostra dos caminhos é exibida; as contagens incluem todos os arquivos.",
  "pendingImports.conflict.ownershipHelp":
    "Este título já é dono de {{folder}}. Visualize Adotar todas ou Manter uma para resolver as pastas dele, ou use Corrigir correspondência se esta pasta pertencer a outro título.",
  "error.reason.LOCATION_CONFLICT_SELECTION_INVALID":
    "Selecione conflitos de pasta pendentes para resolver.",
  "error.reason.LOCATION_CONFLICT_NOT_FOUND":
    "Um conflito selecionado não existe mais. Atualize a página.",
  "error.reason.LOCATION_CONFLICT_UNSUPPORTED":
    "Este conflito não pode ser resolvido com este fluxo.",
  "error.reason.LOCATION_CONFLICT_PATH_MISSING":
    "Um arquivo ou pasta do conflito não existe mais. Restaure o acesso ou verifique a biblioteca novamente.",
  "error.reason.LOCATION_CONFLICT_PATH_NOT_DIRECTORY":
    "O caminho de uma pasta do conflito aponta para um arquivo em vez de um diretório.",
  "error.reason.LOCATION_CONFLICT_PATH_PERMISSION_DENIED":
    "O Scryer não tem permissão para ler um arquivo ou pasta do conflito.",
  "error.reason.LOCATION_CONFLICT_PATH_IO_FAILED":
    "Não foi possível ler um arquivo ou pasta do conflito. Verifique o acesso ao armazenamento e atualize a prévia.",
  "error.reason.LOCATION_CONFLICT_PLAN_FAILED":
    "Não foi possível preparar a prévia do conflito. Atualize a prévia e verifique os logs do servidor se o erro persistir.",
  "pendingImports.conflict.actionableCount":
    "{{failed}} não podem ser resolvidos e serão ignorados.",
  "error.reason.LOCATION_CONFLICT_FOLDER_UNSAFE":
    "Uma pasta está fora das raízes permitidas ou não pode ser acessada com segurança.",
  "error.reason.LOCATION_CONFLICT_OWNERSHIP_CHANGED":
    "A titularidade da pasta mudou. Atualize a prévia.",
  "error.reason.LOCATION_CONFLICT_MEDIA_MISSING":
    "A mídia necessária para resolver este conflito está ausente.",
  "error.reason.LOCATION_CONFLICT_PLAN_CHANGED":
    "Os arquivos ou a titularidade da pasta mudaram. Atualize a prévia antes de aplicar.",
  "error.reason.LOCATION_CONFLICT_PERMANENT_CONFIRMATION_REQUIRED":
    "Confirme as exclusões permanentes listadas antes de continuar.",
  "error.reason.LOCATION_CONFLICT_FILE_CHANGED":
    "Um arquivo mudou desde a prévia. Atualize a prévia.",
  "error.reason.LOCATION_CONFLICT_RECYCLE_UNAVAILABLE":
    "O destino da lixeira não está disponível. Restaure o acesso e tente novamente.",
  "error.reason.LOCATION_CONFLICT_FOLDER_HOLDS_OTHER_WORKS":
    "Uma pasta do conflito contém um filme que indica outro título. Mova cada filme para a sua própria pasta e atualize a prévia.",
  "error.reason.LOCATION_CONFLICT_MULTI_PART_MEDIA":
    "Este título está dividido em partes, então manter um arquivo removeria os outros. Use Adotar todas.",
  "pendingImports.conflict.select": "Selecionar conflito",
  "pendingImports.conflict.adoptAll": "Adotar todas",
  "pendingImports.conflict.keepOne": "Manter uma",
  "pendingImports.conflict.title": "Resolver conflitos de pasta",
  "pendingImports.conflict.policy": "Política de mídia",
  "pendingImports.conflict.leftovers": "Arquivos restantes",
  "pendingImports.conflict.preserveAll": "Preservar todos os arquivos",
  "pendingImports.conflict.mediaOnly": "Preservar apenas arquivos de mídia",
  "pendingImports.conflict.preview": "Atualizar prévia",
  "pendingImports.conflict.sampled":
    "Esta é uma amostra. As contagens incluem toda a seleção.",
  "pendingImports.conflict.titleColumn": "Título",
  "pendingImports.conflict.primary": "Arquivo principal",
  "pendingImports.conflict.moveBytes": "A mover",
  "pendingImports.conflict.recycleBytes": "Para a lixeira",
  "pendingImports.conflict.leftoverFiles": "Arquivos restantes",
  "pendingImports.conflict.renamedFiles": "{{count}} renomeados",
  "pendingImports.conflict.filesBytes": "{{count}} arquivos · {{bytes}}",
  "pendingImports.conflict.apply": "Aplicar resolução",
  "pendingImports.conflict.permanentTitle": "Excluir arquivos permanentemente?",
  "pendingImports.conflict.permanentDescription":
    "Nenhuma lixeira está configurada. Os {{count}} arquivos da prévia ({{bytes}}) serão excluídos permanentemente. Isso não pode ser desfeito.",
  "pendingImports.conflict.permanentConfirm": "Excluir permanentemente",
  "pendingImports.conflict.previewFailed":
    "Não foi possível gerar a prévia destes conflitos. Tente novamente.",
  "pendingImports.conflict.applyFailed":
    "Não foi possível iniciar a resolução dos conflitos. Atualize a prévia e tente novamente.",
  "pendingImports.conflict.progress":
    "{{settled}} de {{total}} conflitos resolvidos; {{failed}} falharam.",
  "pendingImports.conflict.completed":
    "Resolução concluída: {{settled}} de {{total}} resolvidos; {{failed}} falharam.",
  "pendingImports.conflict.progressUnavailable":
    "O progresso está temporariamente indisponível. A tarefa em segundo plano pode continuar; verifique Atividade.",
  "pendingImports.conflict.operation": "Ver operação {{id}}",
  "pendingImports.conflict.selectPage": "Selecionar os conflitos desta página",
  "pendingImports.conflict.selected": "{{count}} selecionados",
  "pendingImports.conflict.selectedConflicts":
    "{{count}} são conflitos de pasta",
  "pendingImports.conflict.resolveSelected": "Resolver selecionados",
  "move.operationType.FOLDER_CONSOLIDATION": "Consolidação de pastas",
  "move.operationType.FOLDER_KEEP_ONE": "Manter uma pasta",
  "settings.copyVerificationTitle": "Verificação de cópia",
  "settings.copyVerificationScope":
    "Aplica-se a importações de clientes de download e a movimentações de bibliotecas e raízes. Rápida é o padrão. Escolha Completa ao sair de um disco que você pretende apagar.",
  "error.reason.MEDIA_UNVERIFIED_REPLACEMENT":
    "Não foi possível verificar a mídia, portanto ela não pode substituir um arquivo existente da biblioteca.",
  "error.reason.MEDIA_REFERENCES_REQUIRE_REVIEW":
    "Esta lista de reprodução ou arquivo complementar precisa de revisão porque pode depender de outros arquivos.",
  "error.reason.MEDIA_PROBE_IO_FAILED":
    "Não foi possível ler a mídia. Verifique o acesso à origem e tente novamente.",
  "error.reason.MEDIA_PROBE_MALFORMED":
    "A estrutura da mídia está malformada. Revise o arquivo de origem antes de importar.",
  "error.reason.MEDIA_PROBE_ENCRYPTED":
    "A mídia está criptografada e não pôde ser verificada.",
  "error.reason.MEDIA_IMPORT_MATCHES_BAD_FILE":
    "Este arquivo está marcado como ruim para o título, então não foi importado.",
  "error.reason.MEDIA_BAD_FILE_LOOKUP_FAILED":
    "Não foi possível verificar os arquivos ruins do título, então a importação aguarda revisão.",

  "error.reason.METADATA_GATEWAY_CLOCK_SKEW":
    "O Scryer não consegue se conectar ao gateway de metadados porque o relógio do sistema está com uma diferença de mais de 5 minutos. Sincronize o relógio do sistema e reinicie o Scryer.",
  "initialAuth.title": "Configurar o acesso ao Scryer",
  "initialAuth.description":
    "Antes de continuar, escolha se esta instância exige login.",
  "initialAuth.choose": "Como as pessoas devem acessar o Scryer?",
  "initialAuth.passwordMode": "Exigir uma senha de administrador",
  "initialAuth.noAuthMode": "Continuar sem autenticação",
  "initialAuth.environment":
    "O seu ambiente de inicialização restringe o modo de autenticação disponível.",
  "initialAuth.admin":
    "Defina a senha de admin. Use pelo menos {{minLength}} caracteres.",
  "initialAuth.password": "Nova senha",
  "initialAuth.confirm": "Confirmar senha",
  "initialAuth.mismatch": "As senhas não coincidem.",
  "initialAuth.acknowledge":
    "Entendo que qualquer pessoa que consiga acessar esta instância sem autenticação pode agir como administrador. As restrições de rede existentes continuam valendo.",
  "initialAuth.networkHeading": "Quem pode acessar o Scryer?",
  "initialAuth.networkLocal": "Somente este computador",
  "initialAuth.networkLocalBody": "Acessível em localhost.",
  "initialAuth.networkOther":
    "Outros computadores podem se comunicar com o Scryer",
  "initialAuth.networkOtherBody":
    "Outros dispositivos na sua rede podem acessar o Scryer. Entra em vigor após reiniciar.",
  "initialAuth.networkContainer":
    "O acesso pela rede é definido pelas portas que o seu contêiner publica.",
  "initialAuth.networkEnvironment":
    "Esta instalação fixa o endereço do Scryer com SCRYER_BIND.",
  "initialAuth.noAuthNetworkWarning":
    "Sem autenticação, qualquer pessoa na sua rede que consiga acessar o Scryer tem acesso total de administrador, e o acesso sem autenticação a partir de outros computadores está obsoleto. Se outros computadores devem usar o Scryer, escolha “Exigir uma senha de administrador”.",
  "initialAuth.restartTitle": "Reiniciar o Scryer",
  "initialAuth.restartBody":
    "A configuração foi salva. Outros computadores poderão acessar o Scryer depois que ele reiniciar.",
  "initialAuth.restartNow": "Reiniciar agora",
  "initialAuth.restartLater": "Reiniciar depois",
  "initialAuth.restarting": "Reiniciando o Scryer…",
  "initialAuth.restartUnreachable":
    "O Scryer não responde há 45 segundos. Verifique a saída do servidor e recarregue esta página.",
  "initialAuth.code": "Código de configuração",
  "initialAuth.codeHelp":
    "Encontre o código de uso único no console do servidor ou na saída do contêiner/serviço. No desktop, abra logs/console.log na pasta de dados do Scryer. Reiniciar o Scryer substitui o código.",
  "initialAuth.continue": "Salvar senha e continuar",
  "initialAuth.continueWithout": "Confirmar sem autenticação e continuar",
  "initialAuth.saving": "Salvando…",
  "initialAuth.loadFailed":
    "Não foi possível carregar o status da configuração de autenticação. Tente novamente para continuar.",
  "initialAuth.retry": "Tentar novamente",
  "initialAuth.saveFailed":
    "Não foi possível salvar a configuração de autenticação.",
  "initialAuth.required":
    "Conclua a configuração de autenticação antes de continuar.",
  "initialAuth.alreadyCompleted":
    "A configuração de autenticação já foi concluída. Atualize para continuar.",
  "initialAuth.replaceRequired":
    "Entre com a senha temporária de administrador e substitua-a.",
  "initialAuth.invalidCode":
    "Informe o código de configuração do console do servidor ou, no desktop, de logs/console.log na pasta de dados do Scryer.",
  "initialAuth.rateLimited":
    "Muitos códigos de configuração incorretos. Aguarde um minuto e tente novamente.",
  "initialAuth.modeConflict":
    "Esta escolha entra em conflito com o ambiente de inicialização ou com a senha fornecida.",
  "initialAuth.acknowledgeRequired":
    "Confirme que deseja continuar sem autenticação.",
  "initialAuth.sessionExpired":
    "Esta sessão temporária expirou. Entre novamente para continuar.",
  "initialAuth.replacementTitle": "Escolha uma nova senha",
  "initialAuth.replacementDescription":
    "O login usou uma senha temporária de administrador. Substitua-a por outra senha que só você conheça.",
  "initialAuth.showPasswords": "Mostrar senhas",
  "initialAuth.signOut": "Sair",
  "error.reason.EXTERNAL_ACCOUNT_LINK_FAILED":
    "Não foi possível vincular a conta externa.",
  "error.reason.CATALOG_TAG_INVALID": "A tag do título é inválida.",
  "error.reason.NETWORK_BIND_HOST_INVALID":
    "Informe um endereço IP, como 127.0.0.1 ou 192.168.1.20, sem porta.",
  "error.reason.NETWORK_BIND_ENV_PINNED":
    "SCRYER_BIND define o endereço do Scryer nesta instalação, então ele não pode ser alterado aqui.",
  "error.reason.NETWORK_BIND_SAVE_AND_RESET":
    "Escolha um endereço ou o padrão, não ambos.",
  "error.reason.NETWORK_RESTART_NOT_REQUIRED":
    "O Scryer já está usando esta configuração de rede, então não é preciso reiniciar.",
  "error.reason.NETWORK_RESTART_UNAVAILABLE":
    "O Scryer não consegue se reiniciar aqui. Reinicie-o da mesma forma como você o iniciou.",
  "error.reason.SETTINGS_DELAY_PROFILE_CATALOG_INVALID":
    "O catálogo de perfis de atraso é inválido.",
  "error.reason.SETTINGS_TRUSTED_PROXY_POLICY_INVALID":
    "A política de proxies confiáveis é inválida.",
  "error.reason.INTEGRATION_SEEDING_PROFILE_INVALID":
    "O perfil de semeadura é inválido.",
  "error.reason.PLUGIN_DESCRIPTOR_SDK_INCOMPATIBLE":
    "O descritor do plugin é incompatível com este SDK.",
  "error.reason.PLUGIN_DESCRIPTOR_HOST_PERMISSIONS_INVALID":
    "O descritor do plugin solicita permissões de host inválidas.",
  "error.reason.HTTP_WEBSOCKET_API_KEY_UNSUPPORTED":
    "Chaves de API não são aceitas em conexões WebSocket.",
  "error.reason.HTTP_WEBSOCKET_CLIENT_PROOF_REQUIRED":
    "É necessária a prova do cliente web do Scryer para acesso WebSocket sem autenticação.",
  "error.reason.SETTINGS_LOCAL_TRUST_HOST_INVALID":
    "Um nome de host permitido é inválido. Informe até 64 nomes de host sem esquema, porta ou caminho.",
  "error.reason.SETTINGS_LOCAL_TRUST_HOSTS_WOULD_LOCK_OUT":
    "Esta lista deixa de fora o nome de host que esta página está usando, então salvá-la bloquearia esta página. Adicione esse nome primeiro.",
  "error.reason.SETTINGS_LOCAL_TRUST_PROXY_LIST_EMPTY":
    "Adicione um proxy confiável antes de confiar em endereços encaminhados apenas de proxies confiáveis.",
  "error.reason.HTTP_LOCAL_TRUST_HOST_NOT_ALLOWED":
    "O Scryer foi acessado por um nome de host que não está na lista de nomes de host permitidos.",
  "error.reason.PLUGIN_ARTIFACT_DESTINATION_FORBIDDEN":
    "A URL do artefato resolve para um destino privado ou proibido.",
  "error.reason.PLUGIN_ARTIFACT_HOST_UNAVAILABLE":
    "Não foi possível resolver o host do artefato.",
  "error.reason.INDEXER_CATEGORY_MISMATCH":
    "A categoria do indexador não corresponde ao assunto do lançamento.",
  "importHistory.skipReason.SCENE_SUBTITLE_PENDING":
    "As legendas scene ainda estão sendo preparadas",
  "importHistory.skipReason.ALREADY_IMPORTED": "Já importado",
  "importHistory.skipReason.DUPLICATE_FILE": "Arquivo duplicado",
  "importHistory.skipReason.POST_DOWNLOAD_RULE_BLOCKED":
    "Bloqueado por uma regra pós-download",
  "importHistory.skipReason.POLICY_MISMATCH":
    "Não corresponde à política de importação",
  "importHistory.skipReason.UNRESOLVED_IDENTITY":
    "Não foi possível resolver a identidade do título",
  "importHistory.skipReason.UNPARSEABLE_EPISODE":
    "Não foi possível identificar o episódio",
  "importHistory.skipReason.NO_VIDEO_FILES":
    "Nenhum arquivo de vídeo encontrado",
  "importHistory.skipReason.UNWANTED_EXECUTABLES":
    "O download contém executáveis indesejados",
  "importHistory.skipReason.DOWNLOAD_IN_PROGRESS":
    "O download ainda está em andamento",
  "importHistory.skipReason.SOURCE_CHANGED": "A origem mudou após a inspeção",
  "importHistory.skipReason.SOURCE_UNAVAILABLE":
    "A origem está temporariamente indisponível",
  "importHistory.skipReason.DISK_FULL": "Espaço em disco insuficiente",
  "importHistory.skipReason.PERMISSION_DENIED": "Permissão negada",
  "importHistory.skipReason.PASSWORD_REQUIRED":
    "Senha do arquivo compactado necessária",
  "importHistory.skipReason.ARCHIVE_EXTRACTION_PLUGIN_REQUIRED":
    "Extrator de arquivos compactados necessário",
  "importHistory.skipReason.ARCHIVE_EXTRACTION_TIMED_OUT":
    "A extração do arquivo compactado excedeu o tempo limite",
  "importHistory.skipReason.ARCHIVE_EXTRACTION_BLOCKED":
    "A extração do arquivo compactado está bloqueada até você tentar novamente",
  "importHistory.skipReason.TITLE_FOLDER_CONFLICT":
    "A pasta do título precisa de atenção",
  "error.reason.LIST_SOURCE_RATE_LIMITED":
    "O provedor da lista pediu menos solicitações.",
  "error.reason.LIST_SOURCE_UNAVAILABLE":
    "Não foi possível acessar o provedor da lista.",
  "error.reason.LIST_SOURCE_FAILED":
    "O provedor não retornou uma lista legível.",
  "error.fallback.accountSecurityVerificationFailed":
    "Falha na verificação de segurança da conta.",
  "error.fallback.connectedAppCouldNotBeRevoked":
    "Não foi possível revogar o app conectado.",
  "error.fallback.connectedAppsCouldNotBeLoaded":
    "Não foi possível carregar os apps conectados.",
  "error.fallback.connectionFailed": "Falha na conexão",
  "error.fallback.connectionSucceededButProwlarrDiscoveryCouldNotStart":
    "A conexão funcionou, mas não foi possível iniciar a descoberta do Prowlarr",
  "error.fallback.connectionTestFailed": "Falha no teste de conexão",
  "error.fallback.embyConnectTestFailed": "Falha no teste do Emby Connect",
  "error.fallback.failedToCompleteSetup": "Falha ao concluir a configuração",
  "error.fallback.failedToCreateLibrary": "Falha ao criar a biblioteca",
  "error.fallback.failedToFinalizeImport": "Falha ao finalizar a importação",
  "error.fallback.failedToLoadImportActivity":
    "Falha ao carregar a atividade de importação.",
  "error.fallback.failedToLoadImportProgress":
    "Falha ao carregar o progresso da importação",
  "error.fallback.failedToLoadPreview": "Falha ao carregar a prévia",
  "error.fallback.failedToLoadProwlarrDiscoveryStatus":
    "Falha ao carregar o status da descoberta do Prowlarr",
  "error.fallback.failedToLoadQueue": "Falha ao carregar a fila.",
  "error.fallback.failedToLoadWarmupProgress":
    "Falha ao carregar o progresso da verificação preliminar",
  "error.fallback.failedToRestartProwlarrDiscovery":
    "Falha ao reiniciar a descoberta do Prowlarr",
  "error.fallback.failedToSave": "Falha ao salvar",
  "error.fallback.failedToUpdateFacetVisibility":
    "Falha ao atualizar quais tipos de mídia são exibidos.",
  "error.fallback.failedToUpdateSponsorPreference":
    "Falha ao atualizar a preferência de Patrocinador.",
  "error.fallback.importFailed": "Falha na importação",
  "error.fallback.theCreateResultIsUncertainReloadOAuthApplicationsBeforeTryingAgain":
    "O resultado da criação é incerto. Recarregue os aplicativos OAuth antes de tentar novamente.",
  "error.fallback.thisOAuthRequestHasAnInvalidClientOrRedirectURI":
    "Esta solicitação OAuth tem um cliente ou URI de redirecionamento inválido.",
  "error.fallback.unableToAuthorizeThisIntegration":
    "Não foi possível autorizar esta integração.",
  "error.fallback.unableToCancelImport":
    "Não foi possível cancelar a importação.",
  "error.fallback.unableToCreateAPIKey":
    "Não foi possível criar a chave de API.",
  "error.fallback.unableToDeleteOAuthApplication":
    "Não foi possível excluir o aplicativo OAuth.",
  "error.fallback.unableToLoadAPIKeys":
    "Não foi possível carregar as chaves de API.",
  "error.fallback.unableToLoadOAuthApplications":
    "Não foi possível carregar os aplicativos OAuth.",
  "error.fallback.unableToRevokeAPIKey":
    "Não foi possível revogar a chave de API.",
  "error.fallback.unableToSaveOAuthApplication":
    "Não foi possível salvar o aplicativo OAuth.",
  "error.reason.ACQUISITION_ANOTHER_SEARCH_RUNNING":
    "Outra busca está em andamento. Aguarde que ela termine ou cancele-a antes de iniciar esta busca.",
  "error.reason.ACQUISITION_ARTIFACT_REDIRECT_BUDGET_EXHAUSTED":
    "O ciclo de redirecionamentos do artefato de download foi esgotado.",
  "error.reason.ACQUISITION_ARTIFACT_REDIRECT_LIMIT_EXCEEDED":
    "O artefato de download excedeu o limite de redirecionamentos.",
  "error.reason.ACQUISITION_ARTIFACT_REDIRECT_LOOP":
    "O redirecionamento do artefato de download entrou em loop.",
  "error.reason.ACQUISITION_ARTIFACT_REDIRECT_SCHEME_UNSUPPORTED":
    "Os redirecionamentos do artefato de download devem usar URLs HTTP(S) ou magnet.",
  "error.reason.ACQUISITION_ARTIFACT_RESOLVER_UNAVAILABLE":
    "O download de artefatos não é compatível: nenhum resolvedor de artefatos de indexador está configurado.",
  "error.reason.ACQUISITION_AUTOMATIC_SEARCH_REQUIRES_TITLE":
    "A busca automática exige um título.",
  "error.reason.ACQUISITION_AUTOMATIC_SEARCH_REQUIRES_TITLE_CANNOT_SELECT_WANTED_ITEM":
    "A busca automática exige um título e não pode selecionar um item Procurado.",
  "error.reason.ACQUISITION_BANDWIDTH_LIMIT_NEGATIVE":
    "O limite de banda deve ser zero ou maior.",
  "error.reason.ACQUISITION_CANONICAL_DOWNLOAD_SUBMISSION_REQUIRES_DOWNLOAD_ID":
    "O envio canônico de download exige um ID de download.",
  "error.reason.ACQUISITION_CLIENT_ID_REQUIRED":
    "O ID do cliente é obrigatório.",
  "error.reason.ACQUISITION_CONNECTION_TEST_UNSUPPORTED":
    "O teste de conexão não é compatível com este tipo de cliente de download.",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_REDIRECT_LOCATION_INVALID":
    "O local de redirecionamento do artefato de download era inválido.",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_REDIRECT_MISSING_LOCATION":
    "O redirecionamento do artefato de download não tinha um local.",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_REQUIRED":
    "O lançamento não tem um artefato de download para obter.",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_TYPE_UNSUPPORTED":
    "A URL de download foi resolvida, mas o resultado não era um NZB, URI magnet ou arquivo torrent.",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_URL_INVALID":
    "A URL do artefato de download é inválida.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_BASE_URL_INVALID":
    "O cliente de download não tem uma URL base válida.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_CONFIG_INVALID":
    "JSON de configuração do cliente de download inválido.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_CONFIG_NOT_FOUND":
    "Não foi possível encontrar a configuração do cliente de download.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_CREDENTIALS_REQUIRED":
    "O SABnzbd precisa de uma chave de API ou de um nome de usuário e senha.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_DISABLED":
    "O cliente de download está desativado.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_HOST_REQUIRED":
    "Não é possível calcular a URL base a partir da configuração: o host é obrigatório.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_ITEM_NOT_FOUND":
    "Não foi possível encontrar o item do cliente de download.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_NOT_FOUND":
    "Não foi possível encontrar o cliente de download.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_TYPE_NOT_FOUND":
    "Nenhum cliente de download está configurado para este tipo.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_TYPE_UNSUPPORTED":
    "Este tipo de cliente de download não é compatível.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_UNAVAILABLE":
    "O cliente de download está ausente ou desativado.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_UPDATE_EMPTY":
    "Informe pelo menos um campo de configuração do cliente de download.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_URL_CREDENTIALS_FORBIDDEN":
    "A URL não deve incluir credenciais embutidas.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_URL_HOST_REQUIRED":
    "A URL deve incluir um host.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_URL_INVALID": "URL inválida.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_URL_SCHEME_UNSUPPORTED":
    "A URL deve usar http ou https.",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_NOT_ABSOLUTE":
    "O downloader HTTP exige um caminho absoluto para o diretório de download.",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_NOT_DIRECTORY":
    "O diretório de download não é um diretório.",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_NOT_WRITABLE":
    "O diretório de download não permite gravação.",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_REQUIRED":
    "O downloader HTTP precisa de um diretório de download.",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_UNREACHABLE":
    "O diretório de download não está acessível.",
  "error.reason.ACQUISITION_DOWNLOAD_NOT_PAUSABLE":
    "Um download não pode ser pausado.",
  "error.reason.ACQUISITION_DOWNLOAD_NOT_RESUMABLE":
    "Um download não pode ser retomado.",
  "error.reason.ACQUISITION_DOWNLOAD_ORIGIN_MISMATCH":
    "A URL de download via proxy não corresponde à origem do indexador atribuído.",
  "error.reason.ACQUISITION_DOWNLOAD_PROXY_DISABLED":
    "O proxy atribuído ao cliente de download está desativado.",
  "error.reason.ACQUISITION_DOWNLOAD_PROXY_NOT_FOUND":
    "Não foi possível encontrar o proxy de download.",
  "error.reason.ACQUISITION_DOWNLOAD_ROUTING_STALE":
    "O cliente de download selecionado não é mais elegível. Atualize o roteamento e tente novamente.",
  "error.reason.ACQUISITION_DOWNLOAD_SOURCE_NOT_NZB_URL":
    "A origem do download deve ser uma URL de NZB.",
  "error.reason.ACQUISITION_DOWNLOAD_SOURCE_REQUIRED":
    "Uma indicação de origem é necessária para enfileirar um download.",
  "error.reason.ACQUISITION_DOWNLOAD_SUBMISSION_NOT_FOUND":
    "O envio do download não foi encontrado.",
  "error.reason.ACQUISITION_EPISODE_VALUE_INVALID":
    "Valor de episódio inválido.",
  "error.reason.ACQUISITION_HTTP_ARTIFACT_REDIRECT_SCHEME_UNSUPPORTED":
    "Os redirecionamentos do artefato de download devem usar URLs HTTP(S).",
  "error.reason.ACQUISITION_HTTP_DOWNLOAD_ALREADY_SUBMITTED":
    "Este download já foi enviado ao downloader HTTP.",
  "error.reason.ACQUISITION_HTTP_DOWNLOAD_NOT_FOUND":
    "Não foi possível encontrar o download HTTP.",
  "error.reason.ACQUISITION_HTTP_QUEUE_NOT_WRITABLE":
    "A fila do downloader HTTP não permite gravação.",
  "error.reason.ACQUISITION_HTTP_QUEUE_UNREADABLE":
    "Não é possível inspecionar a fila do downloader HTTP.",
  "error.reason.ACQUISITION_HTTP_SETTING_OUT_OF_RANGE":
    "Uma configuração do downloader HTTP está fora do intervalo permitido.",
  "error.reason.ACQUISITION_ID_SEARCH_FACET_UNSUPPORTED":
    "Tipo de mídia não compatível com busca por ID.",
  "error.reason.ACQUISITION_INDEXER_ARTIFACT_SOURCE_REQUIRED":
    "É necessária uma origem de artefato do indexador.",
  "error.reason.ACQUISITION_INDEXER_CAPS_BASE_URL_INVALID":
    "A URL base do indexador não é válida.",
  "error.reason.ACQUISITION_INDEXER_CAPS_BASE_URL_REQUIRED":
    "Atualizar os recursos do indexador exige a URL base dele.",
  "error.reason.ACQUISITION_INDEXER_CAPS_PROXY_REQUIRED":
    "A atualização de recursos do indexador não recebeu o proxy atribuído; o envio direto foi recusado.",
  "error.reason.ACQUISITION_INDEXER_CONFIG_JSON_INVALID":
    "As configurações do indexador não são válidas.",
  "error.reason.ACQUISITION_INDEXER_CONFIG_NOT_FOUND":
    "Não foi possível encontrar a configuração do indexador.",
  "error.reason.ACQUISITION_INDEXER_ERROR_CURSOR_INVALID":
    "Cursor de erros do indexador inválido.",
  "error.reason.ACQUISITION_INDEXER_MAPPING_CHANGED":
    "O mapeamento do indexador mudou; atualize o roteamento e tente novamente.",
  "error.reason.ACQUISITION_INDEXER_NOT_FOUND":
    "Não foi possível encontrar o indexador.",
  "error.reason.ACQUISITION_INDEXER_PROVIDER_UNSUPPORTED":
    "Este provedor de indexador não é compatível.",
  "error.reason.ACQUISITION_INDEXER_PROXY_DISABLED":
    "O proxy está desativado para este indexador.",
  "error.reason.ACQUISITION_INDEXER_PROXY_NOT_FOUND":
    "Não foi possível encontrar o proxy do indexador.",
  "error.reason.ACQUISITION_INDEXER_RESOLVED_DIFFERENT_ITEM":
    "O indexador resolveu um item diferente; o envio foi recusado.",
  "error.reason.ACQUISITION_INDEXER_RESOLVED_DIFFERENT_PAGE":
    "O indexador resolveu uma página diferente; o envio foi recusado.",
  "error.reason.ACQUISITION_INDEXER_ROUTING_UNAVAILABLE":
    "O roteamento de indexadores não está disponível.",
  "error.reason.ACQUISITION_INDEXER_SETTINGS_STALE":
    "As configurações do indexador mudaram durante a validação; recarregue e tente novamente.",
  "error.reason.ACQUISITION_INDEXER_UPDATE_EMPTY":
    "Informe pelo menos um campo de configuração do indexador.",
  "error.reason.ACQUISITION_MAGNET_REQUIRES_TORRENT_PROTOCOL":
    "Um magnet exige o protocolo torrent.",
  "error.reason.ACQUISITION_LIFECYCLE_SEARCH_DISPATCH_REQUIRES_ACCEPTED_RECEIPT_INTENT":
    "O despacho de busca do ciclo de vida exige uma intenção de recibo aceita.",
  "error.reason.ACQUISITION_LIFECYCLE_SEARCH_DISPATCH_REQUIRES_PREALLOCATED_JOB_RUN_ID":
    "O despacho de busca do ciclo de vida exige um ID de execução de tarefa pré-alocado.",
  "error.reason.ACQUISITION_MATCHED_TITLE_NO_LONGER_EXISTS_NOT_FOUND":
    "O título correspondente não foi encontrado.",
  "error.reason.ACQUISITION_MATCHING_EPISODES_PAUSED_ALREADY_DOWNLOADING":
    "Os episódios correspondentes estão pausados ou já sendo baixados. Retome a aquisição pausada ou aguarde o download terminar.",
  "error.reason.ACQUISITION_NO_ROUTABLE_DOWNLOAD_CLIENT":
    "Nenhum cliente de download compatível e ativado é permitido pelo roteamento.",
  "error.reason.ACQUISITION_NZBGET_JOB_ID_INVALID":
    "O ID de tarefa do NZBGet não é válido.",
  "error.reason.ACQUISITION_NZBGET_KEEP_HISTORY_DISABLED":
    "A configuração KeepHistory do NZBGet é 0, então os downloads concluídos são removidos antes que o Scryer possa importá-los. Defina KeepHistory como pelo menos 1 no NZBGet.",
  "error.reason.ACQUISITION_NZBGET_METHOD_UNAVAILABLE":
    "O NZBGet não aceita esta assinatura de solicitação.",
  "error.reason.ACQUISITION_NZBGET_QUEUE_ID_INVALID":
    "O ID de fila do NZBGet não é válido.",
  "error.reason.ACQUISITION_NZBGET_VERSION_UNSUPPORTED":
    "Esta versão do NZBGet é antiga demais. O Scryer precisa do NZBGet 12.0 ou posterior.",
  "error.reason.ACQUISITION_NZB_ARTIFACT_TOO_LARGE":
    "O artefato NZB resolvido excede o limite de tamanho.",
  "error.reason.ACQUISITION_NZB_COMPRESSION_UNSUPPORTED":
    "O conteúdo do download NZB é um arquivo compactado sem suporte; só é possível preparar NZBs simples, gzip, zlib ou zstd.",
  "error.reason.ACQUISITION_NZB_DECOMPRESSION_FAILED":
    "Não foi possível descompactar o conteúdo NZB compactado.",
  "error.reason.ACQUISITION_NZB_PAYLOAD_NOT_XML":
    "O conteúdo do download NZB não parecia ser XML.",
  "error.reason.ACQUISITION_NZB_ROOT_INVALID":
    "O elemento raiz do conteúdo do download NZB deve ser <nzb>.",
  "error.reason.ACQUISITION_NZB_TEXT_DECODE_FAILED":
    "Falha ao decodificar o texto XML do NZB.",
  "error.reason.ACQUISITION_NZB_TRAILING_CONTENT":
    "O conteúdo do download NZB tem dados fora do elemento raiz.",
  "error.reason.ACQUISITION_NZB_XML_INVALID":
    "O conteúdo do download NZB não era XML válido: fim de arquivo inesperado.",
  "error.reason.ACQUISITION_OUTPUT_FILENAME_INVALID":
    "O nome de saída não é um nome de arquivo simples.",
  "error.reason.ACQUISITION_PASSWORD_RETRY_INPUT_REQUIRED":
    "O ID da tarefa e a senha substituta são obrigatórios.",
  "error.reason.ACQUISITION_PAUSED_CONTENT_COVERED_RELEASE":
    "A aquisição está pausada para o conteúdo coberto por este lançamento. Retome-a antes de buscar.",
  "error.reason.ACQUISITION_PAUSED_WHILE_SEARCH_WAITING":
    "A aquisição foi pausada enquanto esta busca aguardava. Retome-a antes de buscar.",
  "error.reason.ACQUISITION_PROWLARR_AUTH_FAILED":
    "O Prowlarr recusou as credenciais configuradas.",
  "error.reason.ACQUISITION_PROWLARR_CONFIG_INVALID":
    "A configuração do Prowlarr é inválida.",
  "error.reason.ACQUISITION_PROWLARR_PARENT_SEARCH_UNSUPPORTED":
    "As configurações pai do Prowlarr servem apenas para gerenciamento; busque pelos indexadores filhos sincronizados.",
  "httpRelease.refusal.detailsUnavailable":
    "Os detalhes deste lançamento não estão mais disponíveis. Pesquise novamente para baixá-lo.",
  "httpRelease.refusal.live":
    "Este lançamento é uma transmissão ao vivo e não pode ser baixado.",
  "httpRelease.refusal.upcoming": "Este lançamento ainda não foi publicado.",
  "httpRelease.refusal.removed": "Este lançamento foi removido pelo provedor.",
  "httpRelease.refusal.unsupportedTransport":
    "Este lançamento não é oferecido em um formato que o downloader HTTP consiga obter.",
  "httpRelease.refusal.separateTracks":
    "Este lançamento só é oferecido como faixas de áudio e vídeo separadas, que não podem ser combinadas.",
  "httpRelease.refusal.noMediaResource":
    "Este lançamento não tem nenhum arquivo de mídia para baixar.",
  "httpRelease.refusal.noSubtitleResource":
    "Nenhuma legenda em um idioma desejado é oferecida para este lançamento.",
  "httpRelease.refusal.noAudioResource":
    "Nenhum recurso de mídia atende aos idiomas de áudio exigidos.",
  "httpRelease.refusal.unsupportedAuth":
    "Este recurso exige um login no provedor que o downloader HTTP não consegue fornecer.",
  "httpRelease.refusal.unknownContainer":
    "Não foi possível identificar o conteúdo baixado como um contêiner de vídeo compatível. O arquivo parcial foi preservado.",
  "httpRelease.refusal.destinationExists":
    "O destino já existe. Os arquivos existentes não foram alterados.",
  "httpRelease.refusal.publicationFailed":
    "Não foi possível publicar o download com segurança neste sistema de arquivos. O arquivo parcial foi preservado.",
  "httpRelease.refusal.recoveryUnverified":
    "Não foi possível verificar a saída existente em relação a este download. Ela foi preservada para inspeção.",
  "palette.title": "Paleta de cores",
  "palette.description":
    "Escolha uma aparência para sua conta em todos os dispositivos.",
  "palette.scryerDefault": "Padrão do Scryer",
  "palette.slate": "Ardósia",
  "palette.ocean": "Oceano",
  "palette.forest": "Floresta",
  "palette.plum": "Ameixa",
  "palette.ember": "Brasa",
  "palette.graphite": "Grafite",
  "palette.papyrus": "Papiro",
  "palette.choose": "Escolher paleta de cores",
  "palette.saveFailed":
    "Não foi possível salvar sua aparência. Sua seleção anterior foi restaurada.",
  "titleDelete.refusal.selection": "Selecione títulos sem duplicatas.",
  "titleDelete.refusal.busy": "Uma exclusão já está em andamento.",
  "titleDelete.refusal.preview": "Atualize a prévia de exclusão e confirme.",
  "titleDelete.refusal.confirmation":
    "Digite DELETE para confirmar a exclusão.",
  "titleDelete.refusal.boundary":
    "A pasta do título deve estar dentro de uma raiz da biblioteca, não ser a própria raiz.",
  "titleDelete.refusal.ownership":
    "Não foi possível verificar a qual título a pasta pertence. Os arquivos foram preservados.",
  "titleDelete.refusal.layout":
    "A pasta ou seu conteúdo não podem ser excluídos com segurança como um único título.",
  "titleDelete.refusal.unavailable":
    "Uma raiz da biblioteca está indisponível. Restaure o acesso e gere outra prévia.",
  "titleDelete.refusal.outsideRoots":
    "O caminho do arquivo está fora de todas as raízes de biblioteca configuradas. Corrija as raízes da biblioteca ou a pasta do título e gere outra prévia.",
  "queue.attention.downloadPasswordRetry":
    "Uma nova tentativa de senha do download aguarda reconciliação. Remova este download se o cliente não tiver mais a tarefa.",
  "titleDelete.refusal.recycle":
    "O título foi excluído, mas algumas entradas da lixeira não puderam ser removidas.",
  "titleDelete.refusal.retry":
    "A limpeza do catálogo falhou. Obtenha uma nova prévia antes de tentar novamente.",
  "settings.downloadClientHttpDownloadDir": "Pasta de downloads",
  "settings.downloadClientHttpDownloadDirHelp":
    "Onde os arquivos concluídos e suas partes são gravados, como o Scryer vê o caminho. O Scryer mantém a fila deste downloader em uma pasta .scryer-http dentro dela.",
  "settings.downloadClientHttpMaxConcurrentDownloads": "Downloads simultâneos",
  "settings.downloadClientHttpMaxConcurrentDownloadsHelp":
    "Quantos lançamentos são baixados ao mesmo tempo (1 a 8).",
  "settings.downloadClientHttpMaxConnectionsPerHost": "Conexões por host",
  "settings.downloadClientHttpMaxConnectionsPerHostHelp":
    "Quantos downloads podem buscar do mesmo servidor ao mesmo tempo (1 a 8).",
  "settings.downloadClientHttpBandwidthLimit": "Limite de banda (KiB/s)",
  "settings.downloadClientHttpBandwidthLimitHelp":
    "Limita o download para esta máquina, compartilhado por todos os downloads deste cliente. Vazio ou 0 significa ilimitado.",
  "settings.downloadClientTorboxApiKey": "Token de API",
  "settings.downloadClientTorboxApiKeyHelp": "O token de API da conta TorBox.",
  "settings.downloadClientTorboxCachedOnly": "Somente em cache",
  "settings.downloadClientTorboxCachedOnlyHelp":
    "Recusar downloads que o TorBox ainda não tenha em cache.",
  "httpRelease.refusal.filePathInvalid":
    "Um arquivo deste download tem um caminho que não pode ser salvo dentro da pasta de download.",
  "httpRelease.refusal.tooManyFiles":
    "Este download tem mais arquivos do que um download pode conter.",
  "httpRelease.refusal.linkKeyInvalid":
    "Um arquivo deste download não tem uma referência de link utilizável.",
  "httpRelease.refusal.linkSourceUnavailable":
    "Um arquivo deste download precisa de um link que este downloader não consegue obter.",
  "httpRelease.refusal.linkRefused":
    "O servidor recusou repetidamente os links de download de um arquivo.",
  "httpRelease.refusal.linkUnavailable":
    "Nenhum link de download ficou disponível para um arquivo.",
  "httpRelease.refusal.diskFull":
    "O disco ficou sem espaço enquanto um arquivo era baixado.",
  "error.reason.TORBOX_TOKEN_REJECTED": "O TorBox recusou o token de API.",
  "error.reason.TORBOX_PLAN_RESTRICTED":
    "O plano do TorBox não inclui este recurso.",
  "error.reason.TORBOX_ACTIVE_LIMIT":
    "A conta TorBox atingiu o limite de downloads ativos.",
  "error.reason.TORBOX_COOLDOWN_LIMIT":
    "A conta TorBox está em um período de espera e ainda não aceita novos downloads.",
  "error.reason.TORBOX_MONTHLY_LIMIT":
    "A conta TorBox atingiu o limite mensal de downloads.",
  "error.reason.TORBOX_HOURLY_LIMIT":
    "O limite por hora de novos downloads do TorBox foi atingido.",
  "error.reason.TORBOX_DOWNLOAD_TOO_LARGE":
    "Este download é maior do que o plano do TorBox permite.",
  "error.reason.TORBOX_NOT_CACHED":
    "O TorBox não tem este download em cache, e este cliente aceita apenas downloads em cache.",
  "error.reason.TORBOX_INVALID_TORRENT":
    "O TorBox não conseguiu ler o torrent.",
  "error.reason.TORBOX_INVALID_NZB": "Não foi possível ler o NZB.",
  "error.reason.TORBOX_DUPLICATE_ITEM":
    "Este download já está na conta TorBox.",
  "error.reason.TORBOX_ITEM_NOT_FOUND": "O TorBox não tem este item.",
  "error.reason.TORBOX_LINK_OFFLINE":
    "O link de download do TorBox está offline.",
  "error.reason.TORBOX_RATE_LIMITED":
    "O TorBox está limitando a frequência com que aceita solicitações.",
  "error.reason.TORBOX_UNAVAILABLE": "O TorBox está indisponível.",
  "error.reason.TORBOX_FILE_INFECTED":
    "O TorBox marcou um arquivo deste download como infectado.",
  "error.reason.TORBOX_FILE_ZIPPED":
    "O TorBox oferece um arquivo deste download apenas como arquivo zip.",
  "error.reason.TORBOX_NO_VIDEO_FILE":
    "Este download do TorBox não tem arquivo de vídeo.",
  "error.reason.TORBOX_REMOTE_FAILED":
    "O TorBox informa que este download falhou.",
  "error.reason.TORBOX_ITEM_MISSING": "O TorBox não tem mais este download.",
  "error.reason.TORBOX_STALLED": "Este download está parado no TorBox.",
  "error.reason.TORBOX_FILE_PATHS_UNUSABLE":
    "Os nomes de arquivo deste download do TorBox não podem ser salvos neste sistema.",
  "error.reason.TORBOX_SOURCE_MISSING":
    "Este release não tem link magnet, arquivo torrent nem NZB para enviar ao TorBox.",
  "error.reason.TORBOX_ACTION_UNSUPPORTED":
    "O TorBox não oferece suporte a esta ação para este download.",
  "error.reason.TORBOX_JOB_NOT_FOUND":
    "Este cliente TorBox não tem esse download.",
  "error.reason.TORBOX_TOKEN_REQUIRED":
    "O cliente TorBox não tem token de API.",
  "error.reason.TORBOX_ACCOUNT_TOO_LARGE":
    "A conta do TorBox tem mais itens do que o Scryer verifica para um novo download. Remova alguns itens no TorBox.",
  "settings.publicUrlTitle": "URL pública",
  "settings.publicUrlHelp":
    "O endereço que pessoas e serviços usam para acessar o Scryer, como https://scryer.example.com. A vinculação de contas e o OAuth aplicam uma alteração imediatamente; as passkeys, depois que o Scryer reinicia.",
  "settings.publicUrlLabel": "URL pública",
  "settings.publicUrlEnvironmentLocked":
    "Definida por SCRYER_PUBLIC_URL. Altere a variável de ambiente para editá-la.",
  "settings.publicUrlInvalid":
    "A URL pública configurada é inválida e não está sendo usada: {{error}}",
  "settings.publicUrlError.invalid_url":
    "Digite uma URL http ou https absoluta, como https://scryer.example.com.",
  "settings.publicUrlError.wildcard_host":
    "A URL pública deve indicar um único host, não um curinga.",
  "settings.publicUrlError.credentials":
    "A URL pública não pode incluir usuário ou senha.",
  "settings.publicUrlError.query_or_fragment":
    "A URL pública não pode incluir query string ou fragmento.",
  "settings.publicUrlError.path_not_allowed":
    "O Scryer é servido na raiz, então a URL pública não pode incluir um caminho.",
  "settings.publicUrlError.path_mismatch":
    "O caminho da URL pública deve estar vazio ou corresponder ao caminho base do Scryer.",
  "settings.publicUrlError.environment_locked":
    "A URL pública é definida por SCRYER_PUBLIC_URL e não pode ser alterada aqui.",
  "settings.publicUrlError.save_and_reset":
    "Salve uma URL pública ou limpe-a, não as duas coisas.",
  "settings.publicUrlError.passkey_acknowledgement_required":
    "Esta alteração faz as passkeys registradas pararem de funcionar. Confirme para salvar.",
  "settings.publicUrlPasskeyRestart":
    "As passkeys adotam uma alteração da URL pública depois que o Scryer reinicia.",
  "settings.publicUrlClear": "Limpar URL pública",
  "settings.publicUrlSaved": "URL pública salva.",
  "settings.publicUrlLoadError": "Não foi possível carregar a URL pública.",
  "settings.publicUrlSaveError": "Não foi possível salvar a URL pública.",
  "settings.publicUrlEffectiveValues": "Valores efetivos",
  "settings.publicUrlColumnSetting": "Configuração",
  "settings.publicUrlColumnValue": "Valor",
  "settings.publicUrlColumnSource": "Origem",
  "settings.publicUrlEffective": "URL pública",
  "settings.publicUrlBasePath": "Caminho base",
  "settings.publicUrlBindAddress": "Endereço de escuta",
  "settings.publicUrlBindPending": "Endereço de escuta após reiniciar",
  "settings.networkGroupTitle": "Rede",
  "settings.networkTitle": "Quem pode acessar o Scryer",
  "settings.networkHelp":
    "Escolha se somente este computador ou outros computadores da sua rede podem abrir o Scryer. As alterações entram em vigor depois que o Scryer reiniciar.",
  "settings.networkAdvanced": "Avançado",
  "settings.networkCustom": "Um endereço específico neste computador",
  "settings.networkCustomLabel": "Endereço IP",
  "settings.networkCustomHelp":
    "Informe um endereço IP que pertença a este computador, como o endereço dele na sua rede. O Scryer mantém a porta atual.",
  "settings.networkPinnedEnvironment":
    "Estes controles estão desativados porque SCRYER_BIND na configuração de inicialização do Scryer substitui esta configuração. Execuções de desenvolvimento iniciadas com cargo xtask serve a definem automaticamente. Altere o endereço na configuração de inicialização e reinicie o Scryer, ou remova a substituição para gerenciá-la aqui.",
  "settings.networkPinnedContainer":
    "O acesso à rede é definido pelas portas que o seu contêiner publica, então não pode ser alterado aqui.",
  "settings.networkClear": "Usar o padrão",
  "settings.networkSaved": "Acesso à rede salvo.",
  "settings.networkLoadError": "Não foi possível carregar o acesso à rede.",
  "settings.networkSaveError": "Não foi possível salvar o acesso à rede.",
  "settings.networkPendingSource": "Após reiniciar",
  "settings.networkRestartPending":
    "O Scryer vai escutar em {{address}} depois de reiniciar.",
  "settings.networkRestartNow": "Reiniciar agora",
  "settings.networkRestarting": "Reiniciando o Scryer…",
  "settings.networkRestartUnreachable":
    "O Scryer não responde há 45 segundos. Se você alterou quem pode acessá-lo, abra-o no novo endereço ({{address}}) ou verifique a saída do servidor.",
  "settings.networkRestartFailed": "Não foi possível reiniciar o Scryer.",
  "settings.networkFallbackTitle":
    "O Scryer está escutando em {{address}} em vez do endereço configurado.",
  "settings.networkFallback.unbindable":
    "O Scryer não conseguiu usar {{address}}, então continuou acessível somente a partir deste computador. Verifique se o endereço pertence a este computador e escolha novamente.",
  "settings.networkFallback.storedInvalid":
    "O endereço de rede salvo não é válido, então o Scryer usou o padrão. Escolha novamente para substituí-lo.",
  "settings.networkFallback.storedUnreadable":
    "Não foi possível ler o endereço de rede salvo, então o Scryer usou o padrão. Escolha novamente para substituí-lo.",
  "settings.publicUrlTrustedProxies": "Proxies confiáveis",
  "settings.publicUrlPasskeyRpId": "ID da parte confiável das passkeys",
  "settings.publicUrlPasskeyRpOrigin": "Origem das passkeys",
  "settings.publicUrlNotSet": "Não definido",
  "settings.publicUrlSourceEnvironment": "Ambiente",
  "settings.publicUrlSourceSettings": "Configurações salvas",
  "settings.publicUrlSourceDefault": "Padrão",
  "settings.publicUrlSourcePublicUrl": "URL pública",
  "settings.publicUrlPasskeyWarningTitle":
    "As passkeys existentes deixarão de funcionar",
  "settings.publicUrlPasskeyWarningChanged":
    "Há passkeys registradas para {{rpId}}. Após a próxima reinicialização, as passkeys passam para {{nextRpId}} e nenhuma passkey existente conseguirá entrar.",
  "settings.publicUrlPasskeyWarningDisabled":
    "Há passkeys registradas para {{rpId}}. Esta URL pública não comporta passkeys (elas exigem um nome de domínio https ou localhost), então após a próxima reinicialização as passkeys são desativadas e nenhuma passkey existente conseguirá entrar.",
  "settings.publicUrlPasskeyWarningCounts":
    "{{users}} usuários têm passkeys. {{passkeyOnly}} deles não têm um app autenticador como segundo fator e ficarão bloqueados: não conseguirão entrar até que seus fatores sejam redefinidos.",
  "settings.publicUrlPasskeyWarningCountsUnknown":
    "O Scryer não conseguiu contar as passkeys registradas; considere que alguns usuários ficarão bloqueados.",
  "settings.publicUrlPasskeyWarningRecovery":
    "Para restaurar o acesso, um administrador que ainda consiga entrar pode abrir {{users}} e usar {{reset}} para cada usuário bloqueado; ou reverta a URL pública e reinicie o Scryer; ou inicie o Scryer com SCRYER_RECOVERY_ADMIN_PASSWORD para entrar como administrador de recuperação.",
  "settings.publicUrlPasskeyWarningConfirm": "Salvar mesmo assim",
  "settings.pluginSettings": "Configurações do plugin",
  "settings.pluginSettingsLoadFailed":
    "Não foi possível carregar as configurações do plugin.",
  "settings.pluginSettingsLoading": "Carregando configurações do plugin…",
  "settings.additionalArchivePasswords": "Senhas adicionais",
  "settings.additionalArchivePasswordsHelp":
    "Uma senha por linha. Usadas somente quando um arquivo compactado exige senha.",
  "settings.pluginSecretSaved":
    "Há um valor salvo. Informe um substituto ou apague-o.",
  "settings.showEnteredPasswords": "Mostrar senhas digitadas",
  "settings.hideEnteredPasswords": "Ocultar senhas digitadas",
  "settings.pluginSettingsSaveFailed":
    "Não foi possível salvar as configurações do plugin.",
  "settings.regoValidationUnavailable":
    "Validação indisponível. Verifique sua conexão e tente salvar novamente.",
  "settings.regoValidationFailed":
    "A validação da regra falhou. Mostrar erros.",
  "settings.regoFileAvailability":
    "Disponível somente ao pontuar um arquivo importado com informações de mídia. Durante buscas de lançamentos, input.file é null; proteja-o antes de ler campos.",
  "settings.regoExtraAvailability":
    "Atributos fornecidos pelo indexador. As chaves variam conforme o indexador e não são sugeridas.",
  "settings.regoSnippetLabel": "Trecho",
  "settings.regoHelper.blockScore":
    "Retorna a penalidade de bloqueio padrão (-10000). Outras entradas de pontuação ainda podem compensar essa penalidade.",
  "settings.regoHelper.sizeGib":
    "Converte uma contagem de bytes em gibibytes (GiB).",
  "settings.regoHelper.langMatches":
    "Compara um código de idioma com outro código ou com um alias de idioma compatível.",
  "settings.regoHelper.normalizeSource":
    "Normaliza um rótulo de origem, como webdl para WEB-DL.",
  "settings.regoHelper.normalizeCodec":
    "Normaliza um rótulo de codec, como x265 para H.265.",
  "settings.regoHelper.lower": "Converte uma string para minúsculas.",
  "settings.regoHelper.upper": "Converte uma string para maiúsculas.",
  "settings.regoHelper.count":
    "Conta os itens de um array, set ou objeto, ou os caracteres de uma string.",
  "settings.regoHelper.objectGet":
    "Lê uma chave de objeto e retorna o padrão quando ela não existe. Use um dado de entrada nomeado em regras de solicitação e de ciclo de vida.",
  "settings.regoHelper.startsWith":
    "Retorna se uma string começa com um prefixo.",
  "settings.regoSnippet.scoreEntry":
    "Adiciona um ajuste de pontuação nomeado quando uma condição do lançamento corresponde.",
  "settings.regoSnippet.tagScore":
    "Adiciona um ajuste de pontuação para uma tag do título. Substitua os marcadores da tag e da pontuação.",
  "settings.regoSnippet.nullableField":
    "Verifica se há um grupo de lançamento antes de comparar o nome dele em minúsculas.",
  "settings.regoSnippet.denyRequest":
    "Nega uma solicitação quando o dado de conteúdo adulto é verdadeiro.",
  "settings.regoSnippet.manualRequest":
    "Exige revisão manual quando a contagem de aprovações recentes atinge um limite.",
  "settings.regoHelper.daysSince":
    "Dias inteiros entre um carimbo de data/hora RFC3339 e o momento da avaliação. Somente regras de ciclo de vida.",
  "settings.regoSnippet.unmonitorTagged":
    "Deixa de monitorar um assunto que tem uma tag.",
  "settings.regoSnippet.tagAfterDays":
    "Adiciona uma tag a um assunto adicionado há mais de um número de dias.",
  "settings.regoSnippet.setProfile":
    "Move títulos grandes para um perfil de qualidade nomeado.",
  "settings.trustedProxiesTitle": "Proxies confiáveis para limitação de taxa",
  "settings.trustedProxiesHelp":
    "Confia em X-Forwarded-For somente a partir destes endereços de proxy ao identificar clientes para a limitação de taxa. Isso não altera as regras de login, o acesso local nem as exceções à limitação de taxa. As alterações valem imediatamente.",
  "settings.trustedProxiesAddresses":
    "Endereços IPv4, IPv6 ou CIDR (um por linha ou separados por vírgula)",
  "settings.trustedProxiesEmptyHelp":
    "Salvar uma lista vazia não confia em nenhum proxy. As configurações salvas substituem SCRYER_RATE_LIMIT_TRUSTED_PROXY_IPS.",
  "settings.trustedProxiesSavedSource": "Origem: configurações salvas",
  "settings.trustedProxiesEnvironmentSource":
    "Origem: ambiente (por padrão, nenhum proxy confiável)",
  "settings.trustedProxiesReset": "Usar ambiente/padrão",
  "settings.trustedProxiesSaved": "Política de proxies confiáveis aplicada.",
  "settings.trustedProxiesLoadError":
    "Não foi possível carregar as configurações de proxies confiáveis.",
  "settings.trustedProxiesSaveError":
    "Não foi possível salvar as configurações de proxies confiáveis.",
  "mediaInfo.discIntactImport":
    "A imagem do disco é importada como um único arquivo. Para episódios, mapeie explicitamente cada título criado.",
  "mediaInfo.discReviewRequired": "A análise do disco precisa de revisão",
  "mediaInfo.discImportMovie": "Importar filme",
  "mediaInfo.discSkip": "Ignorar (não atribuído)",
  "mediaInfo.discAutomaticChoice": "Título mais longo automaticamente",
  "mediaInfo.discNoTitles":
    "Nenhum título de disco compatível foi encontrado. A origem permanecerá onde está.",
  "scoring.mandatoryRejection": "Requisito obrigatório não atendido",
  "scoring.finalScoreRejection": "Pontuação final rejeitada",
  "settings.refFnBlockScore":
    "Retorna -10000 como penalidade que outras pontuações podem compensar",
  "settings.refFnSizeGib":
    "Converte bytes em GiB (ex.: scryer.size_gib(input.release.size_bytes) > 50)",
  "settings.refFnLangMatches":
    'Compara códigos ISO 639-3 considerando aliases (ex.: scryer.lang_matches("jpn", "ja") é verdadeiro)',
  "settings.refFnNormalizeSource":
    'Normaliza nomes de origem (ex.: "webdl" vira "WEB-DL")',
  "settings.refFnNormalizeCodec":
    'Normaliza nomes de codec (ex.: "h264" vira "H.264")',
  "settings.refSectionSandbox": "Sandbox e restrições",
  "settings.refSandboxIntro":
    "Todas as regras de usuário são executadas em um avaliador Rego em sandbox com as seguintes restrições:",
  "settings.refSandboxNoIO":
    "Sem acesso à rede nem ao sistema de arquivos — as regras não podem fazer solicitações HTTP, ler arquivos nem realizar qualquer E/S. Funções embutidas padrão do OPA, como http.send, não estão disponíveis.",
  "settings.refSandboxPkgIsolation":
    "Isolamento de pacotes — cada regra recebe automaticamente o próprio pacote e não pode modificar outra regra. Uma regra que não é de base pode ler a saída de outra regra por data.scryer.rules.user.<id>.",
  "settings.refSandboxReadOnly":
    "Entrada somente leitura — as regras só podem ler o documento input. Elas não podem modificar o estado do aplicativo nem persistir dados entre avaliações.",
  "settings.refSandboxOutputRestricted":
    "Saída restrita a score_entry — somente o mapa score_entry é extraído de cada regra. Quaisquer outras definições ou atribuições são ignoradas.",
  "settings.refSandboxIntegerOnly":
    "Deltas de pontuação somente inteiros — os valores em score_entry devem ser inteiros dentro do intervalo i32. Números de ponto flutuante são rejeitados na validação (use round() ou ceil() para converter).",
  "settings.refSandboxValidation":
    "Validação antes de salvar — as regras são compiladas e testadas em simulação com entrada sintética antes de poderem ser salvas. Regras inválidas são rejeitadas.",
  "settings.refSandboxErrorIsolation":
    "Isolamento de erros — se uma regra falhar em tempo de execução, todas as outras continuam sendo avaliadas normalmente. Durante a pontuação, a falha é registrada no log e a regra contribui com 0. Na verificação de importação após o download, uma falha na sua regra retém a importação para revisão.",
  "settings.refSectionOutput": "Formato de saída das regras",
  "settings.refOutputIntro":
    "As regras devem definir uma regra score_entry que retorna um mapa de chaves string (códigos de pontuação) para valores inteiros (deltas de pontos). Valores positivos favorecem o lançamento, valores negativos o penalizam, e scryer.block_score() contribui com uma penalidade recuperável de -10000. A elegibilidade é decidida depois de todas as contribuições; requisitos obrigatórios do perfil continuam bloqueando. Regras baseadas em arquivo naturalmente não fazem nada antes do download, porque input.file é null até a avaliação após o download.",
  "label.ready": "Pronto",
  "label.moreInfo": "Mais informações",
  "label.search": "Pesquisar",
  "label.autoSearch": "Pesquisa automática",
  "label.interactiveSearch": "Pesquisa interativa",
  "label.interactive": "Interativa",
  "label.searching": "Pesquisando",
  "help.autoSearchTooltip":
    "Pesquisar automaticamente e adicionar à fila o lançamento mais recente para este item.",
  "help.interactiveSearchTooltip":
    "Pesquisar agora para este item e abrir o seletor de lançamentos para escolher o que adicionar à fila.",
  "series.searchSeason": "Pesquisar temporada completa",
  "help.seasonSearchTooltip":
    "Pesquisar nos indexadores um lançamento de temporada completa para esta temporada.",
  "series.interactiveSearchSeason": "Buscar temporada",
  "help.seasonInteractiveSearchTooltip":
    "Buscar agora a temporada inteira e escolher qual lançamento colocar na fila.",
  "label.refresh": "Atualizar",
  "label.loadMore": "Carregar mais",
  "label.refreshing": "Atualizando…",
  "label.retry": "Tentar novamente",
  "label.save": "Salvar",
  "label.saving": "Salvando…",
  "label.loading": "Carregando…",
  "label.moveUp": "Mover para cima",
  "label.moveDown": "Mover para baixo",
  "label.update": "Atualizar",
  "label.name": "Nome",
  "label.load": "Carregar",
  "label.edit": "Editar",
  "label.delete": "Excluir",
  "label.account": "Conta",
  "label.actions": "Ações",
  "label.advanced": "Avançado",
  "label.custom": "Personalizado",
  "label.create": "Criar",
  "label.cancel": "Cancelar",
  "folderBrowser.selectPath": "Selecionar caminho",
  "folderBrowser.go": "Ir",
  "folderBrowser.descriptionFileOrFolder":
    "Navegue pelos caminhos no host do Scryer e selecione um arquivo ou pasta.",
  "folderBrowser.descriptionFile":
    "Navegue pelos caminhos no host do Scryer e selecione um arquivo.",
  "folderBrowser.descriptionFolder":
    "Navegue pelos caminhos no host do Scryer e selecione uma pasta.",
  "folderBrowser.loading": "Carregando pastas",
  "folderBrowser.emptyFilesAndFolders": "Nenhum arquivo ou subdiretório",
  "folderBrowser.emptyFolders": "Nenhum subdiretório",
  "folderBrowser.error": "Não foi possível navegar pelo caminho.",
  "folderBrowser.browseRoot": "Navegar em /",
  "folderBrowser.selectFolder": "Selecionar pasta",
  "folderBrowser.newFolder": "Nova pasta",
  "folderBrowser.newFolderName": "Nome da pasta",
  "folderBrowser.create": "Criar",
  "folderBrowser.newFolderFailed": "Não foi possível criar a pasta.",
  "label.discard": "Descartar alterações",
  "error.reason.FOLDER_CREATE_NAME_REQUIRED": "Digite um nome para a pasta.",
  "error.reason.FOLDER_CREATE_NAME_RESERVED":
    "Esse nome é reservado e não pode ser usado em uma pasta.",
  "error.reason.FOLDER_CREATE_NAME_INVALID_CHARACTERS":
    'Nomes de pasta não podem conter / \\ : * ? " < > | nem caracteres de controle.',
  "error.reason.FOLDER_CREATE_NAME_TRAILING_DOT":
    "Nomes de pasta não podem terminar com ponto.",
  "error.reason.FOLDER_CREATE_NAME_HIDDEN":
    "Nomes de pasta não podem começar com ponto, porque a pasta ficaria oculta.",
  "error.reason.FOLDER_CREATE_NAME_TOO_LONG":
    "Esse nome é longo demais para esta unidade.",
  "error.reason.FOLDER_CREATE_NAME_NOT_ALLOWED":
    "Esta unidade não aceita esse nome. Tente um mais simples.",
  "error.reason.FOLDER_CREATE_PARENT_NOT_ABSOLUTE":
    "Escolha um caminho de pasta absoluto.",
  "error.reason.FOLDER_CREATE_PARENT_MISSING":
    "A pasta atual não existe mais ou não pode ser acessada.",
  "error.reason.FOLDER_CREATE_PARENT_NOT_DIRECTORY":
    "O caminho atual é um arquivo, não uma pasta.",
  "error.reason.FOLDER_CREATE_ALREADY_EXISTS":
    "Já existe um arquivo ou uma pasta com esse nome aqui. Algumas unidades não diferenciam maiúsculas de minúsculas.",
  "error.reason.FOLDER_CREATE_PERMISSION_DENIED":
    "O Scryer não tem permissão para criar pastas aqui. Verifique as permissões da pasta para o usuário que executa o Scryer (PUID e PGID no Docker).",
  "error.reason.FOLDER_CREATE_READ_ONLY":
    "Esta unidade é somente leitura. Se o Scryer roda no Docker, verifique se o volume não está montado como somente leitura (:ro).",
  "error.reason.FOLDER_CREATE_DISK_FULL":
    "A unidade está cheia ou a cota de armazenamento acabou.",
  "error.reason.FOLDER_CREATE_FOLDER_FULL":
    "Esta pasta já tem tantas subpastas quanto a unidade permite.",
  "error.reason.FOLDER_CREATE_NOT_SUPPORTED":
    "Este local não permite criar pastas.",
  "error.reason.FOLDER_CREATE_DRIVE_UNAVAILABLE":
    "A unidade ou o compartilhamento de rede não está respondendo. Verifique se está conectado e montado.",
  "error.reason.FOLDER_CREATE_FAILED":
    "O Scryer não conseguiu criar a pasta. O log do servidor tem os detalhes.",
  "error.reason.INTERFACE_CATALOG_FILTER_BLANK":
    "As entradas do filtro do catálogo não podem ficar em branco.",
  "error.reason.INTERFACE_CATALOG_RATING_INVALID":
    "Escolha uma avaliação mínima entre 0 e 10.",
  "error.reason.INTERFACE_CATALOG_TAG_FILTER_INVALID":
    "Escolha tags do catálogo válidas.",
  "error.reason.INTERFACE_CATALOG_YEARS_INVALID":
    "O ano mínimo não pode ser maior que o ano máximo.",
  "error.reason.INTERFACE_CONFIG_KEY_REQUIRED":
    "Informe uma chave de configuração.",
  "error.reason.INTERFACE_CONFIG_NUMBER_INVALID":
    "Informe um número finito válido.",
  "error.reason.INTERFACE_CONFIG_VALUE_AMBIGUOUS":
    "Informe exatamente um valor de configuração.",
  "error.reason.INTERFACE_CONFIG_VALUE_OUT_OF_RANGE":
    "O valor de configuração está fora do intervalo permitido.",
  "error.reason.INTERFACE_CUSTOM_JOB_ID_REQUIRED":
    "Escolha a tarefa personalizada a executar.",
  "error.reason.INTERFACE_CUSTOM_JOB_ID_UNEXPECTED":
    "Um identificador de tarefa personalizada só pode ser usado com uma tarefa personalizada.",
  "error.reason.INTERFACE_DISCOVERY_FACET_UNSUPPORTED":
    "Escolha um tipo de mídia compatível.",
  "error.reason.INTERFACE_DISCOVERY_FILTER_BLANK":
    "As entradas do filtro de descoberta não podem ficar em branco.",
  "error.reason.INTERFACE_DISCOVERY_LIMIT_INVALID":
    "Escolha um número válido de resultados por seção.",
  "error.reason.INTERFACE_DISCOVERY_SECTION_BLANK":
    "Escolha uma seção de descoberta para abrir.",
  "error.reason.INTERFACE_DISCOVERY_RATING_INVALID":
    "Escolha uma avaliação mínima entre 0 e 10.",
  "error.reason.INTERFACE_DISCOVERY_SURFACE_UNSUPPORTED":
    "Escolha uma superfície de descoberta compatível.",
  "error.reason.INTERFACE_DISCOVERY_YEARS_INVALID":
    "O ano mínimo não pode ser maior que o ano máximo.",
  "error.reason.INTERFACE_DOWNLOAD_CLIENT_NOT_FOUND":
    "Não foi possível encontrar o cliente de download.",
  "error.reason.INTERFACE_DOWNLOAD_CLIENT_PROVIDER_MISMATCH":
    "O cliente de download selecionado usa outro tipo de provedor.",
  "error.reason.INTERFACE_DOWNLOAD_ID_INVALID":
    "O identificador do download é inválido.",
  "error.reason.INTERFACE_HISTORY_EVENT_TYPE_INVALID":
    "Escolha um tipo de evento do histórico do título compatível.",
  "error.reason.INTERFACE_IDEMPOTENCY_KEY_DUPLICATE":
    "Cada solicitação deve ter uma chave de idempotência única.",
  "error.reason.INTERFACE_IDEMPOTENCY_KEY_REQUIRED":
    "Uma chave de idempotência é obrigatória.",
  "error.reason.INTERFACE_IMPORT_LIBRARY_FACET_MISMATCH":
    "A biblioteca selecionada tem outro tipo de mídia.",
  "error.reason.INTERFACE_IMPORT_MAPPING_DUPLICATE":
    "Cada raiz de origem só pode ser mapeada uma vez.",
  "error.reason.INTERFACE_IMPORT_MAPPING_FACET_MISMATCH":
    "O mapeamento tem um tipo de mídia incompatível.",
  "error.reason.INTERFACE_IMPORT_MAPPING_INCOMPLETE":
    "Mapeie todas as raízes de origem antes de continuar.",
  "error.reason.INTERFACE_IMPORT_MAPPING_REQUIRED":
    "Conecte uma origem ou adicione um mapeamento.",
  "error.reason.INTERFACE_IMPORT_MAPPING_ROOT_UNKNOWN":
    "Reconecte para descobrir a raiz de origem antes de mapeá-la.",
  "error.reason.INTERFACE_IMPORT_MAPPING_SOURCE_INCOMPLETE":
    "O mapeamento da origem exige uma chave e um tipo de origem.",
  "error.reason.INTERFACE_IMPORT_MAPPING_SOURCE_MISMATCH":
    "O mapeamento não corresponde à origem conectada.",
  "error.reason.INTERFACE_IMPORT_MAPPING_SOURCE_UNSELECTED":
    "O mapeamento se refere a uma origem que não foi selecionada.",
  "error.reason.INTERFACE_IMPORT_PROWLARR_SOURCE_CONFLICT":
    "Escolha uma única origem Prowlarr.",
  "error.reason.INTERFACE_IMPORT_ROOT_LIBRARY_MISMATCH":
    "Escolha uma raiz que pertença à biblioteca selecionada.",
  "error.reason.INTERFACE_IMPORT_SOURCE_NOT_READY":
    "Aguarde a descoberta da origem terminar antes de continuar.",
  "error.reason.INTERFACE_IMPORT_SOURCE_REQUIRED":
    "Conecte pelo menos uma origem Arr ou Prowlarr.",
  "error.reason.INTERFACE_IMPORT_URL_REQUIRED":
    "Informe a URL base da instância Arr.",
  "error.reason.INTERFACE_INDEXER_ERROR_LIMIT_INVALID":
    "Escolha entre 1 e 100 erros de indexador.",
  "error.reason.INTERFACE_INTERACTIVE_SESSION_REQUIRED":
    "Entre com uma sessão interativa para continuar.",
  "error.reason.INTERFACE_LIST_EPISODE_POLICY_INVALID":
    "Escolha uma política de episódios para uma lista de séries ou animes.",
  "error.reason.INTERFACE_LIST_EXCLUSIONS_INVALID":
    "Escolha exclusões canônicas válidas.",
  "error.reason.INTERFACE_LIST_EXCLUSION_TARGET_REQUIRED":
    "Escolha a lista a excluir.",
  "error.reason.INTERFACE_LIST_FACET_REQUIRED":
    "Escolha um tipo de mídia para este filtro de lista.",
  "error.reason.INTERFACE_LIST_LANGUAGE_UNSUPPORTED":
    "Escolha um idioma original compatível.",
  "error.reason.INTERFACE_LIST_NOT_PUBLIC":
    "Somente listas públicas podem ser seguidas aqui.",
  "error.reason.INTERFACE_LIST_RATING_LIMIT_EXCEEDED":
    "Reduza o número de filtros de avaliação mínima.",
  "error.reason.INTERFACE_LIST_RATING_OUT_OF_RANGE":
    "Escolha uma avaliação mínima dentro da escala da fonte.",
  "error.reason.INTERFACE_LIST_RATING_SCALE_REQUIRED":
    "Escolha uma escala para o filtro de avaliação.",
  "error.reason.INTERFACE_LIST_RATING_SOURCE_UNSUPPORTED":
    "Escolha uma fonte de avaliação compatível.",
  "error.reason.INTERFACE_LIST_RATING_VALUE_REQUIRED":
    "Informe um valor para o filtro de avaliação.",
  "error.reason.INTERFACE_LOCATION_DESTINATION_INVALID":
    "Escolha um caminho de destino ou uma raiz, não os dois.",
  "error.reason.INTERFACE_LOCATION_TARGET_INVALID":
    "Escolha títulos ou uma raiz de biblioteca.",
  "error.reason.INTERFACE_LOGIN_MFA_CONFLICT":
    "Escolha requisitos de MFA consistentes para este método de login.",
  "error.reason.INTERFACE_LOGIN_MFA_REQUIRED":
    "Escolha um requisito de MFA para o login com Jellyfin.",
  "error.reason.INTERFACE_LIFECYCLE_RULE_NOT_FOUND":
    "Não foi possível encontrar a regra de ciclo de vida.",
  "error.reason.INTERFACE_METADATA_DATE_INVALID":
    "Informe uma data de metadados válida.",
  "error.reason.INTERFACE_METADATA_ID_INVALID":
    "Informe um identificador de metadados válido.",
  "error.reason.INTERFACE_NOTIFICATION_CHANNEL_NOT_FOUND":
    "Não foi possível encontrar o canal de notificação.",
  "error.reason.INTERFACE_PROXY_PROTOCOL_UNSUPPORTED":
    "Escolha um protocolo de proxy compatível.",
  "error.reason.INTERFACE_PROXY_PROVIDER_UNSUPPORTED":
    "Escolha um provedor de proxy compatível.",
  "error.reason.INTERFACE_PROXY_TIMEOUT_INVALID":
    "O tempo limite da solicitação deve ser positivo.",
  "error.reason.INTERFACE_QUALITY_PROFILE_ID_REQUIRED":
    "Informe um identificador de perfil de qualidade.",
  "error.reason.INTERFACE_QUALITY_PROFILE_NAME_REQUIRED":
    "Informe um nome de perfil de qualidade.",
  "error.reason.INTERFACE_QUALITY_PROFILE_PACK_MIN_MISSING_EPISODES_INVALID":
    "Informe pelo menos 1 para o mínimo de episódios ausentes de um pacote.",
  "error.reason.INTERFACE_QUALITY_PROFILE_SERIES_PACK_MIN_MISSING_PERCENT_INVALID":
    "Informe uma porcentagem de 0 a 100 para pacotes de várias temporadas.",
  "error.reason.INTERFACE_QUALITY_PROFILE_TIERS_REQUIRED":
    "Adicione pelo menos um nível de qualidade.",
  "error.reason.INTERFACE_QUALITY_PROFILE_VALUE_INVALID":
    "Informe um valor de perfil de qualidade válido.",
  "error.reason.INTERFACE_RELEASE_EXTRA_INVALID":
    "Os dados extras do lançamento devem ser um objeto JSON.",
  "error.reason.INTERFACE_RELEASE_SEARCH_EPISODE_INCOMPLETE":
    "Escolha uma temporada e um episódio.",
  "error.reason.INTERFACE_RELEASE_SEARCH_MOVIE_SCOPE_INVALID":
    "A busca de um filme da série não pode incluir temporada nem episódio.",
  "error.reason.INTERFACE_RELEASE_SEARCH_QUERY_UNSUPPORTED":
    "Esta busca aceita um título, não texto livre. Faça uma busca de texto livre como busca interativa.",
  "error.reason.INTERFACE_RELEASE_SEARCH_TITLE_REQUIRED":
    "Escolha um título para buscar lançamentos.",
  "error.reason.INTERFACE_REQUEST_LEASE_CONFLICT":
    "Escolha uma duração de concessão ou uma concessão ilimitada, não as duas.",
  "error.reason.INTERFACE_RESERVED_TAG":
    "Use as opções do título para alterar tags reservadas.",
  "error.reason.INTERFACE_RESTORE_SETUP_REQUIRED":
    "A restauração só está disponível antes de concluir a configuração inicial.",
  "error.reason.INTERFACE_RESTORE_UNAVAILABLE":
    "A restauração não está disponível nesta instalação.",
  "error.reason.INTERFACE_RESTORE_UPLOAD_ID_INVALID":
    "Inspecione o pacote de restauração novamente antes de continuar.",
  "error.reason.INTERFACE_RESTORE_UPLOAD_INVALID":
    "O pacote de restauração enviado é inválido.",
  "error.reason.INTERFACE_RESTORE_UPLOAD_NOT_FOUND":
    "Não foi possível encontrar o envio da restauração. Inspecione o pacote novamente.",
  "error.reason.INTERFACE_ROOT_FOLDER_REQUIRED": "Escolha uma pasta raiz.",
  "error.reason.INTERFACE_RULE_EXCLUSION_SUBJECT_REQUIRED":
    "Escolha um assunto para exclusões de episódios ou temporadas.",
  "error.reason.INTERFACE_RULE_PREVIEW_TARGET_CONFLICT":
    "Escolha uma regra salva ou um critério não salvo, não os dois.",
  "error.reason.INTERFACE_RULE_PREVIEW_TARGET_REQUIRED":
    "Escolha uma regra salva ou forneça um rascunho com a ação.",
  "error.reason.INTERFACE_RULE_SCOPE_CONFLICT":
    "Escolha títulos ou uma biblioteca, não os dois.",
  "error.reason.INTERFACE_RULE_SCOPE_REQUIRED":
    "Escolha títulos ou uma biblioteca para a prévia.",
  "error.reason.INTERFACE_RULE_SOURCE_REQUIRED":
    "Informe o código-fonte da regra para ver a prévia deste critério.",
  "error.reason.INTERFACE_RULE_SUBJECT_SELECTION_INVALID":
    "Selecione títulos ao selecionar assuntos, sem selecionar uma biblioteca.",
  "error.reason.INTERFACE_SCRIPT_ACKNOWLEDGEMENT_REQUIRED":
    "Confirme a execução do script de shell embutido.",
  "error.reason.INTERFACE_SCRIPT_NOT_FOUND":
    "Não foi possível encontrar o script.",
  "error.reason.INTERFACE_SCRIPT_PATH_NOT_ABSOLUTE":
    "O caminho do script deve ser absoluto.",
  "error.reason.INTERFACE_SCRIPT_PATH_REQUIRED":
    "Informe o caminho do arquivo do script.",
  "error.reason.INTERFACE_SCRIPT_SCHEDULE_INCOMPLETE":
    "Preencha os campos obrigatórios deste agendamento.",
  "error.reason.INTERFACE_SCRIPT_TRIGGER_IMMUTABLE":
    "Crie um novo script para usar outro gatilho.",
  "error.reason.INTERFACE_SCRIPT_TYPE_INVALID":
    "Escolha um tipo de script de pós-processamento compatível.",
  "error.reason.INTERFACE_SUBTITLE_DELETE_CONFIRMATION_REQUIRED":
    "Veja a prévia e confirme os arquivos de legenda antes de excluí-los.",
  "error.reason.INTERFACE_TAG_NOT_FOUND":
    "Não foi possível encontrar a tag do título.",
  "error.reason.INTERFACE_TIMESTAMP_INVALID":
    "Informe um carimbo de data/hora válido.",
  "error.reason.INTERFACE_UPGRADE_INELIGIBLE":
    "Esta instalação não é elegível para a atualização solicitada.",
  "error.libraryScanAlreadyRunning":
    "Uma verificação da biblioteca já está em andamento.",
  "error.externalImportSessionGone":
    "Esta sessão de importação expirou. Reconecte para continuar.",
  "error.tagAlreadyExists": "Já existe uma tag com este nome.",
  "error.ruleTargetsPerson":
    "É necessário gerenciar permissões para usar campos do solicitante em uma regra.",
  "error.rulePackUpToDate": "Este pacote de regras já está atualizado.",
  "error.lifecycleArmCountMismatch":
    "A contagem de candidatos mudou. Revise e confirme a contagem atual novamente.",
  "error.mfaStepUpRequired":
    "A verificação das configurações expirou. Informe um código do autenticador para continuar.",
  "error.reauthenticationRequired": "Confirme sua identidade para continuar.",
  "error.rateLimited": "Solicitações demais. Tente novamente em instantes.",
  "error.authenticationRequired": "Entre para continuar.",
  "error.internal": "Erro interno do servidor",
  "error.internalReference":
    "Erro interno do servidor. ID de referência: {{id}}",
  "error.disconnected": "Desconectado",
  "label.clear": "Limpar",
  "label.add": "Adicionar",
  "label.remove": "Remover",
  "label.yes": "Sim",
  "label.no": "Não",
  "label.filter": "Filtro",
  "label.filterOptions": "Filtrar opções",
  "label.noMatchingOptions": "Nenhuma opção correspondente",
  "label.filters": "Filtros",
  "label.enabled": "Habilitado",
  "label.disabled": "Desabilitado",
  "label.createEnabled": "Criar habilitada",
  "label.createDisabled": "Criar desabilitada",
  "unit.seconds": "segundos",
  "label.enable": "Habilitar",
  "label.disable": "Desabilitar",
  "label.version": "Versão",
  "label.type": "Tipo",
  "label.title": "Título",
  "label.status": "Status",
  "label.duration": "Duração",
  "label.output": "Saída",
  "label.testConnection": "Testar conexão",
  "external.openOn": "Abrir em {{site}}",
  "label.unknown": "Desconhecido",
  "label.multiEpisodePack": "Pacote de vários episódios",
  "label.multiEpisodePackHint":
    "Este lançamento abrange mais do que o episódio que você buscou.",
  "label.unchanged": "Inalterado",
  "label.deleting": "Excluindo…",
  "label.default": "padrão",
  "label.language": "Idioma",
  "label.movies": "Filmes",
  "label.series": "Séries",
  "label.anime": "Anime",
  "label.unknownType": "tipo desconhecido",
  "label.yearUnknown": "ano desconhecido",
  "label.noArt": "sem capa",
  "label.none": "Nenhum",
  "color.magenta": "Magenta",
  "color.crab": "Caranguejo",
  "nav.dashboard": "Painel",
  "nav.movies": "Filmes",
  "nav.series": "Séries",
  "nav.anime": "Anime",
  "nav.discovery": "Descoberta",
  "nav.activity": "Atividade",
  "nav.calendar": "Calendário",
  "nav.settings": "Configurações",
  "nav.library": "Biblioteca",
  "nav.catalog": "Catálogo",
  "nav.import": "Importar",
  "nav.requests": "Solicitações",
  "requests.empty": "Nenhuma solicitação pendente para este filtro.",
  "requests.emptyMine": "Nenhuma solicitação para este filtro.",
  "requests.mode.admin": "Fila",
  "requests.mode.mine": "Minhas",
  "requests.approve": "Aprovar",
  "requests.approveTitle": "Aprovar solicitação",
  "requests.approvedQualityProfile": "Perfil de qualidade aprovado",
  "requests.approvedMonitorType": "Monitoramento aprovado",
  "requests.dismiss": "Dispensar",
  "requests.reopen": "Reabrir",
  "requests.requesterFilter.label": "Solicitante",
  "requests.requesterFilter.all": "Todos os solicitantes",
  "status.requestReopened": "Solicitação de {{name}} reaberta.",
  "requests.modify": "Modificar",
  "requests.modifyTitle": "Modificar solicitação",
  "requests.saveChanges": "Salvar alterações",
  "requests.cancelRequest": "Cancelar solicitação",
  "requests.requesters": "Solicitantes",
  "requests.requestedQualityProfile": "Perfil de qualidade solicitado",
  "nav.logs": "Logs",
  "nav.serviceLogs": "Logs do serviço",
  "nav.auditLogs": "Logs de auditoria",
  "nav.users": "Usuários",
  "nav.securityAccess": "Segurança e acesso",
  "nav.mobileTitle": "Navegação do Scryer",
  "nav.mobileDescription": "Navegação principal do Scryer",
  "nav.mobileTrigger": "Abrir navegação",
  "nav.group.overview": "Visão geral",
  "nav.group.catalogs": "Catálogos",
  "nav.group.discover": "Descobrir",
  "nav.group.requests": "Solicitações",
  "nav.group.automation": "Automação",
  "nav.group.integrations": "Integrações",
  "nav.group.system": "Sistema",
  "nav.group.more": "Mais",

  "dashboard.commandDescription": "Visão geral das operações",
  "dashboard.greetingMorning": "Bom dia, {{name}}",
  "dashboard.greetingAfternoon": "Boa tarde, {{name}}",
  "dashboard.greetingEvening": "Boa noite, {{name}}",
  "dashboard.attentionCount": "{{count}} itens precisam de atenção",
  "dashboard.attentionCountOne": "1 item precisa de atenção",
  "dashboard.allClear": "Está tudo funcionando bem.",
  "dashboard.sourceRequests": "solicitações",
  "dashboard.sourceImports": "importações",
  "dashboard.sourcePlugins": "plugins",
  "dashboard.sourceIndexers": "indexadores",
  "dashboard.pluginUpdateCount": "{{count}} atualizações de plugins",
  "dashboard.pluginUpdateCountOne": "1 atualização de plugin",
  "dashboard.pluginBreaking": "Incompatível",
  "dashboard.pluginUpdateAll": "Atualizar tudo",
  "dashboard.pluginManage": "Gerenciar",
  "dashboard.statLibrary": "Biblioteca",
  "dashboard.statWindow": "24 h",
  "dashboard.metricMovies": "filmes",
  "dashboard.metricSeries": "séries",
  "dashboard.metricAnime": "animes",
  "dashboard.metricQueued": "na fila",
  "dashboard.metricUpgrades": "melhorias",
  "dashboard.metricImported": "importados",
  "dashboard.metricFailed": "falhas",
  "dashboard.deltaHint": "Variação em relação às 24 horas anteriores",
  "dashboard.manualImports": "Importações manuais",
  "dashboard.recentlyImported": "Importados recentemente",
  "dashboard.storage": "Armazenamento",
  "dashboard.activeQueue": "Fila ativa",
  "dashboard.viewAll": "Tudo",
  "dashboard.approveRequest": "Aprovar {{name}}",
  "dashboard.dismissRequest": "Descartar {{name}}",
  "dashboard.upgradeBadge": "Melhoria",
  "dashboard.newImportBadge": "Nova importação",
  "dashboard.emptyRequests": "Nenhuma solicitação aguardando.",
  "dashboard.emptyImports": "Nenhuma importação precisa de atenção.",
  "dashboard.emptyImported": "Nada foi importado ainda.",
  "dashboard.emptyIndexers": "Nenhum indexador configurado.",
  "dashboard.emptyClients": "Nenhum cliente de download configurado.",
  "dashboard.emptyStorage": "Nenhuma pasta raiz configurada.",
  "dashboard.emptyQueue": "Nenhum download em andamento.",
  "dashboard.columnIndexer": "Indexador",
  "dashboard.columnSearch": "Buscas",
  "dashboard.columnGrab": "Capturas",
  "dashboard.columnFail": "Falhas",
  "dashboard.columnQuota": "Cota",
  "dashboard.columnStatus": "Status",
  "dashboard.columnClient": "Cliente",
  "dashboard.columnActive": "Ativos",
  "dashboard.columnQueue": "Fila",
  "dashboard.healthCount": "{{healthy}}/{{total}} saudáveis",
  "dashboard.erroringCount": "{{count}} com erro",
  "dashboard.erroringCountOne": "1 com erro",
  "dashboard.downCount": "{{count}} fora do ar",
  "dashboard.downCountOne": "1 fora do ar",
  "dashboard.unmetered": "Sem cota",
  "dashboard.statusOk": "OK",
  "dashboard.statusError": "Erro",
  "dashboard.rootCount": "{{count}} raízes",
  "dashboard.rootCountOne": "1 raiz",
  "dashboard.storageFree": "{{size}} livres",
  "dashboard.storageCaveatDockerDesktop":
    "O Docker Desktop informa o disco principal do Mac para esta pasta. O espaço livre real pode ser diferente.",
  "dashboard.storageUnavailable": "Uso indisponível",
  "dashboard.storageUsage": "{{used}}/{{total}} TiB",
  "dashboard.storageLibrarySize": "{{size}} nesta biblioteca",
  "dashboard.storageRootSize": "{{size}} aqui",
  "dashboard.storageRingHint":
    "Esta pasta ocupa {{folder}}% do disco. O disco está {{disk}}% cheio.",
  "dashboard.tagLow": "BAIXO",
  "dashboard.tagCrit": "CRÍT",
  "dashboard.queueCount": "{{count}} ativos",
  "dashboard.queueCountOne": "1 ativo",
  "dashboard.columnType": "Tipo",
  "dashboard.requestedBy": "Solicitado por {{names}}",
  "dashboard.panel.stats": "Visão geral",
  "dashboard.panel.statsDescription":
    "Tamanho da biblioteca e as capturas e importações das últimas 24 horas.",
  "dashboard.panel.requestsDescription":
    "Solicitações aguardando aprovação, das mais antigas para as mais recentes.",
  "dashboard.panel.manualImportsDescription":
    "Downloads que não puderam ser importados sozinhos.",
  "dashboard.panel.recentlyImportedDescription":
    "Os títulos e episódios adicionados mais recentemente à biblioteca.",
  "dashboard.panel.indexersDescription":
    "Saúde dos indexadores, buscas, capturas e cota da API.",
  "dashboard.panel.downloadClientsDescription":
    "Saúde dos clientes de download e atividade em tempo real.",
  "dashboard.panel.storageDescription": "Espaço usado em cada pasta raiz.",
  "dashboard.panel.activeQueueDescription":
    "O que está sendo baixado agora e quanto falta.",
  "dashboard.recycleBin": "Exclusão pendente",
  "dashboard.panel.recycleBinDescription":
    "Arquivos da lixeira com exclusão permanente prevista para as próximas 72 horas, incluindo itens atrasados.",
  "dashboard.recycleBinEmpty":
    "Nenhum item da lixeira tem exclusão prevista para as próximas 72 horas.",
  "dashboard.recycleBinWindow": "Próximas 72 horas",
  "dashboard.recycleBinDueNow": "Agora",
  "dashboard.recycleBinDueIn": "Em {{hours}} h",
  "dashboard.lifecycleUpcoming": "Próximas ações do ciclo de vida",
  "dashboard.panel.lifecycleUpcomingDescription":
    "Ações que as regras de ciclo de vida ativadas estão prestes a executar, das mais próximas para as mais distantes. Adicione o painel mais de uma vez para acompanhar ações diferentes.",
  "dashboard.lifecycleUpcomingEmpty":
    "Nenhuma regra de ciclo de vida ativada tem uma ação prevista.",
  "dashboard.lifecycleUpcomingEmptyFiltered":
    "Nenhuma regra de ciclo de vida ativada tem uma destas ações prevista.",
  "dashboard.lifecycleUpcomingOff":
    "As regras de ciclo de vida estão desligadas nesta instância, então não há ações previstas.",
  "dashboard.lifecycleUpcomingPaused": "Ações pausadas",
  "dashboard.lifecycleUpcomingSettingsDescription":
    "Escolha quais ações este painel acompanha e qual é o nome dele.",
  "dashboard.lifecycleUpcomingName": "Nome do painel",
  "dashboard.lifecycleUpcomingAllActions": "Todas as ações",
  "dashboard.layout.edit": "Editar painel",
  "dashboard.layout.editing": "Editando o painel",
  "dashboard.layout.editHint":
    "Arraste os blocos para movê-los e arraste uma borda ou um canto para redimensioná-los.",
  "dashboard.layout.editHintStacked": "Arraste os blocos para reordená-los.",
  "dashboard.layout.panels": "Blocos",
  "dashboard.layout.reset": "Restaurar o padrão",
  "dashboard.layout.resetConfirmTitle": "Restaurar o painel?",
  "dashboard.layout.resetConfirmDescription":
    "Todos os tamanhos de tela voltam à disposição padrão. A sua disposição salva é removida.",
  "dashboard.layout.unsavedTitle": "Alterações do painel não salvas",
  "dashboard.layout.unsavedDescription":
    "Você reorganizou o painel sem salvar. Sair e descartar essas alterações?",
  "dashboard.layout.trayTitle": "Blocos do painel",
  "dashboard.layout.trayDescription":
    "Arraste um bloco para o painel ou adicione-o ao final.",
  "dashboard.layout.placed": "No painel",
  "dashboard.layout.addPanel": "Adicionar {{name}}",
  "dashboard.layout.dragPanel": "Arrastar {{name}} para o painel",
  "dashboard.layout.movePanel": "Mover {{name}}",
  "dashboard.layout.removePanel": "Remover {{name}}",
  "dashboard.layout.configurePanel": "Configurar {{name}}",
  "dashboard.layout.applyPanelSettings": "Aplicar",
  "dashboard.layout.empty":
    "Não há blocos no painel. Abra Blocos para adicionar alguns.",
  "dashboard.layout.saved": "Disposição do painel salva.",
  "dashboard.layout.saveFailed":
    "Não foi possível salvar a disposição do painel.",
  "dashboard.layout.resetDone": "Painel restaurado para a disposição padrão.",
  "dashboard.layout.resetFailed":
    "Não foi possível restaurar a disposição do painel.",
  "dashboard.layout.refusal.columnsOutOfRange":
    "Esta disposição usa uma quantidade de colunas que o servidor não aceita.",
  "dashboard.layout.refusal.tooManyPanels":
    "Esta disposição tem mais blocos do que o servidor permite.",
  "dashboard.layout.refusal.panelIdInvalid":
    "Esta disposição indica um bloco que o servidor não reconhece.",
  "dashboard.layout.refusal.panelIdDuplicate":
    "Esta disposição coloca o mesmo bloco duas vezes.",
  "dashboard.layout.refusal.outsideGrid":
    "Um bloco desta disposição fica fora da grade.",
  "dashboard.layout.refusal.sizeInvalid":
    "Um bloco desta disposição não tem largura ou altura.",
  "dashboard.layout.refusal.panelSettingsInvalid":
    "Um bloco desta disposição tem configurações que o servidor não consegue armazenar.",
  "discovery.failedToLoad": "Falha ao carregar a descoberta",
  "discovery.featured": "Em destaque",
  "discovery.add": "Adicionar",
  "discovery.request": "Solicitar",
  "discovery.requested": "Solicitado",
  "discovery.openFilters": "Abrir filtros",
  "discovery.closeFilters": "Fechar filtros",
  "discovery.filters": "Filtros",
  "discovery.contentType": "Tipo de conteúdo",
  "discovery.type.movies": "Filmes",
  "discovery.type.series": "Séries",
  "discovery.type.anime": "Anime",
  "discovery.genres": "Gêneros",
  "discovery.selectGenres": "Selecionar gêneros...",
  "discovery.tags": "Tags",
  "discovery.selectTags": "Selecionar tags...",
  "discovery.emptyTitle": "Ainda não há itens de descoberta",
  "discovery.emptyDescription":
    "Os feeds de descoberta aparecerão aqui quando a sincronização tiver dados.",
  "discovery.clearAll": "Limpar tudo",
  "discovery.releaseYear": "Ano de lançamento",
  "discovery.studio": "Estúdio",
  "discovery.section.newOnStreaming": "Novidades no streaming",
  "discovery.section.newOnPhysical": "Novidades em Blu-ray",
  "discovery.section.allTimeFavorites": "Favoritos de todos os tempos",
  "discovery.section.rightNow": "Em alta agora",
  "discovery.section.fromYourTaste": "Do seu gosto",
  "settings.profile": "Perfil",
  "settings.general": "Geral",
  "settings.backups": "Backups",
  "settings.enableFormLogin": "Ativar login",
  "settings.securityLoginSettings": "Configurações de login",
  "settings.securityPasswordMinLength": "Tamanho mínimo da senha",
  "settings.securitySessionDuration": "Login válido por",
  "settings.securitySessionDurationInvalid":
    "A duração da sessão deve ser um número inteiro de 1 a 365 dias.",
  "settings.securityPasswordMinLengthInvalid":
    "O tamanho mínimo da senha deve ser de pelo menos {{min}}.",
  "settings.openMediaServers": "Abrir Servidores de mídia",
  "settings.securitySkipLocalIps": "Ignorar para IPs locais",
  "settings.securitySkipLocalIpsHelp":
    "Quando ativado, chamadores de 10.0.0.0/8, 172.16.0.0/12 ou 192.168.0.0/16 podem acessar o Scryer sem fazer login.",
  "settings.securityMcpEnabled": "Permitir o servidor MCP",
  "settings.securityMcpEnabledHelp":
    "Permite que agentes de programação usem as skills do Scryer via MCP em /mcp com uma chave de API. Quando desligado, toda solicitação MCP é recusada; as chaves de API continuam funcionando com a API GraphQL.",
  "settings.securityMcpEnvOverride":
    "SCRYER_MCP_ENABLED está definida e decide se o servidor MCP responde. A opção salva passa a valer depois que a variável for removida.",
  "settings.securityLocalTrust": "Confiança na rede local",
  "settings.securityLocalTrustHelp":
    "Modo administrador aberto e Ignorar para IPs locais confiam em uma solicitação por causa do endereço de onde ela vem. Estas configurações restringem essa confiança.",
  "settings.securityLocalTrustProxyWarning":
    "Inseguro atrás de um proxy reverso que não encaminha os endereços dos clientes. Nesse caso, toda solicitação chega do endereço local do proxy e pula o login.",
  "settings.securityAuthlessProxyWarning":
    "Sem login, o Scryer aceita qualquer chamador vindo de um endereço local. Atrás de um proxy reverso que não encaminha os endereços dos clientes, todo visitante chega do endereço local do proxy e recebe acesso total.",
  "settings.securityRestrictLocalTrustToProxies":
    "Confiar em endereços encaminhados somente a partir de proxies confiáveis",
  "settings.securityRestrictLocalTrustToProxiesHelp":
    "Quando ativado, um proxy confiável listado só conta como local quando encaminha um endereço de cliente local, e cabeçalhos de encaminhamento de qualquer outro chamador não são confiáveis. Chamadores locais que se conectam diretamente continuam contando como locais. Exige pelo menos um proxy confiável.",
  "settings.securityLocalTrustAllowedHosts": "Nomes de host permitidos",
  "settings.securityLocalTrustAllowedHostsHelp":
    "Solicitações confiáveis pelo endereço devem indicar um endereço IP, localhost, o host da URL pública ou um destes nomes de host. Isso bloqueia DNS rebinding. Um nome por linha; deixe vazio para desligar a verificação.",
  "settings.securityMfaConfigStepUp":
    "Exigir confirmação por MFA para alterações de configuração",
  "settings.securityMfaConfigStepUpHelp":
    "Quando ativado, alterações de configuração do sistema e dos tipos de mídia exigem uma verificação por MFA recente.",
  "settings.securityMfaPasswordLogin": "Exigir MFA no login com senha",
  "settings.securityMfaPasswordLoginHelp":
    "Quando ativado, o login com nome de usuário e senha do Scryer exige um código de uso único. As passkeys não mudam.",
  "settings.securityTotpJellyfinLogin": "Exigir MFA no login com Jellyfin",
  "settings.securityTotpJellyfinLoginHelp":
    "Quando ativado, o login com repasse de senha do Jellyfin exige a passkey ou o fator autenticador do Scryer cadastrado pelo usuário.",
  "settings.securitySavedPreference": "Preferência salva",
  "settings.securityEffectiveMode": "Modo efetivo em execução",
  "settings.securityOverrideTitle": "Substituição da implantação ativa",
  "settings.securityOverrideDescription":
    "A configuração do ambiente está substituindo a preferência salva. Altere a configuração da implantação e reinicie o Scryer para usar outro modo de execução.",
  "settings.securityOverrideReason": "Origem da substituição: {{override}}",
  "settings.securityModeEnabled": "Login por formulário ativado",
  "settings.securityModeDisabled": "Modo administrador aberto",
  "settings.securityConfirmTitle": "Ativar o login por formulário?",
  "settings.securityConfirmDescription":
    "Digite sua senha antes que o Scryer passe a exigir login.",
  "settings.securityConfirmPassword": "Senha",
  "settings.securityConfirmAction": "Ativar",
  "settings.securitySetAdminPasswordTitle": "Definir a senha do administrador",
  "settings.securitySetAdminPasswordDescription":
    "Sua conta ainda não tem senha. Escolha uma agora e o Scryer ativará o login com ela.",
  "settings.securitySetAdminPasswordAction": "Definir senha e ativar",
  "settings.securitySetAdminPasswordMinLength":
    "Pelo menos {{count}} caracteres.",
  "settings.securityPasswordTooShort":
    "A senha deve ter pelo menos {{count}} caracteres.",
  "settings.securityDisableConfirmTitle": "Desativar o login por formulário?",
  "settings.securityDisableConfirmDescription":
    "O Scryer voltará ao modo administrador aberto depois de recarregar.",
  "settings.securityDisableConfirmAction": "Desativar",
  "settings.securityCredentialsInvalid": "Senha inválida.",
  "settings.securityCredentialsInsufficient":
    "Essa conta não pode gerenciar as configurações.",
  "settings.mfaStepUpTitle": "Verifique para abrir as configurações",
  "settings.securityAccessControl": "Controle de acesso",
  "profile.apiKeyMfaTitle": "Verifique para criar uma chave de API",
  "profile.apiKeyMfaDescription":
    "Informe um código do autenticador ou de recuperação para continuar criando sua chave de API.",
  "profile.apiKeyMfaCode": "Código do autenticador ou de recuperação",
  "settings.mfaStepUpDescription":
    "Informe um código do autenticador antes de ver ou alterar as configurações.",
  "settings.mfaStepUpSubmit": "Continuar",
  "settings.mfaStepUpVerifying": "Verificando...",
  "settings.mfaStepUpVerified": "Acesso às configurações verificado.",
  "settings.mfaStepUpFailed":
    "Não foi possível verificar esse código. Tente novamente.",
  "settings.mfaStepUpRequiredAgain":
    "A verificação das configurações expirou. Informe um novo código do autenticador para continuar.",
  "settings.mfaStepUpPolicyLoadFailed":
    "Não foi possível carregar o status da verificação das configurações",
  "settings.mfaStepUpPolicyLoadFailedDescription":
    "Tente novamente antes de ver ou alterar as configurações.",
  "settings.mfaStepUpPolicyRetry": "Tentar novamente",
  "settings.securityEnabledSuccess": "Login por formulário ativado.",
  "settings.securityDisabledSuccess":
    "Login por formulário desativado. Recarregando no modo administrador aberto…",
  "settings.securityPreferenceSaved": "Preferência de segurança salva.",
  "settings.securityLoadFailed":
    "Falha ao carregar as configurações de segurança.",
  "settings.securitySaveFailed":
    "Falha ao salvar as configurações de segurança.",
  "settings.externalAuthLoginEnabled": "Login ativado",
  "settings.mediaServerLoginRequiresFormLogin":
    "Ative o login por formulário antes de ativar o login pelo servidor de mídia.",
  "settings.openSecuritySettings": "Abrir configurações de segurança",
  "settings.externalAuthLinkingEnabled": "Vinculação ativada",
  "settings.externalAccountInvites": "Convites de contas externas",
  "settings.externalAccountInviteRequired":
    "Escolha um usuário e uma conta do servidor de mídia.",
  "settings.externalAccountInviteCreated": "Convite de conta externa criado.",
  "settings.externalAccountInviteFailed":
    "Falha ao criar o convite de conta externa.",
  "settings.mediaServerUser": "Usuário do servidor de mídia",
  "settings.mediaServerUserSearchPlaceholder":
    "Buscar usuários do servidor de mídia",
  "settings.mediaServerUserSearchFailed":
    "A busca de usuários do servidor de mídia falhou.",
  "settings.mediaServerUserPickerEmpty":
    "Nenhum usuário do servidor de mídia encontrado.",
  "settings.mediaServerUserPickerServerEmpty":
    "Nenhum usuário encontrado neste servidor.",
  "settings.previousExternalAccountInvites": "Convites anteriores",
  "settings.noExternalAccountInvites":
    "Ainda não há convites de contas externas.",
  "settings.externalAccountInviteStatusDisabled": "Desativado",
  "settings.externalAccountInviteStatusLoggedIn": "Conectado",
  "settings.externalAccountInviteStatusPending": "Pendente",
  "settings.externalAccountInviteStatusActive": "Ativo",
  "settings.externalAccountInviteProviderUser": "Usuário do provedor",
  "settings.externalAccountInviteCreatedAt": "Criado em",
  "settings.externalAccountInviteLastLogin": "Último login",
  "settings.provider": "Provedor",
  "settings.createInvite": "Criar convite",
  "settings.users": "Usuários",
  "settings.indexers": "Indexadores",
  "settings.indexerSearch": "Busca em indexadores",
  "settings.indexerClients": "Gerenciamento de clientes",
  "indexerClients.endpoints": "Endpoints",
  "indexerClients.existing": "Clientes de indexador",
  "indexerClients.none": "Ainda não há clientes de indexador.",
  "indexerClients.key": "Chave",
  "indexerClients.protocol.newznab": "Newznab",
  "indexerClients.protocol.torznab": "Torznab",
  "indexerClients.rotateConfirmTitle": "Trocar a chave de {{name}}?",
  "indexerClients.revokeConfirmTitle": "Revogar a chave de {{name}}?",
  "indexerClients.mfaTitle": "Verifique para alterar clientes de indexador",
  "indexerClients.mfaDescription":
    "Informe um código do autenticador ou de recuperação para continuar alterando clientes de indexador.",
  "indexerClients.secretOnce":
    "Salve esta chave agora. Ela não será mostrada novamente.",
  "indexerClients.apiKey": "Chave de API",
  "indexerClients.keyActive": "Chave ativa",
  "indexerClients.keyRevoked": "Chave revogada",
  "indexerClients.lastUsed": "Último uso",
  "indexerClients.never": "Nunca",
  "indexerClients.outcome.caps": "Resposta de recursos preparada",
  "indexerClients.outcome.search": "Resposta de busca preparada",
  "indexerClients.outcome.partial": "Resposta de busca parcial preparada",
  "indexerClients.outcome.artifact": "Download obtido",
  "indexerClients.outcome.refused": "Solicitação recusada",
  "indexerClients.outcome.unavailable":
    "Solicitação temporariamente indisponível",
  "indexerClients.outcome.failed": "A solicitação falhou",
  "indexerClients.outcome.unknown": "Resultado indisponível",
  "indexerClients.edit": "Editar cliente",
  "indexerClients.rotate": "Trocar chave",
  "indexerClients.revoke": "Revogar chave",
  "indexerClients.create": "Criar cliente",
  "indexerClients.name": "Nome do cliente",
  "indexerClients.protocols": "Protocolos permitidos",
  "indexerClients.grants": "Indexadores concedidos",
  "indexerClients.allCategories":
    "Permitir todas as categorias neste indexador",
  "indexerClients.grantAll": "Conceder todos os indexadores",
  "indexerClients.grantIndexer": "Indexador",
  "indexerClients.granted": "Concedido",
  "indexerClients.grantAllCategories": "Todas as categorias",
  "indexerClients.enableRequiresKey":
    "Troque a chave antes de ativar este cliente.",
  "indexerClients.error.enableRequiresKey":
    "A chave deste cliente foi revogada. Troque a chave antes de ativá-lo.",
  "indexerClients.categories": "Categorias permitidas",
  "indexerClients.noCategories":
    "Nenhuma categoria selecionada: este indexador não retornará resultados para o cliente.",
  "indexerClients.save": "Salvar cliente",
  "indexerClients.keyChangeWarning":
    "A chave atual e os links de obtenção dela deixarão de funcionar imediatamente. Atualize a ferramenta com uma nova chave para restaurar o acesso.",
  "indexerClients.error.session":
    "Entre com sua conta para gerenciar clientes de indexador. Ignorar o login para IPs locais não abrange chaves de clientes.",
  "indexerClients.error.permissions":
    "Todas as permissões do aplicativo são necessárias para gerenciar clientes de indexador.",
  "indexerClients.error.key":
    "A chave do cliente é inválida, foi revogada ou está desativada.",
  "indexerClients.error.unavailable":
    "O gerenciamento de clientes de indexador não está disponível.",
  "indexerClients.error.missing":
    "Este cliente não existe mais. Atualize a lista de clientes.",
  "indexerClients.error.changed":
    "Este cliente mudou. Atualize a lista de clientes e abra-o novamente antes de salvar.",
  "indexerClients.error.name":
    "Informe um nome de cliente de 1 a 120 bytes, sem caracteres de controle.",
  "indexerClients.error.grant":
    "Selecione indexadores individuais existentes uma vez cada, com restrições de categoria válidas.",
  "indexerClients.error.revision":
    "A capacidade de revisões deste cliente se esgotou.",
  "settings.pluginBeta": "Beta",
  "settings.pluginDeprecated": "Obsoleto",
  "settings.pluginBlocked": "Bloqueado",
  "settings.pluginBlockedNotRunning": "Não está em execução",
  "settings.pluginSource": "Código-fonte",
  "settings.pluginDocs": "Documentação",
  "settings.pluginInstallManually": "Instalar manualmente",
  "settings.pluginManualUploadTitle": "Envio de arquivo local",
  "settings.pluginManualUploadHelp":
    "Envie uma build local de plugin para iterar rapidamente. O Scryer aceita arquivos .wasm brutos e pacotes .wasm.zst.",
  "settings.pluginManualUploadSelect": "Escolher arquivo de plugin",
  "settings.pluginManualUploadInstall": "Revisar e instalar arquivo",
  "settings.pluginManualUploadNoFile": "Nenhum arquivo de plugin selecionado.",
  "settings.pluginManualUploadFormats": "Formatos aceitos: .wasm e .wasm.zst",
  "settings.pluginManualFileUnsupported":
    "O envio manual de plugin deve ser um arquivo .wasm ou .wasm.zst.",
  "settings.pluginManualUploadConfirmTitle":
    "Instalar arquivo de plugin local?",
  "settings.pluginManualUploadConfirmDescription":
    "Você está prestes a executar código de plugin local não verificado dentro do Scryer. Instale somente arquivos que você mesmo compilou ou nos quais confia explicitamente.",
  "settings.pluginManualUploadConfirmCheckbox":
    "Entendo que este plugin executará código personalizado com as permissões declaradas no manifesto dele.",
  "settings.pluginManualUploadConfirmAction": "Instalar plugin local",
  "settings.pluginManualRepoTitle": "Instalação por repositório do GitHub",
  "settings.pluginManualRepoHelp":
    "Instala um plugin não verificado diretamente de um repositório de plugins do GitHub que publica o formato de catálogo de plugins do Scryer.",
  "settings.pluginManualRepoUrl": "Repositório de plugin no GitHub",
  "settings.pluginInspectManual": "Inspecionar repositório",
  "settings.proxies": "Proxies",
  "settings.proxyUsername": "Usuário",
  "settings.proxyPassword": "Senha",
  "settings.proxyCredentialsStored": "Credenciais definidas",
  "settings.proxyCredentialUnchanged": "Sem alteração",
  "settings.proxyClearCredentials": "Limpar as credenciais salvas",
  "settings.proxyCredentialsHelp":
    "As credenciais são armazenadas criptografadas e nunca mais são exibidas. Deixe os dois campos vazios se o proxy não precisar de nenhuma.",
  "settings.proxyCredentialsStoredHelp":
    "Este proxy tem credenciais salvas. Deixe os campos vazios para mantê-las ou digite novos valores para substituí-las.",
  "settings.proxyRemoteDns": "Resolver DNS no proxy",
  "settings.proxyRemoteDnsHelp":
    "Resolver o DNS no proxy é o comportamento socks5h: o proxy resolve os nomes de host de destino, não esta máquina.",
  "settings.proxiesHelp":
    "Os proxies transportam o tráfego dos indexadores e clientes de download aos quais são atribuídos. Um solver responde aos desafios do navegador, um proxy padrão é um salto HTTP ou SOCKS, e um túnel estabelece o próprio transporte.",
  "settings.proxyFamilySolver": "Solver",
  "settings.proxyFamilyStandard": "Padrão",
  "settings.proxyFamilyTunnel": "Túnel",
  "settings.proxyFamilyOther": "Outros",
  "settings.proxyHealth": "Saúde",
  "settings.proxyLastError": "Último erro",
  "settings.proxyHealthHealthy": "Saudável",
  "settings.proxyHealthUnhealthy": "Com falhas",
  "settings.proxyEmpty": "Nenhum proxy configurado.",
  "settings.proxyTest": "Testar",
  "settings.proxyTestTitle": "Testar {{name}}",
  "settings.proxyTestUrl": "URL de teste",
  "settings.proxyTestDescription":
    "Busca esta URL pelo proxy salvo e mostra o IP público informado pelo endpoint.",
  "settings.proxyTestSolverDescription":
    "Pede ao solucionador que busque esta URL e mostra o IP de saída dele. Isso verifica a busca, mas não confirma a resolução de desafios nem a rota usada pelo restante do tráfego do Scryer.",
  "settings.proxyTestRunning": "Testando a conexão de saída…",
  "settings.proxyTestExitIp": "IP de saída do proxy",
  "settings.proxyTestSolverIp": "IP de saída do solucionador",
  "settings.proxyTestNoIp": "A resposta não continha um IP reconhecível.",
  "settings.proxyTimeout": "Tempo limite",
  "settings.proxyCreateNew": "Conectar proxy",
  "settings.proxyCreate": "Criar proxy",
  "settings.proxyUpdate": "Atualizar proxy",
  "settings.proxyDeleteConfirmDescription": "Excluir o proxy {{name}}?",
  "settings.proxyValidation": "O nome e a URL base são obrigatórios.",
  "settings.proxyEndpoint": "Endpoint",
  "settings.proxyEndpointHelp":
    "ssh://host:porta. A porta 22 é usada quando você a omite.",
  "settings.proxyAssignment": "Proxy",
  "settings.proxyDirect": "Direto (sem proxy)",
  "settings.proxyMissing": "Proxy ausente",
  "settings.proxyMissingHelp": "O proxy atribuído não foi encontrado.",
  "settings.proxyDisabledHelp": "O proxy atribuído está desativado.",
  "settings.proxyDisabledSuffix": "(desativado)",
  "settings.proxyClearPassword": "Limpar a senha armazenada",
  "settings.proxyTunnelAuthHelp":
    "SSH exige um nome de usuário e uma chave privada Ed25519 ou ML-DSA. A autenticação por senha não é aceita.",
  "settings.proxyPrivateKey": "Chave privada",
  "settings.proxyPrivateKeyHelp":
    "chaves privadas Ed25519 e ML-DSA (ssh-mldsa44-ed25519) são aceitas; gere uma com `ssh-keygen -t mldsa44-ed25519` (OpenSSH 10.6 ou mais recente) ou `ssh-keygen -t ed25519` e cole aqui a chave privada do OpenSSH",
  "settings.proxyPrivateKeyStored": "Chave privada definida",
  "settings.proxyPrivateKeyUnchanged":
    "Há uma chave privada armazenada. Cole outra para substituí-la.",
  "settings.proxyClearPrivateKey": "Limpar a chave privada armazenada",
  "settings.proxyPrivateKeyPassphrase": "Senha da chave",
  "settings.proxyPrivateKeyPassphraseHelp":
    "Necessária apenas quando a chave privada é protegida por senha.",
  "settings.proxyHostKey": "Chave do host",
  "settings.proxyHostKeyPinnedAt": "Fixada em {{time}}.",
  "settings.proxyHostKeyUnpinned":
    "Ainda não fixada. A primeira conexão bem-sucedida fixa a chave do host do servidor.",
  "settings.proxyHostKeyReset": "Redefinir a chave do host",
  "settings.proxyHostKeyResetDescription":
    "Esquece a chave fixada. A próxima conexão confia na chave que o servidor oferecer e a fixa, então faça isso apenas quando souber que a chave do servidor realmente mudou.",
  "settings.proxyValidationTunnelUsername":
    "Um túnel precisa de um nome de usuário.",
  "settings.proxyValidationTunnelAuth":
    "Um túnel SSH exige uma chave privada Ed25519 ou ML-DSA.",
  "settings.downloadClientProxyHelp":
    "Qualquer tipo de proxy pode ser atribuído. Um solver de desafios não afeta um cliente nativo, cujas requisições não partem de um plugin.",
  "status.proxyCreated": "Proxy criado.",
  "status.proxyUpdated": "Proxy atualizado.",
  "status.proxyDeleted": "Proxy {{name}} excluído.",
  "status.proxyTestPassed": "Teste do proxy aprovado.",
  "status.proxyTestFailed": "Falha no teste do proxy.",
  "status.editingProxy": "Editando o proxy {{name}}.",
  "status.proxyHostKeyReset":
    "Chave do host redefinida para {{name}}. A próxima conexão a fixará novamente.",
  "settings.proxyEndpointHelpWireguard":
    "wireguard://host:porta. A porta 51820 é usada quando você a omite.",
  "settings.proxyPrivateKeyHelpWireguard":
    "As chaves do WireGuard têm 32 bytes em base64, exatamente como o `wg genkey` as imprime (44 caracteres terminados em `=`)",
  "settings.proxyPeerPublicKey": "Chave pública do par",
  "settings.proxyPeerPublicKeyHelp":
    "A linha `PublicKey` da seção `[Peer]` do servidor. Uma chave pública é pública, por isso é exibida por inteiro.",
  "settings.proxyPresharedKey": "Chave pré-compartilhada",
  "settings.proxyPresharedKeyHelp":
    "Opcional. A linha `PresharedKey`, quando o servidor usa uma.",
  "settings.proxyPresharedKeyStored": "Chave pré-compartilhada definida",
  "settings.proxyPresharedKeyUnchanged":
    "Há uma chave pré-compartilhada armazenada. Cole uma nova para substituí-la.",
  "settings.proxyClearPresharedKey":
    "Limpar a chave pré-compartilhada armazenada",
  "settings.proxyTunnelAddresses": "Endereços",
  "settings.proxyTunnelAddressesHelp":
    "A linha `Address` da seção `[Interface]`, por exemplo 10.6.0.2/32. Um por linha ou separados por vírgulas.",
  "settings.proxyTunnelDnsServers": "Servidores DNS",
  "settings.proxyTunnelDnsServersHelp":
    "Resolvedores opcionais alcançados pelo túnel, um por linha ou separados por vírgulas. Sem eles, os destinos precisam ser endereçados por IP.",
  "settings.proxyTunnelMtu": "MTU",
  "settings.proxyTunnelMtuHelp":
    "Opcional, entre {{min}} e {{max}}. Deixe em branco para o padrão de {{default}}.",
  "settings.proxyTunnelKeepalive": "Keepalive",
  "settings.proxyTunnelKeepaliveHelp":
    "Opcional, em segundos. Deixe em branco para o padrão de {{default}} ou use 0 para desligar o keepalive.",
  "settings.proxyTunnelPublicKey": "Chave pública deste túnel",
  "settings.proxyTunnelPublicKeyHelp":
    "Cole isto na seção `[Peer]` do servidor como a linha `PublicKey`.",
  "settings.proxyTunnelPublicKeyPending":
    "Gerada quando a chave privada for armazenada.",
  "settings.proxyTunnelPublicKeyCopy": "Copiar",
  "settings.proxyImportConfig": "Importar uma configuração do WireGuard",
  "settings.proxyImportConfigHelp":
    "Cole a configuração inteira que seu provedor de VPN forneceu, ou escolha o arquivo .conf, e os campos abaixo serão preenchidos a partir dela. Cada campo também aceita uma única linha colada.",
  "settings.proxyImportConfigApply": "Preencher o formulário",
  "settings.proxyImportConfigFile": "Escolher um arquivo",
  "status.proxyImportConfigFilled":
    "Formulário preenchido a partir da configuração do WireGuard.",
  "status.proxyImportConfigUnreadable":
    "Isso não parece uma configuração do WireGuard.",
  "status.proxyImportConfigFirstPeer":
    "Ela tem {{count}} peers; apenas o primeiro foi importado.",
  "status.proxyImportConfigIgnored":
    "{{keys}} ignorado, pois um proxy de túnel não usa isso.",
  "settings.proxyValidationWireguardPrivateKey":
    "O WireGuard precisa de uma chave privada.",
  "settings.proxyValidationWireguardPeerPublicKey":
    "O WireGuard precisa da chave pública do par.",
  "settings.proxyValidationWireguardAddresses":
    "O WireGuard precisa de pelo menos um endereço de interface, por exemplo 10.6.0.2/32.",
  "settings.proxyValidationWireguardKeyShape":
    "{{field}} não parece uma chave do WireGuard: elas têm 32 bytes em base64, exatamente como o `wg genkey` as imprime (44 caracteres terminados em `=`).",
  "settings.proxyValidationWireguardMtu":
    "A MTU do túnel deve estar entre {{min}} e {{max}}.",
  "settings.proxyValidationWireguardKeepalive":
    "O keepalive é um número inteiro de segundos; 0 o desliga.",
  "status.proxyTunnelPublicKeyCopied": "Chave pública copiada.",
  "settings.qualityProfiles": "Perfis de qualidade",
  "settings.downloadClients": "Clientes de download",
  "settings.mediaServers": "Servidores de mídia",
  "settings.downloadClientRouting": "Roteamento de clientes de download",
  "settings.moviesSettings": "Configurações de filmes",
  "settings.seriesSettings": "Configurações de séries",
  "settings.animeSettings": "Configurações de anime",
  "facetSettings.general": "Geral",
  "facetSettings.quality": "Qualidade",
  "facetSettings.renaming": "Renomeação",
  "facetSettings.routing": "Roteamento",
  "facetSettings.scoringPersona": "Persona de pontuação",
  "facetSettings.scoringPersonaOverrideLabel":
    "Substituição da persona de pontuação",
  "facetSettings.scoringPersonaUseDefault": "Usar perfil padrão",
  "facetSettings.scoringBehavior": "Comportamento de pontuação",
  "facetSettings.scoringBehaviorHint":
    "Como os lançamentos são pontuados durante a pesquisa. Determinado pela persona. Edite o perfil de qualidade para controle refinado.",
  "persona.trait.balanced.source":
    "Fonte: preferências padrão (BluRay > WEB-DL > WeRip)",
  "persona.trait.balanced.audio": "Áudio: ponderação de codec equilibrada",
  "persona.trait.balanced.x265": "x265: penalizado abaixo de 4K",
  "persona.trait.balanced.size":
    "Tamanho: arquivos grandes demais são penalizados",
  "persona.trait.balanced.remux": "Remux: não priorizado por padrão",
  "persona.trait.balanced.hdr": "HDR: Dolby Vision e HDR10 recompensados",
  "persona.trait.audiophile.source": "Fonte: BluRay fortemente preferido",
  "persona.trait.audiophile.audio":
    "Áudio: codecs sem perdas altamente ponderados (TrueHD, DTS-X, FLAC)",
  "persona.trait.audiophile.x265": "x265: fortemente penalizado abaixo de 4K",
  "persona.trait.audiophile.size": "Tamanho: arquivos maiores preferidos",
  "persona.trait.audiophile.remux": "Remux: bônus muito alto",
  "persona.trait.audiophile.hdr": "HDR: Dolby Vision altamente recompensado",
  "persona.trait.efficient.source": "Fonte: WEB-DL e WEB-Rip preferidos",
  "persona.trait.efficient.audio":
    "Áudio: codecs com perdas aceitáveis (DDP preferido)",
  "persona.trait.efficient.x265": "x265: recompensado em todas as resoluções",
  "persona.trait.efficient.size":
    "Tamanho: encodes compactos preferidos, arquivos grandes demais são fortemente penalizados",
  "persona.trait.efficient.remux": "Remux: não priorizado",
  "persona.trait.efficient.hdr": "HDR: padrão",
  "persona.trait.compatible.source": "Fonte: WEB-DL preferido",
  "persona.trait.compatible.audio":
    "Áudio: DDP e AAC priorizados para ampla compatibilidade",
  "persona.trait.compatible.x265": "x265: H.264 preferido sobre H.265",
  "persona.trait.compatible.size":
    "Tamanho: arquivos grandes demais são penalizados",
  "persona.trait.compatible.remux": "Remux: não priorizado",
  "persona.trait.compatible.hdr":
    "HDR: Dolby Vision penalizado (risco de compatibilidade)",
  "settings.moviesLibrarySettings": "Configurações de mídia de filmes",
  "settings.seriesLibrarySettings": "Configurações de mídia de séries",
  "libraryFilter.all": "Todas as bibliotecas",
  "libraryFilter.selectedCount": "{{count}} bibliotecas",
  "settings.librariesLabel": "Bibliotecas",
  "settings.libraryNameLabel": "Nome da biblioteca",
  "settings.libraryNamePlaceholder": "Infantil",
  "settings.libraryNewButton": "Nova biblioteca",
  "settings.librarySaveAndScanButton": "Salvar e verificar",
  "settings.librarySaveOnlyButton": "Somente salvar",
  "settings.libraryDeleteButton": "Excluir biblioteca",
  "settings.libraryDeleteConfirm":
    "Excluir {{name}}? Os arquivos de mídia no disco não serão removidos.",
  "settings.libraryRemoveRootsTitle": "Remover pastas raiz",
  "settings.libraryRemoveRootsConfirm":
    "Remover {{paths}} também remove do catálogo todos os títulos que estão nela. Os arquivos de mídia no disco não serão removidos.",
  "settings.libraryRemoveRootsEntry": "{{path}} ({{count}} títulos)",
  "settings.libraryRemoveRootsEntry.one": "{{path}} ({{count}} título)",
  "settings.libraryRootsRemovedTitles":
    "Biblioteca salva. Títulos removidos do catálogo: {{count}}.",
  "settings.libraryEmpty": "Nenhuma biblioteca disponível.",
  "settings.libraryCreated": "Biblioteca criada.",
  "settings.librarySaved": "Biblioteca salva.",
  "settings.libraryDeleted": "Biblioteca excluída.",
  "settings.librarySaveFailed": "Falha ao salvar a biblioteca.",
  "settings.libraryDeleteFailed": "Falha ao excluir a biblioteca.",
  "settings.libraryDeleteQueued":
    "Excluindo a biblioteca. Ela continua na lista até que os títulos dela sejam removidos.",
  "settings.libraryDeleteProgressClearing":
    "Limpando registros de títulos: {{processed}} de {{total}}",
  "settings.libraryDeleteProgressDeleting":
    "Removendo títulos: {{processed}} de {{total}}",
  "settings.librarySettingsLoadFailed":
    "Falha ao carregar as configurações da biblioteca.",
  "settings.libraryRequiredAudioLabel": "Áudio obrigatório",
  "settings.libraryEffectiveAudio": "Em vigor: {{value}}",
  "settings.libraryEffectiveValue": "Em vigor: {{value}}",
  "settings.searchLanguages": "Idiomas de busca de lançamentos",
  "settings.searchLanguagesHelp":
    "Nomes de lançamento a buscar também, em ordem. Buscas automáticas recorrem a eles; buscas interativas tentam todos.",
  "settings.searchAliases": "Nomes de lançamento personalizados",
  "settings.searchAliasesHelp": "Separe os nomes com ponto e vírgula",
  "settings.libraryMetadataLanguageLabel": "Idioma dos metadados",
  "settings.libraryEffectiveMetadataLanguage": "Em vigor: {{value}}",
  "settings.librarySeasonFoldersLabel": "Pastas de temporada",
  "settings.libraryEffectiveSeasonFolders": "Em vigor: {{value}}",
  "settings.libraryInheritGlobal": "Herdar o padrão global",
  "settings.useSeasonFoldersLabel": "Usar pastas de temporada",
  "settings.useSeasonFoldersHelp":
    "Coloca os arquivos episódicos na pasta da temporada ou dos especiais.",
  "settings.libraryQualityProfileLabel": "Perfil de qualidade",
  "settings.libraryRequestQualityProfilesLabel": "Perfis de solicitação",
  "settings.libraryRequestQualityProfilesHelp":
    "Deixe vazio para que as solicitações usem o perfil de qualidade da biblioteca.",
  "settings.libraryInheritFacet": "Herdar o padrão do catálogo",
  "settings.libraryCustomRouting": "Roteamento personalizado da biblioteca",
  "settings.libraryEffectiveProfile": "Em vigor: {{value}}",
  "settings.libraryScoringPersonaLabel": "Persona de pontuação",
  "settings.libraryEffectivePersona": "Em vigor: {{value}}",
  "settings.rootFoldersLabel": "Pastas raiz",
  "settings.rootFoldersEmpty":
    "Nenhuma pasta raiz configurada. Adicione pelo menos um caminho.",
  "settings.rootFoldersHelp":
    "As pastas raiz são os diretórios de nível superior onde a mídia é armazenada. A pasta com estrela é a padrão para novos títulos.",
  "settings.rootFolderAdd": "Adicionar pasta raiz",
  "settings.rootFolderEdit": "Editar pasta raiz",
  "settings.rootFolderConflict":
    "Esta pasta raiz já está sendo usada por {{libraries}}.",
  "settings.rootFolderSetDefault": "Definir como padrão",
  "settings.rootFolderInvalid": "Inválida",
  "settings.rootFolderInvalidTooltip":
    "O Scryer não conseguiu navegar nesta pasta raiz a partir do host.",
  "settings.rootFolderValidationUnavailable":
    "A validação de pastas raiz está temporariamente indisponível. Os caminhos salvos não foram marcados como inválidos.",
  "settings.unsavedLibraryChangesTitle": "Alterações da biblioteca não salvas",
  "settings.unsavedLibraryChangesConfirm":
    "Descartar as alterações não salvas da biblioteca e sair desta página?",
  "settings.libraryScanTitle": "Verificação da biblioteca",
  "settings.libraryScanButton": "Verificar biblioteca",
  "settings.libraryScanRunning": "Verificando biblioteca…",
  "settings.libraryScanSummary":
    "{{imported}} importados, {{skipped}} ignorados, {{unmatched}} sem correspondência.",
  "settings.libraryScanFailed": "A verificação da biblioteca falhou.",
  "settings.libraryScanCancel": "Cancelar",
  "settings.libraryScanRunInBackground": "Executar em segundo plano",
  "settings.libraryScanCancelFailed":
    "Falha ao cancelar a verificação da biblioteca.",
  "settings.libraryScanCanceledSummary":
    "Verificação da biblioteca cancelada. {{imported}} importado, {{skipped}} ignorado, {{unmatched}} sem correspondência.",
  "settings.libraryScanToastTitle": "Verificação da biblioteca de {{facet}}",
  "settings.libraryScanDiscovering": "Descobrindo títulos…",
  "settings.libraryScanProgressPending": "Aguardando descoberta…",
  "settings.libraryScanProgressCalculatingTotal": "Calculando o total…",
  "settings.libraryScanProgressScannedCount": "{{count}} verificados",
  "settings.libraryScanTitleMatch": "Correspondência de títulos",
  "settings.libraryScanFilesScanned": "Análise de mídia",
  "settings.libraryScanNoTitleMatchNeeded":
    "Não é necessária correspondência de títulos",
  "settings.libraryScanNoFilesToScan": "Não é necessária análise de mídia",
  "settings.libraryScanAlreadyRunning":
    "A verificação da biblioteca {{facet}} já está em execução.",
  "settings.libraryScanProgressCount": "{{current}} / {{total}}",
  "settings.libraryScanScanningSubtitle":
    "{{count}} títulos encontrados · analisando mídia…",
  "settings.libraryScanDoneSubtitle":
    "Verificação concluída · {{count}} títulos",
  "settings.libraryScanIssuesSubtitle":
    "Concluída com problemas · {{count}} títulos",
  "settings.libraryScanFailedSubtitle": "A verificação falhou",
  "settings.libraryScanCanceledSubtitle": "Verificação cancelada",
  "settings.libraryScanBadgeDone": "Concluída",
  "settings.libraryScanBadgeReview": "Revisar",
  "settings.libraryScanBadgeFailed": "Falhou",
  "settings.libraryScanBadgeCanceled": "Cancelada",
  "settings.libraryScanViewTitles": "Ver {{count}} títulos",
  "settings.libraryScanReviewUnmatched":
    "Revisar {{count}} sem correspondência",
  "jobs.title": "Tarefas",
  "jobs.schedule": "Agendamento",
  "jobs.never": "Nunca",
  "jobs.runSummaryCompleted": "Concluído",
  "jobs.runSummaryRunning": "Em execução",
  "jobs.recentRuns": "Execuções recentes",
  "jobs.loadingRecentRuns": "Carregando execuções recentes…",
  "jobs.noRunsYet": "Ainda não há execuções registradas.",
  "jobs.healthCheckIssues": "Problemas na verificação de integridade",
  "jobs.fullHashBackfillFailures":
    "Arquivos que não puderam ser processados pelo hash",
  "jobs.fullHashBackfillFailuresMore": "…e mais {{count}} não listados",
  "jobs.nextRunPrefix": "Próxima execução: {{value}}",
  "jobs.nothingToDo": "Nada a fazer, verificado {{value}}",
  "jobs.startedAt": "Iniciado {{value}}",
  "jobs.completedAt": "Concluído {{value}}",
  "jobs.failedToTrigger": "Falha ao iniciar o job",
  "jobs.column.name": "Nome",
  "jobs.column.schedule": "Agendamento",
  "jobs.column.nextRun": "Próxima execução",
  "jobs.column.lastRun": "Última execução",
  "jobs.column.status": "Estado",
  "jobs.action.run": "Executar",
  "jobs.scheduleReason.SCRIPTS_SCHEDULE_INVALID":
    "Este agendamento não é mais válido, então o script não será executado por ele. Edite o script para escolher um novo agendamento.",
  "jobs.scheduleReason.unknown":
    "Este agendamento não pode ser avaliado, então o script não será executado por ele.",
  "jobs.action.runNow": "Executar agora",
  "jobs.cancelSearchRequested":
    "Cancelamento solicitado. A etapa de pesquisa atual terminará antes de as etapas restantes pararem.",
  "jobs.cancelSearchNotRunning": "Esta pesquisa não está mais em andamento.",
  "jobs.cancelSearchFailed": "Não foi possível cancelar a pesquisa.",
  "jobs.action.runArtworkNow": "Executar agora (ignorar o agendamento)",
  "jobs.status.idle": "Inativo",
  "jobs.status.queued": "Na fila",
  "jobs.status.discovering": "Descobrindo",
  "jobs.status.running": "Em execução",
  "jobs.status.completed": "Concluído",
  "jobs.status.warning": "Aviso",
  "jobs.status.failed": "Falhou",
  "jobs.status.paused": "Pausado",
  "jobs.status.cancelling": "Cancelando",
  "jobs.status.cancelled": "Cancelado",
  "jobs.healthCheckReason.ARCHIVE_WORKSPACE_SCRATCH_IN_USE":
    "{{workspaces}} área(s) de trabalho de download contêm {{bytes}} bytes de arquivos compactados extraídos",
  "jobs.healthCheckReason.ARCHIVE_WORKSPACE_EXTRACTIONS_BLOCKED":
    "{{blocked}} download(s) falharam na extração em todas as tentativas; tente a importação deles novamente para tentar outra vez",
  "jobs.healthCheckReason.ARCHIVE_WORKSPACE_UNMARKED_ENTRIES":
    "{{unmarked}} item(ns) nas pastas .scry-ex das raízes da biblioteca não foram criados pelo Scryer e foram deixados no lugar",
  "jobs.triggerSource.manual": "Manual",
  "jobs.triggerSource.scheduledStartup": "Inicialização agendada",
  "jobs.triggerSource.scheduledInterval": "Intervalo agendado",
  "jobs.triggerSource.scheduledDaily": "Agendada diariamente",
  "jobs.triggerSource.systemInternal": "Interno do sistema",
  "jobs.triggerSource.rule": "Regra",
  "jobs.triggerSource.qualityProfile": "Perfil de qualidade",
  "jobs.builtin.title": "Agendamento de tarefas",
  "jobs.custom.title": "Suas tarefas",
  "jobs.custom.description":
    "Scripts que você executa por agendamento ou sob demanda.",
  "jobs.custom.add": "Adicionar tarefa",
  "jobs.custom.addTitle": "Adicionar tarefa",
  "jobs.custom.editTitle": "Editar tarefa",
  "jobs.custom.editorDescription":
    "Escreva um script ou aponte para um no disco e depois escolha quando ele é executado.",
  "jobs.custom.empty":
    "Ainda não há tarefas. Adicione um script para executá-lo por agendamento.",
  "jobs.custom.edit": "Editar tarefa",
  "jobs.custom.enable": "Ativar tarefa",
  "jobs.custom.disable": "Desativar tarefa",
  "jobs.custom.disabled": "Desativada",
  "jobs.custom.delete": "Excluir tarefa",
  "jobs.custom.capturedOutput": "Saída capturada",
  "jobs.custom.noOutput": "Ainda não há execuções com saída capturada.",
  "jobs.custom.started": "Início",
  "jobs.custom.duration": "Duração",
  "jobs.custom.exitCode": "Código de saída",
  "deletePreview.counting": "Contando arquivos para excluir...",
  "deletePreview.error":
    "Não foi possível preparar a visualização de exclusão.",
  "deletePreview.folderUnknown":
    "O Scryer não consegue identificar qual pasta contém os arquivos deste título, então não excluirá nada do disco.",
  "deletePreview.removeFromCatalogOnly": "Remover só do catálogo",
  "deletePreview.files": "Arquivos",
  "deletePreview.media": "Mídia",
  "deletePreview.subtitles": "Legendas",
  "deletePreview.images": "Imagens",
  "deletePreview.other": "Outro",
  "deletePreview.folders": "Pastas",
  "deletePreview.samplePaths": "Exemplos de caminhos",
  "deletePreview.confirmPrompt": "Digite DELETE para confirmar esta exclusão.",
  "deletePreview.linkedFilm.heading":
    "Este arquivo de filme é compartilhado com {{names}}.",
  "deletePreview.linkedFilm.anotherTitle": "outro título",
  "deletePreview.linkedFilm.thisNameOnly": "Remover só este nome",
  "deletePreview.linkedFilm.thisNameOnlyHint":
    "{{names}} mantém o nome, e o arquivo permanece no disco.",
  "deletePreview.linkedFilm.bothNames": "Remover os dois nomes",
  "deletePreview.linkedFilm.bothNamesTitleHint":
    "Também exclui o arquivo do filme de {{names}}, que continua na biblioteca. O arquivo sai do disco.",
  "deletePreview.linkedFilm.bothNamesFileHint":
    "Também exclui o arquivo de filme de {{names}}. Os dois títulos permanecem.",
  "deletePreview.linkedFilm.otherTitleSummary":
    "{{name}} · {{size}} · arquivos: {{count}}",
  "deletePreview.linkedFilm.otherHidden":
    "Você não pode remover o nome do outro título, então só o nome deste título pode ser removido.",
  "deletePreview.linkedFilm.outsideSelection":
    "{{count}} títulos fora desta seleção",
  "title.filmLink.linked":
    "Os dois títulos compartilham um único arquivo em disco.",
  "title.filmLink.broken":
    "Estes títulos não compartilham mais um único arquivo em disco.",
  "title.filmLink.none": "Cada título tem seu próprio arquivo em disco.",
  "title.filmLink.link": "Compartilhar um arquivo",
  "title.filmLink.unlink": "Parar de compartilhar",
  "title.filmLink.linkedStatus":
    "Os dois títulos agora compartilham um único arquivo.",
  "title.filmLink.unlinkedStatus":
    "Os dois títulos não compartilham mais um arquivo. Ambos os nomes permanecem.",
  "title.filmLink.addRefused":
    "O filme foi adicionado, mas seu arquivo não foi compartilhado: {{reason}}",
  "title.filmLink.addHeading": "Compartilhar um arquivo que já está em disco",
  "title.filmLink.addNone": "Não compartilhar um arquivo",
  "title.filmLink.addShareWith": "Compartilhar o arquivo que {{name}} já tem",
  "title.filmLink.addShareHint":
    "Um único arquivo em disco atende aos dois títulos.",
  "error.reason.FILM_LINK_NOT_SAME_FILM":
    "Este filme não é o filme indicado pelo filme da série.",
  "error.reason.FILM_LINK_ALREADY_PAIRED":
    "Um destes títulos já está pareado com outra entrada deste filme.",
  "error.reason.FILM_LINK_BOTH_SIDES_HAVE_FILES":
    "Os dois títulos já têm seu próprio arquivo.",
  "error.reason.FILM_LINK_AMBIGUOUS_FILES":
    "Um título tem mais de um arquivo para este filme, então não está claro qual compartilhar.",
  "error.reason.FILM_LINK_CROSS_VOLUME":
    "Os dois títulos estão em volumes diferentes, onde um único arquivo não pode ser compartilhado.",
  "error.reason.FILM_LINK_NOT_SUPPORTED":
    "O disco que contém estes títulos não consegue compartilhar um único arquivo entre dois nomes.",
  "error.reason.FILM_LINK_UNVERIFIABLE":
    "Não foi possível confirmar o arquivo compartilhado, então ele foi removido novamente.",
  "error.reason.FILM_LINK_DESTINATION_OCCUPIED":
    "Outro arquivo já tem o nome que o arquivo compartilhado usaria.",
  "error.reason.FILM_LINK_PLACEMENT_FAILED":
    "Não foi possível compartilhar o arquivo.",
  "error.reason.FILM_LINK_RECORD_FAILED":
    "O arquivo foi compartilhado em disco, mas seu registro não pôde ser salvo. O novo nome foi mantido.",
  "error.reason.FILM_LINK_OTHER_SIDE_DECLINED":
    "O perfil de qualidade do outro título não aceitou este arquivo, então ele manteve o seu próprio.",
  "error.reason.FILM_LINK_FACET_DISABLED":
    "A faceta do outro título está desativada, então o arquivo dele foi mantido como estava.",
  "error.reason.FILM_LINK_MOVED_ACROSS_VOLUMES":
    "Um título foi movido para outro volume, então os dois não compartilham mais um arquivo.",
  "error.reason.FILM_LINK_NOT_SHARED":
    "Os dois nomes não contêm mais o mesmo arquivo.",
  "error.reason.FILM_LINK_DELETE_CHOICE_REQUIRED":
    "Escolha se deseja remover apenas este nome ou os dois nomes.",
  "error.reason.FILM_LINK_DELETE_OTHER_PERMISSION_DENIED":
    "Remover os dois nomes exige permissão para gerenciar também o outro título.",
  "error.reason.FILM_LINK_SECOND_DELETE_FAILED":
    "O primeiro nome foi removido, mas o arquivo do outro título foi mantido.",
  "settings.movieSettingsSaved": "Configurações de filmes salvas.",
  "settings.seriesSettingsSaved": "Configurações de séries salvas.",
  "settings.qualityProfileSection": "Perfil de qualidade",
  "settings.qualityProfileGlobalLabel": "Perfil de qualidade padrão (global)",
  "settings.qualityProfileNameRequired":
    "O nome do perfil de qualidade é obrigatório.",
  "settings.qualityProfileNameDuplicate":
    "Os nomes dos perfis de qualidade devem ser únicos.",
  "settings.qualityProfileGlobalHelp":
    "Usado quando uma categoria não o substitui.",
  "settings.qualityProfileOverrideLabel":
    "Substituição de qualidade de {{category}}",
  "settings.qualityProfileOverridesLabel":
    "Substituições de perfil de qualidade por categoria",
  "settings.qualityProfileOverrideHelp":
    "Use herdar para voltar ao padrão global para esta categoria de conteúdo.",
  "settings.qualityProfileInheritLabel": "Herdar do global",
  "settings.qualityProfileInheritNamed": "Herdar do global ({{name}})",
  "settings.qualityProfileCatalogInvalid":
    "O catálogo de perfis de qualidade não é JSON válido.",
  "settings.qualityProfileUnknown":
    'ID de perfil de qualidade desconhecido "{{id}}".',
  "settings.qualitySettingsSaved": "Configurações de qualidade salvas.",
  "settings.audioLanguagePreferences": "Preferências de idioma do áudio",
  "settings.audioLanguagePreferencesInfo":
    "Classifica os lançamentos pelo idioma do áudio sem rejeitar nenhum. Diferente dos idiomas obrigatórios, um lançamento sem esses idiomas ainda é aceito quando não há nada melhor e é substituído assim que surge um melhor.",
  "settings.libraryAudioLanguagePreferencesHelp":
    "Valores próprios desta biblioteca. Uma lista vazia ou a opção de herdar usa o padrão do catálogo.",
  "settings.audioPreferredLanguages": "Idiomas preferidos",
  "settings.audioPreferredLanguagesHint":
    "Em ordem de preferência. Um lançamento com o primeiro idioma fica acima de um que tem só o segundo, e assim por diante. Um arquivo sem nenhum deles continua sendo alvo de upgrade.",
  "settings.audioPreferredMoveUp": "Mover {{language}} para cima",
  "settings.audioPreferredMoveDown": "Mover {{language}} para baixo",
  "settings.audioOptionalLanguages": "Idiomas opcionais",
  "settings.audioOptionalLanguagesHint":
    "Desejáveis. Entre lançamentos da mesma qualidade, vence o que tiver mais destes idiomas.",
  "settings.audioOptionalKeepSearching": "Continuar buscando idiomas opcionais",
  "settings.audioOptionalKeepSearchingHint":
    "Ativado, um arquivo sem idiomas opcionais continua sendo alvo de upgrade. Desativado, esses lançamentos ainda o substituem quando encontrados, mas não são buscados.",
  "settings.downloadClientRoutingSaved":
    "Roteamento de clientes de download salvo.",
  "settings.downloadClientRoutingSavedFor":
    'Baixe o roteamento do cliente salvo para "{{name}}".',
  "settings.delayProfiles": "Perfis de atraso",
  "settings.acquisition": "Aquisição",
  "settings.acquisitionSaved": "Configurações de aquisição salvas.",
  "settings.acquisitionIntro":
    "RSS é o caminho de aquisição em regime permanente: cada item desejado é pesquisado ativamente uma vez por indexador e depois monitorado via RSS. O preenchimento ativo é dosado e finito.",
  "settings.acquisitionEnabled": "Ativar aquisição automática",
  "settings.acquisitionEnabledHelp":
    "Executa o loop de aquisição em segundo plano: varreduras de busca de convergência e correspondência RSS.",
  "qualityProfile.minUpgradeScoreDelta":
    "Delta mínimo de pontuação no mesmo nível",
  "qualityProfile.minUpgradeScoreDeltaInfo":
    "Um lançamento do mesmo nível de qualidade deve superar a pontuação do arquivo atual em pelo menos este valor.",
  "qualityProfile.minMissingEpisodesForPack":
    "Mínimo de episódios faltando para um pacote",
  "qualityProfile.minMissingEpisodesForPackInfo":
    "Um pacote de temporada só é buscado quando faltam pelo menos esta quantidade de episódios da temporada. Padrão 2. Com 1, uma busca automática por um único episódio faltando também pode capturar um pacote, o que pode baixar episódios que você já tem.",
  "qualityProfile.minMissingPercentForSeriesPack":
    "Mínimo de episódios faltando para um pacote de várias temporadas (%)",
  "qualityProfile.minMissingPercentForSeriesPackInfo":
    "Um pacote de várias temporadas só é considerado quando falta mais do que esta porcentagem dos episódios da série. Padrão 30. Com 0, qualquer episódio faltando basta; com 100, pacotes de várias temporadas nunca são usados.",
  "settings.acquisitionConvergence": "Convergência e ritmo",
  "settings.acquisitionPollIntervalSeconds": "Intervalo de sondagem (segundos)",
  "settings.acquisitionPollIntervalSecondsHelp":
    "Com que frequência os clientes de download são verificados em busca de downloads com falha.",
  "settings.acquisitionWalkIntervalSeconds":
    "Intervalo da varredura de busca (segundos)",
  "settings.acquisitionWalkIntervalSecondsHelp":
    "Com que frequência a biblioteca é verificada em busca de mídia ausente ou que pode ser melhorada e um lote de títulos é pesquisado. Adicionar um título, editar um perfil de qualidade e alterações semelhantes iniciam uma varredura imediatamente. Uma varredura nunca é executada com mais frequência do que o intervalo de sondagem.",
  "settings.acquisitionWalkIntensity": "Intensidade da varredura de busca",
  "settings.acquisitionWalkIntensityHelp":
    "Quanto da máquina a varredura de busca pode usar. Normal passa sozinho para Silenciosa quando mais de 10.000 itens estão ausentes ou abaixo do limite de corte, para que uma biblioteca grande fique em segundo plano. Intensa nunca muda.",
  "settings.acquisitionWalkIntensity.QUIET":
    "Silenciosa: cerca de um décimo do tempo, um título por vez",
  "settings.acquisitionWalkIntensity.NORMAL":
    "Normal: cerca de um quinto do tempo, dois títulos por vez",
  "settings.acquisitionWalkIntensity.EAGER":
    "Intensa: cerca de metade do tempo, quatro títulos por vez",
  "settings.acquisitionMaxScopesPerCycle":
    "Máximo de itens avaliados por ciclo",
  "settings.acquisitionMaxScopesPerCycleHelp":
    "Teto de avaliação por ciclo de preenchimento. Os limites dos indexadores — não este valor — definem a taxa real de solicitações.",
  "settings.acquisitionReconvergeDays": "Reconvergir após (dias)",
  "settings.acquisitionReconvergeDaysHelp":
    "0 desativa (recomendado): itens convergidos são monitorados via RSS. Ative apenas como reverificação de emergência se um feed se mostrar incompleto.",
  "settings.movieAvailability": "Disponibilidade de filmes",
  "settings.libraryMovieAvailabilityDescription":
    "Substitui as configurações de disponibilidade do tipo Filmes para esta biblioteca. Cada filme ainda pode definir a própria disponibilidade mínima.",
  "settings.movieAvailabilityFacetDescription":
    "Quando a busca automática começa a procurar um filme. Cada biblioteca de filmes pode substituir estas configurações, e cada filme pode definir a própria disponibilidade mínima.",
  "settings.movieDefaultAvailability": "Disponibilidade mínima padrão",
  "settings.movieDefaultAvailabilityHelp":
    "Aplica-se a todo filme que não define a própria disponibilidade mínima.",
  "settings.movieReleaseMarket": "Mercado de lançamento",
  "settings.movieReleaseMarketHelp":
    "Código de país ISO-3166 de duas letras usado para selecionar as datas de cinema, digital e física.",
  "settings.movieAvailabilityDelay": "Deslocamento da disponibilidade (dias)",
  "settings.movieAvailabilityDelayHelp":
    "Valores negativos permitem a aquisição antecipada; valores positivos a atrasam. Zero começa na data de lançamento.",
  "settings.movieAvailabilityStatus.available": "Disponível",
  "settings.movieAvailabilityStatus.waiting": "Aguardando",
  "settings.movieAvailabilityStatus.unknown": "Desconhecido",
  "settings.movieAvailability.known": "Data conhecida",
  "settings.movieAvailability.estimated": "Data estimada",
  "settings.movieAvailability.reason.available":
    "O limite selecionado foi atingido.",
  "settings.movieAvailability.reason.release_dates_unknown":
    "As datas de lançamento ainda não são conhecidas.",
  "settings.movieAvailability.reason.release_market_refresh_pending":
    "Atualizando as datas do mercado selecionado.",
  "settings.movieAvailability.reason.theatrical_release_date_unknown":
    "A data de lançamento nos cinemas é desconhecida.",
  "settings.movieAvailability.reason.home_release_date_unknown":
    "A data de lançamento digital ou física é desconhecida.",
  "settings.movieAvailability.reason.home_release_date_unusable":
    "Não foi possível ler a data conhecida de lançamento doméstico.",
  "settings.movieAvailability.reason.home_release_date_estimated_worldwide":
    "Estimada a partir do lançamento digital ou físico mais antigo em qualquer mercado.",
  "settings.movieAvailability.reason.home_release_date_estimated_from_worldwide_theatrical":
    "Estimada em 90 dias após o lançamento nos cinemas mais antigo em qualquer mercado.",
  "settings.movieAvailability.reason.theatrical_release_date_estimated_worldwide":
    "Estimada a partir do lançamento nos cinemas mais antigo em qualquer mercado.",
  "settings.movieAvailability.reason.theatrical_release_date_estimated_from_worldwide_home":
    "Estimada a partir do lançamento doméstico mais antigo em qualquer mercado.",
  "settings.movieAvailability.reason.waiting_for_release_date":
    "Aguardando a data de lançamento.",
  "settings.movieAvailability.reason.effective_release_date_out_of_range":
    "A data de lançamento em vigor está fora do intervalo.",
  "settings.delayProfileExisting": "Perfis de atraso existentes",
  "settings.delayProfileNone":
    "Nenhum perfil de atraso configurado. Os lançamentos serão baixados imediatamente.",
  "settings.delayProfileCreate": "Criar perfil",
  "settings.delayProfileCreateNew": "Criar novo perfil de atraso",
  "settings.delayProfileEdit": "Editar perfil",
  "settings.delayProfileConfirmDiscardTitle":
    "Descartar as edições atuais do perfil de atraso?",
  "settings.delayProfileConfirmDiscardDescription":
    "As edições atuais do perfil de atraso serão perdidas.",
  "settings.delayProfileDeleteConfirm": "Excluir este perfil de atraso?",
  "settings.delayProfileNameLabel": "Nome",
  "settings.delayProfileNamePlaceholder": "Ex: Esperar melhor qualidade",
  "settings.delayProfileNameRequired":
    "O nome do perfil de atraso é obrigatório.",
  "settings.delayProfileUsenetDelay": "Atraso Usenet (minutos)",
  "settings.delayProfileUsenetDelayHelp":
    "Quanto tempo reter os lançamentos Usenet antes de capturar. 0 = capturar imediatamente.",
  "settings.delayProfileTorrentDelay": "Atraso Torrent (minutos)",
  "settings.delayProfileTorrentDelayHelp":
    "Quanto tempo reter os lançamentos torrent antes de capturar. 0 = capturar imediatamente.",
  "settings.delayProfileProtocolModeLabel": "Modo de protocolo",
  "settings.delayProfileProtocolModeHelp":
    "Os atrasos são medidos a partir da publicação do lançamento pelo indexador. O protocolo preferido escolhe entre lançamentos equivalentes e controla a elegibilidade para bypass.",
  "settings.delayProfileProtocolMode.preferUsenet": "Preferir Usenet",
  "settings.delayProfileProtocolMode.preferTorrent": "Preferir Torrent",
  "settings.delayProfileProtocolMode.onlyUsenet": "Somente Usenet",
  "settings.delayProfileProtocolMode.onlyTorrent": "Somente Torrent",
  "settings.delayProfileMinAge": "Idade mínima (minutos)",
  "settings.delayProfileMinAgeHelp":
    "Somente Usenet. Bloqueio rígido — lançamentos mais recentes são retidos independentemente da pontuação. Evita capturar NZBs incompletos. 0 = desativado.",
  "settings.delayProfileBypassLabel": "Limite de pontuação para ignorar",
  "settings.delayProfileBypassPlaceholder": "Deixe vazio para nunca ignorar",
  "settings.delayProfileBypassHelp":
    "Se um lançamento do protocolo preferido atingir ou superar este limite, capturá-lo imediatamente independente do atraso.",
  "settings.delayProfileBypassHighestQualityLabel":
    "Ignorar atraso para maior qualidade",
  "settings.delayProfileBypassHighestQualityHelp":
    "Capture imediatamente o lançamento elegível de maior qualidade se usar o protocolo preferido.",
  "settings.delayProfileFacetsLabel": "Aplica-se a",
  "settings.delayProfileFacetsHelp":
    "A quais tipos de conteúdo este perfil se aplica. Deixe todos desmarcados para todos os tipos.",
  "settings.delayProfileLibrariesLabel": "Bibliotecas",
  "settings.delayProfileLibrariesHelp":
    "Bibliotecas às quais este perfil se aplica. Deixe todas selecionadas para aplicá-lo a todas as bibliotecas. Excluir a última biblioteca de um perfil desativa o perfil.",
  "settings.delayProfileUnknownLibrary": "Biblioteca desconhecida",
  "settings.delayProfileAllFacets": "Todos",
  "settings.delayProfileTagsLabel": "Etiquetas",
  "settings.delayProfileTagsPlaceholder":
    "Etiquetas separadas por vírgula (vazio = padrão geral)",
  "settings.delayProfileTagsHelp":
    "Correspondência de títulos por etiqueta. Vazio significa que este perfil é o padrão geral.",
  "settings.delayProfilePriorityLabel": "Prioridade",
  "settings.delayProfilePriorityHelp":
    "Número menor = maior prioridade. O primeiro perfil correspondente vence.",
  "settings.delayProfileEnabledLabel": "Habilitado",
  "settings.delayProfilesSaved": "Perfis de atraso salvos.",
  "settings.delayProfileSaveError": "Falha ao salvar os perfis de atraso.",
  "settings.seedingProfiles": "Perfis de semeadura",
  "settings.seedingProfileExisting": "Perfis de semeadura existentes",
  "settings.seedingProfileNone":
    "Nenhum perfil de semeadura configurado. Os torrents são capturados sem metas de semeadura do Scryer e seguem os limites do próprio cliente de download.",
  "settings.seedingProfileCreate": "Criar perfil",
  "settings.seedingProfileCreateNew": "Criar novo perfil de semeadura",
  "settings.seedingProfileEdit": "Editar perfil",
  "settings.seedingProfileConfirmDiscardTitle":
    "Descartar as edições atuais do perfil de semeadura?",
  "settings.seedingProfileConfirmDiscardDescription":
    "As edições atuais do perfil de semeadura serão perdidas.",
  "settings.seedingProfileDeleteConfirm": "Excluir este perfil de semeadura?",
  "settings.seedingProfileNameLabel": "Nome",
  "settings.seedingProfileNamePlaceholder":
    "ex.: Tracker privado — proporção 1.0",
  "settings.seedingProfileGoalPlaceholder":
    "Deixe vazio para usar o limite do próprio cliente",
  "settings.seedingProfileRatioLabel": "Proporção",
  "settings.seedingProfileRatioHelp":
    "Para de semear quando esta proporção de compartilhamento for atingida. Informe 0.00 para nenhuma obrigação de semeadura; mínimos de tracker respeitados podem aumentá-la. Vazio delega ao limite do próprio cliente de download.",
  "settings.seedingProfileNameRequired": "Informe um nome para este perfil.",
  "settings.seedingProfileRatioInvalid":
    "Informe um número igual ou maior que zero, ou deixe vazio.",
  "settings.seedingProfileDurationInvalid":
    "Informe uma duração como 90m, 36h, 1d 12h ou 2w, ou deixe vazio.",
  "settings.seedingProfileMinimumSeedersInvalid":
    "Informe um número inteiro igual ou maior que 0, ou deixe vazio.",
  "settings.seedingProfileSeedTimeFormatHint":
    "Duração como 90m, 36h, 1d 12h ou 2w. Um número simples é em minutos.",
  "settings.seedingProfileSeedTimeLabel": "Tempo de semeadura",
  "settings.seedingProfileMinimumSeedersLabel": "Mínimo de seeders",
  "settings.seedingProfileMinimumSeedersHelp":
    "Lançamentos de um indexador que usa este perfil precisam de pelo menos esta quantidade de seeders para serem capturados. Deixe vazio para usar o padrão do sistema; informe 0 para desligar a verificação.",
  "settings.seedingProfileMinimumSeedersUnknownHelp":
    "Indexadores que não informam a quantidade de seeders são sempre elegíveis.",
  "settings.seedingProfileMinimumSeedersRoutingHelp":
    "Um perfil atribuído somente por uma entrada de roteamento de cliente de download não aplica o próprio mínimo: a verificação ocorre antes de escolher o cliente, então ela considera o perfil do indexador, depois um perfil importado do Prowlarr e depois o perfil padrão.",
  "settings.seedingProfileMinimumSeedersInheritHelp":
    "Um campo vazio herda a configuração Mínimo padrão de seeders, não um valor importado do Prowlarr — atribuir este perfil a um indexador gerenciado pelo Prowlarr substitui esse mínimo importado.",
  "settings.seedingProfileMinimumSeedersPlaceholder":
    "Deixe vazio para usar o padrão do sistema",
  "settings.seedingProfileMinimumSeedersOffBadge":
    "Verificação de seeders desligada",
  "settings.seedingProfileMinimumSeedersBadge": "≥ {{value}} seeders",
  "settings.seedingMinimumSeedersFloorLabel": "Mínimo padrão de seeders",
  "settings.seedingMinimumSeedersFloorHelp":
    "Aplicado quando nenhum perfil de semeadura abrange o indexador de onde veio um lançamento. Informe 0 para permitir lançamentos sem nenhum seeder.",
  "settings.seedingMinimumSeedersFloorSaved": "Mínimo padrão de seeders salvo.",
  "settings.seedingProfileSeedTimeHelp":
    "Para de semear quando o torrent tiver semeado por este tempo. Vazio delega ao limite do próprio cliente de download.",
  "settings.seedingProfileSeedTimeTransmissionHelp":
    "O Transmission não tem limite de tempo total de semeadura, então lá isto corresponde ao limite de inatividade.",
  "settings.seedingProfileBehaviorColumn": "Comportamento",
  "settings.seedingProfileSeasonPackSummary": "Pacotes de temporada: {{value}}",
  "settings.seedingProfileIgnoresMinimums": "Ignora os mínimos do tracker",
  "settings.seedingProfileNoneAvailable":
    "Ainda não há perfis — crie um em Configurações → Perfis de semeadura",
  "settings.seedingProfileSeasonPackAdvanced":
    "Substituições para pacotes de temporada (avançado)",
  "settings.seedingProfileSeasonPackModeLabel":
    "Metas para pacotes de temporada",
  "settings.seedingProfileSeasonPackModeHelp":
    "Herdar usa as metas acima também para pacotes de temporada. Substituir aplica as metas de pacote de temporada no lugar delas.",
  "settings.seedingProfileSeasonPackInherit": "Herdar",
  "settings.seedingProfileSeasonPackOverride": "Substituir",
  "settings.seedingProfileSeasonPackRatioLabel":
    "Proporção de pacotes de temporada",
  "settings.seedingProfileSeasonPackSeedTimeLabel":
    "Tempo de semeadura de pacotes de temporada",
  "settings.seedingProfileSeasonPackGoalsHelp":
    "Usado somente no modo de substituição. Uma proporção de 0.00 não tem obrigação de semeadura; mínimos de tracker respeitados podem aumentá-la. Um campo vazio delega essa meta ao cliente de download.",
  "settings.seedingProfileHonorTrackerMinimumsLabel":
    "Respeitar mínimos do tracker",
  "settings.seedingProfileHonorTrackerMinimumsHelp":
    "Eleva as metas resolvidas até a proporção mínima e o tempo de semeadura que um lançamento declara, para que trackers privados não registrem um hit and run.",
  "settings.seedingProfilePostImportTrackingLabel": "Após a importação",
  "settings.seedingProfilePostImportTrackingHelp":
    "Se o Scryer continua gerenciando o torrent depois que os arquivos forem importados.",
  "settings.seedingProfilePostImportTrackingPark":
    "Continuar gerenciando até atingir as metas",
  "settings.seedingProfilePostImportTrackingHandOff":
    "Entregar ao cliente de download",
  "settings.seedingProfilePostImportTrackingHandOffBadge": "Entregue",
  "settings.seedingProfilePostImportTrackingHandOffHelp":
    "Após a importação, o Scryer para de gerenciar este torrent: a entrada permanece no cliente, nunca é removida automaticamente e sai da fila. As metas de semeadura e a ação ao atingir a meta deixam de valer — os limites do próprio cliente assumem. Os arquivos ainda são importados por hardlink ou cópia enquanto o torrent está semeando.",
  "settings.seedingProfileGoalMetActionLabel": "Quando a meta for atingida",
  "settings.seedingProfileGoalMetActionHelp":
    "O que acontece com o torrent quando a meta de semeadura é atingida.",
  "settings.seedingProfileGoalMetRemoveEntry": "Remover entrada",
  "settings.seedingProfileGoalMetStopSeeding": "Parar de semear",
  "settings.seedingProfileGoalMetKeep": "Continuar semeando",
  "settings.seedingProfileNeverRemoveLabel": "Nunca remover",
  "settings.seedingProfileNeverRemoveHelp":
    "Bloqueia toda remoção automática dos torrents capturados com este perfil, mesmo depois de atingir a meta. Você precisa removê-los manualmente.",
  "settings.seedingProfileNeverRemoveBadge": "Nunca removido",
  "settings.seedingProfileDefaultTitle": "Perfil de semeadura padrão",
  "settings.seedingProfileDefaultLabel":
    "Aplica-se quando nada mais específico corresponde",
  "settings.seedingProfileDefaultHelp":
    "Usado em capturas de torrent quando nem o indexador nem a entrada de roteamento do cliente de download indicam um perfil.",
  "settings.seedingProfileDefaultNone":
    "Sem padrão — usar os limites do próprio cliente",
  "settings.seedingProfileDefaultBadge": "Padrão",
  "settings.seedingProfileMissing": 'Perfil "{{id}}" ausente',
  "settings.seedingProfileSaved": "Perfil de semeadura salvo.",
  "settings.seedingProfileSaveError": "Falha ao salvar o perfil de semeadura.",
  "settings.seedingProfileDeleted": "Perfil de semeadura excluído.",
  "settings.seedingProfileDeleteError":
    "Falha ao excluir o perfil de semeadura.",
  "settings.seedingProfileDefaultSaved": "Perfil de semeadura padrão salvo.",
  "settings.seedingProfileProwlarrManaged": "Gerenciado pelo Prowlarr",
  "settings.seedingProfileProwlarrManagedMinimum":
    "Gerenciado pelo Prowlarr · mínimo de {{count}} seeders",
  "settings.seedingProfileProwlarrManagedMinimumOne":
    "Gerenciado pelo Prowlarr · mínimo de 1 seeder",
  "settings.seedingProfileProwlarrManagedMinimumOff":
    "Gerenciado pelo Prowlarr · verificação de seeders desligada",
  "settings.seedingProfileInherit": "Herdar o padrão",
  "settings.seedingProfileInheritProwlarrMinimum":
    "Herdar o padrão · mínimo do Prowlarr de {{count}} seeders",
  "settings.seedingProfileInheritProwlarrMinimumOne":
    "Herdar o padrão · mínimo do Prowlarr de 1 seeder",
  "settings.seedingProfileInheritProwlarrMinimumOff":
    "Herdar o padrão · verificação de seeders do Prowlarr desligada",
  "settings.seedingProfileRoutingInherit": "Herdar o padrão global",
  "settings.seedingProfileColumn": "Perfil de semeadura",
  "settings.seedingProfileIndexerLabel": "Perfil de semeadura de {{name}}",
  "settings.seedingProfileRoutingLabel": "Perfil de semeadura de {{name}}",
  "settings.seedingProfileNotApplicable": "Somente indexadores de torrent",
  "status.indexerSeedingProfileSaving": "Salvando o perfil de semeadura…",
  "status.indexerSeedingProfileSaved":
    'Perfil de semeadura salvo para "{{name}}".',
  "settings.mediaServersSection": "Conexões de servidores de mídia",
  "settings.mediaServerCreate": "Salvar servidor de mídia",
  "settings.mediaServerCreateNew": "Conectar um novo servidor de mídia",
  "settings.mediaServerUpdate": "Atualizar servidor de mídia",
  "settings.mediaServerConfirmDiscardTitle":
    "Descartar as edições atuais do servidor de mídia?",
  "settings.mediaServerConfirmDiscardDescription":
    "As edições atuais do servidor de mídia serão perdidas.",
  "settings.mediaServerAuthCapabilities": "Permissões",
  "settings.mediaServerAutoAddEnabled":
    "Adicionar automaticamente novos usuários verificados",
  "settings.mediaServerRefreshOffer":
    "Atualizar a biblioteca deste servidor quando o Scryer importar, renomear, excluir ou mover mídia",
  "settings.mediaServerRefreshOfferHelp":
    "Inscreve esta conexão em Notificações para: {{events}}. Você pode alterar ou remover isso lá.",
  "settings.mediaServerRefreshPluginMissing":
    "A atualização da biblioteca após importações precisa do plugin de notificação deste servidor, que não está instalado. Para instalá-lo, abra",
  "settings.mediaServerPathMappings": "Mapeamentos de caminho",
  "settings.mediaServerPathMappingsHelp":
    "Cada regra é salva como caminho do servidor => caminho do Scryer.",
  "settings.mediaServerValidation": "O nome e a URL base são obrigatórios.",
  "settings.noMediaServersFound":
    "Nenhuma conexão de servidor de mídia encontrada.",
  "settings.capabilities": "Capacidades",
  "settings.credentials": "Credenciais",
  "settings.watchHistory": "Histórico de exibição",
  "settings.watchHistoryNotRead": "Ainda não lido",
  "settings.watchHistoryLastFullRead": "Última leitura completa {{time}}",
  "settings.watchHistoryIncomplete": "Última leitura incompleta",
  "settings.watchHistoryIncompleteHelp":
    "As regras de ciclo de vida tratam o histórico de exibição como desconhecido até que todos os servidores de mídia ativados sejam lidos por completo. Motivo: {{reason}}",
  "settings.watchHistorySignalCount":
    "{{count}} itens assistidos de {{accounts}} contas vinculadas",
  "settings.watchHistoryDisabled": "Não lido enquanto desativado",
  "settings.watchHistoryStale": "Desatualizado",
  "settings.watchHistoryStaleHelp":
    "As regras de ciclo de vida tratam o histórico de exibição como desconhecido até que todos os servidores de mídia ativados tenham sido lidos por completo recentemente.",
  "settings.watchSyncReason.credentialMissing":
    "Nenhuma chave de API está salva para esta conexão.",
  "settings.watchSyncReason.providerUnsupported":
    "Este tipo de servidor de mídia não é compatível com a leitura do histórico de exibição.",
  "settings.watchSyncReason.baseUrlInvalid":
    "A URL base da conexão não é um endereço utilizável.",
  "settings.watchSyncReason.plexServerNotSelected":
    "Nenhum servidor Plex está selecionado para esta conexão.",
  "settings.watchSyncReason.plexServerUnreachable":
    "O servidor Plex selecionado não aparece na conta ou não informa nenhum endereço para acessá-lo.",
  "settings.watchSyncReason.plexAccountIdInvalid":
    "Uma conta do Plex vinculada tem um ID que o servidor não consegue consultar.",
  "settings.watchSyncReason.participantIdMissing":
    "Uma conta vinculada não tem ID de usuário do servidor de mídia.",
  "settings.watchSyncReason.accessDenied":
    "O servidor de mídia recusou o acesso.",
  "settings.watchSyncReason.requestRejected":
    "O servidor de mídia recusou a solicitação.",
  "settings.watchSyncReason.requestFailed":
    "Não foi possível acessar o servidor de mídia.",
  "settings.watchSyncReason.responseUnreadable":
    "O servidor de mídia enviou uma resposta que o Scryer não conseguiu ler.",
  "settings.watchSyncReason.itemsUnreadable":
    "Não foi possível ler alguns itens assistidos.",
  "settings.watchSyncReason.pagingNotHonoured":
    "O servidor de mídia não retornou o histórico de exibição página por página, como solicitado.",
  "settings.watchSyncReason.filterNotHonoured":
    "O servidor de mídia retornou itens não assistidos quando foram pedidos os assistidos.",
  "settings.watchSyncReason.unmappedPlayedMovies":
    "Não foi possível associar alguns filmes assistidos a um título da biblioteca.",
  "settings.watchSyncReason.unplacedFavorites":
    "Não foi possível associar alguns favoritos à mídia da biblioteca, então os favoritos dessa conta não são contados como conhecidos.",
  "settings.watchSyncReason.storeFailed":
    "O Scryer não conseguiu salvar o histórico de exibição que leu.",
  "settings.watchSyncReason.sourceUnavailable":
    "A leitura do histórico de exibição não está disponível nesta build.",
  "settings.apiKeyConfigured": "Chave de API salva",
  "settings.apiKeyMissing": "Chave de API ausente",
  "settings.plexServerSelected": "Servidor Plex selecionado",
  "settings.plexServerMissing": "Servidor Plex não selecionado",
  "settings.discoverPlexServers": "Entrar com o Plex para encontrar servidores",
  "settings.plexServer": "Servidor Plex",
  "settings.plexServerDiscoveryEmpty":
    "O Plex não retornou nenhum servidor acessível.",
  "settings.plexServerDiscoveryRequired":
    "Entre com o Plex e selecione um servidor antes de ativar o login, a vinculação ou a adição automática do Plex.",
  "settings.setupViaApiKey": "Configurar via chave de API",
  "settings.loginAsAdmin": "Entrar como administrador",
  "settings.clearSavedApiKey": "Limpar a chave de API salva",
  "settings.adminUsername": "Nome de usuário do administrador",
  "settings.adminPassword": "Senha do administrador",
  "settings.downloadClientCreate": "Salvar cliente de download",
  "settings.downloadClientCreateNew": "Conectar um cliente de download",
  "settings.downloadClientUpdate": "Atualizar cliente de download",
  "settings.downloadClientConfirmDiscardTitle":
    "Descartar as edições atuais do cliente de download?",
  "settings.downloadClientConfirmDiscardDescription":
    "As edições atuais do cliente de download serão perdidas.",
  "settings.downloadClientUseSsl": "Usar SSL",
  "settings.downloadClientUrlBase": "URL base",
  "settings.downloadClientUrlPreview": "URL base calculada",
  "settings.downloadClientCategory": "Categoria",
  "settings.downloadClientRecentPriority": "Prioridade da fila recente",
  "settings.downloadClientOlderPriority": "Prioridade da fila antiga",
  "settings.downloadClientPriorityForce": "Forçar",
  "settings.downloadClientPriorityVeryHigh": "Muito alta",
  "settings.downloadClientPriorityHigh": "Alta",
  "settings.downloadClientPriorityNormal": "Normal",
  "settings.downloadClientPriorityLow": "Baixa",
  "settings.downloadClientPriorityVeryLow": "Muito baixa",
  "settings.downloadClientPriority": "Prioridade",
  "settings.downloadClientRemoveCompleted": "Remover concluídos",
  "settings.downloadClientRemoveFailed": "Remover com falha",
  "settings.downloadClientRemoveFailedTorrentHelp":
    '"Remover com falha" vale para downloads que falharam no cliente. Um torrent cuja importação o Scryer recusou é sempre tratado como um importado: ele semeia até a meta e depois o cliente o remove.',
  "settings.downloadClientUseSslInfo":
    "Usar SSL/TLS ao conectar a este cliente de download.",
  "settings.downloadClientRemotePathMappings": "Mapeamentos de caminho remoto",
  "settings.downloadClientRemotePathMappingsHelp":
    "Mapeie os caminhos informados pelo cliente de download dentro do contêiner ou host dele para caminhos locais que o Scryer consegue ler. Insira uma regra por linha como REMOTE => LOCAL.",
  "settings.downloadClientFilesystemPathMapping":
    "Mapeamento de caminhos do sistema de arquivos (avançado)",
  "settings.downloadClientFilesystemPathMappingHelp":
    "Mapeamentos de caminho remoto raramente são necessários. Use-os somente quando o Scryer e este cliente de download veem a mesma pasta de downloads em caminhos diferentes do sistema de arquivos.",
  "settings.downloadClientRemotePathMappingsRemoteLabel": "Caminho remoto",
  "settings.downloadClientRemotePathMappingsRemoteHelp":
    "Caminho informado pelo cliente de download.",
  "settings.downloadClientRemotePathMappingsLocalLabel": "Caminho local",
  "settings.downloadClientRemotePathMappingsLocalHelp":
    "Caminho que o Scryer deve usar nesta máquina.",
  "settings.downloadClientRemotePathMappingsAdd": "Adicionar mapeamento",
  "settings.downloadClientRemotePathMappingsEmptyState":
    "Nenhum mapeamento de caminho configurado ainda. Adicione um somente se o Scryer não conseguir ler o caminho informado pelo cliente de download.",
  "settings.downloadClientRemotePathMappingsExampleLabel": "Exemplo",
  "settings.downloadClientRemotePathMappingsRemoteRequired":
    "O caminho remoto é obrigatório quando há uma linha de mapeamento.",
  "settings.downloadClientRemotePathMappingsLocalRequired":
    "O caminho local é obrigatório quando há uma linha de mapeamento.",
  "settings.downloadClientRemotePathMappingsLocalAbsolute":
    "O caminho local deve ser um caminho absoluto.",
  "settings.downloadClientRemotePathMappingsRemoteDuplicate":
    "O caminho remoto repete outro mapeamento deste cliente.",
  "settings.downloadClientSabnzbdAuthHelp":
    "O SABnzbd aceita uma chave de API ou usuário/senha. Para o Decypharr, normalmente é host :8282, base da URL /sabnzbd, usuário = a URL do seu Arr, senha = o token do seu Arr.",
  "settings.downloadClientSabnzbdNzbdavHelp":
    "Para o NzbDav, aponte os downloads concluídos compatíveis com SAB para o caminho montado de completed-symlinks, confirme que o Scryer consegue ler essa montagem localmente e adicione mapeamentos de caminho remoto se o NzbDav informar um caminho visível diferente.",
  "settings.downloadClientQbittorrentDecypharrHelp":
    "For Decypharr-backed qBittorrent, use your Arr URL as the username and your Arr token as the password.",
  "settings.downloadClientDecypharrFilesystemHelp":
    "Completed-download import only works from paths Scryer can read locally. Mount Decypharr or NzbDav output paths into Scryer and add remote path mappings when the reported paths differ.",
  "settings.downloadClientNamePlaceholder": "Meu cliente de download",
  "settings.downloadClientHostPlaceholder": "download.example.com",
  "settings.downloadClientUrlBasePlaceholder": "ex: api",
  "settings.downloadClientPortPlaceholder": "8080",
  "settings.downloadClientCategoryPlaceholder": "series",
  "settings.downloadClientStatus": "Status",
  "settings.downloadClientLastError": "Erro",
  "settings.downloadClientLastSeen": "Visto {{time}}",
  "settings.downloadClientNoActivity": "Sem atividade",
  "settings.downloadClientRoutingScope":
    "Metadados do cliente de download para {{scope}}",
  "settings.downloadClientRoutingGloballyEnabled": "Habilitado globalmente",
  "settings.downloadClientRoutingEnabled": "Habilitado",
  "settings.noDownloadClientsFound": "Nenhum cliente de download encontrado.",
  "settings.indexerRoutingScope": "Metadados do indexador para {{scope}}",
  "settings.indexerRoutingCategories": "Categorias",
  "settings.indexerRoutingGloballyEnabled": "Habilitado globalmente",
  "settings.indexerRoutingEnabled": "Habilitado",
  "settings.indexerRoutingCategoriesPlaceholder": "Selecionar categorias",
  "settings.indexerRoutingNoIndexers": "Nenhum indexador encontrado.",
  "settings.indexerRoutingCustomCategories": "Códigos personalizados",
  "settings.indexerRoutingCustomCategoryPlaceholder":
    "ID numérico das caps do indexador",
  "settings.indexerRoutingCustomCategoryAdd": "Adicionar",
  "settings.indexerRoutingIndexerCategories": "Também neste indexador",
  "settings.indexerCategorySeries": "Séries",
  "settings.indexerCategoryMovies": "Filmes",
  "settings.indexerCategoryOther": "Outros",
  "settings.indexerCategoryForeign": "Estrangeiro",
  "settings.indexerCategorySd": "SD",
  "settings.indexerCategoryHd": "HD",
  "settings.indexerCategoryUhd": "UHD",
  "settings.indexerCategorySport": "Esporte",
  "settings.indexerCategoryAnime": "Anime",
  "settings.indexerCategoryDocumentary": "Documentário",
  "settings.indexerCategoryBluRay": "Blu-ray",
  "settings.indexerCategoryThreeD": "3D",
  "settings.indexerCategoryMisc": "Diversos",
  "indexerCategory.labelCategory": "Categoria",
  "settings.downloadClientValidation": "Nome e host são obrigatórios.",
  "settings.downloadClientBaseUrlRequired":
    "Um host e porta válidos são obrigatórios.",
  "settings.folderTemplateLabel": "Modelo de pasta",
  "settings.folderTemplatePlaceholder": "Exemplo",
  "settings.folderTemplateRequired": "O modelo de pasta é obrigatório.",
  "settings.seasonFolderTemplateLabel": "Modelo de pasta de temporada",
  "settings.seasonFolderTemplatePlaceholder": "Temporada {season}",
  "settings.seasonFolderTemplateRequired":
    "O modelo de pasta de temporada é obrigatório.",
  "settings.specialsFolderTemplateLabel": "Modelo de pasta de especiais",
  "settings.specialsFolderTemplatePlaceholder": "Especiais",
  "settings.specialsFolderTemplateRequired":
    "O modelo de pasta de especiais é obrigatório.",
  "settings.seasonFolderTemplateMustContainSeason":
    "O modelo de pasta de temporada deve incluir {season}.",
  "settings.seasonFolderValidationUnknownToken":
    "Modelos de pasta de temporada aceitam {season}, título, ano e tokens de ID externo. Token inválido: {{token}}",
  "settings.folderRenameSectionTitle": "Renomeação de pastas",
  "settings.renameTemplateLabel": "Template de renomeação",
  "settings.renameTemplateNoExtensionTitle": "Salvar sem {ext}?",
  "settings.renameTemplateNoExtensionDescription":
    "Este modelo de renomeação não tem o token {ext}. O Scryer adicionará a extensão de cada arquivo ao final do nome.",
  "settings.renameTemplateNoExtensionConfirm": "Salvar mesmo assim",
  "settings.renameTemplatePlaceholder": "Marcador",
  "settings.renameTemplateRequired": "O template de renomeação é obrigatório.",
  "settings.renameCollisionPolicyLabel": "Política de colisão",
  "settings.renameCollisionPolicySkip": "Ignorar",
  "settings.renameCollisionPolicyError": "Erro",
  "settings.renameCollisionPolicyReplaceIfBetter": "Substituir se melhor",
  "settings.renameMissingMetadataPolicyLabel": "Política de metadados ausentes",
  "settings.renameMissingMetadataPolicyFallbackTitle":
    "Usar título como fallback",
  "settings.renameMissingMetadataPolicySkip": "Ignorar",
  "settings.renameSectionTitle": "Renomeação de arquivos",
  "settings.renameReferenceTitle": "Referência",
  "settings.renameReferenceTokens": "Tokens",
  "settings.renameReferenceFunctions": "Funções",
  "settings.renameReferenceFiles": "Arquivos",
  "settings.renameReferenceFolders": "Pastas",
  "settings.renameLiteralBracesLabel": "Chaves literais",
  "settings.renameFunctionTruncateTitle": "Comprimento",
  "settings.renameFunctionOptionalGroupTitle": "Grupo opcional",
  "settings.renameOptionalGroupDescription":
    "Renderiza o grupo somente quando o token de guarda tem um valor. Grupos opcionais não podem ser aninhados.",
  "settings.renameFunctionWhitespaceTitle": "Espaços em branco",
  "settings.renameFunctionWhitespaceDescription":
    "Use um filtro de espaço para escolher o separador do texto do token.",
  "settings.renameFunctionPaddingTitle": "Preenchimento numérico",
  "settings.renameFunctionChainTitle": "Encadeamento",
  "settings.renameFunctionBracesTitle": "Chaves",
  "settings.renameTruncateFilterLabel":
    "Limita um token aos primeiros N caracteres.",
  "settings.renameNumberPaddingLabel":
    "Preenche tokens numéricos até N dígitos.",
  "settings.renameSpaceUnderscoreFilterLabel":
    "Substitui espaços em branco por sublinhados.",
  "settings.renameSpaceDotFilterLabel":
    "Substitui espaços em branco por pontos.",
  "settings.renameSpaceDashFilterLabel":
    "Substitui espaços em branco por hifens.",
  "settings.renameSpaceRemoveFilterLabel":
    "Remove os espaços em branco do valor do token.",
  "settings.renameFilterChainLabel":
    "Executa os filtros da esquerda para a direita.",
  "settings.renameTokenTitle": "Nome do título",
  "settings.renameTokenYear": "Ano de lançamento",
  "settings.renameTokenTitleWithYear":
    "Nome do título seguido do ano, adicionado só quando o nome ainda não termina com ele",
  "settings.renameTokenTitleWithoutYear":
    "Nome do título sem o ano que houver no final",
  "settings.renameTokenTitleWithArticle":
    "Título com o artigo inicial movido para o final, conforme o idioma dos metadados",
  "settings.renameTokenTitleFirstCharacter":
    "Primeira letra ou dígito após a ordenação de artigos conforme o idioma; preserva caracteres não latinos e recorre a _",
  "rename.namingLanguage": "Idioma de nomenclatura: {{language}}",
  "rename.organizingFolderChanges":
    "Títulos que mudam de pasta de organização: {{count}}",
  "settings.renameTokenQuality": "Qualidade (ex: 1080p)",
  "settings.renameTokenEdition": "Edição (ex: Director's Cut)",
  "settings.renameTokenImdbId": "ID do IMDb",
  "settings.renameTokenTmdbId": "ID do TMDb",
  "settings.renameTokenTvdbId": "ID do TVDb",
  "settings.renameTokenAnidbId": "ID do AniDB",
  "settings.renameTokenMalId": "ID do MAL",
  "settings.renameTokenAnilistId": "ID do AniList",
  "settings.renameTokenSource": "Fonte (ex: BluRay, WEB-DL)",
  "settings.renameTokenDynamicRange": "Faixa dinâmica (ex: HDR10, DV, HDR10+)",
  "settings.renameTokenRevision": "Revisão do lançamento (Proper/REPACK)",
  "settings.renameTokenIs3d": "Indicador 3D",
  "settings.renameTokenVideoCodec": "Codec de vídeo (ex: x265)",
  "settings.renameTokenAudioCodec": "Codec de áudio (ex: DTS)",
  "settings.renameTokenAudioChannels": "Canais de áudio (ex: 5.1)",
  "settings.renameTokenAudioLanguages":
    "Idiomas das faixas de áudio (ex: JPN+ENG)",
  "settings.renameTokenVideoBitDepth": "Profundidade de bits do vídeo (ex: 10)",
  "settings.renameTokenSeason": "Número da temporada",
  "settings.renameTokenSeasonOrder": "Ordem da temporada (posição narrativa)",
  "settings.renameTokenSeasonName":
    "Nome da temporada na numeração da comunidade",
  "settings.renameTokenEpisode": "Número do episódio",
  "settings.renameTokenAbsoluteEpisode": "Número absoluto do episódio",
  "settings.renameTokenEpisodeTitle": "Título do episódio",
  "settings.renameTokenGroup": "Grupo de lançamento",
  "settings.renameTokenExt": "Extensão do arquivo",
  "settings.renameValidationUnmatchedOpen": "Chave de abertura '{' sem fechar",
  "settings.renameValidationUnmatchedClose":
    "Chave de fechamento '}' sem abrir",
  "settings.renameValidationUnknownToken": "Token desconhecido: {{token}}",
  "settings.renameValidationInvalidPadding":
    "O preenchimento numérico deve ser um inteiro ASCII de 0 a 240: {{padding}}",
  "settings.renameValidationInvalidFilter":
    "Filtro de token inválido: {{filter}}",
  "settings.folderValidationUnknownToken":
    "Templates de pasta aceitam {title}, {year} e tokens de ID externos. Token inválido: {{token}}",
  "settings.folderValidationEmpty": "O modelo de pasta não pode ficar vazio",
  "settings.folderValidationLeafTitleToken":
    "A última pasta do modelo deve incluir um token de título ou de ID externo",
  "settings.folderValidationIllegalCharacter":
    "O modelo de pasta contém um caractere não permitido pelo sistema de arquivos: {{character}}",
  "settings.renameValidationEmpty":
    "O template de renomeação não pode estar vazio",
  "settings.renameValidationInvalidOptionalGroup": "Grupo opcional inválido",
  "settings.renameValidationNestedOptionalGroup":
    "Grupos opcionais não podem ser aninhados",
  "settings.renameValidationUnsupportedOptionalFallback":
    "Grupos opcionais não aceitam ramificações alternativas",
  "settings.mediaSettingsSaved": "Configurações de mídia salvas.",
  "rename.previewButton": "Visualizar renomeação",
  "rename.previewing": "Visualizando…",
  "rename.applyButton": "Aplicar renomeação",
  "rename.applying": "Aplicando…",
  "rename.currentPath": "Atual",
  "rename.proposedPath": "Proposto",
  "rename.planSummary":
    "{{total}} item(ns), {{renamable}} renomeáveis, {{noop}} sem alteração, {{conflicts}} conflitos, {{errors}} erros",
  "rename.noRenamableFiles": "Nenhum arquivo precisa ser renomeado.",
  "rename.blockedFiles":
    "{{count}} arquivo(s) não podem ser renomeados e impedirão a renomeação deste título.",
  "rename.sampleNote":
    "Mostrando os primeiros {{shown}} de {{renamable}} arquivos a renomear.",
  "settings.sectionTitle": "Configurações • {{section}}",
  "settings.generalText": "Configurações gerais do aplicativo.",
  "settings.verificationDepthHelp":
    "Com que rigor o Scryer confere um arquivo copiado antes de mexer na origem.",
  "settings.verificationDepthLabel": "Profundidade da verificação",
  "settings.verificationDepthFull": "Releitura completa",
  "settings.verificationDepthFullHelp":
    "Relê a cópia por inteiro e compara com a soma de verificação calculada durante a cópia.",
  "settings.verificationDepthQuick": "Verificação rápida (padrão)",
  "settings.verificationDepthQuickHelp":
    "Compara o tamanho do arquivo e amostras do início e do fim. Mais rápido, com garantia mais fraca.",
  "settings.verificationDepthSaved": "Profundidade da verificação salva.",
  "settings.uiSaved": "Configurações de exibição salvas.",
  "settings.generalPlaceholder":
    "Configure idioma e outras preferências globais.",
  "settings.dateTimeFormatLabel": "Formato de data e hora",
  "settings.dateTimeFormatLocale": "Padrão regional",
  "settings.dateTimeFormatIso24h": "AAAA-MM-DD, horário de 24 horas",
  "settings.dateTimeFormatHelp":
    "Controla como datas e horas são exibidas na interface.",
  "settings.historyRetentionTitle": "Retenção do histórico",
  "settings.historyRetentionHelp":
    "Isso preserva o histórico visível ao usuário e a trilha de auditoria do Scryer. As alterações entram em vigor na próxima execução da limpeza.",
  "settings.historyRetentionExternalHelp":
    "A limpeza operacional dos dados temporários de aquisição continua sendo executada, e isso não controla o histórico mantido por SABnzbd, NZBGet ou Weaver.",
  "settings.featuresHeader": "Recursos",
  "settings.apiExplorerLabel": "Ativar o explorador de API",
  "settings.apiExplorerHelp":
    "Adiciona o GraphiQL ao item de navegação da API para usuários com Gerenciar configurações do sistema. As solicitações são executadas com as permissões de biblioteca da chave de API ou do OAuth.",
  "apiExplorer.accessMode": "Acessar como",
  "apiExplorer.renameTab": "Renomear aba",
  "apiExplorer.tabName": "Nome da aba",
  "apiExplorer.apiKey": "Chave de API",
  "apiExplorer.oauth": "Aplicativo OAuth",
  "apiExplorer.apiKeyHelp":
    "Suas permissões de aplicativo e de biblioteca, sem acesso interativo à conta. Assinaturas não estão disponíveis.",
  "apiExplorer.oauthHelp":
    "Somente suas permissões de biblioteca. Configurações do aplicativo e operações de conta não estão disponíveis.",
  "apiExplorer.sessionHelp":
    "Usa sua sessão atual. Não exige credenciais nem configuração de cliente.",
  "settings.experimentalFeaturesLabel": "Ativar recursos experimentais",
  "settings.experimentalFeaturesHelp":
    "Mostra recursos que ainda estão sendo finalizados para todos nesta instância: mover títulos entre bibliotecas e raízes, e as regras de ciclo de vida.",
  "settings.personalizedDiscoveryLabel": "Descoberta personalizada",
  "settings.personalizedDiscoveryHelp":
    "Envia um resumo da sua biblioteca para o gateway de metadados para que a Descoberta possa recomendar títulos com base no que você tem. Desative para limitar a Descoberta aos feeds públicos.",
  "settings.disabledFacetsLabel": "Tipos de mídia",
  "settings.disabledFacetsHelp":
    "Desliga um tipo de mídia para todos. Ele sai da navegação, da descoberta, da busca e dos seletores, e as buscas, verificações e atualizações dele param. Os títulos que você já tem continuam acessíveis.",
  "settings.disabledFacetsLastEnabled":
    "Pelo menos um tipo de mídia deve continuar ligado.",
  "settings.srrdbFilenameRecoveryLabel":
    "Recuperar nomes de arquivo ofuscados no srrdb.com",
  "settings.srrdbFilenameRecoveryHelp":
    "Quando uma importação automática do SABnzbd ou do NZBGet contém arquivos de vídeo com nomes ofuscados, o Scryer envia a soma de verificação CRC-32 e o tamanho de cada arquivo para o srrdb.com, um serviço de terceiros, para consultar o nome original. Nada mais sobre sua biblioteca ou sobre o arquivo é enviado. Os arquivos no disco nunca são renomeados.",
  "discovery.personalizedDisabled":
    "A descoberta personalizada está desativada nesta instância.",
  "discovery.browseBy.action": "Ação",
  "discovery.browseBy.adventure": "Aventura",
  "discovery.browseBy.comedy": "Comédia",
  "discovery.browseBy.crime": "Crime",
  "discovery.browseBy.documentary": "Documentários",
  "discovery.browseBy.drama": "Drama",
  "discovery.browseBy.family": "Família",
  "discovery.browseBy.fantasy": "Fantasia",
  "discovery.browseBy.history": "História",
  "discovery.browseBy.horror": "Terror",
  "discovery.browseBy.mystery": "Mistério",
  "discovery.browseBy.romance": "Romance",
  "discovery.browseBy.science-fiction": "Ficção científica",
  "discovery.browseBy.thriller": "Suspense",
  "discovery.browseBy.war": "Guerra",
  "discovery.browseBy.western": "Faroeste",
  "discovery.browseBy.sports": "Esportes",
  "discovery.browseBy.supernatural": "Sobrenatural",
  "discovery.browseBy.coming-of-age": "Amadurecimento",
  "discovery.browseBy.found-family": "Família escolhida",
  "discovery.browseBy.revenge": "Vingança",
  "discovery.browseBy.heist": "Assaltos",
  "discovery.browseBy.time-travel": "Viagem no tempo",
  "discovery.browseBy.dystopia": "Distopia",
  "discovery.browseBy.cyberpunk": "Cyberpunk",
  "discovery.browseBy.superhero": "Super-heróis",
  "discovery.browseBy.vampire": "Vampiros",
  "discovery.browseBy.zombie": "Zumbis",
  "discovery.browseBy.survival": "Sobrevivência",
  "discovery.browseBy.space": "Espaço",
  "discovery.browseBy.detective": "Detetives",
  "discovery.browseBy.organized-crime": "Crime organizado",
  "discovery.browseBy.period-drama": "Dramas de época",
  "discovery.browseBy.psychological": "Psicológico",
  "discovery.browseBy.mythology": "Mitologia",
  "discovery.browseBy.isekai": "Isekai",
  "discovery.browseBy.mecha": "Mecha",
  "discovery.browseBy.martial-arts": "Artes marciais",
  "discovery.browseBy.music": "Música",
  "discovery.browseBy.workplace": "Ambiente de trabalho",
  "discovery.browseBy.medical": "Médico",
  "discovery.browseBy.military": "Militar",
  "discovery.browseBy.spy": "Espiões",
  "discovery.browseBy.royal-politics": "Intriga palaciana",
  "discovery.browseBy.first-love": "Primeiro amor",
  "discovery.browseBy.forbidden-love": "Amor proibido",
  "discovery.browseBy.lgbtq": "LGBTQ+",
  "discovery.browseBy.samurai": "Samurais",
  "discovery.browseBy.magical-girl": "Garotas mágicas",
  "discovery.browseBy.genreHeading": "Navegar por gênero",
  "discovery.browseBy.themeHeading": "Navegar por tema",
  "discovery.browseBy.titleCount": "{{count}} títulos",
  "discovery.railScroll.right": "{{heading}}: rolar para a direita",
  "discovery.railScroll.left": "{{heading}}: rolar para a esquerda",
  "discovery.section.seeAll": "Ver tudo",
  "discovery.section.seeAllLabel": "Ver tudo: {{section}}",
  "discovery.section.backToDiscovery": "Voltar para Descobrir",
  "discovery.section.titleCount": "{{count}} títulos",
  "discovery.section.sortLabel": "Ordenar por",
  "discovery.section.sort.relevance": "Relevância",
  "discovery.section.sort.popularity": "Popularidade",
  "discovery.section.sort.rating": "Avaliação",
  "discovery.section.sort.releaseDate": "Data de lançamento",
  "discovery.section.sort.title": "Título",
  "discovery.section.hideOwned": "Ocultar os que já tenho",
  "discovery.section.hideRequested": "Ocultar solicitados",
  "discovery.section.empty": "Nenhum título corresponde a estes filtros.",
  "discovery.section.loadMore": "Carregar mais",
  "discovery.section.preferenceSaveFailed":
    "Não foi possível salvar a preferência de grade.",
  "discovery.section.fromYourWatchlist": "Da sua lista para assistir",
  "discovery.section.almostComplete": "Quase completos",
  "discovery.section.nextAnimeSeason": "Próxima temporada de anime",
  "discovery.section.popularInAnime": "Populares em anime",
  "discovery.section.thisSeasonInAnime": "Nesta temporada de anime",
  "discovery.section.comingSoonMovies": "Em breve: filmes",
  "discovery.section.comingSoonSeries": "Em breve: séries",
  "discovery.section.topRatedForYou": "Mais bem avaliados para você",
  "discovery.section.topRated": "Mais bem avaliados",
  "discovery.section.recommended": "Recomendados",
  "discovery.notInterested": "Não tenho interesse",
  "discovery.hiddenTitles": "Títulos ocultos",
  "discovery.showHidden": "Mostrar ocultos",
  "discovery.updatePending": "Atualização pendente",
  "discovery.updatePendingHint":
    "As novas alterações da biblioteca aparecerão após a próxima sincronização.",
  "discovery.rail.becauseYouLike.action": "Porque você gosta de ação",
  "discovery.rail.becauseYouLike.adventure": "Porque você gosta de aventura",
  "discovery.rail.becauseYouLike.comedy": "Porque você gosta de comédias",
  "discovery.rail.becauseYouLike.crime":
    "Porque você gosta de histórias policiais",
  "discovery.rail.becauseYouLike.documentary":
    "Porque você gosta de documentários",
  "discovery.rail.becauseYouLike.drama": "Porque você gosta de drama",
  "discovery.rail.becauseYouLike.family":
    "Porque você gosta de entretenimento em família",
  "discovery.rail.becauseYouLike.fantasy": "Porque você gosta de fantasia",
  "discovery.rail.becauseYouLike.history": "Porque você gosta de história",
  "discovery.rail.becauseYouLike.horror": "Porque você gosta de terror",
  "discovery.rail.becauseYouLike.mystery": "Porque você gosta de mistérios",
  "discovery.rail.becauseYouLike.romance": "Porque você gosta de romance",
  "discovery.rail.becauseYouLike.science-fiction":
    "Porque você gosta de ficção científica",
  "discovery.rail.becauseYouLike.thriller": "Porque você gosta de suspense",
  "discovery.rail.becauseYouLike.war":
    "Porque você gosta de histórias de guerra",
  "discovery.rail.becauseYouLike.western": "Porque você gosta de faroeste",
  "discovery.rail.becauseYouLike.sports":
    "Porque você gosta de histórias de esporte",
  "discovery.rail.becauseYouLike.supernatural":
    "Porque você gosta do sobrenatural",
  "discovery.rail.becauseYouLike.coming-of-age":
    "Porque você gosta de histórias de amadurecimento",
  "discovery.rail.becauseYouLike.found-family":
    "Porque você gosta de famílias escolhidas",
  "discovery.rail.becauseYouLike.revenge":
    "Porque você gosta de histórias de vingança",
  "discovery.rail.becauseYouLike.heist": "Porque você gosta de assaltos",
  "discovery.rail.becauseYouLike.time-travel":
    "Porque você gosta de viagens no tempo",
  "discovery.rail.becauseYouLike.dystopia": "Porque você gosta de distopias",
  "discovery.rail.becauseYouLike.cyberpunk": "Porque você gosta de cyberpunk",
  "discovery.rail.becauseYouLike.superhero":
    "Porque você gosta de super-heróis",
  "discovery.rail.becauseYouLike.vampire": "Porque você gosta de vampiros",
  "discovery.rail.becauseYouLike.zombie": "Porque você gosta de zumbis",
  "discovery.rail.becauseYouLike.survival":
    "Porque você gosta de histórias de sobrevivência",
  "discovery.rail.becauseYouLike.space":
    "Porque você gosta de aventuras espaciais",
  "discovery.rail.becauseYouLike.detective":
    "Porque você gosta de histórias de detetive",
  "discovery.rail.becauseYouLike.organized-crime":
    "Porque você gosta de crime organizado",
  "discovery.rail.becauseYouLike.period-drama":
    "Porque você gosta de dramas de época",
  "discovery.rail.becauseYouLike.psychological":
    "Porque você gosta de histórias psicológicas",
  "discovery.rail.becauseYouLike.mythology": "Porque você gosta de mitologia",
  "discovery.rail.becauseYouLike.isekai": "Porque você gosta de isekai",
  "discovery.rail.becauseYouLike.mecha": "Porque você gosta de mecha",
  "discovery.rail.becauseYouLike.martial-arts":
    "Porque você gosta de artes marciais",
  "discovery.rail.becauseYouLike.music":
    "Porque você gosta de histórias musicais",
  "discovery.rail.becauseYouLike.workplace":
    "Porque você gosta de histórias de escritório",
  "discovery.rail.becauseYouLike.medical":
    "Porque você gosta de dramas médicos",
  "discovery.rail.becauseYouLike.military":
    "Porque você gosta de histórias militares",
  "discovery.rail.becauseYouLike.spy":
    "Porque você gosta de histórias de espionagem",
  "discovery.rail.becauseYouLike.royal-politics":
    "Porque você gosta de intrigas da realeza",
  "discovery.rail.becauseYouLike.first-love":
    "Porque você gosta de histórias de primeiro amor",
  "discovery.rail.becauseYouLike.forbidden-love":
    "Porque você gosta de amores proibidos",
  "discovery.rail.becauseYouLike.lgbtq":
    "Porque você gosta de histórias LGBTQ+",
  "discovery.rail.becauseYouLike.samurai": "Porque você gosta de samurais",
  "discovery.rail.becauseYouLike.magical-girl":
    "Porque você gosta de garotas mágicas",
  "settings.keepHistoryForever": "Manter histórico para sempre",
  "settings.historyRetentionDaysHeader": "Manter histórico por",
  "settings.historyRetentionDaysSuffix": "dias",
  "settings.securitySessionDurationSuffix": "dias",
  "settings.generalSaved": "Configurações gerais salvas.",
  "settings.historyRetentionValidation":
    "Os dias de retenção do histórico devem ser no mínimo 1, a menos que o histórico seja mantido para sempre.",
  "settings.imageCacheTitle": "Cache de imagens",
  "settings.imageCacheMaxSizeLabel": "Tamanho do cache de imagens",
  "settings.imageCacheMbSuffix": "MiB",
  "settings.imageCacheEnvOverride":
    "SCRYER_IMAGE_CACHE_MAX_BYTES está ativa. O valor dela está em vigor; o limite salvo passa a valer depois que a substituição pelo ambiente for removida.",
  "settings.imageCacheMaxSizeValidation":
    "O tamanho máximo do cache de imagens deve ser de pelo menos 1 MiB.",
  "settings.clearImageCache": "Limpar cache de imagens",
  "settings.clearingImageCache": "Limpando o cache de imagens…",
  "settings.imageCacheClearQueued":
    "Redefinição do cache de imagens enfileirada.",
  "settings.pluginHttpTrustTitle": "Certificados HTTPS confiáveis para plugins",
  "settings.pluginHttpTrustAdvancedLabel": "Recurso avançado",
  "settings.pluginHttpTrustStoredCount": "{{count}} armazenados",
  "settings.pluginHttpTrustDescription":
    "Amplia a confiança HTTPS de saída dos plugins WASM com autoridades certificadoras privadas ou autogerenciadas adicionais.",
  "settings.pluginHttpTrustWarningTitle":
    "Use isto somente quando confiar na autoridade certificadora",
  "settings.pluginHttpTrustWarningBody":
    "Estes certificados ampliam a confiança HTTPS das solicitações de saída dos plugins. Envie somente arquivos de autoridade certificadora que você controla ou em que confia explicitamente.",
  "settings.pluginHttpTrustUploadButton": "Enviar certificados confiáveis",
  "settings.pluginHttpTrustClearButton": "Limpar tudo",
  "settings.pluginHttpTrustEmpty":
    "Nenhum certificado confiável adicional enviado.",
  "settings.pluginHttpTrustEntryLabel": "Certificado confiável",
  "settings.pluginHttpTrustUploadMissingCertificate":
    "O arquivo enviado não continha um bloco de certificado PEM nem um certificado DER.",
  "settings.pluginHttpTrustUploadTrailingText":
    "O arquivo PEM enviado continha texto inesperado que não é de certificado.",
  "settings.pluginHttpTrustUploadInvalidCertificate":
    "Não foi possível interpretar o certificado enviado.",
  "settings.pluginHttpTrustUploadReadError":
    "Não foi possível processar o arquivo de certificado enviado.",
  "settings.languageChangeTitle": "Alterar idioma",
  "settings.languageChangeWarning":
    "Mudar para {{language}} baixará novamente os metadados de todos os títulos da sua biblioteca (nomes, descrições, classificação de títulos) no novo idioma. Isso pode levar vários minutos dependendo do tamanho da sua biblioteca. A interface mudará imediatamente.",
  "settings.languageChangeConfirm": "Alterar idioma",
  "settings.metadataRehydrationStarted":
    "A reidratação de metadados foi iniciada. Os títulos serão atualizados em segundo plano.",
  "settings.metadataLanguageMismatch":
    "Títulos e descrições são obtidos neste idioma: {{current}}.",
  "settings.metadataLanguageApply": "Usar {{language}} para os metadados",
  "theme.label": "Tema",
  "theme.light": "Claro",
  "theme.dark": "Escuro",
  "theme.system": "Sistema",
  "search.globalPlaceholder": "Buscar filmes, séries, anime e configurações…",
  "search.globalPlaceholderNoLibrary":
    "Buscar filmes, séries, anime, configurações e ações…",
  "search.overlayPlaceholder":
    "Buscar filmes, séries, anime, sua biblioteca e navegação…",
  "search.overlayPlaceholderNoLibrary":
    "Buscar filmes, séries, anime, configurações e ações…",
  "search.shortcutHint": "⌘K",
  "search.shortcutHintControl": "Ctrl+K",
  "search.title": "Busca global",
  "search.subtitle":
    "Buscar filmes, séries, anime, sua biblioteca e navegação.",
  "search.subtitleNoLibrary":
    "Buscar filmes, séries, anime, configurações e ações.",
  "search.subtitleWithQuery": "Resultados para “{{query}}”",
  "search.statusLoading": "Buscando “{{query}}”…",
  "search.statusResultOne": "1 resultado para “{{query}}”",
  "search.statusResultOther": "{{count}} resultados para “{{query}}”",
  "search.statusNoResults": "Nenhuma correspondência para “{{query}}”",
  "search.tabAll": "Tudo",
  "search.tabLibrary": "Na biblioteca",
  "search.inLibrary": "Na biblioteca",
  "search.actionsAndSettings": "Ações e configurações",
  "search.alreadyInCollection": "já na sua coleção",
  "search.resultCountOne": "1 resultado",
  "search.resultCountOther": "{{count}} resultados",
  "search.monitored": "Monitorado",
  "search.unmonitored": "Não monitorado",
  "search.view": "Ver",
  "search.viewAll": "Ver tudo",
  "search.add": "Adicionar",
  "search.addToAnotherLibrary": "Adicionar a outra biblioteca",
  "search.requestForAnotherLibrary": "Solicitar para outra biblioteca",
  "search.chooseLibraryToView": "Escolha a biblioteca em que ver {{name}}",
  "search.footerTip":
    "Não encontrou? Tente outro termo ou verifique seus indexadores.",
  "search.searchTips": "Dicas de busca",
  "search.tipTitles":
    "Busque por filme, série, anime, catálogo, seção de configurações ou ação.",
  "search.tipTitlesNoLibrary":
    "Busque por filme, série, anime, seção de configurações ou ação.",
  "search.tipTabs":
    "Use abas para limitar resultados à biblioteca, navegação ou um tipo de catálogo.",
  "search.tipTabsNoLibrary":
    "Use abas para limitar resultados à navegação ou a um tipo de catálogo.",
  "search.tipIndexers":
    "Use um termo mais amplo antes de verificar indexadores para títulos ausentes dos metadados.",
  "search.noMatchesFor": "Nenhuma correspondência para “{{query}}”",
  "search.emptyHint":
    "Tente outro filme, série, anime, catálogo, seção de configurações ou ação.",
  "search.emptyHintNoLibrary":
    "Tente outro filme, série, anime, seção de configurações ou ação.",
  "search.minimumQueryTitle": "Continue digitando",
  "search.minimumQueryHint":
    "Digite pelo menos 2 caracteres para buscar na sua biblioteca e metadados.",
  "search.minimumQueryHintNoLibrary":
    "Digite pelo menos 2 caracteres para buscar metadados.",
  "search.noCatalogMatches": "Nenhuma correspondência no catálogo ainda.",
  "search.noMetadataMatches":
    "Nenhuma correspondência de metadados nesta seção ainda.",
  "search.alreadyCataloged": "Já no catálogo",
  "search.cataloged": "Catalogado",
  "search.unavailable": "Indisponível",
  "search.configureAdd": "Configurar opções de adição",
  "search.request": "Solicitar",
  "search.requesting": "Solicitando…",
  "search.addConfigLibrary": "Biblioteca",
  "search.addConfigQualityProfile": "Perfil de qualidade",
  "search.addConfigRootFolder": "Pasta raiz",
  "search.addConfigSeasonFolder": "Pasta da temporada",
  "search.addConfigMinAvailabilityNoReleaseDate":
    "Ainda não há data de lançamento conhecida. As buscas automáticas aguardam até que haja uma.",
  "search.addConfigMonitorType": "Tipo de monitoramento",
  "search.addConfigNoQualityProfiles":
    "Nenhum perfil de qualidade configurado.",
  "search.seasonFolder.enabled": "Habilitado",
  "search.seasonFolder.disabled": "Desabilitado",
  "search.monitorType.monitored": "Monitorado",
  "search.monitorType.unmonitored": "Não monitorado",
  "search.monitorType.futureEpisodes": "Episódios futuros",
  "search.monitorType.missingAndFutureEpisodes": "Episódios ausentes + futuros",
  "search.monitorType.allEpisodes": "Todos os episódios",
  "search.monitorType.firstSeason": "Primeira temporada",
  "search.monitorType.pilot": "Episódio piloto",
  "search.monitorType.allSeasonPilots": "Primeiro episódio de cada temporada",
  "search.monitorType.none": "Nenhum",
  "search.monitorType.advanced": "Avançado",
  "monitorSelection.seasons": "Temporadas",
  "monitorSelection.seriesMovies": "Filmes da série",
  "monitorSelection.specials": "Especiais",
  "monitorSelection.season": "Temporada {{number}}",
  "monitorSelection.seasonNamed": "Temporada {{number}}: {{name}}",
  "monitorSelection.selectAll": "Selecionar tudo",
  "monitorSelection.clear": "Limpar",
  "monitorSelection.retry": "Tentar novamente",
  "monitorSelection.loading": "Carregando temporadas…",
  "monitorSelection.loadFailed":
    "Não foi possível carregar as temporadas deste título.",
  "monitorSelection.noSeasons":
    "Nenhuma temporada foi retornada para este título.",
  "monitorSelection.unavailable":
    "O monitoramento avançado precisa de uma correspondência no TVDB, que este resultado não tem.",
  "monitorSelection.emptyHint":
    "Escolha pelo menos uma temporada ou um filme da série.",
  "monitorSelection.summaryPrefix": "Solicitado: {{selection}}",
  "monitorSelection.summaryMovies": "Filmes: {{movies}}",
  "search.adding": "Adicionando…",
  "search.facetMovie": "Filme",
  "search.facetSeries": "Séries",
  "search.facetAnime": "Anime",
  "search.metadataSearch": "Pesquisa de metadados",

  "toast.catalogAdded": "Adicionado ao catálogo",
  "toast.catalogAddedAutoSearch": "Busca automática na fila.",
  "toast.releaseGrabbed": "Lançamento capturado",
  "toast.titleImported": "Título importado",
  "toast.viewInCatalog": "Ver no catálogo",
  "toast.viewInActivity": "Ver na atividade",

  "label.back": "Voltar",
  "label.close": "Fechar",
  "label.copy": "Copiar",
  "label.copied": "Copiado",
  "label.dismiss": "Dispensar",
  "pwa.offline":
    "Você está offline. Alguns recursos podem não estar disponíveis.",
  "pwa.installApp": "Instalar Scryer",
  "pwa.iosInstallHint":
    'Toque no botão de compartilhamento e selecione "Adicionar à tela inicial" para instalar.',
  "smgUpgrade.deprecatedTitle": "Atualização do Scryer recomendada",
  "smgUpgrade.deprecatedBody":
    "Esta versão do Scryer está chegando ao fim do suporte. Atualize em breve para continuar usando o Scryer.",
  "smgUpgrade.blockedTitle": "Atualização do Scryer obrigatória",
  "smgUpgrade.blockedBody":
    "Esta versão do Scryer não tem mais suporte. Atualize agora para continuar usando o Scryer.",
  "smgUpgrade.minimumVersion": "Versão mínima com suporte: {{version}}",
  "smgUpgrade.deadline": "Fim do suporte: {{date}}",
  "smgUpdate.title": "Atualização do Scryer disponível",
  "smgUpdate.body":
    "Você está executando a {{current}}. A mais recente é a {{latest}}.",
  "smgUpdate.releaseNotes": "Notas de versão",
  "title.addAndQueue": "Adicionar título e colocar na fila",
  "title.addToCatalog": "Adicionar ao catálogo",
  "title.name": "Nome do título",
  "title.namePlaceholder": "Pesquisar TVDB por título",
  "title.facet": "Tipo",
  "title.manageMovies": "Gerenciar filmes",
  "title.manageSeries": "Gerenciar séries",
  "title.manageAnime": "Gerenciar anime",
  "title.monitored": "Monitorado",
  "title.unmonitored": "Não monitorado",
  "title.ended": "Finalizado",
  "title.continuing": "Continuando",
  "title.upcoming": "Por vir",
  "title.backToFacet": "Voltar para {{facet}}",
  "title.notFound": "Título não encontrado.",
  "title.noPoster": "Sem pôster",
  "title.addedAt": "Adicionado em {{date}}",
  "title.monitorAction": "Monitorar",
  "title.unmonitorAction": "Parar de monitorar",
  "title.renameAction": "Renomear",
  "title.moveAction": "Mover",
  "title.filterPlaceholder": "Filtrar títulos gerenciados",
  "title.loading": "Nenhum dado carregado",
  "title.noManaged": "Nenhum título encontrado para esta seção.",
  "title.statusTemplate": "{{count}} título(s) carregado(s).",
  "title.contextPanelTitle": "Detalhes do título",
  "title.contextTitleList": "Lista de títulos",
  "title.contextListDisclosure": "Lista",
  "title.showTitleList": "Mostrar lista",
  "title.sortBy": "Ordenar por",
  "title.sortAscending": "Crescente",
  "title.sortDescending": "Decrescente",
  "title.sameFilmAsSeriesMovie":
    "Também acompanhado como filme da série de {{titles}}.",
  "title.sameFilmAsMovieTitle": "Também acompanhado como filme: {{titles}}.",
  "title.sameFilmBeforeAdd":
    "Já acompanhado como filme da série de {{titles}}.",
  "title.sameFilmMarker": "Também acompanhado como filme",
  "title.hideTitleList": "Ocultar lista",
  "title.contextForYouTitle": "Recomendado da sua biblioteca",
  "title.contextForYouTop": "Destaques",
  "title.contextPopular": "Populares",
  "title.contextForYouTopMoviesThisWeek": "Filmes em alta nesta semana",
  "title.contextForYouTopSeriesThisWeek": "Séries em alta nesta semana",
  "title.contextForYouTopAnimeThisWeek": "Animes em alta nesta semana",
  "title.contextForYouGenre": "Porque você gosta de {{genre}}",
  "title.contextForYouTag": "Porque você gosta de {{tag}}",
  "title.contextForYouAcclaimed": "Aclamados - fora da sua biblioteca",
  "title.contextForYouCompleteCollection": "Complete a coleção",
  "title.contextForYouReasonTop": "Forte correspondência com a biblioteca",
  "title.contextForYouReasonWeekly": "Sinal semanal da biblioteca",
  "title.contextForYouReasonGenre": "Combina com sua estante de {{genre}}",
  "title.contextForYouReasonTag": "Combina com sua estante de {{tag}}",
  "title.contextForYouReasonAcclaimed": "Bem avaliado e fora da sua biblioteca",
  "title.contextForYouReasonCollection": "Parte de uma coleção que você tem",
  "title.contextForYouEmptyTitle": "Ainda sem recomendações",
  "title.contextForYouEmptyBody":
    "Adicione ou escaneie títulos para criar esta visualização da biblioteca.",
  "title.topBilledCast": "Elenco principal",
  "title.dubCast": "Elenco de dublagem",
  "title.dubCastLanguage": "Idioma",
  "title.contextMoreLikeThis": "Títulos semelhantes",
  "title.contextBlockedReleases": "Lançamentos bloqueados",
  "title.clearBlockedRelease": "Remover {{releaseName}} da lista de bloqueio",
  "title.clearBlockedReleaseHint":
    "Remove este lançamento da lista de bloqueio para que ele possa ser capturado novamente",
  "title.markedBadFile": "Marcado como ruim",
  "title.badFileEntry": "Arquivo ruim ({{size}})",
  "title.unmarkBadFile": "Desmarcar o arquivo ruim {{releaseName}}",
  "title.unmarkBadFileAction": "Desmarcar como ruim",
  "title.unmarkBadFileHint":
    "Desmarca este arquivo para que o mesmo conteúdo possa ser importado novamente.",
  "title.contextAdded": "Adicionado",
  "title.columns": "Colunas",
  "title.toggleColumns": "Alternar colunas",
  "title.table.groupCore": "Principais",
  "title.table.groupRatings": "Avaliações",
  "title.table.groupMedia": "Mídia",
  "title.table.groupOperational": "Operacionais",
  "title.table.facet": "Tipo",
  "title.table.library": "Biblioteca",
  "title.table.monitored": "Monitorado",
  "title.table.qualityTier": "Qualidade",
  "title.table.profile": "Perfil",
  "title.table.episodes": "Episódios",
  "title.table.year": "Ano",
  "title.table.runtime": "Duração",
  "title.table.avgRuntime": "Duração média",
  "title.table.episodeProgressTooltip": "{{owned}} / {{total}} episódios",
  "title.table.episodeProgressExpectedTooltip":
    "{{onDisk}} / {{expected}} episódios (total: {{total}})",
  "title.table.status": "Estado",
  "title.table.root": "Raiz",
  "title.table.popularity": "Popularidade",
  "title.table.resolution": "Resolução",
  "title.table.hdr": "HDR",
  "title.table.audioCodec": "Codec de áudio",
  "title.table.size": "Tamanho",
  "title.viewModeToggle": "Modo de exibição",
  "title.viewModeCompact": "Compacta",
  "title.viewModePosterTable": "Lista",
  "title.viewModePoster": "Exibição em poster",
  "title.viewModeGraph": "Visualização em grafo",
  "libraryGraph.regionLabel": "Grafo da biblioteca",
  "libraryGraph.resetView": "Ajustar grafo",
  "libraryGraph.clustersLabel": "Grupos",
  "libraryGraph.clusterAroundTitle": "Em torno de {{title}}",
  "libraryGraph.unplaced": "Títulos sem grupo",
  "libraryGraph.collapsedCluster": "{{name}} ({{count}} títulos)",
  "libraryGraph.linkedBy": "Ligados por",
  "libraryGraph.empty":
    "Nenhum título desta visualização está no grafo da biblioteca ainda.",
  "libraryGraph.edgeKind.semantic": "Semelhante",
  "libraryGraph.edgeKind.sequel": "Sequência",
  "libraryGraph.edgeKind.prequel": "Prelúdio",
  "libraryGraph.edgeKind.coWatch": "Frequentemente assistidos juntos",
  "libraryGraph.edgeKind.relation": "Relacionado",
  "libraryGraph.edgeKind.affinity": "Interesse em comum: {{label}}",
  "libraryGraph.edgeKind.sharedTaste": "Interesse em comum",
  "libraryGraph.edgeKind.other": "Ligado",
  "libraryGraph.edgeKind.recommendation": "Recomendado",
  "libraryGraph.notBuilt": "O grafo da biblioteca ainda não foi gerado.",
  "discovery.refusal.neighborTargetKeyUnsupported":
    "Este título não pode ser explorado mais.",
  "discovery.refusal.neighborTargetKeyFacetMismatch":
    "Este título não corresponde ao tipo de mídia desta biblioteca, então não pode ser explorado aqui.",
  "libraryGraph.moreLikeThisEmpty": "Ainda não há nada parecido.",
  "libraryGraph.backToOverview": "Voltar à visão geral",
  "libraryGraph.findingMoreLikeThis": "Buscando títulos parecidos…",
  "libraryGraph.reason.recommendedBy": "Recomendado em {{sources}}",
  "libraryGraph.reason.similarOn": "Semelhante em {{sources}}",
  "libraryGraph.reason.shares": "Em comum: {{terms}}",
  "libraryGraph.recommendationGroupsLabel": "Grupos de recomendações",
  "libraryGraph.notInLibrary": "Fora da sua biblioteca",
  "libraryGraph.inLibrary": "Na sua biblioteca",
  "libraryGraph.focusedOutsideLibrary": "{{title}}, fora da sua biblioteca",
  "libraryGraph.trailLabel": "Explorado",
  "libraryGraph.canvasLabel":
    "Grafo da biblioteca. Use as setas para navegar entre os títulos de um grupo e Enter para abrir um.",
  "title.bulkSelectionCount": "{{count}} selecionados",
  "title.bulkSelectionPanelTitle": "Seleção em massa",
  "title.bulkEditTitle": "Editar títulos selecionados",
  "title.bulkEditDescription":
    "Aplicar alterações a {{count}} títulos selecionados.",
  "title.bulkDeleteTitle": "Excluir títulos selecionados",
  "title.bulkDeleteDescription":
    "Remover do catálogo {{count}} títulos selecionados.",
  "title.bulkRenameTitle": "Renomear títulos selecionados",
  "title.bulkRenameDescription":
    "Ver a prévia e aplicar as renomeações de {{count}} títulos selecionados.",
  "title.selectTitle": "Selecionar {{name}}",
  "title.selectAllTitles": "Selecionar todos os títulos visíveis",
  "title.seasonMonitored": "Temporada monitorada",
  "title.episodeMonitored": "Episódio monitorado",
  "title.seriesMovieMonitored": "Filme de série monitorado",
  "title.deleteFilesOnDisk": "Excluir arquivos do disco",
  "title.seasonsAndEpisodes": "Temporadas e episódios",
  "title.noTrackedSeasons":
    "Ainda não há temporadas monitoradas para esta série.",
  "title.fetchingData": "Buscando dados",
  "title.files": "Arquivos",
  "title.noFilesTracked": "Nenhum arquivo rastreado.",
  "title.noFilesTrackedHint":
    "Execute uma varredura da biblioteca para detectar arquivos no disco.",
  "title.configureRootFoldersHint":
    "Configure suas pastas raiz de dados nas configurações desta seção antes de escanear esta biblioteca.",
  "title.invalidRootFoldersTitle": "Uma ou mais pastas raiz são inválidas.",
  "title.invalidRootFoldersHint":
    "Corrija as pastas raiz de dados configuradas nas configurações do tipo de mídia antes de executar uma verificação da biblioteca.",
  "title.configureRootFoldersButton": "Configurar pastas raiz",
  "title.descriptionUnavailable": "Nenhuma descrição disponível.",
  "title.canon": "Canônico",
  "title.mixed": "Misto",
  "title.specials": "Especiais",
  "title.seasonNumber": "Temporada {{number}}",
  "title.episodeRange": "Episódios {{start}} - {{end}}",
  "title.episodeCountOne": "{{count}} episódio",
  "title.episodeCountOther": "{{count}} episódios",
  "title.contextReleaseSearchSummary":
    "{{releaseCount}} lançamentos · {{indexerCount}} indexadores consultados",
  "title.contextReleaseSearchProgress":
    "{{releaseCount}} lançamentos · {{done}}/{{total}} indexadores",
  "title.contextReleaseSearchSummaryDetailed":
    "{{releaseCount}} lançamentos · {{searched}}/{{total}} indexadores consultados",
  "title.contextReleaseSearchIndexerFailures":
    "{{count}} indexador(es) falharam: {{names}}",
  "title.contextReleaseSearchIndexerSkipped":
    "{{count}} indexador(es) ignorados: {{names}}",
  "title.contextReleaseSearchIndexerPartlySearched":
    "{{count}} indexador(es) consultados em parte, acima da cota de consultas: {{names}}",
  "title.contextReleaseSearchIndexerRetryAfter":
    "{{name}}: pode ser consultado novamente em {{seconds}} s",
  "title.contextReleaseSearchUnroutable.noUsenetClient":
    "{{count}} lançamento(s) Usenet ocultos, nenhum cliente de download Usenet ativado: {{names}}",
  "title.contextReleaseSearchUnroutable.noTorrentClient":
    "{{count}} lançamento(s) torrent ocultos, nenhum cliente de download de torrent ativado: {{names}}",
  "title.contextReleaseSearchUnroutable.noHttpClient":
    "{{count}} lançamento(s) de download direto ocultos, nenhum cliente de download HTTP ativado: {{names}}",
  "title.contextReleaseSearchUnroutable.usenetClientPluginUnavailable":
    "{{count}} lançamento(s) Usenet ocultos, o plugin de um cliente de download ativado não está carregado: {{names}}",
  "title.contextReleaseSearchUnroutable.torrentClientPluginUnavailable":
    "{{count}} lançamento(s) torrent ocultos, o plugin de um cliente de download ativado não está carregado: {{names}}",
  "title.contextReleaseSearchUnroutable.httpClientPluginUnavailable":
    "{{count}} lançamento(s) de download direto ocultos, o plugin de um cliente de download ativado não está carregado: {{names}}",
  "title.contextReleaseSearchUnroutable.unknown":
    "{{count}} lançamento(s) ocultos, nenhum cliente de download ativado os aceita: {{names}}",
  "title.noReleasesFound": "Nenhum lançamento encontrado para {{name}}.",
  "title.searchNeedsDownloadClientTitle":
    "A pesquisa requer um cliente de download",
  "title.searchNeedsDownloadClientDescription":
    "Configure pelo menos um cliente de download antes de usar a pesquisa ou a pesquisa interativa nesta página de título.",
  "title.searchNeedsDownloadClientAction": "Abrir clientes de download",
  "title.qualityProfile": "Perfil de qualidade",
  "title.rootFolder": "Pasta raiz",
  "title.catalogFilters.allRootFolders": "Todas as pastas raiz",
  "title.catalogFilters.selectedCount": "{{count}} selecionadas",
  "title.catalogFilters.minimumYear": "Ano mínimo de lançamento",
  "title.catalogFilters.maximumYear": "Ano máximo de lançamento",
  "title.catalogFilters.loadError":
    "Não foi possível atualizar as opções de filtro.",
  "title.catalogFilters.retry": "Tentar carregar as opções de filtro novamente",
  "title.defaultRootFolder": "Padrão ({{path}})",
  "title.inheritDefault": "Herdar padrão",
  "title.inheritQualityProfile": "Herdar ({{name}})",
  "title.monitoredSection": "{{facet}} monitorados",
  "title.searchReleasesAction": "Buscar lançamentos",
  "title.queueLatest": "Baixar mais recente",
  "search.addConfigRequiredAudio": "Idioma de áudio obrigatório",
  "search.addConfigPreferredAudio": "Idioma de áudio preferido",
  "search.addConfigAudioChoose": "Escolher idiomas",
  "search.addConfigAudioRequireNone": "Não exigir nenhum",
  "search.addConfigInheritLibrary": "Herdar da biblioteca",
  "title.preferredAudioLanguages": "Idiomas de áudio preferidos",
  "error.reason.SETTINGS_AUDIO_LANGUAGE_UNKNOWN":
    "O Scryer não reconhece esse idioma de áudio.",
  "error.reason.SETTINGS_AUTOMATIC_BACKUPS_REQUIRE_BACKUP_KEY":
    "Backups automáticos exigem uma chave de backup.",
  "error.reason.SETTINGS_AUTOMATIC_BACKUP_KEY_CANNOT_CLEARED_WHILE_AUTOMATIC_BACKUPS_DISABLED":
    "A chave de backups automáticos não pode ser apagada enquanto os backups automáticos estiverem ativados. Desative primeiro os backups automáticos.",
  "error.reason.SETTINGS_AUTOMATIC_BACKUP_KEY_CANNOT_REPLACED_CLEARED_SAME_REQUEST":
    "A chave de backup automático não pode ser substituída e apagada na mesma solicitação.",
  "error.reason.SETTINGS_AUTOMATIC_BACKUP_KEY_OUT_OF_RANGE":
    "A chave de backup automático deve ter pelo menos 8 caracteres que não sejam espaços.",
  "error.reason.SETTINGS_BACKUP_PATH_INVALID":
    "O caminho de backup deve ser um diretório.",
  "error.reason.SETTINGS_BACKUP_PATH_NOT_WRITABLE":
    "O caminho de backup não permite gravação.",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_GLOBAL_DEFAULT":
    "Não é possível remover este perfil de qualidade porque ele é o padrão global.",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_LIBRARY_ALLOWS_REQUESTS":
    "Não é possível remover este perfil de qualidade porque uma biblioteca o permite para solicitações.",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_LIBRARY_REFERENCES":
    "Não é possível remover este perfil de qualidade porque uma biblioteca o usa.",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_NOT_CONFIGURED":
    "Não é possível remover este perfil de qualidade porque ele é o perfil configurado para um tipo de mídia.",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_PENDING_MEDIA_REQUEST_S_REFERENCE":
    "Não é possível remover este perfil de qualidade porque há solicitações de mídia pendentes que o usam.",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_TITLE_S_REFERENCE":
    "Não é possível remover este perfil de qualidade porque há títulos que o usam.",
  "error.reason.SETTINGS_CANNOT_SAVE_RESET_TRUSTED_PROXIES_TOGETHER":
    "Não é possível salvar e redefinir os proxies confiáveis ao mesmo tempo.",
  "error.reason.SETTINGS_CATALOG_VIEW_COLUMNS_INVALID":
    "As colunas da visualização do catálogo devem corresponder à classe de dispositivo e ao tipo de mídia salvos.",
  "error.reason.SETTINGS_CERTIFICATE_BUNDLE_EMPTY":
    "O pacote de certificados confiáveis não continha um certificado X.509 legível.",
  "error.reason.SETTINGS_CHANGE_DEFAULT_ADMIN_PASSWORD_BEFORE_ENABLING_FORM_LOGIN":
    "Altere a senha do administrador padrão antes de ativar o login por formulário.",
  "error.reason.SETTINGS_CONFIGURE_ENABLED_FULL_ADMINISTRATOR_LOGIN_BEFORE_ENABLING_FORM_LOGIN":
    "Configure o login de um administrador completo ativado antes de ativar o login por formulário.",
  "error.reason.SETTINGS_CONVERGENCE_PER_CYCLE_SCOPE_CEILING_OUT_OF_RANGE":
    "O teto de escopo por ciclo da convergência deve ser de pelo menos 1.",
  "error.reason.SETTINGS_DEFAULT_LIBRARY_NOT_FOUND":
    "Este tipo de mídia não tem biblioteca padrão.",
  "error.reason.SETTINGS_DEFAULT_MOVIE_AVAILABILITY_INVALID":
    "A disponibilidade padrão de filmes deve ser announced, in_cinemas ou released.",
  "error.reason.SETTINGS_DELAY_PROFILE_ID_REQUIRED":
    "O ID do perfil de atraso é obrigatório.",
  "error.reason.SETTINGS_DELAY_PROFILE_NAMES_UNKNOWN_LIBRARY":
    "Um perfil de atraso indica uma biblioteca desconhecida.",
  "error.reason.SETTINGS_DELAY_PROFILE_NOT_FOUND":
    "O perfil de atraso não foi encontrado.",
  "error.reason.SETTINGS_DOWNLOAD_CLIENT_ROUTING_ENTRY_REQUIRES_CLIENT_ID":
    "Cada entrada de roteamento de clientes de download deve indicar um cliente de download.",
  "error.reason.SETTINGS_EACH_TRUSTED_CERTIFICATE_ENTRY_INVALID":
    "Cada entrada de certificado confiável deve conter exatamente um certificado X.509.",
  "error.reason.SETTINGS_FAILED_CREATE_BACKUP_DIRECTORY":
    "Falha ao criar o diretório de backup.",
  "error.reason.SETTINGS_FAILED_PARSE_TRAILING_PEM_CONTENT_TRUSTED_CERTIFICATE":
    "Falha ao interpretar o conteúdo PEM final do certificado confiável.",
  "error.reason.SETTINGS_FAILED_PARSE_TRUSTED_CERTIFICATE_PEM_BLOCK":
    "Falha ao interpretar o bloco PEM do certificado confiável.",
  "error.reason.SETTINGS_FAILED_REMOVE_BACKUP_PATH_PROBE":
    "Falha ao remover o arquivo de teste do caminho de backup.",
  "error.reason.SETTINGS_FORM_LOGIN_REQUIRED_DEFAULT_ADMIN_DISABLED":
    "O login por formulário não pode ser desativado enquanto SCRYER_DISABLE_DEFAULT_ADMIN for true, porque executar sem login usa a conta de administrador padrão; remova essa configuração e reinicie primeiro.",
  "error.reason.SETTINGS_HISTORY_RETENTION_DAYS_OUT_OF_RANGE":
    "Os dias de retenção do histórico devem ser pelo menos 1.",
  "error.reason.SETTINGS_IMAGE_CACHE_MAXIMUM_SIZE_OUT_OF_RANGE":
    "O tamanho máximo do cache de imagens deve ser de pelo menos 1 MiB.",
  "error.reason.SETTINGS_INDEXER_ROUTING_ENTRY_REQUIRES_INDEXER_ID":
    "Cada entrada de roteamento de indexadores deve indicar um indexador.",
  "error.reason.SETTINGS_LANGUAGE_OUT_OF_RANGE":
    "O idioma deve ser um código de idioma de no máximo 16 letras, dígitos ou hifens.",
  "error.reason.SETTINGS_LIBRARY_ACCESS_DENIED":
    "Você não tem acesso a esta biblioteca.",
  "error.reason.SETTINGS_LIBRARY_NOT_FOUND": "A biblioteca não foi encontrada.",
  "error.reason.SETTINGS_LIMIT_REQUIRED_OUT_OF_RANGE":
    "O limite é obrigatório e deve ser maior que zero.",
  "error.reason.SETTINGS_MEDIA_SETTING_CHANGE_REQUIRED":
    "É necessária pelo menos uma alteração de configuração de mídia.",
  "error.reason.SETTINGS_METADATA_LANGUAGE_INVALID":
    "O idioma dos metadados deve ser um destes: eng, spa, fra, deu, ita, por, kor, zho, jpn, nld, ces ou rus.",
  "error.reason.SETTINGS_MONITOR_SPECIALS_ONLY_VALID_ANIME_LIBRARIES":
    "“Monitorar especiais e OVAs” só está disponível para bibliotecas de anime.",
  "error.reason.SETTINGS_MOVIES_TABLE_SETTINGS_CANNOT_INCLUDE_EPISODES_COLUMN":
    "As configurações da tabela de filmes não podem incluir a coluna de episódios.",
  "error.reason.SETTINGS_MOVIE_AVAILABILITY_SETTINGS_REQUIRE_MOVIE_LIBRARY":
    "As configurações de disponibilidade de filmes exigem uma biblioteca de filmes.",
  "error.reason.SETTINGS_MOVIE_AVAILABILITY_SETTINGS_REQUIRE_SCOPE_MOVIE":
    "As configurações de disponibilidade de filmes exigem o escopo movie.",
  "error.reason.SETTINGS_MOVIE_RELEASE_MARKET_INVALID":
    "O mercado de lançamento de filmes deve ser um código de país ISO-3166 de duas letras.",
  "error.reason.SETTINGS_MUST_ABSOLUTE_PATH_COMMAND_NAME_WITHOUT_PATH_SEPARATORS":
    "O interpretador deve ser um caminho absoluto ou um nome de comando sem separadores de caminho.",
  "error.reason.SETTINGS_MUST_RRGGBB_HEX_COLOR":
    "A cor deve ser uma cor hexadecimal #RRGGBB.",
  "error.reason.SETTINGS_PASSWORD_MINIMUM_LENGTH_OUT_OF_RANGE":
    "O tamanho mínimo da senha deve ser de pelo menos 8.",
  "error.reason.SETTINGS_PERMISSIONS_CHOWN_GROUP_SETTING_VALUE_INVALID":
    "O grupo de permissões é inválido: o ID numérico do grupo está fora do intervalo.",
  "error.reason.SETTINGS_PERSONA_REQUIRED_WHEN_INHERIT_GLOBAL_FALSE":
    "Escolha uma persona quando esta configuração não herdar do global.",
  "error.reason.SETTINGS_PLEXMATCH_WRITE_IMPORT_ONLY_VALID_SERIES_ANIME":
    "“Gravar .plexmatch ao importar” só está disponível para séries e animes.",
  "error.reason.SETTINGS_PLEXMATCH_WRITE_IMPORT_ONLY_VALID_SERIES_ANIME_LIBRARIES":
    "“Gravar .plexmatch ao importar” só está disponível para bibliotecas de séries e animes.",
  "error.reason.SETTINGS_PROFILE_ID_REQUIRED":
    "É necessário um perfil de qualidade.",
  "error.reason.SETTINGS_PROFILE_ID_REQUIRED_WHEN_INHERIT_GLOBAL_FALSE":
    "Escolha um perfil de qualidade quando esta configuração não herdar do global.",
  "error.reason.SETTINGS_QUALITY_PROFILE_IDS_DIFFER_ONLY_ASCII_CASE":
    "Dois IDs de perfil de qualidade diferem apenas em maiúsculas e minúsculas.",
  "error.reason.SETTINGS_QUALITY_PROFILE_ID_AMBIGUOUS_PROFILE_IDS_DIFFER_ONLY_ASCII_CASE":
    "Este ID de perfil de qualidade é ambíguo porque há IDs de perfil que diferem apenas em maiúsculas e minúsculas.",
  "error.reason.SETTINGS_QUALITY_PROFILE_ID_REQUIRED":
    "O ID do perfil de qualidade é obrigatório.",
  "error.reason.SETTINGS_QUALITY_PROFILE_NOT_FOUND":
    "O perfil de qualidade não foi encontrado.",
  "error.reason.SETTINGS_QUALITY_PROFILE_UNKNOWN":
    "O perfil de qualidade é desconhecido.",
  "error.reason.SETTINGS_RECYCLE_BIN_PATH_UNSAFE":
    "O caminho da lixeira é inseguro ou se sobrepõe à mídia gerenciada.",
  "error.reason.SETTINGS_RECYCLE_BIN_RETENTION_OUT_OF_RANGE":
    "A retenção da lixeira deve ser entre 1 e 3650 dias.",
  "error.reason.SETTINGS_REQUEST_QUALITY_PROFILE_UNKNOWN":
    "Um perfil de qualidade de solicitação é desconhecido.",
  "error.reason.SETTINGS_RE_CONVERGE_BACKSTOP_CANNOT_NEGATIVE":
    "O intervalo de reconvergência de segurança não pode ser negativo.",
  "error.reason.SETTINGS_ROOT_FOLDER_PATH_REQUIRED":
    "O caminho da pasta raiz é obrigatório.",
  "error.reason.SETTINGS_ROOT_REQUIRED":
    "É necessária pelo menos uma pasta raiz.",
  "error.reason.SETTINGS_SEASON_FOLDERS_ONLY_VALID_SERIES_ANIME_LIBRARIES":
    "Pastas de temporada só valem para bibliotecas de séries e animes.",
  "error.reason.SETTINGS_SEASON_FOLDER_TEMPLATES_ONLY_SUPPORTED_SERIES_ANIME":
    "Modelos de pasta de temporada só são compatíveis com séries e animes.",
  "error.reason.SETTINGS_SESSION_DURATION_OUT_OF_RANGE":
    "A duração da sessão deve ser entre 1 e 365 dias.",
  "error.reason.SETTINGS_SETTING_VALUE_INVALID":
    "O valor desta configuração é inválido. Uma máscara de permissões aceita um número octal de 3 ou 4 dígitos.",
  "error.reason.SETTINGS_SOURCE_REQUIRED": "A origem é obrigatória.",
  "error.reason.SETTINGS_SUBTITLE_MINIMUM_SCORE_PERCENTAGES_OUT_OF_RANGE":
    "As porcentagens de pontuação mínima de legendas devem estar entre 0 e 100.",
  "error.reason.SETTINGS_SUBTITLE_SEARCH_INTERVAL_OUT_OF_RANGE":
    "O intervalo de busca de legendas deve ser de pelo menos 1 hora.",
  "error.reason.SETTINGS_SUBTITLE_SYNC_MAX_OFFSET_CANNOT_NEGATIVE":
    "O deslocamento máximo da sincronização de legendas não pode ser negativo.",
  "error.reason.SETTINGS_SUBTITLE_SYNC_THRESHOLD_PERCENTAGES_OUT_OF_RANGE":
    "As porcentagens de limite da sincronização de legendas devem estar entre 0 e 100.",
  "error.reason.SETTINGS_TABLE_COLUMN_ORDER_OUT_OF_RANGE":
    "A ordem das colunas da tabela deve ser maior ou igual a 0.",
  "error.reason.SETTINGS_TABLE_COLUMN_UNSUPPORTED":
    "Uma coluna da tabela não é compatível.",
  "error.reason.SETTINGS_TITLE_IMAGE_CACHE_REFRESH_ALREADY_RUNNING":
    "A atualização do cache de imagens de títulos já está em andamento.",
  "error.reason.SETTINGS_TRUSTED_CERTIFICATE_BUNDLE_INVALID":
    "O pacote de certificados confiáveis deve conter certificados X.509 codificados em PEM.",
  "error.reason.SETTINGS_TRUSTED_CERTIFICATE_BUNDLE_MAY_ONLY_CONTAIN_X_509_CERTIFICATE_PEM_BLOCKS":
    "O pacote de certificados confiáveis só pode conter blocos PEM de certificados X.509.",
  "error.reason.SETTINGS_UI_ALL_FACETS_HIDDEN":
    "Pelo menos um tipo de mídia deve continuar visível.",
  "error.reason.SETTINGS_ALL_FACETS_DISABLED":
    "Pelo menos um tipo de mídia deve continuar ativado.",
  "error.reason.SETTINGS_FACET_DISABLED":
    "Este tipo de mídia está desativado nesta instância.",
  "error.reason.SETTINGS_UI_TABLE_COLUMN_SETTING_COLUMN_DUPLICATED":
    "As configurações de colunas de uma tabela listam a mesma coluna mais de uma vez.",
  "error.reason.SETTINGS_VIEW_QUALITY_PROFILES_PERMISSION_DENIED":
    "Você não tem permissão para ver perfis de qualidade.",
  "error.reason.SETTINGS_VIEW_RECYCLE_BIN_SETTINGS_PERMISSION_DENIED":
    "Você não tem permissão para ver as configurações da lixeira.",
  "error.reason.SETTINGS_VIEW_VERIFICATION_SETTINGS_PERMISSION_DENIED":
    "Você não tem permissão para ver as configurações de verificação.",
  "error.reason.SUBTITLES_ARCHIVE_PLUGIN_DOES_NOT_SUPPORT_SUBTITLE_ARCHIVE_FORMAT":
    "O plugin de arquivos compactados não é compatível com este formato de arquivo compactado de legendas.",
  "error.reason.SUBTITLES_ARCHIVE_PLUGIN_OUTPUT_ESCAPED_OUTPUT_ROOT":
    "A saída do plugin de arquivos compactados saiu da raiz de saída.",
  "error.reason.SUBTITLES_ARCHIVE_SUBTITLE_NOT_FOUND":
    "O arquivo compactado de legendas não continha um arquivo de legenda compatível.",
  "error.reason.SUBTITLES_FILE_TOO_SMALL_SUBTITLE_FILE_HASH":
    "O arquivo é pequeno demais para o hash de arquivo de legendas.",
  "error.reason.SUBTITLES_MEDIA_FILE_NOT_FOUND":
    "O arquivo de mídia não foi encontrado.",
  "error.reason.SUBTITLES_NO_ENABLED_SUBTITLE_PROVIDERS_NOT_CONFIGURED":
    "Nenhum provedor de legendas ativado está configurado.",
  "error.reason.SUBTITLES_SIDECAR_SYMLINK_FORBIDDEN":
    "O arquivo de legenda auxiliar não pode ser um link simbólico.",
  "error.reason.SUBTITLES_SUBTITLE_ARCHIVE_CONTAINS_TOO_MANY_FILES":
    "O arquivo compactado de legendas contém arquivos demais.",
  "error.reason.SUBTITLES_SUBTITLE_ARCHIVE_MULTIPLE_EQUALLY_RANKED_SUBTITLE_FILES":
    "O arquivo compactado de legendas tem vários arquivos de legenda com a mesma classificação.",
  "error.reason.SUBTITLES_SUBTITLE_ARTIFACTS_CONTAIN_TOO_MANY_FILES":
    "Os artefatos de legenda contêm arquivos demais.",
  "error.reason.SUBTITLES_SUBTITLE_ARTIFACT_EXCEEDS_NESTING_INPUT_LIMITS":
    "O artefato de legenda excede os limites de aninhamento ou de entrada.",
  "error.reason.SUBTITLES_SUBTITLE_ARTIFACT_EXPANDS_BEYOND_BYTE_LIMIT":
    "O artefato de legenda se expande além do limite de 128 MiB.",
  "error.reason.SUBTITLES_SUBTITLE_ARTIFACT_FORMAT_UNSUPPORTED":
    "Formato de artefato de legenda não compatível.",
  "error.reason.SUBTITLES_SUBTITLE_FORMAT_UNSUPPORTED":
    "Formato de legenda não compatível.",
  "error.reason.SUBTITLES_SUBTITLE_LANGUAGE_CODE_INVALID":
    "Código de idioma da legenda inválido.",
  "error.reason.SUBTITLES_SUBTITLE_PLUGIN_PROVIDER_TYPE_NOT_FOUND":
    "Nenhum plugin de legendas instalado oferece suporte a este tipo de provedor.",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_CONFIG_FIELD_REQUIRED":
    "Informe pelo menos um campo da configuração do provedor de legendas.",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_CONFIG_JSON_INVALID":
    "As configurações do provedor de legendas devem ser um objeto JSON válido.",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_CONFIG_NAME_REQUIRED":
    "O nome da configuração do provedor de legendas não pode ficar vazio.",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_CONFIG_NOT_FOUND":
    "A configuração do provedor de legendas não foi encontrada.",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_NOT_NOT_FOUND":
    "Este provedor de legendas não está configurado.",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_TYPE_REQUIRED":
    "O tipo do provedor de legendas não pode ficar vazio.",
  "error.reason.SUBTITLES_SUBTITLE_SIDECAR_CHANGED_DURING_CONTENT_PROBE":
    "O arquivo de legenda auxiliar mudou durante a sondagem do conteúdo.",
  "error.reason.SUBTITLES_SUBTITLE_SIDECAR_EXCEEDS_CONTENT_PROBE_SIZE_LIMIT":
    "O arquivo de legenda auxiliar excede o limite de tamanho da sondagem de conteúdo.",
  "error.reason.SUBTITLES_SUBTITLE_SIDECAR_INVALID":
    "O arquivo de legenda auxiliar deve ser um arquivo comum.",
  "error.reason.SUBTITLES_TITLE_NOT_FOUND": "O título não foi encontrado.",
  "error.reason.TITLE_NOT_FOUND": "Não foi possível encontrar o título.",
  "error.reason.WORKFLOW_ACQUISITION_RECEIPT_REQUIRED":
    "A busca do ciclo de vida exige um recibo aceito para a execução da tarefa de aquisição.",
  "error.reason.WORKFLOW_CLEANUP_IDENTITY_REQUIRED":
    "A limpeza manual exige título e tipo de mídia.",
  "error.reason.WORKFLOW_DOWNLOAD_AWAITING_RETRY_RECONCILIATION":
    "O download aguarda a reconciliação da nova tentativa.",
  "error.reason.WORKFLOW_DOWNLOAD_BINDING_CHANGED_DURING_RETRY":
    "O vínculo do download mudou durante a nova tentativa; é necessária uma reconciliação.",
  "error.reason.WORKFLOW_DOWNLOAD_IDENTITY_UNRESOLVED":
    "Este download ainda não tem uma identidade estável; as origens dele continuam retidas.",
  "error.reason.WORKFLOW_DOWNLOAD_RETRY_OWNERSHIP_LOST":
    "A nova tentativa de download não controla mais esta tarefa.",
  "error.reason.WORKFLOW_DOWNLOAD_SUBMISSION_NOT_FOUND":
    "Não foi possível encontrar o envio do download.",
  "error.reason.WORKFLOW_IMPORT_NOT_FOUND":
    "Não foi possível encontrar a importação.",
  "error.reason.WORKFLOW_IMPORT_RELEASE_STALE":
    "A importação mudou enquanto sua liberação era solicitada; atualize a fila.",
  "error.reason.WORKFLOW_IMPORT_RETRY_DOWNLOAD_NOT_FOUND":
    "Não foi possível encontrar o download da nova tentativa de importação.",
  "error.reason.WORKFLOW_IMPORT_RUNNING":
    "Este download ainda está sendo importado; libere as origens dele quando isso terminar.",
  "error.reason.WORKFLOW_IMPORT_SOURCES_HELD":
    "Outra importação deste download está retendo as origens dele; atualize a fila.",
  "error.reason.WORKFLOW_OPERATION_NOT_FOUND":
    "Não foi possível encontrar a operação.",
  "error.reason.WORKFLOW_PASSWORD_RETRY_AWAITING_RECONCILIATION":
    "A nova tentativa com senha aguarda reconciliação; o vínculo foi preservado.",
  "error.reason.WORKFLOW_RETRY_DOWNLOAD_MISMATCH":
    "A resposta da nova tentativa pertence a outro download; é necessária uma reconciliação.",
  "error.reason.WORKFLOW_RETRY_PROGRESS_CONFLICT":
    "A resposta da nova tentativa conflita com o progresso observado; é necessária uma reconciliação.",
  "error.reason.WORKFLOW_SOURCE_CLEANUP_ALREADY_CLAIMED":
    "A limpeza das origens já controla este download.",
  "error.ruleUnknownInputPath":
    "Caminho de entrada da regra desconhecido: {{path}}. Escolha um campo documentado.",
  "error.ruleDynamicInputPath":
    "Este caminho de entrada da regra não pode ser resolvido estaticamente: {{path}}. Indique o campo diretamente.",
  "error.rulePackageRequired":
    "A regra deve declarar o pacote atribuído a ela.",
  "error.ruleInputImportUnsupported":
    "Referencie a entrada da regra diretamente em vez de importá-la com outro nome.",
  "error.ruleActionValueNotLiteral":
    "Atribua a este head um literal simples: uma string entre aspas, um número inteiro para set_lease_days ou uma lista de strings entre aspas para heads de tag e de idioma de áudio.",
  "error.ruleActionValueInvalid":
    "O valor deste head não é válido: um nome não pode ficar vazio, tags precisam ser rótulos de tag válidos, uma concessão vai de 0 a 3650 dias, e valores de monitoramento e de idioma precisam ser opções oferecidas pelo Scryer.",
  "error.ruleActionUnknownQualityProfile":
    "Nenhum perfil de qualidade tem este nome, então a regra não pode aplicá-lo.",
  "error.ruleActionUndefinedTag":
    "Esta tag não está definida em Configurações › Tags, então ela é descartada quando a regra é aplicada.",
  "settings.regoSnippet.shapeRequest":
    "Define a concessão que uma aprovação grava quando um dado for verdadeiro.",
  "settings.regoSnippet.tagRequest":
    "Adiciona uma tag ao título solicitado quando um dado for verdadeiro.",
  "error.ruleHostHelperRedefined":
    "days_since é fornecido pelo Scryer e não pode ser redefinido. Dê outro nome ao seu helper.",
  "error.ruleUnreferencedRule":
    "Esta regra não é uma ação e nada mais no código-fonte a usa. Confira a grafia se ela deveria ser uma ação.",
  "error.ruleMatchRequired":
    "Defina uma regra booleana match para este critério do ciclo de vida.",
  "error.ruleVoteRequired":
    "Defina um vote (approve, deny ou manual), um valor que molde a aprovação ou add_tags para esta regra de solicitação.",
  "error.reason.INTERFACE_ACTION_DEFINITION_CONFLICT":
    "Escolha uma ação ou uma sequência de ações, não as duas.",
  "error.reason.INTERFACE_ACTION_DEFINITION_REQUIRED":
    "Escolha uma ação ou uma sequência de ações.",
  "error.reason.INTERFACE_ACTION_SEQUENCE_INPUT_REQUIRED":
    "Use uma entrada de sequência de ações para criar uma sequência.",
  "error.reason.INTERFACE_ACTION_SCHEMA_VERSION_INVALID":
    "A versão do esquema da sequência de ações não pode ser negativa.",
  "error.reason.INTERFACE_ACTION_UNMONITOR_PARAMETERS_INVALID":
    "Uma etapa de deixar de monitorar só aceita a opção de descendentes.",
  "error.reason.INTERFACE_ACTION_UNMONITOR_DESCENDANTS_REQUIRED":
    "Escolha se a etapa de deixar de monitorar inclui os descendentes.",
  "error.reason.INTERFACE_ACTION_QUALITY_PARAMETERS_INVALID":
    "Uma etapa de perfil de qualidade só aceita um perfil de destino.",
  "error.reason.INTERFACE_ACTION_QUALITY_PROFILE_REQUIRED":
    "Escolha um perfil de qualidade de destino para a etapa.",
  "error.reason.INTERFACE_ACTION_SEARCH_PARAMETERS_INVALID":
    "Uma etapa de busca só aceita uma condição de busca.",
  "error.reason.INTERFACE_ACTION_SEARCH_CONDITION_REQUIRED":
    "Escolha uma condição de busca para a etapa.",
  "error.reason.INTERFACE_ACTION_TAG_PARAMETERS_INVALID":
    "Uma etapa de tags só aceita tags.",
  "error.reason.INTERFACE_ACTION_TAGS_REQUIRED": "Escolha as tags da etapa.",
  "error.reason.INTERFACE_ACTION_PARAMETERS_UNEXPECTED":
    "Esta etapa de ação não aceita parâmetros.",
  "error.reason.INTERFACE_REQUEST_SAMPLE_LEASE_CONFLICT":
    "Escolha uma duração de concessão para a prévia ou uma concessão ilimitada, não as duas.",
  "error.reason.INTERFACE_MINIMUM_AVAILABILITY_INVALID":
    "Escolha a disponibilidade anunciado, nos cinemas ou lançado.",
  "error.reason.INTERFACE_MINIMUM_AVAILABILITY_FACET_UNSUPPORTED":
    "A disponibilidade mínima só pode ser definida em um filme.",
  "error.reason.INTERFACE_SEASON_FOLDERS_FACET_UNSUPPORTED":
    "Pastas de temporada só podem ser definidas para séries ou animes.",
  "error.reason.INTERFACE_RELEASE_NUMBERING_FACET_UNSUPPORTED":
    "A numeração dos lançamentos só pode ser definida para séries ou animes.",
  "error.reason.INTERFACE_LIBRARY_NUMBERING_FACET_UNSUPPORTED":
    "A numeração da biblioteca só pode ser definida para séries ou animes.",
  "error.reason.INTERFACE_MONITOR_SELECTION_FACET_UNSUPPORTED":
    "O monitoramento avançado só pode ser definido para séries ou animes.",
  "error.reason.INTERFACE_MONITOR_SELECTION_REQUIRED":
    "Escolha pelo menos uma temporada ou um filme da série para o monitoramento avançado.",
  "error.reason.INTERFACE_MONITOR_SELECTION_MODE_INVALID":
    "Use o monitoramento avançado para escolher temporadas ou filmes da série.",
  "error.reason.INTERFACE_METADATA_LANGUAGE_UNSUPPORTED":
    "Escolha um idioma de metadados compatível.",
  "error.reason.INTERFACE_SEARCH_OPTIONS_LIMIT_EXCEEDED":
    "Escolha no máximo 32 opções de busca.",
  "error.reason.INTERFACE_SEARCH_ALIAS_INVALID":
    "Os nomes alternativos de busca devem ter entre 1 e 200 caracteres, sem caracteres de controle.",
  "error.reason.INTERFACE_ROOT_FOLDER_NOT_FOUND":
    "Escolha uma raiz de biblioteca configurada.",
  "error.reason.INTERFACE_ROOT_FOLDER_LIBRARY_MISMATCH":
    "Escolha uma raiz da biblioteca do título.",
  "error.reason.INTERFACE_TITLE_LIBRARY_UNAVAILABLE":
    "A biblioteca do título não está disponível.",
  "error.reason.INTERFACE_SEARCH_LANGUAGE_UNSUPPORTED":
    "Escolha um idioma de busca compatível.",
  "error.reason.INTERFACE_CONFIG_JSON_INVALID":
    "A configuração deve ser um JSON válido.",
  "error.reason.INTERFACE_NOTIFICATION_JSON_INVALID":
    "A configuração de notificação deve ser um JSON válido.",
  "error.reason.INTERFACE_LOGIN_FORM_REQUIRED":
    "Ative o login por formulário antes de ativar o login pelo servidor de mídia.",
  "error.reason.INTERFACE_OAUTH_SESSION_REQUIRED":
    "Use uma sessão OAuth para esta operação.",
  "error.reason.INTERFACE_BROWSE_DIRECTORY_MISSING": "O diretório não existe.",
  "error.reason.INTERFACE_BROWSE_DIRECTORY_UNREADABLE":
    "O diretório não pode ser lido.",
  "error.reason.INTERFACE_BROWSE_DIRECTORY_UNAVAILABLE":
    "O diretório não pode ser aberto.",
  "error.reason.INTERFACE_RULE_ACTION_INVALID":
    "A definição da ação do ciclo de vida é inválida.",
  "error.reason.INTERFACE_REQUEST_RULE_SAMPLE_INVALID":
    "O exemplo da regra de solicitação é inválido.",
  "error.reason.INTERFACE_ACQUISITION_SCOPE_INVALID":
    "A busca automática exige um título e, opcionalmente, uma temporada, sem filtros de Procurados.",
  "error.reason.INTERFACE_BROWSE_PATH_NOT_ABSOLUTE":
    "Escolha um caminho de diretório absoluto.",
  "error.reason.INTERFACE_BROWSE_PATH_NOT_DIRECTORY": "Escolha um diretório.",
  "lists.refusal.routeAudioLanguageUnknown":
    "O Scryer não reconhece o idioma de áudio de uma rota.",
  "lists.refusal.syncCapInvalid":
    "O máximo de títulos por sincronização deve ser pelo menos 1.",
  "lists.refusal.disabled":
    "Esta lista está desativada. Ative-a para sincronizá-la.",
  "lists.refusal.exclusionIdsRequired":
    "Uma exclusão precisa de pelo menos um ID.",
  "lists.refusal.exclusionTitleRequired": "Uma exclusão precisa de um título.",
  "lists.refusal.accountRequired": "Escolha uma conta conectada.",
  "lists.refusal.accountReconnectRequired":
    "Reconecte esta conta para continuar usando-a.",
  "lists.refusal.accountProviderMismatch":
    "Essa conta pertence a outro provedor.",
  "lists.refusal.accountIdentityMissing":
    "O provedor não informou de quem é esta conta. Conecte novamente.",
  "lists.refusal.accountIdentityUnverified":
    "Não foi possível verificar a conta. Reconecte-a.",
  "lists.refusal.accountLinkingUnsupported":
    "Este provedor não oferece suporte à conexão de contas.",
  "lists.refusal.accountLinkOriginInvalid":
    "A vinculação de conta não pode começar a partir deste endereço.",
  "lists.refusal.accountLinksTooMany":
    "Há conexões de conta demais aguardando conclusão. Conclua uma ou espere que ela expire e conecte novamente.",
  "lists.refusal.accountLinkResultInvalid":
    "A resposta do provedor não pôde ser usada. Inicie a conexão novamente.",
  "lists.refusal.accountLinkIssuerInvalid":
    "A resposta não veio do provedor. Inicie a conexão novamente.",
  "lists.refusal.accountKeyUnsupported":
    "As contas deste provedor não são conectadas com uma chave.",
  "lists.refusal.accountKeyRequired":
    "Este provedor se conecta com uma chave sua, e o plugin do provedor instalado não a solicita. Um administrador precisa atualizar o plugin.",
  "lists.refusal.accountKeyInvalid":
    "Isso não parece uma chave. Cole-a em uma única linha, sem espaços.",
  "lists.refusal.accountKeyRejected":
    "O provedor não aceitou essa chave. Verifique se você a copiou por inteiro e tente novamente.",
  "lists.refusal.accountAuthUnavailable":
    "As conexões de conta não estão disponíveis neste servidor.",
  "lists.refusal.accountAuthAccessDenied":
    "O provedor não concedeu acesso. Conecte novamente e aprove a solicitação.",
  "lists.refusal.accountAuthAuthorizationFailed":
    "O provedor não aceitou a aprovação. Inicie a conexão novamente.",
  "lists.refusal.accountAuthBusy":
    "O Scryer está lidando com conexões de conta demais no momento. Tente novamente em instantes.",
  "lists.refusal.accountAuthInstanceUnrecognized":
    "O serviço de login do Scryer não conseguiu confirmar este servidor. Tente novamente em alguns minutos. Se isso continuar acontecendo, um administrador deve verificar se o relógio do servidor está correto e se ele consegue acessar a internet.",
  "lists.refusal.accountAuthInvalidProviderApp":
    "O app próprio deste servidor para o provedor tem um endereço de callback que não corresponde ao endereço em que o Scryer é aberto. Um administrador precisa corrigi-lo nas configurações do provedor.",
  "lists.refusal.accountAuthInvalidProviderResponse":
    "A resposta do provedor não pôde ser usada. Inicie a conexão novamente.",
  "lists.refusal.accountAuthInvalidRequest":
    "A solicitação de conexão não pôde ser usada. Inicie a conexão novamente.",
  "lists.refusal.accountAuthProviderNotConfigured":
    "Este provedor ainda não está configurado para conexões de conta. Um administrador precisa concluir a configuração do provedor.",
  "lists.refusal.accountAuthProviderRejected":
    "O provedor recusou a conexão. Inicie a conexão novamente.",
  "lists.refusal.accountAuthProviderUnavailable":
    "O provedor não está respondendo no momento. Tente novamente mais tarde.",
  "lists.refusal.accountAuthRateLimited":
    "O provedor pediu ao Scryer que desacelerasse. Aguarde um minuto e tente novamente.",
  "lists.refusal.accountAuthReconnectRequired":
    "O provedor não aceita mais este login. Inicie a conexão novamente.",
  "lists.refusal.accountAuthRelayUnavailable":
    "O serviço de login do Scryer não está respondendo no momento. Tente novamente mais tarde.",
  "lists.refusal.accountAuthTransportUnavailable":
    "Este servidor não conseguiu acessar o provedor. Verifique a conexão com a internet e tente novamente.",
  "lists.refusal.accountAuthUnsupported":
    "As contas deste provedor não podem ser conectadas desta forma.",
  "lists.refusal.accountAuthUnsupportedProviderApp":
    "Este provedor não aceita um app próprio. Um administrador precisa removê-lo das configurações do provedor.",
  "lists.refusal.providerAppUnsupported":
    "Este provedor não aceita um app próprio.",
  "lists.refusal.providerAppRedirectInvalid":
    "O URI de redirecionamento não é uma URL válida.",
  "lists.refusal.providerAppIncomplete":
    "Um app de provedor precisa de um client ID, um segredo quando o provedor exige, e um URI de callback de conta válido.",
  "requests.requestedAudioLanguages": "Idiomas de áudio solicitados",
  "requests.requestedRequiredAudio": "Obrigatórios: {{languages}}",
  "requests.requestedPreferredAudio": "Preferidos: {{languages}}",
  "requests.requestedMonitorType": "Monitoramento solicitado",
  "requests.libraryDefaultProfile": "Padrão da biblioteca",
  "requests.updated": "Atualizado",
  "requests.status.pending": "Pendente",
  "requests.status.approved": "Aprovada",
  "requests.status.canceled": "Cancelada",
  "status.requestApproved": "{{name}} aprovado.",
  "status.requestApprovedSearchFailed":
    "{{name}} aprovado, mas a busca de Procurados não foi enfileirada: {{error}}",
  "status.requestDismissed": "Solicitação de {{name}} dispensada.",
  "status.requestUpdated": "Solicitação de {{name}} atualizada.",
  "status.requestCanceled": "Solicitação de {{name}} cancelada.",
  "title.requiredAudioLanguages": "Idiomas de áudio obrigatórios",
  "title.originalAudioLanguagePerTitle": "Idioma original (por título)",
  "title.requiredAudioLanguagesFacetInfo":
    "Essas linguagens são aplicadas durante a seleção de versões e validação de importação para esse aspecto.",
  "title.fixMatchHeading": "Corrigir correspondência de metadados",
  "title.fixMatchAction": "Corrigir correspondência",
  "title.fixMatchDescriptionMovie":
    "Corrige a correspondência do TVDB para este filme. O título local e a nomenclatura da pasta continuam iguais.",
  "title.fixMatchDescriptionSeries":
    "Repare a correspondência do TVDB para este título. O título local e a nomenclatura da pasta permanecem os mesmos.",
  "title.fixMatchDialogTitle": "Corrigir correspondência",
  "title.fixMatchDialogDescription":
    "Repare a correspondência de TVDB para {{name}}. O título local e o nome da pasta permanecem os mesmos. Séries e animes reconstruirão temporadas e episódios internamente.",
  "title.fixMatchUnnamed": "este título",
  "title.fixMatchSearchPlaceholder": "Pesquise títulos TVDB",
  "title.fixMatchCurrentTvdbId": "ID TVDB atual",
  "title.fixMatchCurrentTvdbNone": "nenhum",
  "title.fixMatchSearching": "Pesquisando metadados…",
  "title.fixMatchNoResults": "Nenhuma correspondência de metadados encontrada.",
  "title.fixMatchSelected": "Selecionado",
  "title.fixMatchChoose": "Escolher",
  "title.fixMatchApplying": "Corrigindo correspondência…",
  "title.fixMatchApply": "Aplicar correspondência",
  "title.fixMatchSearchFailed": "Falha ao pesquisar metadados.",
  "title.fixMatchApplyFailed": "Falha ao corrigir a correspondência do título.",
  "title.changeFolderHeading": "Alterar pasta",
  "title.changeFolderDescription":
    "Corrija qual pasta existente pertence a este título. Nenhum arquivo é movido.",
  "title.changeFolderAction": "Alterar pasta",
  "title.changeFolderDialogTitle": "Alterar pasta",
  "title.changeFolderDialogDescription":
    "Escolha a pasta que pertence a {{name}}. O Scryer reatribui a propriedade e verifica a pasta novamente; nenhum arquivo é movido.",
  "title.changeFolderLibrary": "Biblioteca",
  "title.changeFolderCurrentFolder": "Pasta atual",
  "title.changeFolderCurrentFolderUnknown":
    "Exibida assim que você selecionar uma pasta",
  "title.changeFolderCurrentRoot": "Raiz atual",
  "title.changeFolderCurrentRootUnknown": "Desconhecida",
  "title.changeFolderRootLabel": "Raiz",
  "title.changeFolderRootScopeHelp":
    "Somente pastas dentro das raízes da biblioteca deste título podem ser selecionadas.",
  "title.changeFolderNoRoots":
    "A biblioteca deste título não tem raízes para navegar.",
  "title.changeFolderBrowseLoading": "Carregando pastas…",
  "title.changeFolderBrowseEmpty": "Nenhuma subpasta aqui.",
  "title.changeFolderBrowseFailed": "Falha ao listar as pastas.",
  "title.changeFolderUp": "Subir um nível",
  "title.changeFolderOpen": "Abrir",
  "title.changeFolderSelectPrompt":
    "Selecione uma pasta para visualizar a alteração.",
  "title.changeFolderPreviewLoading": "Verificando a pasta selecionada…",
  "title.changeFolderPreviewFailed":
    "Falha ao pré-visualizar a alteração de pasta.",
  "title.changeFolderSelectedFolder": "Pasta selecionada",
  "title.changeFolderOwnershipUnowned": "Nenhum título possui esta pasta.",
  "title.changeFolderOwnershipThisTitle": "Este título já possui esta pasta.",
  "title.changeFolderOwnershipAnother": "{{name}} possui esta pasta.",
  "title.changeFolderNoOpHelp":
    "Nada será enviado. Escolha outra pasta ou feche esta janela.",
  "title.changeFolderTrackedMediaCurrent":
    "Mídias rastreadas na pasta atual: {{count}}",
  "title.changeFolderTrackedMediaSelected":
    "Mídias rastreadas na pasta selecionada: {{count}}",
  "title.changeFolderNoFilesMoved":
    "Nenhum arquivo será movido. Apenas a correspondência de pasta e as associações de mídia derivadas dela mudam.",
  "title.changeFolderConflictHeading": "Esta pasta já pertence a outro título",
  "title.changeFolderChooseResolution":
    "Escolha «Trocar pastas» ou «Assumir a pasta» para continuar.",
  "title.changeFolderSwapAction": "Trocar pastas",
  "title.changeFolderSwapExplanation":
    "{{owner}} fica com a pasta atual deste título e este título fica com {{folder}}. Os dois títulos são verificados novamente.",
  "title.changeFolderTakeOverAction": "Assumir a pasta",
  "title.changeFolderTakeOverExplanation":
    "Este título fica com {{folder}}. {{owner}} fica sem pasta, passa a não ter correspondência e precisa de reparo em Importações pendentes.",
  "title.changeFolderConfirm": "Alterar pasta",
  "title.changeFolderApplying": "Alterando a pasta…",
  "title.changeFolderApplyFailed":
    "Falha ao alterar a correspondência de pasta.",
  "title.changeFolderOutcomeAssigned": "{{name}} agora possui {{folder}}.",
  "title.changeFolderOutcomeSwapped":
    "{{name}} e {{other}} trocaram de pastas.",
  "title.changeFolderOutcomeAlreadyOwned":
    "{{name}} já possuía essa pasta; nada foi alterado.",
  "title.changeFolderDetachedMedia":
    "{{count}} associações de mídia foram desvinculadas.",
  "title.changeFolderScanSummary":
    "Verificação: {{scanned}} verificados • {{matched}} correspondentes • {{imported}} importados • {{unmatched}} sem correspondência",
  "title.changeFolderDisplacedNote":
    "{{name}} perdeu {{folder}} e agora está sem correspondência. Repare-o em Importações pendentes, onde aparece com o motivo «Propriedade da pasta alterada pelo usuário».",
  "pendingImports.reason.folder_ownership_changed_by_user":
    "Propriedade da pasta alterada pelo usuário",
  "pendingImports.folderOwnershipChangedHelp":
    "Esta pasta foi atribuída a outro título, então este título não tem mais nenhuma. Abra o título e use Alterar pasta para apontá-lo para a pasta correta, ou use Ignorar para ocultar este item.",
  "pendingImports.ownershipConflictHelp":
    "Este título está atribuído a {{folder}}. Mova os arquivos desta pasta para lá ou exclua a pasta duplicada e verifique novamente.",
  "pendingImports.bindEpisodes": "Vincular episódios",
  "pendingImports.bindPreviewLoadFailed":
    "Falha ao carregar a prévia da vinculação",
  "pendingImports.bindFailed": "Falha ao vincular a importação pendente.",
  "pendingImports.selectAtLeastOneEpisode": "Selecione pelo menos um episódio.",
  "pendingImports.loadingEpisodeBindings":
    "Carregando vinculações de episódios...",
  "pendingImports.parsedHints": "Dicas extraídas:",
  "pendingImports.parsedHintSeason": " temporada {{season}}",
  "pendingImports.parsedHintEpisodes": " • episódios {{episodes}}",
  "pendingImports.parsedHintAbsolute": " • absoluto {{absolute}}",
  "pendingImports.useSuggested": "Usar sugestão",
  "pendingImports.specials": "Especiais",
  "pendingImports.seasonNumber": "Temporada {{number}}",
  "pendingImports.selectSeason": "Selecionar temporada",
  "pendingImports.bindSelectedEpisodes": "Vincular episódios selecionados",
  "pendingImports.episodeNumberLabel": "Episódio {{number}}",
  "pendingImports.title": "Importações pendentes",
  "pendingImports.description":
    "Resolva itens incomparáveis ​​no disco para {{facet}} selecionando a correspondência correta de metadados.",
  "pendingImports.unresolvedCountOne": "1 não resolvida",
  "pendingImports.unresolvedCountOther": "{{count}} não resolvidas",
  "pendingImports.loading": "Carregando importações pendentes…",
  "pendingImports.loadFailed": "Falha ao carregar importações pendentes.",
  "pendingImports.empty": "Não há importações pendentes para esta faceta.",
  "pendingImports.path": "Caminho",
  "pendingImports.searchPlaceholder": "Pesquisar títulos de metadados",
  "pendingImports.searchYearLabel": "Ano",
  "pendingImports.searchYearPlaceholder": "Ano",
  "pendingImports.searchYearClear": "Limpar ano",
  "pendingImports.searchYearHint":
    "O ano vem da verificação. Limpe-o para ampliar a busca quando o ano no nome do arquivo estiver errado.",
  "pendingImports.searching": "Pesquisando metadados…",
  "pendingImports.searchFailed": "Falha ao pesquisar metadados.",
  "pendingImports.searchRequestFailed":
    "A busca de metadados falhou: {{error}}",
  "pendingImports.noSearchResults":
    "Nenhuma correspondência de metadados encontrada.",
  "pendingImports.searchAction": "Pesquisar e combinar",
  "pendingImports.match": "Associar",
  "pendingImports.alreadyInLibrary": "Já está nesta biblioteca",
  "pendingImports.attachToExistingTitle": "Associar a um título existente",
  "pendingImports.attachSuccess": "Importação pendente associada a {{name}}.",
  "pendingImports.ignoredSection": "Importações ignoradas",
  "pendingImports.ignore": "Ignorar",
  "pendingImports.ignoreConfirmTitle": "Ignorar a importação?",
  "pendingImports.selectItem": "Selecionar {{name}}",
  "pendingImports.selectAll": "Selecionar todas as importações",
  "pendingImports.bulkIgnoreConfirmTitle":
    "Ignorar as importações selecionadas?",
  "pendingImports.bulkIgnoreConfirmDescription":
    "Mover {{count}} importações selecionadas para Importações ignoradas?",
  "pendingImports.bulkIgnoreResult":
    "{{ignored}} importações ignoradas; {{failed}} falharam.",
  "pendingImports.ignoreSuccess": "Importação de {{name}} ignorada.",
  "pendingImports.ignoreFailed": "Falha ao ignorar a importação pendente.",
  "pendingImports.resolveSuccess":
    "Importação pendente resolvida para {{name}}.",
  "pendingImports.resolveFailed": "Falha ao resolver importação pendente.",
  "pendingImports.prev": "Anterior",
  "pendingImports.next": "Próximo",
  "pendingImports.pageRange": "{{start}}–{{end}} / {{total}}",
  "pendingImports.library": "Biblioteca:",
  "pendingImports.knownTitle": "Título conhecido:",
  "pendingImports.reason.invalid_title_folder_ownership":
    "A pasta do título precisa de recuperação",
  "pendingImports.invalidOwnershipHelp":
    "Este título reivindica indevidamente uma raiz da biblioteca ou a pasta acima dela. Verifique a recuperação de pastas de título em Atividade. Os arquivos originais são preservados; não mova arquivos para a raiz registrada.",
  "pendingImports.reason.title_already_owns_another_folder":
    "O título já é titular de outra pasta",
  "pendingImports.reason.metadata_id_lookup_unresolved":
    "A consulta de metadados não conseguiu resolver o ID externo desta pasta; a próxima verificação tentará novamente",
  "tvdb.searchResults": "Resultados da pesquisa no TVDB",
  "tvdb.searchPrompt": "Pesquise no TVDB digitando um título acima.",
  "tvdb.searchByTvdb": "Pesquisar no TVDB",
  "nzb.searchResultsFor": "Resultados NZB para {{name}}",
  "nzb.audioLanguagePreferred": "Idioma preferido",
  "nzb.audioLanguagePreferredRank": "Idioma preferido nº {{rank}}",
  "nzb.audioLanguageNotPreferred": "Sem idioma preferido",
  "nzb.audioLanguageOptionalHits": "+{{count}} opcionais",
  "nzb.audioLanguageHint":
    "Como este lançamento se classifica pelas preferências de idioma do áudio",
  "nzb.noResultsYet": "Nenhuma correspondência de lançamento ainda.",
  "nzb.currentFile": "Arquivo atual",
  "nzb.searchFailed": "Falha ao pesquisar lançamentos.",
  "nzb.queue": "Fila",
  "nzb.movieAvailabilityWarning":
    "A busca automática está aguardando: {{reason}}",
  "nzb.queueAdditionalFile": "Enfileirar como arquivo adicional",
  "nzb.noConsideredResults":
    "Nenhum lançamento passou pelo perfil de qualidade.",
  "nzb.showScoringLog": "Mostrar log de pontuação",
  "nzb.hideScoringLog": "Ocultar log de pontuação",
  "nzb.score": "Pontuação",
  "nzb.recommended": "Recomendado",
  "nzb.size": "Tamanho",
  "nzb.scoringLog": "Log de pontuação",
  "nzb.total": "Total",
  "media.posterAlt": "Poster de {{name}}",
  "activity.filterBarLabel": "Filtro de atividade de download",
  "activity.import": "Importação",
  "activity.activity": "Atividade",
  "media.posterCountdown.leavingToday": "Saindo hoje",
  "media.posterCountdown.leavingTomorrow": "Saindo amanhã",
  "media.posterCountdown.leavingInDays": "Saindo em {{count}} dias",
  "media.posterCountdown.leavingInDays.one": "Saindo em {{count}} dia",
  "activity.history": "Histórico",
  "activity.jobs": "Tarefas",
  "activity.jobs.running": "Em execução agora",
  "activity.jobs.noRunning": "Nenhuma tarefa em execução.",
  "activity.jobs.noHistory": "Nenhuma execução concluída corresponde a estes filtros.",
  "activity.jobs.runsInScryer": "Executa no Scryer",
  "activity.jobs.runsOnWorker": "Executa em {{worker}}",
  "activity.jobs.finishesAt": "Término previsto {{value}}",
  "activity.jobs.pause": "Pausar",
  "activity.jobs.resume": "Retomar",
  "activity.jobs.cancel": "Cancelar",
  "activity.jobs.controlFailed": "Não foi possível alterar a tarefa.",
  "activity.jobs.services.title": "Serviços em segundo plano",
  "activity.jobs.services.wantedWalk": "Varredura de procurados",
  "activity.jobs.services.titleHydration": "Metadados de títulos",
  "activity.jobs.services.posterOverlays": "Sobreposições de pôsteres",
  "activity.jobs.services.mediaServerPlayback":
    "Correspondência com servidores de mídia",
  "activity.jobs.services.downloadQueue": "Fila de downloads",
  "activity.jobs.services.weaverBridge": "Ponte do Weaver",
  "activity.jobs.services.jobScheduler": "Agendador de tarefas",
  "activity.jobs.services.libraryRefresh": "Atualização das bibliotecas",
  "activity.jobs.services.artworkSchedule": "Codificação de artes",
  "activity.jobs.services.fullHashBackfill":
    "Preenchimento de hashes completos",
  "activity.jobs.services.subtitleSchedule": "Busca de legendas",
  "activity.jobs.services.autoBackupSchedule": "Backup automático",
  "activity.jobs.services.customJobSchedule": "Scripts agendados",
  "activity.jobs.services.manualImports": "Importações manuais",
  "activity.jobs.services.downloadDeletes": "Remoção de downloads",
  "activity.jobs.services.notifications": "Notificações",
  "activity.jobs.services.navigationBadges": "Selos da navegação",
  "activity.jobs.services.storageCapacity": "Espaço de armazenamento",
  "activity.jobs.services.lifecyclePlaybackWatch":
    "Monitoramento de reprodução do ciclo de vida",
  "activity.jobs.services.runtimeHealth": "Saúde do runtime",
  "activity.jobs.services.imageCache": "Cache de imagens",
  "activity.jobs.services.state.idle": "Ocioso",
  "activity.jobs.services.state.working": "Trabalhando",
  "activity.jobs.services.state.waiting": "Aguardando",
  "activity.jobs.services.state.failing": "Com falha",
  "activity.jobs.services.lastActivity": "Última atividade {{value}}",
  "activity.jobs.services.nextWake": "Próximo início {{value}}",
  "activity.jobs.services.noActivity":
    "Nenhuma atividade desde que o Scryer foi iniciado",
  "activity.jobs.filter.kind": "Tarefa",
  "activity.jobs.filter.allKinds": "Todas as tarefas",
  "activity.jobs.filter.state": "Estado",
  "activity.jobs.filter.allStates": "Todos os estados",
  "activity.jobs.filter.starter": "Iniciada por",
  "activity.jobs.filter.allStarters": "Qualquer um",
  "activity.jobs.filter.servicePasses": "Mostrar passadas de serviços",
  "activity.jobs.starter.user": "Um usuário",
  "activity.jobs.starter.schedule": "Agendamento",
  "activity.jobs.starter.system": "Scryer",
  "activity.jobs.progress.items": "{{done}} de {{total}} itens",
  "activity.jobs.progress.files": "{{done}} de {{total}} arquivos",
  "activity.jobs.progress.titles": "{{done}} de {{total}} títulos",
  "activity.jobs.progress.bytes": "{{done}} de {{total}}",
  "activity.jobs.progress.frames": "{{done}} de {{total}} quadros",
  "activity.jobs.progressDone.items": "{{done}} itens",
  "activity.jobs.progressDone.files": "{{done}} arquivos",
  "activity.jobs.progressDone.titles": "{{done}} títulos",
  "activity.jobs.progressDone.bytes": "{{done}}",
  "activity.jobs.progressDone.frames": "{{done}} quadros",
  "activity.jobs.refusal.notActive": "Esta tarefa já terminou.",
  "activity.jobs.refusal.notCancellable": "Esta tarefa não pode ser cancelada.",
  "activity.jobs.refusal.notPausable": "Esta tarefa não pode ser pausada.",
  "activity.jobs.refusal.notPaused": "Esta tarefa não está pausada.",
  "activity.jobs.refusal.cancelRequested": "Esta tarefa já está sendo cancelada.",
  "activity.jobs.refusal.controlDenied": "Somente quem iniciou esta tarefa ou um administrador pode alterá-la.",
  "activity.jobs.refusal.sharedCancelDenied": "Esta tarefa é executada para todos os usuários, então só um administrador pode cancelá-la.",
  "activity.jobs.outcome.cancelled": "Cancelada",
  "activity.jobs.outcome.abandoned": "Parou sem informar um resultado",
  "activity.jobs.queuePosition": "Nº {{position}} na fila · {{reason}}",
  "transcoding.job.reason.passFailed": "A codificação continuou falhando.",
  "transcoding.job.reason.passRefused":
    "O worker se recusou a executar a codificação.",
  "transcoding.job.reason.workerRefused": "O worker não aceitou a tarefa.",
  "transcoding.job.reason.sourceSizeOutOfRange":
    "O arquivo de origem é maior ou menor do que um worker aceita.",
  "transcoding.job.reason.sourceUnreadable":
    "Não foi possível ler o arquivo de origem.",
  "transcoding.job.reason.sourceChanged":
    "O arquivo de origem mudou de tamanho depois que a tarefa entrou na fila.",
  "transcoding.job.reason.assemblyUnavailable":
    "Todas as partes chegaram, mas este Scryer ainda não consegue juntá-las em um único arquivo.",
  "transcoding.job.reason.assemblyFailed":
    "Não foi possível juntar as partes em um único arquivo.",
  "transcoding.job.reason.scratchUnavailable":
    "Não foi possível usar a pasta temporária de transcodificação do Scryer.",
  "transcoding.job.reason.pausedByOperator": "Pausada por um administrador.",
  "transcoding.job.reason.pausedBySchedule":
    "Pausada fora do agendamento de transcodificação.",
  "transcoding.job.reason.pausedByPauseSwitch":
    "Pausada porque a transcodificação está pausada.",
  "transcoding.job.reason.waitingForSchedule":
    "Aguardando o agendamento de transcodificação permitir.",
  "transcoding.job.reason.waitingForPauseSwitch":
    "Aguardando a transcodificação ser retomada.",
  "transcoding.job.reason.waitingForWorker":
    "Aguardando um worker se conectar.",
  "transcoding.job.reason.waitingForFreeWorker": "Aguardando um worker livre.",
  "transcoding.job.reason.waitingForCapableWorker":
    "Aguardando um worker que tenha o codificador do perfil.",
  "transcoding.job.reason.waitingInQueue": "Aguardando tarefas anteriores.",
  "transcoding.job.reason.waitingForWorkerReturn":
    "Aguardando seu worker se reconectar.",
  "transcoding.job.phase.encoding": "Codificando",
  "transcoding.job.phase.assembling": "Juntando partes",
  "transcoding.job.source.mapped":
    "Lê a origem do armazenamento mapeado no host do worker.",
  "transcoding.job.source.link": "Lê a origem pela conexão.",
  "transcoding.job.source.linkFallback": "Lê a origem pela conexão: {{reason}}",
  "transcoding.job.sourceFallback.invalid":
    "o caminho mapeado não pode ser usado",
  "transcoding.job.sourceFallback.inScratch":
    "o caminho mapeado está dentro da pasta de trabalho do worker",
  "transcoding.job.sourceFallback.notFound":
    "o arquivo mapeado não foi encontrado",
  "transcoding.job.sourceFallback.notAFile":
    "o caminho mapeado não é um arquivo",
  "transcoding.job.sourceFallback.permissionDenied":
    "o worker não tem permissão para ler o arquivo mapeado",
  "transcoding.job.sourceFallback.sizeDiffers":
    "o tamanho do arquivo mapeado é diferente",
  "transcoding.job.sourceFallback.sampleDiffers":
    "o conteúdo do arquivo mapeado é diferente",
  "transcoding.job.sourceFallback.ioError":
    "a leitura do arquivo mapeado falhou",
  "transcoding.job.sourceFallback.timedOut":
    "a leitura do arquivo mapeado demorou demais",
  "transcoding.job.sourceFallback.readFailed":
    "o arquivo mapeado deixou de ser lido durante uma passagem",
  "transcoding.job.sourceFallback.failedEarlier":
    "o arquivo mapeado falhou em uma passagem anterior",
  "transcoding.job.sourceFallback.sourceUnreadable":
    "O Scryer não conseguiu ler a origem para verificá-la",
  "transcoding.job.sourceFallback.proofMalformed":
    "a prova de conteúdo salva da origem está malformada",
  "activity.importFilter.pending": "Pendentes",
  "activity.importFilter.blocked": "Bloqueadas",
  "activity.importFilter.failed": "Com falha",
  "activity.activityFilter.downloading": "Baixando",
  "activity.activityFilter.queued": "Na fila",
  "activity.activityFilter.paused": "Pausados",
  "activity.activityFilter.postProcessing": "Pós-processamento",
  "activity.activityFilter.seeding": "Semeando",
  "activity.activityFilter.warning": "Aviso",
  "activity.historyFilter.all": "Todos",
  "activity.scryerSubmitted": "Enviado pelo Scryer",
  "activity.selectAllImportItems": "Selecionar todos os itens de importação",
  "activity.selectImportItem": "Selecionar item de importação",
  "activity.selectedImportCount": "{{count}} selecionados",
  "activity.importEmpty": "Nenhum item de importação.",
  "activity.activityEmpty": "Nenhum download ativo.",
  "activity.queueStale":
    "Os dados da fila estão desatualizados; mostrando a última atualização bem-sucedida.",
  "queue.title": "Título",
  "queue.client": "Cliente",
  "queue.status": "Status",
  "queue.source": "Origem",
  "queue.progress": "Progresso",
  "queue.size": "Tamanho",
  "queue.state.queued": "Na fila",
  "queue.state.downloading": "Baixando",
  "queue.state.verifying": "Verificando",
  "queue.state.repairing": "Reparando",
  "queue.state.extracting": "Extraindo",
  "queue.state.postProcessing": "Pós-processamento",
  "queue.state.paused": "Pausado",
  "queue.state.completed": "Concluído",
  "queue.state.importedSeeding": "Importado · Semeando",
  "queue.state.importing": "Importando",
  "queue.state.importPending": "Importação pendente",
  "queue.state.waitingForDiskSpace": "Aguardando espaço em disco",
  "activity.refreshTimedOut": "A atualização expirou",
  "activity.refreshBehind":
    "A atualização da fila não alcançou a mudança mais recente. Tente novamente.",
  "activity.retry": "Tentar novamente",
  "activity.loadMore": "Carregar mais",
  "activity.staleData":
    "Mostrando o último resultado bem-sucedido. A atualização falhou.",
  "activity.countUnknown":
    "A contagem de importações que exigem atenção ainda não está disponível",
  "activity.runningJobs": "Tarefas de longa duração: {{count}}",
  "activity.countStale":
    "A contagem de importações que exigem atenção pode estar desatualizada",
  "queue.state.importBlocked": "Importação bloqueada",
  "queue.state.warning": "Aviso",
  "queue.state.failed": "Falhou",
  "queue.state.ignored": "Ignorado",
  "queue.state.unknown": "Desconhecido",
  "queue.manualImport": "Importar manualmente",
  "queue.manualImporting": "Adicionando à fila…",
  "queue.transfer.copying": "Copiando",
  "queue.transfer.extracting": "Extraindo",
  "queue.transfer.finalizing": "Finalizando",
  "queue.manualImportQueued": "Importação manual adicionada à fila.",
  "queue.manualImportFailed": "Falha na importação manual.",
  "queue.manualImportMultipleEpisodes": "Vários episódios neste arquivo",
  "queue.manualImportMultipleEpisodesLabel":
    "Atribuir vários episódios a este arquivo",
  "queue.manualImportApplySuggestions": "Aplicar sugestões a todos",
  "queue.manualImportApplySuggestionsSelected": "Aplicar sugestões à seleção",
  "queue.manualImportSelectAll": "Selecionar tudo",
  "queue.manualImportSelectNone": "Selecionar nenhum",
  "queue.manualImportSelectInvert": "Inverter seleção",
  "queue.manualImportSelectMatching": "Selecionar correspondentes",
  "queue.manualImportSelectMatchingLabel": "O nome do arquivo contém…",
  "queue.manualImportSelectedCount": "{{count}} selecionados",
  "queue.manualImportSkipSelected": "Ignorar selecionados",
  "queue.manualImportAssignSelected": "Atribuir destino aos selecionados…",
  "queue.manualImportVerdict.UPGRADE": "Melhoria",
  "queue.manualImportVerdict.EQUAL": "Mesma qualidade",
  "queue.manualImportVerdict.DOWNGRADE": "Piora",
  "queue.manualImportVerdict.NO_CURRENT_FILE": "Arquivo novo",
  "queue.manualImportVerdictEstimated": "estimado",
  "queue.removeFailed": "Falha ao remover",
  "queue.manualImportTooltip":
    "A importação manual está disponível para itens da fila que precisam de atenção.",
  "queue.releaseTitle": "Lançamento",
  "queue.blockReason": "Motivo do bloqueio",
  "queue.blockReasonFallbackUnassigned":
    "A importação automática não conseguiu identificar um título da biblioteca. Atribua um título para continuar.",
  "queue.blockReasonFallbackEpisodic":
    "A importação automática não conseguiu determinar um mapeamento único de temporada e episódio. Abra a Importação manual e atribua a temporada e o episódio corretos.",
  "queue.blockReasonFallbackReview":
    "A importação automática precisa de revisão. Abra a Importação manual e confirme o mapeamento do arquivo para continuar.",
  "queue.seeding.stateSeeding": "Semeando",
  "queue.seeding.stateGoalMet": "Meta de semeadura atingida",
  "queue.seeding.stateHeldPrivate": "Semeando · privado",
  "queue.seeding.stateNeverRemove": "Semeando para sempre",
  "queue.seeding.ratio": "Proporção {{value}}",
  "queue.seeding.seedTime": "Semeado por {{value}}",
  "queue.seeding.private": "Tracker privado",
  "queue.seeding.privateTooltip":
    "Tracker privado. O Scryer nunca remove este torrent do cliente por conta própria, a menos que uma meta do perfil de semeadura seja atingida.",
  "queue.errorCode": "Código do erro",
  "queue.showDetails": "Mostrar detalhes",
  "queue.hideDetails": "Ocultar detalhes",
  "queue.assignTitle": "Atribuir título",
  "queue.reassignTitle": "Alterar título",
  "queue.assignTitleTitle": "Atribuir título de download",
  "queue.assignTitleDescription":
    "Escolha o título da biblioteca à qual pertence este download bloqueado. O Scryer verificará novamente a importação após a atribuição.",
  "queue.assignTitlePlaceholder": "Pesquisar títulos…",
  "queue.assignTitleResults": "Títulos correspondentes",
  "queue.assignTitleEmpty": "Nenhum título correspondente encontrado.",
  "queue.assignTitleSearchHint": "Digite o nome de um título para buscar…",
  "queue.assignTitleQueued": "Título atribuído. A importação será reavaliada.",
  "queue.assignTitleFailed": "Falha ao atribuir título.",
  "queue.assignTitleBeforeImport":
    "Atribua um título antes de iniciar a importação manual.",
  "queue.ignore": "Ignorar",
  "queue.dismissImportWarning": "Dispensar o aviso — continuar semeando",
  "queue.resumeImportTracking": "Retomar o acompanhamento da importação",
  "queue.state.importDismissed": "Aviso de importação dispensado",
  "activity.importFilter.dismissed": "Avisos dispensados",
  "queue.importTrackingFailed":
    "Não foi possível alterar o acompanhamento da importação.",
  "queue.importDismissedSuccess":
    "Aviso dispensado. A entrada no cliente de download, a semeadura e os arquivos não foram alterados. Encontre-o em Avisos dispensados para retomar o acompanhamento.",
  "queue.importTrackingResumed":
    "Acompanhamento da importação retomado. As verificações normais de importação continuam valendo.",
  "error.reason.INTEGRATION_IMPORT_TRACKING_STATE_NOT_ELIGIBLE":
    "Somente uma importação bloqueada pode ser dispensada, e somente uma importação dispensada pode ser retomada. Atualize a fila e tente novamente.",
  "error.reason.INTEGRATION_DOWNLOAD_NOT_GRABBED":
    "Este download não tem histórico de captura verificado do Scryer. Ele não foi adicionado à lista de bloqueio nem excluído, e nenhuma busca de substituição foi solicitada.",
  "error.reason.INTEGRATION_IMPORT_TRACKING_DOWNLOAD_CHANGED":
    "Este item do cliente agora pertence a outro download. Atualize a fila e tente novamente.",
  "error.reason.INTEGRATION_IMPORT_TRACKING_ALREADY_RESOLVED":
    "Este download já foi importado, falhou ou foi ignorado, então o aviso dele não pode mais mudar.",
  "queue.ignoreSuccess": "Download ignorado.",
  "queue.ignoreFailed": "Falha ao ignorar o download.",
  "queue.releaseHeldSources": "Liberar fontes retidas",
  "queue.releaseHeldSourcesConfirmTitle": "Liberar fontes retidas?",
  "queue.releaseHeldSourcesConfirmDescription":
    "{{download}} em {{client}} terminou de ser importado, mas as fontes continuam retidas. Liberar remove a retenção de cada importação deste download. As pastas temporárias de extração só são removidas quando todo vídeo nelas foi importado e nada mais as usa.",
  "queue.releaseHeldSourcesClientRemoves":
    "{{client}} está configurado para remover downloads concluídos. Assim que o Scryer confirmar a importação, este download e seus arquivos serão removidos do cliente de download.",
  "queue.releaseHeldSourcesClientKeeps":
    "{{client}} está configurado para manter downloads concluídos, então este download permanecerá no cliente de download.",
  "queue.releaseHeldSourcesSuccess": "Fontes retidas liberadas.",
  "queue.releaseHeldSourcesFailed": "Falha ao liberar as fontes retidas.",
  "queue.releaseHeldSourcesReasonSubtitlesPending":
    "As fontes estão sendo mantidas por legendas que ainda precisam de atenção. Liberar encerra a espera e limpa o aviso.",
  "queue.releaseHeldSourcesReasonSourceCleanupIncomplete":
    "As fontes estão sendo mantidas porque a remoção dos arquivos substituídos por esta importação não terminou.",
  "queue.releaseHeldSourcesReasonArchiveExtractionFailed":
    "A extração dos arquivos falhou neste download, e os arquivos compactados não extraídos nunca foram importados. A liberação só marca o download como importado, permitindo que o cliente de download o remova, se for comprovado que cada arquivo esperado foi importado; tudo o que nunca foi importado é removido com ele.",
  "queue.releaseHeldSourcesReasonUnknown":
    "O Scryer não tem registro do motivo pelo qual essas fontes estão retidas. A liberação só marca o download como importado, permitindo que o cliente de download o remova, se for comprovado que cada arquivo esperado foi importado; tudo o que nunca foi importado é removido com ele.",
  "queue.releaseHeldSourcesTitles": "Esta liberação abrange: {{titles}}",
  "queue.releaseHeldSourcesClientRemovesAfterSeeding":
    "{{client}} remove downloads concluídos quando os requisitos de semeadura são atendidos. Assim que o Scryer confirmar a importação, este download e seus arquivos serão removidos ao fim da semeadura.",
  "queue.releaseHeldSourcesClientPolicyUnknown":
    "O Scryer não conseguiu determinar o que {{client}} fará com este download após a liberação.",
  "queue.releaseHeldSourcesAwaitingImport":
    "Fontes retidas liberadas. O download não foi totalmente importado, então voltou para importação e nada foi removido.",
  "queue.releaseHeldSourcesNotSettled":
    "Fontes retidas liberadas, mas não foi possível atualizar o download. Libere novamente para concluir.",
  "queue.releaseHeldSourcesUnproven":
    "Fontes retidas liberadas, mas nada comprova que cada arquivo do download foi importado, então ele não foi marcado como importado e nada foi limpo. Importe o restante ou remova-o você mesmo.",
  "queue.releaseHeldSourcesNotSettledNothingCleaned":
    "Fontes retidas liberadas, mas o download não foi concluído e nada foi limpo.",
  "queue.releaseHeldSourcesWorkspacesPreserved":
    "Algumas pastas temporárias de extração foram mantidas: {{reasons}}.",
  "queue.releaseHeldSourcesPreservedNotOwned":
    "não foi possível confirmar a propriedade",
  "queue.releaseHeldSourcesPreservedUnsafe": "conteúdo inesperado ou ilegível",
  "queue.releaseHeldSourcesPreservedHoldsUnimportedVideo":
    "contém um vídeo que nunca foi importado",
  "queue.releaseHeldSourcesPreservedInUse":
    "ainda necessária para outra importação",
  "queue.releaseHeldSourcesPreservedUnverified":
    "não foi possível confirmar os arquivos importados",
  "queue.releaseHeldSourcesPreservedRemovalFailed": "falha na remoção",
  "queue.releaseHeldSourcesPreservedDownloadNotImported":
    "não foi confirmado que o download foi importado",
  "queue.releaseHeldSourcesPreservedLookupIncomplete":
    "nem todas as pastas puderam ser verificadas",
  "queue.markFailedSearchAgain":
    "Adicionar à lista de bloqueio, excluir os dados e buscar novamente",
  "queue.markFailedOnly": "Adicionar à lista de bloqueio e excluir os dados",
  "queue.markFailedSearchSuccess":
    "Inclusão na lista de bloqueio e remoção dos dados solicitadas; nova aquisição ativada.",
  "queue.markFailedOnlySuccess":
    "Inclusão na lista de bloqueio e remoção dos dados solicitadas sem nova aquisição.",
  "queue.markFailedFailed": "Falha ao marcar o download como falho.",
  "queue.bulkIgnoreSuccess": "{{count}} downloads ignorados.",
  "queue.bulkIgnorePartial":
    "{{count}} downloads ignorados; {{failed}} falharam.",
  "queue.bulkIgnoreFailed": "Falha ao ignorar os downloads selecionados.",
  "queue.pause": "Pausar",
  "queue.pauseSuccess": "Download pausado.",
  "queue.pauseFailed": "Falha ao pausar o download.",
  "queue.resume": "Retomar",
  "queue.resumeSuccess": "Download retomado.",
  "queue.passwordRetryAccepted": "Senha atualizada e nova tentativa aceita.",
  "queue.passwordRetryRefused":
    "O cliente de download recusou a nova tentativa. O download foi mantido.",
  "queue.passwordRetryUncertain":
    "O resultado da nova tentativa é incerto. O download é mantido enquanto aguarda a reconciliação; nenhuma outra tentativa foi enviada.",
  "queue.passwordRetryFailed":
    "Não foi possível iniciar a nova tentativa com senha. Atualize a tarefa para verificar o estado atual.",
  "queue.resumeFailed": "Falha ao retomar o download.",
  "queue.deleting": "Excluindo…",
  "queue.deleteQueued": "Remoção do downloader enfileirada.",
  "queue.deleteFailed": "Falha ao remover o download do downloader.",
  "queue.removeFromDownloader": "Remover do downloader",
  "queue.deleteConfirmTitle": "Remover do downloader",
  "queue.deleteConfirmDescription":
    "Remover este download do downloader? Ele será ignorado quando o downloader confirmar a remoção.",
  "queue.bulkDeleteQueued":
    "Remoção do downloader enfileirada para {{count}} downloads.",
  "queue.bulkDeletePartial":
    "Remoção enfileirada para {{count}} downloads; {{failed}} falharam.",
  "queue.bulkDeleteFailed": "Falha ao excluir os downloads selecionados.",
  "queue.bulkDeleteConfirmTitle": "Remover os selecionados do downloader",
  "queue.bulkDeleteConfirmDescription":
    "Remover {{count}} downloads selecionados do downloader? Eles serão ignorados depois que a remoção for concluída.",
  "queue.manualUnavailableForResult":
    "A fila manual não está disponível para este resultado.",
  "queue.belowMinimumSeeders":
    "Seeders insuficientes para o mínimo deste indexador.",
  "importHistory.retry": "Tentar importação novamente",
  "importHistory.retryHelp":
    "Reavalia os arquivos já baixados com a atribuição e o perfil de qualidade atuais. Não inicia um novo download.",
  "importHistory.retryWithPassword": "Tentar importação novamente com senha",
  "importHistory.passwordRequired": "Senha necessária",
  "importHistory.passwordPlaceholder": "Senha do arquivo",
  "importHistory.showPassword": "Mostrar senha",
  "importHistory.hidePassword": "Ocultar senha",
  "importHistory.retrySuccess": "Reimportação iniciada",
  "system.title": "Saúde do sistema",
  "system.diagnosticsBundle.download": "Baixar pacote de diagnóstico",
  "system.diagnosticsBundle.preparing": "Preparando o diagnóstico…",
  "system.diagnosticsBundle.helper":
    "Logs, métricas e um resumo das configurações em um único arquivo para o mantenedor. O pacote é higienizado na medida do possível e pode ser compartilhado com segurança em um ticket do Discord, mas não é recomendado compartilhá-lo em issues do GitHub ou em canais públicos do Discord.",
  "system.diagnosticsBundle.failed":
    "Não foi possível baixar o pacote de diagnóstico.",
  "system.diagnosticsBundle.refusal.authenticationRequired":
    "Entre novamente para baixar o diagnóstico.",
  "system.diagnosticsBundle.refusal.permissionDenied":
    "Baixar o diagnóstico exige a permissão de configurações do sistema.",
  "system.diagnosticsBundle.refusal.failed":
    "Não foi possível gerar o pacote de diagnóstico. Consulte o log do servidor para mais detalhes.",
  "system.jobsTitle": "Tarefas",
  "system.auditTitle": "Auditoria",
  "system.auditLoaded": "Log de auditoria carregado.",
  "system.auditEmpty": "Nenhum evento de auditoria encontrado.",
  "system.auditTarget": "Alvo",
  "system.auditStream": "Fluxo",
  "system.loaded": "Estado do sistema carregado.",
  "system.notReady": "Serviço não está pronto.",
  "system.serviceReady": "Serviço pronto",
  "system.monitoredTitlesLabel": "Títulos monitorados",
  "system.dbPathLabel": "Caminho do BD",
  "system.totalTitlesLabel": "Total de títulos",
  "system.usersLabel": "Usuários",
  "system.facetLabel": "Tipos",
  "system.recentEventSample": "Amostra de eventos recentes",
  "system.sourcesTitle": "Fontes de dados",
  "system.sourcesSupport":
    "Se esses serviços ajudam a alimentar sua biblioteca, por favor considere apoiá-los com uma doação, se puder.",
  "system.sourceTvdbName": "TheTVDB",
  "system.sourceTmdbName": "The Movie Database (TMDB)",
  "system.sourceMalName": "MyAnimeList",
  "system.sourceAniBridgeName": "AniBridge",
  "settings.knownUsers": "Usuários conhecidos",
  "settings.user": "Usuário",
  "settings.createUser": "Criar usuário",
  "settings.username": "Nome do usuário",
  "settings.password": "Senha",
  "settings.passwordMinLengthError":
    "A senha deve ter pelo menos {{min}} caracteres.",
  "settings.permissions": "Permissões",
  "settings.noUsers": "Nenhum usuário carregado.",
  "settings.temporaryPassword": "Senha temporária",
  "settings.resetPassword": "Redefinir senha",
  "settings.setTemporaryPassword": "Definir senha temporária",
  "settings.temporaryPasswordHelp":
    "O usuário precisa substituir esta senha após o login local. Envie-a por um canal externo seguro.",
  "settings.passwordChangeRequired": "Troca de senha obrigatória",
  "settings.temporaryPasswordResetTitle": "Definir uma senha temporária?",
  "settings.temporaryPasswordResetDescription":
    "Isso revoga as sessões ativas de {{name}} e exige que a pessoa escolha uma nova senha após o login local.",
  "settings.apiKey": "Chave da API",
  "settings.existingIndexers": "Indexadores existentes",
  "settings.indexerProvider": "Provedor",
  "settings.indexerInteractiveSearch": "Interativa",
  "settings.indexerAutoSearch": "Automática",
  "settings.indexerStatus": "Status",
  "settings.indexerDisabledUntil": "Aguardando {{time}}",
  "settings.indexerCoolingDownUntil": "Em pausa · retoma {{time}}",
  "settings.indexerCoolingDownHelp":
    "O indexador pediu ao Scryer para reduzir o ritmo. A busca é retomada automaticamente.",
  "settings.indexerLastError": "Erro {{time}}",
  "settings.indexerLastSearched": "Pesquisado {{time}}",
  "settings.indexerNoActivity": "Sem atividade",
  "settings.indexerSyncNow": "Sincronizar agora",
  "settings.indexerUpdate": "Atualizar indexador",
  "settings.indexerCreate": "Criar indexador",
  "settings.indexerCreateNew": "Conectar um indexador",
  "settings.indexerManagedParentHint":
    "As configurações pai do Prowlarr servem apenas para gerenciamento. Os modos de busca vêm dos indexadores filhos sincronizados.",
  "settings.indexerConfirmDiscardTitle":
    "Descartar as edições atuais do indexador?",
  "settings.indexerConfirmDiscardDescription":
    "As edições atuais do indexador serão perdidas.",
  "settings.indexerFilterPlaceholder": "Filtrar por tipo de provedor",
  "settings.noIndexersFound": "Nenhum indexador encontrado.",
  "settings.indexerConfig": "Configuração do plugin",
  "settings.indexerDynamicFieldsLoading": "Carregando os campos desta seleção…",
  "settings.indexerDynamicFieldsError":
    "Não foi possível carregar os campos desta seleção: {{error}}",
  "settings.indexerLoginChallengeLoading": "Carregando a imagem de login…",
  "settings.indexerLoginChallengeImageAlt": "Imagem de login",
  "settings.indexerLoginChallengeError":
    "Não foi possível carregar a imagem de login: {{error}}",
  "settings.indexerLoginChallengeRefresh": "Nova imagem",
  "settings.indexerLoginChallengeRefusal.malformed":
    "Não foi possível ler a imagem de login do plugin.",
  "settings.indexerLoginChallengeRefusal.kindUnsupported":
    "Este indexador pede um tipo de verificação de login que o Scryer não consegue mostrar.",
  "settings.indexerLoginChallengeRefusal.imageTypeUnsupported":
    "A imagem de login está em um formato que o Scryer não mostra.",
  "settings.indexerLoginChallengeRefusal.imageTooLarge":
    "A imagem de login é grande demais para ser mostrada.",
  "settings.advancedConfig": "Avançado",
  "settings.managedIndexerBadge": "Gerenciado",
  "settings.managedByIndexer": "Gerenciado por {{name}}",
  "settings.managedByParent": "Gerenciado pelo pai",
  "settings.managesIndexerCount": "Gerencia {{count}} indexadores",
  "settings.managedIndexerReadOnly":
    "Indexadores gerenciados são controlados pela sincronização do pai e não podem ser editados diretamente.",
  "settings.indexerRateLimits": "Limites de taxa",
  "settings.indexerDownloadClient": "Cliente de download",
  "settings.indexerDownloadClientLabel": "Cliente de download de {{name}}",
  "settings.indexerDownloadClientAutomatic": "Automático",
  "settings.indexerDownloadClientLoading": "Carregando clientes de download…",
  "settings.indexerDownloadClientLoadRetry":
    "Tentar carregar os clientes de download novamente",
  "settings.indexerDownloadClientCatalogStale":
    "As opções de cliente de download podem estar desatualizadas.",
  "settings.indexerDownloadClientSelectionInvalid":
    "Escolha Automático ou um cliente de download compatível com este indexador.",
  "settings.indexerDownloadClientNotApplicable": "Não se aplica",
  "settings.indexerDownloadClientDisabled": "Desativado",
  "settings.indexerDownloadClientDisabledWarning":
    "{{name}} está desativado. As capturas falharão até que ele seja ativado.",
  "settings.indexerDownloadClientChooseAutomatic": "Escolher Automático",
  "settings.indexerDownloadClientInvalidOption": "Inválido: {{name}}",
  "settings.indexerDownloadClientInvalidMissing":
    "O cliente de download mapeado não existe mais. Escolha um cliente válido ou Automático.",
  "settings.indexerDownloadClientInvalidIncompatible":
    "O cliente de download mapeado é incompatível com este indexador.",
  "settings.indexerDownloadClientInvalidUnavailable":
    "O cliente de download mapeado está indisponível. Escolha um cliente válido ou Automático.",
  "settings.downloadClientDeleteConfirmDescription":
    "Excluir {{name}}? Todos os indexadores mapeados para ele voltarão para Automático.",
  "settings.mfa": "MFA",
  "settings.passkey": "Passkey",
  "settings.setUp": "Configurado",
  "settings.notSetUp": "Não configurado",
  "settings.resetMfa": "Redefinir fatores de autenticação",
  "settings.resetMfaConfirm":
    "Redefinir os fatores de autenticação de {{name}}? Todas as sessões ativas e os fatores de autenticação registrados serão revogados. A pessoa precisará das credenciais principais novamente. Se a política de login exigir MFA, ela precisará cadastrar uma nova passkey ou um novo autenticador; caso contrário, o próximo login com senha funcionará sem cadastro.",
  "settings.loginEnabled": "Login ativado",
  "settings.loginDisabled": "Login desativado",
  "settings.accountOrigin.scryer": "Conta do Scryer",
  "settings.accountOrigin.mediaServerLogin":
    "Criada pelo login do {{provider}}",
  "settings.accountOrigin.mediaServerLoginUnknown":
    "Criada pelo login do servidor de mídia",
  "settings.linkedMediaServer": "Vinculada ao {{provider}}",
  "settings.enableLogin": "Ativar login",
  "settings.disableLogin": "Desativar login",
  "settings.disableLoginConfirm":
    "Desativar o login de {{name}}? As credenciais e os fatores serão mantidos, mas as sessões existentes serão revogadas.",
  "settings.rules": "Regras personalizadas",
  "settings.noRulesFound": "Nenhuma regra personalizada configurada.",
  "settings.trashPacksTitle": "Pacotes de idioma TRaSH Guides",
  "settings.trashPacksHelp":
    "Pacotes somente de pontuação derivados dos TRaSH Guides. Selecione um pacote para aplicar sua política de idioma predefinida.",
  "settings.trashPackFrenchConflict":
    "“{{name}}” já está ativado. Desative-o antes de ativar outro pacote francês.",
  "settings.ruleCreate": "Criar regra",
  "settings.ruleCreateNew": "Criar nova regra",
  "settings.ruleCopyAsCustom": "Copiar como regra personalizada",
  "settings.ruleUpdate": "Atualizar regra",
  "settings.ruleApplyTemplate": "Aplicar modelo",
  "settings.ruleConfirmDiscardTitle": "Descartar as edições atuais da regra?",
  "settings.ruleConfirmDiscardDescription":
    "As edições atuais da regra serão perdidas.",
  "settings.ruleDescription": "Descrição",
  "settings.ruleRegoSource": "Código Rego",
  "settings.ruleAppliedFacets": "Tipos aplicados",
  "settings.ruleAppliedFacetsHelp":
    "Deixe vazio para aplicar a todos os tipos de mídia.",
  "settings.ruleValidating": "Validando…",
  "settings.ruleValid": "A regra é válida.",
  "settings.ruleValidationRequired": "Nome e código Rego são obrigatórios.",
  "settings.ruleLibrary": "Biblioteca de regras",
  "settings.ruleLibraryDescription":
    "Regras prontas que você pode adicionar com um clique. Selecione um modelo para preencher o editor.",
  "settings.ruleLibraryAll": "Todas",
  "settings.scoringNavRules": "Regras",
  "settings.scoringNavCommunity": "Comunidade",
  "settings.communityRulePacks": "Pacotes de regras disponíveis",
  "settings.communityRulePacksAllInstalled":
    "Todos os pacotes de regras da comunidade já estão instalados.",
  "settings.rulePackAuthor": "Autor",
  "settings.rulePackInstall": "Instalar",
  "settings.rulePackInstalling": "Instalando…",
  "settings.rulePackTagFilter": "Filtro de tags",
  "settings.rulePackTagFilterAll": "Todos os títulos",
  "settings.ruleLibraryCommunityEmpty":
    "Nenhum pacote de regras da comunidade disponível. Atualize o registro do plugin para verificar novos pacotes.",
  "settings.arrImportAction": "Importar do Arr",
  "settings.ruleAiPrompt": "Prompt de IA",
  "settings.ruleAiPromptTitle": "Criar uma regra com IA",
  "settings.ruleAiPromptDescription":
    "Descreva o resultado desejado e copie o prompt para um assistente de IA.",
  "settings.ruleAiPromptOutcome": "Resultado desejado",
  "settings.ruleAiPromptOutcomePlaceholder":
    "Por exemplo: dê 100 pontos a lançamentos com áudio em japonês.",
  "settings.ruleAiPromptCopy": "Copiar prompt",
  "settings.ruleAiPromptCopied": "Copiado",
  "settings.arrImportTitle": "Importar formatos personalizados do Arr",
  "settings.arrImportSource": "Aplicativo de origem",
  "settings.arrImportJson": "JSON de formatos personalizados",
  "settings.arrImportJsonPlaceholder":
    "Cole um formato personalizado ou um array de formatos personalizados.",
  "settings.arrImportReviewAction": "Revisar formatos",
  "settings.arrImportReview":
    "{{count}} formato(s) personalizado(s) pronto(s) para traduzir",
  "settings.arrImportNoFormats":
    "Nenhum formato personalizado válido foi encontrado neste JSON.",
  "settings.arrImportInvalidJson":
    "Cole um JSON válido exportado pelo Sonarr ou Radarr.",
  "settings.arrImportRefusalTooLarge":
    "Cole no máximo {{maxBytes}} bytes de JSON.",
  "settings.arrImportRefusalEmpty": "Cole pelo menos um formato personalizado.",
  "settings.arrImportRefusalTooMany":
    "Cole no máximo {{maxFormats}} formatos personalizados de uma vez.",
  "settings.arrImportReviewFailed":
    "Não foi possível revisar estes formatos personalizados.",
  "settings.arrImportScore": "Pontuação",
  "settings.arrImportScoreRequired":
    "Informe uma pontuação inteira para {{name}} antes de traduzir.",
  "settings.arrImportSuggestedScore": "Pontuação sugerida: {{score}}.",
  "settings.arrImportUseSuggestion": "Usar sugestão",
  "settings.arrImportScoreReasonExported":
    "Usa a pontuação incluída na exportação.",
  "settings.arrImportScoreReasonDefault":
    "Usa a pontuação padrão da exportação; outras opções de perfil estão disponíveis abaixo.",
  "settings.arrImportScoreReasonPreference":
    "O nome do formato expressa uma preferência.",
  "settings.arrImportScoreReasonPenalty":
    "O nome do formato identifica algo indesejado.",
  "settings.arrImportScoreReasonExtras":
    "O formato parece identificar extras ou amostras.",
  "settings.arrImportAmbiguousScore":
    "Este formato tem mais de uma pontuação sugerida. Escolha a pontuação que deseja aplicar.",
  "settings.arrImportTranslate": "Traduzir para Rego",
  "settings.arrImportTranslationFailed":
    "A tradução falhou. O JSON colado ainda está disponível para revisar ou tentar novamente.",
  "settings.arrImportResultSummary":
    "{{translated}} traduzidos; {{disabled}} desativados para correção manual.",
  "settings.arrImportDraftName": "Formatos personalizados importados do Arr",
  "settings.arrImportDraftDescription":
    "Importado de JSON de formatos personalizados do Arr.",
  "settings.arrImportDiagnostics": "Notas da tradução",
  "settings.arrImportApply": "Usar o rascunho importado",
  "settings.arrImportDialogDescription":
    "Importa formatos personalizados do Sonarr ou do Radarr como regras de pontuação.",
  "settings.arrImportTabConnect": "Conectar",
  "settings.arrImportTabPaste": "Colar JSON",
  "settings.arrImportBaseUrl": "URL base",
  "settings.arrImportApiKey": "Chave de API",
  "settings.arrImportStart": "Iniciar importação",
  "settings.arrImportStartAnother": "Importar novamente",
  "settings.arrImportRunning": "Importando formatos personalizados…",
  "settings.arrImportRunFailed":
    "A importação parou antes de conseguir salvar alguma regra.",
  "settings.arrImportCounts":
    "{{total}} formatos personalizados: {{saved}} salvos, {{review}} para revisar, {{skipped}} ignorados, {{failed}} com falha",
  "settings.arrImportStateSaved": "Salvo, desativado",
  "settings.arrImportStateNeedsReview": "Salvo, desativado, precisa de revisão",
  "settings.arrImportStateSavedFailedTranslation": "Salvo sem tradução",
  "settings.arrImportStateSkipped": "Já existe, ignorado",
  "settings.arrImportStatePending": "Pendente",
  "settings.arrImportStateFailed": "Não importado",
  "settings.arrImportUnmatchedProfiles":
    "Perfis de qualidade sem perfil do Scryer com o mesmo nome: {{names}}",
  "settings.arrImportDuplicateProfiles":
    "Nomes de perfil de qualidade que a origem repete com pontuações diferentes: {{names}}",
  "settings.arrImportDiagnosticAt": "{{message}} ({{location}})",
  "settings.maintainerrImportAction": "Migrar do Maintainerr",
  "settings.maintainerrImportTitle": "Migrar do Maintainerr",
  "settings.maintainerrImportDescription":
    "O Scryer lê os grupos de regras de um Maintainerr em execução e salva cada um como uma regra de ciclo de vida.",
  "settings.maintainerrImportBaseUrl": "URL do Maintainerr",
  "settings.maintainerrImportStart": "Iniciar importação",
  "settings.maintainerrImportStartAnother": "Importar novamente",
  "settings.maintainerrImportRunning": "Importando grupos de regras…",
  "settings.maintainerrImportRunningCount":
    "Importando grupos de regras… {{done}} de {{total}}",
  "settings.maintainerrImportRunFailed":
    "A importação parou antes que todos os grupos de regras fossem salvos.",
  "settings.maintainerrImportCounts":
    "{{total}} grupo(s) de regras: {{saved}} salvos, {{untranslated}} salvos sem tradução, {{skipped}} ignorados, {{failed}} não importados",
  "settings.maintainerrImportStateSaved": "Salvo, desativado",
  "settings.maintainerrImportStateSavedFailedTranslation":
    "Salvo sem tradução, desativado",
  "settings.maintainerrImportStateSkipped": "Já existe, ignorado",
  "settings.maintainerrImportStatePending": "Pendente",
  "settings.maintainerrImportStateFailed": "Não importado",
  "settings.maintainerrImportSeverityError": "Não traduzido",
  "settings.maintainerrImportSeverityWarning": "Verificar",
  "settings.maintainerrImportDiagnostic": "{{severity}}: {{message}}",
  "settings.maintainerrImportDiagnosticAtRule":
    "{{severity}}: {{message}} (regra {{rule}})",
  "settings.maintainerrImportCode.groupInvalid":
    "As regras do grupo, da forma como o Maintainerr as combina, nunca podem corresponder.",
  "settings.maintainerrImportCode.groupRulesDisabled":
    "O grupo não usa regras.",
  "settings.maintainerrImportCode.groupRulesEmpty": "O grupo não tem regras.",
  "settings.maintainerrImportCode.groupRulesTooMany":
    "O grupo tem mais regras do que cabem em uma regra de ciclo de vida.",
  "settings.maintainerrImportCode.groupMediaTypeUnsupported":
    "O tipo de mídia do grupo não é um com o qual o Scryer trabalha.",
  "settings.maintainerrImportCode.ruleInvalid": "Uma regra está malformada.",
  "settings.maintainerrImportCode.ruleSecondValueMissing":
    "Uma regra compara com outra propriedade que está ausente.",
  "settings.maintainerrImportCode.ruleUsernameMissing":
    "Uma regra por usuário não indica nenhum usuário.",
  "settings.maintainerrImportCode.applicationUnknown":
    "Uma regra lê um aplicativo que o Maintainerr não lista, geralmente um ao qual ele não está conectado.",
  "settings.maintainerrImportCode.propertyUnknown":
    "Uma regra lê uma propriedade que o Maintainerr não lista.",
  "settings.maintainerrImportCode.propertyUnmapped":
    "Uma regra lê uma propriedade para a qual o Scryer não tem dado correspondente.",
  "settings.maintainerrImportCode.propertyCollectionUnsupported":
    "Uma regra lê coleções, playlists ou rótulos do servidor de mídia.",
  "settings.maintainerrImportCode.propertyLevelUnsupported":
    "Uma regra lê uma propriedade que o Scryer tem somente para outro tipo de mídia.",
  "settings.maintainerrImportCode.comparatorUnsupported":
    "A comparação de uma regra não pode ser expressa com exatidão no Scryer.",
  "settings.maintainerrImportCode.comparatorDateEqualityUnsupported":
    "Uma regra compara datas por igualdade, o que depende do fuso horário do Maintainerr.",
  "settings.maintainerrImportCode.comparatorPartialListWidens":
    "Uma regra lê uma lista que o Scryer tem só em parte, de um jeito que poderia corresponder a títulos que o Maintainerr não corresponderia.",
  "settings.maintainerrImportCode.comparatorAbsenceWidens":
    "Uma regra corresponde à ausência de um valor, que pode faltar no Scryer onde o Maintainerr o tem.",
  "settings.maintainerrImportCode.comparatorDateDriftWidens":
    "Uma regra compara uma data que o Scryer pode registrar de forma diferente do Maintainerr, em uma direção que poderia corresponder a títulos que o Maintainerr não corresponderia.",
  "settings.maintainerrImportCode.usernameUnknownWidens":
    "Uma regra indica um usuário que não corresponde a nenhum usuário do Scryer, e corresponderia a todo título sem reproduções dele.",
  "settings.maintainerrImportCode.scopeAllLibraries":
    "O grupo se aplica a uma biblioteca do servidor de mídia no Maintainerr; a regra importada se aplica a todas as bibliotecas do Scryer.",
  "settings.maintainerrImportCode.customValueInvalid":
    "O valor de uma regra não pode ser lido da forma como o Maintainerr o lê.",
  "settings.maintainerrImportCode.actionMissing": "O grupo não tem ação.",
  "settings.maintainerrImportCode.actionUnsupported":
    "A ação do grupo não tem equivalente no Scryer para o tipo de mídia dele.",
  "settings.maintainerrImportCode.qualityProfileUnresolved":
    "O perfil de qualidade do grupo não está entre os listados pelo Sonarr ou pelo Radarr.",
  "settings.maintainerrImportCode.qualityProfileNotInScryer":
    "Nenhum perfil de qualidade do Scryer tem o nome do perfil de qualidade do grupo.",
  "settings.maintainerrImportCode.sourceTooLarge":
    "A regra traduzida é maior do que uma regra de ciclo de vida pode ser.",
  "settings.maintainerrImportCode.sourceInvalid":
    "A regra traduzida não passou na validação de regras de ciclo de vida.",
  "settings.maintainerrImportCode.usernameUnknown":
    "Uma regra indica um usuário que não corresponde a nenhum usuário do Scryer, então não corresponde a nada para esse usuário.",
  "settings.maintainerrImportCode.factApproximate":
    "Uma regra lê um dado do Scryer que difere um pouco do dado do Maintainerr.",
  "settings.maintainerrImportCode.actionApproximate":
    "A ação do grupo corresponde a ações do Scryer que diferem um pouco das do Maintainerr.",
  "settings.arrImportDiagnosticAtCondition":
    "{{message}} (condição {{number}})",
  "settings.refTitle": "Referência do contexto de entrada",
  "settings.refSubtitle":
    "Clique para expandir a referência completa de todos os campos disponíveis para suas regras Rego.",
  "settings.refIntro":
    "Toda regra recebe um objeto input com cinco documentos de nível superior. Seu código Rego os acessa por input.release, input.profile, input.context, input.builtin_score e input.file. input.file é null quando um resultado de indexador é pontuado, e é preenchido sempre que o próprio arquivo foi analisado: na verificação de importação após o download e quando um arquivo que já está na biblioteca é pontuado novamente.",
  "settings.refColField": "Campo",
  "settings.refColType": "Tipo",
  "settings.refColDescription": "Descrição",
  "settings.refColFunction": "Função",
  "settings.refColReturns": "Retorna",
  "settings.refSectionRelease": "— Metadados do lançamento extraídos",
  "settings.refReleaseRawTitle":
    "Título original do lançamento no indexador, sem análise",
  "settings.refReleaseQuality":
    "Nível de qualidade detectado, em minúsculas (ex.: 2160p, 1080p, 720p)",
  "settings.refReleaseSource":
    "Origem da mídia extraída do nome (ex.: WEB-DL, WEBRip, BluRay, HDTV). scryer.normalize_source dá a forma em maiúsculas (WEBDL, WEBRIP, BLURAY)",
  "settings.refReleaseVideoCodec": "Codec de vídeo (ex.: H.265, H.264, AV1)",
  "settings.refReleaseAudio":
    "Codec de áudio principal (ex.: DDP, AAC, TRUEHD, DTSMA)",
  "settings.refReleaseAudioCodecs":
    "Todos os codecs de áudio detectados, como array",
  "settings.refReleaseNormalizedTokens":
    "Tokens normalizados e ordenados produzidos pelo analisador de lançamentos",
  "settings.refReleaseAudioChannels":
    "Configuração de canais de áudio (ex.: 5.1, 7.1, 2.0)",
  "settings.refReleaseLangsAudio":
    "Códigos ISO 639-3 de idioma de áudio (ex.: eng, jpn). Inclui os idiomas informados pela listagem do indexador, congelados quando o lançamento foi capturado, e os idiomas que o Scryer infere: um marcador dual-audio ou MULTi adiciona o idioma original do título (e eng quando nenhum idioma é indicado), e um lançamento sem rótulo adiciona o idioma original quando o perfil exige idiomas de áudio. Arquivos verificados, adotados ou importados antes de os instantâneos de listagem serem mantidos contribuem somente com o que o nome e o arquivo mostram",
  "settings.refReleaseIndexerLanguages":
    "Códigos ISO 639-3 de idioma de áudio informados pela própria listagem do indexador, congelados quando o lançamento foi capturado. Nunca inferidos do nome ou do título; vazio quando o indexador não informou nada",
  "settings.refReleaseLangsSub": "Códigos ISO 639-3 de idioma de legenda",
  "settings.refReleaseIsDualAudio":
    "Verdadeiro quando o nome do lançamento tem um marcador dual-audio",
  "settings.refReleaseIsAtmos": "Verdadeiro quando há áudio Dolby Atmos",
  "settings.refReleaseIsDV":
    "Verdadeiro quando metadados Dolby Vision são detectados",
  "settings.refReleaseHasHdrFallback":
    "Verdadeiro quando o analisador de lançamentos detecta uma camada HDR de fallback",
  "settings.refReleaseDetectedHdr":
    "Verdadeiro quando HDR é detectado (não DV)",
  "settings.refReleaseIsRemux":
    "Verdadeiro para remux completo (sem transcodificação)",
  "settings.refReleaseIsBdDisk": "Verdadeiro para origem em disco Blu-ray",
  "settings.refReleaseStereoscopy":
    "Apresentação declarada pelo nome do lançamento; null significa desconhecida",
  "settings.refSectionStereoscopy": "— Apresentação estereoscópica",
  "settings.refStereoPresentation":
    "two_d, three_d ou mixed_2d_3d; são declarações do nome, não propriedades verificadas do fluxo",
  "settings.refStereoLayout":
    "side_by_side, top_bottom, frame_sequential, row_interleaved, column_interleaved, checkerboard ou anaglyph; null quando não especificado, conflitante ou misto",
  "settings.refStereoSampling":
    "half ou full para lado a lado ou acima/abaixo; null quando desconhecido",
  "settings.refStereoEncoding":
    "mvc quando corroborado explicitamente por um marcador 3D; null quando desconhecido",
  "settings.refReleaseStereoscopyTokens":
    "Tokens estéreo canônicos: stereo:two_d, stereo:three_d, stereo:mixed_2d_3d, stereo:has_3d, stereo:layout:<layout>, stereo:sampling:half/full, stereo:encoding:mvc e stereo:<field>_conflict. Vazio significa desconhecido. Os normalized_tokens brutos mantêm o significado original.",
  "settings.refReleaseRevision":
    "Revisão numérica do lançamento: 0 para o original, 1 para PROPER/REPACK/RERIP, 2 para REPACK2 e assim por diante",
  "settings.refReleaseIsProper":
    "Verdadeiro quando o lançamento está marcado como Proper",
  "settings.refReleaseIsRepack":
    "Verdadeiro quando o lançamento está marcado como Repack",
  "settings.refReleaseIsAiEnhanced":
    "Verdadeiro quando o analisador detectou um marcador de encode aprimorado por IA",
  "settings.refReleaseIsHardcodedSubs":
    "Verdadeiro quando legendas embutidas na imagem são detectadas no nome do lançamento",
  "settings.refReleaseIsPasswordProtected":
    "Verdadeiro quando a listagem do indexador marcou o lançamento como protegido por senha. Um dado da listagem do indexador congelado quando o lançamento foi capturado; null quando o indexador não informou, e null para arquivos verificados, adotados ou importados antes de os instantâneos de listagem serem mantidos",
  "settings.refReleaseIsHdr10Plus":
    "Verdadeiro quando HDR10+ é detectado nos metadados do lançamento",
  "settings.refReleaseIsHlg":
    "Verdadeiro quando HLG é detectado nos metadados do lançamento",
  "settings.refReleaseIs10Bit":
    "Verdadeiro quando vídeo de 10 bits é detectado nos metadados do lançamento",
  "settings.refReleaseIsUncensored":
    "Verdadeiro quando o lançamento está marcado como sem censura",
  "settings.refReleaseIsDubsOnly":
    "Verdadeiro quando o lançamento está marcado como somente dublado",
  "settings.refReleaseHasReleaseGroup":
    "Verdadeiro quando um grupo de lançamento não vazio foi extraído",
  "settings.refReleaseIsObfuscated":
    "Verdadeiro quando o nome do lançamento parece ofuscado",
  "settings.refReleaseIsRetagged":
    "Verdadeiro quando o nome do lançamento parece remarcado ou republicado",
  "settings.refReleaseStreamingService":
    "Tag de serviço de streaming detectada, se houver",
  "settings.refReleaseEdition":
    "Tag de edição, como extended, IMAX ou criterion",
  "settings.refReleaseAnimeVersion":
    "Número de versão de anime, como v2 ou v3, quando houver",
  "settings.refReleaseEpisodeReleaseType":
    "Tipo de empacotamento de episódios, como single_episode, multi_episode, season_pack ou unknown",
  "settings.refReleaseIsSeasonPack":
    "Verdadeiro quando o lançamento parece conter um pacote de temporada completo ou parcial",
  "settings.refReleaseIsMultiEpisode":
    "Verdadeiro quando o lançamento parece conter vários episódios",
  "settings.refReleaseGroup": "Nome do grupo de lançamento ou de quem enviou",
  "settings.refReleaseYear": "Ano de lançamento",
  "settings.refReleaseParseConf":
    "Pontuação de confiança da análise (0.0 a 1.0)",
  "settings.refReleaseSizeBytes":
    "Tamanho do arquivo em bytes (use scryer.size_gib() para converter)",
  "settings.refReleaseAgeDays":
    "Dias inteiros entre o horário de publicação no indexador e o momento em que o lançamento foi capturado. Um dado da listagem do indexador congelado na captura: a idade na captura, que não muda depois. Um lançamento ainda não capturado tem a idade calculada agora. Null quando o horário de publicação é desconhecido, e null para arquivos verificados, adotados ou importados antes de os instantâneos de listagem serem mantidos",
  "settings.refReleaseThumbsUp":
    "Votos positivos no indexador. Um dado da listagem do indexador congelado quando o lançamento foi capturado; null quando o indexador não informou votos, e null para arquivos verificados, adotados ou importados antes de os instantâneos de listagem serem mantidos",
  "settings.refReleaseThumbsDown":
    "Votos negativos no indexador. Um dado da listagem do indexador congelado quando o lançamento foi capturado; null quando o indexador não informou votos, e null para arquivos verificados, adotados ou importados antes de os instantâneos de listagem serem mantidos",
  "settings.refReleaseExtra":
    "Atributos de listagem específicos do indexador (valores simples e listas de valores), legíveis como input.release.extra.<key>. Dados da listagem do indexador congelados quando o lançamento foi capturado; um objeto vazio para arquivos verificados, adotados ou importados antes de os instantâneos de listagem serem mantidos, então toda consulta input.release.extra.<key> é undefined (não null) e uma comparação como == null não corresponde",
  "settings.refReleaseProtocol":
    "Protocolo de download: usenet, torrent ou http; null quando desconhecido. Congelado a partir da listagem para a importação e para pontuações posteriores. Arquivos históricos continuam desconhecidos, a menos que a listagem deles tenha mantido os metadados de protocolo.",
  "settings.ruleTestListingProtocol": "Protocolo de download",
  "settings.ruleTestModeLabel": "O que testar",
  "settings.ruleTestModeRelease": "Nome do lançamento",
  "settings.ruleTestModeStoredFile": "Testar um arquivo armazenado",
  "settings.ruleTestStoredFile": "Arquivo armazenado",
  "settings.ruleTestStoredFileHelp":
    "Pontuado com o tamanho do próprio arquivo e os dados da listagem do indexador congelados quando ele foi capturado.",
  "settings.ruleTestStoredFileSelectTitle":
    "Selecione primeiro um título da biblioteca",
  "settings.ruleTestStoredFileLoading": "Carregando arquivos…",
  "settings.ruleTestStoredFilePlaceholder": "Selecione um arquivo",
  "settings.ruleTestStoredFileNone":
    "Nenhum arquivo para este título ou episódio",
  "settings.ruleTestStoredFileFilter": "Filtrar arquivos",
  "settings.ruleTestStoredFileLoadFailed":
    "Não foi possível carregar os arquivos deste título.",
  "settings.ruleTestListingFacts": "Dados da listagem",
  "settings.ruleTestListingFactsHelp":
    "Dados opcionais da listagem do indexador. Tudo o que ficar vazio é desconhecido (null) para as regras. A idade do lançamento é calculada do horário de publicação até agora.",
  "settings.ruleTestListingPublishedAt": "Publicado em",
  "settings.ruleTestListingPublishedAtPlaceholder":
    "2024-01-31, 2024-01-31T12:00:00Z ou Wed, 31 Jan 2024 12:00:00 +0000",
  "settings.ruleTestListingThumbsUp": "Votos positivos",
  "settings.ruleTestListingThumbsDown": "Votos negativos",
  "settings.ruleTestListingPasswordProtected": "Protegido por senha",
  "settings.ruleTestListingUnknown": "Desconhecido",
  "settings.ruleTestListingYes": "Sim",
  "settings.ruleTestListingNo": "Não",
  "settings.ruleTestListingIndexerLanguages":
    "Idiomas do indexador (separados por vírgula)",
  "settings.ruleTestListingExtra": "Atributos extras (objeto JSON)",
  "settings.ruleTestListingPublishedAtInvalid":
    "Publicado em deve ser uma data (2024-01-31), um horário RFC 3339 com segundos e fuso (2024-01-31T12:00:00Z) ou uma data RFC 2822 (Wed, 31 Jan 2024 12:00:00 +0000).",
  "settings.ruleTestListingVotesInvalid":
    "Os votos devem ser números inteiros iguais ou maiores que zero.",
  "settings.ruleTestListingExtraInvalid":
    "Os atributos extras devem ser um objeto JSON.",
  "settings.ruleTestResultRelease": "Lançamento pontuado",
  "settings.ruleTestResultListingUnknown":
    "Dados da listagem desconhecidos: este arquivo foi verificado, adotado ou importado antes de os instantâneos de listagem serem mantidos, então todo dado da listagem é null para as regras.",
  "settings.ruleTestResultAgeDays": "Idade (dias)",
  "settings.ruleTestResultAgeAtGrab": "{{days}} na captura",
  "settings.ruleTestResultCapturedAt": "Registrado",
  "settings.refSectionProfile": "— Configuração do perfil de qualidade ativo",
  "settings.refProfileId": "Identificador único do perfil",
  "settings.refProfileName": "Nome de exibição do perfil",
  "settings.refProfileMain":
    "Se este é o perfil de qualidade principal do título; false para um perfil de qualidade adicionado",
  "settings.refProfileQualityTiers":
    "Lista ordenada de níveis de qualidade aceitáveis",
  "settings.refProfileArchivalQuality":
    "Nível de qualidade mais alto considerado de arquivamento",
  "settings.refProfileAllowUnknown":
    "Se qualidades não reconhecidas são aceitas",
  "settings.refProfileSourceAllow":
    "Origens permitidas (vazio significa todas permitidas)",
  "settings.refProfileSourceBlock": "Origens bloqueadas",
  "settings.refProfileVCodecAllow":
    "Codecs de vídeo permitidos (vazio significa todos permitidos)",
  "settings.refProfileVCodecBlock": "Codecs de vídeo bloqueados",
  "settings.refProfileACodecAllow":
    "Codecs de áudio permitidos (vazio significa todos permitidos)",
  "settings.refProfileACodecBlock": "Codecs de áudio bloqueados",
  "settings.refProfileAtmosPreferred":
    "O perfil prefere Dolby Atmos quando disponível",
  "settings.refProfileDVAllowed": "Lançamentos Dolby Vision são aceitos",
  "settings.refProfileHdrAllowed": "Lançamentos HDR são aceitos",
  "settings.refProfilePreferRemux":
    "O perfil prefere lançamentos remux completos",
  "settings.refProfileAllowBdDisk": "Origens em disco Blu-ray são aceitas",
  "settings.refProfileAllowUpgrades":
    "Atualizar arquivos existentes é permitido",
  "settings.refProfilePreferDualAudio":
    "O perfil prefere lançamentos dual-audio",
  "settings.refProfileRequiredLangs":
    "Idiomas de áudio obrigatórios (códigos ISO 639-3)",
  "settings.refProfileScoringPersona":
    "Persona resolvida: balanced, audiophile, efficient ou compatible",
  "settings.refProfileScoringOverrides":
    "Escolhas explícitas do perfil; null mantém o padrão da persona",
  "settings.refSectionScoringOverrides": "— Substituições de pontuação",
  "settings.refOverrideX265":
    "Permitir HEVC fora de 4K; null herda o padrão da persona",
  "settings.refOverrideDolbyVision":
    "Rejeitar Dolby Vision sem fallback; null herda o padrão da persona",
  "settings.refOverrideCompact":
    "Preferir encodes compactos; null herda o padrão da persona",
  "settings.refOverrideLossless":
    "Preferir áudio sem perdas; null herda o padrão da persona",
  "settings.refOverrideUpscaled":
    "Penalizar lançamentos com upscale; null herda o padrão da persona",
  "settings.refCtxCoverageTotalRuntime":
    "Duração combinada em minutos do que o lançamento abrange, quando conhecida",
  "settings.refCtxCoverageMemberRuntime":
    "Duração em minutos de um membro abrangido, quando conhecida",
  "settings.refCtxCoverageMemberCount":
    "Número de membros abrangidos, quando conhecido",
  "settings.refSectionContext": "— Contexto do título e da busca",
  "settings.refCtxTitleId":
    "ID interno do título no Scryer quando um título concreto já é conhecido",
  "settings.refCtxLibraryName":
    "Nome da biblioteca resolvida quando a avaliação se limita a uma biblioteca específica",
  "settings.refCtxMediaType":
    "Tipo de mídia avaliado, normalmente movie, series ou anime",
  "settings.refCtxCategory":
    "Dica de categoria usada na pontuação e na avaliação de regras",
  "settings.refCtxOriginalLanguage":
    "Idioma original normalizado do título, quando os metadados o fornecem",
  "settings.refCtxOriginalCountry":
    "País original normalizado do título, quando os metadados o fornecem",
  "settings.refCtxInferredOriginalAudioLanguage":
    "Idioma de áudio original normalizado inferido para lançamentos sem rótulo",
  "settings.refCtxTags":
    "Tags definidas pelo usuário no título, em minúsculas, do registro de tags que um administrador mantém em Configurações; entradas reservadas de configurações scryer: são excluídas",
  "settings.refCtxHasExisting":
    "Verdadeiro quando um arquivo já ocupa este espaço. Definido somente na verificação de importação após o download; sempre falso quando um resultado de indexador é pontuado",
  "settings.refCtxExistingScore":
    "Pontuação completa do arquivo que já ocupa o espaço, incluindo regras. Definida somente na verificação de importação após o download; null nos demais casos",
  "settings.refCtxSearchMode":
    "Onde a pontuação é usada: canonical (busca, captura e pontuação da biblioteca) ou post_download (a verificação de importação do arquivo baixado)",
  "settings.refCtxRuntimeMin":
    "Duração em minutos do que está sendo pontuado; somada entre episódios para um lançamento de vários episódios ou de temporada",
  "settings.refCtxIsAnime":
    "Verdadeiro quando o título está categorizado como anime",
  "settings.refCtxIsFiller":
    "Verdadeiro quando o episódio está marcado como filler",
  "settings.refSectionBuiltinScore":
    "— Resultados do mecanismo de pontuação embutido",
  "settings.refBuiltinTotal":
    "Pontuação total do mecanismo de pontuação embutido. Quando existem regras de base, as regras posteriores veem aqui o subtotal da base, e uma regra de base vê 0",
  "settings.refBuiltinBlocked":
    "Verdadeiro quando as regras embutidas bloquearam este lançamento",
  "settings.refBuiltinCodes":
    "Lista dos códigos de pontuação aplicados (ex.: quality_resolution_1080p). Quando existem regras de base, os códigos delas são incluídos",
  "settings.refSectionFile":
    "— Metadados do arquivo analisado (null quando um resultado de indexador é pontuado)",
  "settings.refFileVideoCodec":
    "Codec de vídeo verificado pela análise de mídia",
  "settings.refFileVideoWidth": "Largura de vídeo verificada em pixels",
  "settings.refFileVideoHeight": "Altura de vídeo verificada em pixels",
  "settings.refFileVideoBitrateKbps": "Bitrate de vídeo verificado em kbps",
  "settings.refFileVideoBitDepth": "Profundidade de bits de vídeo verificada",
  "settings.refFileVideoHdrFormat":
    "Formato HDR verificado, como Dolby Vision, HDR10, HDR10+ ou HLG",
  "settings.refFileDoviProfile":
    "Número do perfil Dolby Vision, quando presente",
  "settings.refFileDoviBlCompatId":
    "ID de compatibilidade da camada base Dolby Vision, quando presente",
  "settings.refFileVideoFrameRate":
    "Texto da taxa de quadros verificada pela análise de mídia",
  "settings.refFileVideoProfile":
    "Perfil de codec verificado, como Main 10 ou High",
  "settings.refFileAudioCodec": "Codec de áudio principal verificado",
  "settings.refFileAudioProfile":
    "Perfil de áudio principal verificado ou rótulo de extensão, como LC, Dolby TrueHD + Dolby Atmos ou DTS-HD MA + DTS:X IMAX",
  "settings.refFileAudioChannels":
    "Quantidade de canais de áudio principal verificada",
  "settings.refFileAudioBitrateKbps":
    "Bitrate de áudio principal verificado em kbps",
  "settings.refFileAudioLanguages":
    "Todos os idiomas de áudio detectados no arquivo real",
  "settings.refFileAudioStreams":
    "Detalhes por fluxo de áudio; veja input.file.audio_streams[] abaixo",
  "settings.refFileSubtitleLanguages":
    "Todos os idiomas de legenda detectados no arquivo real",
  "settings.refFileSubtitleCodecs":
    "Todos os codecs de legenda detectados no arquivo real",
  "settings.refFileSubtitleStreams":
    "Detalhes por fluxo de legenda; veja input.file.subtitle_streams[] abaixo",
  "settings.refFileHasMultiAudio":
    "Verdadeiro quando há vários fluxos de áudio no arquivo real",
  "settings.refFileDurationSeconds": "Duração verificada em segundos",
  "settings.refFileNumChapters":
    "Quantidade de capítulos verificada quando o contêiner expõe capítulos",
  "settings.refFileContainerFormat":
    "Formato de contêiner verificado, como matroska ou mp4",
  "settings.refSectionAudioStreams": "— Entradas aninhadas de fluxos de áudio",
  "settings.refAudioStreamCodec": "Codec de áudio do fluxo",
  "settings.refAudioStreamProfile":
    "Perfil de áudio verificado ou rótulo de extensão do fluxo",
  "settings.refAudioStreamChannels": "Quantidade de canais do fluxo",
  "settings.refAudioStreamLanguage": "Código de idioma do fluxo",
  "settings.refAudioStreamName":
    "Título da faixa de áudio do fluxo, se disponível",
  "settings.refAudioStreamBitrateKbps": "Bitrate do fluxo em kbps",
  "settings.refSectionSubtitleStreams":
    "— Entradas aninhadas de fluxos de legenda",
  "settings.refSubtitleStreamCodec": "Codec de legenda do fluxo",
  "settings.refSubtitleStreamLanguage": "Código de idioma do fluxo",
  "settings.refSubtitleStreamName":
    "Título da faixa de legenda do fluxo, se disponível",
  "settings.refSubtitleStreamForced":
    "Verdadeiro quando o fluxo de legenda está marcado como forçado",
  "settings.refSubtitleStreamDefault":
    "Verdadeiro quando o fluxo de legenda está marcado como padrão",
  "settings.refSectionBuiltins": "Funções personalizadas do Scryer",
  "settings.refBuiltinsIntro":
    "Estas funções auxiliares estão disponíveis nas suas regras Rego, além das funções embutidas principais do Rego, regex e time. Outros grupos de funções embutidas do OPA, como encoding, glob, semver, net e http, não estão disponíveis.",
  "settings.subtitles": "Legendas",
  "settings.subtitlesDescription":
    "Configure idiomas de legenda, limites de correspondência, comportamento de sincronização e conexões com provedores.",
  "settings.existingSubtitleProviders": "Provedores de legenda configurados",
  "settings.subtitleProviderType": "Provedor",
  "settings.subtitleProviderStatus": "Status",
  "settings.subtitleProviderFacets": "Tipos de conteúdo",
  "settings.subtitleProviderFacetsHelp":
    "O Scryer só busca neste provedor para os tipos de conteúdo selecionados. As recomendações do plugin definem esses padrões, mas não restringem suas escolhas.",
  "settings.subtitleProviderEmpty":
    "Nenhum provedor de legendas configurado ainda.",
  "settings.subtitleProviderCreate": "Adicionar provedor de legendas",
  "settings.subtitleProviderCreateNew": "Criar novo provedor de legendas",
  "settings.subtitleProviderEdit": "Editar provedor de legendas",
  "settings.subtitleProviderConfirmDiscardTitle":
    "Descartar as edições atuais do provedor de legendas?",
  "settings.subtitleProviderConfirmDiscardDescription":
    "As edições atuais do provedor de legendas serão perdidas.",
  "settings.subtitleProviderNamePlaceholder": "OpenSubtitles",
  "settings.subtitleProviderCreated": "Provedor de legendas criado.",
  "settings.subtitleProviderUpdated": "Provedor de legendas atualizado.",
  "settings.subtitleProviderDeleted": "{{name}} excluído.",
  "settings.subtitleProviderNoActivity": "Nenhuma atividade ainda",
  "settings.subtitleProviderDisabledUntil": "Desativado até {{time}}",
  "settings.subtitleProviderLastError": "Último erro {{time}}",
  "settings.subtitleProviderUnknownType":
    "Este tipo de provedor está instalado, mas o esquema de campos dele ainda não está disponível.",
  "settings.subtitleProviderSecretStored":
    "O valor armazenado é mantido, a menos que seja substituído",
  "settings.sub.languages": "Idiomas das Legendas",
  "settings.sub.languagePickerAriaLabel": "Selecione os idiomas das legendas",
  "settings.sub.languagePickerSelect": "Selecione os idiomas...",
  "settings.sub.languagePickerSearch": "Pesquisar idiomas...",
  "settings.sub.languagePickerEmpty": "Nenhum idioma encontrado",
  "settings.sub.languagePickerRemove": "Remover {{language}}",
  "settings.sub.hiPreference": "Deficientes auditivos",
  "settings.sub.forcedOnly": "Apenas legendas forçadas",
  "settings.sub.minScoreSeries": "Pontuação mínima para séries",
  "settings.sub.minScoreMovie": "Pontuação mínima para filmes",
  "settings.sub.minScoreHelp":
    "Legendas com pontuação abaixo deste valor são ignoradas. Séries exigem um limite mais alto porque a correspondência por episódio precisa ser exata.",
  "settings.sub.searchInterval": "Intervalo de pesquisa (horas)",
  "settings.sub.autoDownload": "Download automático na importação",
  "settings.sub.excludeAi": "Excluir legendas traduzidas por IA",
  "settings.sub.excludeMachine": "Excluir legendas traduzidas automaticamente",
  "settings.sub.syncEnabled":
    "Corrigir automaticamente o sincronismo das legendas",
  "settings.sub.syncEnabledHelp":
    "Usa análise de áudio para corrigir desvios de sincronismo em legendas baixadas.",
  "settings.sub.syncThresholdSeries":
    "Correção automática abaixo desta pontuação (série)",
  "settings.sub.syncThresholdMovie":
    "Correção automática abaixo desta pontuação (filmes)",
  "settings.sub.syncThresholdHelp":
    "Legendas com pontuação baixa têm maior probabilidade de apresentar problemas de tempo. As legendas acima dessa pontuação são consideradas oportunas.",
  "settings.sub.syncMaxOffset": "Correção máxima (segundos)",
  "settings.sub.syncMaxOffsetHelp":
    "Ignore alterações de tempo maiores que esse valor para evitar danificar uma legenda que provavelmente já está próxima o suficiente.",
  "settings.sub.syncPluginRequiredTitle":
    "Sincronização aprimorada de legendas necessária",
  "settings.sub.syncPluginRequiredDescription":
    "Instale {{plugin}} para liberar as configurações de correção automática de tempo.",
  "settings.sub.syncPluginLoadingCatalog":
    "Verificando o catálogo de plugins...",
  "settings.sub.syncPluginInstall": "Instalar plugin",
  "settings.sub.syncPluginInstalling": "Instalando...",
  "settings.sub.syncPluginUnavailable":
    "O Enhanced Subtitle Sync não está disponível no catálogo de plugins.",
  "settings.sub.syncPluginBlocked":
    "Não é possível instalar o Enhanced Subtitle Sync: {{reason}}",
  "settings.sub.syncPluginDisabled":
    "O Enhanced Subtitle Sync está instalado, mas desativado. Ative-o em Plugins para usar a correção de tempo.",
  "settings.sub.syncPluginInstalled": "{{plugin}} instalado",
  "settings.sub.syncPluginLoadFailed":
    "Não foi possível carregar o catálogo de plugins.",
  "settings.sub.syncPluginInstallFailed":
    "Não foi possível instalar {{plugin}}: {{error}}",
  "settings.postProcessing": "Pós-processamento",
  "settings.pp.title": "Scripts de pós-processamento",
  "settings.pp.description":
    'Os scripts são executados automaticamente após a importação da mídia. Os scripts de bloqueio são executados em ordem de prioridade. Scripts "disparar e esquecer" são executados em paralelo sem atrasar o pipeline de importação.',
  "settings.pp.noScripts": "Nenhum script de pós-processamento configurado.",
  "settings.pp.name": "Nome do roteiro",
  "settings.pp.namePlaceholder": "por exemplo Notificar Plex",
  "settings.pp.descriptionLabel": "Descrição",
  "settings.pp.descriptionPlaceholder": "O que esse script faz?",
  "settings.pp.scriptType": "Tipo de roteiro",
  "settings.pp.filePath": "Caminho do arquivo",
  "settings.pp.filePathHelp": "Caminho para um script executável no servidor.",
  "settings.pp.blocking": "Bloqueio",
  "settings.pp.fireAndForget": "Fogo e Esquecimento",
  "settings.pp.executionMode": "Modo de execução",
  "settings.pp.timeout": "Tempo limite (segundos)",
  "settings.pp.timeoutLabel": "Tempo limite",
  "settings.pp.priority": "Prioridade",
  "settings.pp.priorityHelp": "O número mais baixo é executado primeiro.",
  "settings.pp.facets": "Aplica-se a",
  "settings.pp.debug": "Capturar saída do script",
  "settings.pp.runHistory": "Histórico de execução",
  "settings.pp.noRuns": "Ainda não há execuções.",
  "settings.pp.outputNotCaptured":
    "Saída não capturada. Habilite o modo de depuração neste script para ver a saída.",
  "settings.pp.envHeading": "Variáveis ​​de ambiente",
  "settings.pp.envDescription":
    "Os scripts recebem um conteúdo JSON em SCRYER_METADATA, além das variáveis de conveniência mostradas abaixo. Os valores podem ser null quando o Scryer não os tem.",
  "settings.pp.created": "Roteiro criado.",
  "settings.pp.updated": "Roteiro atualizado.",
  "settings.pp.deleted": "Roteiro excluído.",
  "settings.pp.toggled": "Roteiro {{state}}.",
  "settings.pp.createNewScript": "Criar novo script",
  "settings.pp.confirmDiscardTitle":
    "Descartar as edições atuais do script de pós-processamento?",
  "settings.pp.confirmDiscardDescription":
    "As edições atuais do script de pós-processamento serão perdidas.",
  "settings.pp.inlineShellConfirmTitle": "Permitir script de shell embutido?",
  "settings.pp.inlineShellConfirmDescription":
    "Scripts de pós-processamento embutidos são executados pelo shell do servidor após as importações. Salve somente scripts que você revisou e nos quais confia.",
  "settings.pp.inlineShellConfirm": "Permitir shell embutido",
  "settings.plugins": "Plugins",
  "settings.scripts": "Scripts",
  "settings.pluginRuntimeMemoryEstimate":
    "Uso estimado de memória do runtime de plugins",
  "settings.pluginsRefresh": "Atualizar registro",
  "settings.pluginAutoUpdateEnabled":
    "Atualizar automaticamente os patches de plugins",
  "settings.pluginAutoUpdateEnabledHelp":
    "Quando ativado, a tarefa agendada “Plugin Catalog Refresh” (ou sua execução manual) atualiza os plugins oficiais para a versão de patch mais recente, por ex. 1.0.1 → 1.0.2, e instala builds otimizados da versão instalada quando houver algum disponível. As versões menores e maiores continuam sob controle do operador.",
  "settings.pluginsUpdateAll": "Atualizar todos",
  "settings.pluginsUpdatingAll": "Atualizando todos…",
  "settings.host": "Host",
  "settings.port": "Porta",
  "settings.baseUrl": "URL base",
  "settings.externalUrl": "URL externa",
  "settings.externalUrlHint":
    "URL acessada pelo navegador, usada nos links de reprodução do Jellyfin ou do Emby.",
  "label.watchIn": "Assistir no",
  "settings.pluginsInstalled": "Instalados",
  "settings.pluginsAvailable": "Disponíveis",
  "settings.pluginsNoInstalled": "Nenhum plugin instalado.",
  "settings.pluginsNoAvailable": "Nenhum plugin corresponde ao filtro atual.",
  "settings.pluginsNoPlugins":
    "Nenhum plugin encontrado. Atualize o registro para verificar a disponibilidade.",
  "settings.pluginAllCategories": "Todas as categorias",
  "settings.pluginCategoryIndexer": "Indexador",
  "settings.pluginCategoryUsenetIndexer": "Indexador Usenet",
  "settings.pluginCategoryTorrentIndexer": "Indexador Torrent",
  "settings.pluginCategoryDownloadClient": "Cliente de download",
  "settings.pluginCategoryArchiveExtractor": "Extração de arquivos",
  "settings.pluginCategoryNotification": "Notificação",
  "settings.pluginCategorySubtitleProvider": "Provedor de legendas",
  "settings.pluginOfficialOnly": "Apenas oficiais",
  "settings.pluginInstall": "Instalar",
  "settings.pluginInstalling": "Instalando…",
  "settings.pluginInstallDownloading": "Baixando",
  "settings.pluginInstallVerifying": "Verificando",
  "settings.pluginInstallInstalling": "Instalando",
  "settings.pluginUninstall": "Desinstalar",
  "settings.pluginRevertToBundled": "Reverter para o integrado",
  "settings.pluginRevert": "Reverter",
  "settings.pluginUninstallWarning":
    "Desinstalar este plugin exclui permanentemente todas as configurações dele. Para manter suas configurações, desative o plugin em vez disso.",
  "settings.pluginRevertToBundledWarning":
    "Isso remove a substituição baixada de '{{name}}' e volta para o plugin integrado.",
  "settings.pluginBuiltin": "Integrado",
  "settings.pluginInstalled": "Instalado",
  "settings.pluginOfficial": "Oficial",
  "settings.pluginVerifiedCommunity": "Comunidade verificada",
  "settings.pluginUnverified": "Não verificado",
  "settings.pluginOverride": "Substituição",
  "settings.pluginVersion": "v{{version}}",
  "settings.pluginUpdateAvailable": "Atualização: v{{version}}",
  "settings.pluginUpgrade": "Atualizar para v{{version}}",
  "settings.pluginOptimizedBuildAvailable": "Build otimizada disponível",
  "settings.pluginInstallOptimizedBuild": "Instalar build otimizada",
  "status.pluginInstalled": "Plugin '{{name}}' instalado.",
  "status.pluginInstallAlreadyInProgress":
    "O plugin '{{name}}' já está instalando ou atualizando.",
  "status.pluginInstallFailedWithReason":
    "Falha ao instalar o plugin '{{name}}': {{reason}}",
  "status.pluginRevertedToBundled":
    "O plugin '{{name}}' voltou para a versão integrada.",
  "status.pluginUninstalled": "Plugin '{{name}}' desinstalado.",
  "status.pluginUpgraded": "Plugin '{{name}}' atualizado para v{{version}}.",
  "status.pluginsUpgradeQueued":
    "Atualizações enfileiradas para {{count}} plugins.",
  "status.pluginAutoUpdateSettingsSaved":
    "Configuração de atualização automática de plugins salva.",
  "status.pluginToggled": "Plugin '{{name}}' {{state}}.",
  "status.catalogRefreshed": "Catálogo de plugins atualizado.",
  "form.indexerNamePlaceholder": "Meu indexador Newznab",
  "form.indexerRateLimitSeconds": "Mínimo de segundos entre consultas",
  "form.indexerRateLimitSecondsPlaceholder": "Sem atraso",
  "form.indexerRateLimitSecondsInvalid":
    "O mínimo de segundos entre consultas deve ser um número inteiro, ou vazio para nenhum atraso.",
  "form.indexerMaxQueriesPerMinute": "Máximo de consultas por minuto",
  "form.indexerMaxQueriesPerMinutePlaceholder": "Sem limite",
  "form.indexerMaxQueriesPerMinuteInvalid":
    "O máximo de consultas por minuto deve ser um número inteiro de pelo menos 1, ou vazio para nenhum limite.",
  "form.indexerMaxRequestsPerMonth": "Máximo de solicitações por mês",
  "form.indexerMaxGrabsPerMonth": "Máximo de capturas por mês",
  "form.indexerMonthlyLimitPlaceholder": "Sem limite",
  "form.indexerMonthlyLimitHelp":
    "Conta somente o tráfego observado por esta instância do Scryer. Uma captura é reservada antes de buscar o lançamento e continua contada se o resultado for incerto. Os limites são zerados às 00:00 UTC do primeiro dia de cada mês.",
  "form.indexerMaxRequestsPerMonthInvalid":
    "O máximo de solicitações por mês deve ser um número inteiro de pelo menos 1, ou vazio para nenhum limite.",
  "form.indexerMaxGrabsPerMonthInvalid":
    "O máximo de capturas por mês deve ser um número inteiro de pelo menos 1, ou vazio para nenhum limite.",
  "form.providerTypePlaceholder": "Tipo de provedor",
  "form.subtitleProviderValidation":
    "O nome e o tipo de provedor são obrigatórios.",
  "form.subtitleProviderFacetsRequired":
    "Selecione pelo menos um tipo de conteúdo. O Scryer nunca busca em um provedor que não tem nenhum.",
  "form.apiKeyInputPlaceholder": "chave da API",
  "form.apiKeyStoredPlaceholder": "armazenada (deixe em branco para manter)",
  "form.usernamePlaceholder": "nome de usuário",
  "form.passwordPlaceholder": "senha",
  "form.newPasswordPlaceholder": "nova senha",
  "form.indexerValidation":
    "Nome, tipo de provedor e URL base são obrigatórios.",
  "qualityProfile.noProfilesFound": "Nenhum perfil encontrado.",
  "qualityProfile.createNewProfile": "Criar novo perfil de qualidade",
  "qualityProfile.editProfile": "Editar perfil de qualidade",
  "qualityProfile.confirmDiscardTitle":
    "Descartar as edições atuais do perfil de qualidade?",
  "qualityProfile.confirmDiscardDescription":
    "As edições atuais do perfil de qualidade serão perdidas.",
  "qualityProfile.profileNameLabel": "Nome do perfil",
  "qualityProfile.qualityTiersAndArchival":
    "Níveis de qualidade e qualidade de arquivo",
  "qualityProfile.qualityPreference": "Preferência de qualidade",
  "qualityProfile.noQualityTiersSelected":
    "Nenhum nível de qualidade selecionado.",
  "qualityProfile.removeQualityTier": "Remover nível de qualidade {{value}}",
  "qualityProfile.addQualityTier": "Adicionar {{value}} à seleção",
  "qualityProfile.availableQualityTiers": "Níveis de qualidade disponíveis",
  "qualityProfile.allQualityTiersSelected":
    "Todos os níveis de qualidade conhecidos selecionados.",
  "qualityProfile.archivalQuality": "Qualidade de arquivo",
  "qualityProfile.archivalQualityInfo":
    "O nível de qualidade a manter para retenção a longo prazo. O Scryer pode baixar uma qualidade superior primeiro se a qualidade de arquivo ainda não existir, e substituí-la depois quando encontrada.",
  "qualityProfile.qualityTiers": "Níveis de qualidade",
  "qualityProfile.allowHdr": "HDR",
  "qualityProfile.detectedHdrAllowed": "HDR permitido",
  "qualityProfile.detectedHdrAllowedInfo":
    "Permitir lançamentos detectados como HDR (HDR10, HLG, Dolby Vision, etc.). Nota: muitos nomes de lançamentos não incluem HDR explicitamente, então isso não garante a filtragem de todos os lançamentos HDR.",
  "qualityProfile.allowUnknownQuality": "Qualidade desconhecida permitida",
  "qualityProfile.allowUnknownQualityInfo":
    "Permitir lançamentos cuja qualidade não pode ser identificada. Isso pode ajudar com encodes incomuns, mas pode permitir correspondências de menor confiança.",
  "qualityProfile.dolbyVisionAllowed": "Dolby Vision",
  "qualityProfile.dolbyVisionInfo":
    "Permitir lançamentos Dolby Vision. Algumas telas não conseguem renderizar conteúdo Dolby Vision corretamente.",
  "qualityProfile.preferRemux": "Remux preferido",
  "qualityProfile.preferRemuxInfo":
    "Remux são cópias de qualidade total de mídia física. Útil principalmente com a persona Audiophile.",
  "qualityProfile.allowBdDisk": "Disco BD",
  "qualityProfile.allowBdDiskInfo":
    "Permitir lançamentos de imagem de disco BD/Blu-ray (estilo ISO) que passem pelo perfil.",
  "qualityProfile.allowDv": "Dolby Vision",
  "qualityProfile.allowUpgrades": "Upgrades permitidos",
  "qualityProfile.allowUpgradesInfo":
    "Permitir que cópias gerenciadas sejam substituídas por uma correspondência melhor, mas nunca acima da qualidade de arquivo selecionada.",
  "qualityProfile.sourceAllowlist": "Fontes",
  "qualityProfile.videoCodecAllowlist": "Codecs de vídeo",
  "qualityProfile.audioCodecAllowlist": "Codecs de áudio",
  "qualityProfile.sourceAllowlistInfo":
    "Permitir apenas lançamentos que correspondam a um dos valores de fonte selecionados (ex: WEB-DL, HDTV).",
  "qualityProfile.sourceBlocklistDefault": "Sem bloqueios de fonte por padrão.",
  "qualityProfile.videoCodecAllowlistInfo":
    "Permitir apenas lançamentos codificados com um destes codecs de vídeo.",
  "qualityProfile.videoCodecBlocklistDefault":
    "Sem codecs de vídeo bloqueados por padrão.",
  "qualityProfile.audioCodecAllowlistInfo":
    "Permitir apenas lançamentos com codecs de áudio correspondentes.",
  "qualityProfile.audioCodecBlocklistDefault":
    "Sem codecs de áudio bloqueados por padrão.",
  "qualityProfile.noSelectedItems": "Nenhum selecionado.",
  "qualityProfile.aboutSection": "Sobre {{title}}",
  "qualityProfile.useDefaultQualityFallback":
    "Usar qualidade padrão como fallback",
  "qualityProfile.defaultCategoryProfiles": "Perfis de categoria padrão",
  "qualityProfile.scoringAndPreferences": "Pontuação e preferências",
  "qualityProfile.scoringAndPreferencesInfo":
    "Controle como os lançamentos são classificados e filtrados. Defina uma persona de pontuação, preferências e comportamento de upgrade.",
  "qualityProfile.facetPersonaUseDefault": "Usar padrão",
  "qualityProfile.scoringPersona": "Persona de pontuação",
  "qualityProfile.scoringPersonaInfo":
    "Pesos de pontuação predefinidos que priorizam diferentes qualidades. Equilibrado é recomendado para a maioria.",
  "qualityProfile.personaBalanced": "Equilibrado",
  "qualityProfile.personaAudiophile": "Audiófilo",
  "qualityProfile.personaEfficient": "Eficiente",
  "qualityProfile.personaCompatible": "Compatível",
  "qualityProfile.scoringOverrides": "Substituições de pontuação",
  "qualityProfile.scoringOverridesInfo":
    "Substituir comportamentos de pontuação específicos independente da persona selecionada. Deixe como 'Padrão' para usar a configuração da persona.",
  "qualityProfile.overrideAllowX265Non4k": "Permitir x265 em não-4K",
  "qualityProfile.overrideAllowX265Non4kInfo":
    "Permitir lançamentos codificados em x265/HEVC em resoluções abaixo de 4K. Alguns dispositivos têm dificuldade com x265 em resoluções menores.",
  "qualityProfile.overrideBlockDvNoFallback": "Bloquear DV sem fallback",
  "qualityProfile.overrideBlockDvNoFallbackInfo":
    "Bloquear lançamentos Dolby Vision sem camada de fallback HDR10, que podem aparecer verde/roxo em telas sem DV.",
  "qualityProfile.overridePreferCompact": "Preferir encodes compactos",
  "qualityProfile.overridePreferCompactInfo":
    "Bonificar encodes menores e eficientes em largura de banda. Útil para armazenamento limitado ou streaming lento.",
  "qualityProfile.overridePreferLossless": "Preferir áudio sem perdas",
  "qualityProfile.overridePreferLosslessInfo":
    "Dar pontos extras a lançamentos com áudio sem perdas (TrueHD, FLAC, DTS-HD MA).",
  "qualityProfile.overrideBlockUpscaled": "Bloquear upscaled por IA",
  "qualityProfile.overrideBlockUpscaledInfo":
    "Bloquear lançamentos que foram upscaled por IA. Eles geralmente têm artefatos e não são resolução nativa real.",
  "qualityProfile.cutoffTier": "Nível de corte",
  "qualityProfile.cutoffTierInfo":
    "Parar de fazer upgrade quando este nível de qualidade (ou melhor) for obtido. Evita re-downloads desnecessários.",
  "qualityProfile.cutoffNone": "Sem corte",
  "qualityProfile.minScoreToGrab": "Pontuação mínima para baixar",
  "qualityProfile.minScoreToGrabInfo":
    "Apenas baixar lançamentos que atinjam ou superem este limite. Deixe vazio para sem mínimo.",
  "qualityProfile.minScorePlaceholder": "Sem mínimo",
  "qualityProfile.confirmDeleteTitle": "Excluir perfil de qualidade",
  "qualityProfile.confirmDeleteDescription":
    'Tem certeza de que deseja excluir o perfil de qualidade "{{name}}"? Isto não pode ser desfeito.',
  "qualityProfile.deleteDisabledInUse":
    "Este perfil está em uso. Remova-o de todos os títulos e padrões de categoria antes de excluí-lo.",
  "episode.details": "Detalhes",
  "episode.search": "Pesquisar",
  "episode.blocklist": "Lista de bloqueio",
  "episode.overview": "Visão geral",
  "episode.fileOnDisk": "Arquivo no disco",
  "episode.airDate": "Data de exibição",
  "episode.numberLabel": "Episódio",
  "episode.quality": "Qualidade",
  "episode.missing": "Ausente",
  "episode.noBlockedReleases":
    "Nenhum lançamento bloqueado foi registrado para este episódio.",
  "episode.untitledRelease": "Lançamento sem título",
  "episode.filler": "Filler",
  "episode.recap": "Recapitulação",
  "episode.titleTba": "A anunciar",
  "episode.special": "Especial",
  "episode.ova": "OVA",
  "episode.ona": "ONA",
  "episode.alternate": "Alternativo",
  "seasonSection.seasonSearchResults": "Resultados da busca de {{season}}",
  "seasonSection.noEpisodeRecords":
    "Nenhum registro de episódio para esta temporada.",
  "seriesOverview.selectColumn": "Selecionar",
  "seriesOverview.layoutSeasonOther": "Outros episódios",
  "seriesOverview.officialEpisodeNumber": "Número oficial: {{number}}",
  "seriesOverview.selectEpisodeForDelete": "Selecionar {{name}}",
  "seriesOverview.selectSeasonForDelete":
    "Selecionar todos os episódios de {{name}}",
  "seriesOverview.deleteSelectedEpisodeFiles": "Excluir {{count}} selecionados",
  "seriesOverview.deleteEpisodeFilesTitle":
    "Excluir os arquivos de episódio selecionados",
  "seriesOverview.deleteEpisodeFilesDescription":
    "Isso exclui permanentemente os arquivos no disco dos episódios selecionados. Os registros dos episódios são mantidos.",
  "seriesOverview.deleteEpisodeFilesSummary":
    "{{files}} arquivos em {{episodes}} episódios",
  "seriesOverview.deleteEpisodeFilesPreviewFailures":
    "Não foi possível gerar a prévia de {{count}} arquivos, e a exclusão deles pode falhar.",
  "mediaFile.pendingScan": "Verificação pendente",
  "mediaFile.scanFailed": "Verificação falhou",
  "mediaFile.reviewRequired": "Revisão necessária",
  "mediaFile.discReviewInventory":
    "Títulos da inspeção mais recente. A seleção e os mapeamentos de episódios salvos continuam valendo até você salvar uma escolha validada.",
  "scoring.current": "Pontuação atual",
  "scoring.score": "Pontuação",
  "scoring.previous": "Pontuação anterior",
  "scoring.change": "Variação",
  "scoring.decision": "Decisão",
  "scoring.manualOverride": "Seleção manual",
  "scoring.needsRefresh": "Precisa de atualização",
  "scoring.timeSensitive": "Depende do tempo",
  "scoring.customRule": "Regra personalizada",
  "scoring.systemRule": "Regra do sistema",
  "scoring.rejected": "Rejeitado",
  "scoring.refreshOne": "Atualizar pontuação",
  "scoring.refreshSelected": "Atualizar pontuações",
  "scoring.refreshFailed":
    "Não foi possível atualizar as pontuações. Verifique sua seleção e suas permissões.",
  "mediaFile.primary": "Principal",
  "mediaFile.additional": "Adicional",
  "mediaFile.makePrimary": "Tornar principal",
  "mediaFile.audioCount": "{{count}} Áudio",
  "mediaFile.commentary": "Comentários",
  "mediaFile.audioDescription": "Audiodescrição",
  "mediaFile.hearingImpaired": "Para deficientes auditivos",
  "mediaFile.program": "Programa {{id}}",
  "mediaFile.discTitle": "Título de reprodução do disco",
  "mediaFile.discReviewAction": "O disco precisa de atenção",
  "mediaFile.discOutcomeAutomatic":
    "Reproduzindo o título {{id}} ({{duration}}), escolhido automaticamente como o título completo mais longo.",
  "mediaFile.discOutcomeManual":
    "Reproduzindo o título {{id}} ({{duration}}), escolhido por você. A seleção automática está desligada para este disco.",
  "mediaFile.discOutcomeUnselected":
    "Nenhum título reproduzível pôde ser escolhido. Escolha um abaixo.",
  "mediaFile.discOutcomeIncomplete":
    "A inspeção do título escolhido não foi concluída ({{status}}). Escolha um título completo ou verifique o arquivo novamente.",
  "mediaFile.discChooseTitle": "Qual título deve ser reproduzido",
  "mediaFile.discAutomaticCurrent": "Atualmente o título {{id}}",
  "mediaFile.discTitleChapterCount": "{{count}} capítulo(s)",
  "mediaFile.discTitleAudioCount": "{{count}} faixa(s) de áudio",
  "mediaFile.discTitleNotSelectable": "Inspeção {{status}}",
  "mediaFile.discTitleMissing": "Não está mais no disco",
  "mediaFile.discPlaying": "Em reprodução",
  "mediaFile.discUseTitle": "Usar este título",
  "mediaFile.discStreamsAndChapters": "Fluxos e capítulos",
  "mediaFile.discTechnicalDetails": "Detalhes técnicos",
  "mediaFile.discTitleIdentity": "Título {{id}}",
  "mediaFile.discInspectTitles": "Inspecionar fluxos e capítulos dos títulos",
  "mediaFile.discAngleInventory":
    "{{count}} ângulo(s). A inspeção de mídia abrange o primeiro ângulo quando disponível.",
  "mediaFile.discTitleAliases": "IDs de título equivalentes: {{ids}}",
  "mediaFile.discTitleBudgetExhausted":
    "A inspeção deste título atingiu o limite de sondagem.",
  "mediaFile.discTitleStreams": "Fluxos do título",
  "mediaFile.discTitleStreamsUnknown":
    "Nenhum metadado de fluxo foi recuperado para este título.",
  "mediaFile.discTitleChapters": "Capítulos do título",
  "mediaFile.discTitleChaptersUnknown":
    "Nenhum metadado de capítulo foi recuperado para este título.",
  "mediaFile.discChapterIdentity": "Capítulo {{id}}",
  "mediaFile.discEpisodeMapping": "Mapear títulos do disco para episódios",
  "mediaFile.discMappingScope":
    "Escolha um episódio para cada título de reprodução criado. Títulos não mapeados não disponibilizam episódios. A ISO continua sendo um único arquivo.",
  "mediaFile.discMappingSave": "Salvar mapeamentos de episódios",
  "mediaFile.discMappingFailed":
    "Não foi possível salvar os mapeamentos de episódios",
  "mediaFile.discMappingLoading": "Carregando episódios…",
  "mediaFile.discMappingNone": "Nenhum episódio",
  "mediaFile.discAutomatic": "Automático: título válido mais longo",
  "mediaFile.discSaving": "Inspecionando o título…",
  "mediaFile.discSelectionFailed":
    "Não foi possível salvar a seleção de título do disco",
  "mediaFile.analysisHeading": "Inspeção de mídia {{status}}",
  "mediaFile.analysisLatestInspection":
    "Inspeção mais recente {{status}} em {{time}}",
  "mediaFile.analysisPreviousRetained": "A inspeção salva anterior é mantida.",
  "mediaFile.analysisNoneSaved":
    "Nenhuma inspeção foi salva para este arquivo.",
  "mediaFile.analysisBudgetExhausted": "O limite da inspeção foi esgotado.",
  "mediaFile.analysisSummary":
    "Duração {{duration}} · geral {{overall}} · vídeo {{video}}",
  "mediaFile.analysisBudgetStopped": "A inspeção parou no limite de sondagem.",
  "mediaFile.analysisProgram": "Programa {{id}}",
  "mediaFile.analysisProgramStreams": "fluxos {{ids}}",
  "mediaFile.analysisSelected": "selecionado",
  "mediaFile.analysisChapters": "Capítulos",
  "mediaFile.analysisAttachments": "Anexos",
  "mediaFile.analysisUnknownType": "tipo desconhecido",
  "mediaFile.analysisBytes": "{{count}} bytes",
  "mediaFile.analysisCaptionService":
    "{{standard}} serviço de legendas ocultas {{number}} · {{language}}",
  "mediaFile.analysisUnknownLanguage": "idioma desconhecido",
  "mediaFile.streamUnknownCodec": "codec desconhecido",
  "mediaFile.streamLanguage": "Idioma",
  "mediaFile.streamProfileLevel": "Perfil / nível",
  "mediaFile.streamBitrate": "Taxa de bits",
  "mediaFile.streamEstimatedBitrate": "Bitrate estimado",
  "mediaFile.streamDimensions": "Dimensões",
  "mediaFile.streamPixelFormat": "Formato de pixel / profundidade",
  "mediaFile.streamFieldOrder": "Ordem dos campos",
  "mediaFile.streamAspectRotation": "Proporção / rotação",
  "mediaFile.streamDeclaredFrameRate": "Taxa de quadros declarada",
  "mediaFile.streamObservedFrameRate": "Taxa de quadros observada",
  "mediaFile.streamVfrUnknown": "taxa de quadros variável desconhecida",
  "mediaFile.streamVfrObserved": "taxa de quadros variável observada",
  "mediaFile.streamVfrNotObserved": "taxa de quadros constante",
  "mediaFile.streamHdr": "Sinais HDR",
  "mediaFile.streamNoHdr": "nenhum",
  "mediaFile.streamColor": "Primárias de cor / transferência / matriz",
  "mediaFile.streamContentLight": "MaxCLL / MaxFALL",
  "mediaFile.streamMasteringLuminance": "Luminância de masterização",
  "mediaFile.streamDolbyVision": "Perfil / compatibilidade Dolby Vision",
  "mediaFile.streamChannels": "Canais / layout",
  "mediaFile.streamSampleRate": "Taxa de amostragem / formato",
  "mediaFile.streamSampleDepth": "Profundidade de amostragem",
  "mediaFile.streamUnknownLayout": "layout desconhecido",
  "mediaFile.diagnose": "Inspecionar cabeçalhos estruturais",
  "mediaFile.diagnosing": "Inspecionando cabeçalhos…",
  "mediaFile.diagnosticsFailed": "Não foi possível inspecionar este arquivo",
  "mediaFile.diagnosticsScope":
    "A amostragem limitada de cabeçalhos não valida todos os pacotes nem o conteúdo de imagem e áudio decodificado.",
  "mediaFile.diagnosticsRead": "{{bytes}} bytes lidos em {{milliseconds}} ms",
  "mediaFile.diagnosticsSamples":
    "{{packets}} pacotes de transporte e {{frames}} cabeçalhos de quadro amostrados",
  "mediaFile.diagnosticsCoverage":
    "{{percent}}% dos bytes de origem inspecionados",
  "mediaFile.diagnosticsRanges": "Intervalos de bytes inspecionados",
  "mediaFile.diagnosticsTruncated":
    "Alguns intervalos ou avisos foram omitidos porque o limite do relatório foi atingido.",
  "mediaFile.subtitleCount": "{{count}} Legendas",
  "mediaFile.delete": "Excluir arquivo",
  "mediaFile.markBad": "Marcar como ruim",
  "mediaFile.markBadFile": "Marcar como ruim: {{file}}",
  "mediaFile.numberedVersion": "Versão do arquivo {{number}}",
  "mediaFile.markBadDescription":
    "Relatar {{file}} como ruim. As regras de relatório ou um operador decidem o que acontece em seguida.",
  "mediaFile.markBadOnly": "Somente marcar como ruim",
  "mediaFile.markBadOnlyHint":
    "Mantém o arquivo no disco e o marca como ruim, para que o mesmo arquivo não seja importado novamente para este título.",
  "mediaFile.markBadDeleteSearch": "Marcar como ruim, excluir e buscar",
  "mediaFile.markBadDeleteSearchHint":
    "Também pede a um operador que exclua o arquivo e busque um substituto.",
  "mediaFile.markBadReason": "O que há de errado com este arquivo?",
  "mediaIssue.reasonLabel": "Motivo",
  "mediaIssue.reason.corrupted": "Não reproduz ou reproduz com defeito",
  "mediaIssue.reason.wrongContent": "Filme ou episódio errado",
  "mediaIssue.reason.wrongLanguage": "Idioma de áudio errado",
  "mediaIssue.reason.audioOutOfSync": "Áudio fora de sincronia",
  "mediaIssue.reason.poorQuality": "Muito pior do que a qualidade sugere",
  "mediaIssue.reason.other": "Outro problema",
  "mediaFile.submitBadReport": "Enviar relatório",
  "mediaFile.markBadSubmitted": "Relatório de mídia ruim enviado",
  "mediaFile.markBadSubmitFailed":
    "Não foi possível enviar o relatório. Verifique se esta versão ainda está disponível e tente novamente.",
  "mediaIssue.reviewTitle": "Revisão de mídia ruim",
  "mediaIssue.reviewHint":
    "Um arquivo marcado como ruim pode ser desmarcado nos lançamentos bloqueados do título dele.",
  "mediaIssue.library": "Biblioteca",
  "mediaIssue.reviewStatus": "Status da revisão",
  "mediaIssue.pending": "Revisão pendente",
  "mediaIssue.approved": "Aceito",
  "mediaIssue.rejected": "Rejeitado",
  "mediaIssue.canceled": "Cancelado",
  "mediaIssue.allReports": "Todos os relatórios",
  "mediaIssue.noPending":
    "Nenhum relatório aguardando revisão nesta biblioteca.",
  "mediaIssue.noReports": "Nenhum relatório de mídia ruim nesta biblioteca.",
  "mediaIssue.reportsFailed":
    "Não foi possível carregar os relatórios. Atualize para tentar novamente.",
  "mediaIssue.previousPage": "Página anterior",
  "mediaIssue.nextPage": "Próxima página",
  "mediaIssue.viewReport": "Ver relatório",
  "mediaIssue.hideReport": "Ocultar relatório",
  "mediaIssue.episodes": "Episódios",
  "mediaIssue.requestedAction": "Ação solicitada",
  "mediaIssue.approvedAction": "Ação realizada",
  "mediaIssue.executionError": "Erro de execução",
  "mediaIssue.notStarted": "Nenhuma ação iniciada",
  "mediaIssue.blocked": "Marcado como ruim",
  "mediaIssue.deleting": "Excluindo",
  "mediaIssue.deleteFailed": "Falha na exclusão",
  "mediaIssue.noEligibleRelease": "Nenhum lançamento substituto elegível",
  "mediaIssue.downloadQueued": "Download substituto enfileirado",
  "mediaIssue.replacementImported": "Substituto importado",
  "mediaIssue.searching": "Busca de substituto",
  "mediaIssue.delete": "Excluir",
  "mediaIssue.deleteTitle": "Excluir este arquivo e buscar novamente?",
  "mediaIssue.deleteHint":
    "O arquivo é marcado como ruim e excluído, junto com qualquer cópia deixada na pasta de download. Em seguida, o Scryer busca um substituto.",
  "mediaIssue.deleteRecycleHint":
    "O arquivo é marcado como ruim e movido para a lixeira, junto com qualquer cópia deixada na pasta de download. Em seguida, o Scryer busca um substituto.",
  "mediaIssue.deletePermanentHint":
    "A lixeira está desligada. O arquivo é marcado como ruim e excluído permanentemente, junto com qualquer cópia deixada na pasta de download. Em seguida, o Scryer busca um substituto.",
  "mediaIssue.deleteAndSearch": "Excluir e buscar",
  "mediaIssue.markBadKeepFile": "Marcar como ruim e manter o arquivo",
  "mediaIssue.markBadTitle": "Marcar este arquivo como ruim?",
  "mediaIssue.markBadHint":
    "O arquivo continua no disco. O mesmo arquivo não é importado novamente para este título.",
  "mediaIssue.rejectTitle": "Rejeitar este relatório?",
  "mediaIssue.hardLinkedPair":
    "Este arquivo tem um hardlink para a cópia dele na pasta de download, então os dois nomes apontam para os mesmos dados. Excluir só libera espaço se os dois nomes forem removidos. Exclua os dois nomes ou cancele.",
  "mediaIssue.deleteBothNames": "Excluir os dois nomes",
  "mediaIssue.unexpectedPreviewScope":
    "A prévia não identifica exatamente um arquivo de mídia, então este arquivo não pode ser excluído.",
  "mediaIssue.reviewSaved":
    "Revisão salva. Mude para Todos os relatórios para ver o status de execução.",
  "mediaIssue.recycleBinUnavailable":
    "A lixeira está ligada, mas não pode ser usada, então nada foi excluído. Verifique as configurações dela ou marque o arquivo como ruim e mantenha-o.",
  "mediaIssue.remediationUnavailable":
    "Este relatório não é elegível para a ação selecionada.",
  "mediaIssue.reportedFileChanged":
    "O arquivo relatado não corresponde mais ao relatório. Peça um novo relatório sobre o arquivo atual.",
  "mediaIssue.reject": "Rejeitar",
  "mediaIssue.rejectHint":
    "O arquivo não é marcado como ruim e nada muda no disco.",
  "subtitle.batchProgress":
    "Buscando legendas: {{completed}} de {{total}} processados.",
  "subtitle.batchCompleted":
    "Busca de legendas concluída: {{downloaded}} baixadas, {{warnings}} itens com avisos.",
  "subtitle.batchRunFailed":
    "A busca de legendas falhou. Verifique os detalhes da tarefa e tente novamente.",
  "subtitle.batchSearch": "Buscar legendas",
  "subtitle.batchQueued": "Busca de legendas enfileirada em segundo plano.",
  "subtitle.batchFailed": "Não foi possível enfileirar a busca de legendas.",
  "subtitle.batchSelectionInvalid":
    "Selecione entre um e 1000 episódios da mesma série.",
  "subtitle.batchLanguagesRequired":
    "Configure os idiomas de legenda desejados antes de buscar.",
  "subtitle.batchAlreadyRunning":
    "Um lote de legendas de episódios já está em execução.",
  "subtitle.search": "Pesquisar legendas",
  "subtitle.searching": "Pesquisando...",
  "subtitle.download": "Baixar",
  "subtitle.downloading": "Baixando...",
  "subtitle.noResults": "Nenhuma legenda encontrada",
  "subtitle.score": "Pontuação",
  "subtitle.scoreWithValue": "Pontuação: {{score}}",
  "subtitle.hearingImpaired": "Deficiência auditiva",
  "subtitle.forced": "Forçado",
  "subtitle.aiTranslated": "Traduzida por IA",
  "subtitle.machineTranslated": "Traduzida automaticamente",
  "subtitle.external": "Externa",
  "subtitle.manualSearch": "Pesquisa manual",
  "subtitle.providersRequiredTitle": "Provedor de legendas necessário",
  "subtitle.providersRequiredBody":
    "Adicione e ative pelo menos um provedor de legendas antes de buscar legendas.",
  "subtitle.providersRequiredAction": "Abrir provedores de legendas",
  "subtitle.providerUnavailableTitle": "Serviço de legendas indisponível",
  "subtitle.providerUnavailableBody":
    "O serviço de legendas está indisponível para este arquivo no momento.",
  "subtitle.subtitlesDisabledTitle":
    "Os downloads de legendas estão desligados",
  "subtitle.subtitlesDisabledBody":
    "Ligue os downloads de legendas nas configurações de legendas antes de buscar legendas.",
  "subtitle.blocklist": "Lista de bloqueio",
  "subtitle.blocklisted": "Legenda adicionada à lista de bloqueio",
  "subtitle.deleted": "Legenda excluída",
  "subtitle.onDisk": "No disco",
  "subtitle.releaseInfo": "Lançamento",
  "subtitle.provider": "Provedor",
  "subtitle.flags": "Indicadores",
  "subtitle.synced": "Sincronizada",
  "settings.fillerPolicyLabel": "Política de episódios filler",
  "settings.fillerPolicyDownloadAll": "Baixar todos os episódios",
  "settings.fillerPolicySkipFiller": "Pular episódios filler",
  "settings.recapPolicyLabel": "Política de episódios recap",
  "settings.recapPolicyDownloadAll": "Baixar todos os episódios",
  "settings.recapPolicySkipRecap": "Pular episódios recap",
  "settings.releaseNumberingLabel": "Numeração dos lançamentos",
  "settings.releaseNumberingAuto": "Automática",
  "settings.releaseNumberingOfficial": "Ordem oficial",
  "settings.releaseNumberingAlternate": "Ordem alternativa",
  "settings.releaseNumberingDvd": "Ordem do DVD",
  "settings.releaseNumberingHelper":
    "Como os números de episódio nos nomes de lançamento são lidos.",
  "settings.libraryNumberingLabel": "Numeração da biblioteca",
  "settings.libraryNumberingOfficial": "Temporadas oficiais",
  "settings.libraryNumberingCommunity": "Temporadas da comunidade",
  "settings.libraryNumberingSameAsOfficial": "Igual à oficial para esta série",
  "settings.libraryNumberingSwitchTitle":
    "Renomear arquivos para a nova numeração da biblioteca",
  "settings.libraryNumberingSwitched": "Numeração da biblioteca alterada",
  "settings.monitorSpecialsLabel": "Monitorar especiais e OVAs",
  "settings.monitorSpecialsDescription":
    "Monitorar automaticamente episódios especiais e OVAs ao adicionar anime",
  "settings.interSeasonMoviesLabel": "Filmes entre temporadas",
  "settings.interSeasonMoviesDescription":
    "Criar entradas narrativas para filmes canônicos entre temporadas",
  "settings.monitorFillerMoviesLabel": "Monitorar filmes de preenchimento",
  "settings.monitorFillerMoviesDescription":
    "Incluir filmes classificados como filler na fila de download",
  "settings.importModeLabel": "Modo de importação",
  "settings.importModeDescription":
    "Escolha se o Scryer preserva o arquivo do lado do download ou o remove após uma importação verificada para a biblioteca.",
  "settings.importModeHardlinkCopy": "Hardlink / cópia",
  "settings.importModeMove": "Mover",
  "settings.setPermissionsLinuxLabel": "Definir permissões Unix",
  "settings.setPermissionsLinuxDescription":
    "Aplica o modo de arquivo e o grupo configurados nas importações em Unix. Grupos numéricos são tratados como GIDs.",
  "settings.fileChmodLabel": "chmod de arquivos",
  "settings.folderChmodLabel": "chmod de pastas",
  "settings.chownGroupLabel": "Grupo proprietário",
  "settings.fileChmodDeriveFromFolder": "Derivar do chmod de pastas",
  "settings.chmodPresetOwnerWriteEveryoneRead":
    "Dono grava, todos os demais leem",
  "settings.chmodPresetOwnerGroupWriteOtherRead":
    "Dono e grupo gravam, outros leem",
  "settings.chmodPresetOwnerGroupWrite": "Dono e grupo gravam",
  "settings.chmodPresetOwnerWriteGroupRead": "Dono grava, grupo lê",
  "settings.chmodPresetEveryoneWrite": "Todos gravam",
  "settings.chmodPresetCustom": "Personalizado",
  "settings.sidecarFilesTitle": "Arquivos sidecar",
  "settings.libraryFullHashBackfillTitle": "Hash em segundo plano",
  "settings.libraryFullHashBackfillLabel": "Calcular hash dos arquivos à noite",
  "settings.libraryFullHashBackfillDescription":
    "Lê cada arquivo desta biblioteca uma vez, durante a noite, para registrar o hash completo do conteúdo. Desative para bibliotecas em discos que você mantém em repouso; o hash de um arquivo só será lido quando uma movimentação, importação ou verificação precisar dele.",
  "settings.libraryFullHashBackfillDisableTitle": "Desativar o hash noturno?",
  "settings.libraryFullHashBackfillDisableWarning":
    "Desativar isto reduz a capacidade do Scryer de garantir que certas movimentações de arquivos sejam 100% seguras.",
  "settings.libraryFullHashBackfillDisableConfirm": "Desativar",
  "settings.libraryFullHashBackfillEnabledStatus":
    "Hash noturno ativado para esta biblioteca.",
  "settings.libraryFullHashBackfillDisabledStatus":
    "Hash noturno desativado para esta biblioteca.",
  "settings.identityStorageTitle": "Identidade e armazenamento",
  "settings.mediaProfilesTitle": "Perfis de mídia",
  "settings.mediaProfilesHelp":
    "Deixe em Herdar o padrão do catálogo para seguir o catálogo, ou substitua por biblioteca. O valor resolvido aparece abaixo de cada controle.",
  "settings.importBehaviorTitle": "Comportamento de importação",
  "settings.libraryUnsavedChanges": "Alterações não salvas",
  "settings.nfoWriteOnImportLabel": "Gravar NFO ao importar",
  "settings.nfoWriteOnImportDescription":
    "Gravar arquivos de metadados .nfo compatíveis com Kodi/Jellyfin/Emby junto à mídia importada; um arquivo .nfo existente nunca é sobrescrito",
  "settings.plexmatchWriteOnImportLabel": "Gravar .plexmatch ao importar",
  "settings.plexmatchWriteOnImportDescription":
    "Gravar arquivos de dica do Plex para correspondência precisa de séries sem adivinhar nomes",
  "settings.minAvailabilityLabel": "Disponibilidade mínima",
  "settings.minAvailability.default": "Usar o padrão da biblioteca",
  "settings.minAvailability.announced": "Anunciado",
  "settings.minAvailability.in_cinemas": "Nos cinemas",
  "settings.minAvailability.released": "Lançado",
  "status.titleRequired": "O título é obrigatório.",
  "status.facetRequired": "O tipo é obrigatório.",
  "status.catalogAddSuccess": "{{name}} adicionado ao catálogo.",
  "status.catalogAddSuccessAutoSearch":
    "{{name}} adicionado ao catálogo. Pesquisa automática adicionada à fila.",
  "status.requestSubmitted": "Solicitação enviada para {{name}}.",
  "status.queueSuccess": "{{name}} adicionado à fila",
  "status.primaryMovieFileUpdated": "Arquivo principal do filme atualizado",
  "status.blocklistEntryCleared": "Lançamento bloqueado removido",
  "status.episodeFilesDeleteQueued":
    "Exclusão de {{count}} arquivos de episódio enfileirada",
  "status.episodeFilesDeleted": "{{count}} arquivos de episódio excluídos",
  "status.mediaFileDeleteQueued": "Exclusão do arquivo de mídia enfileirada",
  "status.mediaFileDeleted": "Arquivo de mídia excluído",
  "status.queuedLatest": "Último lançamento adicionado à fila para {{name}}",
  "status.nothingFound": "Nenhum resultado encontrado.",
  "status.searchingTvdb": 'Pesquisando metadados TVDB por "{{query}}".',
  "status.foundTvdb": "{{count}} resultado(s) encontrado(s) no TVDB.",
  "status.foundNzb": "{{count}} resultado(s) encontrado(s) no NZBGeek.",
  "status.renamePreviewGenerated":
    "Visualização de renomeação pronta: {{renamable}} de {{total}} arquivo(s) podem ser renomeados.",
  "status.renameQueued":
    "Renomeando em segundo plano; o progresso aparece em Atividade.",
  "status.releaseMissingCandidateToken":
    "A versão selecionada não tem um token de candidato verificado.",
  "status.searchResultsExpired":
    "Os resultados da busca expiraram; busque novamente",
  "status.deleteCatalogConfirm":
    "Remover {{name}} do catálogo? Use a opção abaixo para também remover os arquivos locais.",
  "status.bulkMonitorSuccess": "{{count}} títulos monitorados.",
  "status.bulkMonitorPartial":
    "{{count}} títulos monitorados; {{failed}} falharam.",
  "status.bulkMonitorFailed": "Falha ao monitorar os títulos selecionados.",
  "status.bulkUnmonitorSuccess":
    "{{count}} títulos deixaram de ser monitorados.",
  "status.bulkUnmonitorPartial":
    "{{count}} títulos deixaram de ser monitorados; {{failed}} falharam.",
  "status.bulkUnmonitorFailed":
    "Falha ao deixar de monitorar os títulos selecionados.",
  "status.bulkTitleUpdateSuccess": "{{count}} títulos atualizados.",
  "status.bulkTitleUpdatePartial":
    "{{count}} títulos atualizados; {{failed}} falharam.",
  "status.bulkTitleUpdateFailed": "Falha ao atualizar os títulos selecionados.",
  "status.bulkDeletePreviewFailed":
    "Falha ao preparar a prévia de exclusão de {{failed}} títulos selecionados.",
  "status.bulkTitleDeleteFailed": "Falha ao excluir os títulos selecionados.",
  "status.bulkRenamePreviewFailed":
    "Falha ao gerar a prévia das renomeações de {{failed}} títulos.",
  "status.bulkRenameFailed": "Falha ao renomear os títulos selecionados.",
  "status.bulkRenameQueued":
    "Renomeando {{count}} títulos em segundo plano; o progresso aparece em Atividade.",
  "status.bulkRenameForbidden":
    "Você não tem permissão para renomear títulos em todas as bibliotecas selecionadas.",
  "status.titleMatchUpdated": "Correspondência atualizada para {{name}}.",
  "status.languageChanged": "Idioma da interface definido para {{language}}.",
  "status.languageSaveFailed":
    "Não foi possível salvar o idioma no seu perfil; outros navegadores mantêm o idioma atual.",
  "status.catalogViewSaveFailed":
    "Não foi possível salvar este layout no seu perfil; ele vale somente neste navegador.",
  "status.editingIndexer": "Editando indexador {{name}}",
  "status.editingDownloadClient": "Editando cliente de download {{name}}",
  "status.editingSubtitleProvider": "Editando o provedor de legendas {{name}}",
  "status.deletingUser": "Excluir usuário {{name}}?",
  "status.deletingUserListsWarning":
    "As listas que este usuário segue e o histórico de sincronização delas também são excluídos.",
  "status.userDeleted": "Usuário {{name}} excluído.",
  "status.userLoginEnabled": "Login ativado para {{name}}.",
  "status.userLoginDisabled": "Login desativado para {{name}}.",
  "status.deletingIndexer": "Excluir indexador {{name}}?",
  "status.deletingSubtitleProvider": "Excluir o provedor de legendas {{name}}?",
  "status.userRequired": "Nome de usuário e senha são obrigatórios.",
  "status.passwordRequired": "A senha é obrigatória.",
  "status.failedToCreate": "Falha ao criar o item.",
  "status.failedToDelete": "Falha ao excluir o item.",
  "status.failedToLoad": "Falha ao carregar os dados.",
  "status.failedToUpdate": "Falha ao atualizar o item.",
  "status.managePermissionsRequired":
    "É necessário Gerenciar permissões para editar permissões.",
  "status.indexerCreated": "Indexador salvo.",
  "status.indexerUpdated": "Indexador atualizado.",
  "status.indexerSynced": "Indexadores gerenciados por {{name}} sincronizados.",
  "status.mismatchRecoveryQueued":
    "{{count}} item(ns) de recuperação de incompatibilidade foram enfileirados.",
  "status.titleScanSuccess":
    "Verificação concluída. {{imported}} importados, {{skipped}} ignorados, {{unmatched}} sem correspondência.",
  "status.titleMonitoringEnabled": "Monitoramento do título habilitado.",
  "status.titleMonitoringDisabled": "Monitoramento do título desabilitado.",
  "status.indexerDeleted": "Indexador {{name}} excluído.",
  "plugins.failure.invalidConfig":
    "O plugin não conseguiu usar essas configurações. Verifique-as e tente novamente.",
  "plugins.failure.authFailed":
    "O serviço recusou os dados de acesso. Verifique a chave de API, o usuário ou a senha.",
  "plugins.failure.rateLimited":
    "O serviço pediu ao Scryer que fosse mais devagar. Tente novamente daqui a pouco.",
  "plugins.failure.upstreamUnavailable":
    "Não foi possível acessar o serviço, ou ele não respondeu. Verifique o endereço e tente novamente.",
  "plugins.failure.unsupported": "O plugin não oferece suporte a isso.",
  "plugins.failure.temporary":
    "O plugin teve um problema temporário. Tente novamente daqui a pouco.",
  "plugins.failure.permanent":
    "O plugin não conseguiu concluir esta solicitação. Tentar de novo não vai adiantar até que algo mude.",
  "plugins.failure.hostFailure":
    "O plugin parou inesperadamente. O log do Scryer tem os detalhes.",
  "plugins.failure.timedOut": "O plugin demorou demais para responder.",
  "plugins.failure.resourceLimit": "O plugin ficou sem memória.",
  "plugins.failure.withDetail": "{{reason}} Detalhes: {{detail}}",
  "plugins.failure.invalidUsernamePassword":
    "O serviço recusou o usuário ou a senha. Verifique os dois e tente novamente.",
  "plugins.failure.invalidApiKey":
    "O serviço recusou a chave de API. Verifique a chave e tente novamente.",
  "plugins.failure.invalidPasskey":
    "O serviço recusou a passkey. Verifique a passkey e tente novamente.",
  "plugins.failure.invalidCookie":
    "O serviço recusou o cookie de sessão. Copie um cookie novo do seu navegador e tente novamente.",
  "plugins.failure.captchaRequired":
    "O serviço está pedindo um CAPTCHA. Entre uma vez pelo site do serviço e tente novamente.",
  "plugins.failure.twoFactorRequired":
    "O serviço exige um código de verificação em duas etapas para este login. Use uma chave de API ou uma senha de app.",
  "plugins.failure.accountBanned":
    "O serviço baniu esta conta. Entre em contato com o serviço para resolver.",
  "plugins.failure.accountDisabled":
    "O serviço desativou esta conta. Verifique a conta no site do serviço.",
  "plugins.failure.endpointNotFound":
    "O serviço não foi encontrado neste endereço. Verifique a URL e o caminho base.",
  "plugins.failure.tlsError":
    "A conexão segura com o serviço falhou. Verifique o endereço e o certificado.",
  "plugins.failure.invalidResponse":
    "O serviço enviou uma resposta que o plugin não conseguiu ler. Verifique se o endereço aponta para o serviço certo.",
  "plugins.failure.quotaExceeded":
    "A conta esgotou sua cota no serviço. Aguarde a renovação ou aumente o limite.",
  "plugins.failure.itemNotFound": "O serviço não tem mais este item.",
  "plugins.failure.downloadRejected":
    "O cliente de download recusou este download.",
  "plugins.failure.pathNotWritable":
    "O plugin não conseguiu gravar na pasta configurada. Verifique se ela existe e permite gravação.",
  "plugins.failure.unknown": "O plugin relatou um problema: {{code}}.",
  "status.testingIndexerConnection": "Testando conexão…",
  "status.indexerConnectionTestPassed":
    "Teste de conexão do indexador aprovado.",
  "status.indexerConnectionTestFailed": "Teste de conexão do indexador falhou.",
  "status.testingSubtitleProviderConnection":
    "Testando a conexão com o provedor de legendas…",
  "status.subtitleProviderConnectionTestPassed":
    "O teste de conexão com o provedor de legendas foi aprovado.",
  "status.subtitleProviderConnectionTestFailed":
    "O teste de conexão com o provedor de legendas falhou.",
  "status.ruleCreated": "Regra salva.",
  "status.ruleUpdated": "Regra atualizada.",
  "status.ruleDeleted": "Regra {{name}} excluída.",
  "status.ruleToggled": "Regra {{name}} {{state}}.",
  "status.editingRule": "Editando regra {{name}}",
  "status.deletingRule": "Excluir regra {{name}}?",
  "status.mediaServerCreated": "Conexão com o servidor de mídia salva.",
  "status.mediaServerRefreshSubscriptionFailed":
    "Conexão com o servidor de mídia salva, mas estas inscrições de atualização da biblioteca não foram criadas: {{events}}. {{reason}}",
  "status.mediaServerUpdated": "Conexão com o servidor de mídia atualizada.",
  "status.mediaServerDeleted": "Servidor de mídia {{name}} excluído.",
  "status.plexServersDiscovered": "Servidores Plex carregados.",
  "status.editingMediaServer": "Editando o servidor de mídia {{name}}",
  "status.deletingMediaServer": "Excluir o servidor de mídia {{name}}?",
  "status.testingMediaServerConnection": "Testando a conexão com {{server}}…",
  "status.mediaServerConnectionTestPassed":
    "O teste de conexão com {{server}} foi aprovado.",
  "status.mediaServerConnectionTestFailed":
    "O teste de conexão com {{server}} falhou.",
  "status.downloadClientCreated": "Cliente de download salvo.",
  "status.downloadClientUpdated": "Cliente de download atualizado.",
  "status.downloadClientDeletedWithMappings":
    "Cliente de download {{name}} excluído. {{count}} indexador(es) voltaram para Automático.",
  "status.indexerDownloadClientMappingSaving":
    "Salvando o roteamento de cliente de download…",
  "status.indexerDownloadClientMappingSaved":
    "Roteamento de cliente de download salvo para {{name}}.",
  "status.testingDownloadClient": "Testando conexão de {{client}}…",
  "status.downloadClientConnectionTestPassed":
    "Teste de conexão de {{client}} aprovado.",
  "status.downloadClientConnectionTestFailed":
    "Teste de conexão de {{client}} falhou.",
  "status.autoSearchNoCandidates":
    "Nenhuma release encontrada para {{name}}: nenhum indexador retornou candidatos. Verifique as categorias de roteamento e a saúde dos indexadores.",
  "status.autoSearchAllRejected":
    "Nenhuma release encontrada para {{name}}: a busca automática rejeitou todos os {{count}} candidatos. {{reasons}}",
  "status.queueFailed": "A operação da fila falhou.",
  "status.grabFailed": "A captura falhou.",
  "status.grabResultUnavailable":
    "A captura terminou, mas o resultado dela não está mais disponível. Verifique a fila de downloads.",
  "status.grabOutcomeUnknown":
    "Não foi possível acompanhar a captura até o fim. Verifique a fila de downloads.",
  "status.apiError": "A solicitação falhou",
  "status.permissionDenied": "Você não tem permissão para esta ação.",
  "user.created": "Usuário {{name}} criado.",
  "user.permissionsUpdated": "Permissões atualizadas para {{name}}.",
  "user.passwordUpdated": "Senha atualizada para {{name}}.",
  "user.mfaReset": "Fatores de autenticação de {{name}} redefinidos.",
  "profile.accountInfo": "Conta",
  "profile.appearance": "Aparência",
  "profile.facetVisibility": "Tipos de mídia",
  "profile.facetVisibilityDescription":
    "Escolha quais tipos de mídia aparecem na navegação, na descoberta, na busca e nos seletores. Os títulos que você já tem continuam acessíveis.",
  "profile.facetVisibilityLastVisible":
    "Pelo menos um tipo de mídia deve continuar visível.",
  "profile.facetVisibilityDisabledByAdmin":
    "Um administrador desligou este tipo de mídia para todos.",
  "profile.facetVisibilitySaved": "Preferência de tipos de mídia salva.",
  "profile.appearanceDescription":
    "Personalize a aparência do Scryer na sua conta.",
  "profile.highlightColor": "Cor de destaque",
  "profile.highlightColorHelp":
    "Usada em seleções, navegação ativa, selos e ações principais.",
  "profile.highlightColorCustom": "Cor personalizada",
  "profile.highlightColorModel": "Modelo de cor",
  "profile.highlightColorApply": "Aplicar cor",
  "profile.highlightColorCancel": "Cancelar",
  "profile.highlightColorSaved": "Cor de destaque atualizada.",
  "profile.highlightColorSaveFailed": "Falha ao atualizar a cor de destaque.",
  "color.indigo": "Índigo",
  "color.violet": "Violeta",
  "color.sky": "Céu",
  "color.teal": "Verde-azulado",
  "color.emerald": "Esmeralda",
  "color.green": "Verde",
  "color.cyan": "Ciano",
  "color.rose": "Rosa",
  "color.red": "Vermelho",
  "color.fuchsia": "Fúcsia",
  "profile.changePassword": "Alterar senha",
  "profile.currentPassword": "Senha atual",
  "profile.newPassword": "Nova senha",
  "profile.confirmPassword": "Confirmar senha",
  "profile.passwordMismatch": "As senhas não coincidem",
  "profile.passwordUpdated": "Senha atualizada com sucesso.",
  "profile.passkeys": "Passkeys",
  "profile.passkeysDescription":
    "Adicione ou remova passkeys para entrar mais rápido nos seus dispositivos.",
  "profile.passkeyAdd": "Adicionar passkey",
  "profile.passkeyAdding": "Adicionando passkey…",
  "profile.passkeyLabel": "Passkey",
  "profile.passkeyCreatedAt": "Criada em",
  "profile.passkeyLastUsedAt": "Último uso",
  "profile.passkeyNeverUsed": "Nunca usada",
  "profile.passkeyAdded": "Passkey adicionada.",
  "profile.passkeyDeleted": "Passkey removida.",
  "profile.passkeyDeleteConfirmTitle": "Excluir passkey?",
  "profile.passkeyDeleteConfirmDescription":
    "Esta passkey não poderá mais ser usada para entrar na sua conta.",
  "profile.passkeyDeleteFailed": "Falha ao remover a passkey.",
  "profile.passkeyOperationFailed": "A solicitação de passkey falhou.",
  "profile.totp": "Aplicativo autenticador",
  "profile.totpDescription":
    "Use um código único do 1Password ou de outro autenticador para a verificação adicional.",
  "profile.totpStartEnrollment": "Configurar autenticador",
  "profile.totpOpenSetupLink": "Abrir link de configuração",
  "profile.totpSecret": "Chave de configuração",
  "profile.totpCode": "Código único",
  "profile.totpVerifyAndEnable": "Verificar e ativar",
  "profile.totpEnabled": "Aplicativo autenticador ativado.",
  "profile.totpDisabled": "Aplicativo autenticador desvinculado.",
  "profile.totpEnabledAt": "Ativado",
  "profile.totpLastUsedAt": "Último uso",
  "profile.totpRecoveryRemaining": "Códigos de recuperação restantes",
  "profile.totpRecoveryCodes": "Códigos de recuperação",
  "profile.totpActionDescription":
    "Informe um código do autenticador para gerenciar este autenticador.",
  "profile.totpDisable": "Desvincular autenticador",
  "profile.totpRegenerateRecoveryCodes": "Novos códigos de recuperação",
  "profile.totpRecoveryCodesRegenerated":
    "Códigos de recuperação gerados novamente.",
  "profile.totpOperationFailed": "A solicitação ao autenticador falhou.",
  "profile.linkedAccountsEmpty": "Nenhuma conta externa vinculada ainda.",
  "profile.linkedAccountsLoadFailed": "Falha ao carregar as contas vinculadas.",
  "profile.linkAccountLoadFailed": "Falha ao carregar as opções de vinculação.",
  "profile.linkedAccountConnection": "Conexão",
  "profile.linkedAccountUnknownConnection": "Conexão desconhecida",
  "profile.linkedAccountStatus": "Status",
  "profile.linkJellyfinAccount": "Vincular Jellyfin / Silo",
  "profile.linkPlexAccount": "Vincular Plex",
  "profile.linkAccountConnection": "Conexão",
  "profile.linkAccountUsername": "Nome de usuário",
  "profile.linkAccountChooseAccount": "Escolha uma conta",
  "profile.linkAccountAlreadyLinked": "{{username}} (já vinculada)",
  "profile.linkAccountPassword": "Senha",
  "profile.linkAccountPasswordlessHint":
    "Deixe em branco se esta conta do Jellyfin não tiver senha. Contas sem senha podem ser vinculadas, mas não podem ser usadas para entrar no Scryer.",
  "profile.linkAccountSubmit": "Vincular conta",
  "profile.linkAccountCancel": "Cancelar",
  "profile.linkAccountNoConnections": "Nenhuma conexão elegível disponível.",
  "profile.linkAccountLinked": "Conta externa vinculada.",
  "profile.linkAccountFailed": "Falha ao vincular a conta externa.",
  "profile.signInWithPlexToLink": "Entrar com o Plex",
  "profile.unlinkAccount": "Desvincular",
  "profile.linkedAccountUnlinked": "Conta vinculada removida.",
  "profile.linkedAccountUnlinkFailed": "Falha ao desvincular a conta.",
  "auth.signIn": "Entrar",
  "auth.signingIn": "Entrando…",
  "auth.username": "Nome do usuário",
  "auth.password": "Senha",
  "auth.totpCode": "Código único",
  "auth.signInFailedGeneric":
    "Falha no login. Verifique seus dados de login e tente novamente.",
  "auth.signInRateLimited":
    "Muitas tentativas de login. Aguarde um momento e tente novamente.",
  "auth.signInWithScryerPassword": "Entrar com a senha do Scryer",
  "auth.signInWithJellyfin": "Entrar com Jellyfin / Silo",
  "auth.jellyfinFailed": "Falha no login com o Jellyfin.",
  "auth.signInWithPlex": "Entrar com o Plex",
  "auth.plexFailed": "Falha no login com o Plex.",
  "auth.plexPinFlowPending": "Conclua o login na janela do Plex.",
  "auth.passkeySigningIn": "Entrando com passkey…",
  "auth.passkeyUnsupported": "Este navegador não oferece suporte a passkeys.",
  "auth.passkeyCancelled": "A solicitação de passkey foi cancelada.",
  "auth.totpCodeRequired":
    "Informe seu código único do Scryer para concluir o login.",
  "auth.mfaSetupTitle": "Configurar MFA do Scryer",
  "auth.mfaSetupDescription":
    "Seu login funcionou. Configure agora os códigos únicos do Scryer para que os próximos logins possam ser verificados.",
  "auth.mfaSetupStartFailed": "Não foi possível iniciar a configuração de MFA.",
  "auth.mfaSetupCompleteFailed":
    "Não foi possível concluir a configuração de MFA.",
  "auth.mfaSetupCancel": "Voltar ao login",
  "auth.mfaRecoveryCodesDescription":
    "Guarde estes códigos de recuperação em um lugar seguro. Cada código pode ser usado uma vez se você não conseguir acessar seu autenticador.",
  "auth.continue": "Continuar",
  "auth.logoutButton": "Sair",
  "nav.wanted": "Procurados",
  "wanted.title": "Itens procurados",
  "wanted.refreshing": "Atualizando…",
  "wanted.filterTitle": "Filtro de título",
  "wanted.filterTitlePlaceholder": "Filtrar títulos…",
  "wanted.colLatestDecision": "Última decisão",
  "wanted.totalCount": "{{count}} itens",
  "wanted.colTitle": "Título",
  "wanted.colType": "Tipo",
  "wanted.colStatus": "Status",
  "wanted.colConvergence": "Convergência",
  "wanted.colLastSearch": "Última busca",
  "wanted.colIndexers": "Indexadores",
  "wanted.convergence.searching": "Buscando {{covered}}/{{routed}}",
  "wanted.convergence.converged": "Monitorando RSS",
  "wanted.convergence.convergedHint":
    "Todos os indexadores foram pesquisados — novos lançamentos chegam via RSS. Execute uma busca para verificar novamente.",
  "wanted.convergence.deferred": "Aguardando cota do indexador",
  "wanted.convergence.deferredHint":
    "Todos os indexadores restantes estão em resfriamento ou sem cota; a busca continua automaticamente.",
  "wanted.convergence.queuedHot": "Na fila · recente",
  "wanted.convergence.queuedCold": "Na fila · cauda longa",
  "wanted.searchJobStarted": "Busca iniciada.",
  "wanted.searchJobProgress":
    "{{processed}}/{{total}} etapas de busca concluídas. {{title}}",
  "wanted.searchNoEligibleWork":
    "Nenhum item monitorado precisa ser baixado ou atualizado.",
  "wanted.searchNoAcceptableReleases":
    "Busca concluída; nenhum lançamento aceitável encontrado.",
  "wanted.searchSnapshotMissing":
    "A resposta da busca veio incompleta. Verifique Atividade antes de tentar novamente.",
  "wanted.searchInvalidSeason":
    "Não foi possível identificar esta temporada. Atualize o título e tente novamente.",
  "wanted.searchJobComplete":
    "Busca concluída: {{processed}} pesquisados, {{grabbed}} capturados, {{failed}} falharam.",
  "wanted.searchJobCancelled":
    "Busca cancelada após {{processed}} itens; {{grabbed}} capturados.",
  "wanted.colPhase": "Fase",
  "wanted.colScore": "Pontuação",
  "wanted.searchNow": "Pesquisar agora",
  "wanted.pause": "Pausar",
  "wanted.resume": "Retomar",
  "wanted.actionRecoverMismatch": "Recuperar divergência",
  "wanted.status.wanted": "Procurado",
  "wanted.status.grabbed": "Capturado",
  "wanted.status.completed": "Concluído",
  "wanted.status.paused": "Pausado",
  "wanted.type.movie": "Filme",
  "wanted.type.episode": "Episódio",
  "wanted.type.seriesMovie": "Filme de série",
  "wanted.decision.eligible": "Elegível",
  "wanted.decision.titleMismatch": "Título divergente",
  "wanted.decision.titleYearMismatch": "Ano diferente",
  "wanted.decision.episodicReleaseForMovie": "Episódios, não um filme",
  "wanted.decision.episodeMismatch": "Episódio não corresponde",
  "wanted.decision.categoryMismatch": "Categoria não corresponde",
  "wanted.decision.ambiguousIdentity": "Identidade ambígua",
  "wanted.decision.qualityBlocked": "Bloqueado pela qualidade",
  "wanted.decision.episodeAvailabilityBlocked": "Aguardando a data de exibição",
  "wanted.decision.minimumSeeders": "Seeders insuficientes",
  "wanted.decision.packBelowMissingThreshold":
    "Pacote abaixo do limite de ausentes",
  "wanted.decision.packForSingleEpisode": "Pacote para um único episódio",
  "wanted.decision.upgradeRejected": "Upgrade rejeitado",
  "wanted.decision.pendingDelay": "Atraso pendente",
  "wanted.decision.alreadyActive": "Já ativo",
  "wanted.decision.queuedItemBlocksUpgrade": "Aguardando o download atual",
  "wanted.decision.acceptInitial": "Aceitar inicial",
  "wanted.decision.acceptUpgrade": "Aceitar upgrade",
  "wanted.decision.rejectInsufficientDelta": "Delta insuficiente",
  "wanted.decision.rejectCooldown": "Em espera",
  "wanted.decision.rejectNotAllowed": "Não permitido",
  "wanted.loadingDecisions": "Carregando decisões de lançamento…",
  "wanted.noDecisions": "Nenhuma decisão de lançamento registrada ainda.",
  "wanted.noItems": "Nenhum item procurado encontrado.",
  "wanted.context.movie": "Item procurado do filme",
  "wanted.context.episode": "Item procurado do episódio",
  "wanted.context.seasonEpisode":
    "Item procurado do episódio da temporada {{seasonNumber}}",
  "wanted.context.seriesMovie": "Item procurado de filme de série",
  "wanted.prev": "Anterior",
  "wanted.next": "Próximo",
  "wanted.timeNow": "agora",
  "wanted.timeHoursMinutes": "{{hours}}h {{minutes}}m",
  "wanted.timeMinutes": "{{minutes}}m",
  "wanted.decRelease": "Lançamento",
  "wanted.decDecision": "Decisão",
  "wanted.decScore": "Pontuação",
  "wanted.decDelta": "Diferença",
  "wanted.decSize": "Tamanho",
  "wanted.decDate": "Data",
  "wanted.scoreBreakdown": "Detalhamento da pontuação",
  "wanted.tabWanted": "Itens procurados",
  "wanted.tabCutoff": "Corte não atingido",
  "wanted.tabWaiting": "Aguardando disponibilidade",
  "waiting.title": "Aguardando disponibilidade",
  "waiting.noItems": "Nenhum filme monitorado está aguardando disponibilidade.",
  "cutoff.title": "Atualizações",
  "cutoff.searchAll": "Pesquisar todos",
  "cutoff.searchProgress": "Pesquisando {{current}} de {{total}}…",
  "cutoff.colTitleEpisode": "Título / Episódio",
  "cutoff.colCurrentQuality": "Atual",
  "cutoff.colTargetQuality": "Alvo",
  "cutoff.noItems":
    "Todos os filmes e episódios monitorados atendem ao corte do perfil de qualidade.",
  "cutoff.totalCount": "{{count}} itens abaixo do corte",
  "cutoff.filterFacet": "Tipo",
  "cutoff.allFacets": "Todos os tipos",
  "settings.notifications": "Notificações",
  "settings.notificationChannels": "Canais",
  "settings.notificationSubscriptions": "Assinaturas",
  "settings.notificationChannelCreate": "Adicionar canal",
  "settings.notificationChannelCreateNew": "Criar novo canal",
  "settings.notificationChannelUpdate": "Atualizar canal",
  "settings.notificationSubscriptionCreate": "Adicionar assinatura",
  "settings.notificationSubscriptionCreateNew": "Criar nova inscrição",
  "settings.notificationSubscriptionUpdate": "Atualizar assinatura",
  "settings.notificationChannelConfirmDiscardTitle":
    "Descartar as edições atuais do canal?",
  "settings.notificationChannelConfirmDiscardDescription":
    "As edições atuais do canal de notificação serão perdidas.",
  "settings.notificationSubscriptionConfirmDiscardTitle":
    "Descartar as edições atuais da inscrição?",
  "settings.notificationSubscriptionConfirmDiscardDescription":
    "As edições atuais da inscrição de notificação serão perdidas.",
  "settings.notificationNoChannels": "Nenhum canal de notificação configurado.",
  "settings.notificationNoSubscriptions":
    "Nenhuma assinatura de notificação configurada.",
  "settings.notificationEventType": "Tipo de evento",
  "settings.notificationScope": "Escopo",
  "settings.notificationScope.global": "Global",
  "settings.notificationScope.facet": "Faceta",
  "settings.notificationScope.title": "Título",
  "settings.notificationScopeId": "ID do escopo",
  "settings.notificationScopeIdPlaceholderTitle": "ID do título",
  "settings.notificationChannel": "Canal",
  "settings.notificationTest": "Testar",
  "settings.notificationTestSuccess":
    "Notificação de teste enviada com sucesso.",
  "settings.notificationTestFailed": "A notificação de teste falhou.",
  "settings.notificationProviderType": "Tipo de provedor",
  "settings.notificationNoProviders":
    "Nenhum plugin de notificação instalado. Instale um plugin de notificação na página de Plugins.",
  "settings.notificationJellyfinSubscriptionHint":
    "Importação concluída é o gatilho usual de verificação do Jellyfin / Silo após a importação. Somente eventos do Jellyfin / Silo que podem atualizar a biblioteca estão disponíveis aqui.",
  "settings.notificationEvent.grab": "Lançamento obtido",
  "settings.notificationEvent.download": "Falha no download",
  "settings.notificationEvent.upgrade": "Atualização importada",
  "settings.notificationEvent.importComplete": "Importar concluídos",
  "settings.notificationEvent.importRejected": "Importação bloqueada",
  "settings.notificationEvent.rename": "Arquivo renomeado",
  "settings.notificationEvent.titleAdded": "Título adicionado",
  "settings.notificationEvent.titleDeleted": "Título excluído",
  "settings.notificationEvent.titleMoved": "Título movido",
  "settings.notificationEvent.fileDeleted": "Arquivo excluído",
  "settings.notificationEvent.fileRestored": "Arquivo restaurado",
  "settings.notificationEvent.fileDeletedForUpgrade":
    "Arquivo excluído para atualização",
  "settings.notificationEvent.postProcessingCompleted":
    "Pós-processamento concluído",
  "settings.notificationEvent.subtitleDownloaded": "Legenda baixada",
  "settings.notificationEvent.subtitleSearchFailed":
    "Falha na pesquisa de legendas",
  "settings.notificationEvent.mediaRequestSubmitted":
    "Solicitação de mídia enviada",
  "settings.notificationEvent.mediaRequestApproved":
    "Solicitação de mídia aprovada",
  "settings.notificationEvent.mediaRequestRejected":
    "Solicitação de mídia rejeitada",
  "settings.notificationEvent.mediaRequestCanceled":
    "Solicitação de mídia cancelada",
  "settings.notificationEvent.healthIssue": "Problema de saúde",
  "settings.notificationEvent.healthRestored": "Saúde restaurada",
  "settings.notificationEvent.applicationUpdate": "Atualização do aplicativo",
  "settings.notificationEvent.manualInteractionRequired":
    "Interação manual necessária",
  "settings.notificationEvent.test": "Notificação de teste",
  "settings.notificationEvent.listTitleAdded": "Título adicionado por lista",
  "settings.notificationEvent.listRequestSubmitted":
    "Solicitação de lista enviada",
  "settings.notificationEvent.listItemHeld": "Item de lista retido",
  "settings.notificationEvent.listTitleLeft": "Título saiu da lista",
  "settings.notificationEvent.listSyncFailed":
    "Falha na sincronização da lista",
  "settings.notificationEvent.listUnfollowed": "Lista deixada de seguir",
  "status.notificationChannelCreated": "Canal de notificação salvo.",
  "status.notificationChannelUpdated": "Canal de notificação atualizado.",
  "status.notificationChannelDeleted":
    "Canal de notificação {{name}} excluído.",
  "status.notificationSubscriptionCreated": "Assinatura de notificação salva.",
  "status.notificationSubscriptionUpdated":
    "Assinatura de notificação atualizada.",
  "status.notificationSubscriptionDeleted":
    "Assinatura de notificação excluída.",
  "status.editingNotificationChannel": "Editando canal {{name}}",
  "status.deletingNotificationChannel":
    "Excluir canal de notificação {{name}}?",
  "status.editingNotificationSubscription": "Editando assinatura",
  "status.deletingNotificationSubscription":
    "Excluir esta assinatura de notificação?",
  "wanted.tabPending": "Pendentes",
  "pending.title": "Lançamentos pendentes",
  "pending.noItems": "Sem lançamentos pendentes.",
  "pending.colRelease": "Lançamento",
  "pending.colScore": "Pontuação",
  "pending.colSize": "Tamanho",
  "pending.colIndexer": "Indexador",
  "pending.colAddedAt": "Adicionado",
  "pending.colDelayUntil": "Disponível",
  "pending.colReason": "Motivo",
  "pending.colRole": "Função",
  "pending.role.primary": "Principal",
  "pending.role.fallback": "Alternativa",
  "pending.status.needsReview": "Precisa de revisão",
  "pending.phase.needsReview": "Revisão",
  "pending.forceGrab": "Baixar agora",
  "pending.dismiss": "Dispensar",
  "pending.grabbed": "Lançamento baixado.",
  "pending.grabRejected":
    "Captura rejeitada — o lançamento está bloqueado ou indisponível.",
  "pending.dismissed": "Lançamento dispensado.",
  "setup.welcomeTitle": "Bem-vindo ao Scryer",
  "setup.welcomeDescription": "Vamos configurar o essencial para começar.",
  "setup.freshSetup": "Configurar do zero",
  "setup.freshSetupDescription":
    "Configure caminhos de mídia, instale provedores como qBittorrent e adicione clientes e indexadores passo a passo.",
  "setup.importSetup": "Importar do Sonarr / Radarr",
  "setup.importSetupDescription":
    "Traga sua configuração existente para o Scryer.",
  "setup.restoreSetup": "Restaurar de backup",
  "setup.restoreSetupDescription":
    "Envie um pacote de backup do Scryer e restaure esta instância nova.",
  "setup.stepPersona": "Perfil",
  "setup.stepMediaPaths": "Caminhos de mídia",
  "setup.stepPlugins": "Plugins",
  "setup.stepDownloadClient": "Cliente de download",
  "setup.stepIndexer": "Indexador",
  "setup.stepSummary": "Resumo",
  "setup.stepConnect": "Conectar",
  "setup.stepRestore": "Restaurar",
  "setup.restoreTitle": "Restaurar de um pacote de backup",
  "setup.restoreDropTargetTitle": "Arraste e solte um pacote de backup aqui",
  "setup.restoreDropTargetFormats":
    "Somente backups criptografados .enc são aceitos.",
  "setup.restoreSelectFile": "Selecionar arquivo",
  "setup.restoreClearFile": "Limpar seleção",
  "setup.restoreNoFile": "Escolha um pacote de backup para continuar.",
  "setup.restorePasswordRequired":
    "Digite a senha do pacote antes de continuar.",
  "setup.restoreInspect": "Inspecionar pacote",
  "setup.restoreApply": "Restaurar agora",
  "setup.restoreChooseAnother": "Escolher outro pacote",
  "setup.restoreSummaryTitle": "Conteúdo do pacote",
  "setup.restoreConfirmDescription":
    "Isso substitui o banco de dados da configuração nova, grava os segredos restaurados da instância e reinicia o Scryer na instância restaurada.",
  "setup.restoreRefusal.deadlineExceeded":
    "A restauração ultrapassou o limite de uma hora e foi interrompida com segurança. Tente novamente.",
  "setup.restoreRefusal.maintenanceActive":
    "Uma restauração ou recuperação já está em andamento. Aguarde a conclusão.",
  "setup.restoreRefusal.interrupted":
    "A restauração foi interrompida antes de terminar. Tente novamente.",
  "setup.restoreRefusal.attemptNotFound":
    "Esta tentativa de restauração não existe mais. Inicie a restauração novamente.",
  "setup.restoreRefusal.recoveryRequired":
    "Não foi possível confirmar que a restauração é segura. Verifique os logs do servidor antes de tentar novamente.",
  "setup.restoreRefusal.operationInvalid":
    "As solicitações de restauração devem ser enviadas isoladamente. Recarregue a página e tente novamente.",
  "setup.restoreRefusal.restartFailed":
    "A restauração foi preparada, mas o Scryer não conseguiu reiniciar nela. Tentar restaurar novamente executa a reinicialização outra vez sem preparar o backup duas vezes; ou reinicie o Scryer para concluir.",
  "setup.restoreCreatedAt": "Criado em",
  "setup.restoreSourceVersion": "Versão de origem",
  "setup.restoreSourceEngine": "Mecanismo de origem",
  "setup.restoreMigrationKey": "Chave de migração de origem",
  "setup.restoreTotalRows": "Total de linhas",
  "setup.personaTitle": "Preferências de qualidade",
  "setup.personaDescription":
    "Escolha um alvo de qualidade e foco de pontuação para cada tipo de conteúdo.",
  "setup.facetMovies": "Filmes",
  "setup.facetSeries": "Séries",
  "setup.facetAnime": "Anime",
  "setup.qualityTarget": "Qualidade",
  "setup.scoringFocus": "Perfil",
  "setup.personaBalancedDesc":
    "Padrões razoáveis para a maioria. Boa qualidade sem perseguir remux.",
  "setup.personaAudiophileDesc":
    "Máxima fidelidade. Prioriza BluRay, remux, áudio sem perdas, HDR e arquivos grandes.",
  "setup.personaEfficientDesc":
    "Melhor qualidade por GB. Prefere x265, WEB-DL, encodes compactos.",
  "setup.personaCompatibleDesc":
    "Funciona em tudo. H.264 sobre H.265, evita Dolby Vision, ampla compatibilidade.",
  "setup.pluginsTitle": "Instale os provedores que deseja usar",
  "setup.pluginsDescription":
    "Alguns serviços, como qBittorrent, são adicionados como plugins antes de poderem ser configurados no Scryer.",
  "setup.pluginsBuiltInTitle": "Já incluídos",
  "setup.pluginsBuiltInDescription":
    "NZBGet e SABnzbd estão prontos para configurar sem instalar nada extra.",
  "setup.pluginsAvailableHint":
    "Instale os plugins oficiais que planeja usar neste host. Você pode alterá-los depois em Configurações.",
  "setup.pluginsNoneFound":
    "Nenhum plugin encontrado. Atualize o registro ou continue com os provedores integrados.",
  "setup.recommendedHeading": "Recomendados",
  "setup.recommendedHint":
    "Os plugins de que a maioria das instalações precisa. Instale os que correspondem ao seu uso do Scryer.",
  "setup.recommendedArchiveTitle": "Extração de arquivos compactados",
  "setup.recommendedArchiveReason":
    "Instale se você usa torrents ou baixa legendas. Ambos costumam vir compactados em arquivos RAR ou ZIP.",
  "setup.recommendedQbittorrentTitle": "qBittorrent",
  "setup.recommendedSubtitlesTitle": "Legendas",
  "setup.recommendedSubtitlesReason":
    "Instale se o Scryer gerencia suas legendas. O Enhanced Sync sincroniza as legendas com o vídeo, o OpenSubtitles cobre filmes e TV, e o Jimaku e o AnimeTosho cobrem anime.",
  "setup.recommendedAdvancedIndexersTitle": "Indexadores avançados",
  "setup.recommendedAdvancedIndexersReason":
    "Instale se você usa os indexadores mais complexos do Prowlarr, aqueles baseados no mecanismo Cardigann.",
  "setup.recommendedMediaServerTitle": "Servidor de mídia",
  "setup.recommendedMediaServerReason":
    "Atualiza seu servidor de mídia quando o Scryer importa algo. Escolha o que você usa.",
  "setup.rulePacksHeading": "Pacotes de regras",
  "setup.rulePacksHint":
    "Regras de pontuação da comunidade que ajudam o Scryer a escolher o melhor lançamento. Você pode ajustá-las depois em Configurações → Regras.",
  "setup.rulePackTrashTitle": "TRaSH Guides",
  "setup.rulePackTrashReason":
    "Pontua lançamentos segundo as recomendações do TRaSH Guides para grupos de lançamento, áudio, HDR, tamanho e lançamentos indesejados.",
  "setup.rulePackSeadexTitle": "SeaDex",
  "setup.rulePackSeadexReason":
    "Ative se você coleciona anime. Prefere os lançamentos que o SeaDex lista como os melhores disponíveis.",
  "setup.rulePackUnavailable":
    "Indisponível no momento. Atualize o registro para tentar novamente.",
  "setup.otherPluginsHeading": "Mais plugins",
  "setup.mediaPathsTitle": "Onde sua mídia está armazenada?",
  "setup.mediaPathsDescription":
    "Defina as pastas raiz onde o Scryer organizará seus filmes e séries.",
  "setup.moviesPath": "Caminho de filmes",
  "setup.seriesPath": "Caminho de séries",
  "setup.animePath": "Caminho de anime",
  "setup.optional": "(opcional)",
  "setup.browse": "Navegar",
  "setup.addMediaFolder": "Adicionar pasta",
  "setup.removeMediaFolder": "Remover pasta",
  "setup.mediaPathsNoneChosen":
    "Nenhuma pasta escolhida, então esta biblioteca mantém as pastas que já tem.",
  "setup.mediaPathNotReachable": "Ainda não acessível",
  "setup.mediaPathsNotReachableWarning":
    "Alguns caminhos de mídia ainda não estão acessíveis. Eles foram salvos e podem ser alterados depois em Configurações.",
  "setup.mediaPathsStoredRootsLoaded":
    "As pastas salvas das suas bibliotecas foram carregadas e substituíram a lista. Revise as pastas e pressione Avançar novamente.",
  "setup.mediaPathsVerificationUnavailable":
    "Não foi possível verificar estes caminhos. Você pode continuar e alterá-los depois em Configurações.",
  "setup.downloadClientTitle": "Adicionar um cliente de download",
  "setup.downloadClientDescription":
    "O Scryer envia os downloads para o seu cliente preferido. Os plugins instalados no passo anterior aparecerão aqui.",
  "setup.indexerTitle": "Adicionar um indexador",
  "setup.indexerDescription":
    "Os indexadores fornecem o banco de dados de lançamentos que o Scryer pesquisa.",
  "setup.summaryTitle": "Tudo pronto",
  "setup.summaryDescription":
    "Aqui está o que você configurou. Você pode alterar qualquer coisa depois em Configurações.",
  "setup.summaryPersona": "Perfil",
  "setup.summaryMediaPaths": "Caminhos de mídia",
  "setup.summaryDownloadClient": "Cliente de download",
  "setup.summaryIndexer": "Indexador",
  "setup.next": "Próximo",
  "setup.back": "Voltar",
  "setup.finish": "Finalizar configuração",
  "setup.importOnly": "Importar apenas",
  "setup.importAndScan": "Importar e escanear",
  "setup.connectionSuccess": "Conexão bem-sucedida",
  "setup.connectionFailed": "Conexão falhou",
  "setup.saved": "Salvo",
  "setup.required": "Este campo é obrigatório",
  "setup.skip": "Pular",
  "setup.skipSetup": "Pular configuração completa",
  "setup.skipping": "Pulando…",
  "setup.findApiKey": "Encontre sua chave da API",
  "setup.connectAndScan": "Conectar e verificar",
  "setup.connectError": "Conexão falhou",
  "setup.connected": "conectado",
  "setup.notSupported": "Não suportado",
  "setup.importing": "Importando…",
  "setup.summaryImportedClients": "Clientes de download importados",
  "setup.summaryImportedIndexers": "Indexadores importados",
  "setup.monitorWarmupTitle":
    "Preparando a importação do estado de monitoramento",
  "setup.monitorWarmupDescription":
    "O Scryer está obtendo o status de monitoramento em segundo plano para que a etapa final de importação seja mais rápida.",
  "setup.monitorWarmupQueued": "Aguardando detalhes do progresso…",
  "setup.monitorWarmupLoadingIndexers": "Descobrindo indexadores",
  "setup.monitorWarmupLoadingMovies": "Carregando filmes",
  "setup.monitorWarmupLoadingSeries": "Carregando séries",
  "setup.monitorWarmupLoadingEpisodes": "Carregando episódios",
  "setup.monitorWarmupBuildingSnapshot": "Criando snapshot",
  "setup.monitorWarmupReady": "Pronto",
  "setup.monitorWarmupFailed":
    "A preparação em segundo plano encontrou um erro. O Scryer tentará novamente quando você iniciar a importação.",
  "setup.monitorWarmupCanceled":
    "A preparação em segundo plano foi cancelada. O Scryer a reiniciará se necessário.",
  "setup.importFinalizeFailed":
    "O Scryer não conseguiu terminar de preparar o estado de monitoramento para esta importação.",
  "setup.apiKeyMasked":
    "Sonarr/Radarr oculta esta chave da API. Digite-a manualmente para continuar a importação:",
  "setup.stepLibraries": "Bibliotecas",
  "setup.stepQuality": "Qualidade",
  "setup.stepSources": "Fontes",
  "setup.continue": "Continuar",
  "setup.finishImport": "Concluir importação",
  "setup.connectMultiTitle": "Conectar ao Sonarr, Radarr e Prowlarr",
  "setup.connectMultiDescription":
    "Adicione a URL e a chave de API de cada instância da qual o Scryer deve importar. Conecte mais de uma de cada — pelo menos uma é obrigatória.",
  "setup.librariesTitle": "Bibliotecas e mapeamento",
  "setup.librariesDescription":
    "Crie uma biblioteca para cada forma como você quer organizar o conteúdo e, em seguida, mapeie cada raiz de origem para ela.",
  "setup.qualityPersonaTitle": "Qualidade e persona",
  "setup.qualityPersonaDescription":
    "Escolha o perfil de qualidade e a persona de ajuste para cada biblioteca que você mapeou.",
  "setup.sourcesTitle": "Clientes e indexadores",
  "setup.sourcesDescription":
    "Escolha quais clientes de download e indexadores trazer.",
  "setup.importReadyTitle": "Pronto para importar",
  "setup.importReadyDescription": "Revise tudo antes que o Scryer importe.",
  "setup.addInstance": "Adicionar {{product}}",
  "setup.instanceName": "Nome da instância",
  "setup.unnamedInstance": "Instância sem nome",
  "setup.removeInstance": "Remover instância",
  "setup.testing": "Testando…",
  "setup.couldntConnect": "Não foi possível conectar",
  "setup.enterUrlAndKey": "Digite a URL e a chave de API para verificar",
  "setup.apiKeyHelpHint": "Settings → General",
  "setup.secretDraftOtherUserWarning":
    "Outro usuário tem um rascunho de importação salvo. Inserir suas próprias chaves aqui substituirá as credenciais salvas dele.",
  "setup.sourceRoots": "Raízes de origem",
  "setup.addSourceRoot": "Adicionar raiz de origem",
  "setup.chooseFolder": "Escolher pasta…",
  "setup.unmappedCountOne": "1 não mapeada",
  "setup.unmappedCountMany": "{{count}} não mapeadas",
  "setup.allRootsMapped":
    "Todas as raízes de origem mapeadas — arraste uma de volta para cá para desatribuí-la",
  "setup.dragRootIntoLibrary": "Arraste cada raiz para uma biblioteca",
  "setup.dropRootsHere": "Solte as raízes aqui",
  "setup.removeSourceRoot": "Remover raiz de origem",
  "setup.manualRootPathAria": "Caminho manual da raiz de origem",
  "setup.renameLibraryAria": "Renomear {{name}}",
  "setup.previewLoading": "Carregando raízes de origem das suas instâncias…",
  "setup.previewError": "Não foi possível carregar as raízes de origem.",
  "setup.retry": "Tentar novamente",
  "setup.noCompatibleLibrary": "Ainda não há biblioteca compatível.",
  "setup.createFacetLibrary": "Criar uma biblioteca de {{facet}}",
  "setup.addLibrary": "Adicionar biblioteca",
  "setup.newLibraryFor": "Nova biblioteca para…",
  "setup.cancel": "Cancelar",
  "setup.renameLibrary": "Renomear",
  "setup.renameInstance": "Renomear",
  "setup.deleteLibrary": "Excluir biblioteca",
  "setup.remap": "Remapear",
  "setup.assignToLibrary": "Atribuir à biblioteca",
  "setup.moveToAnotherLibrary": "Mover para outra biblioteca",
  "setup.assignSheetTitle": "Atribuir à biblioteca",
  "setup.moveToUnassigned": "Mover para não atribuídas",
  "setup.noPathSet": "(nenhum caminho definido)",
  "setup.remapTitle": "Remapear caminho",
  "setup.remapExplain":
    "O Scryer mantém o caminho informado pelo {{instance}} como procedência, para poder reaplicar corretamente o status de monitoramento. Se esses arquivos estiverem em outro caminho no host do Scryer, defina-o abaixo.",
  "setup.remapAsReported": "Como informado pela origem",
  "setup.remapScryerHostPath": "Caminho no host do Scryer",
  "setup.remapResetToSource": "Redefinir para a origem",
  "setup.remapSave": "Salvar remapeamento",
  "setup.mappedPathValidationChecking":
    "Verificando se o Scryer consegue acessar cada caminho de origem mapeado…",
  "setup.invalidMappedPathTitle":
    "O Scryer não consegue acessar este caminho de origem mapeado",
  "setup.invalidMappedPathsTitle":
    "O Scryer não consegue acessar {{count}} caminhos de origem mapeados",
  "setup.invalidMappedPathsHelp":
    "Essas raízes estão atribuídas, mas seus caminhos não estão visíveis para o Scryer. Remapeie cada uma para a pasta equivalente no host do Scryer antes de continuar.",
  "setup.remapInvalidRootAria": "Remapear {{name}} de {{path}}",
  "setup.library": "Biblioteca",
  "setup.qualityProfile": "Perfil de qualidade",
  "setup.persona": "Perfil",
  "setup.qualityNoLibraries":
    "Mapeie pelo menos uma raiz de origem para uma biblioteca para definir a qualidade dela.",
  "setup.persona.balanced.name": "Equilibrado",
  "setup.persona.balanced.desc": "Boa qualidade com tamanho razoável",
  "setup.persona.audiophile.name": "Audiófilo",
  "setup.persona.audiophile.desc": "Fidelidade máxima, arquivos maiores",
  "setup.persona.efficient.name": "Eficiente",
  "setup.persona.efficient.desc": "Codificações menores, economia de disco",
  "setup.persona.compatible.name": "Compatível",
  "setup.persona.compatible.desc":
    "Favorece reprodução direta, ampla compatibilidade",
  "setup.downloadClients": "Clientes de download",
  "setup.indexers": "Indexadores",
  "setup.merged": "MESCLADO",
  "setup.from": "DE",
  "setup.passwordRequired": "A senha é obrigatória.",
  "setup.indexerApiKeyHelpLink": "Encontre a chave de API do seu indexador",
  "setup.provenanceSource": "Origem",
  "setup.provenanceScryer": "Scryer",
  "setup.sourcesLoading": "Carregando clientes e indexadores…",
  "setup.duplicatesMerged": "Duplicatas mescladas entre instâncias",
  "setup.summaryLibraries": "Bibliotecas",
  "setup.summaryLibrariesDetail": "Em Filmes, Séries e Anime",
  "setup.summaryInstancesConnected": "Instâncias conectadas",
  "setup.summaryInstancesConnectedDetail":
    "{{sonarr}} Sonarr · {{radarr}} Radarr",
  "setup.summaryRootsMapped": "Raízes de origem mapeadas",
  "setup.summaryRootsMappedDetail": "Direcionadas a uma biblioteca do Scryer",
  "setup.summaryPathsRemapped": "Caminhos remapeados",
  "setup.summaryPathsRemappedDetail":
    "Procedência mantida para o status de monitoramento",
  "setup.summaryClientsMerged": "Mesclados entre instâncias",
  "setup.summaryIndexersEnabled": "Compatíveis e ativados",
  "settings.runSetupWizard": "Executar assistente de configuração",
  "history.title": "Histórico",
  "history.empty": "Nenhum evento no histórico",
  "history.loadError": "Não foi possível carregar o histórico.",
  "history.retry": "Tentar novamente",
  "history.event": "Evento",
  "history.initial": "Inicial",
  "history.upgrade": "Atualização",
  "history.prospectiveEpisodes": "Episódios previstos",
  "history.titleColumn": "Título",
  "history.date": "Data",
  "history.actor": "Autor",
  "history.allEvents": "Todos os eventos",
  "history.eventTypes": "Tipos de evento",
  "history.eventTypesSelected": "{{count}} tipos de evento",
  "history.grabbed": "Obtido",
  "history.downloadFailed": "Falha no download",
  "history.blocklisted": "Bloqueado",
  "history.scanned": "Verificado",
  "history.imported": "Importado",
  "history.importFailed": "Falha na importação",
  "history.importSkipped": "Importação ignorada",
  "history.importRejectedByRule": "Rejeitada por regra",
  "history.downloadCompleted": "Baixado",
  "history.fileUpgraded": "Atualizado",
  "history.fileRecycled": "Enviado à lixeira",
  "history.fileDeleted": "Excluído",
  "history.fileRestored": "Restaurado",
  "history.fileRenamed": "Renomeado",
  "history.titleMoved": "Movido",
  "history.rematched": "Remapeado",
  "history.seedingStarted": "Semeando",
  "history.seedingCompleted": "Semeadura concluída",
  "history.subtitleDownloaded": "Legenda baixada",
  "history.subtitleFailed": "Falha na legenda",
  "history.subtitleDeleted": "Legenda excluída",
  "history.subtitleBlocklisted": "Legenda bloqueada",
  "history.downloadIgnored": "Ignorado",
  "history.downloadMissing": "Não visível no cliente",
  "history.actions": "Ações",
  "history.expandDetails": "Expandir detalhes do evento",
  "history.collapseDetails": "Recolher detalhes do evento",
  "history.collectionId": "ID da coleção",
  "history.episodeCountSingle": "1 episódio",
  "history.episodeCountMultiple": "{{count}} episódios",
  "history.unknownEvent": "Desconhecido",
  "history.noMore": "Sem mais eventos",
  "history.pageRange": "{{start}}–{{end}}",
  "history.loadMore": "Carregar mais",
  "history.placement": "Posicionamento",
  "history.placementHardLink": "Hard link criado",
  "history.placementCopy": "Copiado",
  "history.placementSymlink": "Link simbólico criado",
  "history.placementRenamed": "Movido para o lugar",
  "history.placementAlreadyPresent": "Já está na biblioteca",
  "history.linkFallbackFailed": "Copiado porque o hard link falhou",
  "history.linkFallbackNotPossible":
    "Copiado porque um hard link não é possível aqui",
  "history.linkFallbackUnverifiable":
    "Copiado porque não foi possível verificar o hard link",
  "history.linkFallbackError": "erro {{code}}",
  "indexerErrors.title": "Histórico de erros de indexadores",
  "indexerErrors.scopedTitle": "{{indexer}} — histórico de erros",
  "indexerErrors.history": "Histórico de erros",
  "indexerErrors.refresh": "Atualizar",
  "indexerErrors.retry": "Tentar novamente",
  "indexerErrors.loading": "Carregando erros de indexadores…",
  "indexerErrors.loadingResponse": "Carregando a resposta capturada…",
  "indexerErrors.loadMore": "Carregar mais",
  "indexerErrors.noMore": "Não há mais respostas capturadas",
  "indexerErrors.loadError":
    "Não foi possível carregar o histórico de erros de indexadores.",
  "indexerErrors.detailLoadError":
    "Não foi possível carregar a resposta capturada.",
  "indexerErrors.detailMissing":
    "Esta resposta capturada não está mais disponível.",
  "indexerErrors.empty":
    "Nenhum erro de indexador foi registrado nos últimos 30 dias.",
  "indexerErrors.retentionNotice":
    "Os erros de indexadores são mantidos por 30 dias. As respostas HTTP incluem os cabeçalhos e o corpo capturados; falhas de transporte mantêm apenas diagnósticos.",
  "indexerErrors.occurred": "Ocorrido em",
  "indexerErrors.indexer": "Indexador",
  "indexerErrors.operation": "Operação",
  "indexerErrors.http": "HTTP",
  "indexerErrors.classification": "Classificação",
  "indexerErrors.message": "Mensagem",
  "indexerErrors.contentType": "Tipo de conteúdo",
  "indexerErrors.providerCode": "Código do provedor {{code}}",
  "indexerErrors.expand": "Expandir resposta capturada",
  "indexerErrors.collapse": "Recolher resposta capturada",
  "indexerErrors.response": "Resposta HTTP capturada",
  "indexerErrors.noHttpResponse":
    "Nenhuma resposta HTTP foi recebida; esta falha de transporte tem apenas detalhes de diagnóstico.",
  "indexerErrors.headers": "Cabeçalhos da resposta",
  "indexerErrors.noHeaders": "Nenhum cabeçalho de resposta foi capturado.",
  "indexerErrors.body": "Corpo da resposta",
  "indexerErrors.formatted": "Formatado",
  "indexerErrors.raw": "Bruto",
  "indexerErrors.redacted": "[ocultado antes do armazenamento]",
  "indexerErrors.base64Value": "Base64",
  "indexerErrors.previewTruncated":
    "Prévia limitada ao primeiro 1 MiB de {{size}}. Baixe o corpo completo para inspecionar todos os bytes capturados.",
  "indexerErrors.emptyBody": "O corpo da resposta está vazio.",
  "indexerErrors.binaryBody":
    "Esta resposta de {{size}} não é UTF-8 válido. Baixe-a para inspecionar os bytes capturados.",
  "indexerErrors.downloadFullBody": "Baixar corpo completo",
  "settings.autoBackupsTitle": "Backups automáticos",
  "settings.autoBackupsDisabledMissingKeyToastTitle":
    "Os backups automáticos foram desativados",
  "settings.autoBackupsDisabledMissingKeyToastDescription":
    "Os backups automáticos agora exigem uma chave de backup salva. Abra Backups para definir uma chave e reativá-los.",
  "settings.autoBackupsDisabledMissingKeyToastAction": "Abrir Backups",
  "settings.autoBackupsTime": "Horário do backup diário",
  "settings.autoBackupsHour": "Hora",
  "settings.autoBackupsMinute": "Minuto",
  "settings.autoBackupsNextRun": "Próximo backup automático",
  "settings.autoBackupsNextRunNeedsKey": "Desativado (salve a senha primeiro)",
  "settings.autoBackupsKeyLabel": "Chave de backup automático",
  "settings.autoBackupsKeyHelpLabel": "Sobre a chave de backup automático",
  "settings.autoBackupsSetKey": "Definir chave de backup automático",
  "settings.autoBackupsKeyAlreadySetHint": "(chave de backup já definida)",
  "settings.autoBackupsKeyCleared": "Chave de backup removida.",
  "settings.autoBackupsClearKeyTitle": "Remover a chave de backup?",
  "settings.autoBackupsClearKeyConfirm":
    "A chave de backup automático salva será removida. Os backups existentes feitos com ela ainda precisam dela para serem restaurados.",
  "settings.autoBackupsClearKeyConfirmBackupsOff":
    "A chave de backup automático salva será removida e os backups automáticos serão desativados até que uma nova chave seja salva. Os backups existentes feitos com ela ainda precisam dela para serem restaurados.",
  "settings.autoBackupsKeyClearedBackupsOff":
    "Chave de backup removida. Os backups automáticos ficam desativados até que uma nova chave seja salva.",
  "settings.autoBackupsKeyHelp":
    "Deixe o campo em branco para manter a chave salva atual. Digite um novo valor com pelo menos {{count}} caracteres que não sejam espaços para substituí-la.",
  "settings.autoBackupsKeyRequired":
    "Os backups automáticos exigem uma chave de backup salva com pelo menos {{count}} caracteres que não sejam espaços.",
  "settings.autoBackupsKeyTooShort":
    "As chaves de backup automático devem ter pelo menos {{count}} caracteres que não sejam espaços.",
  "settings.autoBackupsShowKey": "Mostrar chave de backup automático",
  "settings.autoBackupsHideKey": "Ocultar chave de backup automático",
  "settings.autoBackupsSaved": "Configurações de backup automático salvas.",
  "settings.backupLocationTitle": "Local dos backups",
  "settings.backupLocationCustomPath": "Pasta de backup",
  "settings.backupLocationBrowse": "Procurar",
  "settings.backupLocationEffectivePath": "Os backups são salvos em",
  "settings.backupLocationReset": "Usar padrão",
  "settings.backupLocationResetTitle": "Usar a pasta de backup padrão?",
  "settings.backupLocationResetConfirm":
    "Os novos backups serão salvos em {{path}}. Os backups existentes permanecem onde estão e ficam ocultos até você voltar a essa pasta.",
  "settings.backupLocationPickerTitle": "Selecionar pasta de backup",
  "settings.backupLocationSaved": "Local dos backups salvo.",
  "settings.backupsEmpty": "Nenhum backup criado ainda.",
  "settings.backupsCreate": "Criar backup",
  "settings.backupsCreateTitle": "Criar pacote de backup",
  "settings.backupsCreateDescription":
    "Proteja este backup com uma senha. A mesma senha será exigida na restauração.",
  "settings.backupsConfirmPassword": "Confirmar senha",
  "settings.backupsPasswordMismatch": "As senhas não coincidem",
  "settings.backupsQueued":
    "A criação do backup foi iniciada em segundo plano.",
  "settings.backupsDeletedCount": "{{count}} backup(s) excluído(s).",
  "settings.backupsDeleteFailedCount": "Falha ao excluir {{count}} backup(s).",
  "settings.backupsCreating": "Criando",
  "settings.backupsReady": "Pronto",
  "settings.backupsInvalid": "Inválido",
  "settings.backupsFailed": "Falhou",
  "settings.backupsEncrypted": "Criptografado",
  "settings.backupsPlaintext": "Texto simples",
  "settings.backupsManual": "Manual",
  "settings.backupsAutomatic": "Automático",
  "settings.backupsDownload": "Baixar",
  "settings.backupsDelete": "Excluir",
  "settings.backupsDeleteConfirm":
    "Excluir este pacote de backup do servidor? Cópias já baixadas não serão afetadas.",
  "settings.backupsDeleteSelected": "Excluir selecionados",
  "settings.backupsDeleteSelectedConfirm":
    "Excluir {{count}} pacotes de backup selecionados do servidor? Cópias já baixadas não serão afetadas.",
  "settings.backupsSelect": "Selecionar {{name}}",
  "settings.backupsSelectAll": "Selecionar todos os backups",
  "settings.unsavedBackupChangesTitle": "Configurações de backup não salvas",
  "settings.unsavedBackupChangesConfirm":
    "Você tem alterações não salvas nas configurações de backup. Sair sem salvar?",
  "settings.recycleBin": "Lixeira",
  "settings.recycleBinEnabled": "Ativar lixeira",
  "settings.recycleBinEnabledHelp":
    "Arquivos de mídia excluídos e substituídos vão para a lixeira antes da remoção permanente.",
  "settings.recycleBinEnabledReadonly":
    "O status da lixeira é controlado por usuários que podem gerenciar a configuração.",
  "settings.recycleBinPath": "Pasta da lixeira",
  "settings.recycleBinPathPlaceholder":
    ".scryer-recycle em cada raiz de biblioteca",
  "settings.recycleBinPathHelp":
    "Deixe em branco para usar uma pasta .scryer-recycle dentro de cada raiz de biblioteca. Uma pasta personalizada deve ser um caminho absoluto fora de todas as raízes de biblioteca.",
  "settings.recycleBinPathFilesystemWarning":
    "Mantenha a pasta no mesmo sistema de arquivos da sua mídia. Em outro sistema de arquivos, enviar à lixeira copia cada arquivo e depois exclui o original, o que é mais lento e quebra os hardlinks compartilhados com o seu cliente de download.",
  "settings.recycleBinSection": "Gerencie arquivos de mídia reciclados",
  "settings.recycleBinLibraryFilter": "Bibliotecas",
  "settings.recycleBinEmpty": "A lixeira está vazia.",
  "settings.recycleBinNoManageableLibraries":
    "Nenhuma biblioteca está disponível para gerenciar itens da lixeira.",
  "settings.recycleBinRestore": "Restaurar",
  "settings.recycleBinDelete": "Excluir",
  "settings.recycleBinEmptyAll": "Esvaziar Lixeira",
  "settings.recycleBinEmptyConfirm":
    "Excluir permanentemente {{count}} itens na visualização atual da lixeira? Isto não pode ser desfeito.",
  "settings.recycleBinReason": "Motivo",
  "settings.recycleBinSize": "Tamanho",
  "settings.recycleBinRecycled": "Reciclado",
  "settings.recycleBinScheduledDeletion": "Exclusão agendada",
  "settings.recycleBinFilterPlaceholder":
    "Filtrar por nome de arquivo ou título",
  "settings.recycleBinFilterAria":
    "Filtrar arquivos da lixeira por nome de arquivo ou título",
  "settings.recycleBinSelectedCount": "{{count}} selecionados",
  "settings.recycleBinRestoreSelected": "Restaurar selecionados",
  "settings.recycleBinDeleteSelected": "Excluir selecionados",
  "settings.recycleBinClearSelection": "Limpar seleção",
  "settings.recycleBinNoFilterMatches":
    "Nenhum arquivo da lixeira corresponde a este filtro.",
  "settings.recycleBinSelectAllFiltered":
    "Selecionar todos os arquivos filtrados da lixeira",
  "settings.recycleBinSelectTitle": "Selecionar {{title}}",
  "settings.recycleBinSelectFile": "Selecionar {{name}}",
  "settings.recycleBinUnassociatedFiles": "Arquivos não associados",
  "settings.recycleBinHistory": "Histórico do título relacionado",
  "settings.recycleBinHistoryFor": "Mostrar histórico relacionado de {{name}}",
  "settings.recycleBinHistoryEmpty":
    "Nenhum histórico vinculado está disponível nesta instância. O título ou os eventos podem não existir, ou a entrada pode ser anterior aos vínculos de arquivo e aquisição mantidos.",
  "settings.recycleBinHistoryTruncated":
    "Este resumo mostra até 50 eventos relacionados dentre os 5.000 eventos de aquisição e de arquivo mais recentes do título. O histórico relacionado mais antigo pode não estar incluído.",
  "settings.recycleBinFileCountOne": "{{count}} arquivo",
  "settings.recycleBinFileCountOther": "{{count}} arquivos",
  "settings.recycleBinBatchLimit":
    "Selecione no máximo {{count}} arquivos da lixeira por vez.",
  "settings.recycleBinRestoreQueuedOne":
    "Restauração de {{count}} arquivo da lixeira enfileirada.",
  "settings.recycleBinRestoreQueuedOther":
    "Restauração de {{count}} arquivos da lixeira enfileirada.",
  "settings.recycleBinDeleteQueuedOne":
    "Exclusão de {{count}} arquivo da lixeira enfileirada.",
  "settings.recycleBinDeleteQueuedOther":
    "Exclusão de {{count}} arquivos da lixeira enfileirada.",
  "settings.recycleBinRestoreSelectedTitle": "Restaurar arquivos da lixeira",
  "settings.recycleBinRestoreOccupiedOne":
    "{{count}} destino está ocupado. Escolha se deseja manter ambos os arquivos ou mover o arquivo atual para a Lixeira antes de restaurar.",
  "settings.recycleBinRestoreOccupiedOther":
    "{{count}} destinos estão ocupados. Escolha se deseja manter ambos os arquivos ou mover o arquivo atual para a Lixeira antes de restaurar.",
  "settings.recycleBinRestoreDescriptionOne":
    "Restaurar {{count}} arquivo selecionado para o caminho original.",
  "settings.recycleBinRestoreDescriptionOther":
    "Restaurar {{count}} arquivos selecionados para os caminhos originais.",
  "settings.recycleBinRestoreBadFileOne":
    "1 item é um arquivo marcado como ruim para o seu título.",
  "settings.recycleBinRestoreBadFileOther":
    "{{count}} itens são arquivos marcados como ruins para os seus títulos.",
  "settings.recycleBinRestoreClearBadFiles":
    "Restaurá-los mesmo assim e desmarcá-los. Isso exige permissão para gerenciar esses títulos.",
  "settings.recycleBinDeleteSelectedConfirmOne":
    "Excluir permanentemente {{count}} arquivo selecionado da lixeira. Isso não pode ser desfeito.",
  "settings.recycleBinDeleteSelectedConfirmOther":
    "Excluir permanentemente {{count}} arquivos selecionados da lixeira. Isso não pode ser desfeito.",
  "settings.recycleBinKeepBothAndRestore": "Manter ambos e restaurar",
  "settings.recycleBinReplaceExistingAndRestore":
    "Substituir existente e restaurar",
  "settings.recycleBinKeepBoth": "Manter ambos",
  "settings.recycleBinKeepBothDescription":
    "Restaurar arquivos em conflito com o sufixo -restored.",
  "settings.recycleBinReplaceExisting": "Substituir existente",
  "settings.recycleBinReplaceExistingDescription":
    "Mover cada arquivo atual para a Lixeira e depois restaurar o arquivo selecionado no lugar.",
  "status.recycleBinSettingsSaved": "Configurações da lixeira salvas.",
  "settings.recycleBinPathExistingItems":
    "Ao mudar a pasta, os itens que já estão na lixeira são movidos para a nova pasta. Um item que não puder ser movido permanece na pasta anterior e é listado aqui após salvar.",
  "settings.recycleBinRetentionDays": "Manter arquivos da lixeira por (dias)",
  "settings.recycleBinRetentionDaysHelp":
    "Os arquivos da lixeira são excluídos permanentemente após esse número de dias.",
  "settings.recycleBinRetentionDaysInvalid":
    "Digite um número inteiro de dias entre {{min}} e {{max}}.",
  "settings.recycleBinEffectivePaths":
    "Os arquivos excluídos vão atualmente para:",
  "settings.recycleBinNoEffectivePaths":
    "Nenhuma raiz de biblioteca foi configurada ainda.",
  "settings.recycleBinValidationError":
    "A limpeza automática está pausada até que isto seja corrigido: {{error}}",
  "settings.recycleBinRelocatedOne":
    "{{count}} item da lixeira movido para a nova pasta.",
  "settings.recycleBinRelocatedOther":
    "{{count}} itens da lixeira movidos para a nova pasta.",
  "settings.recycleBinRelocationFailedOne":
    "Não foi possível mover {{count}} item da lixeira:",
  "settings.recycleBinRelocationFailedOther":
    "Não foi possível mover {{count}} itens da lixeira:",
  "status.recycleBinSettingsSavedWithRelocationFailures":
    "Configurações da lixeira salvas, mas alguns itens não puderam ser movidos.",
  "appUpgrade.title": "Atualização do aplicativo",
  "appUpgrade.subtitle": "Versão e gerenciamento de atualizações",
  "appUpgrade.upgradeNow": "Atualizar agora",
  "appUpgrade.confirmTitle": "Atualizar o aplicativo?",
  "appUpgrade.confirmDescription": "Atualizar para {{version}}?",
  "appUpgrade.confirmAction": "Iniciar atualização",
  "appUpgrade.restartNotice":
    "O Scryer será reiniciado durante esta atualização.",
  "appUpgrade.uacNotice":
    "O Windows mostrará uma solicitação local de elevação.",
  "appUpgrade.startFailed": "Não foi possível iniciar a atualização.",
  "appUpgrade.targetChanged":
    "A atualização disponível mudou. Revise-a e tente novamente.",
  "appUpgrade.loading": "Carregando status da atualização…",
  "appUpgrade.currentVersion": "Versão atual",
  "appUpgrade.availableVersion": "Versão disponível",
  "appUpgrade.noUpdate": "Nenhuma atualização disponível",
  "appUpgrade.installationKind": "Tipo de instalação",
  "appUpgrade.managementOwner": "Gerenciador de atualização",
  "appUpgrade.owner.inApp": "Scryer",
  "appUpgrade.owner.operator": "Operador",
  "appUpgrade.eligibility": "Elegibilidade para atualização",
  "appUpgrade.eligibility.eligible":
    "Esta instalação pode ser atualizada no aplicativo.",
  "appUpgrade.eligibility.managed_by_docker":
    "Esta instalação é gerenciada pelo Docker.",
  "appUpgrade.eligibility.managed_by_homebrew":
    "Esta instalação é gerenciada pelo Homebrew.",
  "appUpgrade.eligibility.managed_by_winget":
    "Esta instalação é gerenciada pelo winget.",
  "appUpgrade.eligibility.windows_supervised":
    "Esta instalação do Windows é gerenciada externamente.",
  "appUpgrade.eligibility.disabled_by_operator":
    "As atualizações no aplicativo foram desativadas pelo operador.",
  "appUpgrade.eligibility.unsupported_layout":
    "Este layout de instalação não é compatível.",
  "appUpgrade.eligibility.install_dir_not_writable":
    "O diretório de instalação não permite gravação.",
  "appUpgrade.eligibility.app_bundle_translocated":
    "O macOS está executando o Scryer a partir de uma cópia temporária. Mova o Scryer para a pasta Aplicativos e abra-o de lá.",
  "appUpgrade.eligibility.app_bundle_read_only_volume":
    "O Scryer está sendo executado a partir de um volume somente leitura. Arraste o Scryer para a pasta Aplicativos e abra-o de lá.",
  "appUpgrade.eligibility.app_bundle_not_tray_supervised":
    "Este app não foi iniciado pelo app Scryer, então não pode ser reiniciado após uma atualização.",
  "appUpgrade.eligibility.unknown":
    "A elegibilidade para atualização não está disponível.",
  "appUpgrade.rebootRequired":
    "Reinicie o Windows para concluir esta atualização.",
  "appUpgrade.activeRun": "Atualização em andamento",
  "appUpgrade.latestRun": "Última atualização",
  "appUpgrade.runStatusLabel": "Status: {{status}}",
  "appUpgrade.runStatus.queued": "Na fila",
  "appUpgrade.runStatus.discovering": "Preparando",
  "appUpgrade.runStatus.running": "Em execução",
  "appUpgrade.runStatus.completed": "Concluída",
  "appUpgrade.runStatus.warning": "Concluída com avisos",
  "appUpgrade.runStatus.failed": "Falhou",
  "appUpgrade.phase.checking": "Verificando",
  "appUpgrade.phase.downloading": "Baixando",
  "appUpgrade.phase.verifying": "Validando",
  "appUpgrade.phase.staging": "Preparando",
  "appUpgrade.phase.applying": "Aplicando",
  "appUpgrade.phase.awaiting_elevation": "Aguardando elevação",
  "appUpgrade.phase.restarting": "Reiniciando",
  "appUpgrade.phase.reboot_required": "Reinicialização necessária",
  "appUpgrade.phase.unknown": "Em andamento",
  "appUpgrade.downloadProgress": "{{downloaded}} de {{total}} baixados",
  "appUpgrade.downloadedBytes": "{{downloaded}} baixados",
  "appUpgrade.operatorGuidance": "Atualização gerenciada pelo operador",
  "appUpgrade.guidance.winget": "Execute este comando em um terminal elevado.",
  "appUpgrade.guidance.wingetCommand": "winget upgrade ScryerMedia.Scryer",
  "appUpgrade.guidance.docker":
    "Baixe a nova imagem e recrie o contêiner com sua configuração de implantação.",
  "appUpgrade.guidance.homebrew": "Execute este comando em um terminal.",
  "appUpgrade.guidance.homebrewCommand": "brew upgrade scryer",
  "appUpgrade.guidance.disabled":
    "As atualizações no aplicativo estão desativadas por uma variável de ambiente.",
  "appUpgrade.guidance.disabledVariable": "SCRYER_DISABLE_SELF_UPGRADE",
  "appUpgrade.guidance.other":
    "Use o método de atualização fornecido pelo operador desta instalação.",
  "appUpgrade.installationKind.portable": "Portátil",
  "appUpgrade.installationKind.directMsi": "MSI direto",
  "appUpgrade.installationKind.macosAppBundle": "App do macOS",
  "appUpgrade.installationKind.docker": "Docker",
  "appUpgrade.installationKind.homebrew": "Homebrew",
  "appUpgrade.installationKind.winget": "winget",
  "appUpgrade.installationKind.windowsSupervised": "Windows supervisionado",
  "appUpgrade.installationKind.disabled": "Desativado",
  "appUpgrade.installationKind.unsupported": "Não compatível",
  "appUpgrade.success": "Atualizado para {{version}}",
  "appUpgrade.failed": "A atualização falhou.",
  // ── Lifecycle rules ──
  "settings.lifecycleRules": "Regras de ciclo de vida",
  "nav.rules": "Regras",
  "settings.rulesScoring": "Regras de pontuação",
  "settings.lifecycleNavRules": "Regras",
  "settings.lifecycleNavTry": "Testar uma regra",
  "settings.lifecycleNavHistory": "Histórico",
  "settings.lifecycleRuleAction": "Ação",
  "settings.lifecycleActionSequence": "Sequência de ações",
  "settings.lifecycleSequenceObserveOnly": "Somente simulação",
  "settings.lifecycleSequenceHistoryWaiting": "aguardando uma etapa anterior",
  "settings.lifecycleSequenceHistorySearchRequested": "busca solicitada",
  "settings.lifecycleSequenceHistorySearchAccepted": "aceita",
  "settings.lifecycleSequenceHistoryJob": "tarefa {{id}}",
  "settings.lifecycleSequenceStepUnmonitor": "Deixar de monitorar",
  "settings.lifecycleSequenceStepDeleteFiles": "Excluir arquivos",
  "settings.lifecycleSequenceStepChangeQualityProfile":
    "Alterar perfil de qualidade",
  "settings.lifecycleSequenceStepSearch": "Buscar",
  "settings.lifecycleSequenceStepAddTags": "Adicionar tags",
  "settings.lifecycleSequenceStepRemoveTags": "Remover tags",
  "settings.lifecycleSequenceStepDeleteTitleAndFiles":
    "Excluir título e arquivos",
  "settings.lifecycleRuleView": "Ver",
  "settings.lifecycleRuleViewTitle": "Ver regra integrada",
  "settings.lifecycleRuleSystemOwnedNote":
    "Esta regra vem com o Scryer e não pode ser editada. Altere o estado dela na lista de regras.",
  "settings.lifecycleSwitchEnabled": "Ciclo de vida",
  "settings.lifecycleSwitchEnabledHelp":
    "Avaliar regras e mostrar seus candidatos nesta instância.",
  "settings.lifecycleSwitchActionsPaused": "Pausar todas as ações",
  "settings.lifecycleSwitchActionsPausedHelp":
    "Enquanto pausadas, as regras Ativadas continuam registrando candidatos, mas nada deixa de ser monitorado, é alterado ou excluído.",
  "settings.lifecycleSwitchesLocked":
    "Ler as chaves do ciclo de vida exige permissão de configurações do sistema. Pergunte a um administrador se as regras de ciclo de vida estão ativas e se as ações estão pausadas.",
  "settings.lifecycleSwitchesUpdated":
    "Configurações de ciclo de vida atualizadas.",
  "settings.lifecycleUnpauseConfirmTitle": "Retomar as ações de ciclo de vida?",
  "settings.lifecycleUnpauseConfirmBody":
    "As regras ativadas agirão sobre seus candidatos quando cada período de carência terminar, incluindo regras que excluem arquivos.",
  "settings.lifecycleUnpauseConfirmAction": "Retomar ações",
  "settings.lifecycleCandidatesEmptyLifecycleOff":
    "As regras de ciclo de vida não estão ativadas nesta instância, por isso nenhum candidato é mostrado.",
  "settings.lifecycleCandidatesEmptyAllDisabled":
    "Todas as regras estão Desativadas, então nada está sendo avaliado. Coloque primeiro uma regra em Simulação.",
  "settings.lifecycleArmDestructiveIntro":
    "{{name}} exclui arquivos. Depois de ativada, ela age sobre os candidatos abaixo quando cada período de carência terminar, a menos que as ações estejam pausadas.",
  "settings.lifecycleArmDestructiveTitle":
    "Ativar uma regra que exclui arquivos?",
  "settings.lifecycleRuleGraceDays": "Dias de carência",
  "settings.lifecycleRuleGraceDaysHelp":
    "Dias após a primeira correspondência da regra até que a ação seria executada (nenhuma ação é executada ainda).",
  "settings.lifecycleRuleScheduleHelp":
    "Cada regra é executada no seu próprio agendamento. Uma execução avalia a regra e depois aplica os candidatos cujo período de carência terminou. Alterar o agendamento mantém o estado da regra. Horários diários, semanais e cron usam o horário local do servidor.",
  "settings.lifecycleRuleScheduleManualHelp":
    "Esta regra nunca é executada sozinha. Inicie-a em Execuções e histórico.",
  "settings.lifecycleRuleLibraries": "Escopo de bibliotecas",
  "settings.lifecycleRuleLibrariesHelp":
    "Deixe todas as bibliotecas desmarcadas para aplicar a regra a toda a coleção.",
  "settings.lifecycleRuleLibrariesAll": "Todas as bibliotecas",
  "settings.lifecycleRuleCreate": "Criar regra de ciclo de vida",
  "settings.lifecycleRuleUpdate": "Atualizar regra de ciclo de vida",
  "settings.lifecycleRuleCopy": "Copiar como nova regra",
  "settings.lifecycleRuleCreateNew": "Criar nova regra de ciclo de vida",
  "settings.lifecycleRuleValidationRequired":
    "Nome, código do comparador e uma ação são obrigatórios.",
  "settings.lifecycleRuleConfirmDiscardTitle":
    "Descartar as alterações não salvas?",
  "settings.lifecycleRuleConfirmDiscardDescription":
    "O editor de regras de ciclo de vida tem alterações não salvas que serão perdidas.",
  "settings.lifecycleRuleDeleting":
    "Excluir a regra de ciclo de vida {{name}}?",
  "settings.noLifecycleRulesFound": "Ainda não há regras de ciclo de vida.",
  "settings.lifecycleActionDoNothing": "Não fazer nada",
  "settings.lifecycleActionUnmonitorScopeKeepFiles":
    "Parar de monitorar o escopo, manter arquivos",
  "settings.lifecycleActionDeleteTitleAndFiles":
    "Excluir o título e seus arquivos",
  "settings.lifecycleActionUnmonitorTitleDeleteAllFiles":
    "Parar de monitorar o título, excluir todos os arquivos",
  "settings.lifecycleActionUnmonitorShowDeleteExistingFiles":
    "Parar de monitorar a série, excluir os arquivos existentes",
  "settings.lifecycleActionUnmonitorScopeDeleteFiles":
    "Parar de monitorar o escopo, excluir seus arquivos",
  "settings.lifecycleActionUnmonitorSeasonDeleteFilesThenDeleteShowIfEmpty":
    "Parar de monitorar a temporada, excluir seus arquivos e depois excluir a série se ficar vazia",
  "settings.lifecycleActionUnmonitorSeasonThenUnmonitorShowIfEmpty":
    "Parar de monitorar a temporada e depois parar de monitorar a série se ficar vazia",
  "settings.lifecycleActionChangeQualityProfileAndSearchIfChanged":
    "Alterar o perfil de qualidade e buscar se ele mudou",
  "settings.lifecyclePreviewTitle": "Prévia",
  "settings.lifecyclePreviewSubtitle":
    "Execute o comparador em títulos reais. A prévia apenas lê: informa o que corresponderia e não altera nada.",
  "settings.lifecyclePreviewLibrary": "Biblioteca",
  "settings.lifecyclePreviewLibraryPlaceholder": "Selecione uma biblioteca",
  "settings.lifecyclePreviewLimit": "Títulos",
  "settings.lifecyclePreviewLimitHelp": "Até {{max}} títulos por execução.",
  "settings.lifecyclePreviewRun": "Executar prévia",
  "settings.lifecyclePreviewRunning": "Executando a prévia...",
  "settings.lifecyclePreviewNoTitles": "Nenhum título foi avaliado.",
  "settings.lifecyclePreviewColOutcome": "Resultado",
  "settings.lifecyclePreviewColReasons": "Códigos de motivo",
  "settings.lifecyclePreviewOutcomeMatch": "CORRESPONDE",
  "settings.lifecyclePreviewOutcomeNoMatch": "NÃO CORRESPONDE",
  "settings.lifecyclePreviewOutcomeUnknown": "DESCONHECIDO",
  "settings.lifecyclePreviewOutcomeError": "ERRO",
  "settings.lifecyclePreviewMeta": "Avaliado {{time}} · comparador {{hash}}",
  "settings.lifecyclePreviewRuleSelect": "Regra",
  "settings.lifecyclePreviewRuleSelectPlaceholder": "Selecione uma regra salva",
  "settings.lifecycleRuleUpdated": "Regra de ciclo de vida atualizada.",
  "settings.lifecycleRuleCreated":
    "Regra de ciclo de vida criada e salva desativada.",
  "settings.lifecycleRuleDeleted": "Regra de ciclo de vida {{name}} excluída.",
  "settings.lifecycleRuleState": "Estado",
  "settings.lifecycleRuleStateHelp":
    "Regras desativadas nunca são avaliadas. A simulação registra candidatos sem agir sobre eles. Regras ativadas agem sobre seus candidatos quando cada período de carência termina.",
  "settings.lifecycleRuleStateUpdated": "{{name}} atualizada.",
  "settings.lifecycleRuleStateDisabled": "Desativada",
  "settings.lifecycleRuleStateDisabledHelp": "Nunca avaliada.",
  "settings.lifecycleRuleStateDryRun": "Simulação",
  "settings.lifecycleRuleStateDryRunHelp":
    "Registra candidatos; não executa nenhuma ação.",
  "settings.lifecycleRuleStateEnabled": "Ativada",
  "settings.lifecycleRuleStateEnabledHelp":
    "Age sobre os candidatos quando o período de carência deles termina.",
  "settings.lifecycleRuleEditedSinceEnabled":
    "Editada desde que foi ativada. Revise os candidatos e ative-a novamente.",
  "settings.lifecycleRuleSystemOwned": "Integrada",

  // ── Regras de ciclo de vida — estado da instância ──

  // ── Regras de ciclo de vida — comportas da instância ──

  // ── Regras de ciclo de vida — modo e armamento ──
  "settings.lifecycleArmDestructiveLoading":
    "Contando os candidatos que esta regra já mantém…",
  "settings.lifecycleArmDestructiveCount":
    "{{count}} candidatos poderiam sofrer ação.",
  "settings.lifecycleArmDestructiveNoCandidates":
    "Esta regra não mantém agora nenhum candidato que possa sofrer ação.",
  "settings.lifecycleArmDestructiveCountChanged":
    "A contagem mudou enquanto você lia: esta regra agora mantém {{count}}. Confira o número e confirme de novo.",
  "settings.lifecycleArmDestructiveAcknowledge":
    "Entendo que esta regra pode excluir arquivos de {{count}} títulos.",
  "settings.lifecycleArmDestructiveConfirm": "Ativar",
  "settings.lifecycleCandidatesTitle": "Saindo em breve",
  "settings.lifecycleCandidatesSubtitle":
    "Títulos correspondidos por uma regra, os mais próximos do prazo primeiro. Nenhuma ação foi executada sobre eles ainda.",

  // ── Regras de ciclo de vida — candidatos ──
  "settings.lifecycleCandidatesFilterRule": "Regra",
  "settings.lifecycleCandidatesFilterState": "Estado",
  "settings.lifecycleCandidatesFilterLibrary": "Biblioteca",
  "settings.lifecycleCandidatesAllRules": "Todas as regras",
  "settings.lifecycleCandidatesAllStates": "Todos os estados",
  "settings.lifecycleCandidatesAllLibraries": "Todas as bibliotecas",
  "settings.lifecycleCandidatesColRule": "Regra",
  "settings.lifecycleCandidatesColState": "Estado",
  "settings.lifecycleCandidatesColFirstMatched": "Primeira correspondência",
  "settings.lifecycleCandidatesColDue": "Vencimento",
  "settings.lifecycleCandidatesHeldSince": "Retido desde {{time}}",
  "settings.lifecycleCandidatesEmpty":
    "Nenhum candidato corresponde a estes filtros.",
  "settings.lifecycleCandidateExclude": "Excluir este título",
  "settings.lifecycleCandidateStateObserving": "Observando",
  "settings.lifecycleCandidateStatePendingAction": "Ação pendente",
  "settings.lifecycleCandidateStateDue": "Vencido",
  "settings.lifecycleCandidateStateExecuting": "Executando",
  "settings.lifecycleCandidateStateSucceeded": "Concluído",
  "settings.lifecycleCandidateStateFailed": "Falhou",
  "settings.lifecycleCandidateStateCanceled": "Cancelado",
  "settings.lifecycleCandidateStateExcluded": "Excluído",
  "settings.lifecycleCandidateStateBlocked": "Bloqueado",
  "settings.lifecycleCountdownDueNow": "Vence agora",
  "settings.lifecycleCountdownInMinutes": "em {{count}} min",
  "settings.lifecycleCountdownInHours": "em {{count}} h",
  "settings.lifecycleCountdownInDays": "em {{count}} d",
  "settings.lifecycleCountdownOverdueMinutes": "{{count}} min de atraso",
  "settings.lifecycleCountdownOverdueHours": "{{count}} h de atraso",
  "settings.lifecycleCountdownOverdueDays": "{{count}} d de atraso",

  // ── Regras de ciclo de vida — execuções e histórico ──
  "settings.lifecycleRunScope": "Escopo",
  "settings.lifecycleRunScopeAll": "Todas as regras",
  "settings.lifecycleRunEvaluationNow": "Avaliar agora",
  "settings.lifecycleRunEvaluationRunning": "Avaliando…",
  "settings.lifecycleRunActionsNow": "Executar ações agora",
  "settings.lifecycleRunActionsRunning": "Executando ações…",
  "settings.lifecycleRunActionsNeedsRule":
    "Escolha uma regra acima para agir sobre ela agora.",
  "settings.lifecycleRunActionsHeldHelp":
    "Agir agora avalia a regra primeiro, como em cada execução agendada, então os títulos retidos são verificados novamente. Um título adicionado pela avaliação que já esteja no prazo, por exemplo em uma regra sem período de carência, sofre a ação na mesma execução, incluindo exclusões.",
  "error.reason.LIFECYCLE_ACTION_RUN_RULE_REQUIRED":
    "Escolha a regra sobre a qual agir. As regras agem apenas por si mesmas, então agir agora exige uma regra.",
  "settings.lifecycleRunStarted": "Execução iniciada.",
  "settings.lifecycleRunNotStarted": "Nada foi iniciado: {{message}}",
  "settings.lifecycleEvaluationRunsTitle": "Execuções de avaliação",
  "settings.lifecycleEvaluationRunsEmpty":
    "Nenhuma execução de avaliação registrada ainda.",
  "settings.lifecycleActionRunsTitle": "Execuções de ação",
  "settings.lifecycleActionRunsEmpty":
    "Nenhuma execução de ação registrada ainda.",
  "settings.lifecycleRunColStarted": "Início",
  "settings.lifecycleRunColStatus": "Status",
  "settings.lifecycleRunColCounts": "Contagens",
  "settings.lifecycleRunColDuration": "Duração",
  "settings.lifecycleRunCounts":
    "{{evaluated}} avaliados · {{matched}} correspondentes · {{noMatch}} sem correspondência · {{unknown}} desconhecidos · {{errors}} erros",
  "settings.lifecycleRunDuration": "{{seconds}} s",
  "settings.lifecycleRunRevision": "rev. {{revision}}",
  "settings.lifecycleRunStatusRunning": "Em execução",
  "settings.lifecycleRunStatusSucceeded": "Concluída",
  "settings.lifecycleRunStatusFailed": "Falhou",
  "settings.lifecycleRunStatusHeld": "Retida",
  "settings.lifecycleRunStatusAlreadySatisfied": "Já satisfeita",
  "settings.lifecycleRunStatusSkipped": "Ignorada",
  "settings.lifecycleActionRunColAttempt": "Tentativa",

  // ── Regras de ciclo de vida — exclusões ──
  "settings.lifecycleExclusionsTitle": "Exclusões",
  "settings.lifecycleExclusionsSubtitle":
    "Títulos sobre os quais uma regra de ciclo de vida nunca deve agir. Uma exclusão global vale para todas as regras.",
  "settings.lifecycleExclusionsEmpty": "Sem exclusões.",
  "settings.lifecycleExclusionColScope": "Escopo",
  "settings.lifecycleExclusionColReason": "Motivo",
  "settings.lifecycleExclusionColCreated": "Adicionada",
  "settings.lifecycleExclusionScopeGlobal": "Todas as regras",
  "settings.lifecycleExclusionRemove": "Remover exclusão",
  "settings.lifecycleExclusionRemoved": "Exclusão de {{title}} removida.",
  "settings.lifecycleExclusionRemoving": "Remover a exclusão de {{title}}?",
  "settings.lifecycleExcludeTitle": "Excluir das regras de ciclo de vida",
  "settings.lifecycleExcludeBody":
    "{{title}} ficará excluído a partir da próxima avaliação, e seu candidato passará a excluído.",
  "settings.lifecycleExcludeScope": "Escopo",
  "settings.lifecycleExcludeScopeGlobal": "Todas as regras",
  "settings.lifecycleExcludeReason": "Motivo",
  "settings.lifecycleExcludeReasonPlaceholder":
    "Por que este título é excluído (opcional)",
  "settings.lifecycleExcludeConfirm": "Excluir",
  "settings.lifecycleExcluded":
    "{{title}} excluído das regras de ciclo de vida.",
  "settings.refLifecycleTitle": "Referência de entrada do ciclo de vida",
  "settings.refLifecycleIntro":
    "Cada regra de ciclo de vida recebe um objeto de entrada por sujeito: input.subject identifica o que está sendo avaliado, input.library indica onde ele está, input.facts traz o instantâneo de fatos, e o envelope de avaliação fica no próprio input. Um fato é um valor simples, e a chave simplesmente não existe quando não há nada a informar — então escreva input.facts.monitored, não uma verificação de status. Se uma regra ler um fato que o Scryer não conseguiu observar para aquele sujeito, o Scryer retém o sujeito por você; você nunca precisa escrever essa proteção.",
  "settings.refLifecycleOutputTitle": "Saída da regra",
  "settings.refLifecycleOutputIntro":
    "Uma regra diz o que fazer definindo actions, além dos opcionais unknown e reasons. Um sujeito corresponde quando pelo menos uma ação vale para ele. Uma decisão que não tenha exatamente esse formato é rejeitada em vez de convertida.",
  "settings.refLifecycleOutputUnknown":
    "unknown — booleano. Defina-o quando a própria regra não consegue ver o suficiente para decidir; unknown sempre prevalece sobre uma correspondência. Fatos que o Scryer não conseguiu observar já são tratados automaticamente, então isto serve apenas para julgamentos seus.",
  "settings.refLifecycleOutputReasons":
    "reasons — uma lista ou conjunto de até 32 códigos de máquina curtos, cada um com no máximo 120 caracteres, explicando a decisão. Eles são armazenados no candidato e mostrados na prévia.",
  "settings.refLifecycleOutputNoPackage":
    "Não escreva uma linha package ou import. O Scryer adiciona ambas ao armazenar a regra e as remove novamente para o editor.",
  "settings.refLifecycleSectionInput": "— O envelope de avaliação",
  "settings.refLifecycleInputSchemaVersion":
    "Versão do documento de entrada do ciclo de vida para a qual esta regra foi escrita",
  "settings.refLifecycleInputEvaluationTime":
    "Instante RFC3339 capturado uma vez por execução, para que todos os sujeitos sejam comparados com o mesmo relógio. Use-o para cálculos de datas — time.now_ns() existe, mas faria o mesmo sujeito decidir de forma diferente em uma nova tentativa.",
  "settings.refLifecycleSectionSubject":
    "— O título, temporada ou episódio em avaliação",
  "settings.lifecycleFileSummary": "{{count}} arquivos · {{size}}",
  "settings.lifecycleTestTitle": "Escolha um título para testar",
  "settings.lifecyclePreviewExcluded": "Excluído das ações",
  "settings.lifecyclePreviewEstimatedDue": "Se correspondido agora: {{time}}",
  "settings.lifecyclePreviewDue": "Fim da carência: {{time}}",
  "settings.lifecyclePreviewSubject": "Sujeito de teste",
  "settings.lifecyclePreviewSample": "Amostra da biblioteca",
  "settings.lifecycleRuleTemplate": "Modelo",
  "settings.lifecycleRuleTemplatePlaceholder": "Começar a partir de um modelo",
  "settings.lifecycleFileDeleted": "Excluído",
  "settings.lifecycleFilePending": "Pendente",
  "settings.lifecycleFileColPath": "Arquivo",
  "settings.lifecycleFileResults": "Resultados por arquivo",
  "settings.lifecycleFileProgress":
    "{{completed}} excluídos · {{remaining}} restantes",
  "settings.refLifecycleSubjectId":
    "ID do título, coleção ou episódio do Scryer para o escopo selecionado",
  "settings.refLifecycleCollectionId":
    "ID da coleção de temporada proprietária, para sujeitos de temporada e episódio, quando conhecido",
  "settings.refLifecycleSubjectKind":
    "Granularidade em avaliação: title, season ou episode",
  "settings.refLifecycleSubjectTitleId":
    "Identificador do Scryer do título ao qual o sujeito pertence",
  "settings.refLifecycleSubjectSeasonNumber":
    "Número da temporada para sujeitos de temporada e episódio, quando conhecido",
  "settings.refLifecycleSubjectEpisodeId":
    "Identificador do episódio; presente apenas para sujeitos de episódio",
  "settings.refLifecycleSubjectFacet":
    "Faceta de mídia do título (movie, series, anime)",
  "settings.refLifecycleSubjectName":
    "Rótulo de exibição do título, temporada ou episódio",
  "settings.refLifecycleSubjectYear":
    "Ano de lançamento do título, quando conhecido",
  "settings.refLifecycleSectionLibrary": "— A biblioteca em que o sujeito está",
  "settings.refLifecycleLibraryId":
    "Identificador da biblioteca que contém o sujeito",
  "settings.refLifecycleLibraryName": "Nome de exibição dessa biblioteca",
  "settings.refLifecycleSectionQualityProfile":
    "— O perfil de qualidade a que esta avaliação se refere",
  "settings.refLifecycleQualityProfileId":
    "ID do perfil de qualidade, quando conhecido",
  "settings.refLifecycleQualityProfileName":
    "Nome do perfil de qualidade, quando conhecido",
  "settings.refLifecycleQualityProfileMain":
    "Se é o perfil de qualidade principal do título",
  "settings.refLifecycleQualityProfileEvaluation":
    '"title" decide ações do título inteiro sobre todos os arquivos; "quality_profile" decide ações de arquivos, busca, perfil de qualidade e legendas apenas para os arquivos deste perfil',
  "settings.refLifecycleSectionSeason":
    "Temporada (somente heads de temporada)",
  "settings.refLifecycleSeasonId": "ID da temporada em decisão.",
  "settings.refLifecycleSeasonFacts":
    "Os fatos da própria temporada, lidos por heads de temporada como delete_season_files.",
  "settings.refLifecycleSeasonObservations":
    "Envelopes de observação dos fatos da temporada.",
  "settings.refLifecycleSectionEpisode": "Episódio (somente heads de episódio)",
  "settings.refLifecycleEpisodeId": "ID do episódio em decisão.",
  "settings.refLifecycleEpisodeNumber":
    "Número do episódio dentro da temporada, quando conhecido.",
  "settings.refLifecycleEpisodeFacts":
    "Os fatos do próprio episódio, lidos por heads de episódio como delete_episode_files.",
  "settings.refLifecycleEpisodeObservations":
    "Envelopes de observação dos fatos do episódio.",
  "settings.refLifecycleFactsStorageRoots":
    "Uma entrada para cada raiz configurada em que estão os arquivos do sujeito, com o espaço livre dessa raiz. Desconhecido quando qualquer uma dessas raízes não pode ser lida.",
  "settings.refLifecycleSectionStorageRoots": "Raiz de armazenamento",
  "settings.refLifecycleStorageRootId": "ID da raiz configurada.",
  "settings.refLifecycleStorageRootPath": "Caminho da raiz configurada.",
  "settings.refLifecycleStorageRootAvailableBytes":
    "Bytes livres no volume da raiz.",
  "settings.refLifecycleStorageRootTotalBytes":
    "Total de bytes no volume da raiz.",
  "settings.refLifecycleStorageRootAvailablePercent":
    "Espaço livre no volume da raiz, como porcentagem do total.",
  "settings.refLifecycleFactsStorageRootsValue":
    "As raízes em que estão os arquivos do sujeito, quando conhecidas.",
  "settings.refLifecycleSectionFacts":
    "— O instantâneo de fatos; cada fato é um valor simples, e a chave não existe quando o fato está ausente ou não pôde ser observado",
  "settings.refLifecycleFactsMonitored": "Se o sujeito é monitorado",
  "settings.refLifecycleFactsTags":
    "Tags definidas pelo usuário herdadas do título proprietário, em minúsculas, do registro de tags que um administrador mantém em Configurações; entradas de configuração reservadas scryer: são excluídas",
  "settings.refLifecycleFactsQualityProfileId":
    "Perfil de qualidade herdado do título proprietário",
  "settings.refLifecycleFactsAddedAt":
    "Quando o sujeito foi adicionado à biblioteca",
  "settings.refLifecycleFactsAddedByUserId":
    "Qual usuário adicionou o sujeito; ausente quando uma verificação ou a descoberta o criou",
  "settings.refLifecycleFactsAddedByUsername":
    "Nome do usuário que adicionou o sujeito",
  "settings.refLifecycleFactsRequested":
    "Se uma solicitação de mídia criou o sujeito",
  "settings.refLifecycleFactsRequestedByUserIds":
    "Usuários que solicitaram o sujeito: quem enviou mais quaisquer solicitantes adicionais",
  "settings.refLifecycleFactsRequestedByUsernames": "Nomes desses solicitantes",
  "settings.refLifecycleFactsRequestedAt":
    "Quando o título foi solicitado pela primeira vez",
  "settings.refLifecycleFactsFirstImportedAt":
    "Quando um arquivo foi importado pela primeira vez para o sujeito",
  "settings.refLifecycleFactsLastUpgradedAt":
    "Quando o sujeito recebeu um upgrade pela última vez. Ainda não é coletado, então é sempre desconhecido.",
  "settings.refLifecycleFactsHasFile":
    "Se o sujeito tem pelo menos um arquivo em disco",
  "settings.refLifecycleFactsFileCount":
    "Quantos arquivos o sujeito tem em disco",
  "settings.refLifecycleFactsTotalFileSizeBytes":
    "Tamanho total em disco dos arquivos do sujeito",
  "settings.refLifecycleFactsFiles":
    "Os arquivos do sujeito, com detalhes de mídia por arquivo",
  "settings.refLifecycleFactsEpisodeCount":
    "Quantos episódios o sujeito abrange",
  "settings.refLifecycleFactsEpisodeFileCount":
    "Quantos desses episódios têm um arquivo",
  "settings.refLifecycleFactsMonitoredEpisodeCount":
    "Quantos desses episódios são monitorados",
  "settings.refLifecycleFactsPolicySkippedEpisodeCount":
    "Quantos desses episódios não são monitorados porque a política de fillers ou recaps os ignora",
  "settings.refLifecycleFactsEpisodePositionByAirDate":
    "Posição do episódio por data de exibição dentro da série",
  "settings.refLifecycleFactsSeasonPositionByAirDate":
    "Posição da temporada pelo episódio elegível baixado mais recente",
  "settings.refLifecycleFactsActiveDownloads":
    "Se o sujeito tem um download em andamento. Ainda não é coletado, então é sempre desconhecido.",
  "settings.refLifecycleFactsWatchedByUserIds":
    "Usuários que assistiram ao sujeito. Para uma temporada ou uma série inteira, apenas usuários que assistiram a todos os episódios já exibidos, incluindo episódios sem arquivo. Episódios futuros são excluídos; datas de exibição não resolvidas ou sinais incompletos são desconhecidos. Uma temporada ou série sem episódios exibidos nunca é considerada concluída.",
  "settings.refLifecycleFactsLastWatchedAt":
    "Quando o sujeito foi reproduzido pela última vez por alguém",
  "settings.refLifecycleFactsWatchedByUsernames":
    "Nomes dos usuários que assistiram ao sujeito",
  "settings.refLifecycleFactsWatchedByUsers":
    "Cada usuário que assistiu ao sujeito, com sua reprodução mais recente e quantas vezes o reproduziu",
  "settings.refLifecycleFactsWatchedByAnyRequester":
    "Se pelo menos um dos solicitantes do sujeito o reproduziu",
  "settings.refLifecycleFactsWatchedByAllRequesters":
    "Se todos os solicitantes do sujeito o reproduziram",
  "settings.refLifecycleFactsRequestLeaseState":
    "Estado agregado das concessões de solicitação do sujeito: none, dormant, active ou expired",
  "settings.refLifecycleFactsRequestLeaseExpiresAt":
    "Quando a última concessão ativa sobre o sujeito expira",
  "settings.refLifecycleFactsActiveRetentionClaims":
    "Quantas concessões de solicitação ainda retêm o sujeito",
  "move.dialogTitle": "Mover títulos",
  "move.destinationLibrary": "Biblioteca de destino",
  "move.destinationRoot": "Raiz de destino",
  "move.destinationRootPlaceholder": "Escolha uma raiz",
  "move.actionHeading": "Mover para…",
  "move.actionDescription":
    "Mova os arquivos deste título para outra pasta raiz ou para outra biblioteca.",
  "move.actionButton": "Mover Para…",
  "move.kindRootHeading": "Mover para outra raiz",
  "move.kindLibraryHeading": "Mover para outra biblioteca",
  "move.noOtherRoots":
    "Esta biblioteca não tem outra pasta raiz para onde mover. Adicione uma à biblioteca ou mova o título para outra biblioteca.",
  "move.back": "Voltar",
  "move.next": "Avançar",
  "move.destinationNoSelection": "Nenhum título selecionado.",
  "move.destinationMixedSourceLibraries":
    "A seleção abrange várias bibliotecas; mova uma biblioteca por vez.",
  "move.destinationCrossLibraryNotice":
    "Estes títulos saem da biblioteca atual e passam a fazer parte de {{library}}.",
  "move.transferIntoLibrary": "É transferido para {{library}}.",
  "move.sameNameWarning":
    "A biblioteca {{library}} já tem um título chamado “{{title}}”. O Scryer nunca mescla pelo nome, então esta transferência deixa dois títulos com esse nome.",
  "move.ambiguousDestinationHelp":
    "Vários títulos da biblioteca de destino compartilham a identidade deste título, e o Scryer não adivinha entre eles. Resolva a identidade na biblioteca de destino primeiro e depois mova este título novamente.",
  "move.ambiguousCandidateShared": "Compartilha {{identities}}",
  "move.mergeStatement":
    "Mescla com “{{title}}”. Os dois viram um só título: a identidade deste título é absorvida e as configurações de “{{title}}” prevalecem.",
  "move.mergeSummaryHeading": "O que esta mesclagem faz",
  "move.mergeNoDetails": "Esta mesclagem não leva mais nada.",
  "move.mergeBlockedHeading":
    "Esta mesclagem não pode ser executada: estes registros não podem ser levados.",
  "move.mergeCarried":
    "{{files}} arquivo(s) de mídia e {{history}} entradas de histórico vão junto.",
  "move.mergeDropped":
    "{{count}} outro(s) registro(s) do título mesclado não são transferidos e são retirados com ele.",
  "move.mergeRoleChangesHeading":
    "{{demotions}} arquivo(s) passam a ser cópias adicionais",
  "move.mergeRoleChangesHeadingPlain": "Funções dos arquivos",
  "move.mergeRoleGroup.DESTINATION_PRIMARY_RETAINED":
    "“{{title}}” já tem um arquivo principal para esses episódios. Os arquivos que chegam são mantidos como cópias adicionais, e nada que já existe é substituído.",
  "move.mergeRoleGroup.DESTINATION_PRIMARY_RETAINED_TITLE":
    "“{{title}}” já tem um arquivo principal. O arquivo que chega é mantido como cópia adicional, e nada que já existe é substituído.",
  "move.mergeRoleGroup.SOURCE_PRIMARY_ALREADY_CLAIMED":
    "Outro arquivo desta movimentação já é o principal para esses episódios, então estes são mantidos como cópias adicionais.",
  "move.mergeRoleGroup.SOURCE_PRIMARY_ALREADY_CLAIMED_TITLE":
    "Outro arquivo desta movimentação já é o principal, então este é mantido como cópia adicional.",
  "move.mergeRoleGroup.COLLAPSED_SOURCE_EPISODES":
    "Estes arquivos aparecem aqui em dois episódios que no destino são um só. Lá, cada um aparece uma única vez.",
  "move.mergeRoleUnnamedFile": "arquivo {{id}}",
  "move.catalogOnlyFastPath":
    "Estes títulos não têm arquivos em disco, então esta é uma reatribuição apenas de catálogo: nada é movido e não é preciso escolher um modo.",
  "move.selectDestinationPrompt":
    "Escolha uma raiz de destino para ver o plano.",
  "move.previewLoading": "Montando o plano…",
  "move.gatheringInfo": "Reunindo todas as informações...",
  "move.methodManaged": "O Scryer move os arquivos",
  "move.methodManual": "Eu vou mover os arquivos",
  "move.manualLoading": "Carregando as instruções das pastas...",
  "move.manualInstructions":
    "Mova os arquivos e depois volte e clique em Avançar.",
  "move.changeDestination": "Alterar destino",
  "move.manualMappingChanged":
    "Os locais no catálogo mudaram. Revise as pastas atualizadas antes de clicar em Avançar novamente.",
  "move.manualStructure":
    "Use as pastas de destino abaixo, preservando os nomes de arquivo e os diretórios relativos. Avançar atualiza o catálogo e confia que você moveu os arquivos; o Scryer não os verificará nem alterará.",
  "move.manualSource": "Pasta atual",
  "move.manualDestination": "Mover para a pasta",
  "move.retryInstructions": "Recarregar instruções",
  "move.previewFailed": "Falha ao pré-visualizar a movimentação.",
  "move.planChanged":
    "O plano mudou desde a sua pré-visualização. Revise o plano atualizado antes de confirmar.",
  "move.rePreview": "Pré-visualizar novamente",
  "move.summaryTitles": "Títulos",
  "move.summaryFiles": "Arquivos",
  "move.summarySize": "Tamanho total",
  "move.sampledItems": "amostra",
  "move.blockedHeading": "{{count}} título(s) ainda não podem ser movidos",
  "move.blockedHelp":
    "Desmarque-os para mover o restante, ou aguarde o trabalho deles terminar.",
  "move.deselect": "Desmarcar",
  "move.deselectedCount": "{{count}} título(s) removidos desta movimentação.",
  "move.restoreSelection": "Restaurar seleção",
  "move.titleFileSummary": "{{files}} arquivo(s) · {{size}}",
  "move.freeSpaceRequired":
    "Precisa de {{required}} no destino; {{available}} livres.",
  "move.freeSpaceUnknown": "desconhecido",
  "move.freeSpaceInsufficient": "O destino não tem espaço livre suficiente.",
  "move.startRefusedNoSpace":
    "O destino não tem espaço livre suficiente para esta movimentação. Libere espaço ou mova menos títulos e tente novamente.",
  "move.freeSpaceNotProbed": "Não foi possível medir o volume de destino.",
  "move.freeSpaceRecycleOtherVolume":
    "A lixeira está em outro volume e precisa de {{required}}.",
  "move.typedConfirmationPrompt": "Digite a frase para confirmar",
  "move.confirm": "Iniciar movimentação",
  "move.startFailed": "Falha ao iniciar a movimentação.",
  "move.operationLoading": "Carregando a operação…",
  "move.operationLoadFailed": "Falha ao carregar a operação.",
  "move.operationMissing": "Essa operação não existe mais.",
  "move.operationProgress":
    "Títulos {{titles}} · Arquivos {{files}} · {{bytes}}",
  "move.transferShowMore": "Mostrar mais",
  "move.groupShowing": "Mostrando {{shown}} de {{total}}",
  "move.groupShowMore": "Mostrar mais {{count}}",
  "move.transferFilesForTitle": "Mostrar arquivos de {{title}}",
  "move.transferFilePath": "Arquivo",
  "move.transferCopyProgress": "Posicionamento",
  "move.transferPlacementAwaitingComparison": "Aguardando comparação",
  "move.transferVerifyProgress": "Verificação",
  "move.transferNoFiles": "Nenhuma transferência de arquivo para este título.",
  "move.transferFileState.QUEUED": "Na fila",
  "move.transferFileState.WAITING_FOR_STORAGE":
    "Aguardando o armazenamento · verificando a cada 2 min",
  "move.transferFileState.DUPLICATE": "Duplicado (sem cópia)",
  "move.transferFileState.MOVING": "Movendo",
  "move.transferFileState.VERIFYING": "Verificando",
  "move.transferFileState.COMPARING": "Comparando arquivos",
  "move.transferFileState.RECORDING": "Registrando resultado",
  "move.transferFileState.DONE": "Concluído",
  "move.transferFileState.FAILED": "Erro",
  "move.transferFileState.BLOCKED": "Bloqueado",
  "move.transferFileState.CANCELED": "Cancelado",
  "move.transferFileState.NOT_PROCESSED": "Não processado",
  "move.transferShowLess": "Mostrar menos",
  "move.transferOverallProgress": "Progresso geral",
  "move.transferEstimating": "Estimando…",
  "move.transferDisconnected": "Reconectando…",
  "move.transferEta": "Cerca de {{minutes}} min restantes",
  "move.transferColumnTitle": "Título",
  "move.transferColumnStatus": "Status",
  "move.transferColumnFiles": "Arquivos concluídos/total",
  "move.transferColumnCurrentFile": "Arquivo atual",
  "move.transferColumnProgress": "Progresso",
  "move.transferRange": "{{from}}–{{to}} de {{total}}",
  "move.transferPrevious": "Anterior",
  "move.transferNext": "Próximo",
  "move.transferActive": "{{copying}} movendo · {{verifying}} verificando",
  "move.transferActiveRecording":
    "{{copying}} movendo · {{verifying}} verificando · {{recording}} registrando",
  "move.transferTitleRecording": "Registrando resultados",
  "move.transferDetailPending": "Nenhum detalhe adicional disponível.",
  "move.assetRenamedAs": "{{from}} → {{to}}",
  "move.assetDeduplicatedAgainst": "{{from}} deduplicado em relação a {{to}}",
  "move.cancelAction": "Cancelar operação",
  "move.cancelRequested":
    "Cancelamento solicitado; a operação para no próximo título.",
  "move.cancelNotPossible": "Esta operação já terminou.",
  "move.cancelFailed": "Falha ao solicitar o cancelamento.",
  "move.cancelDraining": "Parando no próximo título",
  "move.resumeAction": "Retomar",
  "move.resumeRequested": "Retomando do último ponto verificado.",
  "move.resumeNotPossible": "Esta operação não pode ser retomada.",
  "move.resumeFailed": "Falha ao retomar a operação.",
  "move.retryAction": "Tentar novamente",
  "move.retryRequested":
    "Tentando novamente a partir do último ponto de verificação confirmado.",
  "move.retryNotPossible": "Esta operação não pode ser repetida.",
  "move.retryFailed": "Falha ao repetir a operação.",
  "move.abandonAction": "Abandonar",
  "move.abandonRequested":
    "Abandonada. Seus títulos e raízes foram liberados; os títulos concluídos não foram alterados, e Tentar novamente move o restante quando o armazenamento voltar.",
  "move.abandonNotPossible": "Esta operação já foi interrompida.",
  "move.abandonFailed": "Falha ao abandonar a operação.",
  "move.stalledNoRunner": "Nenhum executor",
  "move.stalledGuidance":
    "Nenhum executor está trabalhando nesta operação. Se o armazenamento voltou, pressione Retomar. Se ele não for voltar, pressione Abandonar para liberar seus títulos e raízes; Tentar novamente fica disponível depois disso.",
  "move.planAgainAction": "Planejar novamente",
  "move.planAgainTitleAction": "Planejar este título novamente",
  "move.planAgainFailed":
    "Não foi possível abrir a caixa de diálogo de movimentação.",
  "move.planAgainCatalogBlocked":
    "{{count}} título(s) ficaram fora de Planejar novamente porque a atualização do catálogo deles não terminou depois que os arquivos foram verificados; Tentar novamente os conclui.",
  "move.reason.ownership_conflict":
    "Outra operação ainda detém alguns destes títulos ou raízes. Aguarde até que ela termine (ou cancele-a) e tente novamente.",
  "move.reason.storage_error":
    "Não foi possível ler ou gravar um arquivo. Nada foi removido da origem. Corrija o problema de armazenamento (espaço livre, permissões, a montagem) e tente novamente; arquivos já verificados não são copiados de novo.",
  "move.reason.verification_mismatch":
    "Um arquivo copiado não correspondeu à sua origem. A origem não foi alterada e a cópia não é confiável. Tente novamente; se o mesmo arquivo falhar de novo, verifique o disco de destino.",
  "move.reason.stale_plan":
    "Algo mudou no plano depois que a prévia foi feita. Os títulos concluídos estão consistentes. Planeje a movimentação novamente para continuar com uma nova prévia.",
  "move.reason.merge_unavailable":
    "Este título não pode mais ser mesclado ao destino. Corrija o título de destino (ou desmarque-o) e planeje a movimentação novamente.",
  "move.reason.catalog_write_failed":
    "Os arquivos foram copiados e verificados, mas a atualização do catálogo falhou. Nada foi removido da origem. Tente novamente para concluir a atualização do catálogo; não planeje uma nova movimentação para este título até que ela seja bem-sucedida.",
  "move.reason.source_cleanup_failed":
    "A movimentação terminou, mas a cópia antiga não pôde ser removida. Tente novamente para removê-la, ou confirme que o título é reproduzido a partir do novo local e exclua a pasta antiga você mesmo.",
  "move.reason.stranded":
    "Esta operação foi aceita, mas nunca foi executada. Tente novamente ou planeje a movimentação outra vez.",
  "move.reason.canceled":
    "Cancelada no limite de um título. Os títulos concluídos não foram alterados; tente novamente para mover o restante.",
  "move.reason.abandoned":
    "Abandonada. Os títulos concluídos não foram alterados. Tente novamente quando o armazenamento voltar.",
  "move.reason.root_unavailable":
    "Uma raiz necessária para esta operação não está disponível. Retome quando ela estiver montada novamente, ou abandone a operação para liberar seus títulos.",
  "move.class.ROOT_MOVE": "Movendo para a raiz de destino",
  "move.class.CROSS_LIBRARY_TRANSFER": "Transferindo para outra biblioteca",
  "move.class.CATALOG_ONLY": "Apenas catálogo (sem arquivos em disco)",
  "move.class.NO_OP": "Já está no destino",
  "move.class.NEEDS_RESOLUTION": "Precisa de uma decisão",
  "move.class.INCOMPATIBLE": "Não pode ir para lá",
  "move.planKind.MOVE": "Movimentações",
  "move.planKind.RENAME": "Renomeações",
  "move.planKind.MERGE": "Mesclagens",
  "move.planKind.DEDUP": "Possível mesclagem de arquivos idênticos",
  "move.planKind.CATALOG_CHANGE": "Alterações de catálogo",
  "move.planKind.ROLE_CHANGE": "Mudanças de papel",
  "move.planKind.NO_OP": "Sem alterações",
  "move.planKind.BLOCKED": "Bloqueados",
  "move.planKind.UNMANAGED_CONTENT": "Conteúdo não gerenciado",
  "move.planKind.WARNING": "Avisos",
  "move.operationState.QUEUED": "Na fila",
  "move.operationState.PREPARING": "Preparando",
  "move.operationState.MOVING": "Movendo",
  "move.operationState.VERIFYING": "Verificando",
  "move.transferDismiss": "Dispensar",
  "move.operationState.RECONCILING": "Reconciliando",
  "move.operationState.CLEANING_UP": "Limpando",
  "move.operationState.COMPLETED": "Concluído",
  "move.operationState.COMPLETED_WITH_WARNINGS": "Concluído com avisos",
  "move.operationState.CANCELED": "Cancelado",
  "move.operationState.FAILED": "Falhou",
  "move.checkpointState.PENDING": "Pendente",
  "move.checkpointState.MOVING": "Movendo",
  "move.checkpointState.VERIFYING": "Verificando",
  "move.checkpointState.RECONCILING": "Reconciliando",
  "move.checkpointState.CLEANING_UP": "Limpando",
  "move.checkpointState.COMPLETED": "Concluído",
  "move.checkpointState.COMPLETED_WITH_WARNINGS": "Concluído com avisos",
  "move.checkpointState.SKIPPED": "Ignorado",
  "move.checkpointState.BLOCKED": "Bloqueado",
  "move.checkpointState.FAILED": "Falhou",
  "move.operationType.TITLE_FOLDER_RECOVERY":
    "Recuperação de pasta de título (originais preservados)",
  "move.operationType.FOLDER_REASSIGNMENT": "Reatribuição de pasta",
  "move.operationType.ROOT_MOVE": "Movimentação de raiz",
  "move.operationType.ROOT_CHANGE": "Alteração de raiz",
  "move.operationType.ROOT_CONSOLIDATION": "Consolidação de raízes",
  "move.operationType.CROSS_LIBRARY_TRANSFER":
    "Transferência entre bibliotecas",
  "move.toastPreparing": "Preparando…",
  "move.toastTitlesProgress": "{{current}} / {{total}} títulos",
  "move.toastDoneSubtitle": "Movimentação concluída · {{count}} títulos",
  "move.toastWarningsSubtitle": "Concluído com avisos · {{count}} títulos",
  "move.toastWarningsChip": "Alguns títulos precisam de revisão em Atividade.",
  "move.toastFailedSubtitle": "Movimentação falhou",
  "move.toastCanceledSubtitle": "Movimentação cancelada",
  "move.startedHeading": "A movimentação começou. Acompanhe em Atividade.",
  "move.viewInActivity": "Ver em Atividade",
  "rootChange.rowAction": "Alterar raiz",
  "rootChange.unavailableWhileUnsaved":
    "Salve ou descarte primeiro as alterações pendentes nas raízes.",
  "rootChange.dialogTitle": "Alterar raiz",
  "rootChange.dialogDescription":
    "Tudo o que está em {path} será movido. Uma operação sobre a raiz inteira não pode deixar nenhum título para trás.",
  "rootChange.destinationHeading": "Para onde esta raiz vai",
  "rootChange.destinationNewPath": "Um novo caminho",
  "rootChange.destinationNewPathHelp":
    "A raiz mantém sua identidade e suas atribuições de títulos; só o caminho muda.",
  "rootChange.destinationExistingRoot": "Outra raiz desta biblioteca",
  "rootChange.destinationExistingRootHelp":
    "Esta raiz é incorporada à que você escolher, e sua configuração é aposentada.",
  "rootChange.destinationNoOtherRoots":
    "Esta biblioteca não tem outra raiz para incorporar.",
  "rootChange.destinationPathPlaceholder": "/mnt/disco-novo/filmes",
  "rootChange.planChanged":
    "O plano mudou desde a prévia. Gere a prévia novamente antes de confirmar.",
  "rootChange.previewFailed":
    "Não foi possível pré-visualizar esta alteração de raiz.",
  "rootChange.previewing": "Lendo a raiz inteira.",
  "rootChange.preview": "Prévia",
  "rootChange.confirm": "Iniciar",
  "rootChange.startFailed": "Não foi possível iniciar esta alteração de raiz.",
  "rootChange.startedHeading":
    "A alteração de raiz começou. Acompanhe em Atividade.",
  "rootChange.viewInActivity": "Ver em Atividade",
  "rootChange.identityKeepsRoot":
    "Esta raiz mantém sua identidade e todas as suas {titles} atribuições de títulos.",
  "rootChange.identityKeepsDefault":
    "Ela continua sendo a raiz padrão desta biblioteca.",
  "rootChange.identityLosesDefault":
    "Ela deixa de ser a raiz padrão desta biblioteca.",
  "rootChange.consolidationStatement":
    "Todos os {titles} títulos desta raiz passam para a raiz que você escolheu.",
  "rootChange.consolidationRetiresConfiguration":
    "A configuração da raiz de origem é aposentada quando tudo tiver chegado e toda a reciclagem terminar.",
  "rootChange.defaultTransfers":
    "A raiz de destino passa a ser a padrão desta biblioteca, então o conteúdo novo vai para lá.",
  "rootChange.defaultStays": "A raiz padrão desta biblioteca não muda.",
  "rootChange.accountingHeading": "Todos os títulos desta raiz",
  "rootChange.accountingAssigned": "Atribuídos",
  "rootChange.accountingRelocating": "Movendo",
  "rootChange.accountingCatalogOnly": "Somente catálogo",
  "rootChange.accountingBlocked": "Bloqueados",
  "rootChange.accountingDoesNotClose":
    "Os números não fecham com o total. Não confirme este plano.",
  "rootChange.blockedTitlesHeading":
    "{count} títulos não podem entrar nesta operação.",
  "rootChange.blockedTitlesNoExclude":
    "Resolva antes de iniciar. Uma operação sobre a raiz inteira não pode deixar nenhum título para trás.",
  "rootChange.groupsHeading": "O que esta consolidação faz",
  "rootChange.group.movingIntoUnusedFolders": "Para pastas livres",
  "rootChange.group.mergingWithDestinationTitles": "Mesclando",
  "rootChange.group.folderNameCollisions": "Nome de pasta ocupado",
  "rootChange.group.mediaCollisions": "Nome de mídia ocupado",
  "rootChange.group.dedupEligibleFiles": "Possivelmente idênticos",
  "rootChange.group.companionCollisions":
    "Nome de arquivo acompanhante ocupado",
  "rootChange.group.untrackedSourceEntries": "Sem rastreio na origem",
  "rootChange.renamedFoldersHeading": "Pastas que mudam de nome",
  "rootChange.renamedFoldersSampled":
    "Apenas as primeiras pastas são listadas aqui.",
  "rootChange.contentHeading": "O que há nesta raiz",
  "rootChange.contentManaged": "Mídia rastreada",
  "rootChange.contentCompanions": "Arquivos acompanhantes",
  "rootChange.contentUnknown": "Sem explicação",
  "rootChange.contentSampled":
    "Apenas as primeiras entradas são listadas aqui.",
  "rootChange.unknownContentHelp":
    "{bytes} de conteúdo que nada rastreia. Nunca é movido, nunca é excluído, e mantém o local antigo de pé.",
  "rootChange.retirementHeading": "O local antigo depois",
  "rootChange.retirementEmptyDirectoriesOnly":
    "Só diretórios vazios são removidos: {count} deles.",
  "rootChange.retirementVerificationFirst":
    "Nada é removido na origem antes de a cópia de destino ser verificada.",
  "rootChange.retirementRetainedHeading": "Permanecem com seu conteúdo:",
  "rootChange.retirementBlockedHeading":
    "O local antigo permanece até que isto seja resolvido:",
  "rootChange.retirementPermitted":
    "Nada impede a aposentadoria do local antigo.",
  "rootChange.verificationStatement":
    "{files} arquivos ({bytes}) são verificados por completo no destino antes de qualquer origem ir para a lixeira.",
  "rootChange.insufficientSpace":
    "O destino não tem os {required} necessários.",
  "rootChange.typedConfirmationPrompt": "Digite a frase para confirmar",
  "rootChange.reason.root_identity_retained":
    "A raiz mantém sua identidade; só o caminho muda.",
  "rootChange.reason.catalog_only_root_change":
    "Sem arquivos rastreados, então é apenas uma reatribuição de catálogo.",
  "rootChange.reason.title_blocked_for_root_change":
    "Este título ainda não pode entrar na alteração de raiz.",
  "rootChange.reason.unknown_root_content":
    "Conteúdo na raiz que nenhum título explica.",
  "rootChange.reason.source_retirement_blocked":
    "O local antigo ainda não pode ser aposentado.",
  "rootChange.reason.file_outside_title_folder":
    "Um arquivo rastreado que está fora da pasta do seu título.",
  "rootChange.reason.hardlinked_source":
    "O arquivo de origem tem outros links físicos, que não acompanham a movimentação.",
  "rootChange.reason.roots_consolidated":
    "Todos os títulos desta raiz passam para a raiz de destino.",
  "rootChange.reason.default_root_transferred":
    "A raiz de destino passa a ser a padrão desta biblioteca.",
  "rootChange.reason.moves_into_unused_folder":
    "Move-se para uma pasta que nada ocupa.",
  "rootChange.reason.merges_with_destination_title":
    "Mescla com um título de destino com o qual compartilha identidade.",
  "rootChange.reason.folder_name_uniqued":
    "O nome da pasta está ocupado no destino, então esta é renomeada.",
  "rootChange.reason.catalog_only_consolidation":
    "Sem arquivos rastreados, então é apenas uma reatribuição de catálogo.",
  "rootChange.reason.destination_folder_exists":
    "A pasta de destino já existe.",
  "rootChange.retirementBlocker.blocked_titles":
    "Alguns títulos não podem entrar na operação.",
  "rootChange.retirementBlocker.unexplained_source_content":
    "Conteúdo na origem que nada explica.",
  "rootChange.refusal.root_change_path_not_absolute":
    "Informe um caminho absoluto.",
  "rootChange.refusal.root_change_paths_overlap":
    "O novo caminho está dentro do antigo, ou o contrário.",
  "rootChange.refusal.root_change_source_root_is_symlink":
    "Esta raiz é um link simbólico. Aponte-a para o diretório real primeiro.",
  "rootChange.refusal.root_change_source_root_unavailable":
    "Esta raiz não pode ser lida agora, então seu conteúdo não pode ser planejado.",
  "rootChange.refusal.root_change_destination_not_empty":
    "O novo caminho já tem conteúdo. Escolha um diretório vazio ou novo.",
  "rootChange.refusal.root_change_destination_parent_missing":
    "O diretório pai do novo caminho não existe.",
  "rootChange.refusal.root_change_destination_is_configured_root":
    "Esse caminho já está configurado como raiz de outra biblioteca.",
  "rootChange.refusal.root_change_destination_conflicts_with_recycle_bin":
    "Esse caminho se sobrepõe à lixeira personalizada: ele não pode conter a lixeira nem ficar dentro dela.",
  "rootChange.refusal.root_change_mode_not_supported":
    'Uma mudança de raiz sempre move os arquivos; "os arquivos já estão lá" não é oferecido aqui.',
  "rootChange.refusal.root_consolidation_path_not_absolute":
    "Informe um caminho absoluto.",
  "rootChange.refusal.root_consolidation_same_root":
    "Uma raiz não pode ser incorporada a si mesma.",
  "rootChange.refusal.root_consolidation_paths_overlap":
    "Uma dessas raízes está dentro da outra.",
  "rootChange.refusal.root_consolidation_source_root_is_symlink":
    "Esta raiz é um link simbólico. Aponte-a para o diretório real primeiro.",
  "rootChange.refusal.root_consolidation_source_root_unavailable":
    "Esta raiz não pode ser lida agora, então seu conteúdo não pode ser planejado.",
  "rootChange.refusal.root_consolidation_destination_root_unavailable":
    "A raiz de destino não pode ser lida agora, então não dá para planejar contra o que ela já contém.",
  "rootChange.refusal.root_consolidation_mode_not_supported":
    'Uma consolidação sempre move os arquivos; "os arquivos já estão lá" não é oferecido aqui.',
  "indexerSearch.queryPlaceholder":
    "Buscar um lançamento em todos os indexadores…",
  "indexerSearch.scope.indexers": "Indexadores",
  "indexerSearch.scope.indexersAll": "Todos ({{count}})",
  "indexerSearch.scope.indexersSome": "{{count}} selecionados",
  "indexerSearch.scope.indexersAllOption": "Todos os indexadores",
  "indexerSearch.scope.categories": "Categorias",
  "indexerSearch.advanced": "Avançado",
  "indexerSearch.advanced.minSize": "Tamanho mín.",
  "indexerSearch.advanced.maxSize": "Tamanho máx.",
  "indexerSearch.advanced.minSeeders": "Seeders mín.",
  "indexerSearch.advanced.maxAge": "Idade máx.",
  "indexerSearch.advanced.limit": "Limite de resultados",
  "indexerSearch.page.next": "Próxima página",
  "indexerSearch.page.localSort":
    "A ordenação e os filtros se aplicam a esta página. Cada nova página segue a ordem do servidor, da mais recente para a mais antiga.",
  "indexerSearch.page.pending":
    "Alguns indexadores ainda estão buscando. Continue para verificar se há mais resultados.",
  "indexerSearch.error.capacity":
    "O cache de buscas está cheio. Inicie uma nova busca depois que outras buscas terminarem.",
  "indexerSearch.error.cursor":
    "Um indexador repetiu o cursor de página e não pode continuar esta busca.",
  "indexerSearch.error.offset":
    "Esta continuação de busca é inválida. Inicie a busca novamente.",
  "indexerSearch.error.cancelled": "Esta busca foi cancelada.",
  "indexerSearch.error.expired":
    "Esta página expirou. Inicie a busca novamente.",
  "indexerSearch.error.limited":
    "Todos os indexadores selecionados estão em espera. Tente novamente mais tarde.",
  "indexerSearch.error.unavailable":
    "Nenhum indexador selecionado conseguiu responder a esta busca.",
  "indexerSearch.unit.gib": "GiB",
  "indexerSearch.unit.days": "dias",
  "indexerSearch.unit.perIndexer": "por indexador",
  "indexerSearch.saveSearch": "Salvas",
  "indexerSearch.saveCurrentSearch": "Salvar busca atual",
  "indexerSearch.savedSearchesEmpty": "Nenhuma busca salva ainda.",
  "indexerSearch.health.releases": "{{count}} lançamentos",
  "indexerSearch.health.indexers": "{{answered}}/{{total}} indexadores",
  "indexerSearch.health.elapsed": "{{seconds}} s",
  "indexerSearch.health.stillSearching":
    "{{count}} de {{total}} ainda buscando",
  "indexerSearch.health.failed": "falhou",
  "indexerSearch.health.coolingDown": "em pausa",
  "indexerSearch.health.partial": "{{count}} · parcial",
  "indexerSearch.health.skipped": "ignorado",
  "indexerSearch.skipReason.indexerDisabled": "O indexador está desativado",
  "indexerSearch.skipReason.temporarilyDisabled": "Desativado temporariamente",
  "indexerSearch.skipReason.temporarilyDisabledUntil":
    "Desativado temporariamente até {{time}}",
  "indexerSearch.skipReason.backedOff": "Em pausa após falhas recentes",
  "indexerSearch.skipReason.backedOffUntil": "Em pausa até {{time}}",
  "indexerSearch.skipReason.noTextSearch":
    "Não oferece suporte a busca por texto",
  "indexerSearch.skipReason.queryBudget": "Acima do limite de consultas",
  "indexerSearch.skipReason.queryBudgetUntil":
    "Acima do limite de consultas até {{time}}",
  "indexerSearch.skipReason.queryBudgetRetryAfter":
    "Acima do limite de consultas; pode ser consultado novamente em {{seconds}} s",
  "indexerSearch.queryBudget.partlySearched":
    "Buscado em parte: o limite de consultas interrompeu as solicitações restantes. Os resultados das solicitações enviadas são mantidos.",
  "indexerSearch.caps.fresh": "Recursos do snapshot em cache",
  "indexerSearch.caps.managed": "Recursos do indexador gerenciado",
  "indexerSearch.caps.refreshed": "Recursos atualizados",
  "indexerSearch.caps.stale": "Usando os recursos anteriores",
  "indexerSearch.caps.permissive":
    "Recursos desconhecidos; tentando a busca solicitada",
  "indexerSearch.caps.provider": "Recursos declarados pelo provedor",
  "indexerSearch.caps.unknown": "Fonte dos recursos indisponível",
  "indexerSearch.caps.refreshFailed": "Falha ao atualizar os recursos",
  "indexerSearch.caps.refreshDeferred": "Atualização dos recursos adiada",
  "indexerSearch.caps.refreshUnavailable":
    "Atualização dos recursos indisponível",
  "indexerSearch.caps.retryAfter":
    "Atraso de nova tentativa do provedor: {{seconds}} segundos",
  "indexerSearch.health.retryFailed": "Repetir os que falharam",
  "indexerSearch.refine.title": "Refinar",
  "indexerSearch.refine.reset": "Redefinir",
  "indexerSearch.facet.protocol": "Protocolo",
  "indexerSearch.facet.resolution": "Resolução",
  "indexerSearch.facet.source": "Fonte",
  "indexerSearch.facet.videoCodec": "Codec de vídeo",
  "indexerSearch.facet.audioCodec": "Codec de áudio",
  "indexerSearch.facet.audioChannels": "Canais de áudio",
  "indexerSearch.facet.audio": "Áudio e HDR",
  "indexerSearch.facet.flags": "Sinalizadores",
  "indexerSearch.facet.indexer": "Indexador",
  "indexerSearch.facet.size": "Tamanho",
  "indexerSearch.facet.usenet": "Usenet",
  "indexerSearch.facet.torrent": "Torrent",
  "indexerSearch.facet.atmos": "Atmos",
  "indexerSearch.facet.dolbyVision": "Dolby Vision",
  "indexerSearch.facet.hdr": "HDR",
  "indexerSearch.facet.freeleech": "Freeleech",
  "indexerSearch.facet.uploadFactor": "Upload {{factor}}×",
  "indexerSearch.facet.proper": "Proper",
  "indexerSearch.sizeRange": "{{min}} – {{max}} GiB",
  "indexerSearch.results.matched": "{{count}} exibidos",
  "indexerSearch.sort.label": "Ordenar",
  "indexerSearch.column.release": "Lançamento",
  "indexerSearch.column.indexer": "Indexador",
  "indexerSearch.column.size": "Tamanho",
  "indexerSearch.column.age": "Idade",
  "indexerSearch.column.peers": "Pares",
  "indexerSearch.row.select": "Selecionar lançamento",
  "indexerSearch.row.grab": "Capturar",
  "indexerSearch.row.download": "Baixar arquivo",
  "indexerSearch.download.unavailable":
    "Este lançamento é um link magnet e não possui arquivo para baixar",
  "indexerSearch.row.expand": "Mostrar detalhes",
  "indexerSearch.row.collapse": "Ocultar detalhes",
  "indexerSearch.row.grabs": "{{count}} capturas",
  "indexerSearch.row.swarm":
    "{{seeders}} seeders · {{leechers}} leechers · {{peers}} peers",
  "indexerSearch.protocol.nzb": "NZB",
  "indexerSearch.protocol.torrent": "Torrent",
  "indexerSearch.protocol.http": "HTTP",
  "indexerSearch.detail.title": "Detalhes do lançamento",
  "indexerSearch.detail.publishDate": "Publicado",
  "indexerSearch.detail.releaseGroup": "Grupo de lançamento",
  "indexerSearch.detail.openOnIndexer": "Abrir no indexador",
  "indexerSearch.detail.notAvailable": "Não informado",
  "indexerSearch.detail.leechers": "Leechers",
  "indexerSearch.detail.volumeFactors": "Fator de download / upload",
  "indexerSearch.detail.minimumSeedRatio": "Proporção mínima de seed",
  "indexerSearch.detail.minimumSeedTime": "Tempo mínimo de seed",
  "indexerSearch.age.hours": "{{count}} h",
  "indexerSearch.age.days": "{{count}} d",
  "indexerSearch.age.months": "{{count}} me",
  "indexerSearch.age.years": "{{count}} a",
  "indexerSearch.footer.selected": "{{count}} selecionados",
  "indexerSearch.footer.grabSelected": "Capturar selecionados",
  "indexerSearch.footer.downloadSelected": "Baixar {{count}}",
  "indexerSearch.empty.prompt":
    "Digite uma consulta e busque nos seus indexadores.",
  "indexerSearch.empty.searching": "Buscando nos indexadores…",
  "indexerSearch.empty.noResults": "Nenhum lançamento correspondente.",
  "grabDialog.title.one": "Capturar lançamento",
  "grabDialog.title.many": "Capturar {{count}} lançamentos",
  "grabDialog.summary.mix": "MISTO",
  "grabDialog.summary.mixed": "{{count}} lançamentos selecionados",
  "grabDialog.assign.label": "Atribuir a um título",
  "grabDialog.assign.placeholder": "Pesquise os títulos da sua biblioteca…",
  "grabDialog.assign.count": "{{shown}} de {{total}} títulos",
  "grabDialog.assign.loading": "Pesquisando títulos…",
  "grabDialog.assign.empty": "Nenhum título da biblioteca corresponde.",
  "grabDialog.gap.missing": "{{count}} faltando",
  "grabDialog.gap.complete": "Completo",
  "grabDialog.gap.wanted": "Desejado",
  "grabDialog.season": "Temporada",
  "grabDialog.episode": "Episódio",
  "grabDialog.episodic.help":
    "Deixe os dois campos vazios e o Scryer lê a temporada e o episódio do nome do lançamento.",
  "grabDialog.episodic.incomplete":
    "Informe temporada e episódio juntos, ou deixe os dois vazios.",
  "grabDialog.assign.suggested": "Títulos sugeridos",
  "grabDialog.routing.loading": "Resolvendo clientes de download…",
  "grabDialog.routing.single": "1 lançamento",
  "grabDialog.routing.group": "{{count}} lançamentos",
  "grabDialog.category": "Categoria",
  "grabDialog.category.default": "Padrão do cliente",
  "grabDialog.footer.partial": "{{count}} enviados",
  "grabDialog.cta.grab": "Capturar",
  "grabDialog.client": "Cliente de download",
  "grabDialog.client.placeholder": "Escolha um cliente de download",
  "grabDialog.client.none": "Nenhum cliente de download está habilitado.",
  "grabDialog.option.replace":
    "Substituir o arquivo existente por este lançamento",
  "grabDialog.option.acknowledge":
    "Entendo que este lançamento foi rejeitado por {{codes}}",
  "grabDialog.conflict": "{{name}} já tem um download em andamento.",
  "grabDialog.status.unlinked": "{{name}} enviado para {{client}}",
  "grabDialog.status.failed": "{{name}}: {{reason}}",
  "grabDialog.error.expired":
    "Esse lançamento não está mais em uma busca ativa. Execute a busca novamente.",
  "grabDialog.error.additionalScope":
    "{{name}} abrange mais de um episódio, então não pode ser enfileirado como arquivo adicional. Só é possível com um filme ou um único episódio.",

  // ── Regras de solicitações ──────────────────────────────────────────
  "settings.requestRules": "Regras de solicitações",
  "settings.noRequestRulesFound": "Ainda não há regras de solicitações.",
  "settings.requestRulesDefault":
    "Sem nenhuma regra ativada, as solicitações de membros com Aprovar automaticamente são aprovadas e todas as outras aguardam revisão.",
  "settings.requestRuleEnabledUpdated": "{{name}} atualizada.",
  "settings.requestRuleRequesterFieldsHint":
    "Esta regra lê campos do solicitante e precisa da permissão Gerenciar permissões para ser salva.",
  "settings.requestRuleLibraries": "Bibliotecas",
  "settings.requestRuleLibrariesAll": "Todas as bibliotecas",
  "settings.requestRuleLibrariesHelp":
    "Deixe todas as caixas desmarcadas para aplicar esta regra às solicitações de todas as bibliotecas.",
  "settings.requestRuleCopy": "Copiar regra",
  "settings.requestRuleCreate": "Criar regra",
  "settings.requestRuleUpdate": "Atualizar regra",
  "settings.requestRuleCreateNew": "Nova regra de solicitações",
  "settings.requestRuleCreated":
    "Regra de solicitações criada. Ela fica desativada até você habilitá-la.",
  "settings.requestRuleUpdated": "Regra de solicitações atualizada.",
  "settings.requestRuleDeleted": "Regra de solicitações {{name}} excluída.",
  "settings.requestRuleDeleting":
    "Excluir a regra de solicitações {{name}}? As decisões registradas são mantidas.",
  "settings.requestRuleValidationRequired":
    "Uma regra de solicitações precisa de um nome e de um comparador.",
  "settings.requestRuleConfirmDiscardTitle": "Descartar alterações não salvas?",
  "settings.requestRuleConfirmDiscardDescription":
    "O comparador no editor não foi salvo. Continuar substitui ele.",
  "settings.requestPreviewTitle": "Testar esta regra em uma solicitação",
  "settings.requestPreviewSubtitle":
    "Executa um comparador em uma solicitação que você descreve. Nada é enviado e nada é registrado.",
  "settings.requestPreviewRuleSelect": "Regra",
  "settings.requestPreviewRuleSelectPlaceholder": "Escolha uma regra",
  "settings.requestPreviewUser": "Solicitante",
  "settings.requestPreviewUserPlaceholder": "Escolha uma conta",
  "settings.requestPreviewLibrary": "Biblioteca",
  "settings.requestPreviewLibraryPlaceholder": "Escolha uma biblioteca",
  "settings.requestPreviewProfile": "Perfil de qualidade",
  "settings.requestPreviewProfilePlaceholder": "Escolha um perfil",
  "settings.requestPreviewMonitor": "Monitoramento",
  "settings.requestPreviewLease": "Manter por",
  "settings.requestPreviewLeaseDays": "Dias",
  "settings.requestPreviewMedia": "Mídia",
  "settings.requestPreviewMediaPlaceholder": "Buscar um título",
  "settings.requestPreviewMediaSelected": "Usando {{title}}.",
  "settings.requestPreviewRun": "Executar prévia",
  "settings.requestPreviewRunning": "Executando…",
  "settings.requestPreviewMetadataPartial": "Metadados incompletos",
  "settings.requestPreviewShowInput": "Mostrar a entrada que o comparador viu",
  "settings.requestPreviewHideInput": "Ocultar a entrada",
  "settings.requestPreviewInputUnavailable":
    "Não foi possível reler o documento de entrada.",
  "settings.requestPreviewUndefinedTags":
    "Defina-as em Configurações › Tags antes que possam ser aplicadas.",
  "settings.requestDecisionsTitle": "Decisões recentes",
  "settings.requestNavRules": "Regras",
  "settings.requestNavTry": "Testar uma solicitação",
  "settings.requestNavDecisions": "Decisões",
  "settings.requestDecisionsOutcomeFilter": "Resultado",
  "settings.requestDecisionsOutcomeAll": "Qualquer resultado",
  "settings.requestDecisionsColTime": "Avaliada",
  "settings.requestDecisionsColOutcome": "Resultado",
  "settings.requestDecisionsColVotes": "Votos",
  "settings.requestDecisionsColReasons": "Motivos",
  "settings.requestDecisionsEmpty": "Nenhuma decisão registrada ainda.",
  "settings.requestDecisionsPolicySaid": "As regras disseram {{outcome}}.",
  "settings.requestDecisionNoVotes": "Nenhuma regra votou.",
  "settings.requestDecisionOtherRules": "Outras regras avaliadas: {{count}}",
  "settings.requestDecisionHeld": "retida",
  "settings.requestTemplateGallery": "Regras iniciais",
  "settings.requestTemplateGalleryTagNote":
    "Um modelo que emite uma tag precisa dessa tag definida em Configurações › Tags; as não definidas são descartadas quando uma solicitação é decidida.",
  "settings.requestTemplateApply": "Carregar no editor",
  "settings.requestTemplatePersonTargetedBadge": "Cita pessoas",
  "settings.requestTemplateNamedRequestersTitle":
    "Solicitantes indicados, mídia para toda a família",
  "settings.requestTemplateNamedRequestersDescription":
    "Aprova solicitações de três pessoas indicadas quando a certificação é para toda a família, e adiciona uma tag às mais adequadas para a família. Os nomes são marcadores: use o seletor de contas para substituí-los antes de salvar.",
  "settings.requestTemplateShortLeaseTitle": "Concessões curtas de uma pessoa",
  "settings.requestTemplateShortLeaseDescription":
    "Aprova as solicitações de uma pessoa indicada quando ela pede para manter a mídia por duas semanas ou menos. Uma solicitação para manter para sempre não tem contagem de dias, então não é aprovada aqui.",
  "settings.requestTemplateLowResolutionTitle":
    "Solicitações de baixa resolução",
  "settings.requestTemplateLowResolutionDescription":
    "Aprova as solicitações de uma pessoa indicada quando o perfil de qualidade escolhido chega no máximo a 720p.",
  "settings.requestTemplateDenyAdultTitle": "Negar conteúdo adulto",
  "settings.requestTemplateDenyAdultDescription":
    "Nega qualquer solicitação de mídia que os metadados marcam como adulta e registra o motivo. Não cita ninguém, então se aplica a todos os solicitantes.",
  "settings.requestTemplateMonthlyQuotaTitle": "Cota mensal de aprovações",
  "settings.requestTemplateMonthlyQuotaDescription":
    "Envia uma solicitação para revisão quando o solicitante já teve cinco aprovadas nos últimos trinta dias. Nunca nega; pede que uma pessoa analise.",
  "settings.requestTemplateHoldApprovalListsTitle":
    "Reter solicitações de listas de membros com a política Aprovação",
  "settings.requestTemplateHoldApprovalListsDescription":
    "Envia uma solicitação de lista para revisão quando o dono da lista está com a política de listas Aprovação. Solicitações manuais são mantidas como estão.",
  "settings.requestTemplateDenyPersonalListAbove1080pTitle":
    "Negar solicitações de listas pessoais acima de 1080p",
  "settings.requestTemplateDenyPersonalListAbove1080pDescription":
    "Nega uma solicitação da lista pessoal de um membro quando o perfil de qualidade dela vai acima de 1080p. Listas públicas e solicitações manuais são mantidas como estão.",
  "settings.refReqTitle": "Referência de entrada de solicitações",
  "settings.refReqIntro":
    "Uma regra de solicitação lê um documento que descreve a solicitação, a pessoa que a fez, a biblioteca de destino e o que o Scryer sabe sobre a mídia. Os fatos são valores simples. Um fato que o Scryer não conseguiu observar simplesmente não existe, e uma regra que lê um fato ausente retém a solicitação para uma pessoa em vez de adivinhar — você nunca precisa escrever essa proteção.",
  "settings.refReqOutputTitle": "O que uma regra de solicitação define",
  "settings.refReqOutputIntro":
    "Uma regra precisa definir um voto, um valor que molda a aprovação, ou add_tags; uma que não define nenhum deles é recusada ao ser salva. Heads com valor recebem literais simples com :=.",
  "settings.refReqOutputApprove":
    "approve — a solicitação pode ser concedida sem que uma pessoa a veja.",
  "settings.refReqOutputDeny":
    "deny — a solicitação é recusada. Entre regras, uma negação prevalece sobre qualquer outro voto; dentro de uma regra, manual prevalece sobre deny.",
  "settings.refReqOutputManual":
    "manual — a solicitação vai para uma pessoa, a menos que outra regra a negue. Uma regra que gera erro ou fica retida conta como manual.",
  "settings.refReqOutputTags":
    'add_tags := ["…"] — tags para o título, aplicadas somente em uma aprovação.',
  "settings.refReqOutputSetQualityProfile":
    'set_quality_profile := "Profile name" — aprova com este perfil de qualidade em vez do solicitado.',
  "settings.refReqOutputSetLeaseDays":
    "set_lease_days := 30 — aprova com esta concessão. 0 mantém o título para sempre; caso contrário, de 1 a 3650 dias.",
  "settings.refReqOutputSetMonitor":
    'set_monitor := "FUTURE_EPISODES" — aprova com este monitoramento: MONITORED ou UNMONITORED para filmes; FUTURE_EPISODES, MISSING_AND_FUTURE_EPISODES, ALL_EPISODES, PILOT, ALL_SEASON_PILOTS ou NONE para séries e anime.',
  "settings.refReqOutputSetMonitorSeasons":
    "set_monitor_seasons := [1] — aprova monitorando apenas estas temporadas, para séries e anime. Substitui o monitoramento solicitado e não pode ser combinado com set_monitor.",
  "settings.refReqOutputSetAudioLanguages":
    'set_required_audio_languages := ["eng"] e set_preferred_audio_languages := ["jpn", "eng"] — substituem as listas de idiomas de áudio solicitadas.',
  "settings.refReqOutputNotify": 'notify := "…" — envia esta notificação.',
  "settings.refReqOutputShapingOutcome":
    "Uma solicitação aprovada automaticamente recebe esses valores. Uma solicitação retida para revisão os mostra ao aprovador como sugestões, e uma negada os lista apenas no seu rastro. Quando duas regras definem valores diferentes para a mesma coisa, a solicitação fica retida para revisão.",
  "settings.refReqOutputNoSchedule":
    "As regras de solicitação não têm agendamento: são executadas em cada solicitação e na verificação prévia do solicitante.",
  "settings.refReqOutputReasons":
    'reasons contains "…" — códigos estáveis mostrados ao solicitante.',
  "settings.refReqOutputNoPackage":
    "Não escreva uma linha package ou import. O Scryer gera ambas e as remove novamente quando entrega o matcher a este editor.",
  "search.keepFor": "Manter por",
  "search.keepForForever": "Para sempre",
  "search.keepForDays": "{{count}} dias",
  "search.keepForCustom": "Um número de dias…",
  "search.keepForCustomLabel": "Dias de retenção",
  "search.keepForHelp":
    "Por quanto tempo o Scryer guarda esta mídia para você. Quando o prazo acaba, uma regra de ciclo de vida pode removê-la; guardar para sempre nunca expira.",
  "requests.preflightAutoApprove": "Isto será aprovado automaticamente",
  "requests.preflightManualReview": "Isto precisa de aprovação",
  "requests.preflightDeny": "Isto seria negado: {{reasons}}",
  "requests.preflightTags": "Receberá as tags {{tags}}.",
  "requests.shapingTitle": "Uma aprovação seria alterada para",
  "requests.shapingSetBy": "definido por {{rule}}",
  "requests.shapingConflict":
    "{{head}}: as regras definem valores diferentes, então uma pessoa decide",
  "requests.shapingSuggested": "Sugerido pela regra {{rule}}",
  "requests.shapingLeaseDays": "{{count}} dias",
  "requests.shapingSeasons": "Temporadas {{seasons}}",
  "requests.fallbackShapingConflict":
    "As regras definem valores diferentes para a mesma coisa, então uma pessoa decide.",
  "requests.fallbackShapingInvalid":
    "As regras aprovariam, mas um valor que elas definem não pode ser aplicado a esta solicitação, então uma pessoa decide.",
  "requests.fallbackReportConflict":
    "As regras de relatório discordam sobre este relatório, então uma pessoa decide.",
  "settings.refReqSectionReport":
    "— O relatório de arquivo ruim que uma regra de relatório decide; ausente para uma solicitação de mídia",
  "settings.refReqReportReason":
    "corrupted, wrong_content, wrong_language, audio_out_of_sync, poor_quality ou other",
  "settings.refReqReportRemediation":
    "O que o autor do relatório pediu: mark_bad ou recycle_and_search",
  "settings.refReqReportProvenance":
    "grabbed quando o arquivo veio de uma captura conhecida; caso contrário, unknown",
  "settings.refReqReportHasDetails":
    "Se o autor do relatório descreveu o problema",
  "settings.refReqReportTitleId": "O título do arquivo relatado",
  "settings.refReqReportMediaFileId":
    "O arquivo relatado; os caminhos não são expostos",
  "settings.refReqReportAffectedEpisodeIds":
    "Episódios contidos no arquivo relatado",
  "settings.refReqReportAffectedSeriesMovieLinkIds":
    "Vínculos série-filme atendidos pelo arquivo relatado",
  "settings.refReqSectionReportFacts":
    "— O que o Scryer sabe sobre o autor do relatório e a mídia",
  "settings.refReqSectionReportObservations":
    "— Se cada fato do relatório é conhecido",
  "settings.refReqReportFactsReporterRequestedMedia":
    "True quando uma solicitação aprovada do autor do relatório criou o título e abrangeu a mídia relatada",
  "settings.refReqReportFactsReporterRequestedMediaValue":
    "O valor do fato quando conhecido",
  "settings.requestPreviewReportReview":
    "Enviar este relatório de exemplo o deixaria para revisão.",
  "settings.requestPreviewReportReject":
    "Enviar este relatório de exemplo o rejeitaria.",
  "settings.requestPreviewReportMarkBad":
    "Enviar este relatório de exemplo marcaria o arquivo como ruim. Uma exclusão e busca solicitadas ainda aguardariam um operador.",
  "requests.preflightReason": "Motivo: {{reason}}.",
  "requests.preflightMetadataPartial":
    "O Scryer não conseguiu ler tudo sobre este título, então uma pessoa decidirá.",
  "requests.leaseForever": "Mantido para sempre",
  "requests.leaseRequested": "Pedido por {{count}} dias",
  "requests.leaseDormant": "{{count}} dias a partir da primeira importação",
  "requests.leaseActive": "Mantido até {{date}}",
  "requests.leaseExpired": "Concessão expirada",
  "requests.leaseReleased": "Concessão liberada",
  "requests.decisionTitle": "Como isto foi decidido",
  "requests.decisionPolicySaid":
    "As regras indicaram {{outcome}}; outra coisa decidiu a solicitação.",
  "requests.decisionVotes": "Votos das regras",
  "requests.decisionNothingToShow":
    "Nenhuma regra se manifestou sobre esta solicitação.",
  "requests.decisionOutcomeAutoApprove": "Aprovada por regra",
  "requests.decisionOutcomeManualReview": "Enviada para revisão",
  "requests.decisionOutcomeDeny": "Negada por regra",
  "requests.denyReason": "Negada porque: {{reasons}}",
  "requests.policyTagsLabel": "Receberia as tags",
  "requests.voteApprove": "aprovar",
  "requests.voteDeny": "negar",
  "requests.voteManual": "revisão",
  "requests.voteAbstain": "sem opinião",
  "requests.voteNone": "sem voto",
  "requests.voteFailed": "falhou ao executar",
  "requests.fallbackRuleManual":
    "Uma regra pediu que uma pessoa analisasse isto.",
  "requests.fallbackHeld":
    "Uma regra não conseguiu decidir porque algo que ela lê era desconhecido.",
  "requests.fallbackError":
    "Uma regra falhou ao executar, então a solicitação foi para uma pessoa.",
  "requests.fallbackErrorRules":
    "{{rules}} falharam ao executar, então a solicitação foi para uma pessoa.",
  "requests.fallbackNoRuleMatched":
    "Nenhuma regra correspondeu a esta solicitação.",
  "requests.fallbackLibraryPermission":
    "Aprovada pela permissão Aprovar solicitações automaticamente do solicitante.",
  "requests.approvedLease": "Manter por",
  "requests.approvedLeaseKeepForever": "Para sempre, como pedido",
  "requests.approvedLeaseKeepRequested": "{{count}} dias, como pedido",
  "requests.approvedAudioLanguages": "Idiomas de áudio",
  "requests.approvedTags": "Tags",
  "requests.approvedTagsHelp":
    "Aplicadas ao título quando você aprova. Pré-preenchidas com o que as regras emitiram; adicione ou remova qualquer tag que um administrador tenha definido em Configurações > Tags.",
  "requests.approvedTagsNone": "Nenhuma tag será aplicada.",
  "requests.claimsShow": "Retenção",
  "requests.claimsHide": "Ocultar retenção",
  "requests.claimsEmpty": "Nada está retendo este título.",
  "requests.claimExpiresAt": "Retido até {{date}}",
  "requests.claimDurationDays":
    "{{count}} dias, a partir da primeira importação",
  "requests.claimReleasedReason": "Liberada: {{reason}}",
  "requests.claimStateDormant": "Aguardando importação",
  "requests.claimStateActive": "Retendo",
  "requests.claimStateExpired": "Expirada",
  "requests.claimStateReleased": "Liberada",
  "requests.claimStateConverted": "Substituída",
  "requests.claimExtend": "Estender",
  "requests.claimExtendTitle": "Estender esta retenção",
  "requests.claimExtendUntil": "Reter até",
  "requests.claimMakePermanent": "Manter permanentemente",
  "requests.claimRelease": "Liberar",
  "requests.claimReleaseTitle": "Liberar esta retenção",
  "requests.claimReleaseReason": "Motivo",
  "requests.claimReleaseReasonPlaceholder":
    "Por que esta retenção está sendo removida",
  "requests.claimReleaseReasonHelp":
    "Um motivo é obrigatório; ele é registrado na retenção.",
  "status.requestApprovedClaimFailed":
    "{{name}} aprovado, mas nada o está retendo: {{error}}",
  "status.claimExtended": "Retenção estendida.",
  "status.claimMadePermanent": "O título agora está retido permanentemente.",
  "status.claimReleased": "Retenção liberada.",
  "settings.refReqSectionInput": "— A solicitação em decisão",
  "settings.refReqInputSchemaVersion":
    "Versão do formato deste documento; só muda quando campos são adicionados",
  "settings.refReqInputEvaluationTime":
    "Carimbo de data/hora RFC3339 em que a solicitação foi avaliada",
  "settings.refReqSectionNow":
    "— O relógio no momento da avaliação, para regras que dependem de quando uma solicitação chega",
  "settings.refReqNowWeekday":
    "Dia da semana em UTC, em minúsculas e em inglês (monday … sunday)",
  "settings.refReqNowHourUtc": "Hora do dia em UTC, de 0 a 23",
  "settings.refReqSectionRequester":
    "— A pessoa que fez a solicitação. Um matcher que lê qualquer um destes precisa da autoridade de gerenciamento de permissões para ser salvo",
  "settings.refReqRequesterUserId": "Identificador da conta solicitante",
  "settings.refReqRequesterUsername": "Nome de usuário da conta solicitante",
  "settings.refReqRequesterAccountKind":
    "Como a conta foi criada: local, ou external_auto_provisioned para uma conta criada no primeiro login por um provedor de identidade",
  "settings.refReqRequesterAppPermissions":
    "Permissões globais do aplicativo que a conta tem",
  "settings.refReqRequesterLibraryPermissions":
    "Permissões que a conta tem na biblioteca da qual está solicitando",
  "settings.refReqRequesterLinkedProviders":
    "Provedores de servidor de mídia e de identidade que a conta vinculou",
  "settings.refReqRequesterCreatedAt":
    "Quando a conta foi criada; ausente para uma conta criada antes de o Scryer registrar isso",
  "settings.refReqRequesterLastLoginAt":
    "Quando a conta fez login pela última vez; ausente quando o Scryer não tem registro de login",
  "settings.refReqRequesterAccountAgeDays":
    "Dias inteiros desde que a conta foi criada; ausente quando o horário de criação está ausente",
  "settings.refReqSectionLibrary": "— A biblioteca de destino da solicitação",
  "settings.refReqLibraryId": "Identificador da biblioteca",
  "settings.refReqLibraryName": "Nome da biblioteca",
  "settings.refReqLibraryFacet":
    "Tipo de mídia que a biblioteca contém (movie, series ou anime)",
  "settings.refReqLibraryIsDefault":
    "True quando esta é a biblioteca padrão para o seu tipo",
  "settings.refReqSectionRequest": "— O que foi pedido",
  "settings.refReqRequestOrigin":
    "De onde veio a solicitação: manual, public_list ou personal_list",
  "settings.refReqRequestTitle": "Título como estava no momento da solicitação",
  "settings.refReqRequestYear":
    "Ano de lançamento, quando o provedor o conhecia",
  "settings.refReqRequestExternalIds":
    "Identificadores do provedor; veja input.request.external_ids abaixo",
  "settings.refReqRequestQualityProfileId":
    "Identificador do perfil de qualidade escolhido pelo solicitante",
  "settings.refReqRequestQualityProfileName": "Nome desse perfil",
  "settings.refReqRequestMonitorType":
    "Monitoramento pedido pelo solicitante, em minúsculas e sem espaços, hifens e sublinhados (por exemplo, allepisodes)",
  "settings.refReqRequestMonitorSelectionSeasonCount":
    "Quantas temporadas uma seleção avançada de monitoramento indicou",
  "settings.refReqRequestMonitorSelectionSeasons":
    "Números das temporadas indicadas por uma seleção avançada de monitoramento, da menor para a maior; null quando não há seleção",
  "settings.refReqRequestLeaseForever":
    "True quando o solicitante pediu para manter a mídia para sempre",
  "settings.refReqRequestLeaseDays":
    "Por quantos dias o solicitante pediu para mantê-la; null quando pediu para sempre",
  "settings.refReqRequestRequiredAudioLanguages":
    "Idiomas de áudio que o solicitante disse que o título deve ter. null deixa a cargo da biblioteca; uma lista vazia pede nenhuma exigência",
  "settings.refReqRequestPreferredAudioLanguages":
    "Idiomas de áudio que o solicitante prefere, em ordem. null deixa a cargo da biblioteca",
  "settings.refReqRequestList":
    "A lista que enviou a solicitação; veja input.request.list abaixo. Ausente para uma solicitação manual",
  "settings.refReqSectionExternalIds":
    "— Identificadores do provedor em input.request.external_ids",
  "settings.refReqSectionRequestList":
    "— A lista por trás de uma solicitação de lista, em input.request.list. Ausente para uma solicitação manual e quando a lista não pôde ser lida",
  "settings.refReqRequestListSubscriptionId": "Identificador da lista",
  "settings.refReqRequestListName":
    "Nome da lista; ausente para uma lista pessoal, que nunca é nomeada",
  "settings.refReqRequestListScope": "public ou personal",
  "settings.refReqRequestListMode":
    "O que a lista faz com seus itens: add, hold, request ou discover",
  "settings.refReqRequestListProvider": "O provedor da lista",
  "settings.refReqRequestListOwnerIsRequester":
    "True quando o dono da lista é o solicitante",
  "settings.refReqRequestListOwnerListPolicy":
    "A política de listas do dono: auto, approval ou none; approval quando nenhuma está armazenada",
  "settings.refReqRequestListRank":
    "A posição do item na lista; ausente quando a lista não o classifica",
  "settings.refReqRequestListIsWatchlist":
    "True quando a lista é a própria lista para assistir depois do dono em uma conta vinculada",
  "settings.refReqRequestListSourceType":
    "O tipo de lista no provedor, em minúsculas (por exemplo, watchlist, plantowatch ou list)",
  "settings.refReqExternalIdsTmdb":
    "Identificador do TMDB, quando o provedor tinha um",
  "settings.refReqExternalIdsImdb":
    "Identificador do IMDb, quando o provedor tinha um",
  "settings.refReqExternalIdsTvdb":
    "Identificador do TVDB, quando o provedor tinha um",
  "settings.refReqSectionFacts":
    "— O que o Scryer sabe sobre a mídia e sobre o histórico deste solicitante. Um fato que o Scryer não conseguiu observar fica ausente, e ler um fato ausente retém a solicitação para uma pessoa",
  "settings.refReqFactsAgeRating": "Idade mínima implicada pela certificação",
  "settings.refReqFactsCertifications":
    "Todas as certificações que os metadados contêm; veja input.facts.certifications[] abaixo",
  "settings.refReqFactsCertificationLabel":
    "Rótulo da certificação dos EUA (por exemplo, G, PG, PG-13, R)",
  "settings.refReqFactsCertificationRank":
    "Esse rótulo como número, do menor para o maior, para que as regras possam comparar em vez de listar rótulos",
  "settings.refReqFactsCommonsenseRecommended":
    "Se o Common Sense Media recomenda o título para a sua faixa etária",
  "settings.refReqFactsGenres": "Nomes de gêneros do título",
  "settings.refReqFactsCanonicalTagKeys":
    "Chaves de tags canônicas do Scryer para o título",
  "settings.refReqFactsThemes": "Nomes de temas do título",
  "settings.refReqFactsIsAdult": "Se os metadados marcam o título como adulto",
  "settings.refReqFactsRating": "Avaliação combinada dos metadados",
  "settings.refReqFactsRatingsBySource":
    "As mesmas avaliações indexadas pela fonte que as forneceu",
  "settings.refReqFactsTmdbVoteAverage": "Média de votos do TMDB",
  "settings.refReqFactsTmdbVoteCount": "De quantos votos essa média é composta",
  "settings.refReqFactsPopularity": "Pontuação de popularidade do provedor",
  "settings.refReqFactsRuntimeMinutes": "Duração em minutos",
  "settings.refReqFactsOriginalLanguage": "Código do idioma original",
  "settings.refReqFactsCountry": "País de origem",
  "settings.refReqFactsNetwork": "Emissora que o exibiu",
  "settings.refReqFactsStudio": "Estúdio que o produziu",
  "settings.refReqFactsContentStatus":
    "Status do conteúdo no provedor (por exemplo, Continuing, Ended)",
  "settings.refReqFactsReleaseDate": "Data de lançamento, para filmes",
  "settings.refReqFactsFirstAired": "Data de estreia, para séries",
  "settings.refReqFactsReleaseAgeDays":
    "Há quantos dias foi lançado ou estreou",
  "settings.refReqFactsAwardCount": "Quantos prêmios os metadados registram",
  "settings.refReqFactsQualityProfileTiers":
    "Nomes dos níveis no perfil de qualidade escolhido pelo solicitante",
  "settings.refReqFactsQualityProfileMaxResolution":
    "Maior resolução vertical que esse perfil permite, em pixels",
  "settings.refReqFactsQualityProfileAllowsUpgrades":
    "Se esse perfil continua fazendo upgrades após a primeira captura",
  "settings.refReqFactsExistsInLibraryIds":
    "Bibliotecas que já contêm este título",
  "settings.refReqFactsPreviousRequestCount":
    "Quantas vezes alguém já pediu este título antes",
  "settings.refReqFactsPreviouslyDenied":
    "Se uma dessas solicitações anteriores foi negada",
  "settings.refReqFactsPreviouslyApproved":
    "Se uma dessas solicitações anteriores foi aprovada",
  "settings.refReqFactsPendingRequestCount":
    "Quantas solicitações deste solicitante ainda estão aguardando",
  "settings.refReqFactsApprovedLast30d":
    "Quantas solicitações deste solicitante foram aprovadas nos últimos trinta dias",
  "settings.refReqFactsDeniedLast30d":
    "Quantas foram negadas nos últimos trinta dias",
  "settings.refReqFactsTotalApproved":
    "Quantas solicitações deste solicitante já foram aprovadas no total",
  "settings.refReqFactsActiveLeaseCount":
    "Sobre quantos títulos este solicitante tem uma concessão atualmente",
  "settings.refReqFactsDaysSinceLastRequest":
    "Dias desde que este solicitante pediu algo pela última vez",
  "settings.refReqFactsLibraryTitleCount":
    "Quantos títulos a biblioteca de destino contém",
  "settings.refReqFactsSeasonCount":
    "Quantas temporadas a série tem, para séries",
  "settings.refReqFactsEpisodeCount":
    "Quantos episódios regulares a série tem, para séries",
  "settings.refReqFactsAiredEpisodeCount":
    "Quantos desses episódios foram exibidos até o dia da avaliação",
  "settings.refReqFactsUnairedEpisodeCount":
    "Quantos desses episódios ainda não foram exibidos",
  "settings.refReqFactsNextEpisodeAirDate":
    "Quando o próximo episódio será exibido",
  "settings.refReqFactsTheatricalReleaseDate":
    "Data de lançamento nos cinemas, para filmes",
  "settings.refReqFactsDigitalReleaseDate":
    "Data de lançamento digital, para filmes",
  "settings.refReqFactsPhysicalReleaseDate":
    "Data de lançamento físico (disco), para filmes",
  "settings.refReqFactsHomeReleaseAvailable":
    "Se o filme já saiu em digital ou disco",
  "settings.refReqFactsDaysUntilRelease":
    "Dias até o primeiro lançamento do filme",
  "settings.refReqFactsOtherRequesterCount":
    "Quantos outros membros pediram este título",
  "settings.refReqFactsPendingByOtherRequester":
    "Se a solicitação de outro membro para este título está aguardando",
  "settings.refReqFactsOnRequesterWatchlist":
    "Se o título está na própria lista para assistir do solicitante",
  "settings.refReqFactsRequesterWatchlistDays":
    "Há quanto tempo o título está na lista para assistir do solicitante",
  "settings.refReqFactsListExcluded":
    "Se uma exclusão de lista abrange este título",
  "settings.refReqFactsRequesterTitlesInLibraryCount":
    "Quantos títulos as solicitações deste solicitante adicionaram à biblioteca de destino",
  "settings.refReqFactsStorageRootId":
    "A pasta raiz em que o título seria armazenado",
  "settings.refReqFactsStorageAvailableBytes":
    "Espaço livre nessa raiz, em bytes",
  "settings.refReqFactsStorageTotalBytes":
    "Tamanho total do sistema de arquivos dessa raiz, em bytes",
  "settings.refReqFactsStorageAvailablePercent":
    "Espaço livre nessa raiz, como porcentagem",
  "settings.refReqSectionCertifications":
    "— Uma entrada por certificação em input.facts.certifications",
  "settings.refReqCertCountry": "País em que a certificação foi emitida",
  "settings.refReqCertValue": "A própria certificação (por exemplo, PG-13)",
  "settings.refReqCertSource": "De onde veio a certificação",
  "settings.refReqSectionObservations":
    "— Os mesmos fatos como envelopes completos, para regras que precisam distinguir absent de unknown ou ler o motivo. Ler um fato aqui exclui esse fato da retenção automática: você assume a responsabilidade pela resposta de três valores.",
  "settings.refReqObsStatus":
    "known, absent ou unknown. absent significa que a fonte respondeu e não há valor; unknown significa que o Scryer não conseguiu descobrir. Teste isto antes de ler value — um fato desconhecido nunca é convertido em false, 0 ou uma string vazia.",
  "settings.refReqObsObservedAt":
    "Quando o valor foi observado, se a fonte registrou um horário",
  "settings.refReqObsReason":
    "Código de máquina estável que explica por que o fato é desconhecido ou por que um fato ausente não tem valor",
  "settings.refReqSectionObsCertifications":
    "— Uma entrada por certificação em input.observations.certifications.value",
  "settings.refReqFactsAgeRatingValue":
    "Idade mínima implicada pela certificação; absent com o motivo no_age_rating quando os metadados não indicam nenhuma",
  "settings.refReqFactsCertificationsValue":
    "Uma entrada por certificação; veja input.observations.certifications.value[] abaixo",
  "settings.refReqFactsCertificationLabelValue":
    "O rótulo da certificação dos EUA; absent quando os metadados não contêm certificação dos EUA",
  "settings.refReqFactsCertificationRankValue":
    "Esse rótulo como número, do menor para o maior; absent quando o rótulo é um que o Scryer não classifica",
  "settings.refReqFactsCommonsenseRecommendedValue":
    "True quando o Common Sense Media recomenda o título para a sua faixa etária",
  "settings.refReqFactsGenresValue":
    "Nomes de gêneros, sem duplicatas; uma lista vazia quando os metadados não indicam nenhum",
  "settings.refReqFactsCanonicalTagKeysValue":
    "Chaves de tags canônicas, sem duplicatas",
  "settings.refReqFactsThemesValue": "Nomes de temas, sem duplicatas",
  "settings.refReqFactsIsAdultValue":
    "True quando os metadados marcam o título como adulto",
  "settings.refReqFactsRatingValue": "A avaliação combinada como número",
  "settings.refReqFactsRatingsBySourceValue":
    "Um objeto indexado pelo nome da fonte, com cada valor sendo a avaliação dessa fonte",
  "settings.refReqFactsTmdbVoteAverageValue":
    "A média de votos do TMDB como número",
  "settings.refReqFactsTmdbVoteCountValue":
    "De quantos votos essa média é composta",
  "settings.refReqFactsPopularityValue":
    "A pontuação de popularidade como número",
  "settings.refReqFactsRuntimeMinutesValue": "Duração em minutos inteiros",
  "settings.refReqFactsOriginalLanguageValue": "Idioma original como código",
  "settings.refReqFactsCountryValue": "País de origem",
  "settings.refReqFactsNetworkValue": "Nome da emissora",
  "settings.refReqFactsStudioValue": "Nome do estúdio",
  "settings.refReqFactsContentStatusValue":
    "A string de status do conteúdo no provedor",
  "settings.refReqFactsReleaseDateValue":
    "Data de lançamento conforme informada pela fonte, RFC3339 ou YYYY-MM-DD",
  "settings.refReqFactsFirstAiredValue":
    "Data de estreia conforme informada pela fonte, RFC3339 ou YYYY-MM-DD",
  "settings.refReqFactsReleaseAgeDaysValue":
    "Dias inteiros desde o lançamento ou a estreia",
  "settings.refReqFactsAwardCountValue":
    "Número de prêmios registrados; um zero confirmado quando não há nenhum",
  "settings.refReqFactsAwards":
    "Todos os prêmios que o título ganhou; veja input.facts.awards[] abaixo",
  "settings.refReqFactsAwardsValue":
    "Uma entrada por prêmio ganho; uma lista vazia conhecida quando não ganhou nenhum. Veja input.observations.awards.value[] abaixo",
  "settings.refReqSectionAwards":
    "— Uma entrada por prêmio ganho em input.facts.awards",
  "settings.refReqSectionObsAwards":
    "— Uma entrada por prêmio ganho em input.observations.awards.value",
  "settings.refReqAwardName": "Nome do prêmio",
  "settings.refReqAwardId": "ID do prêmio no Wikidata (por exemplo, Q102427)",
  "settings.refReqAwardYear": "Ano em que o prêmio foi ganho, quando conhecido",
  "settings.refReqAwardRecipient":
    "Quem o ganhou: o próprio título ou a pessoa que o ganhou pelo título",
  "settings.refReqAwardRecipientId": "ID do ganhador no Wikidata",
  "settings.refReqAwardGivenTo":
    "work quando o título o ganhou, person quando uma pessoa o ganhou pelo título",
  "settings.refReqFactsQualityProfileTiersValue":
    "Nomes dos níveis no perfil escolhido, na ordem do perfil",
  "settings.refReqFactsQualityProfileMaxResolutionValue":
    "Maior resolução vertical que o perfil permite, em pixels",
  "settings.refReqFactsQualityProfileAllowsUpgradesValue":
    "True quando o perfil continua fazendo upgrades após a primeira captura",
  "settings.refReqFactsExistsInLibraryIdsValue":
    "Identificadores das bibliotecas que já contêm o título; uma lista vazia quando nenhuma contém",
  "settings.refReqFactsPreviousRequestCountValue":
    "Número de solicitações anteriores deste título por qualquer solicitante",
  "settings.refReqFactsPreviouslyDeniedValue":
    "True quando uma dessas solicitações anteriores foi negada",
  "settings.refReqFactsPreviouslyApprovedValue":
    "True quando uma dessas solicitações anteriores foi aprovada",
  "settings.refReqFactsPendingRequestCountValue":
    "Número de solicitações deste solicitante ainda aguardando decisão",
  "settings.refReqFactsApprovedLast30dValue":
    "Número de aprovadas nos últimos trinta dias, medido em relação ao horário da avaliação",
  "settings.refReqFactsDeniedLast30dValue":
    "Número de negadas nos últimos trinta dias, medido em relação ao horário da avaliação",
  "settings.refReqFactsTotalApprovedValue":
    "Número de solicitações deste solicitante já aprovadas",
  "settings.refReqFactsActiveLeaseCountValue":
    "Número de títulos sobre os quais este solicitante tem uma concessão atualmente, incluindo concessões dormentes",
  "settings.refReqFactsDaysSinceLastRequestValue":
    "Dias inteiros desde a solicitação anterior do solicitante; absent com o motivo no_previous_request quando esta é a primeira",
  "settings.refReqFactsLibraryTitleCountValue":
    "Número de títulos na biblioteca de destino",
  "settings.refReqFactsSeasonCountValue":
    "Número de temporadas; absent com o motivo not_a_series para um filme, unknown com o motivo metadata_unavailable quando a solicitação não traz a estrutura da série",
  "settings.refReqFactsEpisodeCountValue":
    "Número de episódios regulares; absent e unknown como em season_count",
  "settings.refReqFactsAiredEpisodeCountValue":
    "Episódios exibidos quando a solicitação foi feita, mais os agendados até o dia da avaliação, inclusive",
  "settings.refReqFactsUnairedEpisodeCountValue":
    "episode_count menos aired_episode_count, nunca abaixo de zero",
  "settings.refReqFactsNextEpisodeAirDateValue":
    "YYYY-MM-DD do primeiro episódio após o dia da avaliação; absent com o motivo no_scheduled_episode quando nenhum está agendado",
  "settings.refReqFactsTheatricalReleaseDateValue":
    "YYYY-MM-DD; absent com o motivo no_theatrical_release_date quando não há nenhuma, com o motivo not_a_movie para uma série; unknown com o motivo not_yet_collected ou metadata_unavailable quando as datas não foram coletadas",
  "settings.refReqFactsDigitalReleaseDateValue":
    "YYYY-MM-DD; absent com o motivo no_digital_release_date quando não há nenhuma; caso contrário, como theatrical_release_date",
  "settings.refReqFactsPhysicalReleaseDateValue":
    "YYYY-MM-DD; absent com o motivo no_physical_release_date quando não há nenhuma; caso contrário, como theatrical_release_date",
  "settings.refReqFactsHomeReleaseAvailableValue":
    "True quando uma data digital ou física é igual ou anterior ao dia da avaliação",
  "settings.refReqFactsDaysUntilReleaseValue":
    "Dias inteiros até a data conhecida mais próxima; absent com o motivo already_released depois que foi lançado, ou no_release_date quando nenhuma data é conhecida",
  "settings.refReqFactsOtherRequesterCountValue":
    "Número de outros solicitantes distintos; unknown com o motivo catalog_unavailable quando o Scryer não conseguiu ler suas solicitações",
  "settings.refReqFactsPendingByOtherRequesterValue":
    "True quando a solicitação de outro membro ainda aguarda decisão; unknown como em other_requester_count",
  "settings.refReqFactsOnRequesterWatchlistValue":
    "True quando uma lista para assistir sincronizada que o solicitante vinculou contém o título; absent com o motivo no_watchlist_linked quando não vinculou nenhuma; unknown com o motivo watchlist_not_synced, watchlist_stale ou list_store_unreadable quando as listas não são confiáveis",
  "settings.refReqFactsRequesterWatchlistDaysValue":
    "Dias inteiros desde que apareceu ali pela primeira vez; absent com o motivo not_on_a_watchlist quando não está em nenhuma; caso contrário, como on_requester_watchlist",
  "settings.refReqFactsListExcludedValue":
    "True quando uma exclusão para todas as listas, ou para a lista por trás desta solicitação, cita o título; unknown com o motivo list_exclusions_unavailable quando não puderam ser lidas",
  "settings.refReqFactsRequesterTitlesInLibraryCountValue":
    "Número de títulos na biblioteca de destino criados a partir das solicitações deste solicitante; unknown com o motivo requester_titles_unavailable quando não puderam ser contados",
  "settings.refReqFactsStorageRootIdValue":
    "Identificador da raiz padrão da biblioteca, ou da sua primeira raiz; unknown com o motivo storage_root_unavailable quando a biblioteca não tem nenhuma",
  "settings.refReqFactsStorageAvailableBytesValue":
    "Bytes livres na última amostragem da raiz pelo Scryer, no máximo dez minutos antes; observed_at indica quando. Unknown, nunca zero, com o motivo storage_not_sampled, storage_sample_stale ou storage_capacity_unavailable",
  "settings.refReqFactsStorageTotalBytesValue":
    "Total de bytes da mesma amostra; unknown como em storage_available_bytes",
  "settings.refReqFactsStorageAvailablePercentValue":
    "Bytes disponíveis vezes 100 divididos pelo total de bytes, da mesma amostra; unknown como em storage_available_bytes",
  // Title tags: the administrator-defined registry in Settings, the per-title
  // picker, the bulk pickers, and the catalog filter.
  "settings.titleTags": "Tags",
  "settings.titleTagsExisting": "Tags definidas",
  "settings.titleTagsHelp":
    "Somente as tags definidas aqui podem ser aplicadas a um título. Renomear uma reescreve todos os títulos e perfis de atraso que a carregam; excluir uma a remove de todos os títulos.",
  "settings.titleTagsNone": "Nenhuma tag foi definida ainda.",
  "settings.titleTagsLoadError": "Não foi possível carregar as tags.",
  "settings.titleTagLabelLabel": "Rótulo",
  "settings.titleTagLabelPlaceholder": "keep",
  "settings.titleTagLabelHelp":
    "Armazenado em minúsculas e sem espaços extras. Até 64 caracteres.",
  "settings.titleTagDescriptionLabel": "Descrição",
  "settings.titleTagDescriptionPlaceholder":
    "Para que serve esta tag (opcional)",
  "settings.titleTagTitleCount": "Títulos",
  "settings.titleTagCreate": "Definir tag",
  "settings.titleTagCreateNew": "Definir uma nova tag",
  "settings.titleTagEdit": "Editar tag",
  "settings.titleTagSaved": "Tag salva.",
  "settings.titleTagSaveError": "Não foi possível salvar a tag.",
  "settings.titleTagDeleteError": "Não foi possível excluir a tag.",
  "settings.titleTagDeleted": "{{label}} removida de {{count}} títulos.",
  "settings.titleTagDeleteConfirmTitle": "Excluir tag",
  "settings.titleTagDeleteConfirm":
    "{{label}} está em {{count}} títulos. Excluí-la a remove de todos eles e de qualquer perfil de atraso que a use como filtro. Regras que a citam deixam de corresponder.",
  "settings.titleTagLabelRequired": "Informe um rótulo para a tag.",
  "settings.titleTagLabelReserved":
    "Um rótulo não pode começar com scryer:, prefixo reservado para as configurações que o próprio Scryer grava.",
  "settings.titleTagLabelTooLong":
    "Um rótulo pode ter no máximo 64 caracteres.",
  "settings.titleTagLabelInvalid":
    "Um rótulo não pode conter caracteres de controle.",
  "settings.titleTagRenameSummary":
    "Renomeada para {{label}}. Reescritos {{titles}} títulos, {{seriesMovies}} filmes da série e {{delayProfiles}} perfis de atraso.",
  "settings.titleTagRenameWarning":
    "As fontes das regras nunca são reescritas, então {{count}} referências de regras ainda citam o rótulo antigo {{label}} e deixarão de corresponder: {{references}}.",
  "settings.titleTagReferenceLifecycleRuleSets":
    "{{count}} conjuntos de regras de ciclo de vida",
  "settings.titleTagReferenceReleaseRuleSets":
    "{{count}} conjuntos de regras de lançamento",
  "settings.titleTagReferenceManagedTagFilters":
    "{{count}} filtros de tags gerenciados",
  "settings.titleTagReferenceRequestRuleSets":
    "{{count}} conjuntos de regras de solicitação",
  "title.tagsLabel": "Tags",
  "title.tagsNone": "Sem tags",
  "title.tagsAdd": "Adicionar uma tag…",
  "title.tagsRemove": "Remover {{label}}",
  "title.tagsEmptyRegistry":
    "Nenhuma tag foi definida ainda. Um administrador as define em Configurações > Tags.",
  "title.bulkAddTags": "Adicionar tags",
  "title.bulkAddedQualityProfiles":
    "Perfis de qualidade adicionados",
  "title.bulkQualityProfileSkipped":
    "{{count}} títulos inalterados: {{reason}}",
  "title.bulkQualityProfileSkippedOther":
    "A alteração não se aplica a eles.",
  "title.bulkRemoveTags": "Remover tags",
  "title.catalogFilters.themes": "Temas",
  "title.catalogFilters.selectThemes": "Selecionar temas...",
  "title.catalogFilters.userTags": "Tags",
  "title.catalogFilters.selectUserTags": "Selecionar tags...",
  "title.catalogFilters.incompleteFiles": "Ausentes ou parciais",
  "title.catalogFilters.onDiskFiles": "Completos ou precisam de atenção",
  "title.catalogFilters.presenceMissing": "Ausente",
  "title.catalogFilters.presenceMissingHint": "Nada em disco.",
  "title.catalogFilters.presencePartial": "Parcial",
  "title.catalogFilters.presencePartialHint":
    "Alguns arquivos em disco e alguns episódios monitorados já exibidos sem arquivo. Filmes têm um único arquivo, então nunca são parciais.",
  "title.catalogFilters.presenceComplete": "Completo",
  "title.catalogFilters.presenceCompleteHint":
    "Tudo o que é monitorado está em disco: cada episódio monitorado já exibido tem um arquivo, ou o arquivo do próprio filme está presente.",
  "title.catalogFilters.needsAttention": "Precisa de atenção",
  "title.catalogFilters.needsAttentionHint":
    "Contém um arquivo cuja análise falhou ou que precisa de revisão, então algo precisa ser verificado antes que ele possa ser usado.",

  // Series-movie tags and the lifecycle tag actions (WP4). The long-form
  // sentences carry the English string where no translation is available yet,
  // the same way the WP3 block above does.
  "settings.titleTagSeriesMovieCount": "Filmes da série",
  "settings.lifecycleActionAddTags": "Adicionar tags",
  "settings.lifecycleActionRemoveTags": "Remover tags",
  "settings.lifecycleTemplateTaggedForRemovalTitle": "Marcado para remoção",
  "settings.lifecycleTemplateTaggedForRemovalDescription":
    'Atenção: este modelo exclui o título e seus arquivos. Ele corresponde a tudo que tiver a tag "remove", após uma semana de carência, então marcar um título com a tag manualmente basta para disparar a exclusão, e remover a tag dentro da semana cancela a exclusão. Defina "remove" em Configurações > Tags primeiro.',
  "settings.lifecycleTemplateFlagForReviewTitle": "Marcar para revisão",
  "settings.lifecycleTemplateFlagForReviewDescription":
    "Adiciona a tag needs-review a tudo que foi importado há mais de um ano, para que uma pessoa decida o que fazer com isso. Nada é excluído.",

  "mediaFile.allInfo": "Informações",
  "mediaFile.noAnalysis":
    "Nenhuma análise nativa registrada para este arquivo ainda.",
  "mediaInfo.sectionFile": "Arquivo",
  "mediaInfo.sectionVideo": "Vídeo",
  "mediaInfo.sectionAudio": "Faixas de áudio",
  "mediaInfo.sectionSubtitles": "Faixas de legenda",
  "mediaInfo.sectionCaptions": "Serviços de legendas ocultas",
  "mediaInfo.sectionRelease": "Lançamento",
  "mediaInfo.sectionChapters": "Capítulos",
  "mediaInfo.sectionAttachments": "Anexos",
  "mediaInfo.path": "Caminho",
  "mediaInfo.size": "Tamanho",
  "mediaInfo.container": "Contêiner",
  "mediaInfo.duration": "Duração",
  "mediaInfo.chapterCount": "Capítulos",
  "mediaInfo.scanStatus": "Status da verificação",
  "mediaInfo.role": "Função",
  "mediaInfo.added": "Adicionado",
  "mediaInfo.originalPath": "Caminho original",
  "mediaInfo.releaseHash": "Hash do lançamento",
  "mediaInfo.resolution": "Resolução",
  "mediaInfo.videoCodec": "Codec",
  "mediaInfo.profile": "Perfil",
  "mediaInfo.bitDepth": "Profundidade de bits",
  "mediaInfo.hdr": "HDR",
  "mediaInfo.threeD": "3D",
  "mediaInfo.frameRate": "Taxa de quadros",
  "mediaInfo.videoBitrate": "Taxa de bits do vídeo",
  "mediaInfo.pixelFormat": "Formato de pixel",
  "mediaInfo.fieldOrder": "Ordem dos campos",
  "mediaInfo.aspectRatio": "Proporção de tela",
  "mediaInfo.rotation": "Rotação",
  "mediaInfo.color": "Primárias de cor / transferência / matriz",
  "mediaInfo.contentLight": "Luz do conteúdo MaxCLL / MaxFALL",
  "mediaInfo.masteringDisplay": "Luminância do display de masterização",
  "mediaInfo.dolbyVision": "Perfil Dolby Vision",
  "mediaInfo.sceneName": "Nome na cena",
  "mediaInfo.releaseGroup": "Grupo de lançamento",
  "mediaInfo.sourceType": "Origem",
  "mediaInfo.parsedResolution": "Resolução analisada",
  "mediaInfo.parsedVideoCodec": "Codec de vídeo analisado",
  "mediaInfo.parsedAudioCodec": "Codec de áudio analisado",
  "mediaInfo.edition": "Edição",
  "mediaInfo.indexer": "Indexador",
  "mediaInfo.grabbedTitle": "Lançamento capturado",
  "mediaInfo.grabbedAt": "Capturado em",
  "mediaInfo.acquisitionScore": "Pontuação de aquisição",
  "mediaInfo.sectionReleaseListing": "Anúncio do lançamento",
  "mediaInfo.listingPublishedAt": "Publicado",
  "mediaInfo.listingAgeAtGrab": "Idade na captura",
  "mediaInfo.listingAgeDay": "{{count}} dia",
  "mediaInfo.listingAgeDays": "{{count}} dias",
  "mediaInfo.listingThumbsUp": "Votos positivos",
  "mediaInfo.listingThumbsDown": "Votos negativos",
  "mediaInfo.listingPasswordProtected": "Protegido por senha",
  "mediaInfo.listingIndexerLanguages": "Idiomas do indexador",
  "mediaInfo.listingCapturedAt": "Registrado em",
  "mediaInfo.colIndex": "#",
  "mediaInfo.colLanguage": "Idioma",
  "mediaInfo.colCodec": "Codec",
  "mediaInfo.colProfile": "Perfil",
  "mediaInfo.colChannels": "Canais",
  "mediaInfo.colBitrate": "Taxa de bits",
  "mediaInfo.colSampleRate": "Taxa de amostragem",
  "mediaInfo.colSampleDepth": "Profundidade de amostragem",
  "mediaInfo.colRoles": "Funções",
  "mediaInfo.colName": "Nome",
  "mediaInfo.inferredLanguageFootnote":
    "Inferido a partir do nome da faixa porque a faixa não tem campo de idioma.",
  "mediaInfo.colForced": "Forçada",
  "mediaInfo.colDefault": "Padrão",
  "mediaInfo.colStart": "Início",
  "mediaInfo.colEnd": "Fim",
  "mediaInfo.colTitle": "Título",
  "mediaInfo.colType": "Tipo",
  "mediaInfo.colSize": "Tamanho",
  "mediaInfo.roleDefault": "Padrão",
  "mediaInfo.roleForced": "Forçada",
  "mediaInfo.roleOriginal": "Original",
  "nav.lists": "Listas",
  "lists.commandDescription":
    "Siga listas e rankings públicos e adicione seus títulos automaticamente.",
  "lists.tab.public": "Listas públicas",
  "lists.tab.exclusions": "Exclusões",
  "lists.exclusions.commandDescription":
    "Títulos que nenhuma lista pode adicionar.",
  "lists.action.retry": "Tentar novamente",
  "lists.action.syncAll": "Sincronizar tudo",
  "lists.action.syncNow": "Sincronizar agora",
  "lists.action.unfollow": "Deixar de seguir",
  "lists.url.label": "Seguir uma lista pela URL",
  "lists.url.placeholder": "Cole a URL de uma lista ou ranking",
  "lists.url.submit": "Verificar lista",
  "lists.url.help": "Cole o endereço de uma lista de um provedor compatível.",
  "lists.url.recognized": "{{provider}} · {{list}}",
  "lists.url.unrecognized":
    "O Scryer não consegue seguir este endereço. Veja o catálogo de provedores abaixo para as listas compatíveis.",
  "lists.followed.heading": "Listas seguidas",
  "lists.followed.empty": "Nenhuma lista pública está sendo seguida ainda.",
  "lists.followed.emptyManager":
    "Ainda não há listas públicas. Cole uma URL acima ou escolha uma no catálogo abaixo.",
  "lists.table.list": "Lista",
  "lists.table.coverage": "Cobertura",
  "lists.table.mode": "Modo",
  "lists.table.lastSync": "Última sincronização",
  "lists.table.neverSynced": "Ainda não sincronizada",
  "lists.catalog.heading": "Explorar listas",
  "lists.catalog.providers": "Provedores de listas",
  "lists.catalog.empty": "Nenhum provedor de listas instalado.",
  "lists.catalog.follow": "Seguir",
  "lists.catalog.followed": "Seguidas",
  "lists.catalog.every": "Sincroniza a cada {{interval}}",
  "lists.catalog.auth.memberAccount": "Conta de membro",
  "lists.catalog.auth.serverKey": "Chave de API do servidor",
  "lists.interval.minutes": "{{count}} min",
  "lists.interval.hours": "{{count}} h",
  "lists.interval.days": "{{count}} d",
  "lists.kind.movie": "Filmes",
  "lists.kind.series": "Séries",
  "lists.kind.anime": "Anime",
  "lists.mode.add": "Adicionar",
  "lists.mode.hold": "Reter para aprovação",
  "lists.mode.request": "Solicitar",
  "lists.mode.discover": "Mostrar só em Descobrir",
  "lists.modeHelp.add":
    "Adiciona títulos novos com o monitoramento escolhido para cada tipo. Títulos monitorados são buscados; os não monitorados, não.",
  "lists.modeHelp.hold":
    "Cria uma solicitação pendente para cada título novo, para alguém aprovar.",
  "lists.modeHelp.request": "Solicita títulos novos para um membro.",
  "lists.modeHelp.discover": "Registra os títulos da lista sem adicionar nada.",
  "lists.mode.discoverUnavailable":
    "Disponível quando as listas aparecerem em Descobrir.",
  "lists.onLeave.keep": "Manter o título",
  "lists.onLeave.log": "Registrar",
  "lists.onLeave.unmonitor": "Deixar de monitorar o título",
  "lists.onLeave.tag": "Marcar o título com tag",
  "lists.syncState.ok": "Sincronizada",
  "lists.syncState.new": "Ainda não sincronizada",
  "lists.syncState.waiting": "Aguardando sincronização",
  "lists.syncState.fail": "Falha na sincronização",
  "lists.syncState.off": "Pausada",
  "lists.membershipState.inLibrary": "Na biblioteca",
  "lists.membershipState.added": "Adicionado",
  "lists.membershipState.requested": "Solicitado",
  "lists.membershipState.held": "Aguardando aprovação",
  "lists.membershipState.rejected": "Recusado",
  "lists.membershipState.filtered": "Filtrado",
  "lists.membershipState.excluded": "Excluído",
  "lists.membershipState.unresolved": "Sem correspondência",
  "lists.membershipState.blockedPermission": "Não permitido",
  "lists.membershipState.discover": "Só Descobrir",
  "lists.membershipState.pending": "Aguardando",
  "lists.reason.mediaTypeNotIncluded":
    "Esta lista não está configurada para manter este tipo de título.",
  "lists.reason.noRoute":
    "Nenhuma biblioteca foi escolhida para este tipo de título.",
  "lists.reason.duplicateTarget": "Outra entrada desta lista é o mesmo título.",
  "lists.reason.specials": "Especiais não são mantidos desta lista.",
  "lists.reason.filler": "Deixado de fora pela configuração de fillers.",
  "lists.reason.recap": "Deixado de fora pela configuração de recaps.",
  "lists.reason.rating": "A avaliação está abaixo do mínimo.",
  "lists.reason.missingRating": "Não tem avaliação para comparar com o mínimo.",
  "lists.reason.genre": "Tem um gênero ou tema que esta lista deixa de fora.",
  "lists.reason.missingGenre":
    "Os gêneros ainda não são conhecidos, então o filtro de gênero não pode aprová-lo.",
  "lists.reason.adult": "É um título adulto, que esta lista deixa de fora.",
  "lists.reason.missingAdult":
    "Ainda não se sabe se é um título adulto, então o filtro de conteúdo adulto não pode aprová-lo.",
  "lists.reason.releaseYear": "O ano de lançamento está fora do intervalo.",
  "lists.reason.missingReleaseYear": "O ano de lançamento não é conhecido.",
  "lists.reason.format": "O formato não é um dos que esta lista mantém.",
  "lists.reason.language":
    "O idioma original não é um dos que esta lista mantém.",
  "lists.reason.missingLanguage": "O idioma original não é conhecido.",
  "lists.reason.streamingService": "Está em um dos seus serviços de streaming.",
  "lists.reason.unreleased": "Ainda não foi lançado.",
  "lists.reason.missingReleaseDate": "A data de lançamento não é conhecida.",
  "lists.reason.directorCredit": "Não é um crédito de direção.",
  "lists.reason.sequelWithoutBase":
    "É uma sequência de um título que não está na biblioteca.",
  "lists.reason.ambiguousSeriesMovie":
    "Pode ser mais de um filme de uma série, então não foi correspondido.",
  "lists.reason.notPermitted":
    "O dono da lista não tem permissão para adicioná-lo ou solicitá-lo.",
  "lists.reason.refused": "A adição foi recusada.",
  "lists.reason.notFound":
    "Não foi possível encontrá-lo quando foi adicionado.",
  "lists.reason.actionFailed":
    "A adição falhou. A próxima sincronização tentará novamente.",
  "lists.reason.requestRejected": "A solicitação foi recusada.",
  "lists.runOutcome.succeeded": "Concluída",
  "lists.runOutcome.failed": "Falhou",
  "lists.runOutcome.skipped": "Ignorada",
  "lists.counts.inLibrary": "Na biblioteca",
  "lists.counts.added": "Adicionados",
  "lists.counts.requested": "Solicitados",
  "lists.counts.held": "Retidos",
  "lists.counts.filtered": "Filtrados",
  "lists.counts.excluded": "Excluídos",
  "lists.counts.unresolved": "Sem correspondência",
  "lists.counts.empty": "Nada sincronizado ainda",
  "lists.follow.title": "Seguir lista",
  "lists.follow.editTitle": "Editar lista",
  "lists.follow.submit": "Seguir lista",
  "lists.follow.sourceHeading": "Detalhes da lista",
  "lists.follow.order": "Ordem da lista",
  "lists.follow.orderHint": "Os títulos são lidos da lista nesta ordem.",
  "lists.follow.orderUnset": "Ordem padrão",
  "lists.follow.order.rank": "Classificação própria da lista",
  "lists.follow.order.added": "Data de adição",
  "lists.follow.order.released": "Data de lançamento",
  "lists.follow.name": "Nome",
  "lists.follow.kinds": "Incluir",
  "lists.follow.modeHeading": "Quando um título novo aparece",
  "lists.follow.routesHeading": "Para onde os títulos vão",
  "lists.follow.filtersHeading": "Filtros",
  "lists.follow.syncHeading": "Sincronização",
  "lists.follow.maxPerSync": "Máximo de títulos por sincronização",
  "lists.follow.maxPerSyncPlaceholder": "Sem limite",
  "lists.follow.onLeave": "Quando um título sai da lista",
  "lists.follow.problem.name": "Dê um nome à lista.",
  "lists.follow.problem.kinds": "Inclua pelo menos um tipo de título.",
  "lists.follow.problem.mode": "Escolha o que acontece com títulos novos.",
  "lists.follow.problem.route":
    "Escolha uma biblioteca para cada tipo incluído.",
  "lists.follow.problem.maxPerSync": "O limite deve ser pelo menos 1.",
  "lists.follow.problem.params": "Preencha os detalhes obrigatórios da lista.",
  "lists.route.heading": "{{kind}}",
  "lists.route.noLibrary":
    "Você não gerencia nenhuma biblioteca para este tipo de título.",
  "lists.filter.rating": "Nota mínima",
  "lists.filter.ratings": "Avaliações",
  "lists.filter.all": "Todas",
  "lists.filter.any": "Pelo menos uma",
  "lists.filter.match": "Atender às avaliações mínimas",
  "lists.filter.canonical": "Gêneros/temas excluídos",
  "lists.filter.searchCanonical": "Buscar gêneros e temas…",
  "lists.filter.vocabularyError":
    "Os gêneros e temas canônicos estão indisponíveis.",
  "lists.filter.retry": "Tentar novamente",
  "lists.filter.unavailable": "Indisponível: {{label}}",
  "lists.filter.unresolved": "Precisa de correção: {{label}}",
  "lists.filter.excludeAdult": "Excluir títulos adultos",
  "lists.filter.excludeAdultHelp":
    "Deixa de fora títulos marcados como adultos. Um título cujos detalhes ainda não são conhecidos fica de fora até que sejam.",
  "title.tagsCreateSelect": "Criar “{{label}}” e selecionar",
  "title.tagsSearch": "Buscar ou criar uma tag…",
  "lists.filter.ratingScale": "Fonte da nota",
  "lists.filter.ratingPlaceholder": "Qualquer",
  "lists.filter.scale.tmdb": "TMDB",
  "lists.filter.scale.imdb": "IMDb",
  "lists.filter.releaseYear": "Ano de lançamento",
  "lists.filter.yearFrom": "De",
  "lists.filter.yearTo": "Até",
  "lists.filter.excludeGenres": "Ignorar gêneros",
  "lists.filter.excludeGenresPlaceholder": "terror, documentário",
  "lists.filter.languages": "Idiomas originais",
  "lists.filter.languagesPlaceholder": "en, ja",
  "lists.filter.releasedOnly": "Só títulos lançados",
  "lists.filter.releasedOnlyHelp":
    "Ignora títulos que ainda não foram lançados. Eles são verificados de novo a cada sincronização.",
  "lists.preview.heading": "Prévia",
  "lists.preview.nextSyncHeading": "A próxima sincronização adicionaria",
  "lists.preview.run": "Prévia",
  "lists.preview.failed": "Não foi possível gerar a prévia desta lista.",
  "lists.preview.total": "Na lista",
  "lists.preview.inLibrary": "Na biblioteca",
  "lists.preview.wouldAdd": "Seriam adicionados",
  "lists.preview.filtered": "Filtrados",
  "lists.preview.excluded": "Excluídos",
  "lists.preview.unresolved": "Sem correspondência",
  "lists.preview.unresolvedHelp":
    "{{count}} títulos ainda não têm correspondência. Eles são tentados de novo a cada sincronização.",
  "lists.preview.wouldAddHeading":
    "Títulos que a próxima sincronização adicionaria",
  "lists.preview.nothingToAdd": "Nada novo para adicionar agora.",
  "lists.detail.coverage": "Cobertura",
  "lists.detail.settings": "Configurações",
  "lists.detail.interval": "Agendamento",
  "lists.detail.nextSync": "Próxima sincronização",
  "lists.detail.noCap": "Sem limite",
  "lists.detail.openAtProvider": "Abrir no provedor",
  "lists.detail.pausedUntil":
    "O provedor pediu ao Scryer para desacelerar. A sincronização volta depois de {{time}}.",
  "lists.detail.titles": "Títulos ({{count}})",
  "lists.detail.title": "Título",
  "lists.detail.state": "Estado",
  "lists.detail.noTitles": "Nenhum título registrado ainda.",
  "lists.detail.sourceRank": "Posição na origem",
  "lists.detail.pageRange": "Itens {{from}}–{{to}} de {{total}}",
  "lists.detail.previousPage": "Anterior",
  "lists.detail.nextPage": "Próxima",
  "lists.detail.history": "Histórico de sincronização",
  "lists.detail.noRuns": "Nenhuma sincronização ainda.",
  "lists.detail.olderRuns": "Mostrar sincronizações mais antigas",
  "lists.detail.runCounts":
    "{{total}} na lista · {{added}} adicionados · {{held}} retidos",
  "lists.unfollow.title": "Deixar de seguir {{name}}?",
  "lists.unfollow.description":
    "O Scryer para de sincronizar esta lista. Os títulos continuam na sua biblioteca e as solicitações pendentes continuam em Solicitações.",
  "lists.status.followed": "Seguindo {{name}}.",
  "lists.status.updated": "{{name}} salva.",
  "lists.status.unfollowed": "Você deixou de seguir {{name}}.",
  "lists.status.syncQueued": "Sincronizando {{name}}.",
  "lists.status.syncAllQueued": "Sincronizando todas as listas.",
  "lists.refusal.alreadyFollowed": "Esta lista já está sendo seguida.",
  "lists.refusal.sourceRequired":
    "Escolha um provedor e uma lista, ou cole um link.",
  "lists.refusal.linkNotRecognized":
    "Esse link não é uma lista que o Scryer possa seguir.",
  "lists.refusal.providerNotInstalled":
    "Esse provedor de listas não está instalado.",
  "lists.refusal.providerUnavailable":
    "Esse provedor de listas está indisponível no momento.",
  "lists.refusal.sourceNotOffered": "Esse provedor não oferece esta lista.",
  "lists.refusal.chartUnavailable": "Esse ranking não está mais disponível.",
  "lists.refusal.memberAccountOnly":
    "Essa lista precisa da própria conta de um membro e não pode ser seguida para todos.",
  "lists.refusal.modeNotAllowed":
    "Essa ação não está disponível para este tipo de lista.",
  "lists.refusal.kindsRequired": "Escolha pelo menos um tipo de título.",
  "lists.refusal.routeLibraryRequired":
    "Escolha uma biblioteca para cada tipo de título.",
  "lists.refusal.routeLibraryNotFound":
    "Uma biblioteca escolhida não existe mais.",
  "lists.exclusions.addHeading": "Excluir um título",
  "lists.exclusions.titleLabel": "Título",
  "lists.exclusions.titlePlaceholder": "Buscar um título",
  "lists.exclusions.yearLabel": "Ano",
  "lists.exclusions.kindLabel": "Tipo",
  "lists.exclusions.idsLabel": "IDs externos",
  "lists.exclusions.idsHelp": "Separe com vírgulas, no formato fonte:id.",
  "lists.exclusions.scopeLabel": "Vale para",
  "lists.exclusions.scopeAll": "Todas as listas",
  "lists.exclusions.scopeList": "Só {{name}}",
  "lists.exclusions.add": "Excluir",
  "lists.exclusions.added": "{{name}} está excluído das listas.",
  "lists.exclusions.removed": "As listas podem adicionar {{name}} de novo.",
  "lists.exclusions.empty": "Nenhum título excluído.",
  "lists.exclusions.created": "Adicionado",
  "lists.exclusions.remove": "Remover a exclusão de {{name}}",
  "lists.exclusions.removeTitle": "Remover a exclusão de {{name}}?",
  "lists.exclusions.removeDescription":
    "As listas poderão adicionar este título de novo na próxima sincronização.",
  "lists.exclusions.deleteCheckbox": "Excluir também das listas",
  "lists.exclusions.deleteNoIds":
    "{{name}} foi removido, mas não tem IDs externos para excluí-lo das listas.",
  "lists.exclusions.deleteFailed":
    "{{name}} foi removido, mas não foi possível excluí-lo das listas. Adicione a exclusão na página Listas.",
  "lists.exclusions.bulkDeleteNoIds":
    "{{count}} dos títulos removidos não têm IDs externos para excluir das listas.",
  "lists.exclusions.bulkDeleteFailed":
    "Falha ao excluir {{count}} dos títulos removidos das listas. Adicione essas exclusões na página Listas.",
  "lists.policy.heading": "Política de listas dos membros",
  "lists.policy.help":
    "Controla como as listas pessoais dos membros viram solicitações.",
  "lists.policy.empty": "Nenhum membro para mostrar.",
  "lists.policy.member": "Membro",
  "lists.policy.requests30d": "Solicitações de listas (30 dias)",
  "lists.policy.policy": "Política",
  "lists.policy.policyFor": "Política de listas de {{name}}",
  "lists.policy.value.auto": "Aprovar automaticamente",
  "lists.policy.value.approval": "Precisa de aprovação",
  "lists.policy.value.none": "Listas não permitidas",
  "settings.refLifecycleFactsListsAddedByList":
    "Se uma lista, e não uma pessoa, adicionou o item à biblioteca",
  "settings.refLifecycleFactsListsOnEnabledList":
    "Se alguma lista ativada, pública ou pessoal, ainda inclui o item",
  "settings.refLifecycleFactsListsNames":
    "Nomes das listas públicas ativadas que ainda incluem o item",
  "settings.refLifecycleFactsListsLeftAll":
    "Se todas as listas que já incluíram o item o removeram",
  "settings.refLifecycleFactsListsLeftAt":
    "Quando a última lista removeu o item",
  "settings.refLifecycleFactsListsLastListName":
    "A lista pública da qual o item saiu mais recentemente",
  "settings.refLifecycleFactsListsEnabledIds":
    "Identificadores das listas ativadas, públicas ou pessoais, que ainda incluem o sujeito",
  "settings.refLifecycleFactsListsPublicCount":
    "Quantas listas públicas ainda incluem o sujeito",
  "settings.refLifecycleFactsListsPersonalCount":
    "Quantas listas pessoais ainda incluem o sujeito",
  "settings.refLifecycleFactsListsFirstSeenAt":
    "Quando uma lista que ainda contém o sujeito o incluiu pela primeira vez",
  "settings.refLifecycleFactsListsLastSeenAt":
    "Quando uma lista que ainda contém o sujeito o incluiu pela última vez",
  "settings.refLifecycleFactsListsDaysOnList":
    "Dias inteiros desde que uma lista que ainda contém o sujeito o incluiu pela primeira vez",
  "settings.refLifecycleFactsListsBestRank":
    "A melhor (menor) posição que qualquer lista que ainda contém o sujeito lhe atribui",
  "settings.refLifecycleFactsListsOnLeave":
    "O que as listas ativadas que contêm o sujeito fazem quando o removem",
  "settings.refLifecycleFactsListsLeftHandled":
    "Se cada saída de lista já teve sua ação de saída aplicada",
  "settings.refLifecycleFactsListsMembershipStates":
    "Estados do sujeito nas listas que ainda o contêm",
  "settings.refLifecycleFactsRequestOrigin":
    "De onde veio a solicitação que criou o título",
  "settings.refLifecycleFactsRequestListName":
    "A lista pública que solicitou o título",
  "settings.refLifecycleObsStatus":
    "known, absent ou unknown. absent significa que a fonte respondeu e não há valor; unknown significa que o Scryer não conseguiu descobrir. Teste isto antes de ler value — um fato desconhecido nunca é convertido em false, 0 ou uma string vazia.",
  "settings.refLifecycleSectionObservations":
    "— Os mesmos fatos como envelopes completos, para regras que precisam distinguir absent de unknown ou ler o motivo. Ler um fato aqui exclui esse fato da retenção automática: você assume a responsabilidade pela resposta de três valores.",
  "settings.refLifecycleSectionObsFiles":
    "— Uma entrada por arquivo em input.observations.files.value",
  "settings.refLifecycleObsObservedAt":
    "Quando o valor foi observado, se a fonte registrou um horário",
  "settings.refLifecycleObsReason":
    "Código de máquina estável que explica por que o fato é desconhecido ou por que um fato ausente não tem valor",
  "settings.refLifecycleFactsMonitoredValue":
    "True quando o sujeito é monitorado",
  "settings.refLifecycleFactsTagsValue":
    "Nomes de tags definidas pelo usuário, em minúsculas, do registro de tags do administrador; nunca entradas de configuração reservadas scryer:",
  "settings.refLifecycleFactsQualityProfileIdValue":
    "Identificador do perfil de qualidade atribuído",
  "settings.refLifecycleFactsAddedAtValue":
    "Carimbo de data/hora RFC3339 em que o sujeito foi adicionado",
  "settings.refLifecycleFactsAddedByUserIdValue":
    "Identificador do usuário que adicionou o sujeito; o motivo é title_added_by_system quando ninguém o fez",
  "settings.refLifecycleFactsAddedByUsernameValue":
    "Nome de usuário desse usuário; unknown com o motivo user_not_found quando a conta não existe mais",
  "settings.refLifecycleFactsRequestedValue":
    "True quando pelo menos uma solicitação de mídia criou o sujeito; um false confirmado caso contrário",
  "settings.refLifecycleFactsRequestedByUserIdsValue":
    "Identificadores dos solicitantes, sem duplicatas; uma lista vazia quando o sujeito não foi solicitado",
  "settings.refLifecycleFactsRequestedByUsernamesValue":
    "Nomes de usuário dos solicitantes; unknown com o motivo user_not_found quando qualquer uma dessas contas não existe mais",
  "settings.refLifecycleFactsRequestedAtValue":
    "Horário RFC 3339 da solicitação mais antiga que criou o título; absent com o motivo title_not_requested quando nenhuma solicitação o criou",
  "settings.refLifecycleFactsFirstImportedAtValue":
    "Carimbo de data/hora RFC3339 da primeira importação",
  "settings.refLifecycleFactsLastUpgradedAtValue":
    "Sempre unknown com o motivo not_yet_collected: o Scryer ainda não registra upgrades, então uma regra que o lê é retida",
  "settings.refLifecycleFactsHasFileValue":
    "True quando há pelo menos um arquivo em disco",
  "settings.refLifecycleFactsFileCountValue": "Número de arquivos em disco",
  "settings.refLifecycleFactsTotalFileSizeBytesValue":
    "Tamanho total desses arquivos em bytes",
  "settings.refLifecycleFactsFilesValue":
    "Uma entrada por arquivo; veja input.observations.files.value[] abaixo",
  "settings.refLifecycleFactsEpisodeCountValue":
    "Número de episódios no escopo",
  "settings.refLifecycleFactsEpisodeFileCountValue":
    "Número desses episódios que têm um arquivo",
  "settings.refLifecycleFactsMonitoredEpisodeCountValue":
    "Número desses episódios que são monitorados",
  "settings.refLifecycleFactsPolicySkippedEpisodeCountValue":
    "Número desses episódios deixados sem monitoramento pela política de fillers ou recaps; sempre 0 para um título que não é anime",
  "settings.refLifecycleFactsEpisodePositionByAirDateValue":
    "A posição 1 é o episódio não especial, já exibido, elegível e baixado mais recente. Datas de exibição iguais usam os números de temporada e episódio e, depois, IDs estáveis.",
  "settings.refLifecycleFactsSeasonPositionByAirDateValue":
    "A posição 1 é a temporada com o episódio não especial, já exibido, elegível e baixado mais recente. Arquivos protegidos ainda ocupam uma posição.",
  "settings.refLifecycleFactsActiveDownloadsValue":
    "Sempre unknown com o motivo not_yet_collected: o estado dos downloads ainda não é lido, então uma regra que o lê é retida",
  "settings.refLifecycleFactsWatchedByUserIdsValue":
    "Identificadores de todos que o reproduziram, ordenados e sem duplicatas; uma lista vazia significa que ninguém reproduziu. Para uma temporada ou série, uma pessoa só conta depois de assistir a todos os episódios já exibidos, incluindo arquivos ausentes. Episódios futuros são excluídos; histórico de episódios ausente ou datas de exibição não resolvidas são desconhecidos. Os fatos de reprodução são desconhecidos quando nenhum servidor de mídia está conectado (no_media_server_connection), quando uma conexão nunca sincronizou sem erros (signal_sync_never_succeeded), quando a última sincronização sem erros tem mais de 48 horas (signals_stale), quando ninguém tem uma conta de servidor de mídia vinculada e verificada (no_linked_participants), quando existem contas vinculadas mas nenhuma sincronização as leu ainda (participants_not_yet_swept) e quando uma reprodução não pode ser atribuída a um usuário do Scryer (signal_identity_missing).",
  "settings.refLifecycleFactsWatchedByUsernamesValue":
    "Nomes de usuário de watched_by_user_ids, na mesma ordem; unknown sempre que esses ids forem, e unknown com o motivo user_not_found quando qualquer uma dessas contas não existe mais",
  "settings.refLifecycleFactsWatchedByUsersValue":
    "Uma entrada por usuário em watched_by_user_ids, na mesma ordem, consolidada sobre todos os servidores de mídia observados; unknown sempre que watched_by_usernames for",
  "settings.refLifecycleFactsLastWatchedAtValue":
    "Carimbo de data/hora RFC3339 da reprodução mais recente; absent com o motivo never_watched quando ninguém o reproduziu, e unknown com o motivo play_time_missing quando uma reprodução não tem horário registrado",
  "settings.refLifecycleFactsWatchedByAnyRequesterValue":
    "True quando pelo menos um solicitante o reproduziu; false conhecido para uma temporada ou série sem episódios exibidos; absent com o motivo title_not_requested quando ninguém solicitou o sujeito, e unknown com o motivo requester_not_linked quando um solicitante não tem conta de servidor de mídia vinculada, ou requester_not_yet_swept quando a conta vinculada de um solicitante ainda não foi lida por uma sincronização",
  "settings.refLifecycleFactsWatchedByAllRequestersValue":
    "True quando todos os solicitantes o reproduziram; false conhecido para uma temporada ou série sem episódios exibidos; absent com o motivo title_not_requested quando ninguém solicitou o sujeito, e unknown com o motivo requester_not_linked quando um solicitante não tem conta de servidor de mídia vinculada, ou requester_not_yet_swept quando a conta vinculada de um solicitante ainda não foi lida por uma sincronização",
  "settings.refLifecycleFactsRequestLeaseStateValue":
    "none quando nenhuma concessão de solicitação foi gravada para o sujeito, dormant quando uma concessão está aguardando a primeira importação, active enquanto uma concessão está em vigor e expired quando todas as concessões terminaram. Uma concessão liberada ou convertida é retirada em vez de consumida, então não torna o estado expired. A expiração é medida em relação ao horário da avaliação, então uma concessão aparece como expirada no momento em que sua janela se fecha.",
  "settings.refLifecycleFactsRequestLeaseExpiresAtValue":
    "Carimbo de data/hora RFC3339 da expiração mais tardia entre as concessões ativas; absent com o motivo no_live_lease quando nada está retendo o sujeito",
  "settings.refLifecycleFactsActiveRetentionClaimsValue":
    "Quantidade de concessões que ainda retêm o sujeito, incluindo as dormentes",
  "settings.refLifecycleFactsListsAddedByListValue":
    "Verdadeiro quando uma sincronização de lista criou o título; desconhecido com motivo list_store_unreadable se o armazenamento de listas não pôde ser lido",
  "settings.refLifecycleFactsListsOnEnabledListValue":
    "Verdadeiro enquanto pelo menos uma lista ativada incluir o item",
  "settings.refLifecycleFactsListsNamesValue":
    "Apenas nomes de listas públicas, ordenados; a lista pessoal de um membro nunca é nomeada",
  "settings.refLifecycleFactsListsLeftAllValue":
    "Verdadeiro quando todas as listas que incluíam o item o removeram; falso enquanto alguma ainda o incluir ou se ele nunca esteve em uma lista",
  "settings.refLifecycleFactsListsLeftAtValue":
    "Carimbo de data e hora RFC3339; ausente com motivo not_left_every_list enquanto alguma lista ainda incluir o item",
  "settings.refLifecycleFactsListsLastListNameValue":
    "Nome dessa lista pública; ausente com motivo no_public_list_left se o item nunca saiu de uma lista pública",
  "settings.refLifecycleFactsListsEnabledIdsValue":
    "Identificadores de listas, ordenados; nunca um nome de lista",
  "settings.refLifecycleFactsListsPublicCountValue":
    "Quantidade de listas públicas, ativadas ou pausadas",
  "settings.refLifecycleFactsListsPersonalCountValue":
    "Quantidade de listas pessoais, ativadas ou pausadas",
  "settings.refLifecycleFactsListsFirstSeenAtValue":
    "Carimbo de data/hora RFC3339; absent com o motivo not_on_a_list quando nenhuma lista contém o sujeito",
  "settings.refLifecycleFactsListsLastSeenAtValue":
    "Carimbo de data/hora RFC3339; absent com o motivo not_on_a_list quando nenhuma lista contém o sujeito",
  "settings.refLifecycleFactsListsDaysOnListValue":
    "Dias inteiros até o horário da avaliação; absent com o motivo not_on_a_list quando nenhuma lista contém o sujeito",
  "settings.refLifecycleFactsListsBestRankValue":
    "Número da posição; absent com o motivo no_list_rank quando nenhuma lista que contém o sujeito o classifica",
  "settings.refLifecycleFactsListsOnLeaveValue":
    "Valores ordenados dentre keep, log, unmonitor e tag",
  "settings.refLifecycleFactsListsLeftHandledValue":
    "True quando todas as saídas foram tratadas; absent com o motivo no_list_left quando nenhuma lista removeu o sujeito",
  "settings.refLifecycleFactsListsMembershipStatesValue":
    "Estados ordenados, como in_library, added, requested ou held",
  "settings.refLifecycleFactsRequestOriginValue":
    "Um de manual, public_list ou personal_list; absent com o motivo title_not_requested quando nenhuma solicitação criou o título",
  "settings.refLifecycleFactsRequestListNameValue":
    "Nome dessa lista pública; absent com o motivo no_public_request_list para solicitações manuais e de listas pessoais, porque uma lista pessoal nunca é nomeada",
  "settings.refLifecycleSectionFiles":
    "— Uma entrada por arquivo em input.facts.files",
  "settings.refLifecycleFileSizeBytes": "Tamanho do arquivo em bytes",
  "settings.refLifecycleFileQuality":
    "Qualidade detectada do arquivo (por exemplo, 2160P, 1080P)",
  "settings.refLifecycleFileVideoCodec":
    "Codec de vídeo do arquivo (por exemplo, H.265, H.264)",
  "settings.refLifecycleFileIs3d":
    "True quando os metadados de mídia declaram vídeo 3D. False significa não detectado, incluindo arquivos ainda não analisados.",
  "settings.refLifecycleFileVideoWidth": "Largura do vídeo em pixels",
  "settings.refLifecycleFileVideoHeight": "Altura do vídeo em pixels",
  "settings.refLifecycleFactsRuntimeMinutes":
    "Duração em minutos, conforme informada pelo provedor de metadados",
  "settings.refLifecycleFactsOriginalLanguage": "Idioma original do título",
  "settings.refLifecycleFactsSeriesStatus":
    "Status de uma série conforme informado pelo provedor de metadados, como continuing ou ended",
  "settings.refLifecycleFactsFirstAired":
    "Data em que a série estreou (YYYY-MM-DD)",
  "settings.refLifecycleFactsNetwork": "Emissora que exibe a série",
  "settings.refLifecycleFactsStudio": "Estúdio que produziu o título",
  "settings.refLifecycleFactsCountry": "País de origem",
  "settings.refLifecycleFactsPopularity":
    "Pontuação de popularidade do provedor de metadados",
  "settings.refLifecycleFactsReleaseDate":
    "Data de lançamento de um filme (YYYY-MM-DD)",
  "settings.refLifecycleFactsDaysSinceAdded":
    "Dias inteiros desde que o sujeito foi adicionado",
  "settings.refLifecycleFactsMaxVideoHeight":
    "Maior fluxo de vídeo entre os arquivos do sujeito, em pixels",
  "settings.refLifecycleFactsSeasonCount":
    "Número de temporadas da série, sem contar os especiais",
  "settings.refLifecycleFactsAiredEpisodeCount":
    "Número de episódios regulares da série que já foram exibidos",
  "settings.refLifecycleFactsUnairedEpisodeCount":
    "Número de episódios regulares da série que ainda não foram exibidos",
  "settings.refLifecycleFactsMissingEpisodeCount":
    "Número de episódios já exibidos e monitorados da série sem arquivo",
  "settings.refLifecycleFactsAiredEpisodeFilePercent":
    "Episódios exibidos com arquivo, como porcentagem dos episódios exibidos",
  "settings.refLifecycleFactsLatestSeasonNumber":
    "Número da temporada mais recente da série",
  "settings.refLifecycleFactsLatestAiredEpisodeDate":
    "Data de exibição do episódio exibido mais recentemente da série (YYYY-MM-DD)",
  "settings.refLifecycleFactsNextEpisodeAirDate":
    "Data de exibição do próximo episódio agendado da série (YYYY-MM-DD)",
  "settings.refLifecycleFactsGenres":
    "Nomes de gêneros dos metadados armazenados do título",
  "settings.refLifecycleFactsRating":
    "O resumo de avaliação armazenado do título",
  "settings.refLifecycleFactsRatings":
    "Todas as avaliações externas por trás do resumo de avaliação",
  "settings.refLifecycleFactsPlayCountTotal":
    "Reproduções do sujeito por todas as contas em todos os servidores de mídia ativados, somadas; não identifica ninguém",
  "settings.refLifecycleFactsWatchlistedByUserIds":
    "Usuários cujas listas para assistir contêm o título",
  "settings.refLifecycleFactsWatchlistedByUsernames":
    "Nomes de usuário dos usuários cujas listas para assistir contêm o título",
  "settings.refLifecycleFactsWatchlistedByAnyone":
    "Se a lista para assistir de algum usuário contém o título",
  "settings.refLifecycleFactsWatchlistedByAnyRequester":
    "Se a lista para assistir de um dos solicitantes do título o contém",
  "settings.refLifecycleFactsWatchlistAddedAt":
    "Quando o Scryer viu o título pela primeira vez em qualquer lista para assistir",
  "settings.refLifecycleFactsWatchlistOrigins":
    "Provedores cujas listas para assistir contêm o título agora",
  "settings.refLifecycleFactsFavoritedByUserIds":
    "Usuários que marcaram o sujeito como favorito no Jellyfin ou Emby",
  "settings.refLifecycleFactsFavoritedByUsernames":
    "Nomes de usuário dos usuários que marcaram o sujeito como favorito no Jellyfin ou Emby",
  "settings.refLifecycleFactsFavoritedByAnyone":
    "Se algum usuário marcou o sujeito como favorito no Jellyfin ou Emby",
  "settings.refLifecycleFactsFavoritedByAnyRequester":
    "Se um dos solicitantes do título marcou o sujeito como favorito no Jellyfin ou Emby",
  "settings.refLifecycleFactsSeasonProgress":
    "Uma entrada por temporada no escopo com o quanto os espectadores avançaram, sem contar os especiais",
  "settings.refLifecycleFactsRequesterFurthestSeasonNumber":
    "Temporada do episódio mais avançado que um dos solicitantes do título reproduziu ou está reproduzindo agora",
  "settings.refLifecycleFactsRequesterFurthestEpisodeNumber":
    "Número do episódio mais avançado que um dos solicitantes do título reproduziu ou está reproduzindo agora, dentro da sua temporada",
  "settings.refLifecycleFactsRequesterFurthestSeasonProgressPercent":
    "Parcela dos episódios exibidos da temporada mais avançada que o solicitante reproduziu, de 0 a 100; desconhecido quando a temporada tem um episódio cuja exibição não pode ser determinada",
  "settings.refLifecycleFactsRequesterLastWatchedSeasonNumber":
    "Temporada do episódio que um solicitante reproduziu ou está reproduzindo mais recentemente",
  "settings.refLifecycleFactsRequesterLastWatchedEpisodeNumber":
    "Número do episódio que um solicitante reproduziu ou está reproduzindo mais recentemente, dentro da sua temporada",
  "settings.refLifecycleFactsWatchProgressByUser":
    "Uma entrada por usuário vinculado que reproduziu um episódio no escopo, com o quanto avançou",
  "settings.refLifecycleFileAudioCodec":
    "Codec de áudio do fluxo de áudio principal do arquivo",
  "settings.refLifecycleFileAudioChannels": "Número de canais de áudio",
  "settings.refLifecycleFileAudioBitrateKbps": "Taxa de bits do áudio em kbps",
  "settings.refLifecycleFileVideoBitrateKbps": "Taxa de bits do vídeo em kbps",
  "settings.refLifecycleFileVideoBitDepth": "Profundidade de bits do vídeo",
  "settings.refLifecycleFileVideoHdrFormat":
    "Formato HDR do vídeo, como HDR10 ou Dolby Vision",
  "settings.refLifecycleSectionRatings":
    "— Uma entrada por avaliação externa em input.facts.ratings",
  "settings.refLifecycleSectionObsRatings":
    "— Uma entrada por avaliação externa em input.observations.ratings.value",
  "settings.refLifecycleSectionWatchedByUsers":
    "— Uma entrada por espectador em input.facts.watched_by_users",
  "settings.refLifecycleSectionObsWatchedByUsers":
    "— Uma entrada por espectador em input.observations.watched_by_users.value",
  "settings.refLifecycleWatcherUserId": "ID do usuário do Scryer.",
  "settings.refLifecycleWatcherUsername":
    "Nome de usuário do usuário do Scryer",
  "settings.refLifecycleWatcherLastPlayedAt":
    "Quando reproduziu o sujeito pela última vez; null quando uma das suas reproduções não tem horário",
  "settings.refLifecycleWatcherPlayCount":
    "Quantas vezes reproduziu o sujeito, somadas entre os servidores de mídia",
  "settings.refLifecycleSectionSeasonProgress":
    "— Uma entrada por temporada em input.facts.season_progress",
  "settings.refLifecycleSectionObsSeasonProgress":
    "— Uma entrada por temporada em input.observations.season_progress.value",
  "settings.refLifecycleSectionWatchProgressByUser":
    "— Uma entrada por espectador em input.facts.watch_progress_by_user",
  "settings.refLifecycleSectionObsWatchProgressByUser":
    "— Uma entrada por espectador em input.observations.watch_progress_by_user.value",
  "settings.refLifecycleSeasonProgressSeasonNumber": "O número da temporada",
  "settings.refLifecycleSeasonProgressAiredEpisodeCount":
    "Episódios da temporada já exibidos; null quando um dos episódios tem uma exibição que não pode ser determinada",
  "settings.refLifecycleSeasonProgressRequesterWatchedEpisodeCount":
    "O maior número de episódios exibidos da temporada que um solicitante reproduziu; null quando ninguém solicitou o título ou a contagem de exibidos é null",
  "settings.refLifecycleSeasonProgressRequesterFurthestEpisodeNumber":
    "O episódio mais alto da temporada que um solicitante reproduziu ou está reproduzindo agora, independentemente da data de exibição; null quando nenhum reproduziu",
  "settings.refLifecycleSeasonProgressAnyoneLinkedWatchedEpisodeCount":
    "Episódios exibidos da temporada que qualquer usuário vinculado reproduziu; null quando a contagem de exibidos é null",
  "settings.refLifecycleWatchProgressUserId": "ID do usuário do Scryer.",
  "settings.refLifecycleWatchProgressUsername":
    "Nome de usuário do usuário do Scryer",
  "settings.refLifecycleWatchProgressIsRequester":
    "Se o usuário solicitou o título",
  "settings.refLifecycleWatchProgressWatchedEpisodeCount":
    "Episódios no escopo que o usuário reproduziu, exibidos ou não",
  "settings.refLifecycleWatchProgressFurthestSeasonNumber":
    "Temporada do episódio mais avançado que o usuário reproduziu ou está reproduzindo agora",
  "settings.refLifecycleWatchProgressFurthestEpisodeNumber":
    "Número do episódio mais avançado que o usuário reproduziu ou está reproduzindo agora, dentro da sua temporada",
  "settings.refLifecycleWatchProgressLastWatchedSeasonNumber":
    "Temporada da reprodução mais recente do usuário, incluindo um episódio em reprodução agora; null quando uma das suas reproduções não tem horário",
  "settings.refLifecycleWatchProgressLastWatchedEpisodeNumber":
    "Número do episódio da reprodução mais recente do usuário, incluindo um episódio em reprodução agora; null quando uma das suas reproduções não tem horário",
  "settings.refLifecycleWatchProgressLastPlayedAt":
    "Quando o usuário reproduziu pela última vez um episódio no escopo, ou foi visto reproduzindo um pela última vez; null quando uma das suas reproduções não tem horário",
  "settings.refLifecycleRatingSource": "Fonte da avaliação",
  "settings.refLifecycleRatingValue":
    "A avaliação na escala própria da fonte, quando a fonte fornece uma",
  "settings.refLifecycleRatingNormalized":
    "A avaliação na escala comum do Scryer, comparável entre fontes",
  "settings.refLifecycleRatingVotes":
    "Número de votos por trás da avaliação, quando a fonte fornece um",
  "settings.refLifecycleFactsRuntimeMinutesValue":
    "Duração em minutos; absent quando o provedor de metadados não forneceu valor",
  "settings.refLifecycleFactsOriginalLanguageValue":
    "Idioma original; absent quando o provedor de metadados não forneceu valor",
  "settings.refLifecycleFactsSeriesStatusValue":
    "Status da série conforme informado pelo provedor; absent para um filme ou quando o provedor não forneceu valor",
  "settings.refLifecycleFactsFirstAiredValue":
    "Data de estreia (YYYY-MM-DD), uma data e não um carimbo de data/hora; absent para um filme ou quando o provedor não forneceu valor",
  "settings.refLifecycleFactsNetworkValue":
    "Nome da emissora; absent quando o provedor não forneceu valor",
  "settings.refLifecycleFactsStudioValue":
    "Nome do estúdio; absent quando o provedor não forneceu valor",
  "settings.refLifecycleFactsCountryValue":
    "País de origem; absent quando o provedor não forneceu valor",
  "settings.refLifecycleFactsPopularityValue":
    "Pontuação de popularidade; absent quando o provedor não forneceu valor",
  "settings.refLifecycleFactsReleaseDateValue":
    "Data de lançamento (YYYY-MM-DD): a data de lançamento mais antiga que o Scryer conhece para o filme, de qualquer tipo e de qualquer mercado. Absent para uma série ou quando as datas de lançamento obtidas não contêm nenhuma; unknown com o motivo not_yet_collected enquanto o filme não tem data e suas datas de lançamento não foram obtidas",
  "settings.refLifecycleFactsDaysSinceAddedValue":
    "Dias inteiros desde que o sujeito foi adicionado, contados em relação ao relógio da avaliação",
  "settings.refLifecycleFactsMaxVideoHeightValue":
    "Altura em pixels do maior fluxo de vídeo entre os arquivos; absent quando nenhum arquivo informa uma. Unknown com o motivo not_yet_collected até que todos os arquivos do título tenham uma análise concluída, incluindo um arquivo cuja análise falhou ou precisa de revisão",
  "settings.refLifecycleFactsSeasonCountValue":
    "Temporadas na lista completa de episódios da série, sem contar os especiais, qualquer que seja o sujeito; absent para filmes, unknown com o motivo episode_store_unreadable quando o armazenamento de episódios não pôde ser lido, e com o motivo episode_list_empty quando a série ainda não tem nenhum episódio regular armazenado",
  "settings.refLifecycleFactsAiredEpisodeCountValue":
    "Episódios regulares cuja data de exibição é igual ou anterior ao dia da avaliação; um episódio sem data de exibição conta como não exibido. Absent para filmes, unknown com o motivo episode_store_unreadable quando o armazenamento de episódios não pôde ser lido, e com o motivo episode_list_empty quando a série ainda não tem nenhum episódio regular armazenado",
  "settings.refLifecycleFactsUnairedEpisodeCountValue":
    "Episódios regulares sem data de exibição ou com data posterior ao dia da avaliação; absent para filmes, unknown com o motivo episode_store_unreadable quando o armazenamento de episódios não pôde ser lido, e com o motivo episode_list_empty quando a série ainda não tem nenhum episódio regular armazenado",
  "settings.refLifecycleFactsMissingEpisodeCountValue":
    "Episódios regulares já exibidos, monitorados e sem arquivo; absent para filmes, unknown com o motivo episode_store_unreadable quando o armazenamento de episódios não pôde ser lido, e com o motivo episode_list_empty quando a série ainda não tem nenhum episódio regular armazenado",
  "settings.refLifecycleFactsAiredEpisodeFilePercentValue":
    "Porcentagem dos episódios exibidos que têm um arquivo; absent com o motivo no_aired_episode quando nada foi exibido, unknown com o motivo episode_store_unreadable quando o armazenamento de episódios não pôde ser lido, e com o motivo episode_list_empty quando a série ainda não tem nenhum episódio regular armazenado",
  "settings.refLifecycleFactsLatestSeasonNumberValue":
    "Maior número de temporada regular; absent para filmes ou uma série sem temporadas, unknown com o motivo episode_store_unreadable quando o armazenamento de episódios não pôde ser lido, e com o motivo episode_list_empty quando a série ainda não tem nenhum episódio regular armazenado",
  "settings.refLifecycleFactsLatestAiredEpisodeDateValue":
    "Data de exibição (YYYY-MM-DD) do episódio regular exibido mais recentemente; absent com o motivo no_aired_episode quando nada foi exibido, unknown com o motivo episode_store_unreadable quando o armazenamento de episódios não pôde ser lido, e com o motivo episode_list_empty quando a série ainda não tem nenhum episódio regular armazenado",
  "settings.refLifecycleFactsNextEpisodeAirDateValue":
    "Data de exibição mais próxima (YYYY-MM-DD) após o dia da avaliação; absent com o motivo no_scheduled_episode quando nenhum está agendado, unknown com o motivo episode_store_unreadable quando o armazenamento de episódios não pôde ser lido, e com o motivo episode_list_empty quando a série ainda não tem nenhum episódio regular armazenado",
  "settings.refLifecycleFactsGenresValue":
    "Nomes de gêneros; unknown com o motivo metadata_unreadable quando os metadados armazenados não puderam ser lidos",
  "settings.refLifecycleFactsRatingValue":
    "Resumo de avaliação; absent quando nenhuma fonte avaliou o título, unknown com o motivo metadata_unreadable quando o armazenamento de avaliações não pôde ser lido",
  "settings.refLifecycleFactsRatingsValue":
    "Uma entrada por avaliação externa; unknown com o motivo metadata_unreadable quando o armazenamento de avaliações não pôde ser lido",
  "settings.refLifecycleFactsAgeRating":
    "Idade mínima segundo as classificações indicativas armazenadas do título",
  "settings.refLifecycleFactsCertifications":
    "Todas as certificações nas classificações indicativas armazenadas do título; veja input.facts.certifications[] abaixo",
  "settings.refLifecycleFactsCertificationLabel":
    "Rótulo da certificação dos EUA (por exemplo, G, PG, PG-13, R)",
  "settings.refLifecycleFactsCertificationRank":
    "Esse rótulo como número, do menor para o maior, para que as regras possam comparar em vez de listar rótulos",
  "settings.refLifecycleFactsAwardCount":
    "Quantos prêmios o título ganhou, segundo seus metadados armazenados",
  "settings.refLifecycleFactsAwards":
    "Todos os prêmios que o título ganhou; veja input.facts.awards[] abaixo",
  "settings.refLifecycleFactsAgeRatingValue":
    "Idade mínima indicada pelas classificações indicativas armazenadas, primeiro a dos EUA; absent com o motivo no_age_rating quando nenhuma indica uma, unknown com o motivo metadata_not_stored até que os metadados do título tenham sido armazenados desde que o Scryer passou a mantê-los, ou novamente após uma nova correspondência, e com o motivo metadata_unreadable quando o armazenamento não pôde ser lido",
  "settings.refLifecycleFactsCertificationsValue":
    "Uma entrada por certificação; absent com o motivo no_certifications quando não há nenhuma, unknown com o motivo metadata_not_stored até que os metadados do título tenham sido armazenados desde que o Scryer passou a mantê-los, ou novamente após uma nova correspondência, e com o motivo metadata_unreadable quando o armazenamento não pôde ser lido",
  "settings.refLifecycleFactsCertificationLabelValue":
    "O rótulo da certificação dos EUA; absent com o motivo no_us_certification quando não há nenhum, unknown com o motivo metadata_not_stored até que os metadados do título tenham sido armazenados desde que o Scryer passou a mantê-los, ou novamente após uma nova correspondência, e com o motivo metadata_unreadable quando o armazenamento não pôde ser lido",
  "settings.refLifecycleFactsCertificationRankValue":
    "Esse rótulo como número, do menor para o maior; absent com o motivo no_us_certification quando não há rótulo dos EUA e unrankable_certification quando o Scryer não o classifica, unknown com o motivo metadata_not_stored até que os metadados do título tenham sido armazenados desde que o Scryer passou a mantê-los, ou novamente após uma nova correspondência, e com o motivo metadata_unreadable quando o armazenamento não pôde ser lido",
  "settings.refLifecycleFactsAwardCountValue":
    "Número de prêmios ganhos; um zero conhecido quando não ganhou nenhum, unknown com o motivo metadata_not_stored até que os metadados do título tenham sido armazenados desde que o Scryer passou a mantê-los, ou novamente após uma nova correspondência, e com o motivo metadata_unreadable quando o armazenamento não pôde ser lido",
  "settings.refLifecycleFactsAwardsValue":
    "Uma entrada por prêmio ganho; uma lista vazia conhecida quando não ganhou nenhum, unknown com o motivo metadata_not_stored até que os metadados do título tenham sido armazenados desde que o Scryer passou a mantê-los, ou novamente após uma nova correspondência, e com o motivo metadata_unreadable quando o armazenamento não pôde ser lido",
  "settings.refLifecycleSectionCertifications":
    "— Uma entrada por certificação em input.facts.certifications",
  "settings.refLifecycleSectionObsCertifications":
    "— Uma entrada por certificação em input.observations.certifications.value",
  "settings.refLifecycleSectionAwards":
    "— Uma entrada por prêmio ganho em input.facts.awards",
  "settings.refLifecycleSectionObsAwards":
    "— Uma entrada por prêmio ganho em input.observations.awards.value",
  "settings.refLifecycleCertCountry": "País em que a certificação foi emitida",
  "settings.refLifecycleCertValue":
    "A própria certificação (por exemplo, PG-13)",
  "settings.refLifecycleCertSource": "De onde veio a certificação",
  "settings.refLifecycleAwardName": "Nome do prêmio",
  "settings.refLifecycleAwardId":
    "ID do prêmio no Wikidata (por exemplo, Q102427)",
  "settings.refLifecycleAwardYear":
    "Ano em que o prêmio foi ganho, quando conhecido",
  "settings.refLifecycleAwardRecipient":
    "Quem o ganhou: o próprio título ou a pessoa que o ganhou pelo título",
  "settings.refLifecycleAwardRecipientId": "ID do ganhador no Wikidata",
  "settings.refLifecycleAwardGivenTo":
    "work quando o título o ganhou, person quando uma pessoa o ganhou pelo título",
  "settings.refLifecycleFactsPlayCountTotalValue":
    "Reproduções por todas as contas em todos os servidores de mídia ativados, vinculadas ou não a um usuário do Scryer, somadas. Unknown com o motivo audience_not_read até que todas as contas tenham sido lidas recentemente, e com os motivos habituais dos fatos de reprodução sempre que esses fatos forem desconhecidos.",
  "settings.refLifecycleFactsWatchlistedByUserIdsValue":
    "IDs dos usuários cujas listas para assistir contêm o título. Uma lista para assistir é a watchlist do Plex, Trakt, TMDb ou MDBList do próprio usuário, ativada e com sessão iniciada, a lista plan-to-watch do Simkl ou do MyAnimeList, ou a lista planning do AniList. Unknown com o motivo watchlist_not_synced enquanto alguma lista nunca sincronizou, falhou na última vez, está desativada, está configurada para não sincronizar ou perdeu sua conta, e com o motivo watchlist_stale enquanto alguma não sincronizou recentemente.",
  "settings.refLifecycleFactsWatchlistedByUsernamesValue":
    "Nomes de usuário dos usuários cujas listas para assistir contêm o título; unknown com o motivo user_not_found quando um deles não existe mais, e com o motivo watchlist_not_synced ou watchlist_stale enquanto alguma lista não sincronizou recentemente",
  "settings.refLifecycleFactsWatchlistedByAnyoneValue":
    "True quando a lista para assistir de algum usuário contém o título; unknown com o motivo watchlist_not_synced ou watchlist_stale enquanto alguma lista não sincronizou recentemente",
  "settings.refLifecycleFactsWatchlistedByAnyRequesterValue":
    "True quando a lista para assistir de um solicitante contém o título; absent com o motivo title_not_requested quando ninguém o solicitou, unknown com o motivo watchlist_not_synced ou watchlist_stale enquanto alguma lista não sincronizou recentemente",
  "settings.refLifecycleFactsWatchlistAddedAtValue":
    "Carimbo de data/hora RFC3339 de quando o Scryer viu o título pela primeira vez em qualquer lista para assistir; absent com o motivo not_on_a_watchlist quando nenhuma lista o contém, unknown com o motivo watchlist_not_synced ou watchlist_stale enquanto alguma lista não sincronizou recentemente",
  "settings.refLifecycleFactsWatchlistOriginsValue":
    "Provedores cujas listas para assistir contêm o título agora; unknown com o motivo watchlist_not_synced ou watchlist_stale enquanto alguma lista não sincronizou recentemente",
  "settings.refLifecycleFactsFavoritedByUserIdsValue":
    "IDs dos usuários que marcaram o sujeito como favorito em um servidor Jellyfin ou Emby ativado. Um título conta todos os seus favoritos; um favorito de série ou temporada conta para todas as temporadas e episódios da série; um favorito de episódio conta para esse episódio, sua temporada e a série. O Scryer não consegue ler favoritos do Plex: unknown com o motivo favorites_unsupported quando todos os servidores ativados são Plex, e com o motivo favorite_member_unobservable enquanto um usuário vinculado só puder ser visto pelo Plex. Unknown com o motivo favorites_member_not_read enquanto os favoritos de um usuário vinculado não tiverem uma leitura completa recente, e com o motivo favorites_unreadable quando os favoritos armazenados não puderam ser lidos. Após uma atualização, os fatos de favoritos permanecem desconhecidos até que a primeira varredura tenha lido os favoritos.",
  "settings.refLifecycleFactsFavoritedByUsernamesValue":
    "Nomes de usuário dos usuários que marcaram o sujeito como favorito, contados como em favorited_by_user_ids; unknown com o motivo user_not_found quando um deles não existe mais, e pelos mesmos motivos de favorited_by_user_ids.",
  "settings.refLifecycleFactsFavoritedByAnyoneValue":
    "True quando um favorito lido do Jellyfin ou Emby abrange o sujeito, contado como em favorited_by_user_ids, esteja ou não a conta vinculada a um usuário do Scryer. False quando todas as contas em todos os servidores Jellyfin e Emby ativados tiveram seus favoritos lidos por completo recentemente e nenhum abrange o sujeito. Unknown com o motivo audience_favorites_not_read enquanto alguma conta nesse servidor não tiver uma leitura completa recente, com o motivo audience_favorites_unsupported enquanto um servidor Plex estiver ativado, já que contas do Plex poderiam ter favoritos que o Scryer não consegue ler, e com o motivo favorites_unsupported, favorite_member_unobservable ou favorites_unreadable como em favorited_by_user_ids.",
  "settings.refLifecycleFactsFavoritedByAnyRequesterValue":
    "True quando um solicitante marcou o sujeito como favorito, contado como em favorited_by_user_ids; absent com o motivo title_not_requested quando ninguém o solicitou, unknown com o motivo requester_not_linked quando um solicitante não tem conta de servidor de mídia vinculada, com o motivo favorites_member_not_read quando os favoritos de um solicitante não têm uma leitura completa recente, e com o motivo favorites_unsupported, favorite_member_unobservable ou favorites_unreadable como em favorited_by_user_ids.",
  "settings.refLifecycleFactsSeasonProgressValue":
    "Uma entrada por temporada no escopo, por número de temporada. Um episódio reproduzido conta para o quanto um espectador avançou, seja qual for a data de exibição; uma temporada com um episódio cuja exibição não pode ser determinada tem contagens de exibidos e assistidos null. Os números de solicitante são os do melhor solicitante individual, e null quando ninguém solicitou o título. Unknown com o motivo requester_not_linked ou requester_not_yet_swept quando um solicitante não pode ser observado. Unknown enquanto os sinais de reprodução estiverem incompletos ou desatualizados, ou enquanto um item reproduzido não tiver usuário vinculado; absent com o motivo not_a_series para um filme.",
  "settings.refLifecycleFactsRequesterFurthestSeasonNumberValue":
    "A temporada e o episódio mais altos que qualquer solicitante reproduziu ou está reproduzindo agora; rever um episódio anterior nunca os diminui. Absent com o motivo title_not_requested quando ninguém solicitou o título, e com o motivo never_watched quando nenhum solicitante reproduziu ou está reproduzindo um episódio no escopo; unknown com o motivo requester_not_linked ou requester_not_yet_swept quando um solicitante não pode ser observado. Unknown enquanto os sinais de reprodução estiverem incompletos ou desatualizados, ou enquanto um item reproduzido não tiver usuário vinculado; absent com o motivo not_a_series para um filme.",
  "settings.refLifecycleFactsRequesterFurthestEpisodeNumberValue":
    "O número do episódio mais avançado de requester_furthest_season_number, dentro da sua temporada. Absent com o motivo title_not_requested quando ninguém solicitou o título, e com o motivo never_watched quando nenhum solicitante reproduziu ou está reproduzindo um episódio no escopo; unknown com o motivo requester_not_linked ou requester_not_yet_swept quando um solicitante não pode ser observado. Unknown enquanto os sinais de reprodução estiverem incompletos ou desatualizados, ou enquanto um item reproduzido não tiver usuário vinculado; absent com o motivo not_a_series para um filme.",
  "settings.refLifecycleFactsRequesterFurthestSeasonProgressPercentValue":
    "Os episódios exibidos da temporada mais avançada que o solicitante dela reproduziu, como porcentagem dos episódios exibidos da temporada. Um episódio em reprodução agora avança a temporada mais avançada, mas só conta como reproduzido depois que uma varredura registrar a reprodução. Unknown com o motivo episode_air_date_unresolved quando essa temporada tem um episódio cuja exibição não pode ser determinada. Absent com o motivo title_not_requested quando ninguém solicitou o título, e com o motivo never_watched quando nenhum solicitante reproduziu ou está reproduzindo um episódio no escopo; unknown com o motivo requester_not_linked ou requester_not_yet_swept quando um solicitante não pode ser observado. Unknown enquanto os sinais de reprodução estiverem incompletos ou desatualizados, ou enquanto um item reproduzido não tiver usuário vinculado; absent com o motivo not_a_series para um filme.",
  "settings.refLifecycleFactsRequesterLastWatchedSeasonNumberValue":
    "A temporada da reprodução mais recente de um solicitante, incluindo um episódio em reprodução agora. Unknown com o motivo episode_play_time_missing quando uma das suas reproduções não tem horário. Absent com o motivo title_not_requested quando ninguém solicitou o título, e com o motivo never_watched quando nenhum solicitante reproduziu ou está reproduzindo um episódio no escopo; unknown com o motivo requester_not_linked ou requester_not_yet_swept quando um solicitante não pode ser observado. Unknown enquanto os sinais de reprodução estiverem incompletos ou desatualizados, ou enquanto um item reproduzido não tiver usuário vinculado; absent com o motivo not_a_series para um filme.",
  "settings.refLifecycleFactsRequesterLastWatchedEpisodeNumberValue":
    "O número do episódio da reprodução mais recente de um solicitante, incluindo um episódio em reprodução agora, dentro da sua temporada. Unknown com o motivo episode_play_time_missing quando uma das suas reproduções não tem horário. Absent com o motivo title_not_requested quando ninguém solicitou o título, e com o motivo never_watched quando nenhum solicitante reproduziu ou está reproduzindo um episódio no escopo; unknown com o motivo requester_not_linked ou requester_not_yet_swept quando um solicitante não pode ser observado. Unknown enquanto os sinais de reprodução estiverem incompletos ou desatualizados, ou enquanto um item reproduzido não tiver usuário vinculado; absent com o motivo not_a_series para um filme.",
  "settings.refLifecycleFactsWatchProgressByUserValue":
    "Uma entrada por usuário vinculado que reproduziu um episódio no escopo, por id de usuário. Unknown com o motivo user_not_found quando um deles não existe mais. Unknown enquanto os sinais de reprodução estiverem incompletos ou desatualizados, ou enquanto um item reproduzido não tiver usuário vinculado; absent com o motivo not_a_series para um filme.",
  "settings.refLifecycleFileAudioLanguages":
    "Idiomas de áudio presentes no arquivo",
  "settings.refLifecycleFileSubtitleLanguages":
    "Idiomas de legenda presentes no arquivo",
  "settings.refLifecycleFileAddedAt":
    "Carimbo de data/hora RFC3339 em que o arquivo foi adicionado",
  "settings.refLifecycleFactsSeriesMovies":
    "Filmes vinculados à linha do tempo desta série, cada um com suas próprias tags. Presente apenas para séries: a chave não existe para um sujeito de filme e é uma lista vazia conhecida para uma série sem filmes vinculados. add_tags e remove_tags nunca os alteram; elas agem sobre o título do sujeito.",
  "settings.refLifecycleFactsSeriesMoviesValue":
    "Uma entrada por filme vinculado; veja input.observations.series_movies.value[] abaixo",
  "settings.refLifecycleSectionSeriesMovies":
    "— Uma entrada por filme vinculado em input.facts.series_movies",
  "settings.refLifecycleSectionObsSeriesMovies":
    "— Uma entrada por filme vinculado em input.observations.series_movies.value",
  "settings.refLifecycleSeriesMovieLinkId":
    "Identificador do vínculo série-filme",
  "settings.refLifecycleSeriesMovieName": "Título do filme vinculado",
  "settings.refLifecycleSeriesMovieYear":
    "Ano de lançamento do filme vinculado, quando conhecido",
  "settings.refLifecycleSeriesMovieMonitored":
    "Se a aquisição está ativada para este filme vinculado",
  "settings.refLifecycleSeriesMovieHasFile":
    "Se este filme vinculado tem um arquivo em disco",
  "settings.refLifecycleSeriesMovieTags":
    "Tags definidas pelo usuário neste filme vinculado, do mesmo registro das tags de título. Um filme de série tem suas próprias tags; ele não herda as da série.",
  "settings.ruleBuilderModeLabel": "Editor",
  "settings.ruleBuilderModeSimple": "Simples",
  "settings.ruleBuilderUnavailable":
    "O código desta regra foi editado manualmente ou não veio do construtor simples, então ela só pode ser editada como Rego.",
  "settings.ruleBuilderEditAsRego": "Editar como Rego",
  "settings.ruleBuilderEditAsRegoTitle": "Editar esta regra como Rego?",
  "settings.ruleBuilderEditAsRegoIntro":
    "Depois que você editar o código, ela precisa continuar sendo uma regra Avançada e não poderá mais ser aberta no modo Simples, mesmo depois de salvá-la.",
  "settings.ruleBuilderIncomplete":
    "Algumas escolhas estão incompletas. Corrija os itens marcados no construtor e salve.",
  "settings.ruleBuilderConditions": "Condições",
  "settings.ruleBuilderJoinAll": "Todas as condições correspondem",
  "settings.ruleBuilderJoinAny": "Qualquer condição corresponde",
  "settings.ruleBuilderAddCondition": "Adicionar condição",
  "settings.ruleBuilderActionSubject": "Age sobre",
  "settings.ruleBuilderAction": "Ação",
  "settings.ruleBuilderActionPlaceholder": "Escolha uma ação",
  "settings.ruleBuilderActionConditions": "Somente quando",
  "settings.ruleBuilderActionConditionsHelp":
    "Esta ação só é executada quando estas condições também correspondem, além das condições da regra. As outras ações não são afetadas.",
  "settings.ruleBuilderAddActionCondition":
    "Adicionar uma condição apenas para esta ação",
  "settings.ruleBuilderAddAction": "Adicionar ação",
  "settings.ruleBuilderProblemActionRequired": "Escolha uma ação.",
  "settings.ruleBuilderFact": "Fato",
  "settings.ruleBuilderFactPlaceholder": "Escolha um fato",
  "settings.ruleBuilderOperator": "Comparação",
  "settings.ruleBuilderValue": "Valor",
  "settings.ruleBuilderDays": "Dias",
  "settings.lifecycleBuilderActionsHelp":
    "As ações são executadas na ordem listada. Ações que não podem ser combinadas ficam desativadas quando uma conflitante é escolhida.",
  "settings.ruleBuilderOutputConflict":
    "Não pode ser combinada com {{outputs}}.",
  "settings.ruleBuilderQualityProfilePlaceholder":
    "Escolha um perfil de qualidade",
  "settings.ruleBuilderUserPlaceholder": "Escolha um usuário",
  "settings.ruleBuilderListPlaceholder": "Escolha uma lista",
  "settings.lifecycleBuilderLibraryPlaceholder": "Escolha uma biblioteca",
  "settings.lifecycleBuilderRootPlaceholder": "Escolha uma pasta raiz",
  "settings.ruleBuilderTagsPlaceholder": "Escolha tags",
  "settings.ruleBuilderNoTags": "Nenhuma tag foi criada ainda.",
  "settings.ruleBuilderOpIsTrue": "é verdadeiro",
  "settings.ruleBuilderOpIsFalse": "é falso",
  "settings.ruleBuilderOpEquals": "é igual a",
  "settings.ruleBuilderOpNotEquals": "é diferente de",
  "settings.ruleBuilderOpGreaterThan": "é maior que",
  "settings.ruleBuilderOpGreaterOrEqual": "é pelo menos",
  "settings.ruleBuilderOpLessThan": "é menor que",
  "settings.ruleBuilderOpLessOrEqual": "é no máximo",
  "settings.ruleBuilderOpContains": "contém",
  "settings.ruleBuilderOpNotContains": "não contém",
  "settings.ruleBuilderOpIsEmpty": "está vazio",
  "settings.ruleBuilderOpIsNotEmpty": "não está vazio",
  "settings.ruleBuilderOpMoreThanDaysAgo": "foi há mais de N dias",
  "settings.ruleBuilderOpLessThanDaysAgo": "foi há menos de N dias",
  "settings.ruleBuilderOpHasValue": "tem um valor",
  "settings.ruleBuilderOpHasNoValue": "não tem valor",
  "settings.ruleBuilderProblemNoConditions":
    "Adicione pelo menos uma condição.",
  "settings.ruleBuilderOpIsOneOf": "é um de",
  "settings.ruleBuilderOpIsNotOneOf": "não é um de",
  "settings.ruleBuilderOpContainsAny": "contém algum de",
  "settings.ruleBuilderOpContainsNone": "não contém nenhum de",
  "settings.ruleBuilderValues": "Valores",
  "settings.ruleBuilderValuesPerLine": "Um valor por linha",
  "settings.ruleBuilderProblemNoOutputs": "Escolha pelo menos um resultado.",
  "settings.ruleBuilderProblemFactRequired": "Escolha um fato.",
  "settings.ruleBuilderProblemFactUnknown":
    "Este fato não está disponível para esta regra.",
  "settings.ruleBuilderProblemOperatorInvalid":
    "Escolha uma comparação para este fato.",
  "settings.ruleBuilderProblemValueRequired": "Digite um valor.",
  "settings.ruleBuilderProblemValueNotNumber": "Digite um número.",
  "settings.ruleBuilderProblemValueNotDays":
    "Digite um número inteiro de dias, até 100000.",
  "settings.ruleBuilderProblemValueUnrepresentable":
    "Este valor contém caracteres que uma regra não consegue armazenar.",
  "settings.ruleBuilderProblemValueDuplicate":
    "Cada entrada só pode ser listada uma vez.",
  "settings.ruleBuilderProblemOutputNotInScope":
    "Esta opção não está disponível para esta regra.",
  "settings.ruleBuilderProblemOutputsConflict":
    "Esta opção não pode ser combinada com outra opção escolhida.",
  "settings.ruleBuilderProblemOutputRequired":
    "Escolha uma destas: {{outputs}}.",
  "settings.ruleBuilderProblemValueNotWhole": "Digite um número inteiro.",
  "settings.ruleBuilderProblemValueOutOfRange":
    "Este número está fora do intervalo permitido.",
  "settings.ruleBuilderProblemValueNotOffered":
    "Escolha um dos valores oferecidos.",
  "settings.ruleBuilderProblemValueInvalid":
    "Este valor tem caracteres que não são permitidos aqui.",
  "settings.ruleBuilderProblemValueTooLong": "Este valor é longo demais.",
  "settings.ruleBuilderProblemValueTooMany": "Esta lista tem entradas demais.",
  "settings.ruleBuilderProblemOutputUnknown":
    "Esta regra cita uma opção que esta versão não conhece.",
  "settings.ruleBuilderProblemOutputNeedsOther":
    "Esta opção também precisa de {{outputs}}.",
  "settings.ruleBuilderProblemValueNotInCatalog":
    "Não é mais oferecido: {{values}}. A regra o mantém até você escolher outro.",
  "settings.ruleBuilderSchemaLoading":
    "Carregando o editor simples. Enquanto isso, o editor Rego funciona.",
  "settings.ruleBuilderSchemaFailed":
    "Não foi possível carregar o editor simples. Edite a regra como Rego ou reabra a página para tentar novamente.",
  "settings.scoringBuilderOutputs": "Pontuação",
  "settings.scoringBuilderOutputsHelp":
    "Escolha uma: adicionar pontos à pontuação do lançamento ou bloquear o lançamento. O código nomeia a entrada de pontuação nos rastros de decisão.",
  "settings.scoringBuilderAdjustScore": "Ajustar pontuação",
  "settings.scoringBuilderBlock": "Bloquear lançamento",
  "settings.scoringBuilderCode": "Código",
  "settings.scoringBuilderCodePlaceholder": "example_code",
  "settings.scoringBuilderPoints": "Pontos",
  "settings.requestBuilderOutputs": "Decisão e alterações",
  "settings.requestBuilderOutputsHelp":
    "Escolha no máximo um voto: aprovar, negar ou reter para revisão. Uma regra também pode alterar o que uma aprovação grava, adicionar tags ou enviar uma notificação, com ou sem voto. Códigos de motivo podem acompanhar qualquer um deles.",
  "settings.requestBuilderMonitorPlaceholder": "Escolha o monitoramento",
  "settings.requestBuilderLanguagesPlaceholder": "Escolha os idiomas",
  "settings.requestDeclaredActionsTitle": "O que esta regra pode fazer",
  "settings.requestDeclaredActionsNone": "Nada declarado",
  "settings.requestRuleWarningsTitle": "Avisos",
  "settings.requestRuleWarningLocation": "Linha {{line}}, coluna {{column}}:",
  "settings.requestBuilderOriginManual": "Solicitado manualmente",
  "settings.requestBuilderOriginPublicList": "De uma lista pública",
  "settings.requestBuilderOriginPersonalList": "De uma lista pessoal",
  "settings.lifecycleDeclaredActionsNone": "Nenhuma ação",
  "settings.lifecycleDecidedActionsNone": "Nenhuma ação",
  "settings.lifecycleRuleWarningsTitle": "Avisos",
  "settings.lifecycleRuleWarningLocation": "Linha {{line}}, coluna {{column}}:",
  "settings.refLifecycleOutputFlagHeads":
    "Ações sem valor são booleanas: defina-as com if, e a ação se aplica quando o corpo é verdadeiro. Para o título: unmonitor, monitor, search, fetch_subtitles, delete_files e delete_title. Para uma temporada de uma série: monitor_season, unmonitor_season, delete_season_files e fetch_season_subtitles. Para um episódio: monitor_episode, unmonitor_episode, delete_episode_files e fetch_episode_subtitles.",
  "settings.refLifecycleOutputValueHeads":
    "Ações com valor atribuem um literal com :=. set_quality_profile, move_to_library, move_to_root, notify, notify_season e notify_episode recebem uma string; add_tags e remove_tags recebem uma lista de strings. Uma cadeia else pode escolher entre literais; um valor calculado é rejeitado.",
  "settings.refLifecycleOutputHelpers":
    "Qualquer outro nome de regra é um auxiliar seu. Ele só tem efeito quando uma ação, unknown ou reasons o usa.",
  "settings.refLifecycleActionsTitle": "Ações",
  "settings.refLifecycleActionsOrder":
    "O Scryer aplica as ações de um sujeito nesta ordem, seja qual for a ordem em que o código as lista: {{order}}.",
  "settings.refLifecycleActionsDaysSince":
    "days_since(timestamp) retorna os dias inteiros entre um carimbo de data/hora RFC3339 e o horário da avaliação, então days_since(input.facts.added_at) > 180 significa adicionado há mais de 180 dias.",
  "settings.refLifecycleActionsNotify":
    "notify envia sua mensagem uma vez, depois que as outras ações da regra realmente alteraram algo, ou imediatamente quando notify é a única ação da regra. Nada é enviado quando todas as ações já estavam aplicadas. Prévias e simulações nunca a enviam.",
  "settings.refLifecycleActionsConflicts":
    "Ações conflitantes ficam retidas com um motivo em vez de aplicar qualquer uma delas. Isso abrange um mesmo sujeito, como monitor com unmonitor ou a mesma tag adicionada e removida, e também um título contra suas temporadas ou episódios e uma temporada contra seus episódios, como monitorar uma série enquanto exclui os arquivos de uma de suas temporadas.",
  "settings.refLifecycleTagActionsTitle": "Ações de tags",
  "settings.refLifecycleTagActionsNote":
    "add_tags e remove_tags gravam tags de usuário no título correspondido. Cada rótulo precisa existir no registro de tags que um administrador mantém em Configurações, e os rótulos são armazenados em minúsculas — uma regra que cita uma tag excluída depois fica retida com tag_not_defined em vez de gravá-la.",
  "settings.refLifecycleTagOscillationNote":
    "Duas regras que gravam alterações opostas para o mesmo rótulo no mesmo título retêm ambos os candidatos com tag_patch_conflict, em vez de deixar vencer a que rodou por último. Uma regra que adiciona um rótulo e outra que o remove em uma execução posterior não são detectadas assim: é um erro de autoria que faz a tag alternar para sempre, então limite o escopo das duas para que não possam corresponder ao mesmo tempo.",
  "settings.lifecycleTemplateGallery": "Modelos iniciais",
  "settings.lifecycleTemplateApply": "Usar modelo",
  "settings.lifecycleTemplateFacetMovie": "Filmes",
  "settings.lifecycleTemplateFacetShow": "Séries",
  "settings.lifecycleTemplateGraceBadge": "Carência de {{count}} dias",
  "settings.lifecycleTemplateNoGraceBadge": "Sem período de carência",
  "settings.lifecycleTemplateNeedsProfileBadge": "Indique um perfil de destino",
  "settings.lifecycleTemplateDeadWantedTitle": "Itens desejados abandonados",
  "settings.lifecycleTemplateDeadWantedDescription":
    "Títulos que você ainda monitora e para os quais nenhum arquivo jamais chegou. Os fatos são valores simples, então um título cujo monitoramento ou estado de arquivo o Scryer não consegue ver fica retido em vez de corresponder. Após um período de carência de 30 dias, o escopo deixa de ser monitorado e o que já estiver em disco é mantido.",
  "settings.lifecycleTemplateLibraryAgingTitle": "Envelhecimento da biblioteca",
  "settings.lifecycleTemplateLibraryAgingDescription":
    'Atenção: este modelo exclui o título e seus arquivos. Tudo que tem um arquivo envelhece e sai, a menos que tenha a tag "keep". Um período de carência de 180 dias corre primeiro, e as chaves da instância e a ativação desta própria regra ainda precisam concordar antes que algo seja removido.',
  "settings.lifecycleTemplateAddedLongAgoTitle":
    "Adicionado há mais de 180 dias",
  "settings.lifecycleTemplateAddedLongAgoDescription":
    "Corresponde a títulos adicionados há mais de 180 dias. O escopo deixa de ser monitorado e os arquivos permanecem. Um título sem data de adição registrada não corresponde.",
  "settings.lifecycleTemplateOversizedTitle": "Lançamentos grandes demais",
  "settings.lifecycleTemplateOversizedDescription":
    'Títulos cujos arquivos somam mais de 40 GB. Move o título para um perfil de qualidade indicado e busca novamente. Substitua o marcador "Compact 1080p" por um dos seus perfis antes de salvar.',
  "settings.lifecycleTemplateFourKPurgeTitle": "Limpeza de 4K",
  "settings.lifecycleTemplateFourKPurgeDescription":
    'Qualquer título com um arquivo 2160p. Após um período de carência de 7 dias, ele passa para um perfil de qualidade indicado e busca novamente. Substitua o marcador "Compact 1080p" no código por um dos seus perfis antes de salvar.',
  "settings.lifecycleTemplateRequestedExpiryTitle":
    "Expiração de mídia solicitada",
  "settings.lifecycleTemplateRequestedExpiryDescription":
    'Atenção: este modelo exclui o título e seus arquivos. Títulos que vieram de uma solicitação expiram após 120 dias, a menos que tenham a tag "keep".',
  "settings.lifecycleTemplateDepartedRequesterTitle": "Solicitante que saiu",
  "settings.lifecycleTemplateDepartedRequesterDescription":
    'Atenção: este modelo exclui o título e seus arquivos. Ele corresponde a títulos solicitados por um usuário indicado — troque o marcador "departed-user" pelo nome de usuário desejado antes de salvar, ou ele não corresponderá a nada.',
  "settings.lifecycleTemplateSystemAddedTitle":
    "Limpeza de itens adicionados pelo sistema",
  "settings.lifecycleTemplateSystemAddedDescription":
    "Títulos que uma verificação descobriu, em vez de uma pessoa adicioná-los, e que têm um arquivo. Após 60 dias, o escopo deixa de ser monitorado e os arquivos permanecem onde estão.",
  "settings.lifecycleTemplateWatchedRequestedTitle":
    "Assistido por todos que pediram",
  "settings.lifecycleTemplateWatchedRequestedDescription":
    "Atenção: este modelo exclui o título e seus arquivos. Ele corresponde a filmes solicitados que todos os seus solicitantes já reproduziram, após um período de carência de 30 dias. Somente filmes: o Scryer registra reproduções por filme e por episódio, nunca por série, então uma série fica retida em vez de corresponder. Também fica retido sempre que um solicitante não tem conta de servidor de mídia vinculada ou a última sincronização de sinais tem mais de 48 horas — um quadro parcial de reprodução não é evidência para excluir.",
  "settings.lifecycleTemplateExpiredLeasesTitle":
    "Concessões de solicitação expiradas",
  "settings.lifecycleTemplateExpiredLeasesDescription":
    "Atenção: este modelo exclui o título e seus arquivos. Ele corresponde a títulos cujas concessões de solicitação terminaram todas, após um período de carência de 7 dias. Uma concessão que ainda não começou — o título não foi importado — é mantida, assim como um título que nunca teve concessão.",
  "settings.lifecycleTemplateNoProfileTitle": "Sem perfil de qualidade",
  "settings.lifecycleTemplateNoProfileDescription":
    "Títulos sem perfil de qualidade atribuído. Adiciona a tag needs-review para que uma pessoa escolha um perfil; nada mais muda.",
  "settings.lifecycleTemplateNewestEpisodesTitle":
    "Manter os 3 episódios baixados mais recentes",
  "settings.lifecycleTemplateNewestEpisodesDescription":
    "Atenção: este modelo com escopo de episódio deixa de monitorar e exclui episódios baixados classificados como mais antigos que os três mais recentes por data de exibição. Especiais, episódios futuros, arquivos ausentes e datas não resolvidas não recebem posição, então não correspondem. Episódios protegidos ainda ocupam as vagas dos três mais recentes.",
  "settings.lifecycleTemplateNewestSeasonsTitle":
    "Manter as 2 temporadas baixadas mais recentes",
  "settings.lifecycleTemplateNewestSeasonsDescription":
    "Atenção: este modelo com escopo de temporada deixa de monitorar e exclui arquivos de temporadas classificadas como mais antigas que as duas mais recentes, pelo episódio elegível baixado mais recente de cada temporada. Especiais, episódios futuros, arquivos ausentes e datas não resolvidas não recebem posição; temporadas protegidas ainda ocupam vagas.",
  "settings.lifecycleTemplateLeftEveryListTitle": "Saiu de todas as listas",
  "settings.lifecycleTemplateLeftEveryListDescription":
    "Títulos que todas as listas removeram, públicas ou pessoais, depois que cada saída foi tratada e a última tem mais de 30 dias. O escopo deixa de ser monitorado e os arquivos permanecem onde estão.",
  "settings.lifecycleTemplateListAddedUnwatchedTitle":
    "Adicionado por uma lista e nunca assistido",
  "settings.lifecycleTemplateListAddedUnwatchedDescription":
    "Adiciona a tag needs-review a títulos que uma lista adicionou há mais de 90 dias e que ninguém reproduziu. Fica retido sempre que o quadro de reprodução está incompleto. Nada é excluído.",
  "settings.lifecycleTemplateRollingSeasonsTitle":
    "Próxima temporada quando um solicitante chega a 80%",
  "settings.lifecycleTemplateRollingSeasonsDescription":
    "Monitora uma temporada quando um solicitante chega a 80% dos episódios exibidos da temporada anterior, como o episódio 8 de 10, o que também faz uma busca por ela. Isso acontece cerca de 15 minutos depois de o solicitante iniciar esse episódio. Solicite apenas a primeira temporada, e cada temporada seguinte vem conforme for assistida. Uma temporada que o solicitante já terminou é mantida como está. Fica retido sempre que o quadro de reprodução está incompleto. Nada é excluído.",
  "settings.lifecycleTemplatePulsarrPilotRollingTitle":
    "Pulsarr: Pilot Rolling",
  "settings.lifecycleTemplatePulsarrPilotRollingDescription":
    "Para séries adicionadas com o tipo de monitoramento Episódio piloto. Assim que alguém que está assistindo inicia o piloto, o restante da temporada 1 é monitorado, e cada temporada seguinte é monitorada quando alguém que está assistindo está a dois episódios do fim da temporada anterior. Monitorar uma temporada também faz uma busca por ela. Isso acontece cerca de 15 minutos depois do início desse episódio. Uma temporada que alguém já terminou é mantida como está. Fica retido sempre que o quadro de reprodução está incompleto. Nada é excluído.",
  "settings.lifecycleTemplatePulsarrFirstSeasonRollingTitle":
    "Pulsarr: First Season Rolling",
  "settings.lifecycleTemplatePulsarrFirstSeasonRollingDescription":
    "Para séries adicionadas com o tipo de monitoramento Primeira temporada. Cada temporada seguinte é monitorada quando alguém que está assistindo está a dois episódios do fim da temporada anterior, o que também faz uma busca por ela. Isso acontece cerca de 15 minutos depois do início desse episódio. Uma temporada que já está totalmente monitorada, ou que alguém já terminou, é mantida como está. Fica retido sempre que o quadro de reprodução está incompleto. Nada é excluído.",
  "settings.lifecycleTemplatePulsarrAllSeasonPilotRollingTitle":
    "Pulsarr: All Season Pilot Rolling",
  "settings.lifecycleTemplatePulsarrAllSeasonPilotRollingDescription":
    "Para séries adicionadas com o tipo de monitoramento Primeiro episódio de cada temporada. Assim que alguém que está assistindo inicia o primeiro episódio de uma temporada, o restante dessa temporada é monitorado, o que também faz uma busca por ela. Isso acontece cerca de 15 minutos depois do início desse episódio. Uma temporada que alguém já terminou é mantida como está. Fica retido sempre que o quadro de reprodução está incompleto. Nada é excluído.",
  "lists.providerSettings.heading": "Configurações do provedor",
  "lists.providerSettings.copy":
    "Compartilhadas por todas as listas deste provedor neste servidor.",
  "lists.providerSettings.required": "Obrigatório",
  "lists.providerSettings.secretStored": "Salvo",
  "lists.providerSettings.secretEmpty": "Não definido",
  "lists.providerSettings.secretPlaceholder":
    "Deixe em branco para manter o valor salvo",
  "lists.providerSettings.clearSecret": "Limpar",
  "lists.providerSettings.keepSecret": "Manter",
  "lists.providerSettings.save": "Salvar configurações",
  "lists.providerSettings.saved": "Configurações do provedor salvas.",
  "title.listProvenance.added": "Adicionado pela lista {{name}}",
  "title.listProvenance.left": "Saiu da lista {{name}}",
  "script.editor.jobNamePlaceholder": "ex.: Limpeza noturna",
  "script.editor.inline": "Embutido",
  "script.editor.interpreter": "Interpretador",
  "script.editor.interpreterHelp":
    "O interpretador que executa o script. Defina os caminhos dos interpretadores em Configurações > Scripts.",
  "script.editor.format": "Formatar indentação",
  "script.editor.formatHelp":
    "Reindentar o script usando a linguagem selecionada (Shift+Alt+F).",
  "script.editor.assistanceHint":
    "Ctrl+Space: sugestões · Tab: indentar · Shift+Alt+F: formatar indentação",
  "script.editor.injectedVariable": "Variável de ambiente do Scryer",
  "script.editor.snippet": "Snippet da linguagem",
  "script.editor.env.SCRYER_METADATA":
    "Metadados JSON que descrevem esta importação ou tarefa agendada. Leia-os do ambiente e interprete-os como JSON.",
  "script.editor.env.SCRYER_EVENT":
    "O evento que iniciou o script: post_import ou scheduled_job.",
  "script.editor.env.SCRYER_FILE_PATH":
    "Caminho completo do arquivo de mídia importado.",
  "script.editor.env.SCRYER_FACET":
    "A categoria de mídia do título importado: movie, series ou anime.",
  "script.editor.env.SCRYER_TITLE_NAME": "Nome do título importado.",
  "script.editor.env.SCRYER_TITLE_ID":
    "Identificador do Scryer do título importado.",
  "script.editor.env.SCRYER_JOB_ID":
    "Identificador do Scryer da tarefa agendada.",
  "script.editor.env.SCRYER_JOB_NAME": "Nome da tarefa agendada.",
  "script.editor.env.SCRYER_RUN_ID":
    "Identificador desta execução da tarefa agendada.",
  "script.editor.env.SCRYER_TRIGGER_SOURCE":
    "Como esta execução da tarefa foi iniciada, como manual, startup ou schedule.",
  "script.editor.inlineHelp":
    "O script é executado com a linguagem selecionada acima.",
  "script.editor.filePathHelp":
    "Caminho absoluto para um script no host do Scryer.",
  "script.editor.selectFile": "Selecionar arquivo de script",
  "script.editor.fileRequired":
    "Selecione um arquivo de script antes de salvar.",
  "script.editor.required": "Um nome e um script são obrigatórios.",
  "script.editor.schedule": "Agendamento",
  "script.language.shell": "Shell",
  "script.language.python": "Python",
  "script.language.powershell": "PowerShell",
  "script.language.batch": "Batch",
  "script.language.go": "Go",
  "script.output.filter": "Fluxo de saída",
  "script.output.filter.combined": "Combinado",
  "script.output.filter.stdout": "Stdout",
  "script.output.filter.stderr": "Stderr",
  "script.output.stream.stdout": "stdout",
  "script.output.stream.stderr": "stderr",
  "script.schedule.kind": "Execução",
  "script.schedule.kind.manual": "Manual",
  "script.schedule.kind.interval": "Intervalo",
  "script.schedule.kind.daily": "Diária",
  "script.schedule.kind.weekly": "Semanal",
  "script.schedule.kind.cron": "Cron",
  "script.schedule.runOnStartup": "Também executar quando o Scryer iniciar",
  "script.schedule.manualHelp":
    "A tarefa só é executada quando você escolhe Executar agora.",
  "script.schedule.every": "A cada",
  "script.schedule.unit": "Unidade",
  "script.schedule.unit.minutes": "Minutos",
  "script.schedule.unit.hours": "Horas",
  "script.schedule.unit.days": "Dias",
  "script.schedule.minimumInterval": "O menor intervalo é de um minuto.",
  "script.schedule.time": "Horário",
  "script.schedule.days": "Dias",
  "script.schedule.day.monday": "Seg",
  "script.schedule.day.tuesday": "Ter",
  "script.schedule.day.wednesday": "Qua",
  "script.schedule.day.thursday": "Qui",
  "script.schedule.day.friday": "Sex",
  "script.schedule.day.saturday": "Sáb",
  "script.schedule.day.sunday": "Dom",
  "script.schedule.cronExpression": "Expressão cron",
  "script.schedule.cronHelp":
    "Cinco campos: minuto, hora, dia do mês, mês, dia da semana.",
  "script.schedule.cronUnreadable": "Esta expressão não pode ser descrita.",
  "script.schedule.invalid": "Agendamento inválido",
  "script.schedule.nextRuns": "Próximas execuções",
  "script.schedule.describe.everySeconds": "A cada {{count}} segundos",
  "script.schedule.describe.everyMinute": "A cada minuto",
  "script.schedule.describe.everyMinutes": "A cada {{count}} minutos",
  "script.schedule.describe.everyHour": "A cada hora",
  "script.schedule.describe.everyHours": "A cada {{count}} horas",
  "script.schedule.describe.everyDay": "Todos os dias",
  "script.schedule.describe.everyDays": "A cada {{count}} dias",
  "script.schedule.describe.daily": "Todos os dias às {{time}}",
  "script.schedule.describe.weekly": "{{days}} às {{time}}",
  "settings.scriptInterpreters.title": "Interpretadores de scripts",
  "settings.scriptInterpreters.description":
    "Programas que o Scryer usa para executar scripts escritos em cada linguagem. Deixe um campo vazio para usar o programa encontrado no PATH.",
  "settings.scriptInterpreters.python": "Python",
  "settings.scriptInterpreters.powershell": "PowerShell",
  "settings.scriptInterpreters.batch": "Batch",
  "settings.scriptInterpreters.go": "Go",
  "settings.scriptInterpreters.containerHelp":
    "A imagem de contêiner do Scryer não inclui interpretadores. Instale os que você precisa e aponte estes caminhos para eles.",
  "settings.scriptInterpreters.powershellHelp":
    "Scripts PowerShell são executados com pwsh, que é o PowerShell 7.",
  "settings.scriptInterpreters.saved": "Caminhos dos interpretadores salvos",
  "lists.tab.personal": "Pessoais",
  "lists.accounts.heading": "Suas contas",
  "lists.accounts.copy":
    "Conecte uma conta para seguir suas listas privadas e de títulos para assistir. Só você pode ver suas contas e listas pessoais.",
  "lists.accounts.connect": "Conectar",
  "lists.accounts.installProviders":
    "Instale e ative um provedor de listas pessoais abaixo e depois conecte sua conta aqui.",
  "lists.plugins.heading": "Plugins de provedores de listas",
  "lists.accounts.askForProviders":
    "Peça a um administrador para instalar e ativar um plugin de provedor de listas para que você possa conectar sua conta e seguir listas privadas ou listas para assistir.",
  "profile.listAccounts": "Contas de listas pessoais",
  "profile.mediaServerAccounts": "Contas de servidores de mídia",
  "lists.accounts.connected": "Conectada",
  "lists.accounts.reconnect": "Reconectar",
  "lists.accounts.connectAnother": "Conectar outra conta",
  "lists.accounts.connectAnotherHint":
    "O provedor conecta a conta que estiver com sessão iniciada nele. Para adicionar outra, faça login nela na janela do provedor.",
  "lists.accounts.notConnected": "Não conectada",
  "lists.accounts.needsReconnect": "Precisa reconectar",
  "lists.accounts.waiting":
    "Conclua a autorização na janela do provedor. A aprovação é verificada automaticamente.",
  "lists.accounts.key.checking": "Verificando a chave com o provedor…",
  "lists.accounts.key.where": "Onde encontrá-la",
  "lists.accounts.key.private":
    "Sua chave é armazenada criptografada neste servidor, usada apenas para as suas próprias listas e nunca mais mostrada.",
  "lists.accounts.key.replace":
    "Salvar uma nova chave substitui a armazenada para esta conta.",
  "lists.accounts.key.approval":
    "Depois que a chave for aceita, uma janela do provedor será aberta para você aprovar a conexão.",
  "lists.accounts.key.missing": "Digite sua chave primeiro.",
  "lists.accounts.linkFailed":
    "Não foi possível conectar a conta. Inicie novamente a conexão.",
  "lists.accounts.pollRetrying":
    "Não foi possível verificar a autorização agora. Tentando novamente até a sessão expirar.",
  "lists.accounts.originNotAllowed":
    "Não é possível conectar contas por este endereço. Se o Scryer é acessado por uma porta de contêiner publicada, um proxy reverso ou um nome de host, peça a um administrador para definir a URL pública do Scryer; caso contrário, abra o Scryer em localhost ou no endereço em que ele escuta.",
  "lists.accounts.linkExpired":
    "Esta sessão expirou. Inicie uma nova conexão em Listas.",
  "lists.accounts.popupBlocked":
    "Permita pop-ups para aprovar esta conta e conecte novamente.",
  "lists.accounts.finishing": "Concluindo a conexão da conta…",
  "lists.accounts.linked": "Conta conectada.",
  "lists.accounts.returnToLists": "Voltar às suas listas pessoais",
  "lists.accounts.unlink": "Desvincular conta",
  "lists.accounts.confirmUnlink": "Confirmar desvinculação",
  "lists.accounts.unlinkHelp":
    "Desvincular remove as assinaturas que usam esta conta. Os arquivos da biblioteca são preservados.",
  "lists.accounts.unlinked": "Conta desvinculada.",
  "lists.providerApps.heading": "OAuth personalizado",
  "lists.providerApps.copy":
    "Os aplicativos do projeto funcionam sem registro. Você pode registrar seu próprio aplicativo Trakt, AniList ou MyAnimeList para conectar diretamente esta instância.",
  "lists.providerApps.simklDefault": "O Simkl usa o aplicativo do projeto.",
  "lists.providerApps.useOwn": "Usar seu próprio aplicativo",
  "lists.providerApps.clientId": "ID do cliente",
  "lists.providerApps.clientSecret": "Segredo do cliente",
  "lists.providerApps.traktSecretHint":
    "Opcional para o Trakt. O Trakt conecta os membros com PKCE; só apps antigos do Trakt precisam de um segredo.",
  "lists.providerApps.redirectUri": "URI de redirecionamento",
  "lists.providerApps.redirectHelp":
    "Registre a URL /lists/oauth/callback desta instância no provedor. Deixe o segredo vazio para manter o valor salvo.",
  "episodeAssign.action": "Reatribuir",
  "episodeAssign.dialogTitle": "Atribuir a episódio",
  "episodeAssign.dialogDescription":
    "Escolha o episódio ao qual {{name}} pertence. O Scryer renomeia o arquivo para esse episódio e o move para o lugar certo.",
  "episodeAssign.pendingDescription":
    "O Scryer não conseguiu identificar qual episódio é {{name}}. Escolha o episódio e o Scryer fará a importação para ele.",
  "episodeAssign.unnamed": "este arquivo",
  "episodeAssign.targetLabel": "Episódio",
  "episodeAssign.loadingEpisodes": "Carregando episódios…",
  "episodeAssign.loadFailed": "Falha ao carregar os episódios.",
  "episodeAssign.unchanged": "O arquivo já está atribuído a este episódio.",
  "episodeAssign.apply": "Atribuir e renomear",
  "episodeAssign.originalReleaseName": "Nome original do lançamento",
  "episodeAssign.applying": "Atribuindo…",
  "episodeAssign.replaceTitle": "Este episódio já tem um arquivo",
  "episodeAssign.replaceDescription":
    "Atribuir este arquivo o torna o arquivo principal do episódio. O arquivo atual permanece no disco como arquivo adicional.",
  "episodeAssign.replaceApply": "Substituir e atribuir",
  "episodeAssign.success": "Arquivo atribuído e renomeado.",
  "episodeAssign.failed": "Falha ao atribuir o arquivo.",
  "episodeAssign.seasonGroup": "Temporada {{season}}",
  "episodeAssign.filterPlaceholder": "Filtrar episódios…",
  "episodeAssign.filterLabel": "Filtrar episódios",
  "episodeAssign.listLabel": "Episódios",
  "episodeAssign.noMatches": "Nenhum episódio correspondente.",
  "episodeAssign.selectPlaceholder": "Selecione um episódio…",
  "episodeAssign.refusal.noEpisodes": "Escolha pelo menos um episódio.",
  "episodeAssign.refusal.outsideTitle":
    "Esse episódio pertence a outro título.",
  "episodeAssign.refusal.primaryConflict":
    "Este episódio já tem um arquivo principal.",
  "episodeAssign.refusal.notEpisodic":
    "Somente arquivos de séries e animes podem ser atribuídos a episódios.",
  "episodeAssign.refusal.unsupportedFile":
    "Este arquivo não pode ser movido entre episódios. Arquivos de filmes da série e imagens de disco permanecem no lugar.",
  "episodeAssign.refusal.destinationOccupied":
    "Outro arquivo já tem o nome gerado por este episódio. Mova-o ou remova-o e tente novamente.",
  "episodeAssign.refusal.renameRefused":
    "O Scryer não conseguiu nomear o arquivo para este episódio. Verifique a pasta da biblioteca e o modelo de nomenclatura do título.",
  "episodeAssign.refusal.renameFailed":
    "Falha ao mover o arquivo para o novo nome. O arquivo e seus episódios ficaram como estavam.",
  "pendingImports.reason.anime_numbering_ambiguous":
    "Numeração de episódios ambígua",
  "pendingImports.reason.library_layout_choice_required":
    "Estes arquivos podem seguir tanto as temporadas oficiais quanto as da comunidade",
  "pendingImports.layoutChoice.official":
    "Os arquivos usam as temporadas oficiais",
  "pendingImports.layoutChoice.community":
    "Os arquivos usam as temporadas da comunidade",
  "pendingImports.layoutChoice.failed":
    "Falha ao salvar a numeração da biblioteca.",
  "settings.lifecycleExecutionReason.playbackHold":
    "Em espera: este título está sendo reproduzido em um servidor de mídia.",
  "settings.lifecycleExecutionReason.playbackUnknown":
    "Em espera: não foi possível perguntar a um servidor de mídia se algo está sendo reproduzido.",
  "settings.lifecycleExecutionReason.watchRecheckNewerPlay":
    "Em espera: o servidor de mídia mostra uma reprodução mais recente que o histórico salvo.",
  "settings.lifecycleExecutionReason.watchRecheckUncreditedPlay":
    "Em espera: o histórico do servidor de mídia mostra uma reprodução por uma conta que o histórico de exibição não conta.",
  "settings.lifecycleExecutionReason.watchRecheckUnavailable":
    "Em espera: o servidor de mídia não pôde confirmar o histórico de exibição antes de agir.",
  "settings.lifecycleExecutionReason.watchRecheckUnmapped":
    "Em espera: um servidor de mídia conectado não tem um item correspondente, então o histórico de exibição não pôde ser verificado antes de agir.",
  "error.reason.LIFECYCLE_RULE_ARMED_WITHOUT_MAX_TITLES_PER_RUN":
    "Esta regra exclui, mas não tem limite de títulos por execução, então suas ações não são executadas. Ela ainda avalia e gera prévias; defina um limite para permitir que ela aja.",
  "settings.lifecycleExecutionReason.watchRecheckNewerFavorite":
    "Retido: desde a última leitura dos favoritos, uma conta no servidor de mídia marcou como favorito este item, ou a série ou uma temporada dos episódios verificados.",
  "settings.lifecycleExecutionReason.ruleNotEligible":
    "Retido: antes de a ação ser executada, a regra foi desativada, colocada em simulação ou desarmada, ou sua trava de segurança foi fechada.",
  "settings.lifecycleExecutionReason.noMatchAtExecution":
    "Nenhuma ação executada: verificado novamente logo antes de agir, o título não corresponde mais à regra.",
  "settings.lifecycleExecutionReason.unknownAtExecution":
    "Retido: verificada novamente logo antes de agir, a regra não conseguiu decidir. Será verificado novamente na próxima execução.",
  "settings.lifecycleExecutionReason.activeAcquisition":
    "Retido: o título tem uma captura, download ou importação em andamento.",
  "settings.lifecycleExecutionReason.acquisitionUnknown":
    "Retido: o Scryer não conseguiu determinar se o título tem uma captura, download ou importação em andamento.",
  "settings.lifecycleExecutionReason.storageDeletionInProgress":
    "Retido: uma limpeza de espaço de armazenamento está excluindo arquivos. A ação aguarda até que ela termine.",
  "settings.lifecycleExecutionReason.actionNotFullySupported":
    "Retido: esta ação não pode ser executada neste sujeito, como uma ação de título inteiro em uma temporada ou episódio.",
  "settings.lifecycleExecutionReason.titleMissing":
    "O título não está mais na biblioteca, então nada foi feito.",
  "settings.lifecycleExecutionReason.locationOperationHold":
    "Retido: os arquivos do título estão sendo movidos ou renomeados. A ação é executada quando isso terminar.",
  "settings.lifecycleExecutionReason.passActionStepBudget":
    "Retido por uma execução anterior que tinha esgotado suas etapas de ação. As execuções não têm mais esse limite; a ação será executada na próxima execução.",
  "settings.lifecycleExecutionReason.passHighRiskStepBudget":
    "Retido: as exclusões falharam repetidamente nesta execução, então as exclusões restantes aguardam a próxima execução.",
  "settings.lifecycleExecutionReason.actionSucceeded": "A ação foi concluída.",
  "settings.lifecycleExecutionReason.alreadySatisfied":
    "Nada a alterar: o título já estava como a ação o deixaria.",
  "settings.lifecycleExecutionReason.retryPending":
    "A ação falhou por um motivo que pode ser passageiro. Ela será tentada novamente.",
  "settings.lifecycleExecutionReason.actionFailed":
    "A ação falhou e não será tentada novamente. O histórico de ações contém o erro.",
  "settings.lifecycleExecutionReason.leaseReclaimed":
    "A ação foi interrompida antes de terminar, por exemplo quando o Scryer foi reiniciado. Ela foi liberada para ser executada novamente.",
  "settings.lifecycleExecutionReason.ambiguousEpisodeFileCoverage":
    "Retido: alguns arquivos não podem ser associados aos episódios desta temporada ou episódio, então excluí-los não é seguro.",
  "settings.lifecycleExecutionReason.qualityProfileUnresolved":
    "Retido: o perfil de qualidade que esta regra define não corresponde mais a exatamente um perfil. Ele foi renomeado ou removido, ou dois perfis têm o mesmo nome.",
  "settings.lifecycleExecutionReason.actionsNotRunnable":
    "Retido: as ações decididas para este sujeito não podem ser executadas juntas, como adicionar e remover a mesma tag.",
  "settings.lifecycleExecutionReason.actionsChangedAtExecution":
    "Retido: verificada novamente logo antes de agir, a regra agora decide ações diferentes. A próxima avaliação substitui este candidato.",
  "settings.lifecycleExecutionReason.actionNotDeclared":
    "Retido: este candidato traz uma ação que o código atual da regra não declara mais, então ela nunca é executada.",
  "settings.lifecycleRuleMaxTitlesPerRun": "Títulos por execução",
  "settings.lifecycleRuleMaxTitlesPerRunHelp":
    "O máximo de títulos sobre os quais esta regra age em uma execução. Uma regra que exclui arquivos ou títulos precisa deste limite.",
  "settings.lifecycleRuleMaxTitlesPerRunNone": "Sem limite",
  "settings.lifecycleRuleLoadRefused":
    "Esta regra não pode ser executada da forma como está armazenada.",
  "settings.lifecycleSequenceStepMonitor": "Monitorar",
  "settings.lifecycleSequenceStepFetchSubtitles": "Obter legendas",
  "settings.lifecycleSequenceStepMoveToLibrary": "Mover para a biblioteca",
  "settings.lifecycleSequenceStepMoveToRoot": "Mover para a pasta raiz",
  "settings.notificationEvent.lifecycleRuleNotified":
    "Notificação de regra de ciclo de vida",
  "settings.lifecycleExecutionReason.tagNotDefined":
    "Retido: uma tag que esta regra grava não está mais definida em Configurações › Tags.",
  "settings.lifecycleExecutionReason.tagPatchConflict":
    "Retido: outra regra adicionaria uma tag que esta regra remove, ou removeria uma que ela adiciona.",
  "settings.lifecycleExecutionReason.monitoringConflict":
    "Retido: outra regra fez recentemente o oposto com o monitoramento deste título.",
  "settings.lifecycleExecutionReason.actionsConflict":
    "Retido: a regra decidiu ações que não podem ser executadas juntas, então nada foi aplicado.",
  "settings.lifecycleExecutionReason.moveLibraryUnresolved":
    "Retido: a biblioteca indicada nesta movimentação não corresponde mais a exatamente uma biblioteca.",
  "settings.lifecycleExecutionReason.moveLibraryFacetMismatch":
    "Retido: a biblioteca indicada nesta movimentação contém outro tipo de título.",
  "settings.lifecycleExecutionReason.moveRootNotInLibrary":
    "Retido: a pasta raiz indicada nesta movimentação não é uma raiz da biblioteca do título.",
  "settings.lifecycleExecutionReason.moveRefused":
    "Retido: a movimentação foi recusada ou seu plano ficou desatualizado. Os arquivos permanecem onde estão e a movimentação será tentada novamente.",
  "settings.lifecycleExecutionReason.qualityProfileGone":
    "Nenhuma ação executada: o perfil de qualidade para o qual isso foi decidido não pertence mais ao título. Ele foi removido ou desativado.",
  "settings.lifecycleExecutionCause.qualityProfilePartialDeleteUnsupported":
    "Os arquivos de uma temporada ou episódio não podem ser excluídos para um perfil de qualidade adicionado. Só os arquivos do título inteiro nesse perfil podem ser excluídos.",
  "settings.lifecycleExecutionCause.staleMovePlan":
    "O plano de movimentação mudou antes de poder começar. Ele será planejado novamente na próxima passagem.",
  "settings.lifecycleExecutionCause.blockedItems":
    "Alguns arquivos precisam de uma decisão antes de poderem ser movidos.",
  "settings.lifecycleExecutionCause.insufficientSpace":
    "O destino não tem espaço para estes arquivos.",
  "error.ruleActionRequired":
    "Defina pelo menos uma ação, como unmonitor, delete_files ou add_tags, para que esta regra possa fazer algo.",
  "error.ruleActionHeadFunction":
    "Uma ação não pode ser escrita como função. Escreva-a como regra.",
  "error.ruleMixesReportAndRequestHeads":
    "Uma regra decide solicitações de mídia ou relatórios de arquivo ruim, não ambos. Mova os heads de relatório (mark_bad, reject_report) para uma regra própria.",
  "error.ruleForeignDataReference":
    "Esta regra lê dados fora do seu próprio pacote. Use input.",
  "error.ruleWithTargetNotAllowed":
    'Esta regra não pode substituir {{path}} com "with". Sua decisão deve se basear no que o Scryer observou.',
  "error.ruleHeadDefinedAsFunction":
    "{{path}} tem um significado para o Scryer e não pode ser uma função. Escreva-o como regra.",
  "error.ruleQualityProfileUnknown":
    "Nenhum perfil de qualidade tem este nome, então a regra não pode aplicá-lo.",
  "error.ruleQualityProfileAmbiguous":
    "Mais de um perfil de qualidade tem este nome. Renomeie um para que a regra indique um único perfil.",
  "error.ruleAddedQualityProfileUnknown":
    "Nenhuma biblioteca à qual esta regra se aplica adiciona um perfil de qualidade com este nome, então a regra não pode desativá-lo.",
  "error.ruleAddedQualityProfileAmbiguous":
    "Uma biblioteca à qual esta regra se aplica adiciona mais de um perfil de qualidade com este nome. Renomeie um para que a regra indique um único perfil.",
  "error.ruleMonitorUnsupported":
    "Nenhuma biblioteca à qual esta regra se aplica aceita este tipo de monitoramento.",
  "error.ruleAudioLanguageUnknown":
    "O Scryer não conhece este idioma de áudio.",
  "error.lifecycleMaxTitlesPerRunRequiredNamed":
    "Defina os títulos por execução. Estas ações da regra precisam disso: {{actions}}.",
  "error.reason.LIFECYCLE_ACTION_HEAD_REQUIRED":
    "A regra não define nenhuma ação, então nunca poderia fazer nada.",
  "error.reason.LIFECYCLE_MOVE_LIBRARY_FACET_MISMATCH":
    "A biblioteca indicada nesta movimentação contém outro tipo de título que não o das bibliotecas da regra.",
  "error.reason.LIFECYCLE_MOVE_LIBRARY_NOT_FOUND":
    "A biblioteca indicada nesta movimentação não existe.",
  "error.reason.LIFECYCLE_MOVE_ROOT_NOT_FOUND":
    "A pasta raiz indicada nesta movimentação não é uma raiz de biblioteca configurada.",
  "error.reason.LIFECYCLE_PREVIEW_NO_DECISION":
    "A regra não deu a este sujeito nem uma decisão nem um erro.",
  "error.reason.LIFECYCLE_QUALITY_PROFILE_NOT_FOUND":
    "O perfil de qualidade que esta regra define não existe.",
  "error.reason.LIFECYCLE_RULE_MAX_TITLES_PER_RUN_INVALID":
    "Os títulos por execução devem ser pelo menos 1.",
  "error.reason.LIFECYCLE_RULE_MAX_TITLES_PER_RUN_REQUIRED":
    "Defina os títulos por execução: esta regra pode excluir.",
  "error.reason.LIFECYCLE_RULE_REVISION_CONFLICT":
    "Outro salvamento alterou esta regra primeiro. Nada foi salvo; recarregue a regra e tente novamente.",
  "error.reason.LIFECYCLE_RULE_ACTIONS_UNREADABLE":
    "Esta regra foi salva antes de as regras declararem suas próprias ações, então nunca é executada. Substitua o código dela para executá-la novamente.",
  "settings.refLifecycleFactsWatchedByAnyone":
    "Se alguém com conta em um servidor de mídia conectado reproduziu o item, vinculado ao Scryer ou não; não identifica ninguém",
  "settings.refLifecycleFactsLastWatchedByAnyoneAt":
    "Quando alguém com conta em um servidor de mídia conectado reproduziu o item pela última vez",
  "settings.refLifecycleFactsWatchedByAnyoneValue":
    "True quando qualquer conta em um servidor de mídia habilitado o reproduziu, esteja ou não vinculada a um usuário do Scryer; para temporadas e séries, qualquer episódio exibido conta. Desconhecido com o motivo audience_not_read até que uma sincronização nas últimas 48 horas tenha lido todas as contas de todas as conexões habilitadas, e com os motivos habituais sempre que os fatos de exibição forem desconhecidos.",
  "settings.refLifecycleFactsLastWatchedByAnyoneAtValue":
    "Carimbo de data/hora RFC3339 da reprodução mais recente por qualquer conta; ausente com o motivo never_watched quando ninguém o reproduziu, e desconhecido com o motivo play_time_missing (episode_play_time_missing para temporadas e séries) quando uma reprodução não tem horário registrado, ou audience_not_read quando nem todas as contas foram lidas",
  "settings.lifecyclePreviewFacts": "Fatos que a regra leu",
  "uiText.tables": "Tabelas",
  "uiText.table": "Tabela",
  "uiText.rows": "Linhas",
  "uiText.restoreWarnings": "Avisos da restauração",
  "uiText.libraryTitle": "Título da biblioteca",
  "uiText.sizeGiBOptional": "Tamanho (GiB, opcional)",
  "uiText.inputsChangedResultIsStale":
    "As entradas mudaram; o resultado está desatualizado.",
  "uiText.incompleteScoringPreview": "Prévia de pontuação incompleta",
  "uiText.thisResultIncludesEvaluationErrorsSoItCannotDetermineDownloadAdmission":
    "Este resultado inclui erros de avaliação, então não pode determinar a admissão do download.",
  "uiText.profile": "Perfil:",
  "uiText.context": "Contexto:",
  "uiText.tags": "Tags:",
  "uiText.evaluationErrors": "Erros de avaliação",
  "uiText.createAnIntegrationAPIKeyInWeaver":
    "Crie uma chave de API de integração no Weaver:",
  "uiText.openWeaverSecuritySettings":
    "abra as configurações de segurança do Weaver",
  "uiText.finishTheWeaverURLAboveToGenerateTheLink":
    "complete a URL do Weaver acima para gerar o link.",
  "uiText.discoveringProwlarrIndexers": "Descobrindo indexadores do Prowlarr…",
  "uiText.sponsor": "Patrocinar",
  "uiText.social": "Redes sociais",
  "uiText.kbps": "kbps",
  "uiText.forced": "[Forçada]",
  "uiText.default": "[Padrão]",
  "uiText.matchFilesToEpisodesOrSeriesMoviesFor":
    "Associar arquivos a episódios ou filmes da série para",
  "uiText.openDownloadClientsSettings":
    "Abrir configurações de Clientes de download",
  "uiText.thisDownloadContainsArchivesExtractThemBeforeMappingMediaFiles":
    "Este download contém arquivos compactados. Extraia-os antes de mapear os arquivos de mídia.",
  "uiText.extractArchivesPreview": "Extrair arquivos compactados e visualizar",
  "uiText.theVideoFilesInThisDownloadDoNotHaveARecognizedExtension":
    "Os arquivos de vídeo deste download não têm uma extensão reconhecida.",
  "uiText.queueing": "Enfileirando...",
  "uiText.more": "mais",
  "uiText.noSubs": "Sem legendas",
  "uiText.mON": "Monitor.",
  "uiText.oAuthApplications": "Aplicativos OAuth",
  "uiText.jellyfinPluginOAuth": "OAuth do plugin do Jellyfin",
  "uiText.createAStandaloneOAuthClientForTheJellyfinPluginThisDoesNotRequireAJellyfinMediaServerConnectionOrAccountLinking":
    "Crie um cliente OAuth independente para o plugin do Jellyfin. Isso não exige uma conexão com o servidor de mídia Jellyfin nem vinculação de contas.",
  "uiText.oAuthClient": "Cliente OAuth:",
  "uiText.automaticAccountLinking": "Vinculação automática de contas:",
  "uiText.accountLinkingCannotUseThisPublicURL":
    "A vinculação de contas não pode usar esta URL pública:",
  "uiText.thePluginStillSignsInItGrantsLibraryAccessOnlyUntilThisIsFixed":
    "O plugin ainda faz login; ele concede apenas acesso às bibliotecas até que isto seja corrigido.",
  "uiText.moreThanOneOAuthClientIsRegisteredAsTheJellyfinPluginDeleteAllButOneBeforeThePluginSignsIn":
    "Mais de um cliente OAuth está registrado como o plugin do Jellyfin. Exclua todos, exceto um, antes que o plugin faça login.",
  "uiText.thisClientHasNoCallbackURLRegisteredEditItToAddThePluginCallback":
    "Este cliente não tem URL de callback registrada. Edite-o para adicionar o callback do plugin.",
  "uiText.publicJellyfinBaseURL": "URL base pública do Jellyfin",
  "uiText.createJellyfinPluginClient": "Criar cliente do plugin do Jellyfin",
  "uiText.jellyfinPluginOAuthClientReconciliationPending":
    "Reconciliação do cliente OAuth do plugin do Jellyfin pendente",
  "uiText.retryClientList": "Tentar carregar a lista de clientes novamente",
  "uiText.managedApplications": "Aplicativos gerenciados",
  "uiText.managedByScryer": "Gerenciado pelo Scryer",
  "uiText.customApplications": "Aplicativos personalizados",
  "uiText.noCustomOAuthApplicationsAreRegistered":
    "Nenhum aplicativo OAuth personalizado está registrado.",
  "uiText.displayName": "Nome de exibição",
  "uiText.hTTPSCallbackURLs": "URLs de callback HTTPS",
  "uiText.oneExactHTTPSURLPerLine": "Uma URL HTTPS exata por linha.",
  "uiText.multiFactorAuthentication": "Autenticação multifator",
  "uiText.local": "· local",
  "uiText.theSelectedEmbyConnectUserMustBeALocalAdministratorForSetup":
    "O usuário do Emby Connect selecionado precisa ser um administrador local para a configuração.",
  "uiText.embyConnectUsernameOrEmail":
    "Nome de usuário ou e-mail do Emby Connect",
  "uiText.embyServer": "Servidor Emby",
  "uiText.remote": "· remoto",
  "uiText.allowUsersToSignInThroughEmbyConnect":
    "Permitir que os usuários façam login pelo Emby Connect",
  "uiText.testConnect": "Testar Connect",
  "uiText.defaultPermissions": "Permissões padrão",
  "uiText.allowed": "Permitido",
  "uiText.denied": "Negado",
  "uiText.aPIKeys": "Chaves de API",
  "uiText.copyThisKeyNow": "Copie esta chave agora",
  "uiText.forYourSecurityScryerWillNotDisplayItAgain":
    "Para sua segurança, o Scryer não a mostrará novamente.",
  "uiText.copyKey": "Copiar chave",
  "uiText.aPIKeyCreationIsDisabledByTheCurrentSecurityPolicy":
    "A criação de chaves de API está desativada pela política de segurança atual.",
  "uiText.loadingAPIKeys": "Carregando chaves de API…",
  "uiText.noAPIKeysYet": "Nenhuma chave de API ainda.",
  "uiText.expires": "Expira",
  "uiText.sponsorButton": "Botão Patrocinar",
  "uiText.showTheSponsorLinkInTheNavigationFooter":
    "Mostrar o link Patrocinar no rodapé da navegação.",
  "uiText.connectedApps": "Apps conectados",
  "uiText.oAuthIntegrationsAuthorizedToAccessScryerAsYou":
    "Integrações OAuth autorizadas a acessar o Scryer em seu nome.",
  "uiText.noConnectedApps": "Nenhum app conectado.",
  "uiText.authorized": "Autorizado:",
  "uiText.lastUsed": "Último uso:",
  "uiText.revoke": "Revogar",
  "uiText.linkEmbyAccount": "Vincular conta do Emby",
  "uiText.verifyAccountSecurity": "Verificar a segurança da conta",
  "uiText.verifyACurrentFactorBeforeManagingPasskeysTOTPOrRecoveryCodes":
    "Verifique um fator atual antes de gerenciar passkeys, TOTP ou códigos de recuperação.",
  "uiText.tOTPOrRecoveryCode": "TOTP ou código de recuperação",
  "uiText.verifyPassword": "Verificar senha",
  "uiText.verifyWithPasskey": "Verificar com passkey",
  "uiText.verifyCode": "Verificar código",
  "uiText.thisAccountHasNoAvailableReauthenticationFactorSignOutAndSignInAgainThenRetryTheAccountSecurityChange":
    "Esta conta não tem nenhum fator de reautenticação disponível. Saia e faça login novamente, depois tente outra vez a alteração de segurança da conta.",
  "uiText.managedByThePackAuthor": "Gerenciado pelo autor do pacote.",
  "uiText.toNotifyAMediaServerIeJellyfinFirstCreateA":
    "Para notificar um servidor de mídia (ex.: Jellyfin), primeiro crie uma",
  "uiText.mediaServerConnection": "conexão com servidor de mídia",
  "uiText.enterDetailsManually": "Inserir detalhes manualmente",
  "uiText.bundle": "Pacote",
  "uiText.filesystem": "Sistema de arquivos",
  "uiText.serviceHealth": "Integridade do serviço",
  "uiText.datastore": "Armazenamento de dados",
  "uiText.migration": "Migração",
  "uiText.indexerStatsLast24h": "Estatísticas de indexadores (últimas 24 h)",
  "uiText.countsCoverRequestsScryerSendsProwlarrChildCountsDoNotIncludeRequestsProwlarrMakesInternally":
    "As contagens abrangem as solicitações que o Scryer envia. As contagens dos filhos do Prowlarr não incluem as solicitações que o Prowlarr faz internamente.",
  "uiText.lastQuery": "Última consulta:",
  "uiText.observedCallsToday": "Chamadas observadas hoje:",
  "uiText.since": "(desde",
  "uiText.observedSince": "Observado desde",
  "uiText.searchRuns": "Execuções de busca:",
  "uiText.failed": "com falha)",
  "uiText.providerAPIUsage": "Uso da API do provedor:",
  "uiText.providerGrabUsage": "Uso de capturas do provedor:",
  "uiText.noIndexerActivityInTheLast24Hours":
    "Nenhuma atividade de indexador nas últimas 24 horas.",
  "uiText.eventsLoaded": "eventos carregados",
  "uiText.movie": "filme",
  "uiText.wantedItem": "Item desejado",
  "uiText.confirmItSYou": "Confirme que é você",
  "uiText.completeAnEnrolledAuthenticationFactorToFinishSigningIn":
    "Conclua um fator de autenticação cadastrado para terminar o login.",
  "uiText.useAnAuthenticatorOrRecoveryCodeInstead":
    "Usar um autenticador ou código de recuperação",
  "uiText.canTUseYourPasskeyContactAnAdministratorToRecoverYourAccount":
    "Não consegue usar sua passkey? Entre em contato com um administrador para recuperar sua conta.",
  "uiText.backToSignIn": "Voltar ao login",
  "uiText.protectYourAccountWithAPasskeyOrAnAuthenticatorApp":
    "Proteja sua conta com uma passkey ou um app autenticador.",
  "uiText.createAPasskey": "Criar uma passkey",
  "uiText.useAnAuthenticatorAppInstead": "Usar um app autenticador",
  "uiText.keepMeSignedIn": "Manter conectado",
  "uiText.signInWithEmby": "Entrar com o Emby",
  "uiText.completingAuthorization": "Concluindo a autorização…",
  "uiText.scopes": "Escopos",
  "uiText.libraryAccess": "Acesso às bibliotecas",
  "uiText.jellyfinAccountLinking": "Vinculação de conta do Jellyfin",
  "uiText.accountLinkingNotGrantedNoEligibleJellyfinConnection":
    "Vinculação de conta não concedida: nenhuma conexão elegível com o Jellyfin.",
  "uiText.retryValidation": "Repetir validação",
  "uiText.deny": "Negar",
  "uiText.isReadyToApply": "está pronto para ser aplicado.",
  "uiText.installedRulePacks": "Pacotes de regras instalados",
  "uiText.pack": "Pacote",
  "uiText.lastUpdated": "Última atualização",
  "uiText.autoUpdate": "Atualização automática",
  "uiText.available": "disponível",
  "uiText.updateFailed": "Falha na atualização",
  "uiText.check": "Verificar",
  "uiText.removedUpstream": "Removido na origem",
  "uiText.serviceIsRestarting": "O serviço está reiniciando…",
  "uiText.noArt": "Sem arte",
  "uiText.loadingView": "Carregando visualização…",
  "uiText.loadingLibrary": "Carregando biblioteca...",
  "uiText.checkingYourTitlesAndLibrarySetup":
    "Verificando seus títulos e a configuração da biblioteca.",
  "uiText.currentDownload": "Download atual:",
  "uiText.state": "Estado:",
  "uiText.pageNotFound": "Página não encontrada",
  "uiText.thePageYouRequestedDoesNotExist": "A página solicitada não existe.",
  "uiText.goToHome": "Ir para o início",
  "uiText.liveServiceOutput": "Saída do serviço ao vivo",
  "uiText.buffered": "em buffer",
  "uiText.line": "Linha",
  "uiText.shown": "exibidas ·",
  "uiText.matching": "correspondentes",
  "uiText.noLogsAvailableYet": "Nenhum log disponível ainda.",
  "uiText.thisLegacyTextLogLineHasNoJSONEventPayload":
    "Esta linha de log de texto legada não tem payload de evento JSON.",
  "uiText.aPIExplorerIsUnavailable": "O explorador de API está indisponível.",
  "uiText.home": "Início",
  "uiText.managedTRaSHGuides": "TRaSH Guides gerenciado",
  "uiText.scoreOnlyLocalePackFor": "pacote regional somente de pontuação para",
  "routeError.notFoundDetail":
    "A página que você procura não existe ou foi movida.",
  "routeError.requestFailed": "Falha na solicitação",
  "routeError.serverStatus": "O servidor retornou um erro ({{status}}).",
  "routeError.somethingWrong": "Algo deu errado",
  "routeError.unexpected": "Erro inesperado",
  "routeError.unknownDetail":
    "Ocorreu um erro desconhecido ao carregar esta página.",
  "auth.embyConnectMode": "Emby Connect",
  "rules.previewSavedSafety":
    "Apenas prévia de pontuação. Isto não salva esta regra, não admite um download nem cria histórico.",
  "rules.previewDraftSafety":
    "Apenas prévia de pontuação. Isto não salva este rascunho, não admite um download nem cria histórico.",
  "uiAttr.18_and_over": "18 anos ou mais",
  "uiAttr.My_Indexer": "Meu indexador",
  "uiAttr.Select_provider": "Selecionar provedor",
  "uiAttr.My_Download_Client": "Meu cliente de download",
  "uiAttr.Social_links": "Links de redes sociais",
  "uiAttr.Cancel_import": "Cancelar importação",
  "uiAttr.This_stops_the_queued_or_active_import_Source_files_are_preserved_and_only_temporary_import_output_is_removed":
    "Isso interrompe a importação na fila ou em andamento. Os arquivos de origem são preservados e apenas a saída temporária da importação é removida.",
  "uiAttr.Calendar_monitoring_filter": "Filtro de monitoramento do calendário",
  "uiAttr.Calendar_media_types": "Tipos de mídia do calendário",
  "uiAttr.Refresh_requests": "Atualizar solicitações",
  "uiAttr.Request_filters": "Filtros de solicitações",
  "uiAttr.Level": "Nível",
  "uiAttr.Filter_log_text": "Filtrar texto do log...",
  "uiAttr.App": "App",
  "uiAttr.Replace_in_progress_download": "Substituir o download em andamento?",
  "uiAttr.API_explorer": "Explorador de API",
  "uiAttr.Search_movies_shows_and_anime": "Buscar filmes, séries e anime",
  "uiAttr.Library_title": "Título da biblioteca",
  "uiAttr.Episode": "Episódio",
  "uiAttr.Unknown": "Desconhecido",
  "uiAttr.New_API_key": "Nova chave de API",
  "uiAttr.e_g_Home_automation": "ex.: Automação residencial",
  "uiAttr.Expires": "Expira",
  "uiAttr.Revoke_API_key": "Revogar chave de API?",
  "uiAttr.Copy_Jellyfin_plugin_callback_URL":
    "Copiar URL de callback do plugin do Jellyfin",
  "uiAttr.Example_integration": "Integração de exemplo",
  "uiAttr.Enabled": "Ativado",
  "uiAttr.Disabling_immediately_revokes_all_existing_grants_and_tokens_for_this_application":
    "Desativar revoga imediatamente todas as concessões e tokens existentes deste aplicativo.",
  "uiAttr.Delete_OAuth_application": "Excluir aplicativo OAuth?",
  "uiAttr.Deleting_this_application_immediately_revokes_its_existing_OAuth_grants_and_tokens_This_cannot_be_undone":
    "Excluir este aplicativo revoga imediatamente suas concessões e tokens OAuth existentes. Isso não pode ser desfeito.",
  "uiAttr.Copy_OAuth_client_ID": "Copiar ID do cliente OAuth",
  "uiAttr.Current_password": "Senha atual",
  "uiAttr.TOTP_or_recovery_code": "TOTP ou código de recuperação",
  "uiAttr.Restrict_API_keys_to_system_settings_users":
    "Restringir chaves de API a usuários com configurações do sistema",
  "uiAttr.Require_MFA_for_Emby_login": "Exigir MFA para login do Emby",
  "uiAttr.Show_Sponsor_button": "Mostrar botão Patrocinar",
  "uiAttr.Permissions": "Permissões",
  "uiAttr.Block_releases_over_100_GiB": "Bloquear lançamentos acima de 100 GiB",
  "uiAttr.My_Webhook": "Meu webhook",
  "uiAttr.Installed_rule_packs": "Pacotes de regras instalados",
  "uiAttr.Apply_rule_pack_update": "Aplicar atualização do pacote de regras",
  "uiAttr.Uninstall_rule_pack": "Desinstalar pacote de regras",
  "uiAttr.Select_a_server": "Selecione um servidor",
  "uiAttr.Preparing_authorization": "Preparando autorização",
  "uiAttr.Granted_scopes": "Escopos concedidos",
  "uiAttr.Authenticator_or_recovery_code":
    "Autenticador ou código de recuperação",
  "uiAttr.Enter_a_code_from_your_authenticator_app_or_a_recovery_code":
    "Digite um código do seu app autenticador ou um código de recuperação.",
  "catalog.summary.movie": "{{formattedCount}} título",
  "catalog.summary.movies": "{{formattedCount}} títulos",
  "catalog.summary.series": "{{formattedCount}} séries",
  "catalog.summary.anime": "{{formattedCount}} anime",
  "requests.queueTitle": "Fila de solicitações",
  "requests.myTitle": "Minhas solicitações",
  "requests.status.dismissed": "Dispensada",
  "label.movie": "Filme",
  "label.all": "Todos",
  "calendar.locale": "pt-BR",
  "calendar.today": "Hoje",
  "calendar.month": "Mês",
  "calendar.week": "Semana",
  "calendar.type.anime": "Anime",
  "calendar.type.movie": "Filme",
  "calendar.type.series": "Série",
  "calendar.seasonEpisode": "Temporada {{season}}, episódio {{episode}}",
  "calendar.episode": "Episódio {{episode}}",
  "calendar.library": "Biblioteca: {{library}}",
  "calendar.typeLabel": "Tipo: {{type}}",
  "calendar.notMonitored": "(Não monitorado)",
  "calendar.dateAtTime": "{{date}} às {{time}}",
  "oauth.ui.OAuth_application_updated": "Aplicativo OAuth atualizado.",
  "oauth.ui.OAuth_application_created": "Aplicativo OAuth criado.",
  "oauth.ui.Enter_a_valid_public_HTTPS_Jellyfin_base_URL":
    "Digite uma URL base pública HTTPS válida do Jellyfin.",
  "oauth.ui.Multiple_custom_OAuth_clients_use_this_exact_Jellyfin_callback_Remove_duplicates_before_continuing":
    "Vários clientes OAuth personalizados usam exatamente este callback do Jellyfin. Remova as duplicatas antes de continuar.",
  "oauth.ui.Jellyfin_plugin_OAuth_client_is_already_configured":
    "O cliente OAuth do plugin do Jellyfin já está configurado.",
  "oauth.ui.The_create_result_is_uncertain_Reloading_OAuth_applications_before_another_create_is_allowed":
    "O resultado da criação é incerto. Recarregando os aplicativos OAuth antes de permitir outra criação.",
  "oauth.ui.Jellyfin_plugin_OAuth_client_created":
    "Cliente OAuth do plugin do Jellyfin criado.",
  "oauth.ui.OAuth_application_deleted_and_its_grants_revoked":
    "Aplicativo OAuth excluído e suas concessões revogadas.",
  "oauth.ui.reconciling_the_created_client": "reconciliando o cliente criado",
  "oauth.ui.ambiguous_multiple_custom_clients_use_this_exact_callback_remove_duplicates_before_continuing":
    "ambíguo: vários clientes personalizados usam exatamente este callback; remova as duplicatas antes de continuar",
  "oauth.ui.not_configured_for_this_callback":
    "não configurado para este callback",
  "oauth.ui.ambiguous_more_than_one_eligible_Jellyfin_connection_matches_this_public_URL":
    "ambíguo: mais de uma conexão elegível com o Jellyfin corresponde a esta URL pública",
  "oauth.ui.connection_status_unavailable": "status da conexão indisponível",
  "oauth.ui.enter_a_public_HTTPS_URL_to_check_connection_binding":
    "digite uma URL HTTPS pública para verificar a associação da conexão",
  "oauth.ui.requires_exactly_one_enabled_Jellyfin_connection_with_linking_an_API_key_and_this_exact_public_URL":
    "exige exatamente uma conexão ativada com o Jellyfin com vinculação, uma chave de API e exatamente esta URL pública",
  "oauth.ui.Enter_a_public_HTTPS_URL_to_derive_the_exact_callback":
    "Digite uma URL HTTPS pública para derivar o callback exato.",
  "oauth.ui.Uses_Scryer_s_built_in_native_callback_policy":
    "Usa a política de callback nativa integrada do Scryer.",
  "oauth.ui.Register_an_application": "Registrar um aplicativo",
  "oauth.ui.Save_application": "Salvar aplicativo",
  "oauth.ui.Create_application": "Criar aplicativo",
  "oauth.ui.Delete_application": "Excluir aplicativo",
  "rules.template.freeleech-bonus.title": "Favorecer lançamentos freeleech",
  "rules.template.freeleech-bonus.description":
    "Adiciona 500 pontos a lançamentos freeleech de indexadores Torznab",
  "rules.template.halfleech-bonus.title": "Favorecer lançamentos half-leech",
  "rules.template.halfleech-bonus.description":
    "Adiciona 200 pontos a lançamentos half-leech (50% do download)",
  "rules.template.well-seeded-bonus.title":
    "Preferir torrents com bastantes seeders",
  "rules.template.well-seeded-bonus.description":
    "Favorece lançamentos com 10 ou mais seeders e penaliza os que têm menos de 3. As contagens são as que o indexador listou quando o lançamento foi encontrado ou capturado",
  "rules.template.block-exe-torrents.title": "Sem torrents .exe",
  "rules.template.block-exe-torrents.description":
    "Penaliza fortemente torrents cujo título cita uma extensão de arquivo executável",
  "rules.template.prefer-web-dl.title": "Preferir WEB-DL a WEBRip",
  "rules.template.prefer-web-dl.description":
    "Favorece lançamentos de origem WEB-DL em 100 pontos",
  "rules.template.prefer-hevc.title": "Preferir HEVC",
  "rules.template.prefer-hevc.description":
    "Favorece lançamentos HEVC em 100 pontos e penaliza x264 em 4K em 200",
  "rules.template.size-limits.title":
    "Preferir lançamentos compactos, penalizar os grandes demais",
  "rules.template.size-limits.description":
    "Favorece lançamentos abaixo de 5 GiB; aplica -10000 acima de 100 GiB",
  "rules.template.prefer-atmos-audio.title": "Preferir áudio Atmos",
  "rules.template.prefer-atmos-audio.description":
    "Adiciona um pequeno bônus para lançamentos Atmos e uma leve penalidade quando falta Atmos",
  "rules.template.release-group-scores.title": "Preferir grupos de lançamento",
  "rules.template.release-group-scores.description":
    "Favorece lançamentos dos grupos que você listar; use uma pontuação negativa para penalizá-los",
  "rules.template.block-old-releases.title":
    "Penalizar lançamentos com mais de 1 ano",
  "rules.template.block-old-releases.description":
    "Penaliza fortemente lançamentos que tinham mais de 365 dias quando foram encontrados ou capturados. A idade fica congelada na captura, então um arquivo nunca envelhece só por estar na biblioteca. Um lançamento cuja idade não é conhecida não é penalizado",
  "rules.template.block-obfuscated-retagged.title":
    "Penalizar lançamentos ofuscados ou renomeados",
  "rules.template.block-obfuscated-retagged.description":
    "Penaliza fortemente lançamentos com sinais normalizados de ofuscação ou de renomeação (retag)",
  "rules.template.block-hardcoded-subs.title": "Penalizar legendas embutidas",
  "rules.template.block-hardcoded-subs.description":
    "Penaliza fortemente lançamentos com legendas embutidas (gravadas na imagem)",
  "rules.category.All": "Todas",
  "rules.category.Torrent": "Torrent",
  "rules.category.Quality": "Qualidade",
  "rules.category.Size": "Tamanho",
  "rules.category.Audio": "Áudio",
  "rules.category.Groups": "Grupos",
  "rules.category.Penalties": "Penalidades",
  "jobs.builtin.LibraryScanMovies.name": "Verificação da biblioteca: Filmes",
  "jobs.builtin.LibraryScanMovies.description":
    "Verifica a biblioteca de filmes e importa arquivos de filmes ausentes.",
  "jobs.builtin.LibraryScanSeries.name": "Verificação da biblioteca: Séries",
  "jobs.builtin.LibraryScanSeries.description":
    "Verifica a biblioteca de séries e reconcilia os arquivos de episódios.",
  "jobs.builtin.LibraryScanAnime.name": "Verificação da biblioteca: Anime",
  "jobs.builtin.LibraryScanAnime.description":
    "Verifica a biblioteca de anime e reconcilia os arquivos de episódios.",
  "jobs.builtin.BackgroundLibraryRefreshMovies.name":
    "Atualização da biblioteca em segundo plano: Filmes",
  "jobs.builtin.BackgroundLibraryRefreshMovies.description":
    "Atualização leve da biblioteca de filmes para pastas ou arquivos recém-descobertos.",
  "jobs.builtin.BackgroundLibraryRefreshSeries.name":
    "Atualização da biblioteca em segundo plano: Séries",
  "jobs.builtin.BackgroundLibraryRefreshSeries.description":
    "Atualização leve de séries que descobre novas pastas e arquivos adicionados.",
  "jobs.builtin.BackgroundLibraryRefreshAnime.name":
    "Atualização da biblioteca em segundo plano: Anime",
  "jobs.builtin.BackgroundLibraryRefreshAnime.description":
    "Atualização leve de anime que descobre novas pastas e arquivos adicionados.",
  "jobs.builtin.ProwlarrSync.name": "Sincronização do Prowlarr",
  "jobs.builtin.ProwlarrSync.description":
    "Sincroniza as instâncias pai gerenciadas do Prowlarr ativadas e reconcilia os indexadores filhos.",
  "jobs.builtin.RssSync.name": "Sincronização RSS",
  "jobs.builtin.RssSync.description":
    "Obtém os feeds RSS dos indexadores ativados e avalia novos lançamentos.",
  "jobs.builtin.SubtitleSearch.name": "Busca de legendas",
  "jobs.builtin.SubtitleSearch.description":
    "Busca legendas ausentes para mídia monitorada.",
  "jobs.builtin.PluginRegistryRefresh.name":
    "Atualização do catálogo de plugins",
  "jobs.builtin.PluginRegistryRefresh.description":
    "Atualiza os metadados do catálogo de plugins instalado.",
  "jobs.builtin.Housekeeping.name": "Manutenção",
  "jobs.builtin.Housekeeping.description":
    "Limpa registros obsoletos e remove artefatos expirados.",
  "jobs.builtin.HealthChecks.name": "Verificações de integridade",
  "jobs.builtin.HealthChecks.description":
    "Executa as verificações de integridade do sistema configuradas.",
  "jobs.builtin.AutoBackup.name": "Backup automático",
  "jobs.builtin.AutoBackup.description":
    "Cria um snapshot de backup diário e mantém os backups automáticos bem-sucedidos mais recentes.",
  "jobs.builtin.PendingReleaseProcessing.name":
    "Processamento de lançamentos pendentes",
  "jobs.builtin.PendingReleaseProcessing.description":
    "Tarefa de compatibilidade; os lançamentos pendentes são reavaliados durante a sincronização RSS.",
  "jobs.builtin.StagedNzbPrune.name": "Limpeza de NZBs preparados",
  "jobs.builtin.StagedNzbPrune.description":
    "Remove artefatos de NZB preparados expirados.",
  "jobs.builtin.FullHashBackfill.name": "Preenchimento de hashes completos",
  "jobs.builtin.FullHashBackfill.description":
    "Calcula lentamente os hashes de conteúdo de arquivo completo ausentes, para que a detecção de duplicatas e a verificação de movimentações tenham com o que comparar.",
  "jobs.builtin.DiscoverySync.name": "Sincronização da descoberta",
  "jobs.builtin.DiscoverySync.description":
    "Avalia a atualidade da descoberta local e atualiza os snapshots de descoberta do SMG.",
  "jobs.builtin.ArtworkEncoding.name": "Codificação de artes",
  "jobs.builtin.ArtworkEncoding.description":
    "Codifica as artes pendentes durante a noite; Executar agora ignora a janela noturna.",
  "jobs.builtin.TitleImageCacheRefresh.name":
    "Atualização do cache de imagens de títulos",
  "jobs.builtin.TitleImageCacheRefresh.description":
    "Atualiza as URLs de artes remotas a partir do SMG e reconstrói as imagens de títulos processadas localmente.",
  "jobs.builtin.TitleDeletion.name": "Exclusão de títulos",
  "jobs.builtin.TitleDeletion.description":
    "Exclui os títulos selecionados do catálogo.",
  "jobs.builtin.LibraryDeletion.name": "Exclusão de biblioteca",
  "jobs.builtin.LibraryDeletion.description":
    "Exclui uma biblioteca e remove seus títulos do catálogo, mantendo os arquivos em disco.",
  "jobs.builtin.TitleRename.name": "Renomeação de títulos",
  "jobs.builtin.TitleRename.description":
    "Renomeia os arquivos dos títulos selecionados.",
  "jobs.builtin.MediaFileRescore.name": "Atualizar pontuações de arquivos",
  "jobs.builtin.MediaFileRescore.description":
    "Avalia os arquivos selecionados com as regras de pontuação atuais.",
  "jobs.builtin.MediaFileDeletion.name": "Exclusão de arquivo de mídia",
  "jobs.builtin.MediaFileDeletion.description":
    "Exclui um arquivo de mídia do disco e do catálogo.",
  "jobs.builtin.RecycleBinRestore.name": "Restauração da lixeira",
  "jobs.builtin.RecycleBinRestore.description":
    "Restaura um arquivo da lixeira para a sua biblioteca.",
  "jobs.builtin.RecycleBinPurge.name": "Limpeza da lixeira",
  "jobs.builtin.RecycleBinPurge.description":
    "Exclui permanentemente os arquivos selecionados da lixeira.",
  "jobs.builtin.AcquisitionSearch.name": "Busca de aquisição",
  "jobs.builtin.AcquisitionSearch.description":
    "Busca de aquisição interativa nos escopos de desejados/upgrade selecionados.",
  "jobs.builtin.ReleaseGrab.name": "Captura de lançamento",
  "jobs.builtin.ReleaseGrab.description":
    "Entrega em segundo plano um lançamento escolhido pelo operador a um cliente de download.",
  "jobs.builtin.ApplicationUpgrade.name": "Atualização do aplicativo",
  "jobs.builtin.ApplicationUpgrade.description":
    "Baixa, verifica e aplica uma atualização assinada do aplicativo.",
  "jobs.builtin.LifecycleRuleEvaluation.name":
    "Avaliação de regras de ciclo de vida",
  "jobs.builtin.LifecycleRuleEvaluation.description":
    "Inicia e expira as concessões de solicitação conforme o agendamento. Cada regra de ciclo de vida é avaliada no seu próprio agendamento; executar isto agora avalia todas as regras ativadas e nunca executa uma ação.",
  "jobs.builtin.MediaServerSignalSync.name":
    "Sincronização de sinais do servidor de mídia",
  "jobs.builtin.MediaServerSignalSync.description":
    "Lê o estado de reprodução das contas vinculadas verificadas nas conexões ativadas com servidores de mídia e o armazena como sinais de reprodução normalizados.",
  "jobs.builtin.ListSync.name": "Sincronização de listas",
  "jobs.builtin.ListSync.description":
    "Lê as inscrições de listas pendentes e depois adiciona, solicita ou registra seus títulos de acordo com as configurações de cada lista.",
  "jobs.builtin.LocationOperation.name": "Operação de local",
  "jobs.builtin.LocationOperation.description":
    "Move o conteúdo e o posicionamento no catálogo de títulos entre raízes ou bibliotecas.",
  "jobs.builtin.ExternalRuleImport.name": "Importação de regras externas",
  "jobs.builtin.ExternalRuleImport.description":
    "Importa formatos personalizados do Sonarr ou Radarr, ou grupos de regras do Maintainerr, como regras desativadas.",
  "jobs.builtin.DownloadImport.name": "Importação de download",
  "jobs.builtin.DownloadImport.description":
    "Importa um download concluído para a biblioteca.",
  "jobs.builtin.ManualImport.name": "Importação manual",
  "jobs.builtin.ManualImport.description":
    "Importa os arquivos escolhidos na importação manual.",
  "jobs.builtin.WantedWalk.name": "Varredura de procurados",
  "jobs.builtin.WantedWalk.description":
    "Busca nos indexadores os itens procurados que estão na vez.",
  "jobs.builtin.PosterOverlayReconcile.name":
    "Passada de sobreposições de pôsteres",
  "jobs.builtin.PosterOverlayReconcile.description":
    "Atualiza cada sobreposição de pôster conforme seu título e sua biblioteca.",
  "jobs.builtin.MediaServerPlaybackReconcile.name":
    "Conciliação de reprodução com servidores de mídia",
  "jobs.builtin.MediaServerPlaybackReconcile.description":
    "Associa títulos e episódios da biblioteca aos itens de cada servidor de mídia.",
  "jobs.builtin.TitleHydration.name": "Atualização de metadados dos títulos",
  "jobs.builtin.TitleHydration.description":
    "Busca metadados dos títulos cuja atualização está pendente.",
  "jobs.builtin.BackupRestore.name": "Restauração de backup",
  "jobs.builtin.BackupRestore.description":
    "Verifica um backup enviado ou o prepara para substituir os dados desta instância na próxima reinicialização.",
  "jobs.builtin.InteractiveReleaseSearch.name": "Busca interativa",
  "jobs.builtin.InteractiveReleaseSearch.description":
    "Busca nos indexadores lançamentos de um título ou de uma consulta digitada.",
  "jobs.builtin.ExternalImportWarmup.name": "Leitura da origem da importação",
  "jobs.builtin.ExternalImportWarmup.description":
    "Lê títulos e configurações do Sonarr, Radarr ou Prowlarr antes de uma importação.",
  "jobs.builtin.Transcode.name": "Transcodificação",
  "jobs.builtin.Transcode.description":
    "Recodifica um arquivo de mídia com um perfil de transcodificação.",
  "jobs.builtin.CustomJob.name": "Tarefa personalizada",
  "jobs.builtin.CustomJob.description":
    "Executa um script definido pelo usuário no seu próprio agendamento.",
  "jobs.builtinText.Manual_only": "Somente manual",
  "jobs.builtinText.Every_2_hours": "A cada 2 horas",
  "jobs.builtinText.Every_6_hours": "A cada 6 horas",
  "jobs.builtinText.Every_8_hours": "A cada 8 horas",
  "jobs.builtinText.Every_12_hours": "A cada 12 horas",
  "jobs.builtinText.Every_24_hours": "A cada 24 horas",
  "jobs.builtinText.Every_15_minutes": "A cada 15 minutos",
  "jobs.builtinText.Every_hour": "A cada hora",
  "jobs.builtinText.Daily_at_configured_local_time":
    "Diariamente no horário local configurado",
  "jobs.builtinText.Dynamic_discovery_evaluator_with_daily_backstop":
    "Avaliador dinâmico da descoberta com execução diária de segurança",
  "jobs.builtinText.Every_30_minutes_02_00_06_00_host_local_time":
    "A cada 30 minutos, das 02:00 às 06:00 no horário local do host",
  "jobs.builtinText.Re_evaluated_during_RSS_sync":
    "Reavaliado durante a sincronização RSS",
  "jobs.builtinText.Scheduler_paced_per_indexer_15_minute_target":
    "Ritmo do agendador por indexador (meta de 15 minutos)",
  "jobs.builtinText.Based_on_subtitle_settings_interval":
    "Com base no intervalo das configurações de legendas",
  "jobs.builtinText.Encode_pending_artwork_Run_now_overrides_the_nightly_window_Waiting_for_pending_artwork":
    "Codifica as artes pendentes. Executar agora ignora a janela noturna. Aguardando artes pendentes.",
  "providerConfig.Known_provider": "Provedor conhecido",
  "providerConfig.Base_URL": "URL base",
  "providerConfig.API_Key": "Chave de API",
  "providerConfig.API_key": "Chave de API",
  "providerConfig.API_Path": "Caminho da API",
  "providerConfig.API_path": "Caminho da API",
  "providerConfig.Host": "Host",
  "providerConfig.Hostname": "Nome do host",
  "providerConfig.Port": "Porta",
  "providerConfig.Username": "Nome de usuário",
  "providerConfig.Password": "Senha",
  "providerConfig.Category": "Categoria",
  "providerConfig.Categories": "Categorias",
  "providerConfig.Tags": "Tags",
  "providerConfig.Priority": "Prioridade",
  "providerConfig.Default": "Padrão",
  "providerConfig.Custom": "Personalizado",
  "providerConfig.None": "Nenhum",
  "providerConfig.Timeout": "Tempo limite",
  "providerConfig.Request_timeout": "Tempo limite da solicitação",
  "providerConfig.Use_SSL": "Usar SSL",
  "providerConfig.Verify_SSL": "Verificar SSL",
  "providerConfig.Verify_SSL_certificate": "Verificar certificado SSL",
  "providerConfig.URL_Base": "Base da URL",
  "providerConfig.URL_base": "Base da URL",
  "providerConfig.URL_Path": "Caminho da URL",
  "providerConfig.Download_directory": "Diretório de download",
  "providerConfig.Completed_directory": "Diretório de concluídos",
  "providerConfig.Polling_interval": "Intervalo de consulta",
  "providerConfig.Rate_limit": "Limite de taxa",
  "providerConfig.Search_limit": "Limite de busca",
  "providerConfig.Page_size": "Tamanho da página",
  "providerConfig.Proxy": "Proxy",
  "providerConfig.Enable_RSS": "Ativar RSS",
  "providerConfig.Enable_search": "Ativar busca",
  "providerConfig.Seed_ratio": "Proporção de seed",
  "providerConfig.Seed_time": "Tempo de seed",
  "providerConfig.Minimum_seeders": "Mínimo de seeders",
  "providerConfig.about": "Sobre {{label}}",
  "providerConfig.browse": "Procurar {{label}}",
  "providerConfig.select": "Selecionar {{label}}",
  "jobs.artworkWindow":
    "Diariamente das {{start}} às {{end}} no horário local do host; agora no host: {{clock}}",
  "uiAttr.Replace_download": "Substituir download",
  "uiAttr.Keep_current": "Manter o atual",
  "uiAttr.Revoke_key": "Revogar chave",
  "uiAttr.Cancel": "Cancelar",
  "uiAttr.All": "Todos",
  "uiAttr.Global": "Global",
  "uiAttr.Apply_update": "Aplicar atualização",
  "uiAttr.Uninstall": "Desinstalar",
  "uiAttr.Back": "Voltar",
  "permissions.MANAGE_USERS": "Gerenciar usuários",
  "permissions.MANAGE_PERMISSIONS": "Gerenciar permissões",
  "permissions.MANAGE_SYSTEM_SETTINGS": "Gerenciar configurações do sistema",
  "permissions.MANAGE_CATALOG_SETTINGS": "Gerenciar configurações do catálogo",
  "permissions.MANAGE_LISTS": "Gerenciar listas",
  "permissions.VIEW": "Visualizar",
  "permissions.MANAGE_TITLES": "Gerenciar títulos",
  "permissions.RESOLVE_IMPORTS": "Resolver importações",
  "permissions.MANAGE_LIBRARY": "Gerenciar biblioteca",
  "permissions.REQUEST": "Solicitar",
  "permissions.AUTO_APPROVE_REQUESTS": "Aprovar solicitações automaticamente",
  "permissions.MANAGE_SUBTITLES": "Gerenciar legendas",
  "permissions.selectAll": "Selecionar tudo",
  "permissions.unselectAll": "Desmarcar tudo",
  "permissions.facet.MOVIE": "Filme",
  "permissions.facet.SERIES": "Série",
  "permissions.facet.ANIME": "Anime",
  "apiKeys.ui.Revoked": "Revogada",
  "apiKeys.ui.Expired": "Expirada",
  "apiKeys.ui.Policy_disabled": "Desativada pela política",
  "apiKeys.ui.Active": "Ativa",
  "apiKeys.ui.Enter_a_name_for_this_API_key":
    "Digite um nome para esta chave de API.",
  "apiKeys.ui.API_key_copied": "Chave de API copiada",
  "apiKeys.ui.Copy_API_key": "Copiar chave de API",
  "apiKeys.ui.30_days": "30 dias",
  "apiKeys.ui.90_days": "90 dias",
  "apiKeys.ui.1_year": "1 ano",
  "apiKeys.ui.Never": "Nunca",
  "apiKeys.ui.Creating": "Criando…",
  "apiKeys.ui.Create_API_key": "Criar chave de API",
  "apiKeys.ui.Revoking": "Revogando…",
  "apiKeys.ui.Revoke": "Revogar",
  "jobs.artworkWait.nightly":
    "Codifica as artes pendentes. Executar agora ignora a janela noturna. Aguardando a janela noturna.",
  "jobs.artworkWait.scan":
    "Codifica as artes pendentes. Executar agora ignora a janela noturna. Aguardando as verificações da biblioteca.",
  "auth.mfaVerify": "Verificar",
  "auth.mfaVerifying": "Verificando",
  "oauth.authorizeClient": "Autorizar {{name}}",
  "oauth.authorizeIntegration": "Autorizar integração",
  "oauth.ui.ready": "pronto",
  "oauth.ui.exactCallback": "Callback exato: {{url}}",
  "oauth.ui.editApplication": "Editar {{name}}",
  "apiKeys.ui.Action": "Ação",
  "apiKeys.ui.Managed": "Gerenciada",
  "apiKeys.ui.Actor": "Autor",
  "apiKeys.ui.Created": "Criada",
  "apiKeys.ui.Last_used": "Último uso",
  "apiKeys.ui.revokeDescription":
    "“{{label}}” deixará de funcionar imediatamente. Isso não pode ser desfeito.",
  "routeError.serverStatusText":
    "O servidor retornou um erro ({{status}} {{statusText}}).",
  "routeError.technicalDetails": "Detalhes técnicos",
  "routeError.retry": "Tentar novamente",
  "mediaFile.bitDepthValue": "{{depth}} bits",
  "setup.sourceImportProgress": "Importando fontes",
  "setup.sourceImportInvalidRequest":
    "Uma fonte selecionada não está disponível. Atualize a descoberta de fontes e selecione-a novamente.",
  "setup.sourceImportSelectionChanged":
    "As seleções de fontes enviadas são fixas. Tente novamente as fontes com falha no Resumo.",
  "setup.sourceImportNotOwned":
    "Esta importação de fontes não está disponível para sua conta.",
  "setup.sourceImportQueueFull":
    "A capacidade de importação de fontes está cheia. Tente novamente quando outra importação terminar.",
  "setup.sourceImportActive":
    "Esta importação de fontes ainda está em andamento.",
  "setup.sourceImportNotRetryable":
    "Somente fontes com falha ou interrompidas podem ser repetidas ou ignoradas.",
  "setup.sourceImportUnresolved":
    "Tente novamente ou ignore explicitamente as fontes pendentes antes de concluir a configuração.",
  "setup.sourceImportCredentialRequired":
    "Informe a credencial da fonte antes de continuar.",
  "setup.sourceImportConfigConflict":
    "A configuração reservada mudou. Revise a fonte antes de tentar novamente.",
  "setup.sourceImportSourceNotReady":
    "Aguarde a conclusão da descoberta de fontes antes de continuar.",
  "setup.sourceImportResume": "Reconectar ao progresso",
  "setup.sourceImportLoading": "Carregando o progresso da importação de fontes",
  "setup.sourceImportCredential": "Credencial corrigida para {{name}}",
  "setup.sourceImportRetry": "Tentar novamente fontes com falha",
  "setup.sourceImportSkip": "Ignorar esta fonte",
  "setup.sourceImportItemFailed":
    "Verifique a conexão e as credenciais e depois tente novamente ou ignore.",
  "setup.sourceImportState.queued": "Na fila",
  "setup.sourceImportState.installing": "Instalando provedor",
  "setup.sourceImportState.checking": "Verificando conexão",
  "setup.sourceImportState.saving": "Salvando configuração",
  "setup.sourceImportState.succeeded": "Importada",
  "setup.sourceImportState.failed": "Falhou",
  "setup.sourceImportState.interrupted": "Interrompida",
  "setup.sourceImportState.skipped": "Ignorada",
  "setup.fetchingMonitoredStatus": "Obtendo o status de monitoramento…",
  "setup.fetchingMonitoredStatusDetail":
    "Obtendo em segundo plano o estado de monitoramento de cada título a partir das suas instâncias.",
  "setup.monitoredStatusSynced": "Status de monitoramento sincronizado",
  "setup.monitoredStatusSyncedDetail":
    "O estado de monitoramento de cada título foi obtido das suas instâncias.",
  "setup.importGateHint":
    "A importação só pode ser concluída após a sincronização do status de monitoramento.",
  "setup.importGateDoneHint": "Pronto — você já pode concluir a importação.",
  "setup.titlesFetched": "{{fetched}} / {{total}} títulos",
  "setup.importWarmupFailedTitle":
    "Falha na sincronização do status de monitoramento",
  "setup.importWarmupFailedDetail":
    "O Scryer não conseguiu terminar de obter o estado de monitoramento das suas instâncias. Verifique as conexões e tente novamente.",
  "setup.importWarmupRetrying": "Reiniciando a sincronização…",
  "setup.importWarmupSessionExpiredTitle": "A preparação da importação expirou",
  "setup.importWarmupSessionExpired":
    "A preparação da sua importação não está mais disponível — o Scryer pode ter sido reiniciado ou ficou ocioso por tempo demais. Reconecte-se às suas instâncias para iniciar uma nova importação.",
  "setup.importReconnect": "Reconectar",
  "setup.applyingImport": "Aplicando a importação…",
  "setup.applyingImportDetail":
    "Gravando o estado de monitoramento importado nas suas bibliotecas. Isso continua em execução se você sair da página.",
  "setup.importApplied": "Importação aplicada",
  "setup.importAppliedDetail":
    "O estado de monitoramento de cada título importado foi gravado nas suas bibliotecas.",
  "setup.importFinalizeFailedTitle": "Falha ao concluir a importação",
  "setup.importFileEvidence":
    "O {{source}} forneceu detalhes de lançamento para {{direct}} arquivos diretamente e para mais {{history}} usando o histórico de downloads.",
  "setup.importFileEvidencePartial":
    "Não foi possível ler alguns detalhes de arquivos ou o histórico de downloads. A verificação usará os detalhes de lançamento disponíveis.",
  "settings.libraryScanArrEvidence":
    "Os detalhes de lançamento vieram de arquivos do Arr para {{direct}} arquivos e do histórico vinculado para mais {{history}}. Conflitos ignorados: {{conflicts}}.",
  "setup.titlesApplied": "{{applied}} / {{total}} títulos",
  "setup.importUnmappedRootsNotice":
    "Algumas pastas de origem detectadas ainda precisam de uma biblioteca. Volte à etapa Bibliotecas para mapeá-las antes de concluir.",
  "qualityProfile.decisionOrder": "Ordem de decisão",
  "qualityProfile.decisionOrderInfo":
    "Quando dois lançamentos atendem a este perfil, o Scryer verifica estas etapas de cima para baixo. Decide a primeira etapa que os diferencia. A pontuação sempre decide por último.",
  "qualityProfile.decisionGateQualityTier": "Nível de qualidade",
  "qualityProfile.decisionGateQualityTierDescription":
    "Vence o lançamento no nível posicionado mais alto na preferência de qualidade deste perfil.",
  "qualityProfile.decisionGateRevision": "PROPER/REPACK",
  "qualityProfile.decisionGateRevisionDescription":
    "No mesmo nível e grupo de lançamento, vence um PROPER ou REPACK mais recente.",
  "qualityProfile.decisionGatePreferredLanguage": "Idioma preferido",
  "qualityProfile.decisionGatePreferredLanguageDescription":
    "Vence o lançamento cujo áudio está mais alto nos idiomas de áudio preferidos da biblioteca.",
  "qualityProfile.decisionGateOptionalLanguages": "Idiomas opcionais",
  "qualityProfile.decisionGateOptionalLanguagesDescription":
    "Vence o lançamento que traz mais idiomas de áudio opcionais da biblioteca.",
  "qualityProfile.decisionGateUnknown": "Etapa desconhecida ({{value}})",
  "qualityProfile.decisionGateUnknownDescription":
    "Esta versão do aplicativo web não reconhece esta etapa. Ela permanece no lugar.",
  "qualityProfile.decisionGateScore": "Pontuação",
  "qualityProfile.decisionGateScoreDescription":
    "Vence a maior pontuação. A pontuação é sempre a última etapa.",
  "qualityProfile.decisionScoreLocked": "Sempre por último",
  "qualityProfile.decisionStepRemove": "Remover {{value}} da ordem de decisão",
  "qualityProfile.decisionStepAdd": "Adicionar {{value}} à ordem de decisão",
  "qualityProfile.decisionAvailableSteps": "Etapas não usadas",
  "qualityProfile.decisionAllStepsInUse": "Todas as etapas estão em uso.",
  "qualityProfile.decisionWarningTierAbsent":
    "Sem a etapa de nível de qualidade, um lançamento de nível inferior pode substituir um arquivo de nível superior, e o nível de corte não se aplica. Só a pontuação de corte interrompe a busca por atualizações; sem ela, o perfil fica satisfeito assim que tem um arquivo.",
  "qualityProfile.decisionNoteTierBelowLanguage":
    "Uma etapa de idioma vem antes do nível de qualidade, então um lançamento de nível inferior em um idioma preferido pode substituir um arquivo de nível superior.",
  "qualityProfile.decisionNoteRevisionAbsent":
    "Sem a etapa PROPER/REPACK, lançamentos PROPER e REPACK não recebem preferência automática. Regras de pontuação ainda podem recompensá-los.",
  "qualityProfile.decisionNoteLanguageGates":
    "As etapas de idioma só têm efeito quando a biblioteca tem idiomas de áudio preferidos ou opcionais definidos.",
  "qualityProfile.cutoffTierNotApplicable":
    "Não se aplica sem a etapa de nível de qualidade na ordem de decisão.",
  "error.reason.INTERFACE_QUALITY_PROFILE_DECISION_PIPELINE_DUPLICATE_GATE":
    "Cada etapa só pode aparecer uma vez na ordem de decisão de um perfil de qualidade.",
  "qualityProfile.qualityPreferenceHelp":
    "Maior preferência primeiro. Os lançamentos são comparados por esta ordem na etapa de nível de qualidade da ordem de decisão. Novos níveis são adicionados com a menor preferência.",
  "qualityProfile.moveQualityTierUp": "Mover {{value}} para cima",
  "qualityProfile.moveQualityTierDown": "Mover {{value}} para baixo",
  "qualityProfile.dragQualityTier": "Arraste para reordenar {{value}}",
  "qualityProfile.decidedBy": "Decidido por: {{step}}",
  "qualityProfile.cutoffScore": "Pontuação de corte",
  "qualityProfile.cutoffScoreInfo":
    "Quando o arquivo no disco atinge esta pontuação, o perfil para de procurar atualizações. Deixe vazio para não usar pontuação de corte.",
  "qualityProfile.cutoffScorePlaceholder": "Sem pontuação de corte",
  "qualityProfile.decisionStepDrag": "Arraste para reordenar {{value}}",
  "qualityProfile.decisionStepMoveUp": "Mover {{value}} para cima",
  "qualityProfile.decisionStepMoveDown": "Mover {{value}} para baixo",
  "ruleOutput.lifecycle.add_tags": "Adicionar tags",
  "ruleOutput.lifecycle.remove_tags": "Remover tags",
  "ruleOutput.lifecycle.set_quality_profile": "Alterar perfil de qualidade",
  "ruleOutput.lifecycle.monitor": "Monitorar",
  "ruleOutput.lifecycle.search": "Buscar",
  "ruleOutput.lifecycle.fetch_subtitles": "Obter legendas",
  "ruleOutput.lifecycle.move_to_library": "Mover para a biblioteca",
  "ruleOutput.lifecycle.move_to_root": "Mover para a pasta raiz",
  "ruleOutput.lifecycle.unmonitor": "Deixar de monitorar",
  "ruleOutput.lifecycle.delete_files": "Excluir arquivos",
  "ruleOutput.lifecycle.delete_title": "Excluir título e arquivos",
  "ruleOutput.lifecycle.notify": "Notificar",
  "ruleOutput.lifecycle.monitor_season": "Monitorar temporada",
  "ruleOutput.lifecycle.fetch_season_subtitles": "Obter legendas da temporada",
  "ruleOutput.lifecycle.unmonitor_season": "Deixar de monitorar temporada",
  "ruleOutput.lifecycle.delete_season_files": "Excluir arquivos da temporada",
  "ruleOutput.lifecycle.notify_season": "Notificar sobre a temporada",
  "ruleOutput.lifecycle.monitor_episode": "Monitorar episódio",
  "ruleOutput.lifecycle.fetch_episode_subtitles": "Obter legendas do episódio",
  "ruleOutput.lifecycle.unmonitor_episode": "Deixar de monitorar episódio",
  "ruleOutput.lifecycle.delete_episode_files": "Excluir arquivos do episódio",
  "ruleOutput.lifecycle.notify_episode": "Notificar sobre o episódio",
  "ruleSubject.lifecycle.title": "Título",
  "ruleSubject.lifecycle.season": "Temporada",
  "ruleSubject.lifecycle.episode": "Episódio",
  "ruleOutput.lifecycle.notify.placeholder": "Texto da notificação",
  "ruleOutput.request.approve": "Aprovar",
  "ruleOutput.request.deny": "Negar",
  "ruleOutput.request.manual": "Reter para revisão",
  "ruleOutput.request.set_quality_profile": "Perfil de qualidade",
  "ruleOutput.request.set_lease_days": "Concessão",
  "ruleOutput.request.set_lease_days.placeholder":
    "Dias, ou 0 para manter para sempre",
  "ruleOutput.request.set_monitor": "Monitoramento",
  "ruleOutput.request.set_monitor_seasons": "Temporadas monitoradas",
  "ruleOutput.request.set_monitor_seasons.placeholder":
    "Números das temporadas, separados por vírgulas",
  "ruleOutput.request.set_required_audio_languages":
    "Idiomas de áudio obrigatórios",
  "ruleOutput.request.set_preferred_audio_languages":
    "Idiomas de áudio preferidos",
  "ruleOutput.request.disable_quality_profiles":
    "Desativar perfis de qualidade",
  "ruleOutput.request.add_tags": "Adicionar tags",
  "ruleOutput.request.notify": "Notificar",
  "ruleOutput.request.mark_bad": "Marcar arquivo como ruim",
  "ruleOutput.request.reject_report": "Rejeitar relatório",
  "ruleOutput.request.notify.placeholder": "Texto da notificação",
  "ruleOutput.request.reasons": "Códigos de motivo",
  "ruleOutput.request.reasons.placeholder": "Um código de motivo por linha",
  "settings.proxyReachThrough": "Acessar por meio de",
  "settings.proxyReachThroughHelp":
    "O Scryer envia suas solicitações a este solucionador pelo proxy de transporte ou túnel escolhido. Direto acessa o solucionador pela própria rede do Scryer.",
  "error.reason.INTEGRATION_PROXY_REACH_THROUGH_IS_SOLVER":
    "Um solucionador de desafios não pode ser acessado por meio de outro solucionador de desafios.",
  "error.reason.INTEGRATION_PROXY_REACH_THROUGH_SELF":
    "Um solucionador de desafios não pode ser acessado por meio de si mesmo.",
  "error.reason.INTEGRATION_PROXY_REACH_THROUGH_NOT_FOUND":
    "O proxy ou túnel para acessar o solucionador não foi encontrado.",
  "error.reason.INTEGRATION_PROXY_REACH_THROUGH_DISABLED":
    "O proxy ou túnel para acessar o solucionador está desativado.",
  "error.reason.INTEGRATION_PROXY_REACH_THROUGH_REQUIRES_SOLVER":
    "Somente um solucionador de desafios pode ser acessado por meio de outro proxy.",
  "error.reason.INTEGRATION_PROXY_CONFIG_REACHED_THROUGH_BY_SOLVERS":
    "Um ou mais solucionadores de desafios são acessados por meio deste proxy. Altere-os primeiro.",
  "tours.onboarding.welcome.title": "Boas-vindas ao Scryer",
  "tours.onboarding.welcome.body":
    "O Scryer encontra, baixa e organiza seus filmes, séries e animes. Aqui vai um tour rápido; você pode pular quando quiser.",
  "tours.onboarding.search.title": "Pesquise tudo",
  "tours.onboarding.search.body":
    "Encontre um título, uma configuração ou uma ação de qualquer lugar. Pressione ⌘K ou Ctrl+K para abrir a pesquisa pelo teclado.",
  "tours.onboarding.libraries.title": "Suas bibliotecas",
  "tours.onboarding.libraries.body":
    "Filmes, séries e animes têm cada um sua biblioteca: o que você tem, o que falta e o que está a caminho.",
  "tours.onboarding.discover.title": "Descubra e solicite",
  "tours.onboarding.discover.body":
    "Explore sugestões baseadas nas suas bibliotecas, solicite um título e acompanhe cada solicitação em Solicitações.",
  "tours.onboarding.lists.title": "Listas",
  "tours.onboarding.lists.body":
    "Siga listas de provedores como o Trakt ou sua watchlist do Plex. O Scryer as mantém sincronizadas e adiciona ou solicita os títulos para você.",
  "tours.onboarding.activity.title": "Atividade",
  "tours.onboarding.activity.body":
    "Downloads e importações em tempo real, e tudo o que precisa de uma decisão sua.",
  "tours.onboarding.indexers.title": "Indexadores e clientes de download",
  "tours.onboarding.indexers.body":
    "O Scryer precisa de pelo menos um indexador para encontrar lançamentos e de um cliente de download para baixá-los. Os clientes de download ficam logo abaixo.",
  "tours.onboarding.indexers.action": "Adicionar um indexador",
  "tours.onboarding.qualityProfiles.title": "Perfis de qualidade",
  "tours.onboarding.qualityProfiles.body":
    "Um perfil de qualidade define quais qualidades um título pode ter e quando o Scryer continua procurando um lançamento melhor.",
  "tours.onboarding.rules.title": "Regras",
  "tours.onboarding.rules.body":
    "As regras pontuam os lançamentos para que o Scryer prefira os que você quer e ignore os que não quer.",
  "tours.onboarding.mediaServers.title": "Servidores de mídia",
  "tours.onboarding.mediaServers.body":
    "Conecte Jellyfin / Silo, Plex ou Emby para que o Scryer saiba o que você já assistiu. Para que o servidor atualize quando o Scryer importar algo, instale também o plugin desse servidor em Plugins.",
  "tours.onboarding.notifications.title": "Notificações",
  "tours.onboarding.notifications.body":
    "Saiba de capturas, importações e tudo que precisa de atenção, onde preferir. Adicione serviços por este painel de Plugins. Jellyfin / Silo, Plex e Emby também estão aqui: o servidor só atualiza depois de uma importação quando o plugin dele é instalado por este painel, mesmo que já esteja conectado em Servidores de mídia.",
  "tours.onboarding.plugins.title": "Plugins",
  "tours.onboarding.plugins.body":
    "Plugins adicionam indexadores, clientes de download e serviços de notificação. Instale e atualize-os aqui.",
  "tours.stepOf": "Etapa {{current}} de {{total}}",
  "tours.skip": "Pular tour",
  "tours.back": "Voltar",
  "tours.next": "Próximo",
  "tours.done": "Concluir",
  "tours.saveFailed":
    "Não foi possível salvar o progresso do tour, então ele pode aparecer novamente.",
  "error.reason.FILM_LINK_OTHER_TITLE_BUSY":
    "O outro título está ocupado com outra alteração. Tente novamente quando ela terminar.",
  "error.reason.FILM_LINK_SHARING_UNKNOWN":
    "Não foi possível saber se os dois nomes são o mesmo arquivo, então nada foi alterado.",
  "error.reason.FILM_LINK_PERMISSION_DENIED":
    "Você não tem permissão para alterar o outro título.",
  "error.reason.FILM_LINK_NOT_FOUND":
    "O outro título ou seu arquivo não existe mais.",
  "error.reason.FILM_LINK_UNEXPECTED_FAILURE":
    "Não foi possível tratar o arquivo de filme compartilhado devido a um erro inesperado.",
  "error.reason.MEDIA_UPGRADE_REPLACES_BAD_FILE":
    "Isso substituiria um arquivo marcado como defeituoso para o título, por isso aguarda revisão.",
  "error.reason.MEDIA_REMEDIATION_NOT_AVAILABLE":
    "Este relatório não é elegível para a ação selecionada.",
  "error.reason.MEDIA_RECYCLE_FAILED": "Não foi possível excluir o arquivo.",
  "error.reason.MEDIA_DETAILS_TOO_LONG":
    "Os detalhes são longos demais. Use no máximo 4096 caracteres.",
  "error.reason.MEDIA_REASON_REQUIRES_DETAILS":
    "Descreva o problema quando o motivo for Outro motivo.",
  "error.reason.MEDIA_REASON_UNKNOWN":
    "Esse motivo de relatório não é reconhecido.",
  "error.reason.MEDIA_RECYCLE_HARDLINKED_FILE":
    "Este arquivo tem outros hard links, então excluí-lo não liberaria espaço. Marque-o como ruim.",
  "error.reason.MEDIA_RECYCLE_HARDLINKED_DOWNLOAD_COPY":
    "Este arquivo tem um hard link com a cópia do download. Exclua os dois nomes ou cancele.",
  "error.reason.MEDIA_RECYCLE_UNSUPPORTED_PLATFORM":
    "Excluir um arquivo relatado não é compatível com esta plataforma. Marque-o como ruim.",
  "error.reason.MEDIA_RESTORE_MATCHES_BAD_FILE":
    "Este item é um arquivo marcado como ruim para o título. Confirme para restaurá-lo e desmarcá-lo.",
  "settings.posterOverlays.pushItemSeasons": "Pôsteres de temporada:",
  "settings.posterOverlays.pushItemEpisodes": "Imagens de episódio:",
  "settings.posterOverlays.pushItemBadged": "{{count}} com contagem regressiva",
  "settings.posterOverlays.pushItemUnsupported":
    "{{count}} sem suporte do servidor",
  "settings.posterOverlays.pushItemSkipped": "{{count}} ignorados",
  "settings.posterOverlays.showDeletionDates":
    "Mostrar datas de exclusão do ciclo de vida",
  "settings.posterOverlays.showDeletionDatesHelp":
    'Títulos, temporadas e episódios que uma regra de ciclo de vida vai excluir mostram um selo "sai em N dias" nos servidores de mídia com o envio de pôsteres ativado e no Scryer. Não é preciso ativar as sobreposições da biblioteca.',
  "error.reason.MEDIA_SERVER_SILO_API_URL_INVALID":
    "O endereço da API do Silo deve ser uma URL HTTP ou HTTPS sem credenciais, query ou fragmento.",
  "error.reason.MEDIA_SERVER_SILO_NOT_DETECTED":
    "O endereço da API do Silo não respondeu como Silo.",
  "settings.mediaServerSiloApiUrl": "Endereço da API do Silo",
  "settings.mediaServerSiloApiUrlHelp":
    "Para uma conexão do Jellyfin servida pelo Silo: o endereço da API do próprio Silo, que o Scryer usa para o que a API do Jellyfin não faz, como enviar sobreposições de pôsteres. Deixe vazio para o Jellyfin.",
  "settings.mediaServerSiloDetected": "Silo detectado",
  "settings.posterOverlays.title": "Sobreposições de pôsteres",
  "settings.posterOverlays.navTemplates": "Modelos de biblioteca",
  "settings.posterOverlays.navCollections": "Listas e coleções",
  "settings.posterOverlays.navSync": "Sincronização",
  "settings.posterOverlays.collectionsDescription":
    "Pôsteres das listas exibidas no Plex como coleções. Escolha na página Listas quais listas viram coleções e em que ordem.",
  "settings.posterOverlays.description":
    "Selos de qualidade (resolução, HDR, áudio, edição) desenhados sobre os pôsteres a partir dos próprios arquivos de mídia de cada título. Os originais são mantidos, e os pôsteres são refeitos automaticamente após importações e upgrades.",
  "settings.posterOverlays.loadError":
    "Não foi possível carregar as configurações de sobreposições de pôsteres.",
  "settings.posterOverlays.saveError": "Não foi possível salvar a alteração.",
  "settings.posterOverlays.revertError":
    "Não foi possível restaurar os pôsteres.",
  "settings.posterOverlays.validateError":
    "Não foi possível verificar o modelo.",
  "settings.posterOverlays.statusTitle": "Status",
  "settings.posterOverlays.counts":
    "{{rendered}} de {{total}} pôsteres em bibliotecas habilitadas têm sobreposições.",
  "settings.posterOverlays.failedCount":
    "{{count}} não puderam ser desenhados.",
  "settings.posterOverlays.noArtworkCount":
    "{{count}} ainda não têm imagem de pôster para desenhar; serão desenhados assim que os metadados fornecerem um pôster.",
  "settings.posterOverlays.rebuild": "Refazer agora",
  "settings.posterOverlays.rebuildQueued":
    "Reconstrução das sobreposições iniciada. Pôsteres sem alteração são ignorados.",
  "settings.posterOverlays.passRunning":
    "Refazendo: {{processed}} de {{total}} títulos verificados, {{rendered}} redesenhados.",
  "settings.posterOverlays.passQueued": "Reconstrução na fila.",
  "settings.posterOverlays.pushTitle": "Servidores de mídia",
  "settings.posterOverlays.pushHelp":
    "Envia cada pôster com sobreposição para o item ao qual seu título está associado no servidor. Os pôsteres do Plex são bloqueados, e o Plex não é tocado durante as horas de manutenção programada. Uma conexão do Jellyfin detectada como Silo recebe os pôsteres pela API do próprio Silo. Um pôster que você alterar depois no servidor não é mais tocado. Desligar um servidor devolve a ele cada pôster sem sobreposição.",
  "settings.posterOverlays.pushFor": "Enviar pôsteres para {{server}}",
  "settings.posterOverlays.pushOn":
    "Os pôsteres serão enviados para {{server}}.",
  "settings.posterOverlays.pushOff":
    "Os pôsteres sem sobreposição serão devolvidos a {{server}}.",
  "settings.posterOverlays.pushCounts": "{{count}} atualizados",
  "settings.posterOverlays.pushChangedCount":
    "{{count}} alterados lá e mantidos como estão",
  "settings.posterOverlays.pushFailedCount": "{{count}} com falha",
  "settings.posterOverlays.pushUnavailable":
    "Inacessível: a conexão está desligada ou não tem credenciais.",
  "settings.posterOverlays.pushSilo": "Silo",
  "settings.posterOverlays.pushNoServers":
    "Ainda não há conexões com servidores de mídia. Adicione uma em Servidores de mídia.",
  "settings.posterOverlays.pushLoadError":
    "Não foi possível carregar os servidores de mídia.",
  "settings.posterOverlays.refusal.unavailable":
    "As sobreposições de pôsteres não estão disponíveis neste servidor.",
  "settings.posterOverlays.refusal.reconcileIntervalTooShort":
    "Duas verificações completas precisam ter pelo menos 15 minutos de intervalo.",
  "settings.posterOverlays.refusal.templateNameEmpty": "Dê um nome ao modelo.",
  "settings.posterOverlays.refusal.previewFacetUnknown":
    "Os pôsteres de pré-visualização vêm de bibliotecas de filmes, séries ou anime.",
  "settings.posterOverlays.refusal.pushProviderUnsupported":
    "Não é possível enviar pôsteres para este tipo de servidor.",
  "settings.posterOverlays.refusal.pushFormatUnsupported":
    "O servidor não aceita pôsteres neste formato de imagem.",
  "settings.posterOverlays.refusal.pushImageTooLarge":
    "O pôster continuou grande demais para ser enviado depois de reduzido.",
  "settings.posterOverlays.refusal.plexCollectionsUnavailable":
    "As coleções do Plex não estão disponíveis neste servidor.",
  "settings.posterOverlays.refusal.collectionListNotPublic":
    "Só listas públicas podem ser exibidas no Plex como coleções.",
  "settings.posterOverlays.refusal.collectionNotShown":
    "Primeiro exiba esta lista no Plex como coleção.",
  "settings.posterOverlays.refusal.collectionProviderNotShown":
    "Nenhuma lista deste provedor é exibida no Plex.",
  "settings.posterOverlays.refusal.collectionColourInvalid":
    "Use uma cor escrita como #rrggbb.",
  "settings.posterOverlays.refusal.collectionTextTooLong":
    "O rótulo pode ter no máximo 60 caracteres.",
  "settings.posterOverlays.refusal.collectionLogoTooLarge":
    "O logotipo pode ter no máximo 2 MB.",
  "settings.posterOverlays.refusal.collectionLogoUnsupported":
    "Os logotipos podem ser imagens PNG, JPEG ou WebP.",
  "settings.posterOverlays.refusal.collectionLogoSourceUnknown":
    "O logotipo deve vir do provedor ou de um upload, ou ficar sem logotipo.",
  "settings.posterOverlays.revertAll": "Restaurar todos os originais",
  "settings.posterOverlays.revertConfirmTitle": "Restaurar todos os pôsteres?",
  "settings.posterOverlays.revertConfirm":
    "As sobreposições são desligadas em todas as bibliotecas e cada pôster volta a ser servido a partir do original. As sobreposições desenhadas são removidas; os originais são mantidos.",
  "settings.posterOverlays.reverted":
    "{{count}} pôsteres restaurados para os originais.",
  "settings.posterOverlays.librariesTitle": "Bibliotecas",
  "settings.posterOverlays.library": "Biblioteca",
  "settings.posterOverlays.template": "Modelo",
  "settings.posterOverlays.enabled": "Habilitado",
  "settings.posterOverlays.enableFor":
    "Sobreposições de pôsteres para {{library}}",
  "settings.posterOverlays.builtinTemplate": "Embutido",
  "settings.posterOverlays.countdownTitle": "Contagem regressiva de exclusão",
  "settings.posterOverlays.countdownTemplate": "Modelo de contagem regressiva",
  "settings.posterOverlays.countdownTemplateHelp": "Desenha o selo que indica quando um título sai, nos pôsteres do Scryer e nos servidores de mídia. Os cards de episódio mantêm o selo embutido de uma linha.",
  "settings.posterOverlays.countdownStyle.cornerRibbon": "Faixa de canto, superior direito",
  "settings.posterOverlays.countdownStyle.cornerRibbonLeft": "Faixa de canto, superior esquerdo",
  "settings.posterOverlays.countdownStyle.flag": "Bandeira",
  "settings.posterOverlays.countdownStyle.bookmark": "Marcador",
  "settings.posterOverlays.countdownStyle.badge": "Selo",
  "settings.posterOverlays.newCountdownTemplate": "Novo modelo de contagem regressiva",
  "settings.posterOverlays.refusal.countdownTemplateUnknown": "Esse modelo de contagem regressiva não existe mais. Escolha outro.",
  "settings.posterOverlays.renderingTitle": "Desenho",
  "settings.posterOverlays.reconcileHours": "Verificação de segurança (horas)",
  "settings.posterOverlays.reconcileHelp":
    "Com que frequência cada pôster é verificado de novo em busca de alterações perdidas e novas imagens. As verificações rodam só de madrugada, entre 3h e 9h.",
  "settings.posterOverlays.settingsSaved":
    "Configurações de sobreposição salvas.",
  "settings.posterOverlays.settingsInvalid":
    "Informe um número nas duas configurações.",
  "settings.posterOverlays.templatesTitle": "Modelos",
  "settings.posterOverlays.newTemplate": "Novo modelo",
  "settings.posterOverlays.noTemplates":
    "Nenhum modelo personalizado. As bibliotecas usam o modelo embutido.",
  "settings.posterOverlays.templateName": "Nome",
  "settings.posterOverlays.templateNameRequired": "Dê um nome ao modelo.",
  "settings.posterOverlays.templateSvg": "SVG",
  "settings.posterOverlays.templateHelp":
    "Formato de modelo versão {{version}}. Campos: {{fields}}.",
  "settings.posterOverlays.validate": "Verificar modelo",
  "settings.posterOverlays.addBadge": "Adicionar selo",
  "settings.posterOverlays.badges": "Selos",
  "settings.posterOverlays.noBadges": "Nenhum selo ainda. Adicione um acima.",
  "settings.posterOverlays.removeBadge": "Remover selo",
  "settings.posterOverlays.badgeKindResolution": "Resolução",
  "settings.posterOverlays.badgeKindHdr": "HDR",
  "settings.posterOverlays.badgeKindAudio": "Som",
  "settings.posterOverlays.badgeKindEdition": "Edição",
  "settings.posterOverlays.badgeKindStatus": "Status da série",
  "settings.posterOverlays.badgeKindRatings": "Avaliações",
  "settings.posterOverlays.ratingSources": "Fontes",
  "settings.posterOverlays.ratingSourcesNone": "Escolher fontes",
  "settings.posterOverlays.ratingsHelp":
    "Cada fonte ganha um bloco com seu logotipo e sua nota. Blocos de fontes das quais o título não tem nota são omitidos e os demais se juntam. A pré-visualização mostra as notas do título de pré-visualização.",
  "settings.posterOverlays.ratingLayout": "Logotipo",
  "settings.posterOverlays.ratingLayoutAbove": "Acima da nota",
  "settings.posterOverlays.ratingLayoutBeside": "Ao lado da nota",
  "settings.posterOverlays.stackDirection": "Empilhar",
  "settings.posterOverlays.stackDown": "Para baixo",
  "settings.posterOverlays.stackUp": "Para cima",
  "settings.posterOverlays.stackRight": "Para a direita",
  "settings.posterOverlays.stackLeft": "Para a esquerda",
  "settings.posterOverlays.stackGap": "Espaçamento",
  "settings.posterOverlays.textFit": "Ajuste do texto",
  "settings.posterOverlays.textFitOff": "Tamanho fixo",
  "settings.posterOverlays.textFitShrink": "Reduzir para caber",
  "settings.posterOverlays.textFitWrap": "Quebrar em até {{lines}} linhas",
  "settings.posterOverlays.formatLogos": "Mostrar logotipos de formato",
  "settings.posterOverlays.formatLogosHelp":
    "Desenha Dolby Vision, HDR10+, HDR, Dolby Atmos, TrueHD, Digital Plus, DTS-HD e IMAX como seus logotipos, no tamanho do texto. Os demais valores continuam como texto.",
  "settings.posterOverlays.badgeKindCodec": "Codec de vídeo",
  "settings.posterOverlays.badgeKindSource": "Origem",
  "settings.posterOverlays.badgeKindCountdown":
    "Contagem regressiva de exclusão",
  "settings.posterOverlays.countdownToday": "Sai hoje",
  "settings.posterOverlays.countdownTomorrow": "Sai amanhã",
  "settings.posterOverlays.countdownInDays": "Sai em {{count}} dias",
  "settings.posterOverlays.previewOn": "Pré-visualizar em um pôster de",
  "settings.posterOverlays.previewOnMovies": "Filmes",
  "settings.posterOverlays.previewOnSeries": "Séries",
  "settings.posterOverlays.previewOnAnime": "Anime",
  "settings.posterOverlays.previewShuffle": "Embaralhar",
  "settings.posterOverlays.previewLibraryPosterTitle":
    "Mostrado em {{title}} da sua biblioteca.",
  "settings.posterOverlays.previewCatalogPosterTitle":
    "Exibido sobre o pôster pequeno de {{title}} da biblioteca; a renderização real usa o pôster em tamanho completo.",
  "settings.posterOverlays.badgeKindCustom": "Texto",
  "settings.posterOverlays.badgeText": "Texto",
  "settings.posterOverlays.badgeTextHelp":
    "Texto fixo e marcadores de campo, por exemplo {{example}}.",
  "settings.posterOverlays.showWhen": "Mostrar quando",
  "settings.posterOverlays.hideWhen": "Ocultar quando",
  "settings.posterOverlays.conditionHelp":
    "O selo aparece para os valores marcados em Mostrar quando, exceto os marcados em Ocultar quando. Ocultar tem prioridade.",
  "settings.posterOverlays.conditionTextOnly":
    "Estas condições usam uma sintaxe que as listas suspensas não conseguem mostrar, então são editadas como texto: um campo (ele tem valor), campo=a|b ou campo!=a|b, com ; entre as cláusulas.",
  "settings.posterOverlays.conditionField": "Mostrar para",
  "settings.posterOverlays.conditionFieldNone": "Sempre (sem condição)",
  "settings.posterOverlays.conditionAll": "Todos",
  "settings.posterOverlays.conditionNever": "Nunca",
  "settings.posterOverlays.editionValuesHelp":
    "Nomes de edição separados por vírgulas, por exemplo Director's Cut, Extended. Deixe Mostrar quando vazio para mostrar em todas as edições. Ocultar tem prioridade.",
  "settings.posterOverlays.positionX": "X",
  "settings.posterOverlays.positionY": "Y",
  "settings.posterOverlays.width": "Largura",
  "settings.posterOverlays.height": "Altura",
  "settings.posterOverlays.fontSize": "Tamanho da fonte",
  "settings.posterOverlays.letterSpacing": "Espaçamento entre letras",
  "settings.posterOverlays.cornerRadius": "Raio dos cantos",
  "settings.posterOverlays.backgroundOpacity": "Opacidade do fundo (%)",
  "settings.posterOverlays.textColor": "Cor do texto",
  "settings.posterOverlays.backgroundColor": "Cor de fundo",
  "settings.posterOverlays.textAlign": "Alinhamento do texto",
  "settings.posterOverlays.alignLeft": "Esquerda",
  "settings.posterOverlays.alignCenter": "Centro",
  "settings.posterOverlays.alignRight": "Direita",
  "settings.posterOverlays.coordinatesHelp":
    "Posições e tamanhos ficam em uma grade de {{width}} x {{height}} que se ajusta a cada pôster. Arraste um selo na pré-visualização para movê-lo.",
  "settings.posterOverlays.editAsSvg": "Editar como SVG",
  "settings.posterOverlays.unsupportedTemplate":
    "Este modelo usa SVG que o editor visual não consegue mostrar, então só pode ser editado como SVG abaixo.",
  "settings.posterOverlays.resetToBuiltin":
    "Recomeçar a partir do modelo embutido",
  "settings.posterOverlays.preview": "Pré-visualização",
  "settings.posterOverlays.previewRendering": "Desenhando pré-visualização",
  "settings.posterOverlays.previewLibraryPoster":
    "Mostrado em um pôster da sua biblioteca.",
  "settings.posterOverlays.previewPlaceholder":
    "Mostrado em uma imagem provisória: ainda não há pôster desenhado deste tipo de biblioteca.",
  "settings.posterOverlays.previewError":
    "Não foi possível desenhar a pré-visualização.",
  "settings.posterOverlays.sampleTitle": "Valores de pré-visualização",
  "settings.posterOverlays.sampleChannels": "Canais",
  "settings.posterOverlays.sampleNone": "Nenhum",
  "settings.posterOverlays.sampleEditionDefault": "Versão do diretor",
  "settings.posterOverlays.templateValid": "O modelo é válido.",
  "settings.posterOverlays.deleteTemplateTitle": "Excluir modelo?",
  "settings.posterOverlays.deleteTemplateConfirm":
    'As bibliotecas que usam "{{name}}" passam para o modelo embutido e seus pôsteres são refeitos.',
  "lists.plexCollection.heading": "Coleção do Plex",
  "lists.plexCollection.toggle": "Exibir esta lista no Plex como coleção",
  "lists.plexCollection.help":
    "A coleção recebe o nome da lista. Os títulos entram enquanto estão na lista e saem quando deixam de estar. Coleções que você criou no Plex nunca são alteradas.",
  "lists.plexCollection.status":
    "{{pushed}} itens do Plex estão na coleção, a partir de {{titles}} títulos da lista.",
  "lists.plexCollection.failed":
    "Não foi possível atualizar {{count}} itens: {{error}}",
  "lists.plexCollection.syncNow": "Sincronizar coleções do Plex agora",
  "lists.plexCollection.syncQueued":
    "Sincronização das coleções do Plex iniciada.",
  "lists.plexCollection.saveFailed":
    "Não foi possível alterar a configuração da coleção do Plex.",
  "lists.plexCollection.syncFailed":
    "Não foi possível iniciar a sincronização das coleções do Plex.",
  "lists.plexCollection.sortTitle": "Ordenado no Plex como {{sortTitle}}",
  "lists.plexCollection.order": "Ordem das coleções",
  "lists.plexCollection.orderTitle": "Ordem das coleções do Plex",
  "lists.plexCollection.orderHelp":
    "Cada provedor tem um bloco de números, de !1000_ a !9000_, e suas listas são ordenadas dentro dele. Mover uma lista a mantém no bloco do provedor; mover um provedor move todo o bloco. Alterações feitas no Plex são substituídas na próxima vez que a ordem mudar aqui.",
  "lists.plexCollection.orderEmpty":
    "Nenhuma lista é exibida no Plex como coleção ainda.",
  "lists.plexCollection.moveUp": "Mover para cima",
  "lists.plexCollection.moveDown": "Mover para baixo",
  "lists.plexCollection.moveFailed":
    "Não foi possível alterar a ordem das coleções.",
  "settings.collectionPosters.title": "Pôsteres de coleção",
  "settings.collectionPosters.list": "Lista",
  "settings.collectionPosters.poster": "Pôster",
  "settings.collectionPosters.on": "Ligado",
  "settings.collectionPosters.off": "Desligado",
  "settings.collectionPosters.help":
    "Pôsteres que o Scryer desenha para as listas exibidas no Plex como coleções: o logotipo do provedor sobre uma cor à sua escolha, com o nome da lista ou um rótulo mais curto. O Scryer só envia um pôster de novo quando você altera o design dele aqui; um pôster alterado no Plex não é tocado até lá.",
  "settings.collectionPosters.empty":
    "Nenhuma lista é exibida no Plex como coleção ainda. Ligue uma a partir da própria lista na página Listas.",
  "settings.collectionPosters.enabled": "Desenhar o pôster desta coleção",
  "settings.collectionPosters.background": "Fundo",
  "settings.collectionPosters.label": "Rótulo",
  "settings.collectionPosters.labelHelp":
    "Deixe vazio para mostrar o nome da lista.",
  "settings.collectionPosters.logoSource": "Logotipo",
  "settings.collectionPosters.logoSource.provider": "Logotipo do provedor",
  "settings.collectionPosters.logoSource.custom": "Minha imagem",
  "settings.collectionPosters.logoSource.none": "Nenhum",
  "settings.collectionPosters.logoUpload": "Enviar imagem",
  "settings.collectionPosters.logoReplace": "Substituir imagem",
  "settings.collectionPosters.logoHelp":
    "PNG, JPEG ou WebP de até 2 MB, redimensionada para caber acima do rótulo. Um fundo transparente fica melhor.",
  "settings.collectionPosters.logoMissing":
    "Nenhuma imagem enviada ainda: PNG, JPEG ou WebP de até 2 MB. Até lá, nenhum logotipo é desenhado.",
  "settings.collectionPosters.logoTooLarge": "Essa imagem tem mais de 2 MB.",
  "settings.collectionPosters.logoUploaded":
    "Imagem enviada; salve o pôster para usá-la.",
  "settings.collectionPosters.logoUploadFailed":
    "Não foi possível enviar a imagem.",
  "settings.collectionPosters.noLogo":
    "O Scryer não tem logotipo para este provedor.",
  "settings.collectionPosters.resetColour": "Cor do provedor",
  "settings.collectionPosters.save": "Salvar pôster",
  "settings.collectionPosters.saved":
    "Pôster salvo; ele chega ao Plex na próxima sincronização das coleções.",
  "settings.collectionPosters.saveFailed": "Não foi possível salvar o pôster.",
  "settings.collectionPosters.previewAlt":
    "Pré-visualização do pôster de {{name}}",
  "filterBuilder.matchAria": "Como as condições de avaliação são combinadas",
  "filterBuilder.matchAll": "Todas",
  "filterBuilder.matchAny": "Qualquer uma",
  "filterBuilder.exclude": "Excluir",
  "filterBuilder.not": "Não",
  "filterBuilder.search": "Pesquisar...",
  "filterBuilder.any": "Qualquer",
  "filterBuilder.excludeAria": "Excluir {{label}}",
  "filterBuilder.nothingExcluded": "Nada excluído",
  "filterBuilder.chipInclude": "Clique para incluir",
  "filterBuilder.chipIncluded": "Incluído; clique para excluir",
  "filterBuilder.chipExcluded": "Excluído; clique para limpar",
  "filterBuilder.legendInclude": "Incluir",
  "filterBuilder.legendExclude": "Excluir",
  "filterBuilder.legendCycle": "Clique de novo para alternar",
  "filterBuilder.removeCondition": "Remover condição",
  "filterBuilder.atLeast": "pelo menos",
  "filterBuilder.atMost": "no máximo",
  "filterBuilder.exactly": "exatamente",
  "filterBuilder.between": "entre",
  "filterBuilder.inNext": "nos próximos",
  "filterBuilder.inLast": "nos últimos",
  "filterBuilder.notInNext": "não nos próximos",
  "filterBuilder.notInLast": "não nos últimos",
  "filterBuilder.before": "antes de",
  "filterBuilder.after": "depois de",
  "filterBuilder.contains": "contém",
  "filterBuilder.doesNotContain": "não contém",
  "filterBuilder.startsWith": "começa com",
  "filterBuilder.doesNotStartWith": "não começa com",
  "filterBuilder.endsWith": "termina com",
  "filterBuilder.doesNotEndWith": "não termina com",
  "filterBuilder.is": "é",
  "filterBuilder.isNot": "não é",
  "filterBuilder.operatorAria": "Comparação",
  "filterBuilder.fieldAria": "Campo",
  "filterBuilder.value": "Valor",
  "filterBuilder.maximum": "Limite superior",
  "filterBuilder.to": "a",
  "filterBuilder.and": "e",
  "filterBuilder.days": "dias",
  "filterBuilder.dayCount": "Número de dias",
  "filterBuilder.date": "Data",
  "filterBuilder.endDate": "Data final",
  "filterBuilder.minimumVotes": "Adicionar mínimo de votos",
  "filterBuilder.minimumVotesAria": "Mínimo de votos",
  "filterBuilder.votesSuffix": "votos ou mais",
  "filterBuilder.removeMinimumVotes": "Remover mínimo de votos",
  "filterBuilder.unitMinutes": "min",
  "filterBuilder.yes": "Sim",
  "filterBuilder.no": "Não",
  "title.catalogFilters.sectionRatings": "Avaliações",
  "title.catalogFilters.ratingSource": "Fonte da avaliação",
  "title.catalogFilters.addRating": "Adicionar avaliação",
  "title.catalogFilters.hideUnrated": "Ocultar títulos sem essas avaliações",
  "title.catalogFilters.legacyMinimumRating": "Avaliação mínima {{value}}",
  "title.catalogFilters.sectionAbout": "Sobre",
  "title.catalogFilters.originalLanguage": "Idioma original",
  "title.catalogFilters.country": "País",
  "title.catalogFilters.studio": "Estúdio",
  "title.catalogFilters.network": "Emissora",
  "title.catalogFilters.ageRating": "Classificação",
  "title.catalogFilters.sectionDates": "Datas",
  "title.catalogFilters.addDate": "Adicionar data",
  "title.catalogFilters.dateRelease": "Lançamento",
  "title.catalogFilters.dateDigitalRelease": "Lançamento digital",
  "title.catalogFilters.dateFirstAired": "Primeira exibição",
  "title.catalogFilters.dateEpisodeAired": "Episódio exibido",
  "title.catalogFilters.dateAdded": "Adicionado",
  "title.catalogFilters.sectionFiles": "Arquivos",
  "title.catalogFilters.resolution": "Resolução",
  "title.catalogFilters.hdrFormat": "Formato HDR",
  "title.catalogFilters.audioCodec": "Codec de áudio",
  "title.catalogFilters.sectionLibrary": "Na minha biblioteca",
  "title.catalogFilters.qualityProfile": "Perfil de qualidade",
  "title.catalogFilters.minimumAvailability": "Disponibilidade mínima",
  "title.catalogFilters.seasonsMonitored": "Temporadas monitoradas",
  "title.catalogFilters.episodesMonitored": "Episódios monitorados",
  "title.catalogFilters.monitoredAll": "Todas",
  "title.catalogFilters.monitoredSome": "Algumas",
  "title.catalogFilters.monitoredNone": "Nenhuma",
  "title.catalogFilters.hasMissingSeason": "Falta uma temporada",
  "title.catalogFilters.releaseGroup": "Grupo de lançamento",
  "title.catalogFilters.sectionNumbers": "Tamanhos e contagens",
  "title.catalogFilters.addNumber": "Adicionar tamanho ou contagem",
  "title.catalogFilters.sizeOnDisk": "Tamanho em disco",
  "title.catalogFilters.averageEpisodeSize": "Tamanho médio por episódio",
  "title.catalogFilters.seasonCount": "Número de temporadas",
  "title.catalogFilters.episodeProgress": "Episódios em disco",
  "title.catalogFilters.runtime": "Duração",
  "title.catalogFilters.sectionText": "Texto",
  "title.catalogFilters.addText": "Adicionar texto",
  "title.catalogFilters.textTitle": "Título",
  "title.catalogFilters.textPath": "Caminho",
  "title.catalogFilters.textFileName": "Nome do arquivo",
  "savedFilters.mine": "Meus filtros salvos",
  "savedFilters.manage": "Gerenciar",
  "savedFilters.loadFailed": "Não foi possível carregar os filtros salvos.",
  "savedFilters.none": "Nenhum filtro salvo",
  "savedFilters.defaultMarker": "Padrão",
  "savedFilters.save": "Salvar filtro",
  "savedFilters.saveTitle": "Salvar estes filtros",
  "savedFilters.saveHint":
    "Só você vê seus filtros salvos, em qualquer dispositivo em que entrar.",
  "savedFilters.namePlaceholder": "Nome do filtro",
  "savedFilters.openWithThis": "Abrir este catálogo com estes filtros",
  "savedFilters.keepView": "Manter a visualização e a ordenação atuais",
  "savedFilters.unsaved": "Estes filtros têm alterações não salvas.",
  "savedFilters.update": "Atualizar",
  "savedFilters.saveAsNew": "Salvar como novo",
  "savedFilters.revert": "Reverter",
  "savedFilters.saveFailed": "Não foi possível salvar o filtro.",
  "savedFilters.title": "Filtros salvos",
  "savedFilters.description":
    "Filtros que você salvou em qualquer página. Cada um funciona em todas as páginas que podem usar suas condições. Só você pode vê-los.",
  "savedFilters.restoreLast":
    "Quando um catálogo não tiver filtro padrão, reabri-lo com os últimos filtros e ordenação usados",
  "savedFilters.restoreFailed": "Não foi possível salvar a configuração.",
  "savedFilters.conditionCount": "Condições: {{count}}",
  "savedFilters.noConditions": "Sem condições",
  "savedFilters.keepsView": "Mantém visualização e ordenação",
  "savedFilters.rename": "Renomear",
  "savedFilters.renameAria": "Nome do filtro salvo",
  "savedFilters.confirmDelete": "Excluir filtro",
  "savedFilters.defaultFailed": "Não foi possível alterar o filtro padrão.",
  "savedFilters.deleteFailed": "Não foi possível excluir o filtro.",
  "savedFilters.empty":
    "Você ainda não tem filtros salvos. Salve um no painel de filtros de qualquer página.",
  "error.reason.INTERFACE_FILTER_CONDITIONS_TOO_MANY":
    "Este filtro tem mais condições ou valores do que um filtro permite.",
  "error.reason.INTERFACE_FILTER_CONDITION_VALUE_TOO_LONG":
    "Um valor do filtro é longo demais.",
  "error.reason.INTERFACE_FILTER_RATING_SOURCE_UNKNOWN":
    "Escolha uma fonte de avaliação da lista.",
  "error.reason.INTERFACE_FILTER_CONDITION_RANGE_INVALID":
    "Verifique os números deste filtro: cada um precisa de um valor, nenhum pode ser negativo e um intervalo deve ir do menor para o maior.",
  "error.reason.INTERFACE_FILTER_DATE_INVALID":
    "Verifique as datas deste filtro: cada uma precisa de uma data ou número de dias válido, e um intervalo deve ir da mais antiga para a mais recente.",
  "error.reason.SETTINGS_SAVED_FILTER_NAME_REQUIRED":
    "Digite um nome para o filtro salvo.",
  "error.reason.SETTINGS_SAVED_FILTER_NAME_TOO_LONG":
    "O nome do filtro salvo é longo demais.",
  "error.reason.SETTINGS_SAVED_FILTER_NAME_TAKEN":
    "Você já tem um filtro salvo com este nome aqui.",
  "error.reason.SETTINGS_SAVED_FILTER_LIMIT_REACHED":
    "Você atingiu o máximo de filtros salvos aqui. Exclua um para salvar outro.",
  "error.reason.SETTINGS_SAVED_FILTER_NOT_FOUND":
    "Esse filtro salvo não existe mais.",
  "error.reason.SETTINGS_SAVED_FILTER_TOO_LARGE":
    "Este filtro é grande demais para ser salvo.",
  "error.reason.SETTINGS_SAVED_FILTER_INVALID":
    "Não foi possível salvar este filtro porque o conteúdo não é válido.",
  "filterBuilder.listIncomplete":
    "Esta lista está incompleta: apenas os primeiros 2.000 valores são exibidos.",
  "title.catalogFilters.unknownProfile": "Perfil desconhecido",
  "savedFilters.unreadable":
    "Salvo por uma versão mais recente do Scryer; não pode ser aplicado aqui.",
  "discovery.originalTitle": "Título original",
  "savedFilters.openDiscoverWithThis": "Abrir Descoberta com estes filtros",
  "pageFilters.button": "Filtros",
  "pageFilters.clearAll": "Limpar tudo",
  "pageFilters.sectionItem": "Item",
  "pageFilters.itemType": "Tipo de item",
  "pageFilters.itemMovie": "Filme",
  "pageFilters.itemEpisode": "Episódio",
  "pageFilters.itemSpecial": "Especial",
  "pageFilters.sectionEntry": "Entrada",
  "pageFilters.entryKind": "Tipo de entrada",
  "pageFilters.kindSeriesPremiere": "Estreia da série",
  "pageFilters.kindSeasonPremiere": "Estreia da temporada",
  "pageFilters.kindSeasonFinale": "Final da temporada",
  "pageFilters.kindSpecial": "Especial",
  "pageFilters.episodeTitle": "Título do episódio",
  "pageFilters.sectionEvent": "Evento",
  "pageFilters.startedBy": "Iniciado por",
  "pageFilters.actorUser": "Usuário",
  "pageFilters.actorAnonymous": "Anônimo",
  "pageFilters.actorSystem": "Sistema",
  "pageFilters.eventTime": "Data do evento",
  "pageFilters.addEventTime": "Adicionar data do evento",
  "savedFilters.openPageWithThis": "Abrir esta página com estes filtros",
  "savedFilters.notApplicable":
    "Este filtro abrange apenas tipos de mídia que você não vê aqui.",
  "error.reason.INTERFACE_FILTER_BLANK":
    "As entradas do filtro não podem ficar em branco.",
  "title.catalogFilters.minimumAge": "Idade mínima",
  "title.catalogFilters.certificationLevel": "Nível de classificação",
  "unit.years": "anos",
  "filterBuilder.choose": "Escolher",
  "savedFilters.skippedHere": "Condições que não se aplicam aqui: {{count}}",
  "savedFilters.savedOn": "Salvo em {{page}}",
  "savedFilters.defaultFor": "Padrão em:",
  "error.reason.IMPORT_QUALITY_PROFILE_NOT_ON_TITLE":
    "Este título não tem esse perfil de qualidade, ou ele está desativado para este título.",
  "error.reason.IMPORT_DESTINATION_OTHER_QUALITY_PROFILE":
    "O destino do arquivo já está guardado para outro perfil de qualidade deste título, então este download aguarda uma importação manual.",
  "error.reason.IMPORT_INCUMBENT_OTHER_QUALITY_PROFILE":
    "O arquivo da biblioteca que seria substituído está guardado para outro perfil de qualidade deste título, então foi mantido no lugar.",
  "error.reason.PROFILE_SLOTS_KEY_MISMATCH":
    "Isso pertence a outro perfil de qualidade deste título. Recarregue a página e tente novamente.",
  "error.reason.ACQUISITION_WANTED_ITEM_OTHER_TITLE":
    "Esse item procurado pertence a outro título. Recarregue a página e tente novamente.",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_ADDED_PROFILE_REFERENCES":
    "Não é possível remover este perfil de qualidade porque uma biblioteca o adiciona ao lado do seu perfil de qualidade principal ou um título guarda arquivos para ele.",
  "error.reason.INTERFACE_RELEASE_SEARCH_QUALITY_PROFILE_UNSUPPORTED":
    "Esta pesquisa não pode escolher um perfil de qualidade. Use a pesquisa interativa em vez disso.",
  "error.reason.LIBRARY_TEMPLATE_QUALITY_PROFILE_TOKEN_AFTER_DOT":
    "O template de renomeação coloca {quality_profile}, ou o grupo opcional que o contém, logo depois de um ponto. Coloque um espaço ou um hífen antes dele em vez disso.",
  "error.reason.LIBRARY_TEMPLATE_QUALITY_PROFILE_TOKEN_REQUIRED":
    "Esta biblioteca adiciona perfis de qualidade, então o template de renomeação precisa incluir {quality_profile}. Adicione o token ao template e salve novamente.",
  "error.reason.LOCATION_CONFLICT_SPANS_QUALITY_PROFILES":
    "Estes arquivos pertencem a perfis de qualidade diferentes do título, então não é possível escolher um arquivo principal entre eles.",
  "error.reason.LOCATION_MERGE_QUALITY_PROFILE_NOT_ON_DESTINATION":
    "A mesclagem traria arquivos de um perfil de qualidade que a biblioteca do título de destino não adiciona. Adicione primeiro esse perfil de qualidade à biblioteca de destino.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_DESTINATION_OCCUPIED":
    "Outro arquivo no disco já tem o nome que este arquivo receberia nesse perfil de qualidade.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_FILE_CHANGED":
    "O arquivo mudou enquanto era movido, então nada foi movido. Tente novamente.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_PROFILE_NOT_ON_TITLE":
    "Este título não tem esse perfil de qualidade, ou ele está desativado para este título.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_RENAME_FAILED":
    "Falha ao renomear o arquivo. O arquivo ficou como estava.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_RENAME_REFUSED":
    "Não foi possível planejar um nome para o arquivo nesse perfil de qualidade. Verifique o template de renomeação da biblioteca.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_SAME_PROFILE":
    "O arquivo já pertence a esse perfil de qualidade.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_SECOND_ROOT_UNSUPPORTED":
    "Esse perfil de qualidade guarda seus arquivos em outra pasta raiz, e mover arquivos para lá ainda não é suportado.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_SHARED_FILM_FILE":
    "Este arquivo é compartilhado com um filme vinculado de outro título, então não pode ir para outro perfil de qualidade.",
  "error.reason.PROFILE_SLOTS_DUPLICATE_PROFILE":
    "Esta biblioteca já adiciona esse perfil de qualidade.",
  "error.reason.PROFILE_SLOTS_INVALID_KEY":
    "Esse perfil de qualidade não foi encontrado. Recarregue a página e tente novamente.",
  "error.reason.PROFILE_SLOTS_LIBRARY_NOT_FOUND":
    "Não foi possível encontrar a biblioteca.",
  "error.reason.PROFILE_SLOTS_MAIN_KEY_NOT_ADDED":
    "O perfil de qualidade principal não pode ser alterado aqui.",
  "error.reason.PROFILE_SLOTS_REPLACEMENT_OTHER_PROFILE":
    "O arquivo substituto pertence a um perfil de qualidade diferente do arquivo que ele substituiria.",
  "error.reason.PROFILE_SLOTS_SAME_AS_MAIN_PROFILE":
    "Esse já é o perfil de qualidade principal da biblioteca. Escolha outro.",
  "error.reason.PROFILE_SLOTS_SAME_FOLDER_TEMPLATE_LACKS_QUALITY_PROFILE":
    "Os arquivos de cada perfil de qualidade ficam na pasta do título, então o template de renomeação precisa incluir {quality_profile} para dar nomes próprios a eles. Adicione o token ao template e tente novamente.",
  "error.reason.PROFILE_SLOTS_SECOND_ROOT_UNAVAILABLE":
    "Guardar os arquivos de um perfil de qualidade em outra pasta raiz ainda não está disponível.",
  "error.reason.PROFILE_SLOTS_TITLE_NOT_FOUND":
    "Não foi possível encontrar o título.",
  "error.reason.PROFILE_SLOTS_NOT_ADDED_BY_LIBRARY":
    "A biblioteca do título não adiciona este perfil de qualidade.",
  "error.reason.PROFILE_SLOTS_TITLE_CHOSE_OTHER_PROFILE":
    "O título usa outro perfil de qualidade no lugar deste.",
  "error.reason.PROFILE_SLOTS_BULK_TOO_MANY_TITLES":
    "Há títulos demais selecionados para alterar de uma vez. Selecione menos títulos e tente novamente.",
  "error.reason.PROFILE_SLOTS_UNKNOWN_KEY":
    "Esse perfil de qualidade não está adicionado à biblioteca deste título. Recarregue a página e tente novamente.",
  "error.reason.PROFILE_SLOTS_UNKNOWN_PROFILE":
    "Esse perfil de qualidade não existe mais.",
  "qualityProfiles.addedFallback": "Perfil de qualidade adicional",
  "qualityProfiles.mainFallback": "Perfil de qualidade principal",
  "qualityProfiles.wanted": "Procurado",
  "qualityProfiles.noFileYet": "Nenhum arquivo ainda.",
  "qualityProfiles.moveAction": "Mover para outro perfil de qualidade",
  "qualityProfiles.import.asDownloaded": "Conforme o download",
  "qualityProfiles.import.fileLabel": "Perfil de qualidade para {{file}}",
  "qualityProfiles.library.addLabel": "Adicionar um perfil de qualidade",
  "qualityProfiles.library.empty":
    "Nenhum perfil de qualidade adicional. Os títulos guardam arquivos apenas para o perfil de qualidade principal.",
  "qualityProfiles.library.heading": "Perfis de qualidade adicionais",
  "qualityProfiles.library.help":
    "Os títulos desta biblioteca também guardam um arquivo para cada perfil de qualidade adicionado aqui, ao lado do principal na pasta do título. O template de renomeação precisa incluir {quality_profile}.",
  "qualityProfiles.library.loadFailed":
    "Não foi possível carregar os perfis de qualidade adicionais.",
  "qualityProfiles.library.profileLabel": "Perfil de qualidade",
  "qualityProfiles.library.remove": "Remover {{name}}",
  "qualityProfiles.library.removeDescription":
    "Os títulos param de procurar {{name}}. Seus itens procurados e lançamentos pendentes são descartados, e um download ainda em andamento para ele aguarda uma importação manual. Os arquivos já guardados para ele continuam no disco; nada é excluído. Se você adicioná-lo de novo depois, esses arquivos não voltam a ser atribuídos a ele.",
  "qualityProfiles.library.removeTitle": "Remover este perfil de qualidade?",
  "qualityProfiles.library.saveFailed":
    "Não foi possível salvar os perfis de qualidade adicionais.",
  "qualityProfiles.merge.blockedHeading":
    "Estes arquivos pertencem a um perfil de qualidade que a biblioteca do título de destino não adiciona:",
  "qualityProfiles.merge.planItemBlocked":
    "Pertence a um perfil de qualidade que a biblioteca do título de destino não adiciona.",
  "qualityProfiles.merge.unnamedFile": "Arquivo sem nome",
  "qualityProfiles.move.arrivedAsAdditional":
    "Esse perfil de qualidade já tinha um arquivo principal, então este é guardado como adicional.",
  "qualityProfiles.move.confirm": "Mover",
  "qualityProfiles.move.description":
    "Escolha a qual perfil de qualidade {{file}} pertence. O arquivo é renomeado para combinar.",
  "qualityProfiles.move.destination": "Perfil de qualidade",
  "qualityProfiles.move.done": "{{file}} agora pertence a {{name}}.",
  "qualityProfiles.move.failed": "Não foi possível mover o arquivo.",
  "qualityProfiles.move.leftPrimary":
    "{{name}} agora não tem arquivo principal.",
  "qualityProfiles.move.nothingDeleted":
    "Nada é excluído. Só mudam o perfil de qualidade e o nome deste arquivo.",
  "qualityProfiles.move.title": "Mover para outro perfil de qualidade",
  "qualityProfiles.refusal.importNotOnTitleNamed":
    "Este título não tem o perfil de qualidade {{name}}, ou ele está desativado para este título.",
  "qualityProfiles.refusal.moveNotOnTitleNamed":
    "Este título não tem o perfil de qualidade {{name}}, ou ele está desativado para este título.",
  "qualityProfiles.search.label": "Perfil de qualidade a procurar",
  "qualityProfiles.title.heading": "Perfis de qualidade",
  "qualityProfiles.title.help":
    "Escolha para quais perfis de qualidade adicionados este título guarda arquivos. O perfil de qualidade principal sempre se aplica.",
  "qualityProfiles.title.keepFiles": "Guardar arquivos para {{name}}",
  "qualityProfiles.title.offConfirm": "Parar de guardar",
  "qualityProfiles.title.offDescription":
    "Este título para de procurar {{name}}. Seus itens procurados e lançamentos pendentes para ele são descartados, e um download ainda em andamento para ele aguarda uma importação manual. Os arquivos já guardados para ele continuam no disco; nada é excluído.",
  "qualityProfiles.title.offTitle": "Parar de guardar arquivos para {{name}}?",
  "qualityProfiles.title.ownChoice": "Definido para este título",
  "qualityProfiles.title.saveFailed":
    "Não foi possível salvar a escolha de perfil de qualidade.",
  "qualityProfiles.title.useLibrary": "Usar a configuração da biblioteca",
  "rename.blocked.qualityProfileNamesUnavailable":
    "Não foi possível ler os nomes dos perfis de qualidade deste título, então seus arquivos mantêm os nomes atuais.",
  "settings.renameFunctionQualityProfileTitle": "Perfil de qualidade",
  "settings.renameQualityProfileGroupDescription":
    "{quality_profile} é o nome do perfil de qualidade adicionado ao qual um arquivo pertence, e fica vazio para o principal, então o grupo some dos nomes dos arquivos principais. Bibliotecas com perfis de qualidade adicionais precisam deste token.",
  "settings.renameTokenQualityProfile":
    "Perfil de qualidade (só perfis adicionais)",
  "wanted.decision.heldForOtherProfile":
    "Retido para outro perfil de qualidade",
  "notifications.title": "Notificações",
  "notifications.titleWithCount": "Notificações ({{count}})",
  "notifications.empty": "Nada por aqui ainda",
  "notifications.emptyHint": "Mensagens dispensadas e tarefas enviadas para segundo plano aparecem aqui.",
  "notifications.background": "Em segundo plano",
  "notifications.recent": "Recentes",
  "notifications.clearAll": "Limpar tudo",
  "transcoding.title": "Transcodificação",
  "transcoding.unavailable": "A transcodificação fica disponível quando os recursos experimentais estão ativados.",
  "transcoding.previewNotice": "A transcodificação está em prévia. Estas configurações são salvas, mas nada converte nem exclui arquivos ainda.",
  "transcoding.tab.settings": "Configurações",
  "transcoding.tab.profiles": "Perfis",
  "transcoding.settings.addWindow": "Adicionar janela",
  "transcoding.settings.allowedAlways": "A transcodificação pode ser executada agora.",
  "transcoding.settings.allowedUntil": "A transcodificação pode ser executada agora, até {{time}}.",
  "transcoding.settings.blockedOutsideWindow": "A transcodificação está fora do agendamento agora.",
  "transcoding.settings.blockedPaused": "A transcodificação está pausada.",
  "transcoding.settings.blockedUntil": "A transcodificação está fora do agendamento até {{time}}.",
  "transcoding.settings.noWindows": "Sem janelas: a transcodificação pode ser executada a qualquer momento.",
  "transcoding.settings.paused": "Pausar a transcodificação",
  "transcoding.settings.pausedHelp": "As codificações em andamento são pausadas e as da fila aguardam até você desativar isto.",
  "transcoding.settings.removeWindow": "Remover janela",
  "transcoding.settings.saved": "Configurações de transcodificação salvas.",
  "transcoding.settings.schedule": "Agendamento",
  "transcoding.settings.scheduleHelp": "A transcodificação só é executada dentro destas janelas, no horário local desta instância.",
  "transcoding.settings.windowEnd": "Fim",
  "transcoding.settings.windowHelp": "Uma janela cujo fim não é depois do início passa da meia-noite; o mesmo início e fim significa o dia inteiro.",
  "transcoding.settings.windowStart": "Início",
  "transcoding.profile.audio": "Áudio",
  "transcoding.profile.audioCopied": "O áudio é copiado sem alterações.",
  "transcoding.profile.deleteHelp": "O perfil de transcodificação será excluído. Isso não pode ser desfeito.",
  "transcoding.profile.deleteTitle": "Excluir {{name}}?",
  "transcoding.profile.edit": "Editar",
  "transcoding.profile.empty": "Ainda não há perfis de transcodificação.",
  "transcoding.profile.intro": "Um perfil de transcodificação define como converter um arquivo. Escolha-o em um perfil de qualidade para usá-lo.",
  "transcoding.profile.mkvNote": "As codificações são gravadas como arquivos MKV.",
  "transcoding.profile.new": "Novo perfil",
  "transcoding.profile.notWholeNumber": "{{field}} deve ser um número inteiro.",
  "transcoding.profile.saved": "Perfil de transcodificação salvo.",
  "transcoding.profile.video": "Vídeo",
  "transcoding.profile.videoCopied": "O vídeo é copiado sem alterações.",
  "transcoding.qualityProfile.help": "Converte com um perfil de transcodificação os arquivos obtidos por este perfil de qualidade.",
  "transcoding.qualityProfile.noProfiles": "Ainda não há perfis de transcodificação. Crie um em Automação, Transcodificação.",
  "transcoding.qualityProfile.noTranscode": "Não transcodificar",
  "transcoding.qualityProfile.original": "Arquivo original",
  "transcoding.qualityProfile.profile": "Perfil de transcodificação",
  "transcoding.qualityProfile.saved": "Escolha de transcodificação salva.",
  "transcoding.original.KEEP": "Manter o original",
  "transcoding.original.DELETE": "Excluir o original",
  "transcoding.originalHelp.KEEP": "O arquivo original é mantido depois que sua codificação estiver na biblioteca.",
  "transcoding.originalHelp.DELETE": "Assim que a codificação estiver na biblioteca, o arquivo original é excluído.",
  "transcoding.mediaInfo.sectionSource": "Codificado a partir de",
  "transcoding.mediaInfo.kind": "Criado por",
  "transcoding.mediaInfo.kind.TRANSCODE": "Transcodificação do Scryer",
  "transcoding.mediaInfo.kind.EXTERNAL_ENCODE": "Codificação feita fora do Scryer",
  "transcoding.mediaInfo.sourceFile": "Arquivo de origem",
  "transcoding.mediaInfo.quality": "Qualidade",
  "transcoding.field.audioAction": "Faixas de áudio",
  "transcoding.field.bitDepth": "Profundidade de bits",
  "transcoding.field.bitratePerChannel": "Taxa de bits por canal",
  "transcoding.field.channels": "Canais",
  "transcoding.field.effort": "Esforço",
  "transcoding.field.encoder": "Codificador",
  "transcoding.field.ffmpegAudio": "Configurações de áudio do ffmpeg",
  "transcoding.field.ffmpegVideo": "Configurações de vídeo do ffmpeg",
  "transcoding.field.format": "Formato",
  "transcoding.field.hardware": "Hardware",
  "transcoding.field.hdr": "HDR",
  "transcoding.field.languages": "Idiomas",
  "transcoding.field.level": "Nível",
  "transcoding.field.lossless": "Áudio sem perdas",
  "transcoding.field.quality": "Qualidade",
  "transcoding.field.qualityScale": "Qualidade (de 1 a 10)",
  "transcoding.field.rav1e": "Configurações do rav1e",
  "transcoding.field.resolution": "Resolução",
  "transcoding.help.effort": "Mais esforço gera um arquivo menor com a mesma qualidade, mas leva mais tempo.",
  "transcoding.help.expertBlank": "Deixe um campo em branco para usar o padrão do codificador.",
  "transcoding.help.qualityScale": "10 é a maior qualidade e o maior arquivo.",
  "transcoding.help.resolution": "“Igual à origem” mantém o tamanho original do quadro.",
  "transcoding.help.simpleVideo": "No Simples, o HDR é tratado automaticamente e o Scryer escolhe a profundidade de bits, o esforço e o hardware.",
  "transcoding.encoder.REMOTE_WORKER": "Worker remoto",
  "transcoding.encoder.IN_SCRYER": "No Scryer",
  "transcoding.encoderHelp.REMOTE_WORKER": "Um worker executado em outra máquina codifica com ffmpeg, usando codificadores de hardware quando disponíveis.",
  "transcoding.encoderHelp.IN_SCRYER": "O Scryer codifica AV1 por conta própria, na máquina em que é executado.",
  "transcoding.level.SIMPLE": "Simples",
  "transcoding.level.INTERMEDIATE": "Intermediário",
  "transcoding.level.EXPERT": "Especialista",
  "transcoding.levelHelp.SIMPLE": "Escolha uma predefinição de qualidade; o Scryer escolhe o resto.",
  "transcoding.levelHelp.INTERMEDIATE": "Defina a qualidade de 1 a 10 e escolha HDR, profundidade de bits, esforço e hardware.",
  "transcoding.levelHelp.EXPERT": "Tudo do Intermediário, mais as configurações próprias do codificador.",
  "transcoding.videoFormat.AV_1": "AV1",
  "transcoding.videoFormat.HEVC": "HEVC (H.265)",
  "transcoding.resolution.SAME_AS_SOURCE": "Igual à origem",
  "transcoding.resolution.P2160": "2160p (4K)",
  "transcoding.resolution.P1080": "1080p",
  "transcoding.resolution.P720": "720p",
  "transcoding.resolution.P480": "480p",
  "transcoding.qualityPreset.HIGH": "Alta qualidade",
  "transcoding.qualityPreset.BALANCED": "Equilibrado",
  "transcoding.qualityPreset.SMALL_FILE": "Arquivo menor",
  "transcoding.hdr.AUTOMATIC": "Automático",
  "transcoding.hdr.TO_SDR": "Converter para SDR",
  "transcoding.hdr.KEEP": "Manter HDR",
  "transcoding.hdr.KEEP_DROP_DOLBY_VISION": "Manter HDR, remover Dolby Vision",
  "transcoding.bitDepth.TEN": "10 bits",
  "transcoding.bitDepth.EIGHT": "8 bits",
  "transcoding.bitDepth.SAME_AS_SOURCE": "Igual à origem",
  "transcoding.effort.SLOW": "Lento (arquivo menor)",
  "transcoding.effort.NORMAL": "Normal",
  "transcoding.effort.FAST": "Rápido (arquivo maior)",
  "transcoding.hardware.PREFER_GPU": "Preferir GPU",
  "transcoding.hardware.GPU_ONLY": "Somente GPU",
  "transcoding.hardware.CPU_ONLY": "Somente CPU",
  "transcoding.audioAction.CONVERT_EVERY_TRACK": "Converter todas as faixas",
  "transcoding.audioAction.ADD_STEREO_TRACK": "Adicionar uma faixa estéreo",
  "transcoding.audioFormat.OPUS": "Opus",
  "transcoding.audioFormat.AAC": "AAC",
  "transcoding.audioChannels.STEREO": "Estéreo",
  "transcoding.audioChannels.SAME_AS_SOURCE": "Igual à origem",
  "transcoding.audioChannels.SURROUND_51": "Surround 5.1",
  "transcoding.lossless.KEEP": "Manter faixas sem perdas",
  "transcoding.lossless.CONVERT": "Converter faixas sem perdas",
  "transcoding.audioLanguages.ALL": "Todos os idiomas",
  "transcoding.audioLanguages.ORIGINAL_AND_USER": "Idioma original e idiomas preferidos",
  "transcoding.rav1eTune.PSNR": "PSNR",
  "transcoding.rav1eTune.PSYCHOVISUAL": "Psicovisual",
  "transcoding.expert.encoder": "Codificador",
  "transcoding.expert.crf": "CRF (qualidade constante)",
  "transcoding.expert.preset": "Predefinição",
  "transcoding.expert.filmGrain": "Granulação de filme",
  "transcoding.expert.tune": "Ajuste fino",
  "transcoding.expert.keyframeInterval": "Intervalo de quadros-chave",
  "transcoding.expert.pixelFormat": "Formato de pixel",
  "transcoding.expert.toneMap": "Mapeamento de tons",
  "transcoding.expert.scaler": "Escalonador",
  "transcoding.expert.encoderParams": "Parâmetros do codificador",
  "transcoding.expert.extraArgs": "Argumentos extras do ffmpeg",
  "transcoding.expert.deinterlace": "Desentrelaçar",
  "transcoding.expert.bitrateKbps": "Taxa de bits (kbps)",
  "transcoding.expert.vbr": "Modo VBR",
  "transcoding.expert.frameDuration": "Duração do quadro",
  "transcoding.expert.application": "Aplicação",
  "transcoding.expert.downmix": "Downmix",
  "transcoding.expert.loudness": "Loudness",
  "transcoding.expert.trackRule": "Regra de faixas",
  "transcoding.expert.speed": "Velocidade",
  "transcoding.expert.quantizer": "Quantizador",
  "transcoding.expert.tiles": "Blocos",
  "transcoding.expert.minKeyframeInterval": "Intervalo mínimo de quadros-chave",
  "transcoding.expert.maxKeyframeInterval": "Intervalo máximo de quadros-chave",
  "transcoding.expert.lowLatency": "Baixa latência",
  "transcoding.expert.encoderDefault": "Padrão do codificador",
  "transcoding.refusal.audioBitrateNotOffered": "Essa taxa de bits de áudio não está disponível.",
  "transcoding.refusal.expertSettingsForOtherEncoder": "Estas configurações de especialista pertencem ao outro codificador.",
  "transcoding.refusal.expertValueInvalid": "{{field}} tem um valor não permitido.",
  "transcoding.refusal.formatNotOffered": "Esse formato não está disponível para este codificador.",
  "transcoding.refusal.hardwareNotOffered": "Essa opção de hardware não está disponível para este codificador.",
  "transcoding.refusal.nameRequired": "Informe um nome.",
  "transcoding.refusal.nameTooLong": "O nome é longo demais.",
  "transcoding.refusal.nothingToConvert": "Ative o vídeo ou o áudio: um perfil precisa converter algo.",
  "transcoding.refusal.profileInUse": "Um perfil de qualidade usa este perfil de transcodificação. Remova essa escolha primeiro.",
  "transcoding.refusal.profileNameTaken": "Já existe um perfil de transcodificação com este nome.",
  "transcoding.refusal.profileNotFound": "Este perfil de transcodificação não existe mais.",
  "transcoding.refusal.qualityOutOfRange": "A qualidade deve estar entre 1 e 10.",
  "transcoding.refusal.qualityProfileNotFound": "Este perfil de qualidade não existe mais.",
  "transcoding.refusal.qualityProfileNotSaved": "Salve este perfil de qualidade antes de escolher um perfil de transcodificação para ele.",
  "transcoding.refusal.settingNotAtLevel": "{{field}} não está disponível neste nível.",
  "transcoding.refusal.settingRequired": "{{field}} é obrigatório.",
  "transcoding.refusal.tooManyWindows": "Um agendamento pode ter no máximo {{max}} janelas.",
  "transcoding.refusal.unnamedSetting": "Uma configuração",
  "transcoding.refusal.windowTimeInvalid": "A janela {{window}} tem um horário de início ou fim inválido.",
  "transcoding.refusal.windowWithoutDays": "A janela {{window}} não tem dias selecionados.",
  "transcoding.refusal.workerAlreadyRevoked": "Este worker já foi revogado.",
  "transcoding.refusal.workerLimitReached": "Você pode registrar no máximo {{max}} workers.",
  "transcoding.refusal.workerNameTaken": "Já existe um worker com este nome.",
  "transcoding.refusal.workerNotFound": "Este worker não existe mais.",
  "transcoding.health.scratchNotWritable": "A pasta de trabalho falhou no teste de gravação.",
  "transcoding.health.scratchBelowFloor": "A pasta de trabalho tem menos espaço livre do que o worker precisa.",
  "transcoding.health.ffmpegMissing": "O ffmpeg não foi encontrado.",
  "transcoding.health.noUsableEncoder": "O ffmpeg do worker não oferece nenhum codificador que o Scryer possa usar.",
  "transcoding.health.hardwareOnlyWithoutHardwareEncoder": "O worker está configurado para usar somente hardware, mas nenhum codificador de hardware passou no teste.",
  "transcoding.health.clockSkew": "O relógio do worker difere do relógio do Scryer mais do que a conexão permite.",
  "transcoding.health.sourceGuardUnavailable": "O worker não conseguiu proteger a forma como o ffmpeg lê os arquivos de origem, por isso não aceita tarefas.",
  "transcoding.health.ffmpegTooOld": "O ffmpeg {{release}} do worker é anterior a {{minimum}}, a versão mais antiga que o Scryer usa, por isso ele não recebe tarefas.",
  "transcoding.health.ffmpegReleaseUnknown": "O ffmpeg do worker não informa número de versão. O Scryer precisa do ffmpeg {{minimum}} ou posterior, por isso ele não recebe tarefas.",
  "transcoding.workers.title": "Workers",
  "transcoding.workers.help": "Um worker é uma máquina que executa codificações ffmpeg para o Scryer. Registre-o aqui e depois entregue o token a ele.",
  "transcoding.workers.empty": "Nenhum worker registrado.",
  "transcoding.workers.register": "Registrar worker",
  "transcoding.workers.registerHelp": "Dê um nome ao worker. Em seguida, o Scryer mostra uma única vez um token para conectá-lo.",
  "transcoding.workers.tokenTitle": "Token para {{name}}",
  "transcoding.workers.tokenHelp": "Entregue este token ao worker para conectá-lo. Ele só é mostrado agora, funciona uma vez e expira se não for usado.",
  "transcoding.workers.enrolmentHelp": "Entregue esta string de registro ao worker para conectá-lo. Ela contém o endereço de link do Scryer, a impressão digital da sua chave e um token. Ela só é mostrada agora, funciona uma vez e expira se não for usada.",
  "transcoding.workers.linkNotListening": "O link de workers não está escutando, então só o token é mostrado. Defina SCRYER_TRANSCODE_LINK_BIND e SCRYER_TRANSCODE_LINK_ADDRESS e reinicie o Scryer para emitir strings de registro.",
  "transcoding.workers.connected": "Conectado",
  "transcoding.workers.disconnected": "Não conectado",
  "transcoding.workers.tokenExpires": "O token expira em {{time}}",
  "transcoding.workers.lastSeen": "Visto pela última vez em {{time}}",
  "transcoding.workers.busy": "Codificando",
  "transcoding.workers.idle": "Ocioso",
  "transcoding.workers.takesNoJobs": "Não recebe tarefas",
  "transcoding.workers.rename": "Renomear",
  "transcoding.workers.revoke": "Revogar",
  "transcoding.workers.revokeTitle": "Revogar {{name}}?",
  "transcoding.workers.revokeHelp": "O worker não poderá mais se conectar. Ele permanece nesta lista até você removê-lo.",
  "transcoding.workers.removeTitle": "Remover {{name}}?",
  "transcoding.workers.removeHelp": "O worker sai desta lista e não poderá mais se conectar.",
  "transcoding.workers.runtime": "Executa como",
  "transcoding.workers.runtime.CONTAINER": "Contêiner",
  "transcoding.workers.runtime.NATIVE": "Nativo",
  "transcoding.workers.runtime.UNKNOWN": "Desconhecido",
  "transcoding.workers.status.REVOKED": "Revogado",
  "transcoding.workers.status.AWAITING_ENROLMENT": "Aguardando conexão",
  "transcoding.workers.status.ENROLMENT_EXPIRED": "Token expirado",
  "transcoding.workers.status.NEVER_CONNECTED": "Conectado, ainda sem resposta",
  "transcoding.workers.status.SEEN": "Respondendo",
  "transcoding.workers.system": "Sistema",
  "transcoding.workers.cpu": "CPU",
  "transcoding.workers.cpuWithThreads": "{{model}} ({{threads}} threads)",
  "transcoding.workers.memory": "Memória",
  "transcoding.workers.scratch": "Espaço de trabalho",
  "transcoding.workers.scratchFreeOfTotal": "{{free}} livres de {{total}}",
  "transcoding.workers.ffmpeg": "ffmpeg",
  "transcoding.workers.ffmpegFound": "Encontrado",
  "transcoding.workers.ffmpegNotFound": "Não encontrado",
  "transcoding.workers.ffmpegNoRelease": "Sem número de versão",
  "transcoding.workers.ffmpegSource.BUNDLED": "Incluído no worker",
  "transcoding.workers.ffmpegSource.OPERATOR": "Escolhido nas configurações do worker",
  "transcoding.workers.ffmpegSource.PATH": "Encontrado no caminho do sistema",
  "transcoding.workers.ffmpegSource.JELLYFIN": "Build do Jellyfin",
  "transcoding.workers.ffmpegSource.UNKNOWN": "Origem desconhecida",
  "transcoding.workers.encoders": "Codificadores",
  "transcoding.workers.hardwareEncoders": "Codificadores de hardware",
  "transcoding.workers.standing.current": "Atualizado",
  "transcoding.workers.standing.behind": "Atualização disponível: {{version}}",
  "transcoding.workers.standing.behindUnknown": "Atualização disponível",
  "transcoding.workers.standing.refused": "Antigo demais para se conectar; atualize-o",
  "transcoding.workers.standing.tooNew": "Novo demais para este Scryer; atualize o Scryer",
  "transcoding.workers.standing.latestUnknown": "Versão mais recente desconhecida",
  "transcoding.refusal.tooManyParkedJobs": "Não recebe tarefas: este worker retém tarefas estacionadas demais. Libere-as para que ele volte a receber tarefas.",
  "transcoding.refusal.parkedJobNotFound": "O worker não retém mais esta tarefa estacionada.",
  "transcoding.workers.parkedBadge": "Tarefas estacionadas: {{count}}",
  "transcoding.workers.parkedJobs": "Tarefas estacionadas",
  "transcoding.workers.parkedTitle": "Tarefas estacionadas em {{name}}",
  "transcoding.workers.parkedHelp": "O worker deixou estas tarefas de lado depois de falhar nelas repetidamente da mesma forma. Libere uma tarefa para que ela possa ser retomada.",
  "transcoding.workers.parkedEmpty": "Este worker não retém tarefas estacionadas.",
  "transcoding.workers.parkedJob": "Tarefa",
  "transcoding.workers.parkedJobGone": "Uma tarefa que não existe mais",
  "transcoding.workers.parkedRun": "Execução",
  "transcoding.workers.parkedReason": "Motivo",
  "transcoding.workers.parkedStrikes": "Falhas seguidas",
  "transcoding.workers.parkedAt": "Estacionada em",
  "transcoding.workers.parkedRelease": "Liberar",
  "transcoding.workers.parkedReleaseTitle": "Liberar esta tarefa?",
  "transcoding.workers.parkedReleaseHelp": "A tarefa deixa de contar contra {{name}}, e o worker pode retomá-la.",
  "transcoding.workers.parkedReason.panicLoop": "O worker entrou em pânico nela repetidamente.",
  "transcoding.workers.parkedReason.crashLoop": "O worker travou nela repetidamente.",
  "transcoding.workers.parkedReason.unknown": "Um motivo que este Scryer não conhece.",
  "transcoding.workers.capabilities": "Recursos",
  "transcoding.capabilities.title": "Recursos de {{name}}",
  "transcoding.capabilities.help": "O que o ffmpeg e o hardware deste worker informaram no último check-in.",
  "transcoding.capabilities.none": "Este worker ainda não informou seus recursos.",
  "transcoding.capabilities.unavailable": "O worker não conseguiu ler estas listas do ffmpeg: {{listings}}",
  "transcoding.capabilities.build": "Build do ffmpeg",
  "transcoding.capabilities.licence": "Licença",
  "transcoding.capabilities.compiler": "Compilador",
  "transcoding.capabilities.libraries": "Bibliotecas",
  "transcoding.capabilities.libraryBuiltLinked": "compilada com {{built}}, em uso {{linked}}",
  "transcoding.capabilities.configuration": "Opções do configure ({{count}})",
  "transcoding.capabilities.videoEncoders": "Codificadores de vídeo",
  "transcoding.capabilities.videoEncodersEmpty": "Este ffmpeg não tem nenhum dos codificadores de vídeo que o Scryer usa.",
  "transcoding.capabilities.hardware": "Por hardware",
  "transcoding.capabilities.software": "Por software",
  "transcoding.capabilities.bitDepths": "Profundidades de bits",
  "transcoding.capabilities.pixelFormats": "Formatos de pixel",
  "transcoding.capabilities.profiles": "Perfis",
  "transcoding.capabilities.hardwareDevices": "Tipos de dispositivo",
  "transcoding.capabilities.gpus": "GPUs",
  "transcoding.capabilities.gpusEmpty": "Nenhuma GPU encontrada.",
  "transcoding.capabilities.driver": "Driver",
  "transcoding.capabilities.families": "Famílias",
  "transcoding.capabilities.encodersPassed": "Codificadores aprovados",
  "transcoding.capabilities.decodersPassed": "Decodificadores aprovados",
  "transcoding.capabilities.probes": "Testes de hardware",
  "transcoding.capabilities.probesEmpty": "Nenhum teste de hardware foi executado.",
  "transcoding.capabilities.probePassed": "Aprovado",
  "transcoding.capabilities.probeFailed": "Falhou",
  "transcoding.capabilities.probeKind.ENCODE": "Codificação",
  "transcoding.capabilities.probeKind.DECODE": "Decodificação",
  "transcoding.capabilities.probeFailure.DEVICE_MISSING": "Nenhum dispositivo encontrado",
  "transcoding.capabilities.probeFailure.SPAWN_FAILED": "Não foi possível iniciar o ffmpeg",
  "transcoding.capabilities.probeFailure.EXITED_NON_ZERO": "O ffmpeg terminou com erro",
  "transcoding.capabilities.probeFailure.TIMEOUT": "Tempo esgotado",
  "transcoding.capabilities.probeFailure.NO_OUTPUT": "O ffmpeg não produziu nada",
  "transcoding.capabilities.probeFailure.UNKNOWN": "Motivo desconhecido",
  "transcoding.capabilities.hwaccels": "Métodos de decodificação por hardware",
  "transcoding.capabilities.listings": "Listas do ffmpeg",
  "transcoding.capabilities.decoders": "Decodificadores ({{count}})",
  "transcoding.capabilities.encoders": "Codificadores ({{count}})",
  "transcoding.capabilities.demuxers": "Demultiplexadores ({{count}})",
  "transcoding.capabilities.muxers": "Multiplexadores ({{count}})",
  "transcoding.capabilities.filters": "Filtros ({{count}})",
  "transcoding.capabilities.bitstreamFilters": "Filtros de bitstream ({{count}})",
  "transcoding.capabilities.inputProtocols": "Protocolos de entrada ({{count}})",
  "transcoding.capabilities.outputProtocols": "Protocolos de saída ({{count}})",
  "transcoding.capabilities.licence.LGPL21_OR_LATER": "LGPL 2.1 ou posterior",
  "transcoding.capabilities.licence.LGPL3_OR_LATER": "LGPL 3 ou posterior",
  "transcoding.capabilities.licence.GPL2_OR_LATER": "GPL 2 ou posterior",
  "transcoding.capabilities.licence.GPL3_OR_LATER": "GPL 3 ou posterior",
  "transcoding.capabilities.licence.NONFREE": "Não livre: não pode ser redistribuído",
  "transcoding.capabilities.listing.DECODERS": "Decodificadores",
  "transcoding.capabilities.listing.ENCODERS": "Codificadores",
  "transcoding.capabilities.listing.ENCODER_HELP": "Detalhes dos codificadores",
  "transcoding.capabilities.listing.HWACCELS": "Métodos de decodificação por hardware",
  "transcoding.capabilities.listing.DEMUXERS": "Demultiplexadores",
  "transcoding.capabilities.listing.MUXERS": "Multiplexadores",
  "transcoding.capabilities.listing.FILTERS": "Filtros",
  "transcoding.capabilities.listing.BITSTREAM_FILTERS": "Filtros de bitstream",
  "transcoding.capabilities.listing.PROTOCOLS": "Protocolos",
  "transcoding.capabilities.listing.BUILD_CONF": "Configuração de build",
  "transcoding.capabilities.listing.UNKNOWN": "Lista desconhecida",
  "transcoding.capabilities.vendor.virtio": "GPU virtual",
  "error.reason.INTEGRATION_PROXY_CONFIG_USED_BY_TRANSCODE_SSH_HOSTS": "Hosts SSH de transcodificação são acessados por este proxy.",
  "error.reason.INTEGRATION_PROXY_CONFIG_USED_BY_ENABLED_TRANSCODE_SSH_HOSTS": "Hosts SSH de transcodificação ativados são acessados por este proxy.",
  "error.proxyUsedByTranscodeSshHostsNamed": "O host SSH de transcodificação {{name}} é acessado por este proxy. Primeiro escolha outro proxy para ele ou remova-o.",
  "error.proxyUsedByEnabledTranscodeSshHostsNamed": "O host SSH de transcodificação ativado {{name}} é acessado por este proxy. Primeiro desative-o ou escolha outro proxy para ele.",
  "transcoding.refusal.mappingTooMany": "Um worker ou host SSH comporta no máximo {{max}} mapeamentos de armazenamento.",
  "transcoding.refusal.mappingPathRequired": "Mapeamento {{row}}, {{side}}: informe um caminho.",
  "transcoding.refusal.mappingPathTooLong": "Mapeamento {{row}}, {{side}}: o caminho tem mais de {{max}} caracteres.",
  "transcoding.refusal.mappingPathNotAbsolute": "Mapeamento {{row}}, {{side}}: informe um caminho completo, a partir da raiz de uma unidade ou compartilhamento.",
  "transcoding.refusal.mappingPathInvalid": "Mapeamento {{row}}, {{side}}: este caminho não pode ser mapeado.",
  "transcoding.refusal.mappingDuplicate": "O mapeamento {{row}} mapeia um caminho do Scryer que outro mapeamento já mapeia.",
  "transcoding.refusal.sshHostNameTaken": "Já existe um host SSH com este nome.",
  "transcoding.refusal.sshHostNotFound": "Este host SSH não existe mais.",
  "transcoding.refusal.sshHostLimitReached": "Você pode adicionar no máximo {{max}} hosts SSH.",
  "transcoding.refusal.sshHostProxyRequired": "Escolha o proxy de túnel SSH pelo qual este host é acessado.",
  "transcoding.refusal.sshHostProxyNotFound": "Esse proxy não existe mais.",
  "transcoding.refusal.sshHostProxyNotSshTunnel": "Um host SSH é acessado por um proxy de túnel SSH. Escolha um.",
  "transcoding.refusal.sshHostProxyDisabled": "Ative o proxy antes de ativar este host.",
  "transcoding.refusal.sshHostFfmpegPathInvalid": "Informe um nome de programa, como ffmpeg, ou um caminho completo de no máximo {{max}} caracteres.",
  "transcoding.refusal.sshHostScratchDirRequired": "Informe uma pasta no host para a saída da codificação.",
  "transcoding.refusal.sshHostScratchDirInvalid": "A pasta de trabalho deve ser um caminho completo no host, com no máximo {{max}} caracteres.",
  "transcoding.refusal.sshHostProxyUnusable": "O proxy deste host não tem uma configuração de que o Scryer precisa para se conectar. Verifique o proxy.",
  "transcoding.refusal.sshHostKeyMismatch": "A chave SSH do host não corresponde à chave fixada no proxy.",
  "transcoding.refusal.sshHostConnectFailed": "O Scryer não conseguiu se conectar ao host.",
  "transcoding.refusal.sshHostAuthFailed": "O host não aceitou o usuário e a chave do proxy.",
  "transcoding.refusal.sshHostExecRefused": "O host recusou executar o comando.",
  "transcoding.refusal.sshHostForwardRefused": "O host recusou encaminhar uma porta.",
  "transcoding.refusal.sshHostChannelClosed": "O host fechou o comando antes de ele terminar.",
  "transcoding.refusal.sshHostConnectionLost": "A conexão com o host foi perdida.",
  "transcoding.refusal.sshHostFfmpegNotFound": "O ffmpeg não foi encontrado no caminho configurado.",
  "transcoding.refusal.sshHostFfmpegNotExecutable": "O caminho do ffmpeg existe, mas não pode ser executado.",
  "transcoding.refusal.sshHostFfmpegExited": "O ffmpeg terminou com o código de saída {{status}}.",
  "transcoding.refusal.sshHostFfmpegSignalled": "O ffmpeg foi interrompido pelo sinal {{signal}}.",
  "transcoding.refusal.sshHostFfmpegNoVersion": "O ffmpeg não informou nenhuma versão.",
  "transcoding.refusal.sshHostProbeOutputTooLarge": "Um comando de teste imprimiu mais de {{max}} bytes.",
  "transcoding.refusal.sshHostProbeTimedOut": "O teste não terminou em {{seconds}} segundos.",
  "transcoding.refusal.sshHostScratchDirMissing": "A pasta de trabalho não existe no host.",
  "transcoding.refusal.sshHostScratchDirNotWritable": "O Scryer não consegue gravar na pasta de trabalho do host.",
  "transcoding.mappings.open": "Mapeamentos de armazenamento",
  "transcoding.mappings.title": "Mapeamentos de armazenamento de {{name}}",
  "transcoding.mappings.help": "Se esta máquina tem o armazenamento de mídia do Scryer montado, mapeie cada pasta como o Scryer a vê para a mesma pasta como esta máquina a vê. Assim as codificações leem o arquivo lá em vez de recebê-lo pela conexão.",
  "transcoding.mappings.checkHelp": "Antes de usar um arquivo mapeado, a máquina confere se é o mesmo arquivo que o Scryer tem. Se for diferente ou não puder ser lido, o arquivo é enviado pela conexão.",
  "transcoding.mappings.empty": "Nenhum mapeamento de armazenamento. Os arquivos são enviados pela conexão.",
  "transcoding.mappings.add": "Adicionar mapeamento",
  "transcoding.mappings.removeRow": "Remover mapeamento {{row}}",
  "transcoding.mappings.scryerPath": "Caminho no Scryer",
  "transcoding.mappings.hostPath": "Caminho nesta máquina",
  "transcoding.mappings.path": "Caminho",
  "transcoding.sshHosts.title": "Hosts SSH",
  "transcoding.sshHosts.help": "Uma máquina que o Scryer acessa por um proxy de túnel SSH para executar o ffmpeg. Cada host executa uma codificação por vez, como um worker.",
  "transcoding.sshHosts.add": "Adicionar host SSH",
  "transcoding.sshHosts.edit": "Editar host SSH",
  "transcoding.sshHosts.empty": "Nenhum host SSH adicionado.",
  "transcoding.sshHosts.noProxies": "Um host SSH é acessado por um proxy de túnel SSH, e nenhum foi configurado ainda.",
  "transcoding.sshHosts.openProxies": "Configurar proxies",
  "transcoding.sshHosts.enabledFor": "{{name}} ativado",
  "transcoding.sshHosts.through": "Por {{proxy}}",
  "transcoding.sshHosts.proxyMissing": "um proxy que não existe mais",
  "transcoding.sshHosts.proxyMissingHelp": "O proxy que este host usava não existe mais. Edite o host e escolha outro.",
  "transcoding.sshHosts.proxyOffHelp": "O proxy deste host está desativado, então o host não é usado.",
  "transcoding.sshHosts.dialogHelp": "O Scryer se conecta com o usuário, a chave e a chave de host fixada do próprio proxy.",
  "transcoding.sshHosts.proxy": "Proxy de túnel SSH",
  "transcoding.sshHosts.proxyPlaceholder": "Escolha um proxy",
  "transcoding.sshHosts.proxyOffOption": "{{name}} (desativado)",
  "transcoding.sshHosts.proxyHelp": "Somente proxies de túnel SSH são listados.",
  "transcoding.sshHosts.ffmpegPath": "Caminho do ffmpeg",
  "transcoding.sshHosts.ffmpegPathHelp": "Um nome de programa no PATH do host ou um caminho completo. Deixe vazio para ffmpeg.",
  "transcoding.sshHosts.scratchDir": "Pasta de trabalho",
  "transcoding.sshHosts.scratchDirHelp": "Uma pasta no host onde as codificações gravam a saída.",
  "transcoding.sshHosts.removeTitle": "Remover {{name}}?",
  "transcoding.sshHosts.removeHelp": "O host e seus mapeamentos de armazenamento saem desta lista. Nada é alterado no host.",
  "transcoding.sshHosts.test": "Testar",
  "transcoding.sshHosts.capabilitiesHelp": "O que o ffmpeg deste host informou no último teste: a compilação, as listagens e as opções de codificador. O hardware não é sondado em hosts SSH.",
  "transcoding.sshHosts.neverTested": "Ainda não testado.",
  "transcoding.sshHosts.lastTestPassed": "Último teste aprovado {{time}}: {{version}}",
  "transcoding.sshHosts.lastTestFailed": "Último teste falhou {{time}}: {{problem}}",
  "transcoding.sshHosts.scratchNotChecked": "Não foi possível verificar a pasta de trabalho.",
};

export default pt_BR;

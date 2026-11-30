import type { LocaleDictionary } from "../types";

const pt_BR: LocaleDictionary = {
  "error.reason.ACQUISITION_PROWLARR_VERSION_UNSUPPORTED":
    "Esta versão do Prowlarr não é compatível. Atualize o Prowlarr para a 2.0 ou posterior.",
  "error.reason.ACQUISITION_SCOPE_NOT_FOUND":
    "Não foi possível encontrar este item procurado. Atualize a página.",
  "error.reason.CATALOG_MINIMUM_AVAILABILITY_INVALID":
    "A disponibilidade mínima deve ser announced, in_cinemas ou released.",
  "error.reason.CATALOG_MOVIE_METADATA_RESPONSE_MISSING_TITLE_NOT_FOUND":
    "O SMG não retornou metadados para este filme.",
  "error.reason.CATALOG_RELEASE_NO_LONGER_SEARCH_NOT_FOUND":
    "Este lançamento não está mais nos resultados da pesquisa. Pesquise novamente.",
  "error.reason.CATALOG_SMG_ID_OUT_OF_RANGE":
    "O ID do SMG deve ser um número positivo.",
  "error.reason.CATALOG_TVDB_ID_INVALID": "O ID do TVDB deve ser um número.",
  "error.reason.CONFIGURATION_SETTING_DELETE_IDENTITY_REQUIRED":
    "O escopo e a chave da configuração são obrigatórios para excluir uma substituição de configuração.",
  "error.reason.CONFIGURATION_SETTING_KEY_AMBIGUOUS":
    "Esta chave de configuração existe em mais de uma categoria.",
  "error.reason.CONFIGURATION_SETTING_READ_IDENTITY_REQUIRED":
    "O escopo e a chave da configuração são obrigatórios para ler uma configuração.",
  "error.reason.CONFIGURATION_SETTING_UPDATE_IDENTITY_REQUIRED":
    "O escopo e a chave da configuração são obrigatórios para atualizar uma configuração.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_INVALID":
    "Os mapeamentos de caminho remoto salvos não são válidos.",
  "error.reason.EVENTS_ACTIVE_PLUGIN_INSTALL_PROGRESS_NOT_FOUND":
    "Não há instalação deste plugin em andamento.",
  "error.reason.IDENTITY_WEBAUTHN_CHALLENGE_NOT_FOUND":
    "Não foi possível encontrar o desafio WebAuthn.",
  "error.reason.IDENTITY_WEBAUTHN_CREDENTIAL_NOT_FOUND":
    "Não foi possível encontrar a credencial WebAuthn.",
  "error.reason.IMPORT_ARR_SOURCE_WARMUP_RESULT_NOT_FOUND":
    "Os resultados da verificação de importação do Sonarr ou Radarr não estão mais disponíveis. Inicie a verificação novamente.",
  "error.reason.IMPORT_MANUAL_IMPORT_MAPPING_CANNOT_INCLUDE_BOTH_EPISODE_ID_SERIES_MOVIE_LINK_ID":
    "Um mapeamento de importação manual pode apontar para um episódio ou para um filme vinculado, não para ambos.",
  "error.reason.IMPORT_MANUAL_IMPORT_MAPPING_REQUIRES_EPISODE_ID_SERIES_MOVIE_LINK_ID":
    "Um mapeamento de importação manual deve apontar para um episódio ou para um filme vinculado.",
  "error.reason.IMPORT_NZBGET_TERMINAL_CLEANUP_METADATA_NOT_FOUND":
    "Os dados de limpeza do NZBGet deste download não estão mais disponíveis.",
  "error.reason.IMPORT_PROWLARR_WARMUP_RESULT_NOT_FOUND":
    "Os resultados da verificação de importação do Prowlarr não estão mais disponíveis. Inicie a verificação novamente.",
  "error.reason.INTEGRATION_INDEXER_CONFIG_JSON_INVALID":
    "As configurações do indexador devem ser um objeto JSON.",
  "error.reason.INTEGRATION_INDEXER_PROVIDER_DECLARES_MULTIPLE_CONNECTION_URL_CONFIG_FIELDS":
    "O plugin do indexador declara mais de um campo de URL de conexão.",
  "error.reason.INTEGRATION_MANAGED_CHILD_PLAN_ENTRIES_REQUIRE_CHILD_KEY":
    "Cada entrada de indexador filho gerenciado precisa de uma chave filha.",
  "error.reason.INTEGRATION_PROXY_BASE_URL_INVALID":
    "A URL base do proxy não é válida. Informe uma URL completa com um esquema compatível, um host e uma porta.",
  "error.reason.INTEGRATION_SOCKS5H_SOCKS4A_RESOLVE_NAMES_PROXY":
    "Os esquemas socks5h:// e socks4a:// resolvem os nomes no proxy. Use socks5:// ou socks4:// para resolvê-los localmente.",
  "error.reason.LIBRARY_DEFAULT_LIBRARY_NOT_FOUND":
    "Este tipo de mídia não tem biblioteca padrão.",
  "error.reason.LIBRARY_RENAMER_DISABLED":
    "A renomeação está desativada para este tipo de mídia.",
  "error.reason.LIBRARY_RENAME_STALE_PLAN":
    "Os arquivos mudaram depois da prévia da renomeação. Gere a prévia novamente.",
  "error.reason.LIST_SUBSCRIPTION_CHANGED_NOT_FOUND":
    "A conta desta lista mudou durante a solicitação. Atualize a página e tente novamente.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_ANCESTOR_NOT_FOUND":
    "Nenhuma das pastas superiores do destino da recuperação existe.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_HASH_NOT_FOUND":
    "Nenhum arquivo de destino corresponde ao hash do conteúdo completo da origem ausente.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_NOT_FOUND":
    "O plano de recuperação não tem destino.",
  "error.reason.LOCATION_RECOVERY_ROOT_NOT_FOUND":
    "A raiz da biblioteca desta recuperação não está mais configurada.",
  "error.reason.LOCATION_RECOVERY_SOURCE_AND_DESTINATION_NOT_FOUND":
    "Tanto a origem quanto o destino estão ausentes.",
  "error.reason.LOCATION_ROOT_NOT_FOUND":
    "Esta pasta raiz não é uma raiz configurada da biblioteca.",
  "error.reason.MEDIA_REQUEST_MOVIE_METADATA_RESPONSE_MISSING_TITLE_NOT_FOUND":
    "O SMG não retornou metadados para este filme.",
  "error.reason.MEDIA_TITLE_IMAGE_TOO_LARGE":
    "A imagem do título é maior que o tamanho máximo permitido.",
  "error.reason.NOTIFICATION_PLUGIN_CHANNEL_TYPE_NOT_FOUND":
    "Nenhum plugin de notificação instalado oferece suporte a este tipo de canal.",
  "error.reason.OAUTH_CLIENT_NOT_FOUND":
    "Não foi possível encontrar o cliente OAuth.",
  "error.reason.OAUTH_CODE_CHALLENGE_INVALID":
    "O parâmetro code_challenge deve ser um valor S256 base64url válido.",
  "error.reason.OAUTH_CODE_CHALLENGE_METHOD_INVALID":
    "O parâmetro code_challenge_method deve ser S256.",
  "error.reason.OAUTH_CODE_VERIFIER_INVALID":
    "O parâmetro code_verifier deve ter de 43 a 128 caracteres não reservados conforme a RFC 7636.",
  "error.reason.OAUTH_REDIRECT_URI_FRAGMENT_FORBIDDEN":
    "O parâmetro redirect_uri não deve conter um fragmento.",
  "error.reason.OAUTH_REDIRECT_URI_NOT_ALLOWED_OAUTH_CLIENT":
    "Este redirect_uri não é permitido para este cliente OAuth.",
  "error.reason.PLUGIN_CATALOG_REDIRECT_CATALOG_VERSION_OUT_OF_RANGE":
    "O catalog_version de um redirecionamento do catálogo de plugins deve ser maior que zero.",
  "error.reason.PLUGIN_CLIENT_CONFIG_JSON_INVALID":
    "As configurações do cliente de download não são válidas.",
  "error.reason.PLUGIN_NOT_AVAILABLE_PLUGIN_CATALOG_NOT_FOUND":
    "Este plugin não está disponível no catálogo de plugins.",
  "error.reason.PLUGIN_NO_LONGER_INSTALLED_NOT_FOUND":
    "Este plugin não está mais instalado.",
  "error.reason.PLUGIN_OFFICIAL_NZBGEEK_PLUGIN_NOT_AVAILABLE_BUILTIN_MIGRATION_NOT_FOUND":
    "O plugin oficial do NZBgeek não está disponível para a migração do indexador integrado.",
  "error.reason.PLUGIN_RESOURCE_NOT_FOUND": "Este plugin não está instalado.",
  "error.reason.PLUGIN_SUBTITLE_CONFIG_NOT_OBJECT":
    "As configurações do provedor de legendas devem ser um objeto JSON.",
  "error.reason.RULE_COPY_DISABLES_SOURCE_REQUIRES_COPY_SOURCE_RULE_SET":
    "Desativar a regra original exige uma regra da qual copiar.",
  "error.reason.RULE_MEDIA_FILE_NOT_FOUND":
    "Este arquivo de mídia não foi encontrado no título.",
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
  "error.reason.SECURITY_TOTP_CHALLENGE_NOT_FOUND":
    "O desafio TOTP expirou ou não existe. Entre novamente.",
  "error.reason.SECURITY_USE_CHANGE_OWN_PASSWORD_UPDATE_OWN_PASSWORD":
    "Altere sua própria senha no seu perfil, não no gerenciamento de usuários.",
  "error.reason.SERVICES_DOWNLOAD_CLIENT_REFERENCES_PROXY_CONFIGURATION_WHICH_NOT_FOUND":
    "Este cliente de download usa um proxy que não existe mais. Escolha outro proxy para ele.",
  "error.reason.SERVICES_MOVIE_METADATA_RESPONSE_MISSING_TITLE_NOT_FOUND":
    "O SMG não retornou metadados para este filme.",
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

  "error.reason.METADATA_GATEWAY_CLOCK_SKEW":
    "O Scryer não consegue se conectar ao gateway de metadados porque o relógio do sistema está com uma diferença de mais de 5 minutos. Sincronize o relógio do sistema e reinicie o Scryer.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_CREDENTIALS_REQUIRED":
    "O SABnzbd precisa de uma chave de API ou de um nome de usuário e senha.",
  "error.reason.ACQUISITION_INDEXER_CAPS_BASE_URL_INVALID":
    "A URL base do indexador não é válida.",
  "error.reason.ACQUISITION_INDEXER_CAPS_BASE_URL_REQUIRED":
    "Atualizar os recursos do indexador exige a URL base dele.",
  "error.reason.ACQUISITION_INDEXER_CONFIG_JSON_INVALID":
    "As configurações do indexador não são válidas.",
  "error.reason.ACQUISITION_NZBGET_JOB_ID_INVALID":
    "O ID de tarefa do NZBGet não é válido.",
  "error.reason.ACQUISITION_NZBGET_QUEUE_ID_INVALID":
    "O ID de fila do NZBGet não é válido.",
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
    "As chaves de acesso adotam uma alteração da URL pública depois que o Scryer reinicia.",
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
  "settings.publicUrlTrustedProxies": "Proxies confiáveis",
  "settings.publicUrlPasskeyRpId": "ID da parte confiável das chaves de acesso",
  "settings.publicUrlPasskeyRpOrigin": "Origem das chaves de acesso",
  "settings.publicUrlNotSet": "Não definido",
  "settings.publicUrlSourceEnvironment": "Ambiente",
  "settings.publicUrlSourceSettings": "Configurações salvas",
  "settings.publicUrlSourceDefault": "Padrão",
  "settings.publicUrlSourcePublicUrl": "URL pública",
  "settings.publicUrlPasskeyWarningTitle":
    "As chaves de acesso existentes deixarão de funcionar",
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
  "scoring.mandatoryRejection": "Requisito obrigatório não atendido",
  "scoring.finalScoreRejection": "Pontuação final rejeitada",
  "settings.refFnBlockScore":
    "Retorna -10000 como penalidade que outras pontuações podem compensar",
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
  "label.refresh": "Atualizar",
  "label.refreshing": "Atualizando…",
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
  "label.actions": "Ações",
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
  "label.clear": "Limpar",
  "label.add": "Adicionar",
  "label.remove": "Remover",
  "label.yes": "Sim",
  "label.no": "Não",
  "label.filter": "Filtro",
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
  "label.testConnection": "Testar conexão",
  "external.openOn": "Abrir em {{site}}",
  "label.unknown": "Desconhecido",
  "label.deleting": "Excluindo…",
  "label.default": "padrão",
  "label.language": "Idioma",
  "label.unknownType": "tipo desconhecido",
  "label.yearUnknown": "ano desconhecido",
  "label.noArt": "sem capa",
  "color.magenta": "Magenta",
  "nav.dashboard": "Painel",
  "nav.movies": "Filmes",
  "nav.series": "Séries",
  "nav.anime": "Anime",
  "nav.activity": "Atividade",
  "nav.calendar": "Calendário",
  "nav.settings": "Configurações",
  "nav.library": "Biblioteca",
  "nav.import": "Importar",
  "nav.requests": "Solicitações",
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
  "dashboard.storageUnavailable": "Uso indisponível",
  "dashboard.storageUsage": "{{used}}/{{total}} TiB",
  "dashboard.tagLow": "BAIXO",
  "dashboard.tagCrit": "CRÍT",
  "dashboard.queueCount": "{{count}} ativos",
  "dashboard.queueCountOne": "1 ativo",
  "settings.profile": "Perfil",
  "settings.general": "Geral",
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
  "settings.users": "Usuários",
  "settings.indexers": "Indexadores",
  "settings.indexerSearch": "Busca em indexadores",
  "settings.pluginBeta": "Beta",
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
    "SSH exige um nome de usuário e uma chave privada Ed25519. A autenticação por senha não é aceita.",
  "settings.proxyPrivateKey": "Chave privada",
  "settings.proxyPrivateKeyHelp":
    "somente chaves privadas Ed25519 são aceitas; gere uma com `ssh-keygen -t ed25519` e cole aqui a chave privada do OpenSSH",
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
    "Um túnel SSH exige uma chave privada Ed25519.",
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
  "jobs.title": "Empregos",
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
  "jobs.startedAt": "Iniciado {{value}}",
  "jobs.completedAt": "Concluído {{value}}",
  "jobs.failedToTrigger": "Falha ao iniciar o job",
  "jobs.column.name": "Nome",
  "jobs.column.schedule": "Agendamento",
  "jobs.column.nextRun": "Próxima execução",
  "jobs.column.lastRun": "Última execução",
  "jobs.column.status": "Estado",
  "jobs.action.run": "Executar",
  "jobs.action.runNow": "Executar agora",
  "jobs.cancelSearchRequested":
    "Cancelamento solicitado. A etapa de pesquisa atual terminará antes de as etapas restantes pararem.",
  "jobs.cancelSearchNotRunning": "Esta pesquisa não está mais em andamento.",
  "jobs.cancelSearchFailed": "Não foi possível cancelar a pesquisa.",
  "jobs.status.idle": "Inativo",
  "jobs.status.queued": "Na fila",
  "jobs.status.discovering": "Descobrindo",
  "jobs.status.running": "Em execução",
  "jobs.status.completed": "Concluído",
  "jobs.status.warning": "Aviso",
  "jobs.status.failed": "Falhou",
  "jobs.triggerSource.manual": "Manual",
  "jobs.triggerSource.scheduledStartup": "Inicialização agendada",
  "jobs.triggerSource.scheduledInterval": "Intervalo agendado",
  "jobs.triggerSource.systemInternal": "Interno do sistema",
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
    "Também exclui o arquivo do filme de {{names}}; {{names}} continua na biblioteca. O arquivo sai do disco.",
  "deletePreview.linkedFilm.bothNamesFileHint":
    "Também exclui o arquivo de filme de {{names}}. Os dois títulos permanecem.",
  "deletePreview.linkedFilm.otherTitleSummary":
    "{{name}} · {{size}} · arquivos: {{count}}",
  "deletePreview.linkedFilm.otherHidden":
    "Você não pode remover o nome do outro título, então só o nome deste título pode ser removido.",
  "deletePreview.linkedFilm.outsideSelection":
    "{{count}} títulos fora desta seleção",
  "settings.movieSettingsSaved": "Configurações de filmes salvas.",
  "settings.seriesSettingsSaved": "Configurações de séries salvas.",
  "settings.qualityProfileSection": "Perfil de qualidade",
  "settings.qualityProfileGlobalLabel": "Perfil de qualidade padrão (global)",
  "settings.qualityProfileNameRequired":
    "O nome do perfil de qualidade é obrigatório.",
  "settings.qualityProfileGlobalHelp":
    "Usado quando uma categoria não o substitui.",
  "settings.qualityProfileOverrideLabel":
    "Substituição de qualidade de {{category}}",
  "settings.qualityProfileOverridesLabel":
    "Substituições de perfil de qualidade por categoria",
  "settings.qualityProfileOverrideHelp":
    "Use herdar para voltar ao padrão global para esta categoria de conteúdo.",
  "settings.qualityProfileInheritLabel": "Herdar do global",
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
    "Um pacote de temporada só é buscado quando faltam pelo menos esta quantidade de episódios da temporada. Padrão 2. Com 1, uma busca automática por um único episódio faltando também pode pegar um pacote, o que pode baixar episódios que você já tem.",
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
  "settings.acquisitionMaxScopesPerCycle":
    "Máximo de itens avaliados por ciclo",
  "settings.acquisitionMaxScopesPerCycleHelp":
    "Teto de avaliação por ciclo de preenchimento. Os limites dos indexadores — não este valor — definem a taxa real de solicitações.",
  "settings.acquisitionReconvergeDays": "Reconvergir após (dias)",
  "settings.acquisitionReconvergeDaysHelp":
    "0 desativa (recomendado): itens convergidos são monitorados via RSS. Ative apenas como reverificação de emergência se um feed se mostrar incompleto.",
  "settings.delayProfileExisting": "Perfis de atraso existentes",
  "settings.delayProfileNone":
    "Nenhum perfil de atraso configurado. Os lançamentos serão baixados imediatamente.",
  "settings.delayProfileCreate": "Criar perfil",
  "settings.delayProfileEdit": "Editar perfil",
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
  "settings.downloadClientCreate": "Salvar cliente de download",
  "settings.downloadClientUpdate": "Atualizar cliente de download",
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
  "settings.downloadClientNamePlaceholder": "Meu cliente de download",
  "settings.downloadClientHostPlaceholder": "download.example.com",
  "settings.downloadClientUrlBasePlaceholder": "ex: api",
  "settings.downloadClientPortPlaceholder": "8080",
  "settings.downloadClientCategoryPlaceholder": "series",
  "settings.downloadClientStatus": "Status",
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
  "settings.indexerCategorySeries": "Series",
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
  "settings.renameTemplateLabel": "Template de renomeação",
  "settings.renameTemplatePlaceholder": "Placeholder",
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
  "settings.renameTokenTitle": "Nome do título",
  "settings.renameTokenYear": "Ano de lançamento",
  "settings.renameTokenTitleWithYear":
    "Nome do título seguido do ano, adicionado só quando o nome ainda não termina com ele",
  "settings.renameTokenTitleWithoutYear":
    "Nome do título sem o ano que houver no final",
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
  "settings.renameTokenAudioLanguages": "Idiomas das faixas de áudio (ex: JPN+ENG)",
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
  "settings.folderValidationUnknownToken":
    "Templates de pasta aceitam {title}, {year} e tokens de ID externos. Token inválido: {{token}}",
  "settings.renameValidationEmpty":
    "O template de renomeação não pode estar vazio",
  "settings.mediaSettingsSaved": "Configurações de mídia salvas.",
  "rename.previewButton": "Visualizar renomeação",
  "rename.previewing": "Visualizando…",
  "rename.applyButton": "Aplicar renomeação",
  "rename.applying": "Aplicando…",
  "rename.currentPath": "Atual",
  "rename.proposedPath": "Proposto",
  "rename.planSummary":
    "{{total}} item(ns), {{renamable}} renomeáveis, {{noop}} sem alteração, {{conflicts}} conflitos, {{errors}} erros",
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
  "settings.generalPlaceholder":
    "Configure idioma e outras preferências globais.",
  "settings.historyRetentionTitle": "Retenção do histórico",
  "settings.historyRetentionHelp":
    "Isso preserva o histórico visível ao usuário e a trilha de auditoria do Scryer. As alterações entram em vigor na próxima execução da limpeza.",
  "settings.historyRetentionExternalHelp":
    "A limpeza operacional dos dados temporários de aquisição continua sendo executada, e isso não controla o histórico mantido por SABnzbd, NZBGet ou Weaver.",
  "settings.featuresHeader": "Recursos",
  "settings.experimentalFeaturesLabel": "Ativar recursos experimentais",
  "settings.experimentalFeaturesHelp":
    "Mostra recursos que ainda estão sendo finalizados para todos nesta instância: mover títulos entre bibliotecas e raízes, e as regras de ciclo de vida.",
  "settings.personalizedDiscoveryLabel": "Descoberta personalizada",
  "settings.personalizedDiscoveryHelp":
    "Envia um resumo da sua biblioteca para o gateway de metadados para que a Descoberta possa recomendar títulos com base no que você tem. Desative para limitar a Descoberta aos feeds públicos.",
  "settings.srrdbFilenameRecoveryLabel":
    "Recuperar nomes de arquivo ofuscados no srrdb.com",
  "settings.srrdbFilenameRecoveryHelp":
    "Quando uma importação automática do SABnzbd ou do NZBGet contém arquivos de vídeo com nomes ofuscados, o Scryer envia a soma de verificação CRC-32 e o tamanho de cada arquivo para o srrdb.com, um serviço de terceiros, para consultar o nome original. Nada mais sobre sua biblioteca ou sobre o arquivo é enviado. Os arquivos no disco nunca são renomeados.",
  "discovery.personalizedDisabled":
    "A descoberta personalizada está desativada nesta instância.",
  "discovery.section.fromYourWatchlist": "Da sua lista para assistir",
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
  "settings.historyRetentionValidation":
    "Os dias de retenção do histórico devem ser no mínimo 1, a menos que o histórico seja mantido para sempre.",
  "settings.languageChangeTitle": "Alterar idioma",
  "settings.languageChangeWarning":
    "Mudar para {{language}} baixará novamente os metadados de todos os títulos da sua biblioteca (nomes, descrições, classificação de títulos) no novo idioma. Isso pode levar vários minutos dependendo do tamanho da sua biblioteca. A interface mudará imediatamente.",
  "settings.languageChangeConfirm": "Alterar idioma",
  "settings.metadataRehydrationStarted":
    "A reidratação de metadados foi iniciada. Os títulos serão atualizados em segundo plano.",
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
  "search.monitorType.none": "Nenhum",
  "search.adding": "Adicionando…",
  "search.facetMovie": "Filme",
  "search.facetSeries": "Series",
  "search.facetAnime": "Anime",
  "search.metadataSearch": "Pesquisa de metadados",

  "toast.catalogAdded": "Adicionado ao catálogo",
  "toast.catalogAddedAutoSearch": "Busca automática na fila.",
  "toast.viewInCatalog": "Ver no catálogo",

  "label.back": "Voltar",
  "label.copy": "Copiar",
  "label.copied": "Copiado",
  "label.dismiss": "Dispensar",
  "pwa.offline":
    "Você está offline. Alguns recursos podem não estar disponíveis.",
  "pwa.installApp": "Instalar Scryer",
  "pwa.iosInstallHint":
    'Toque no botão de compartilhamento e selecione "Adicionar à tela inicial" para instalar.',
  "title.addAndQueue": "Adicionar título e colocar na fila",
  "title.addToCatalog": "Adicionar ao catálogo",
  "title.name": "Nome do título",
  "title.namePlaceholder": "Pesquisar TVDB por título",
  "title.facet": "Tipo",
  "title.manageMovies": "Gerenciar filmes",
  "title.manageSeries": "Gerenciar séries",
  "title.manageAnime": "Gerenciar anime",
  "title.monitored": "Monitorado",
  "title.ended": "Finalizado",
  "title.continuing": "Continuando",
  "title.upcoming": "Por vir",
  "title.backToFacet": "Voltar para {{facet}}",
  "title.notFound": "Título não encontrado.",
  "title.noPoster": "Sem pôster",
  "title.addedAt": "Adicionado em {{date}}",
  "title.monitorAction": "Monitorar",
  "title.unmonitorAction": "Parar de monitorar",
  "title.filterPlaceholder": "Filtrar títulos gerenciados",
  "title.loading": "Nenhum dado carregado",
  "title.noManaged": "Nenhum título encontrado para esta seção.",
  "title.statusTemplate": "{{count}} título(s) carregado(s).",
  "title.contextPanelTitle": "Detalhes do título",
  "title.contextForYouTitle": "Recomendado da sua biblioteca",
  "title.contextForYouTop": "Top",
  "title.contextForYouGenre": "Porque você gosta de {{genre}}",
  "title.contextForYouEmptyTitle": "Ainda sem recomendações",
  "title.contextForYouEmptyBody":
    "Adicione ou escaneie títulos para criar esta visualização da biblioteca.",
  "title.topBilledCast": "Elenco principal",
  "title.dubCast": "Elenco de dublagem",
  "title.dubCastLanguage": "Idioma",
  "title.contextMoreLikeThis": "Títulos semelhantes",
  "title.contextAdded": "Adicionado",
  "title.table.facet": "Tipo",
  "title.table.monitored": "Monitorado",
  "title.table.qualityTier": "Qualidade",
  "title.table.profile": "Perfil",
  "title.table.episodes": "Episódios",
  "title.table.status": "Estado",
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
  "title.seasonMonitored": "Temporada monitorada",
  "title.episodeMonitored": "Episódio monitorado",
  "title.seriesMovieMonitored": "Filme de série monitorado",
  "title.deleteFilesOnDisk": "Excluir arquivos do disco",
  "title.seasonsAndEpisodes": "Temporadas e episódios",
  "title.noTrackedSeasons":
    "Ainda não há temporadas monitoradas para esta série.",
  "title.fetchingData": "Buscando dados",
  "title.noFilesTracked": "Nenhum arquivo rastreado.",
  "title.noFilesTrackedHint":
    "Execute uma varredura da biblioteca para detectar arquivos no disco.",
  "title.configureRootFoldersHint":
    "Configure suas pastas raiz de dados nas configurações desta seção antes de escanear esta biblioteca.",
  "title.configureRootFoldersButton": "Configurar pastas raiz",
  "title.descriptionUnavailable": "Nenhuma descrição disponível.",
  "title.canon": "Canônico",
  "title.mixed": "Misto",
  "title.specials": "Especiais",
  "title.seasonNumber": "Temporada {{number}}",
  "title.episodeRange": "Episódios {{start}} - {{end}}",
  "title.episodeCountOne": "{{count}} episódio",
  "title.episodeCountOther": "{{count}} episódios",
  "title.noReleasesFound": "Nenhum lançamento encontrado para {{name}}.",
  "title.searchNeedsDownloadClientTitle":
    "A pesquisa requer um cliente de download",
  "title.searchNeedsDownloadClientDescription":
    "Configure pelo menos um cliente de download antes de usar a pesquisa ou a pesquisa interativa nesta página de título.",
  "title.searchNeedsDownloadClientAction": "Abrir clientes de download",
  "title.qualityProfile": "Perfil de qualidade",
  "title.rootFolder": "Pasta raiz",
  "title.defaultRootFolder": "Padrão ({{path}})",
  "title.inheritDefault": "Herdar padrão",
  "title.monitoredSection": "{{facet}} monitorados",
  "title.searchReleasesAction": "Search Releases",
  "title.queueLatest": "Baixar mais recente",
  "search.addConfigRequiredAudio": "Idioma de áudio obrigatório",
  "search.addConfigPreferredAudio": "Idioma de áudio preferido",
  "search.addConfigAudioChoose": "Escolher idiomas",
  "search.addConfigAudioRequireNone": "Não exigir nenhum",
  "title.preferredAudioLanguages": "Idiomas de áudio preferidos",
  "error.reason.SETTINGS_AUDIO_LANGUAGE_UNKNOWN":
    "O Scryer não reconhece esse idioma de áudio.",
  "error.reason.SETTINGS_AUTOMATIC_BACKUP_KEY_CANNOT_CLEARED_WHILE_AUTOMATIC_BACKUPS_DISABLED":
    "A chave de backups automáticos não pode ser apagada enquanto os backups automáticos estiverem ativados. Desative primeiro os backups automáticos.",
  "error.reason.SETTINGS_DEFAULT_LIBRARY_NOT_FOUND":
    "Este tipo de mídia não tem biblioteca padrão.",
  "error.reason.SETTINGS_DEFAULT_MOVIE_AVAILABILITY_INVALID":
    "A disponibilidade padrão de filmes deve ser announced, in_cinemas ou released.",
  "error.reason.SETTINGS_DOWNLOAD_CLIENT_ROUTING_ENTRY_REQUIRES_CLIENT_ID":
    "Cada entrada de roteamento de clientes de download deve indicar um cliente de download.",
  "error.reason.SETTINGS_INDEXER_ROUTING_ENTRY_REQUIRES_INDEXER_ID":
    "Cada entrada de roteamento de indexadores deve indicar um indexador.",
  "error.reason.SETTINGS_MONITOR_SPECIALS_ONLY_VALID_ANIME_LIBRARIES":
    "“Monitorar especiais e OVAs” só está disponível para bibliotecas de anime.",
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
  "error.reason.SUBTITLES_SUBTITLE_PLUGIN_PROVIDER_TYPE_NOT_FOUND":
    "Nenhum plugin de legendas instalado oferece suporte a este tipo de provedor.",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_CONFIG_JSON_INVALID":
    "As configurações do provedor de legendas devem ser um objeto JSON válido.",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_NOT_NOT_FOUND":
    "Este provedor de legendas não está configurado.",
  "lists.refusal.routeAudioLanguageUnknown":
    "O Scryer não reconhece o idioma de áudio de uma rota.",
  "requests.requestedAudioLanguages": "Idiomas de áudio solicitados",
  "requests.requestedRequiredAudio": "Obrigatórios: {{languages}}",
  "requests.requestedPreferredAudio": "Preferidos: {{languages}}",
  "title.requiredAudioLanguages": "Idiomas de áudio obrigatórios",
  "title.originalAudioLanguagePerTitle": "Idioma original (por título)",
  "title.requiredAudioLanguagesFacetInfo":
    "Essas linguagens são aplicadas durante a seleção de versões e validação de importação para esse aspecto.",
  "title.fixMatchHeading": "Corrigir correspondência de metadados",
  "title.fixMatchAction": "Corrigir correspondência",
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
  "pendingImports.title": "Importações pendentes",
  "pendingImports.description":
    "Resolva itens incomparáveis ​​no disco para {{facet}} selecionando a correspondência correta de metadados.",
  "pendingImports.loading": "Carregando importações pendentes…",
  "pendingImports.loadFailed": "Falha ao carregar importações pendentes.",
  "pendingImports.empty": "Não há importações pendentes para esta faceta.",
  "pendingImports.path": "Caminho",
  "pendingImports.searchPlaceholder": "Pesquisar títulos de metadados",
  "pendingImports.searching": "Pesquisando metadados…",
  "pendingImports.searchFailed": "Falha ao pesquisar metadados.",
  "pendingImports.noSearchResults":
    "Nenhuma correspondência de metadados encontrada.",
  "pendingImports.searchAction": "Pesquisar e combinar",
  "pendingImports.match": "Associar",
  "pendingImports.resolveSuccess":
    "Importação pendente resolvida para {{name}}.",
  "pendingImports.resolveFailed": "Falha ao resolver importação pendente.",
  "pendingImports.prev": "Anterior",
  "pendingImports.next": "Próximo",
  "pendingImports.pageRange": "{{start}}–{{end}} / {{total}}",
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
  "nzb.searchFailed": "Falha ao pesquisar lançamentos.",
  "nzb.queue": "Fila",
  "nzb.queueAdditionalFile": "Enfileirar como arquivo adicional",
  "nzb.noConsideredResults":
    "Nenhum lançamento passou pelo perfil de qualidade.",
  "nzb.showScoringLog": "Mostrar log de pontuação",
  "nzb.hideScoringLog": "Ocultar log de pontuação",
  "nzb.score": "Pontuação",
  "nzb.size": "Tamanho",
  "nzb.scoringLog": "Log de pontuação",
  "nzb.total": "Total",
  "media.posterAlt": "Poster de {{name}}",
  "activity.history": "Histórico",
  "activity.scryerSubmitted": "Enviado pelo Scryer",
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
  "queue.state.importing": "Importing",
  "queue.state.importPending": "Importação pendente",
  "queue.state.importBlocked": "Importação bloqueada",
  "queue.state.failed": "Falhou",
  "queue.state.ignored": "Ignorado",
  "queue.state.unknown": "Desconhecido",
  "queue.manualImport": "Importar manualmente",
  "queue.manualImporting": "Adicionando à fila…",
  "queue.transfer.copying": "Copying",
  "queue.transfer.extracting": "Extracting",
  "queue.transfer.finalizing": "Finalizing",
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
  "queue.assignTitleQueued": "Título atribuído. A importação será reavaliada.",
  "queue.assignTitleFailed": "Falha ao atribuir título.",
  "queue.assignTitleBeforeImport":
    "Atribua um título antes de iniciar a importação manual.",
  "queue.ignore": "Ignorar",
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
  "queue.pause": "Pausar",
  "queue.pauseSuccess": "Download pausado.",
  "queue.pauseFailed": "Falha ao pausar o download.",
  "queue.resume": "Retomar",
  "queue.resumeSuccess": "Download retomado.",
  "queue.resumeFailed": "Falha ao retomar o download.",
  "queue.deleting": "Excluindo…",
  "queue.deleteQueued": "Remoção do downloader enfileirada.",
  "queue.deleteFailed": "Falha ao remover o download do downloader.",
  "queue.removeFromDownloader": "Remover do downloader",
  "queue.deleteConfirmTitle": "Remover do downloader",
  "queue.deleteConfirmDescription":
    "Remover este download do downloader? Ele será ignorado quando o downloader confirmar a remoção.",
  "queue.manualUnavailableForResult":
    "A fila manual não está disponível para este resultado.",
  "importHistory.retry": "Tentar importação novamente",
  "importHistory.retryHelp":
    "Reavalia os arquivos já baixados com a atribuição e o perfil de qualidade atuais. Não inicia um novo download.",
  "importHistory.retryWithPassword": "Tentar importação novamente com senha",
  "importHistory.passwordRequired": "Senha necessária",
  "importHistory.passwordPlaceholder": "Senha do arquivo",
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
  "system.jobsTitle": "Empregos",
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
  "settings.createUser": "Criar usuário",
  "settings.username": "Nome do usuário",
  "settings.password": "Senha",
  "settings.permissions": "Permissões",
  "settings.noUsers": "Nenhum usuário carregado.",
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
  "settings.indexerUpdate": "Atualizar indexador",
  "settings.indexerCreate": "Criar indexador",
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
  "settings.rules": "Regras personalizadas",
  "settings.noRulesFound": "Nenhuma regra personalizada configurada.",
  "settings.trashPacksTitle": "Pacotes de idioma TRaSH Guides",
  "settings.trashPacksHelp":
    "Pacotes somente de pontuação derivados dos TRaSH Guides. Selecione um pacote para aplicar sua política de idioma predefinida.",
  "settings.trashPackFrenchConflict":
    "“{{name}}” já está ativado. Desative-o antes de ativar outro pacote francês.",
  "settings.ruleCreate": "Criar regra",
  "settings.ruleUpdate": "Atualizar regra",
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
  "settings.ruleLibraryCommunityEmpty":
    "Nenhum pacote de regras da comunidade disponível. Atualize o registro do plugin para verificar novos pacotes.",
  "settings.subtitles": "Legendas",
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
  "settings.pp.created": "Roteiro criado.",
  "settings.pp.updated": "Roteiro atualizado.",
  "settings.pp.deleted": "Roteiro excluído.",
  "settings.pp.toggled": "Roteiro {{state}}.",
  "settings.plugins": "Plugins",
  "settings.scripts": "Scripts",
  "settings.pluginsRefresh": "Atualizar registro",
  "settings.pluginAutoUpdateEnabled":
    "Atualizar automaticamente os patches de plugins",
  "settings.pluginAutoUpdateEnabledHelp":
    "Quando ativado, a tarefa agendada “Plugin Catalog Refresh” (ou sua execução manual) atualiza os plugins oficiais para a versão de patch mais recente, por ex. 1.0.1 → 1.0.2, e instala builds otimizados da versão instalada quando houver algum disponível. As versões menores e maiores continuam sob controle do operador.",
  "settings.host": "Host",
  "settings.port": "Porta",
  "settings.baseUrl": "URL base",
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
    "Failed to install plugin '{{name}}': {{reason}}",
  "status.pluginRevertedToBundled":
    "O plugin '{{name}}' voltou para a versão integrada.",
  "status.pluginUninstalled": "Plugin '{{name}}' desinstalado.",
  "status.pluginUpgraded": "Plugin '{{name}}' atualizado para v{{version}}.",
  "status.pluginAutoUpdateSettingsSaved":
    "Configuração de atualização automática de plugins salva.",
  "status.pluginToggled": "Plugin '{{name}}' {{state}}.",
  "form.indexerNamePlaceholder": "Meu indexador Newznab",
  "form.providerTypePlaceholder": "Tipo de provedor",
  "form.apiKeyInputPlaceholder": "chave da API",
  "form.apiKeyStoredPlaceholder": "armazenada (deixe em branco para manter)",
  "form.usernamePlaceholder": "nome de usuário",
  "form.passwordPlaceholder": "senha",
  "form.newPasswordPlaceholder": "nova senha",
  "form.indexerValidation":
    "Nome, tipo de provedor e URL base são obrigatórios.",
  "qualityProfile.noProfilesFound": "Nenhum perfil encontrado.",
  "qualityProfile.editProfile": "Editar perfil de qualidade",
  "qualityProfile.profileNameLabel": "Nome do perfil",
  "qualityProfile.qualityTiersAndArchival":
    "Níveis de qualidade e qualidade de arquivo",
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
  "qualityProfile.personaAudiophile": "Audiophile",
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
  "episode.recap": "Recap",
  "episode.titleTba": "A anunciar",
  "episode.special": "Especial",
  "episode.ova": "OVA",
  "episode.ona": "ONA",
  "episode.alternate": "Alternativo",
  "mediaFile.pendingScan": "Verificação pendente",
  "mediaFile.scanFailed": "Verificação falhou",
  "mediaFile.primary": "Principal",
  "mediaFile.additional": "Adicional",
  "mediaFile.makePrimary": "Tornar principal",
  "mediaFile.audioCount": "{{count}} Áudio",
  "mediaFile.subtitleCount": "{{count}} Legendas",
  "mediaFile.delete": "Excluir arquivo",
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
  "subtitle.providerUnavailableTitle": "Serviço de legendas indisponível",
  "subtitle.providerUnavailableBody":
    "O serviço de legendas está indisponível para este arquivo no momento.",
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
  "settings.monitorSpecialsLabel": "Monitorar especiais e OVAs",
  "settings.monitorSpecialsDescription":
    "Monitorar automaticamente episódios especiais e OVAs ao adicionar anime",
  "settings.interSeasonMoviesLabel": "Filmes entre temporadas",
  "settings.interSeasonMoviesDescription":
    "Criar entradas narrativas para filmes canônicos entre temporadas",
  "settings.monitorFillerMoviesLabel": "Monitorar filmes de preenchimento",
  "settings.monitorFillerMoviesDescription":
    "Incluir filmes classificados como filler na fila de download",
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
  "settings.nfoWriteOnImportLabel": "Gravar NFO ao importar",
  "settings.nfoWriteOnImportDescription":
    "Gravar arquivos de metadados .nfo compatíveis com Kodi/Jellyfin/Emby junto à mídia importada; um arquivo .nfo existente nunca é sobrescrito",
  "settings.plexmatchWriteOnImportLabel": "Gravar .plexmatch ao importar",
  "settings.plexmatchWriteOnImportDescription":
    "Gravar arquivos de dica do Plex para correspondência precisa de séries sem adivinhar nomes",
  "settings.minAvailabilityLabel": "Disponibilidade mínima",
  "settings.minAvailability.announced": "Anunciado",
  "settings.minAvailability.in_cinemas": "Nos cinemas",
  "settings.minAvailability.released": "Lançado",
  "status.titleRequired": "O título é obrigatório.",
  "status.facetRequired": "O tipo é obrigatório.",
  "status.catalogAddSuccess": "{{name}} adicionado ao catálogo.",
  "status.catalogAddSuccessAutoSearch":
    "{{name}} adicionado ao catálogo. Pesquisa automática adicionada à fila.",
  "status.queueSuccess": "{{name}} adicionado à fila",
  "status.primaryMovieFileUpdated": "Arquivo principal do filme atualizado",
  "status.queuedLatest": "Último lançamento adicionado à fila para {{name}}",
  "status.nothingFound": "Nenhum resultado encontrado.",
  "status.searchingTvdb": 'Pesquisando metadados TVDB por "{{query}}".',
  "status.foundTvdb": "{{count}} resultado(s) encontrado(s) no TVDB.",
  "status.foundNzb": "{{count}} resultado(s) encontrado(s) no NZBGeek.",
  "status.renamePreviewGenerated":
    "Visualização de renomeação pronta: {{renamable}} de {{total}} arquivo(s) podem ser renomeados.",
  "status.releaseMissingCandidateToken":
    "A versão selecionada não tem um token de candidato verificado.",
  "status.deleteCatalogConfirm":
    "Remover {{name}} do catálogo? Use a opção abaixo para também remover os arquivos locais.",
  "status.titleMatchUpdated": "Correspondência atualizada para {{name}}.",
  "status.languageChanged": "Idioma da interface definido para {{language}}.",
  "status.editingIndexer": "Editando indexador {{name}}",
  "status.editingDownloadClient": "Editando cliente de download {{name}}",
  "status.deletingUser": "Excluir usuário {{name}}?",
  "status.deletingUserListsWarning":
    "As listas que este usuário segue e o histórico de sincronização delas também são excluídos.",
  "status.deletingIndexer": "Excluir indexador {{name}}?",
  "status.userRequired": "Nome de usuário e senha são obrigatórios.",
  "status.passwordRequired": "A senha é obrigatória.",
  "status.failedToCreate": "Falha ao criar o item.",
  "status.failedToDelete": "Falha ao excluir o item.",
  "status.failedToLoad": "Falha ao carregar os dados.",
  "status.failedToUpdate": "Falha ao atualizar o item.",
  "status.indexerCreated": "Indexador salvo.",
  "status.indexerUpdated": "Indexador atualizado.",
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
  "status.ruleCreated": "Regra salva.",
  "status.ruleUpdated": "Regra atualizada.",
  "status.ruleDeleted": "Regra {{name}} excluída.",
  "status.ruleToggled": "Regra {{name}} {{state}}.",
  "status.editingRule": "Editando regra {{name}}",
  "status.deletingRule": "Excluir regra {{name}}?",
  "status.downloadClientCreated": "Cliente de download salvo.",
  "status.downloadClientUpdated": "Cliente de download atualizado.",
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
  "status.apiError": "A solicitação falhou",
  "user.created": "Usuário {{name}} criado.",
  "user.permissionsUpdated": "Permissões atualizadas para {{name}}.",
  "user.passwordUpdated": "Senha atualizada para {{name}}.",
  "profile.accountInfo": "Conta",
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
  "profile.passkeyDeleteFailed": "Falha ao remover a passkey.",
  "profile.passkeyOperationFailed": "A solicitação de passkey falhou.",
  "auth.signIn": "Entrar",
  "auth.signingIn": "Entrando…",
  "auth.username": "Nome do usuário",
  "auth.password": "Senha",
  "auth.passkeySigningIn": "Entrando com passkey…",
  "auth.passkeyUnsupported": "Este navegador não oferece suporte a passkeys.",
  "auth.passkeyCancelled": "A solicitação de passkey foi cancelada.",
  "auth.logoutButton": "Sair",
  "nav.wanted": "Procurados",
  "wanted.title": "Itens procurados",
  "wanted.refreshing": "Atualizando…",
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
  "wanted.decision.qualityBlocked": "Bloqueado pela qualidade",
  "wanted.decision.episodeAvailabilityBlocked": "Aguardando a data de exibição",
  "wanted.decision.upgradeRejected": "Upgrade rejeitado",
  "wanted.decision.pendingDelay": "Atraso pendente",
  "wanted.decision.alreadyActive": "Já ativo",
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
  "wanted.decDelta": "Delta",
  "wanted.decSize": "Tamanho",
  "wanted.decDate": "Data",
  "wanted.tabWanted": "Itens procurados",
  "wanted.tabCutoff": "Corte não atingido",
  "cutoff.title": "Upgrades",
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
  "settings.notificationChannelUpdate": "Atualizar canal",
  "settings.notificationSubscriptionCreate": "Adicionar assinatura",
  "settings.notificationSubscriptionUpdate": "Atualizar assinatura",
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
    "Import Complete is the usual post-import Jellyfin / Silo scan trigger. Only Jellyfin / Silo events that can refresh the library are available here.",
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
  "pending.forceGrab": "Baixar agora",
  "pending.dismiss": "Dispensar",
  "pending.grabbed": "Lançamento baixado.",
  "pending.dismissed": "Lançamento dispensado.",
  "setup.welcomeTitle": "Bem-vindo ao Scryer",
  "setup.welcomeDescription": "Vamos configurar o essencial para começar.",
  "setup.freshSetup": "Configurar do zero",
  "setup.freshSetupDescription":
    "Configure caminhos de mídia, instale provedores como qBittorrent e adicione clientes e indexadores passo a passo.",
  "setup.importSetup": "Importar do Sonarr / Radarr",
  "setup.importSetupDescription":
    "Traga sua configuração existente para o Scryer.",
  "setup.stepPersona": "Persona",
  "setup.stepMediaPaths": "Caminhos de mídia",
  "setup.stepPlugins": "Plugins",
  "setup.stepDownloadClient": "Cliente de download",
  "setup.stepIndexer": "Indexador",
  "setup.stepSummary": "Resumo",
  "setup.stepConnect": "Conectar",
  "setup.personaTitle": "Preferências de qualidade",
  "setup.personaDescription":
    "Escolha um alvo de qualidade e foco de pontuação para cada tipo de conteúdo.",
  "setup.facetMovies": "Filmes",
  "setup.facetSeries": "Séries",
  "setup.facetAnime": "Anime",
  "setup.qualityTarget": "Qualidade",
  "setup.scoringFocus": "Persona",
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
  "setup.mediaPathsTitle": "Onde sua mídia está armazenada?",
  "setup.mediaPathsDescription":
    "Defina as pastas raiz onde o Scryer organizará seus filmes e séries.",
  "setup.moviesPath": "Caminho de filmes",
  "setup.seriesPath": "Caminho de séries",
  "setup.animePath": "Caminho de anime",
  "setup.optional": "(opcional)",
  "setup.browse": "Navegar",
  "setup.mediaPathNotReachable": "Ainda não acessível",
  "setup.mediaPathsNotReachableWarning":
    "Alguns caminhos de mídia ainda não estão acessíveis. Eles foram salvos e podem ser alterados depois em Configurações.",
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
  "setup.summaryPersona": "Persona",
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
  "setup.apiKeyMasked":
    "Sonarr/Radarr oculta esta chave da API. Digite-a manualmente para continuar a importação:",
  "settings.runSetupWizard": "Executar assistente de configuração",
  "history.title": "Histórico",
  "history.empty": "Nenhum evento no histórico",
  "history.event": "Evento",
  "history.titleColumn": "Título",
  "history.date": "Data",
  "history.allEvents": "Todos os eventos",
  "history.grabbed": "Obtido",
  "history.downloadFailed": "Falha no download",
  "history.blocklisted": "Bloqueado",
  "history.imported": "Importado",
  "history.importFailed": "Falha na importação",
  "history.importSkipped": "Importação ignorada",
  "history.importRejectedByRule": "Rejeitada por regra",
  "history.downloadCompleted": "Baixado",
  "history.fileDeleted": "Excluído",
  "history.fileRestored": "Restaurado",
  "history.fileRenamed": "Renomeado",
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
  "settings.recycleBin": "Lixeira",
  "settings.recycleBinEnabled": "Ativar lixeira",
  "settings.recycleBinEnabledHelp":
    "Arquivos de mídia excluídos e substituídos vão para a lixeira antes da remoção permanente.",
  "settings.recycleBinEnabledReadonly":
    "O status da lixeira é controlado por usuários que podem gerenciar a configuração.",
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
  "status.recycleBinSettingsSaved": "Configurações da lixeira salvas.",
  "settings.recycleBinPathExistingItems":
    "Ao mudar a pasta, os itens que já estão na lixeira são movidos para a nova pasta. Um item que não puder ser movido permanece na pasta anterior e é listado aqui após salvar.",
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
  "settings.lifecycleRuleView": "Ver",
  "settings.lifecycleRuleViewTitle": "Ver regra integrada",
  "settings.lifecycleRuleSystemOwnedNote":
    "Esta regra vem com o Scryer e não pode ser editada. Altere o estado dela na lista de regras.",
  "settings.lifecycleRuleGraceDays": "Dias de carência",
  "settings.lifecycleRuleGraceDaysHelp":
    "Dias após a primeira correspondência da regra até que a ação seria executada (nenhuma ação é executada ainda).",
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
  "settings.refLifecycleSeasonId": "ID da temporada em decisão.",
  "settings.refLifecycleEpisodeId": "ID do episódio em decisão.",
  "settings.refLifecycleStorageRootId": "ID da raiz configurada.",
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
  "move.destinationRootHelp":
    "Alterar o destino abre o fluxo de movimentação em vez de salvar o título.",
  "move.destinationNoSelection": "Nenhum título selecionado.",
  "move.destinationMixedSourceLibraries":
    "A seleção abrange várias bibliotecas; mova uma biblioteca por vez.",
  "move.destinationCrossLibraryNotice":
    "Estes títulos saem da biblioteca atual e passam a fazer parte de {{library}}.",
  "move.destinationLibraryInMoveWorkflow":
    "Escolha outra biblioteca no fluxo de movimentação, depois de selecionar uma raiz de destino.",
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
  "indexerSearch.health.skipped": "ignorado",
  "indexerSearch.skipReason.indexerDisabled": "O indexador está desativado",
  "indexerSearch.skipReason.temporarilyDisabled": "Desativado temporariamente",
  "indexerSearch.skipReason.temporarilyDisabledUntil":
    "Desativado temporariamente até {{time}}",
  "indexerSearch.skipReason.backedOff": "Em pausa após falhas recentes",
  "indexerSearch.skipReason.backedOffUntil": "Em pausa até {{time}}",
  "indexerSearch.skipReason.noTextSearch":
    "Não oferece suporte a busca por texto",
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
  "indexerSearch.protocol.nzb": "NZB",
  "indexerSearch.protocol.torrent": "Torrent",
  "indexerSearch.protocol.http": "HTTP",
  "indexerSearch.detail.title": "Detalhes do lançamento",
  "indexerSearch.detail.publishDate": "Publicado",
  "indexerSearch.detail.releaseGroup": "Grupo de lançamento",
  "indexerSearch.detail.openOnIndexer": "Abrir no indexador",
  "indexerSearch.detail.notAvailable": "Não informado",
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
  "grabDialog.client": "Cliente de download",
  "grabDialog.client.placeholder": "Escolha um cliente de download",
  "grabDialog.client.none": "Nenhum cliente de download está habilitado.",
  "grabDialog.importPath": "Caminho de importação",
  "grabDialog.importPath.clientDefault": "padrão do cliente de download",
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
  "settings.requestDecisionHeld": "retida",
  "search.keepFor": "Manter por",
  "search.keepForForever": "Para sempre",
  "search.keepForDays": "{{count}} dias",
  "search.keepForCustom": "Um número de dias…",
  "search.keepForCustomLabel": "Dias de retenção",
  "search.keepForHelp":
    "Por quanto tempo o Scryer guarda esta mídia para você. Quando o prazo acaba, uma regra de ciclo de vida pode removê-la; guardar para sempre nunca expira.",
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
    "No tags are defined yet. An administrator defines them in Settings > Tags.",
  "title.bulkAddTags": "Adicionar tags",
  "title.bulkRemoveTags": "Remover tags",
  "title.catalogFilters.themes": "Temas",
  "title.catalogFilters.selectThemes": "Selecionar temas...",
  "title.catalogFilters.userTags": "Tags",
  "title.catalogFilters.selectUserTags": "Selecionar tags...",

  // Series-movie tags and the lifecycle tag actions (WP4). The long-form
  // sentences carry the English string where no translation is available yet,
  // the same way the WP3 block above does.
  "settings.titleTagSeriesMovieCount": "Filmes da série",
  "settings.lifecycleActionAddTags": "Adicionar tags",
  "settings.lifecycleActionRemoveTags": "Remover tags",
  "settings.lifecycleTemplateTaggedForRemovalTitle": "Marcado para remoção",
  "settings.lifecycleTemplateTaggedForRemovalDescription":
    'Caution: this template deletes the title and its files. It matches anything carrying the "remove" tag, after a week\'s grace, so tagging a title by hand is the whole trigger and untagging it inside the week calls the deletion off. Define "remove" in Settings > Tags first.',
  "settings.lifecycleTemplateFlagForReviewTitle": "Marcar para revisão",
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
    "Inferido a partir do nome da faixa porque a faixa não tem campo de idioma.",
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
  "lists.filter.ratingScale": "Fonte da nota",
  "lists.filter.ratingPlaceholder": "Qualquer",
  "lists.filter.scale.tmdb": "TMDB",
  "lists.filter.scale.imdb": "IMDb",
  "lists.filter.releaseYear": "Ano de lançamento",
  "lists.filter.yearFrom": "De",
  "lists.filter.yearTo": "Até",
  "lists.filter.excludeGenres": "Ignorar gêneros",
  "lists.filter.excludeGenresPlaceholder": "horror, documentary",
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
  "lists.exclusions.addHeading": "Excluir um título",
  "lists.exclusions.titleLabel": "Título",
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
  "settings.refLifecycleWatcherUserId": "ID do usuário do Scryer.",
  "settings.refLifecycleWatchProgressUserId": "ID do usuário do Scryer.",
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
  "lists.tab.personal": "Pessoais",
  "lists.accounts.heading": "Suas contas",
  "lists.accounts.copy":
    "Conecte uma conta para seguir suas listas privadas e de títulos para assistir. Só você pode ver suas contas e listas pessoais.",
  "lists.accounts.connect": "Conectar",
  "lists.accounts.connected": "Conectada",
  "lists.accounts.reconnect": "Reconectar",
  "lists.accounts.waiting":
    "Conclua a autorização na janela do provedor. A aprovação é verificada automaticamente.",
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
  "settings.refLifecycleFactsWatchedByAnyone":
    "Se alguém com conta em um servidor de mídia conectado reproduziu o item, vinculado ao Scryer ou não; não identifica ninguém",
  "settings.refLifecycleFactsLastWatchedByAnyoneAt":
    "Quando alguém com conta em um servidor de mídia conectado reproduziu o item pela última vez",
  "settings.refLifecycleFactsWatchedByAnyoneValue":
    "True quando qualquer conta em um servidor de mídia habilitado o reproduziu, esteja ou não vinculada a um usuário do Scryer; para temporadas e séries, qualquer episódio exibido conta. Desconhecido com o motivo audience_not_read até que uma sincronização nas últimas 48 horas tenha lido todas as contas de todas as conexões habilitadas, e com os motivos habituais sempre que os fatos de exibição forem desconhecidos.",
  "settings.refLifecycleFactsLastWatchedByAnyoneAtValue":
    "Carimbo de data/hora RFC3339 da reprodução mais recente por qualquer conta; ausente com o motivo never_watched quando ninguém o reproduziu, e desconhecido com o motivo play_time_missing (episode_play_time_missing para temporadas e séries) quando uma reprodução não tem horário registrado, ou audience_not_read quando nem todas as contas foram lidas",
  "settings.lifecyclePreviewFacts": "Fatos que a regra leu",
  "uiText.mON": "Monitor.",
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
  "qualityProfile.decidedBy": "Decidido por: {{step}}",
  "qualityProfile.cutoffScore": "Pontuação de corte",
  "qualityProfile.cutoffScoreInfo":
    "Quando o arquivo no disco atinge esta pontuação, o perfil para de procurar atualizações. Deixe vazio para não usar pontuação de corte.",
  "qualityProfile.cutoffScorePlaceholder": "Sem pontuação de corte",
  "qualityProfile.decisionStepDrag": "Arraste para reordenar {{value}}",
  "qualityProfile.decisionStepMoveUp": "Mover {{value}} para cima",
  "qualityProfile.decisionStepMoveDown": "Mover {{value}} para baixo",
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
};

export default pt_BR;

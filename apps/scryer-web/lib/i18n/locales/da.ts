import type { LocaleDictionary } from "../types";

const da: LocaleDictionary = {
  "settings.defaultMonitorType": "Standardovervågning for nye titler",
  "settings.defaultMonitorTypeHelp":
    "Det indledende valg, når en titel tilføjes eller anmodes om. Eksisterende titler og listeabonnementer ændres ikke.",
  "settings.libraryDefaultTitleTags": "Mærker for nye titler",
  "settings.libraryDefaultTitleTagsHelp":
    "Føjes til alle titler, der tilføjes til dette bibliotek, manuelt, fra en liste eller ved at godkende en anmodning. Titler fundet ved en biblioteksscanning og titler, der allerede er her, ændres ikke.",
  "settings.oauthJellyfinCallbackCopied": "Jellyfin-callback-URL kopieret.",
  "settings.oauthClientIdCopied": "OAuth-klient-id kopieret.",
  "status.copyFailedSelected":
    "Kunne ikke kopiere. Teksten er markeret; tryk på Ctrl+C eller ⌘C.",
  "status.copyFailed":
    "Kunne ikke kopiere: browseren nægtede adgang til udklipsholderen.",
  "pendingImports.conflict.returnToConflicts": "Tilbage til mappekonflikter",
  "error.reason.LIBRARY_RENAME_ADDITIONAL_FOLDER_MOVE_BLOCKED":
    "Denne omdøbning af mappen ville efterlade en ekstra filmfil uden for titelmappen. Behold mappenavnet, eller flyt titlen med dens ekstra filer, før du omdøber.",
  "pendingImports.conflict.taskMissing":
    "Denne løsningsopgave er ikke længere tilgængelig. Se dens placeringshandlinger under Aktivitet, eller luk dette fremskridtspanel.",
  "pendingImports.conflict.hideProgress": "Skjul fremskridt",
  "pendingImports.conflict.showFiles": "Vis filer",
  "pendingImports.conflict.sampledFiles":
    "Kun et udsnit af stierne vises; antallene omfatter alle filer.",
  "pendingImports.conflict.ownershipHelp":
    "Denne titel ejer allerede {{folder}}. Forhåndsvis »Overtag alle« eller »Behold én« for at afklare dens mapper, eller brug »Ret match«, hvis mappen hører til en anden titel.",
  "error.reason.LOCATION_CONFLICT_SELECTION_INVALID":
    "Vælg ventende mappekonflikter, der skal løses.",
  "error.reason.LOCATION_CONFLICT_NOT_FOUND":
    "En valgt konflikt findes ikke længere. Opdater siden.",
  "error.reason.LOCATION_CONFLICT_UNSUPPORTED":
    "Denne konflikt kan ikke løses med dette forløb.",
  "error.reason.LOCATION_CONFLICT_PATH_MISSING":
    "En konfliktfil eller -mappe findes ikke længere. Genopret adgangen, eller scan biblioteket igen.",
  "error.reason.LOCATION_CONFLICT_PATH_NOT_DIRECTORY":
    "En konfliktmappesti peger på en fil i stedet for en mappe.",
  "error.reason.LOCATION_CONFLICT_PATH_PERMISSION_DENIED":
    "Scryer har ikke tilladelse til at læse en konfliktfil eller -mappe.",
  "error.reason.LOCATION_CONFLICT_PATH_IO_FAILED":
    "En konfliktfil eller -mappe kunne ikke læses. Kontrollér adgangen til lageret, og opdater forhåndsvisningen.",
  "error.reason.LOCATION_CONFLICT_PLAN_FAILED":
    "Forhåndsvisningen af konflikten kunne ikke forberedes. Opdater forhåndsvisningen, og se serverens logfiler, hvis det stadig mislykkes.",
  "pendingImports.conflict.actionableCount":
    "{{failed}} kan ikke løses og springes over.",
  "error.reason.LOCATION_CONFLICT_FOLDER_UNSAFE":
    "En mappe ligger uden for de tilladte rodmapper eller kan ikke tilgås sikkert.",
  "error.reason.LOCATION_CONFLICT_OWNERSHIP_CHANGED":
    "Ejerskabet af mappen er ændret. Opdater forhåndsvisningen.",
  "error.reason.LOCATION_CONFLICT_MEDIA_MISSING":
    "De medier, der skal bruges til at løse denne konflikt, mangler.",
  "error.reason.LOCATION_CONFLICT_PLAN_CHANGED":
    "Filer eller ejerskab af mapper er ændret. Opdater forhåndsvisningen, før du anvender.",
  "error.reason.LOCATION_CONFLICT_PERMANENT_CONFIRMATION_REQUIRED":
    "Bekræft de viste permanente sletninger, før du fortsætter.",
  "error.reason.LOCATION_CONFLICT_FILE_CHANGED":
    "En fil er ændret siden forhåndsvisningen. Opdater forhåndsvisningen.",
  "error.reason.LOCATION_CONFLICT_RECYCLE_UNAVAILABLE":
    "Papirkurvens placering er ikke tilgængelig. Genopret adgangen, og prøv igen.",
  "error.reason.LOCATION_CONFLICT_FOLDER_HOLDS_OTHER_WORKS":
    "En konfliktmappe indeholder en film, der angiver en anden titel. Flyt hver film til sin egen mappe, og opdater derefter forhåndsvisningen.",
  "error.reason.LOCATION_CONFLICT_MULTI_PART_MEDIA":
    "Denne titel er delt i flere dele, så hvis én fil beholdes, fjernes de andre. Brug »Overtag alle« i stedet.",
  "pendingImports.conflict.select": "Vælg konflikt",
  "pendingImports.conflict.adoptAll": "Overtag alle",
  "pendingImports.conflict.keepOne": "Behold én",
  "pendingImports.conflict.title": "Løs mappekonflikter",
  "pendingImports.conflict.policy": "Regel for medier",
  "pendingImports.conflict.leftovers": "Resterende filer",
  "pendingImports.conflict.preserveAll": "Bevar alle filer",
  "pendingImports.conflict.mediaOnly": "Bevar kun mediefiler",
  "pendingImports.conflict.preview": "Opdater forhåndsvisning",
  "pendingImports.conflict.sampled":
    "Dette er et udsnit. Antallene omfatter hele markeringen.",
  "pendingImports.conflict.titleColumn": "Titel",
  "pendingImports.conflict.primary": "Primær fil",
  "pendingImports.conflict.moveBytes": "Skal flyttes",
  "pendingImports.conflict.recycleBytes": "Til papirkurven",
  "pendingImports.conflict.leftoverFiles": "Resterende filer",
  "pendingImports.conflict.renamedFiles": "{{count}} omdøbt",
  "pendingImports.conflict.filesBytes": "{{count}} filer · {{bytes}}",
  "pendingImports.conflict.filesBytes.one": "{{count}} fil · {{bytes}}",
  "pendingImports.conflict.apply": "Anvend løsning",
  "pendingImports.conflict.permanentTitle": "Slet filer permanent?",
  "pendingImports.conflict.permanentDescription":
    "Der er ikke angivet nogen papirkurv. De {{count}} forhåndsviste filer ({{bytes}}) slettes permanent. Dette kan ikke fortrydes.",
  "pendingImports.conflict.permanentDescription.one":
    "Der er ikke angivet nogen papirkurv. Den forhåndsviste fil ({{bytes}}) slettes permanent. Dette kan ikke fortrydes.",
  "pendingImports.conflict.permanentConfirm": "Slet permanent",
  "pendingImports.conflict.previewFailed":
    "Kunne ikke forhåndsvise disse konflikter. Prøv igen.",
  "pendingImports.conflict.applyFailed":
    "Kunne ikke starte løsningen af konflikterne. Opdater forhåndsvisningen, og prøv igen.",
  "pendingImports.conflict.progress":
    "{{settled}} af {{total}} konflikter afklaret; {{failed}} mislykkedes.",
  "pendingImports.conflict.completed":
    "Løsningen er færdig: {{settled}} af {{total}} afklaret; {{failed}} mislykkedes.",
  "pendingImports.conflict.progressUnavailable":
    "Fremskridt er midlertidigt utilgængeligt. Baggrundsopgaven kan fortsætte; se Aktivitet.",
  "pendingImports.conflict.operation": "Vis handling {{id}}",
  "pendingImports.conflict.selectPage": "Vælg konflikter på denne side",
  "pendingImports.conflict.selected": "{{count}} valgt",
  "pendingImports.conflict.selectedConflicts": "{{count}} er mappekonflikter",
  "pendingImports.conflict.selectedConflicts.one":
    "{{count}} er en mappekonflikt",
  "pendingImports.conflict.resolveSelected": "Løs valgte",
  "move.operationType.FOLDER_CONSOLIDATION": "Samling af mapper",
  "move.operationType.FOLDER_KEEP_ONE": "Behold én mappe",
  "settings.copyVerificationTitle": "Verificering af kopier",
  "settings.copyVerificationScope":
    "Gælder import fra downloadklienter og flytning af biblioteker og rodmapper. »Hurtig« er standard. Vælg »Fuld«, når du flytter fra en disk, du vil slette.",
  "error.reason.MEDIA_UNVERIFIED_REPLACEMENT":
    "Mediet kunne ikke verificeres, så det kan ikke erstatte en eksisterende biblioteksfil.",
  "error.reason.MEDIA_REFERENCES_REQUIRE_REVIEW":
    "Denne playliste eller ledsagefil skal gennemgås, fordi den kan afhænge af andre filer.",
  "error.reason.MEDIA_PROBE_IO_FAILED":
    "Mediet kunne ikke læses. Kontrollér adgangen til kilden, og prøv igen.",
  "error.reason.MEDIA_PROBE_MALFORMED":
    "Mediets struktur er misdannet. Gennemgå kildefilen før import.",
  "error.reason.MEDIA_PROBE_ENCRYPTED":
    "Mediet er krypteret og kunne ikke verificeres.",
  "error.reason.MEDIA_PROBE_CONTAINER_TRUNCATED":
    "Filen er kortere, end dens container angiver, så en del af den mangler. Importen venter på gennemgang.",
  "error.reason.MEDIA_PROBE_CONTAINER_TRUNCATED_DETAIL":
    "Containeren ({{structure}}) angiver {{declaredEnd}}, men filen er {{fileLength}}, så {{missingBytes}} mangler. Importen venter på gennemgang.",
  "media.extentStructure.matroskaSegment": "Matroska-segment",
  "media.extentStructure.matroskaSeekEntry": "Matroska-søgepost",
  "media.extentStructure.mp4TopLevelBox": "MP4-boks på øverste niveau",
  "media.extentStructure.mp4SampleTable": "MP4-sampletabel",
  "media.extentStructure.riffSize": "RIFF-headerstørrelse",
  "media.extentStructure.aviMovi": "AVI movi-liste",
  "media.extentStructure.aviIndex": "AVI-indeks",
  "media.extentStructure.unknown": "ukendt struktur",
  "error.reason.MEDIA_IMPORT_MATCHES_BAD_FILE":
    "Denne fil er markeret som dårlig for titlen, så den blev ikke importeret.",
  "error.reason.MEDIA_BAD_FILE_LOOKUP_FAILED":
    "Titlens dårlige filer kunne ikke kontrolleres, så importen venter på gennemgang.",
  "error.reason.MEDIA_UPGRADE_REPLACES_BAD_FILE":
    "Dette ville erstatte en fil, der er markeret som dårlig for titlen, så den venter på gennemgang.",
  "error.reason.MEDIA_REMEDIATION_NOT_AVAILABLE":
    "Denne rapport kan ikke bruges til den valgte handling.",
  "error.reason.MEDIA_RECYCLE_FAILED": "Filen kunne ikke slettes.",
  "error.reason.MEDIA_DETAILS_TOO_LONG":
    "Detaljerne er for lange. Brug højst 4096 tegn.",
  "error.reason.MEDIA_REASON_REQUIRES_DETAILS":
    "Beskriv problemet, når årsagen er »Noget andet«.",
  "error.reason.MEDIA_REASON_UNKNOWN": "Den rapportårsag genkendes ikke.",
  "error.reason.MEDIA_RECYCLE_HARDLINKED_FILE":
    "Denne fil har andre hårde links, så sletning ville ikke frigøre den. Markér den som dårlig i stedet.",
  "error.reason.MEDIA_RECYCLE_HARDLINKED_DOWNLOAD_COPY":
    "Denne fil er hårdt linket til sin downloadkopi. Slet begge navne, eller annuller.",
  "error.reason.MEDIA_RECYCLE_UNSUPPORTED_PLATFORM":
    "Sletning af en rapporteret fil understøttes ikke på denne platform. Markér den som dårlig i stedet.",
  "error.reason.MEDIA_RESTORE_MATCHES_BAD_FILE":
    "Dette element er en fil, der er markeret som dårlig for sin titel. Bekræft for at gendanne den og fjerne markeringen.",
  "error.reason.METADATA_GATEWAY_CLOCK_SKEW":
    "Scryer kan ikke oprette forbindelse til metadata-gatewayen, fordi dit systemur går mere end 5 minutter forkert. Synkroniser dit systemur, og genstart Scryer.",
  "initialAuth.title": "Konfigurer adgang til Scryer",
  "initialAuth.description":
    "Før du fortsætter, skal du vælge, om denne instans kræver login.",
  "initialAuth.choose": "Hvordan skal folk få adgang til Scryer?",
  "initialAuth.passwordMode": "Kræv en administratoradgangskode",
  "initialAuth.noAuthMode": "Fortsæt uden godkendelse",
  "initialAuth.environment":
    "Dit opstartsmiljø begrænser de tilgængelige godkendelsestilstande.",
  "initialAuth.admin":
    "Angiv adgangskoden for admin. Brug mindst {{minLength}} tegn.",
  "initialAuth.password": "Ny adgangskode",
  "initialAuth.confirm": "Bekræft adgangskode",
  "initialAuth.mismatch": "Adgangskoderne stemmer ikke overens.",
  "initialAuth.acknowledge":
    "Jeg forstår, at alle, der kan nå denne instans uden godkendelse, kan handle som administrator. Eksisterende netværksbegrænsninger gælder stadig.",
  "initialAuth.networkHeading": "Hvem kan nå Scryer?",
  "initialAuth.networkLocal": "Kun denne computer",
  "initialAuth.networkLocalBody": "Kan nås på localhost.",
  "initialAuth.networkOther": "Andre computere kan tale med Scryer",
  "initialAuth.networkOtherBody":
    "Andre enheder på dit netværk kan nå Scryer. Træder i kraft efter en genstart.",
  "initialAuth.networkContainer":
    "Netværksadgangen bestemmes af de porte, din container udgiver.",
  "initialAuth.networkEnvironment":
    "Denne installation fastlåser Scryers adresse med SCRYER_BIND.",
  "initialAuth.noAuthNetworkWarning":
    "Uden godkendelse får alle på dit netværk, der kan nå Scryer, fuld administratoradgang, og adgang uden godkendelse fra andre computere er forældet. Hvis andre computere skal bruge Scryer, så vælg »Kræv en administratoradgangskode« i stedet.",
  "initialAuth.restartTitle": "Genstart Scryer",
  "initialAuth.restartBody":
    "Konfigurationen er gemt. Andre computere kan nå Scryer, når den er genstartet.",
  "initialAuth.restartNow": "Genstart nu",
  "initialAuth.restartLater": "Genstart senere",
  "initialAuth.restarting": "Genstarter Scryer…",
  "initialAuth.restartUnreachable":
    "Scryer har ikke svaret i 45 sekunder. Kontrollér serverens output, og genindlæs derefter denne side.",
  "initialAuth.code": "Konfigurationskode",
  "initialAuth.codeHelp":
    "Find engangskoden i serverkonsollen eller i output fra containeren/tjenesten. På desktop skal du åbne logs/console.log i Scryers datamappe. En genstart af Scryer erstatter koden.",
  "initialAuth.continue": "Gem adgangskode og fortsæt",
  "initialAuth.continueWithout": "Bekræft uden godkendelse og fortsæt",
  "initialAuth.saving": "Gemmer…",
  "initialAuth.loadFailed":
    "Status for konfiguration af godkendelse kunne ikke indlæses. Prøv igen for at fortsætte.",
  "initialAuth.retry": "Prøv igen",
  "initialAuth.saveFailed": "Konfigurationen af godkendelse kunne ikke gemmes.",
  "initialAuth.required":
    "Fuldfør konfigurationen af godkendelse, før du fortsætter.",
  "initialAuth.alreadyCompleted":
    "Konfigurationen af godkendelse er allerede fuldført. Opdater for at fortsætte.",
  "initialAuth.replaceRequired":
    "Log ind med den midlertidige administratoradgangskode, og erstat den.",
  "initialAuth.invalidCode":
    "Indtast konfigurationskoden fra serverkonsollen eller, på desktop, fra logs/console.log i Scryers datamappe.",
  "initialAuth.rateLimited":
    "For mange forkerte konfigurationskoder. Vent et minut, og prøv igen.",
  "initialAuth.modeConflict":
    "Dette valg er i konflikt med opstartsmiljøet eller den angivne adgangskode.",
  "initialAuth.acknowledgeRequired":
    "Bekræft, at du vil fortsætte uden godkendelse.",
  "initialAuth.sessionExpired":
    "Denne midlertidige session er udløbet. Log ind igen for at fortsætte.",
  "initialAuth.replacementTitle": "Vælg en ny adgangskode",
  "initialAuth.replacementDescription":
    "Der blev logget ind med en midlertidig administratoradgangskode. Erstat den med en anden adgangskode, som kun du kender.",
  "initialAuth.showPasswords": "Vis adgangskoder",
  "initialAuth.signOut": "Log ud",
  "error.reason.EXTERNAL_ACCOUNT_LINK_FAILED":
    "Den eksterne konto kunne ikke tilknyttes.",
  "error.reason.CATALOG_TAG_INVALID": "Titelmærket er ugyldigt.",
  "error.reason.NETWORK_BIND_HOST_INVALID":
    "Indtast en IP-adresse, f.eks. 127.0.0.1 eller 192.168.1.20, uden port.",
  "error.reason.NETWORK_BIND_ENV_PINNED":
    "SCRYER_BIND angiver Scryers adresse på denne installation, så den kan ikke ændres her.",
  "error.reason.NETWORK_BIND_SAVE_AND_RESET":
    "Vælg en adresse eller standarden, ikke begge.",
  "error.reason.NETWORK_RESTART_NOT_REQUIRED":
    "Scryer bruger allerede denne netværksindstilling, så der kræves ingen genstart.",
  "error.reason.NETWORK_RESTART_UNAVAILABLE":
    "Scryer kan ikke genstarte sig selv her. Genstart den på samme måde, som du startede den.",
  "error.reason.SETTINGS_DELAY_PROFILE_CATALOG_INVALID":
    "Kataloget over forsinkelsesprofiler er ugyldigt.",
  "error.reason.SETTINGS_TRUSTED_PROXY_POLICY_INVALID":
    "Politikken for betroede proxyer er ugyldig.",
  "error.reason.INTEGRATION_SEEDING_PROFILE_INVALID":
    "Seedingprofilen er ugyldig.",
  "error.reason.INTEGRATION_DOWNLOAD_FILES_DELETE_UNSUPPORTED":
    "Denne downloadklient kan ikke slette en downloads filer.",
  "error.reason.INTEGRATION_DOWNLOAD_FILES_IN_USE":
    "En import bruger stadig denne downloads filer. Fjern den uden dem, eller prøv igen senere.",
  "error.reason.INTEGRATION_DOWNLOAD_FILES_MAY_BE_LIBRARY_FILES":
    "Denne downloads filer er eller kan være biblioteksfiler, så de kan ikke slettes sammen med den.",
  "error.reason.PLUGIN_DESCRIPTOR_SDK_INCOMPATIBLE":
    "Pluginbeskrivelsen er ikke kompatibel med denne SDK.",
  "error.reason.PLUGIN_DESCRIPTOR_HOST_PERMISSIONS_INVALID":
    "Pluginbeskrivelsen anmoder om ugyldige værtstilladelser.",
  "error.reason.HTTP_WEBSOCKET_API_KEY_UNSUPPORTED":
    "API-nøgler understøttes ikke til WebSocket-forbindelser.",
  "error.reason.HTTP_WEBSOCKET_CLIENT_PROOF_REQUIRED":
    "Bevis fra Scryers webklient kræves for WebSocket-adgang uden godkendelse.",
  "error.reason.SETTINGS_LOCAL_TRUST_HOST_INVALID":
    "Et tilladt værtsnavn er ugyldigt. Indtast op til 64 værtsnavne uden skema, port eller sti.",
  "error.reason.SETTINGS_LOCAL_TRUST_HOSTS_WOULD_LOCK_OUT":
    "Denne liste udelader det værtsnavn, siden bruger, så hvis den gemmes, låses siden ude. Tilføj det navn først.",
  "error.reason.SETTINGS_LOCAL_TRUST_PROXY_LIST_EMPTY":
    "Tilføj en betroet proxy, før videresendte adresser kun stoles på fra betroede proxyer.",
  "error.reason.HTTP_LOCAL_TRUST_HOST_NOT_ALLOWED":
    "Scryer blev nået via et værtsnavn, der ikke står på listen over tilladte værtsnavne.",
  "error.reason.PLUGIN_ARTIFACT_DESTINATION_FORBIDDEN":
    "Artefakt-URL'en peger på en privat eller på anden måde forbudt destination.",
  "error.reason.PLUGIN_ARTIFACT_HOST_UNAVAILABLE":
    "Artefaktværten kunne ikke slås op.",
  "error.reason.INDEXER_CATEGORY_MISMATCH":
    "Indekserens kategori passer ikke til udgivelsens emne.",
  "importHistory.skipReason.SCENE_SUBTITLE_PENDING":
    "Sceneundertekster er stadig under forberedelse",
  "importHistory.skipReason.ALREADY_IMPORTED": "Allerede importeret",
  "importHistory.skipReason.DUPLICATE_FILE": "Dubletfil",
  "importHistory.skipReason.POST_DOWNLOAD_RULE_BLOCKED":
    "Blokeret af en regel efter download",
  "importHistory.skipReason.POLICY_MISMATCH":
    "Passer ikke til importpolitikken",
  "importHistory.skipReason.UNRESOLVED_IDENTITY":
    "Titlens identitet kunne ikke afgøres",
  "importHistory.skipReason.UNPARSEABLE_EPISODE":
    "Afsnittet kunne ikke identificeres",
  "importHistory.skipReason.NO_VIDEO_FILES": "Ingen videofiler fundet",
  "importHistory.skipReason.UNWANTED_EXECUTABLES":
    "Downloaden indeholder uønskede eksekverbare filer",
  "importHistory.skipReason.DOWNLOAD_IN_PROGRESS":
    "Downloaden er stadig i gang",
  "importHistory.skipReason.SOURCE_CHANGED":
    "Kilden er ændret efter inspektion",
  "importHistory.skipReason.SOURCE_UNAVAILABLE":
    "Kilden er midlertidigt utilgængelig",
  "importHistory.skipReason.DISK_FULL": "Ikke nok diskplads",
  "importHistory.skipReason.PERMISSION_DENIED": "Adgang nægtet",
  "importHistory.skipReason.PASSWORD_REQUIRED": "Arkivet kræver adgangskode",
  "importHistory.skipReason.ARCHIVE_EXTRACTION_PLUGIN_REQUIRED":
    "Arkivudpakker kræves",
  "importHistory.skipReason.ARCHIVE_EXTRACTION_TIMED_OUT":
    "Tidsgrænsen for arkivudpakning blev overskredet",
  "importHistory.skipReason.ARCHIVE_EXTRACTION_BLOCKED":
    "Arkivudpakning er blokeret, indtil du prøver igen",
  "importHistory.skipReason.TITLE_FOLDER_CONFLICT":
    "Titelmappen kræver opmærksomhed",
  "error.reason.LIST_SOURCE_RATE_LIMITED":
    "Listeudbyderen bad om færre forespørgsler.",
  "error.reason.LIST_SOURCE_UNAVAILABLE": "Listeudbyderen kunne ikke nås.",
  "error.reason.LIST_SOURCE_FAILED":
    "Udbyderen returnerede ikke en læsbar liste.",
  "error.fallback.accountSecurityVerificationFailed":
    "Verificering af kontosikkerhed mislykkedes.",
  "error.fallback.connectedAppCouldNotBeRevoked":
    "Den tilknyttede app kunne ikke tilbagekaldes.",
  "error.fallback.connectedAppsCouldNotBeLoaded":
    "Tilknyttede apps kunne ikke indlæses.",
  "error.fallback.connectionFailed": "Forbindelsen mislykkedes",
  "error.fallback.connectionSucceededButProwlarrDiscoveryCouldNotStart":
    "Forbindelsen lykkedes, men Prowlarr-søgning kunne ikke starte",
  "error.fallback.connectionTestFailed": "Forbindelsestest mislykkedes",
  "error.fallback.embyConnectTestFailed": "Emby Connect-test mislykkedes",
  "error.fallback.failedToCompleteSetup":
    "Konfigurationen kunne ikke fuldføres",
  "error.fallback.failedToCreateLibrary": "Biblioteket kunne ikke oprettes",
  "error.fallback.failedToFinalizeImport": "Importen kunne ikke afsluttes",
  "error.fallback.failedToLoadImportActivity":
    "Importaktivitet kunne ikke indlæses.",
  "error.fallback.failedToLoadImportProgress":
    "Importens fremskridt kunne ikke indlæses",
  "error.fallback.failedToLoadPreview": "Forhåndsvisningen kunne ikke indlæses",
  "error.fallback.failedToLoadProwlarrDiscoveryStatus":
    "Status for Prowlarr-søgning kunne ikke indlæses",
  "error.fallback.failedToLoadQueue": "Køen kunne ikke indlæses.",
  "error.fallback.failedToLoadWarmupProgress":
    "Fremskridt for opvarmning kunne ikke indlæses",
  "error.fallback.failedToRestartProwlarrDiscovery":
    "Prowlarr-søgning kunne ikke genstartes",
  "error.fallback.failedToSave": "Kunne ikke gemme",
  "error.fallback.failedToUpdateFacetVisibility":
    "Kunne ikke opdatere, hvilke medietyper der vises.",
  "error.fallback.failedToUpdateSponsorPreference":
    "Kunne ikke opdatere sponsorindstillingen.",
  "error.fallback.importFailed": "Importen mislykkedes",
  "error.fallback.theCreateResultIsUncertainReloadOAuthApplicationsBeforeTryingAgain":
    "Det er uvist, om oprettelsen lykkedes. Genindlæs OAuth-applikationer, før du prøver igen.",
  "error.fallback.thisOAuthRequestHasAnInvalidClientOrRedirectURI":
    "Denne OAuth-anmodning har en ugyldig klient eller omdirigerings-URI.",
  "error.fallback.unableToAuthorizeThisIntegration":
    "Denne integration kunne ikke godkendes.",
  "error.fallback.unableToCancelImport": "Importen kunne ikke annulleres.",
  "error.fallback.unableToCreateAPIKey": "API-nøglen kunne ikke oprettes.",
  "error.fallback.unableToDeleteOAuthApplication":
    "OAuth-applikationen kunne ikke slettes.",
  "error.fallback.unableToLoadAPIKeys": "API-nøgler kunne ikke indlæses.",
  "error.fallback.unableToLoadOAuthApplications":
    "OAuth-applikationer kunne ikke indlæses.",
  "error.fallback.unableToRevokeAPIKey": "API-nøglen kunne ikke tilbagekaldes.",
  "error.fallback.unableToSaveOAuthApplication":
    "OAuth-applikationen kunne ikke gemmes.",
  "error.reason.ACQUISITION_ANOTHER_SEARCH_RUNNING":
    "En anden søgning kører. Vent på, at den bliver færdig, eller annuller den, før du starter denne søgning.",
  "error.reason.ACQUISITION_ARTIFACT_REDIRECT_BUDGET_EXHAUSTED":
    "Omdirigeringerne for downloadartefaktet nåede deres grænse.",
  "error.reason.ACQUISITION_ARTIFACT_REDIRECT_LIMIT_EXCEEDED":
    "Downloadartefaktet overskred grænsen for omdirigeringer.",
  "error.reason.ACQUISITION_ARTIFACT_REDIRECT_LOOP":
    "Omdirigeringen af downloadartefaktet gik i ring.",
  "error.reason.ACQUISITION_ARTIFACT_REDIRECT_SCHEME_UNSUPPORTED":
    "Omdirigeringer af downloadartefakter skal bruge HTTP(S)- eller magnet-URL'er.",
  "error.reason.ACQUISITION_ARTIFACT_RESOLVER_UNAVAILABLE":
    "Download af artefakter understøttes ikke: der er ikke tilkoblet nogen opslagsfunktion for indekserartefakter.",
  "error.reason.ACQUISITION_AUTOMATIC_SEARCH_REQUIRES_TITLE":
    "Automatisk søgning kræver en titel.",
  "error.reason.ACQUISITION_AUTOMATIC_SEARCH_REQUIRES_TITLE_CANNOT_SELECT_WANTED_ITEM":
    "Automatisk søgning kræver en titel og kan ikke vælge et ønsket element.",
  "error.reason.ACQUISITION_BANDWIDTH_LIMIT_NEGATIVE":
    "Båndbreddegrænsen skal være nul eller større.",
  "error.reason.ACQUISITION_CANONICAL_DOWNLOAD_SUBMISSION_REQUIRES_DOWNLOAD_ID":
    "Kanonisk indsendelse af download kræver et download-id.",
  "error.reason.ACQUISITION_CLIENT_ID_REQUIRED": "Klient-id er påkrævet.",
  "error.reason.ACQUISITION_CONNECTION_TEST_UNSUPPORTED":
    "Forbindelsestest understøttes ikke for denne type downloadklient.",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_REDIRECT_LOCATION_INVALID":
    "Omdirigeringsplaceringen for downloadartefaktet var ugyldig.",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_REDIRECT_MISSING_LOCATION":
    "Omdirigeringen af downloadartefaktet manglede en placering.",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_REQUIRED":
    "Udgivelsen har intet downloadartefakt at hente.",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_TYPE_UNSUPPORTED":
    "Download-URL'en blev slået op, men resultatet var ikke en NZB, magnet-URI eller torrentfil.",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_URL_INVALID":
    "Downloadartefaktets URL er ugyldig.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_BASE_URL_INVALID":
    "Downloadklienten har ingen gyldig basis-URL.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_CONFIG_INVALID":
    "Ugyldig konfigurations-JSON for downloadklient.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_CONFIG_NOT_FOUND":
    "Konfigurationen for downloadklienten blev ikke fundet.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_CREDENTIALS_REQUIRED":
    "SABnzbd kræver en API-nøgle eller et brugernavn og en adgangskode.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_DISABLED":
    "Downloadklienten er deaktiveret.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_HOST_REQUIRED":
    "Kan ikke beregne basis-URL ud fra konfigurationen - vært er påkrævet.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_ITEM_NOT_FOUND":
    "Elementet i downloadklienten blev ikke fundet.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_NOT_FOUND":
    "Downloadklienten blev ikke fundet.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_TYPE_NOT_FOUND":
    "Der er ikke konfigureret nogen downloadklient af denne type.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_TYPE_UNSUPPORTED":
    "Denne type downloadklient understøttes ikke.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_UNAVAILABLE":
    "Downloadklienten mangler eller er deaktiveret.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_UPDATE_EMPTY":
    "Mindst ét konfigurationsfelt for downloadklienten skal angives.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_URL_CREDENTIALS_FORBIDDEN":
    "URL'en må ikke indeholde indlejrede loginoplysninger.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_URL_HOST_REQUIRED":
    "URL'en skal indeholde en vært.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_URL_INVALID": "Ugyldig URL.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_URL_SCHEME_UNSUPPORTED":
    "URL'en skal bruge http eller https.",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_NOT_ABSOLUTE":
    "HTTP-downloaderen kræver en absolut sti til downloadmappen.",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_NOT_DIRECTORY":
    "Downloadmappen er ikke en mappe.",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_NOT_WRITABLE":
    "Der kan ikke skrives til downloadmappen.",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_REQUIRED":
    "HTTP-downloaderen kræver en downloadmappe.",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_UNREACHABLE":
    "Downloadmappen kan ikke nås.",
  "error.reason.ACQUISITION_DOWNLOAD_NOT_PAUSABLE":
    "En download kan ikke sættes på pause.",
  "error.reason.ACQUISITION_DOWNLOAD_NOT_RESUMABLE":
    "En download kan ikke genoptages.",
  "error.reason.ACQUISITION_DOWNLOAD_ORIGIN_MISMATCH":
    "Den proxyerede download-URL passer ikke til den tildelte indekseroprindelse.",
  "error.reason.ACQUISITION_DOWNLOAD_PROXY_DISABLED":
    "Downloadklientens tildelte proxy er deaktiveret.",
  "error.reason.ACQUISITION_DOWNLOAD_PROXY_NOT_FOUND":
    "Downloadproxyen blev ikke fundet.",
  "error.reason.ACQUISITION_DOWNLOAD_ROUTING_STALE":
    "Den valgte downloadklient er ikke længere egnet. Opdater routingen, og prøv igen.",
  "error.reason.ACQUISITION_DOWNLOAD_SOURCE_NOT_NZB_URL":
    "Downloadkilden skal være en NZB-URL.",
  "error.reason.ACQUISITION_DOWNLOAD_SOURCE_REQUIRED":
    "Et kildehint er påkrævet for at sætte en download i kø.",
  "error.reason.ACQUISITION_DOWNLOAD_SUBMISSION_NOT_FOUND":
    "Indsendelsen af downloaden blev ikke fundet.",
  "error.reason.ACQUISITION_EPISODE_VALUE_INVALID": "Ugyldig værdi for afsnit.",
  "error.reason.ACQUISITION_HTTP_ARTIFACT_REDIRECT_SCHEME_UNSUPPORTED":
    "Omdirigeringer af downloadartefakter skal bruge HTTP(S)-URL'er.",
  "error.reason.ACQUISITION_HTTP_DOWNLOAD_ALREADY_SUBMITTED":
    "Denne download er allerede sendt til HTTP-downloaderen.",
  "error.reason.ACQUISITION_HTTP_DOWNLOAD_NOT_FOUND":
    "HTTP-downloaden blev ikke fundet.",
  "error.reason.ACQUISITION_HTTP_QUEUE_NOT_WRITABLE":
    "Der kan ikke skrives til HTTP-downloaderens kø.",
  "error.reason.ACQUISITION_HTTP_QUEUE_UNREADABLE":
    "HTTP-downloaderens kø kan ikke undersøges.",
  "error.reason.ACQUISITION_HTTP_SETTING_OUT_OF_RANGE":
    "En indstilling for HTTP-downloaderen er uden for det tilladte interval.",
  "error.reason.ACQUISITION_ID_SEARCH_FACET_UNSUPPORTED":
    "Facetten for id-søgning understøttes ikke.",
  "error.reason.ACQUISITION_INDEXER_ARTIFACT_SOURCE_REQUIRED":
    "En artefaktkilde fra indekseren er påkrævet.",
  "error.reason.ACQUISITION_INDEXER_CAPS_BASE_URL_INVALID":
    "Indekserens basis-URL er ugyldig.",
  "error.reason.ACQUISITION_INDEXER_CAPS_BASE_URL_REQUIRED":
    "Opdatering af indekserens funktioner kræver dens basis-URL.",
  "error.reason.ACQUISITION_INDEXER_CAPS_PROXY_REQUIRED":
    "Opdateringen af indekserens funktioner fik ikke den tildelte proxy; nægter at sende den direkte.",
  "error.reason.ACQUISITION_INDEXER_CONFIG_JSON_INVALID":
    "Indekserens indstillinger er ugyldige.",
  "error.reason.ACQUISITION_INDEXER_CONFIG_NOT_FOUND":
    "Indekserens konfiguration blev ikke fundet.",
  "error.reason.ACQUISITION_INDEXER_ERROR_CURSOR_INVALID":
    "Ugyldig fejlmarkør for indekser.",
  "error.reason.ACQUISITION_INDEXER_MAPPING_CHANGED":
    "Indekserens tilknytning er ændret; opdater routingen, og prøv igen.",
  "error.reason.ACQUISITION_INDEXER_NOT_FOUND": "Indekseren blev ikke fundet.",
  "error.reason.ACQUISITION_INDEXER_PROVIDER_UNSUPPORTED":
    "Denne indekserudbyder understøttes ikke.",
  "error.reason.ACQUISITION_INDEXER_PROXY_DISABLED":
    "Proxy er deaktiveret for denne indekser.",
  "error.reason.ACQUISITION_INDEXER_PROXY_NOT_FOUND":
    "Indekserproxyen blev ikke fundet.",
  "error.reason.ACQUISITION_INDEXER_RESOLVED_DIFFERENT_ITEM":
    "Indekseren slog et andet element op; nægter at indsende.",
  "error.reason.ACQUISITION_INDEXER_RESOLVED_DIFFERENT_PAGE":
    "Indekseren slog en anden side op; nægter at indsende.",
  "error.reason.ACQUISITION_INDEXER_ROUTING_UNAVAILABLE":
    "Routing af indeksere er ikke tilgængelig.",
  "error.reason.ACQUISITION_INDEXER_SETTINGS_STALE":
    "Indekserens indstillinger blev ændret under valideringen; genindlæs, og prøv igen.",
  "error.reason.ACQUISITION_INDEXER_UPDATE_EMPTY":
    "Mindst ét konfigurationsfelt for indekseren skal angives.",
  "error.reason.ACQUISITION_MAGNET_REQUIRES_TORRENT_PROTOCOL":
    "Et magnetlink kræver torrentprotokollen.",
  "error.reason.ACQUISITION_LIFECYCLE_SEARCH_DISPATCH_REQUIRES_ACCEPTED_RECEIPT_INTENT":
    "Afsendelse af livscyklussøgning kræver en accepteret kvitteringshensigt.",
  "error.reason.ACQUISITION_LIFECYCLE_SEARCH_DISPATCH_REQUIRES_PREALLOCATED_JOB_RUN_ID":
    "Afsendelse af livscyklussøgning kræver et forhåndstildelt id for jobkørslen.",
  "error.reason.ACQUISITION_MATCHED_TITLE_NO_LONGER_EXISTS_NOT_FOUND":
    "Den matchede titel blev ikke fundet.",
  "error.reason.ACQUISITION_MATCHING_EPISODES_PAUSED_ALREADY_DOWNLOADING":
    "De matchende afsnit er sat på pause eller downloades allerede. Genoptag anskaffelsen, der er sat på pause, eller vent på, at downloaden bliver færdig.",
  "error.reason.ACQUISITION_NO_ROUTABLE_DOWNLOAD_CLIENT":
    "Routingen tillader ingen aktiveret, kompatibel downloadklient.",
  "error.reason.ACQUISITION_NZBGET_JOB_ID_INVALID":
    "NZBGet-job-id'et er ugyldigt.",
  "error.reason.ACQUISITION_NZBGET_KEEP_HISTORY_DISABLED":
    "NZBGet-indstillingen KeepHistory er 0, så færdige downloads fjernes, før Scryer kan importere dem. Sæt KeepHistory til mindst 1 i NZBGet.",
  "error.reason.ACQUISITION_NZBGET_METHOD_UNAVAILABLE":
    "NZBGet understøtter ikke denne forespørgselssignatur.",
  "error.reason.ACQUISITION_NZBGET_QUEUE_ID_INVALID":
    "NZBGet-kø-id'et er ugyldigt.",
  "error.reason.ACQUISITION_NZBGET_VERSION_UNSUPPORTED":
    "Denne NZBGet-version er for gammel. Scryer kræver NZBGet 12.0 eller nyere.",
  "error.reason.ACQUISITION_NZB_ARTIFACT_TOO_LARGE":
    "Det opslåede NZB-artefakt overskrider størrelsesgrænsen.",
  "error.reason.ACQUISITION_NZB_COMPRESSION_UNSUPPORTED":
    "NZB-downloadens indhold er en fil; kun almindelige NZB'er eller NZB'er komprimeret med gzip, zlib eller zstd kan klargøres.",
  "error.reason.ACQUISITION_NZB_DECOMPRESSION_FAILED":
    "Det komprimerede NZB-indhold kunne ikke dekomprimeres.",
  "error.reason.ACQUISITION_NZB_PAYLOAD_NOT_XML":
    "NZB-downloadens indhold lignede ikke xml.",
  "error.reason.ACQUISITION_NZB_ROOT_INVALID":
    "Rodelementet i NZB-downloadens indhold skal være <nzb>.",
  "error.reason.ACQUISITION_NZB_TEXT_DECODE_FAILED":
    "Afkodning af NZB-XML-teksten mislykkedes.",
  "error.reason.ACQUISITION_NZB_TRAILING_CONTENT":
    "NZB-downloadens indhold har indhold uden for rodelementet.",
  "error.reason.ACQUISITION_NZB_XML_INVALID":
    "NZB-downloadens indhold var ikke gyldig xml: uventet filafslutning.",
  "error.reason.ACQUISITION_OUTPUT_FILENAME_INVALID":
    "Outputnavnet er ikke et almindeligt filnavn.",
  "error.reason.ACQUISITION_PASSWORD_RETRY_INPUT_REQUIRED":
    "Job-id og ny adgangskode er påkrævet.",
  "error.reason.ACQUISITION_PAUSED_CONTENT_COVERED_RELEASE":
    "Anskaffelse er sat på pause for indhold, som denne udgivelse dækker. Genoptag den før søgning.",
  "error.reason.ACQUISITION_PAUSED_WHILE_SEARCH_WAITING":
    "Anskaffelse blev sat på pause, mens denne søgning ventede. Genoptag den før søgning.",
  "error.reason.ACQUISITION_PROWLARR_AUTH_FAILED":
    "Prowlarr afviste de konfigurerede loginoplysninger.",
  "error.reason.ACQUISITION_PROWLARR_CONFIG_INVALID":
    "Prowlarr-konfigurationen er ugyldig.",
  "error.reason.ACQUISITION_PROWLARR_PARENT_SEARCH_UNSUPPORTED":
    "Overordnede Prowlarr-konfigurationer bruges kun til administration; søg gennem de synkroniserede underordnede indeksere.",
  "error.reason.ACQUISITION_PROWLARR_VERSION_UNSUPPORTED":
    "Denne Prowlarr-version understøttes ikke. Opgrader Prowlarr til 2.0 eller nyere.",
  "error.reason.ACQUISITION_PROXY_CONFIG_NOT_FOUND":
    "Proxykonfigurationen blev ikke fundet.",
  "error.reason.ACQUISITION_PROXY_REPOSITORY_UNAVAILABLE":
    "Downloadklienten har fået tildelt en proxy, men proxylageret er ikke koblet til.",
  "error.reason.ACQUISITION_RECOVERY_SEARCH_JOB_NOT_FOUND":
    "Gendannelsessøgningsjobbet blev ikke fundet.",
  "error.reason.ACQUISITION_RELEASE_DOWNLOAD_URL_INVALID":
    "Udgivelsens download-URL er ugyldig.",
  "error.reason.ACQUISITION_RELEASE_FLAG_UNSUPPORTED":
    "Udgivelsesflaget understøttes ikke.",
  "error.reason.ACQUISITION_RELEASE_NAME_SOURCE_REQUIRED_INVALID":
    "Udgivelsesnavn og kilde er påkrævet og skal være afgrænsede.",
  "error.reason.ACQUISITION_RELEASE_PROTOCOL_REQUIRED":
    "En valgt klient kræver en udgivelsesprotokol.",
  "error.reason.ACQUISITION_RELEASE_SIZE_OUT_OF_RANGE":
    "Udgivelsens størrelse må ikke være negativ.",
  "error.reason.ACQUISITION_RELEASE_URL_FLAG_LIST_EXCEEDS_INPUT_LIMIT":
    "Udgivelsens URL eller flagliste overskrider inputgrænsen.",
  "error.reason.ACQUISITION_RELEASE_URL_INVALID":
    "Udgivelsens URL skal bruge HTTP, HTTPS eller være et gyldigt magnetlink.",
  "error.reason.ACQUISITION_REPLACEMENT_PASSWORD_REQUIRED":
    "Ny adgangskode er påkrævet.",
  "error.reason.ACQUISITION_RESOLVED_NZB_INVALID":
    "Opslaget gav ugyldige NZB-bytes.",
  "error.reason.ACQUISITION_ROUTED_DOWNLOAD_CLIENT_NOT_FOUND":
    "Den routede downloadklient blev ikke fundet.",
  "error.reason.ACQUISITION_SABNZBD_CREDENTIALS_REQUIRED":
    "SABnzbd kræver en API-nøgle eller brugernavn/adgangskode.",
  "error.reason.ACQUISITION_SCOPE_NOT_FOUND":
    "Dette ønskede element blev ikke fundet. Opdater siden.",
  "error.reason.ACQUISITION_SEARCH_ACTOR_DISABLED":
    "Søgeaktøren er deaktiveret.",
  "error.reason.ACQUISITION_SEARCH_ACTOR_NO_LONGER_EXISTS":
    "Søgeaktøren findes ikke længere.",
  "error.reason.ACQUISITION_SEARCH_ACTOR_UNAVAILABLE":
    "Søgeaktøren er ikke tilgængelig.",
  "error.reason.ACQUISITION_SEARCH_FACET_INVALID": "Ugyldig gemt søgefacet.",
  "error.reason.ACQUISITION_SEARCH_FACET_REQUIRED": "Søgefacet er påkrævet.",
  "error.reason.ACQUISITION_SEARCH_FACET_UNSUPPORTED":
    "Søgefacetten understøttes ikke.",
  "error.reason.ACQUISITION_SEARCH_RUNNING":
    "En anskaffelsessøgning kører allerede.",
  "error.reason.ACQUISITION_SEARCH_VERSION_UNSUPPORTED":
    "Versionen af den gemte søgning understøttes ikke.",
  "error.reason.ACQUISITION_SEASON_EPISODE_INVALID":
    "Sæson og afsnit skal indeholde talværdier.",
  "error.reason.ACQUISITION_SEASON_EPISODE_REQUIRED":
    "Sæson og afsnit er påkrævet.",
  "error.reason.ACQUISITION_SEASON_INVALID": "Sæson skal være et helt tal.",
  "error.reason.ACQUISITION_SEASON_PACK_SEARCH_SUBJECT_NO_SEARCHABLE_TITLE_EXTERNAL_IDS":
    "Søgeemnet for sæsonpakken har ingen søgbar titel eller eksterne id'er.",
  "error.reason.ACQUISITION_SEASON_VALUE_INVALID": "Ugyldig værdi for sæson.",
  "error.reason.ACQUISITION_SEEDING_PROFILE_NAME_CONFLICT":
    "Der findes allerede en seedingprofil med dette navn.",
  "error.reason.ACQUISITION_SEEDING_PROFILE_NOT_FOUND":
    "Seedingprofilen blev ikke fundet.",
  "error.reason.ACQUISITION_SELECTED_LIBRARY_UNAVAILABLE_INCOMPATIBLE_ENDPOINT":
    "Det valgte bibliotek er ikke tilgængeligt eller er ikke kompatibelt med dette endepunkt.",
  "error.reason.ACQUISITION_SELECTED_SEASON_NO_LONGER_MATCHES_TITLE":
    "Den valgte sæson passer ikke længere til denne titel. Opdater titlen, og prøv igen.",
  "error.reason.ACQUISITION_SERIES_MOVIE_SEARCH_SUBJECT_NO_SEARCHABLE_TITLE":
    "Søgeemnet for seriefilmen har ingen søgbar titel.",
  "error.reason.ACQUISITION_STAGED_PAYLOAD_TOO_LARGE":
    "Indholdet overskrider størrelsesgrænsen for klargøring.",
  "error.reason.ACQUISITION_TITLE_BEING_MOVED_SEARCH_UNAVAILABLE":
    "Denne titel er ved at blive flyttet. Søgning er tilgængelig, når flytningen er færdig.",
  "error.reason.ACQUISITION_TITLE_NOT_FOUND": "Titlen blev ikke fundet.",
  "error.reason.ACQUISITION_TITLE_NO_LONGER_EXISTS_NOT_FOUND":
    "Den valgte titel blev ikke fundet.",
  "error.reason.ACQUISITION_TITLE_NO_NAME_EXTERNAL_IDS":
    "Titlen har intet navn eller eksterne id'er.",
  "error.reason.ACQUISITION_TRANSPORT_PROXY_INVALID":
    "Konfigurationen af den tildelte transportproxy er ugyldig.",
  "error.reason.ACQUISITION_WANTED_ITEM_NOT_FOUND":
    "Det ønskede element blev ikke fundet.",
  "error.reason.ACQUISITION_WANTED_KIND_INVALID":
    "Ugyldig gemt type for ønsket element.",
  "error.reason.ACQUISITION_WEAVER_JOB_IDENTITY_INVALID":
    "Ugyldig Weaver-jobidentitet.",
  "error.reason.ACQUISITION_WEAVER_JOB_ID_INVALID": "Ugyldigt Weaver-job-id.",
  "error.reason.ACQUISITION_WEAVER_VERSION_UNSUPPORTED":
    "Denne Weaver er for gammel til torrents. Opdater Weaver for at bruge den til torrents.",
  "error.reason.API_KEY_API_KEYS_RESTRICTED_USERS_WHO_MANAGE_SYSTEM_SETTINGS":
    "API-nøgler er forbeholdt brugere, der administrerer systemindstillinger.",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_DECLARATIONS_INVALID":
    "Deklarationer af udviklings-API-nøgler skal have unikke opslags-id'er.",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_DECLARATION_INVALID":
    "Ugyldig deklaration af udviklings-API-nøgle.",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_LOOKUP_ID_COLLIDES_USER_MANAGED_KEY":
    "Opslags-id'et for udviklings-API-nøglen kolliderer med en brugeradministreret nøgle.",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_LOOKUP_ID_DIFFERENT_SECRET":
    "Opslags-id'et for udviklings-API-nøglen har en anden hemmelighed.",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_OWNER_DOES_NOT_EXIST":
    "Ejeren af udviklings-API-nøglen findes ikke.",
  "error.reason.API_KEY_ENVIRONMENT_SEEDED_API_KEYS_MANAGED_SCRYER_DEV_API_KEYS":
    "API-nøgler fra miljøet administreres af SCRYER_DEV_API_KEYS.",
  "error.reason.API_KEY_EXPIRED_REVOKED":
    "API-nøglen er udløbet eller tilbagekaldt.",
  "error.reason.API_KEY_LABEL_CONTROL_CHARACTER":
    "API-nøglens etiket må ikke indeholde kontroltegn.",
  "error.reason.API_KEY_LABEL_REQUIRED": "API-nøglens etiket er påkrævet.",
  "error.reason.API_KEY_LABEL_TOO_LONG":
    "API-nøglens etiket må højst være på 120 tegn.",
  "error.reason.API_KEY_OWNER_DISABLED": "API-nøglens ejer er deaktiveret.",
  "error.reason.API_KEY_OWNER_NO_LONGER_EXISTS":
    "API-nøglens ejer findes ikke længere.",
  "error.reason.API_KEY_VALUE_INVALID": "Ugyldig API-nøgle.",
  "error.reason.APPLICATION_UPGRADE_APPLICATION_UPDATE_NOTICE_UNAVAILABLE":
    "Opdateringsmeddelelsen for applikationen er ikke tilgængelig.",
  "error.reason.APPLICATION_UPGRADE_BACKUP_ALREADY_EXISTS":
    "Nægter at overskrive en eksisterende sikkerhedskopi af applikationen.",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDTAG_DOES_NOT_MATCH_CURRENT_APPLICATION_UPDATE_NOTICE":
    "ExpectedTag passer ikke til den aktuelle opdateringsmeddelelse for applikationen.",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDTAG_REQUIRED":
    "ExpectedTag må ikke være tom.",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDVERSION_DOES_NOT_MATCH_CURRENT_APPLICATION_UPDATE_NOTICE":
    "ExpectedVersion passer ikke til den aktuelle opdateringsmeddelelse for applikationen.",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDVERSION_INVALID":
    "ExpectedVersion skal være nyere end den kørende version.",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDVERSION_REQUIRED":
    "ExpectedVersion må ikke være tom.",
  "error.reason.APPLICATION_UPGRADE_INSTALLATION_UNAVAILABLE":
    "Installationen er ikke egnet til opgradering af applikationen.",
  "error.reason.APPLICATION_UPGRADE_INSTALLER_DIGEST_INVALID":
    "Ugyldig digest for installationsprogrammet.",
  "error.reason.APPLICATION_UPGRADE_INSUFFICIENT_FREE_SPACE_APPLICATION_UPGRADE":
    "Der er ikke nok ledig plads til opgraderingen af applikationen.",
  "error.reason.APPLICATION_UPGRADE_JOB_ALREADY_RUNNING":
    "Et opgraderingsjob for applikationen kører allerede.",
  "error.reason.APPLICATION_UPGRADE_JOURNAL_PHASE_UNSUPPORTED":
    "Opgraderingsjournalen for applikationen angiver en fase, der ikke understøttes.",
  "error.reason.APPLICATION_UPGRADE_JOURNAL_SCHEMA_UNSUPPORTED":
    "Opgraderingsjournalen for applikationen bruger et skema, der ikke understøttes.",
  "error.reason.APPLICATION_UPGRADE_NO_APPLICATION_UPDATE_NOTICE_UNAVAILABLE":
    "Der er ingen opdateringsmeddelelse for applikationen.",
  "error.reason.APPLICATION_UPGRADE_RUNNING_EXECUTABLE_NO_PARENT_DIRECTORY":
    "Den kørende eksekverbare fil har ingen overordnet mappe.",
  "error.reason.APPLICATION_UPGRADE_RUN_NOT_FOUND":
    "Kørslen af applikationsopgraderingen blev ikke fundet.",
  "error.reason.APPLICATION_UPGRADE_UPGRADE_MANIFEST_TAG_DOES_NOT_MATCH_EXPECTEDTAG":
    "Tagget i opgraderingsmanifestet passer ikke til expectedTag.",
  "error.reason.APPLICATION_UPGRADE_UPGRADE_MANIFEST_VERSION_DOES_NOT_MATCH_EXPECTEDVERSION":
    "Versionen i opgraderingsmanifestet passer ikke til expectedVersion.",
  "error.reason.AUTHORIZATION_ACTION_PERMISSION_DENIED":
    "Du har ikke tilladelse til at udføre denne handling.",
  "error.reason.AUTHORIZATION_LIBRARY_ACCESS_DENIED":
    "Du har ikke adgang til dette bibliotek.",
  "error.reason.CATALOG_ADDITIONAL_FILE_QUEUEING_CANNOT_REPLACE_EXISTING_MEDIA":
    "Sætning af ekstra filer i kø kan ikke erstatte eksisterende medier.",
  "error.reason.CATALOG_ADDITIONAL_FILE_QUEUEING_DOES_NOT_SUPPORT_COLLECTION_SCOPES_YET":
    "Sætning af ekstra filer i kø understøtter endnu ikke samlingsomfang.",
  "error.reason.CATALOG_ADDITIONAL_FILE_QUEUEING_REQUIRES_TITLE_EPISODE_SCOPE":
    "Sætning af ekstra filer i kø kræver et titel- eller afsnitsomfang.",
  "error.reason.CATALOG_ADDITIONAL_FILE_QUEUEING_SUPPORTS_ONLY_TITLE_SINGLE_EPISODE_SCOPES":
    "Sætning af ekstra filer i kø understøtter kun titelomfang og omfang med ét afsnit.",
  "error.reason.CATALOG_ADDITIONAL_FILE_TITLE_QUEUEING_SUPPORTS_ONLY_MOVIE_TITLES":
    "Sætning af ekstra filer i kø for titler understøtter kun filmtitler.",
  "error.reason.CATALOG_BEST_RELEASE_SEARCH_UNSUPPORTED":
    "Søgning efter bedste udgivelse understøttes ikke for samlingsomfang.",
  "error.reason.CATALOG_BLOCKLIST_ENTRY_NOT_FOUND":
    "Posten på blokeringslisten blev ikke fundet.",
  "error.reason.CATALOG_CHANGING_TITLE_FACET_UNSUPPORTED":
    "Ændring af en titels facet understøttes ikke, fordi titler ikke kan flyttes mellem biblioteker.",
  "error.reason.CATALOG_COLLECTION_FIELD_REQUIRED":
    "Mindst ét felt for samlingen skal angives.",
  "error.reason.CATALOG_COLLECTION_INDEX_REQUIRED":
    "Samlingens indeks er påkrævet.",
  "error.reason.CATALOG_COLLECTION_NOT_FOUND": "Samlingen blev ikke fundet.",
  "error.reason.CATALOG_COLLECTION_TYPE_REQUIRED": "Samlingstype er påkrævet.",
  "error.reason.CATALOG_COLLECTION_TYPE_UNKNOWN": "Ukendt samlingstype.",
  "error.reason.CATALOG_CONFIGURED_QUALITY_PROFILE_MISSING_CATALOG":
    "En konfigureret kvalitetsprofil mangler i kataloget.",
  "error.reason.CATALOG_DELETE_PREVIEW_CONFIRMATION_REQUIRED_BEFORE_DELETING_FILES_DISK":
    "Forhåndsvisningen af sletningen skal bekræftes, før filer slettes på disken.",
  "error.reason.CATALOG_DOWNLOAD_ALREADY_QUEUED_TITLE":
    "Der er allerede en download i kø for denne titel.",
  "error.reason.CATALOG_DOWNLOAD_CLIENT_DISABLED":
    "Den valgte downloadklient er deaktiveret.",
  "error.reason.CATALOG_DOWNLOAD_CLIENT_DOES_NOT_EXIST":
    "Den valgte downloadklient findes ikke.",
  "error.reason.CATALOG_DOWNLOAD_CLIENT_UNAVAILABLE":
    "Den valgte downloadklient er ikke egnet.",
  "error.reason.CATALOG_EPISODE_FIELD_REQUIRED":
    "Mindst ét felt for afsnittet skal angives.",
  "error.reason.CATALOG_EPISODE_MISSING_EPISODE_NUMBER":
    "Afsnittet mangler et afsnitsnummer.",
  "error.reason.CATALOG_EPISODE_MISSING_SEASON_NUMBER":
    "Afsnittet mangler et sæsonnummer.",
  "error.reason.CATALOG_EPISODE_NOT_FOUND": "Afsnittet blev ikke fundet.",
  "error.reason.CATALOG_EPISODE_SEARCHES_REQUIRE_SEASON":
    "Søgninger efter afsnit kræver en sæson.",
  "error.reason.CATALOG_EPISODE_TYPE_REQUIRED": "Afsnitstype er påkrævet.",
  "error.reason.CATALOG_EPISODE_TYPE_UNKNOWN": "Ukendt afsnitstype.",
  "error.reason.CATALOG_EXISTING_DOWNLOAD_NO_LONGER_SAFE_REPLACE":
    "Den eksisterende download er ikke længere sikker at erstatte.",
  "error.reason.CATALOG_ID_ALREADY_ASSIGNED_TITLE":
    "Dette eksterne id er allerede tildelt en anden titel.",
  "error.reason.CATALOG_INDEXER_UNKNOWN":
    "En af de valgte indeksere er ukendt.",
  "error.reason.CATALOG_INTERACTIVE_RELEASE_SEARCH_NOT_FOUND":
    "Den interaktive søgning efter udgivelser blev ikke fundet.",
  "error.reason.CATALOG_LIBRARY_NOT_FOUND": "Biblioteket blev ikke fundet.",
  "error.reason.CATALOG_LISTED_BOTH_ADD_REMOVE":
    "Et mærke står både til tilføjelse og fjernelse; vælg én.",
  "error.reason.CATALOG_MAGNET_LINK_NO_FILE_DOWNLOAD":
    "Denne udgivelse er et magnetlink og har ingen fil at downloade.",
  "error.reason.CATALOG_MEDIA_FILE_DELETION_ALREADY_RUNNING":
    "En sletning kører allerede for denne mediefil.",
  "error.reason.CATALOG_MEDIA_FILE_NOT_FOUND": "Mediefilen blev ikke fundet.",
  "error.reason.CATALOG_METADATA_LANGUAGE_INVALID":
    "Metadatasproget skal være et af eng, spa, fra, deu, ita, por, kor, zho, jpn, nld, ces eller rus.",
  "error.reason.CATALOG_MINIMUM_AVAILABILITY_INVALID":
    "Minimumstilgængelighed skal være en af announced, in_cinemas eller released.",
  "error.reason.CATALOG_MINIMUM_AVAILABILITY_ONLY_VALID_MOVIE_TITLES":
    "Minimumstilgængelighed gælder kun for filmtitler.",
  "error.reason.CATALOG_MOST_RELEASES_DOWNLOADED_ONCE":
    "Der kan højst downloades 50 udgivelser ad gangen.",
  "error.reason.CATALOG_MOVIE_ENTITY_NOT_FOUND":
    "Filmenheden blev ikke fundet.",
  "error.reason.CATALOG_MOVIE_METADATA_RESPONSE_MISSING_TITLE_NOT_FOUND":
    "SMG returnerede ingen metadata for denne film.",
  "error.reason.CATALOG_MOVIE_SEARCHES_CANNOT_INCLUDE_SEASON_EPISODE":
    "Filmsøgninger kan ikke indeholde sæson eller afsnit.",
  "error.reason.CATALOG_MOVIE_TITLE_DOES_NOT_CANONICAL_FOLDER_PATH":
    "Filmtitlen har ingen kanonisk mappesti.",
  "error.reason.CATALOG_NOT_DEFINED_TAG":
    "Dette er ikke et defineret mærke; en administrator skal tilføje det under Indstillinger, før det kan anvendes.",
  "error.reason.CATALOG_NO_QUALITY_PROFILE_NOT_CONFIGURED":
    "Der er ikke konfigureret nogen kvalitetsprofil; vælg en global profil eller en profil for kategori, bibliotek eller titel.",
  "error.reason.CATALOG_NO_USABLE_DOWNLOAD_SOURCE":
    "Denne udgivelse har ingen brugbar downloadkilde.",
  "error.reason.CATALOG_PENDING_RENAME_REFERS_MISSING_TITLE_TAG":
    "En ventende omdøbning henviser til et titelmærke, der ikke længere findes.",
  "error.reason.CATALOG_PRIMARY_MOVIE_FILE_ONLY_SET_MOVIE_TITLES_SERIES_MOVIE_FILES_EPISODE_FILES":
    "Primær filmfil kan kun angives for filmtitler, seriefilmfiler eller afsnitsfiler.",
  "error.reason.CATALOG_PROVIDE_EXACTLY_ONE_TITLE_ID_QUERY":
    "Angiv præcis én af titel-id eller forespørgsel.",
  "error.reason.CATALOG_RELEASE_DOWNLOAD_REQUIRED":
    "Vælg mindst én udgivelse at downloade.",
  "error.reason.CATALOG_RELEASE_NO_LONGER_SEARCH_NOT_FOUND":
    "Denne udgivelse er ikke længere i søgeresultaterne. Kør søgningen igen.",
  "error.reason.CATALOG_RELEASE_NO_PROTOCOL": "Udgivelsen har ingen protokol.",
  "error.reason.CATALOG_RELEASE_NO_USABLE_DOWNLOAD_SOURCE":
    "Udgivelsen har ingen brugbar downloadkilde.",
  "error.reason.CATALOG_RELEASE_SIZE_DOES_NOT_MATCH_SIGNED_CANDIDATE":
    "Udgivelsens størrelse passer ikke til den signerede kandidat.",
  "error.reason.CATALOG_ROOTFOLDERID_MUST_REFERENCE_ROOT_TITLE_LIBRARY":
    "RootFolderId skal henvise til en rodmappe i titlens bibliotek.",
  "error.reason.CATALOG_ROOT_REQUIRED":
    "Titlens bibliotek skal have mindst én rodmappe.",
  "error.reason.CATALOG_SEARCH_QUERY_REQUIRED": "Søgeforespørgsel er påkrævet.",
  "error.reason.CATALOG_SELECTED_FILE_OUTSIDE_TITLE_S_CANONICAL_MOVIE_FOLDER":
    "Den valgte fil ligger uden for titlens kanoniske filmmappe.",
  "error.reason.CATALOG_SELECTED_RELEASE_FILES_EXCEED_64_MIB_DOWNLOAD_BUNDLE_LIMIT":
    "De valgte udgivelsesfiler overskrider grænsen på 64 MiB for downloadpakker.",
  "error.reason.CATALOG_SERIES_MOVIE_DOES_NOT_BELONG_TITLE":
    "Seriefilmen hører ikke til titlen.",
  "error.reason.CATALOG_SERIES_MOVIE_LINK_NOT_FOUND":
    "Linket til seriefilmen blev ikke fundet.",
  "error.reason.CATALOG_SERIES_MOVIE_NOT_FOUND":
    "Seriefilmen blev ikke fundet.",
  "error.reason.CATALOG_SERIES_MOVIE_REQUIRED":
    "Mindst én seriefilm skal angives.",
  "error.reason.CATALOG_SERIES_MOVIE_SEARCHES_CANNOT_INCLUDE_SEASON_EPISODE":
    "Søgninger efter seriefilm kan ikke indeholde sæson eller afsnit.",
  "error.reason.CATALOG_SMG_ID_OUT_OF_RANGE":
    "SMG-id'et skal være et positivt tal.",
  "error.reason.CATALOG_SMG_NO_SERIES_NOT_FOUND":
    "SMG har ingen serie for denne titel.",
  "error.reason.CATALOG_SNAPSHOT_JSON_COLUMN_INVALID": "Ugyldig snapshot-JSON.",
  "error.reason.CATALOG_SNAPSHOT_TITLE_MISSING_AMBIGUOUS":
    "Snapshottets titel mangler eller er tvetydig.",
  "error.reason.CATALOG_SNAPSHOT_TITLE_NO_LONGER_EXISTS":
    "Snapshottets titel findes ikke længere.",
  "error.reason.CATALOG_TAG_ADD_REMOVE_REQUIRED":
    "Mindst ét mærke at tilføje eller fjerne skal angives.",
  "error.reason.CATALOG_TITLES_NO_SERIES_METADATA":
    "Titler af denne type har ingen seriemetadata.",
  "error.reason.CATALOG_TITLE_CARRY_MOST_TAGS":
    "En titel kan højst have 50 mærker; denne ændring ville give den flere.",
  "error.reason.CATALOG_TITLE_FACET_UNSUPPORTED":
    "Titelfacetten understøttes ikke.",
  "error.reason.CATALOG_TITLE_FIELD_REQUIRED":
    "Mindst ét felt for titlen skal angives.",
  "error.reason.CATALOG_TITLE_IDENTITY_REQUIRED":
    "En titelidentitet er påkrævet.",
  "error.reason.CATALOG_TITLE_NAME_REQUIRED": "Titelnavn er påkrævet.",
  "error.reason.CATALOG_TITLE_REQUIRED": "Mindst én titel skal angives.",
  "error.reason.CATALOG_TITLE_TAG_CHANGED_WHILE_RENAME_PENDING":
    "Et titelmærke blev ændret, mens dets omdøbning ventede.",
  "error.reason.CATALOG_TOO_MANY_CONCURRENT_INTERACTIVE_SEARCHES":
    "For mange samtidige interaktive søgninger.",
  "error.reason.CATALOG_TVDB_ID_INVALID": "TVDB-id'et skal være et tal.",
  "error.reason.CONFIGURATION_CANDIDATE_EXPECTED_STATES_REQUIRED":
    "En kandidatovergang skal angive de tilstande, den forventer.",
  "error.reason.CONFIGURATION_LIFECYCLE_ATTEMPT_RESULT_REQUIRED":
    "Afslutningen af et handlingstrin i livscyklussen skal have et forsøgsresultat.",
  "error.reason.CONFIGURATION_LIFECYCLE_CANDIDATE_ALREADY_ACTIVE":
    "Livscyklusreglen har allerede en aktiv kandidat for titlen.",
  "error.reason.CONFIGURATION_LIFECYCLE_CANDIDATE_PAGE_TOO_LARGE":
    "Fremskridt for livscyklussekvenser accepterer højst 100 kandidater pr. side.",
  "error.reason.CONFIGURATION_LIFECYCLE_DISPATCH_STATE_INVALID":
    "Afsendelse af et generisk livscyklusjob skal begynde i afsendelsestilstand.",
  "error.reason.CONFIGURATION_LIFECYCLE_FAILED_STEP_ID_REQUIRED":
    "Markøren for den mislykkede livscyklussekvens mangler id'et for det mislykkede trin.",
  "error.reason.CONFIGURATION_LIFECYCLE_JOB_RUN_ID_REQUIRED":
    "Accepterede kvitteringer for livscyklusjobs kræver et rigtigt id for jobkørslen.",
  "error.reason.CONFIGURATION_LIFECYCLE_MEMBERSHIP_TERMINAL":
    "Medlemskabet af livscyklussekvensen er afsluttet indtil et bekræftet ikke-match.",
  "error.reason.CONFIGURATION_LIFECYCLE_RECEIPT_EXPECTED_STATES_REQUIRED":
    "En overgang for en kvittering for et livscyklusjob skal angive de forventede tilstande.",
  "error.reason.CONFIGURATION_LIFECYCLE_RECEIPT_PAGE_TOO_LARGE":
    "Kvitteringsprojektionen for livscyklussekvenser accepterer højst 700 trin.",
  "error.reason.CONFIGURATION_LIFECYCLE_RETRY_ATTEMPT_NOT_ADVANCED":
    "Et handlingstrin i livscyklussen, der prøves igen, skal øge sit forsøg.",
  "error.reason.CONFIGURATION_LIFECYCLE_RULE_HAS_HISTORY":
    "Denne livscyklusregel har aktive kandidater eller handlingshistorik; deaktiver den i stedet.",
  "error.reason.CONFIGURATION_LIFECYCLE_SEQUENCE_IDENTITY_MISMATCH":
    "Handlingstrinnet i livscyklussen passer ikke til sekvensens gemte identitet.",
  "error.reason.CONFIGURATION_LIFECYCLE_STEP_ATTEMPT_INVALID":
    "Et krav på et handlingstrin i livscyklussen skal starte et ikke-negativt kørende forsøg.",
  "error.reason.CONFIGURATION_LIFECYCLE_STEP_PREFIX_MISMATCH":
    "Markøren for den mislykkede livscyklussekvens bevarer ikke sit trinpræfiks.",
  "error.reason.CONFIGURATION_LIFECYCLE_STEP_TARGET_INVALID":
    "Et krav på et handlingstrin i livscyklussen har en ugyldig målidentitet.",
  "error.reason.CONFIGURATION_LIFECYCLE_SUCCESS_EVIDENCE_INCOMPLETE":
    "Markøren for den gennemførte livscyklussekvens mangler fuldstændig dokumentation for trinnene.",
  "error.reason.CONFIGURATION_LIFECYCLE_TERMINAL_EVIDENCE_MISMATCH":
    "Livscyklussens afslutningsmarkør passer ikke til den gemte dokumentation for trinnene.",
  "error.reason.CONFIGURATION_LIFECYCLE_TERMINAL_STATE_MISMATCH":
    "Afslutningsmarkøren for livscyklussekvensen og kandidatens sluttilstand er uenige.",
  "error.reason.CONFIGURATION_LIFECYCLE_TERMINAL_STEP_IDS_INVALID":
    "Afslutningsmarkøren for livscyklussekvensen har ugyldige forventede trin-id'er.",
  "error.reason.CONFIGURATION_PLUGIN_NOT_INSTALLED":
    "Pluginnet er ikke længere installeret.",
  "error.reason.CONFIGURATION_PLUGIN_SETTINGS_PLUGIN_REQUIRED":
    "Plugin-indstillinger kræver et installeret plugin.",
  "error.reason.CONFIGURATION_QUALITY_PROFILE_REPLACEMENT_SCOPE_REQUIRED":
    "Omfang er påkrævet for at erstatte kvalitetsprofiler.",
  "error.reason.CONFIGURATION_QUALITY_PROFILE_SCOPE_REQUIRED":
    "Omfang er påkrævet for at vise kvalitetsprofiler.",
  "error.reason.CONFIGURATION_RULE_COPY_SOURCE_NOT_USER_RULE":
    "Kopierede regelsæt skal være almindelige brugerregler.",
  "error.reason.CONFIGURATION_RULE_PACK_OWNERSHIP_MISMATCH":
    "Regelsættet ejes ikke af den anmodede pakke.",
  "error.reason.CONFIGURATION_SETTING_DELETE_IDENTITY_REQUIRED":
    "Et indstillingsomfang og en nøgle er påkrævet for at slette en tilsidesættelse af en indstilling.",
  "error.reason.CONFIGURATION_SETTING_KEY_AMBIGUOUS":
    "Denne indstillingsnøgle findes i mere end én kategori.",
  "error.reason.CONFIGURATION_SETTING_READ_IDENTITY_REQUIRED":
    "Et indstillingsomfang og en nøgle er påkrævet for at læse en indstilling.",
  "error.reason.CONFIGURATION_SETTING_UPDATE_IDENTITY_REQUIRED":
    "Et indstillingsomfang og en nøgle er påkrævet for at opdatere en indstilling.",
  "error.reason.CONFIGURATION_SETTING_VALUE_EMPTY":
    "Indstillingens værdi må ikke være tom.",
  "error.reason.CONFIGURATION_SUBTITLE_PROVIDER_CONFIG_NOT_FOUND":
    "Konfigurationen for undertekstudbyderen blev ikke fundet.",
  "error.reason.CONFIGURATION_SUBTITLE_PROVIDER_UPDATE_EMPTY":
    "Mindst ét konfigurationsfelt for undertekstudbyderen skal angives.",
  "error.reason.CONFIGURATION_UNKNOWN_SETTING_KEY": "Ukendt indstillingsnøgle.",
  "error.reason.DATASTORE_BACKUP_BLOB_BASE64_INVALID":
    "Sikkerhedskopiens blob-indhold er ugyldig base64.",
  "error.reason.DATASTORE_BACKUP_BLOB_BYTES_MISSING":
    "Sikkerhedskopiens blob-indhold mangler base64-bytes.",
  "error.reason.DATASTORE_BACKUP_BYTEA_UNSUPPORTED":
    "En række i sikkerhedskopien indeholder en PostgreSQL bytea-værdi, der ikke understøttes.",
  "error.reason.DATASTORE_BACKUP_FOREIGN_KEY_INVALID":
    "Den gendannede database bestod ikke valideringen af fremmednøgler.",
  "error.reason.DATASTORE_BACKUP_INTEGER_OUT_OF_RANGE":
    "En række i sikkerhedskopien indeholder et heltal uden for SQLite-intervallet for i64.",
  "error.reason.DATASTORE_BACKUP_NUMBER_UNSUPPORTED":
    "En række i sikkerhedskopien indeholder en talværdi, der ikke understøttes.",
  "error.reason.DATASTORE_BACKUP_REQUIRED_COLUMN_MISSING":
    "Rækken i sikkerhedskopien mangler en påkrævet kolonne.",
  "error.reason.DATASTORE_BACKUP_REQUIRED_COLUMN_NULL":
    "Rækken i sikkerhedskopien indeholder null i en påkrævet kolonne.",
  "error.reason.DATASTORE_BACKUP_ROW_IMPORT_FAILED":
    "Kunne ikke importere række fra sikkerhedskopien for.",
  "error.reason.DATASTORE_BACKUP_ROW_INVALID":
    "Ugyldig række i sikkerhedskopien for.",
  "error.reason.DATASTORE_BACKUP_ROW_NOT_OBJECT":
    "Rækken i sikkerhedskopien skal være et objekt.",
  "error.reason.DATASTORE_BACKUP_ROW_UNREADABLE":
    "Kunne ikke læse række fra sikkerhedskopien.",
  "error.reason.DATASTORE_BACKUP_TABLE_MISSING":
    "Tabelindhold mangler i sikkerhedskopien for.",
  "error.reason.DATASTORE_BACKUP_TABLE_SET_MISMATCH":
    "Sikkerhedskopiens sæt af tabeller passer ikke til det aktuelle gendannelseskatalog.",
  "error.reason.DATASTORE_BACKUP_TIMESTAMP_BLANK":
    "Rækken i sikkerhedskopien indeholder et tomt påkrævet tidsstempel.",
  "error.reason.DATASTORE_DATABASE_MIGRATION_CHECK_FAILED":
    "Kontrollen af databasemigreringer mislykkedes; der er ventende migreringer.",
  "error.reason.DATASTORE_DIRECTORY_RESTORE_ENGINE_UNSUPPORTED":
    "Gendannelse fra en forberedt sikkerhedskopimappe understøttes kun for PostgreSQL.",
  "error.reason.DATASTORE_PASSWORD_FILE_EMPTY":
    "SCRYER_DB_PASSWORD_FILE indeholdt ingen adgangskode.",
  "error.reason.DATASTORE_PASSWORD_FILE_UNREADABLE":
    "Kunne ikke læse SCRYER_DB_PASSWORD_FILE.",
  "error.reason.DATASTORE_POSTGRES_DATABASE_REQUIRED":
    "URL'en til PostgreSQL-datalageret skal indeholde et databasenavn.",
  "error.reason.DATASTORE_POSTGRES_HOST_REQUIRED":
    "URL'en til PostgreSQL-datalageret skal indeholde en vært.",
  "error.reason.DATASTORE_POSTGRES_PASSWORD_INVALID":
    "Kunne ikke angive PostgreSQL-adgangskoden i datalagerets URL.",
  "error.reason.DATASTORE_POSTGRES_PASSWORD_REQUIRED":
    "PostgreSQL-datalageret kræver SCRYER_DB_PASSWORD, SCRYER_DB_PASSWORD_FILE eller en adgangskode i URL'en.",
  "error.reason.DATASTORE_POSTGRES_SSLMODE_REQUIRED":
    "URL'en til PostgreSQL-datalageret skal indeholde en eksplicit sslmode.",
  "error.reason.DATASTORE_POSTGRES_SSLMODE_UNSUPPORTED":
    "PostgreSQL SSL-tilstanden understøttes ikke.",
  "error.reason.DATASTORE_POSTGRES_USERNAME_INVALID":
    "Kunne ikke angive PostgreSQL-brugernavnet i datalagerets URL.",
  "error.reason.DATASTORE_POSTGRES_USERNAME_REQUIRED":
    "PostgreSQL-datalageret kræver SCRYER_DB_USER eller et brugernavn i URL'en.",
  "error.reason.DATASTORE_RESTORED_EVENT_INVALID":
    "Kunne ikke kode indholdet af den gendannede domænehændelse.",
  "error.reason.DATASTORE_RESTORED_EXPLANATION_COMPACTION_FAILED":
    "Kunne ikke komprimere den gendannede forklaring af udgivelsen.",
  "error.reason.DATASTORE_RESTORED_EXPLANATION_INVALID":
    "Kunne ikke kode den gendannede forklaring af udgivelsen.",
  "error.reason.DATASTORE_RESTORED_EXPLANATION_NULL":
    "En eksisterende gendannet forklaring af udgivelsen er kodet som null.",
  "error.reason.DATASTORE_RESTORED_JSON_INVALID":
    "Den gendannede værdi indeholder ugyldig JSON.",
  "error.reason.DATASTORE_RESTORED_REQUIRED_VALUE_NULL":
    "En påkrævet gendannet værdi er null.",
  "error.reason.DATASTORE_RESTORED_TABLE_ROW_COUNT_MISMATCH":
    "Antallet af rækker i den gendannede tabel passer ikke til sikkerhedskopien.",
  "error.reason.DATASTORE_URL_INVALID": "Ugyldig SCRYER_DB_URL.",
  "error.reason.DATASTORE_URL_SCHEME_UNSUPPORTED":
    "Datalagerets URL skal bruge SQLite eller PostgreSQL.",
  "error.reason.DISCOVERY_CONTEXT_CHANGE_TYPE_UNSUPPORTED":
    "En type ændring af opdagelseskonteksten understøttes ikke.",
  "error.reason.DISCOVERY_HOME_HERO_NOT_FOUND":
    "Opdagelsessidens fremhævede element blev ikke fundet.",
  "error.reason.DISCOVERY_INCREMENTAL_RELOAD_RESOLVES_CHANGED_SUBJECTS_ABOVE_SMG_LIMIT":
    "Den trinvise genindlæsning af opdagelse giver mere end 250 ændrede emner, hvilket er over SMG-grænsen.",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_CHANGE_INVALID_PREVIOUS_SUBJECT_JSON":
    "En ventende ændring i opdagelse har ugyldig JSON for det tidligere emne.",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_CHANGE_INVALID_RAW_SUBJECT_JSON":
    "En ventende ændring i opdagelse har ugyldig rå emne-JSON.",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_CHANGE_MISSING_RAW_SUBJECT_JSON":
    "En ventende ændring i opdagelse mangler sin rå emne-JSON.",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_CHANGE_MISSING_SUBJECT_KEY":
    "En ventende ændring i opdagelse mangler sin emnenøgle.",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_REMATCH_MISSING_PREVIOUS_SUBJECT_KEY":
    "Et ventende nyt match i opdagelse mangler sin tidligere emnenøgle.",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_REMOVAL_MISSING_SUBJECT_KEY":
    "En ventende fjernelse i opdagelse mangler sin emnenøgle.",
  "error.reason.DOWNLOAD_CLIENT_CONFIG_JSON_INVALID":
    "Ugyldig konfigurations-JSON for downloadklient.",
  "error.reason.DOWNLOAD_PATH_MAPPING_DOWNLOAD_CLIENT_CONFIG_JSON_INVALID":
    "Ugyldig konfigurations-JSON for downloadklient.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_INVALID":
    "De gemte fjernstitilknytninger er ugyldige.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_DUPLICATES_EXISTING_REMOTE_PATH_ROOT":
    "En linje med fjernstitilknytning gentager en fjernsti, der allerede er tilknyttet.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_INVALID":
    "Hver linje med fjernstitilknytning skal bruge formatet REMOTE => LOCAL.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_LOCAL_PATH_INVALID":
    "En fjernstitilknytnings lokale sti skal være absolut.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_REMOTE_PATH_CANNOT_END_WHITESPACE":
    "En fjernstitilknytnings fjernsti må ikke slutte med mellemrum.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_REMOTE_PATH_CANNOT_START_WHITESPACE":
    "En fjernstitilknytnings fjernsti må ikke starte med mellemrum.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_REQUIRES_LOCAL_PATH":
    "En linje med fjernstitilknytning mangler sin lokale sti.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_REQUIRES_REMOTE_PATH":
    "En linje med fjernstitilknytning mangler sin fjernsti.",
  "error.reason.EVENTS_ACTIVE_PLUGIN_INSTALL_PROGRESS_NOT_FOUND":
    "Dette plugin har ingen installation i gang.",
  "error.reason.EVENTS_EPISODE_NOT_FOUND": "Afsnittet blev ikke fundet.",
  "error.reason.EVENTS_LIBRARY_ACCESS_DENIED":
    "Du har ikke adgang til dette bibliotek.",
  "error.reason.EXTERNAL_ACCOUNT_IDENTITY_MISMATCH":
    "Den eksterne konto er allerede tilknyttet en anden identitet hos udbyderen.",
  "error.reason.EXTERNAL_ACCOUNT_LINKED_ELSEWHERE":
    "Denne konto er allerede tilknyttet en anden bruger.",
  "error.reason.EXTERNAL_IMPORT_API_VERSION_EXPECTED_ONE_UNSUPPORTED":
    "Den eksterne applikations API-version understøttes ikke.",
  "error.reason.EXTERNAL_IMPORT_COULD_NOT_DETERMINE_VERSION":
    "Kunne ikke bestemme den eksterne applikations version.",
  "error.reason.EXTERNAL_IMPORT_DID_NOT_REPORT_API_VERSION":
    "Den eksterne applikation oplyste ingen API-version.",
  "error.reason.EXTERNAL_IMPORT_INVALID_HOST":
    "Kilde-URL'en har en ugyldig vært.",
  "error.reason.EXTERNAL_IMPORT_SESSION_GONE":
    "Importsessionen findes ikke længere. Opret forbindelse igen.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_APPLICATION_MISMATCH":
    "Kilde-URL'en tilhører en anden applikation.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_URL_INVALID": "Kilde-URL'en er ugyldig.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_URL_QUERY_OR_FRAGMENT":
    "Kilde-URL'en må ikke indeholde en forespørgselsstreng eller et fragment.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_UNREACHABLE":
    "Kunne ikke nå kildeapplikationen. Kontrollér URL'en, og at den kører.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_UNAUTHORIZED":
    "Kildeapplikationen afviste API-nøglen.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_RATE_LIMITED":
    "For mange forespørgsler til kildeapplikationen. Prøv igen om lidt.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_ENDPOINT_MISSING":
    "Kildeapplikationen tilbyder ikke det forventede API. Kontrollér URL'en og dens basissti.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_UNEXPECTED_RESPONSE":
    "Kildeapplikationen returnerede et svar, som Scryer ikke kunne læse.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_RESPONSE_TOO_LARGE":
    "Kildeapplikationen returnerede flere data, end Scryer accepterer.",
  "error.reason.RULE_IMPORT_INVALID_REQUEST":
    "Denne anmodning om regelimport er ugyldig.",
  "error.reason.RULE_IMPORT_REQUEST_CHANGED":
    "Denne import er allerede startet med en anden kilde. Start en ny import.",
  "error.reason.RULE_IMPORT_NOT_OWNED":
    "Denne regelimport findes ikke eller tilhører en anden bruger.",
  "error.reason.RULE_IMPORT_QUEUE_FULL":
    "Der kører for mange regelimporter. Vent på, at en bliver færdig.",
  "error.reason.RULE_IMPORT_API_KEY_REQUIRED":
    "Der kræves en API-nøgle til denne kilde.",
  "error.reason.RULE_IMPORT_TRANSLATOR_UNAVAILABLE":
    "Scryer kan endnu ikke konvertere regler fra denne kilde.",
  "error.reason.RULE_IMPORT_FETCH_FAILED":
    "Kunne ikke læse reglerne fra kildeapplikationen.",
  "error.reason.RULE_IMPORT_TOO_MANY_ITEMS":
    "Kilden har flere regler, end én import accepterer.",
  "error.reason.RULE_IMPORT_INTERRUPTED":
    "Regelimporten blev afbrudt, før den var færdig.",
  "error.reason.RULE_IMPORT_ALREADY_EXISTS":
    "Der findes allerede en regel med dette navn, så den blev sprunget over.",
  "error.reason.RULE_IMPORT_ITEM_FAILED": "Denne regel kunne ikke importeres.",
  "error.reason.RULE_IMPORT_PROFILES_UNAVAILABLE":
    "Nogle kvalitetsprofiler kunne ikke læses fra kilden.",
  "error.reason.RULE_IMPORT_TOO_MANY_PROFILE_SOURCES":
    "Kilden henviser til flere tilsluttede applikationer, end én import læser.",
  "error.reason.RULE_IMPORT_FORMAT_UNTRANSLATABLE":
    "Dette brugerdefinerede format bruger betingelser, som Scryer ikke kan konvertere, så ingen regel blev gemt.",
  "error.reason.RULE_IMPORT_FORMAT_UNREADABLE":
    "Dette brugerdefinerede format kunne ikke læses, så ingen regel blev gemt.",
  "error.reason.RULE_IMPORT_PROFILE_SCORES_UNMATCHED":
    "Kvalitetsprofilerne giver dette format forskellige point, og Scryer kan ikke matche nogle af dem til én Scryer-kvalitetsprofil. Reglen giver 0 point, indtil du gennemgår den.",
  "error.reason.RULE_IMPORT_PLAN_FAILED":
    "Scryer kunne ikke forberede importen ud fra sine egne indstillinger. Ingen regler blev gemt.",
  "error.reason.RULE_IMPORT_PROFILE_SCORES_APPLIED":
    "Pointene følger Scryer-kvalitetsprofilen med samme navn.",
  "error.reason.RULE_IMPORT_FORMAT_UNSCORED":
    "Alle kvalitetsprofiler giver dette format 0 point, så reglen giver 0 point.",
  "error.reason.RULE_IMPORT_GROUP_UNTRANSLATABLE":
    "Denne regelgruppe kunne ikke oversættes, så den blev gemt som en startregel, der skal færdiggøres manuelt.",
  "error.reason.MAINTAINERR_IMPORT_JSON_TOO_LARGE":
    "Maintainerr returnerede flere data, end én import læser.",
  "error.reason.MAINTAINERR_IMPORT_GROUPS_JSON_INVALID":
    "Maintainerrs regelgrupper kunne ikke læses.",
  "error.reason.MAINTAINERR_IMPORT_CONSTANTS_JSON_INVALID":
    "Maintainerrs regelkatalog kunne ikke læses.",
  "error.reason.MAINTAINERR_IMPORT_GROUPS_TOO_MANY":
    "Maintainerr har flere regelgrupper, end én import accepterer.",
  "error.reason.MAINTAINERR_IMPORT_PROFILES_JSON_INVALID":
    "De Sonarr- eller Radarr-kvalitetsprofiler, som Maintainerr returnerede, kunne ikke læses.",
  "error.reason.EXTERNAL_IMPORT_VERSION_EXPECTED_MAJOR_NEWER_UNSUPPORTED":
    "Denne version af den eksterne applikation understøttes ikke; der kræves en nyere hovedversion.",
  "error.reason.FOLDER_OWNERSHIP_CANNOT_CLAIM_LIBRARY_ROOT_TITLE_FOLDER":
    "En rodmappe i biblioteket kan ikke gøres til titelmappe.",
  "error.reason.FOLDER_OWNERSHIP_CANNOT_COMPARE_FOLDER_FOLDER_OWNED_TITLE":
    "Kan ikke sammenligne mappen med en mappe, der ejes af en anden titel.",
  "error.reason.FOLDER_OWNERSHIP_CANNOT_INSPECT_FOLDER_OWNED_ANOTHER_TITLE":
    "Kan ikke undersøge en mappe, der ejes af en anden titel.",
  "error.reason.FOLDER_OWNERSHIP_CANNOT_INSPECT_TITLE_FOLDER":
    "Kan ikke undersøge titelmappen.",
  "error.reason.FOLDER_OWNERSHIP_CANNOT_RESOLVE_TITLE_FOLDER":
    "Kan ikke afgøre titelmappen.",
  "error.reason.FOLDER_OWNERSHIP_FOLDER_ALREADY_OWNED_TITLE":
    "Mappen ejes allerede af en anden titel.",
  "error.reason.FOLDER_OWNERSHIP_FOLDER_NOT_TITLE_BOUNDARY":
    "Titlens registrerede mappe er en rodmappe i biblioteket, ikke en titelmappe; ret titlens mappe først.",
  "error.reason.FOLDER_OWNERSHIP_FOLDER_OVERLAPS_FOLDER_OWNED_TITLE":
    "Mappen overlapper en mappe, der ejes af en anden titel.",
  "error.reason.FOLDER_OWNERSHIP_PATH_OUTSIDE_LIBRARY_ROOT":
    "Kan ikke gøre krav på en titelmappe uden for bibliotekets rodmapper.",
  "error.reason.FOLDER_OWNERSHIP_RECYCLE_RESTORE_DESTINATION_OVERLAPS_ANOTHER_TITLE_S_OWNED_FOLDER":
    "Destinationen for gendannelse fra papirkurven overlapper en mappe, der ejes af en anden titel; filerne i papirkurven blev bevaret.",
  "error.reason.FOLDER_OWNERSHIP_RECYCLE_RESTORE_PATH_OUTSIDE_TITLE_S_CURRENT_OWNED_FOLDER":
    "Stien for gendannelse fra papirkurven ligger uden for titlens nuværende mappe; afklar ændringen af mappen før gendannelse.",
  "error.reason.FOLDER_OWNERSHIP_TITLE_ALREADY_OWNS_ANOTHER_FOLDER":
    "Denne titel ejer allerede en anden mappe.",
  "error.reason.FOLDER_OWNERSHIP_TITLE_FOLDER_CHANGED":
    "Titlens mappe blev ændret, mens dette blev gemt. Genindlæs, og prøv igen.",
  "error.reason.FOLDER_OWNERSHIP_TITLE_FOLDER_INVALID":
    "Titelmappen skal være en absolut sti uden henvisninger til overordnede mapper.",
  "error.reason.FOLDER_OWNERSHIP_TITLE_FOLDER_NO_EXISTING_ANCESTOR":
    "Drevet eller diskenheden for titelmappen mangler.",
  "error.missingDriveNamed":
    "Titelmappen {{titleFolder}} kan ikke nås: drevet eller diskenheden {{missingDrive}} mangler.",
  "error.weaverVersionUnsupportedNamed":
    "Torrents kræver Weaver {{requiredVersion}} eller nyere; denne Weaver oplyser version {{reportedVersion}}.",
  "error.unprovenLinkLeftBehindNamed":
    "Et link oprettet på destinationen kunne ikke bevises at være kilden og kunne ikke fjernes, så det ligger stadig på {{leftBehindPath}}. Kilden blev bevaret; kontrollér den sti, før du prøver igen.",
  "error.reason.FOLDER_OWNERSHIP_TITLE_FOLDER_PATH_REQUIRED":
    "Stien til titelmappen er påkrævet.",
  "error.reason.FS_SAFETY_CONFIGURED_MEDIA_ROOT_EMPTY":
    "En konfigureret medierodmappe er tom.",
  "error.reason.FS_SAFETY_CONFIGURED_MEDIA_ROOT_NOT_DIRECTORY":
    "En konfigureret medierodmappe er ikke en mappe.",
  "error.reason.FS_SAFETY_CONFIGURED_MEDIA_ROOT_SYMLINK":
    "En konfigureret medierodmappe er et symbolsk link.",
  "error.reason.FS_SAFETY_CONFIGURED_MEDIA_ROOT_UNAVAILABLE":
    "En konfigureret medierodmappe er ikke tilgængelig.",
  "error.reason.FS_SAFETY_CONFIGURED_MEDIA_ROOT_UNREADABLE":
    "En konfigureret medierodmappe kan ikke læses.",
  "error.reason.HTTP_API_EXPLORER_DISABLED": "API-stifinderen er deaktiveret.",
  "error.reason.HTTP_API_EXPLORER_MODE_DUPLICATE":
    "Dublet af adgangstilstand for API-stifinderen.",
  "error.reason.HTTP_API_EXPLORER_MODE_INVALID":
    "Ugyldig adgangstilstand for API-stifinderen.",
  "error.reason.HTTP_API_EXPLORER_SESSION_CHANGED":
    "API-stifinderens session er ændret.",
  "error.reason.HTTP_API_EXPLORER_WEB_SESSION_REQUIRED":
    "API-stifinderen kræver en websession.",
  "error.reason.HTTP_AUTHORIZATION_HEADER_INVALID":
    "Ugyldig Authorization-header.",
  "error.reason.HTTP_BACKUP_BUNDLE_NOT_FOUND":
    "Sikkerhedskopipakken blev ikke fundet.",
  "error.reason.HTTP_BACKUP_DOWNLOAD_AUTHORIZATION_INVALID":
    "Godkendelsen til download af sikkerhedskopien er ugyldig.",
  "error.reason.HTTP_BACKUP_DOWNLOAD_AUTHORIZATION_REQUIRED":
    "Godkendelse er påkrævet for at downloade sikkerhedskopien.",
  "error.reason.HTTP_BACKUP_FILENAME_INVALID":
    "Ugyldigt filnavn for sikkerhedskopi.",
  "error.reason.HTTP_BACKUP_METADATA_NOT_FOUND":
    "Sikkerhedskopiens metadata blev ikke fundet.",
  "error.reason.HTTP_BACKUP_TICKET_QUERY_FORBIDDEN":
    "Forespørgsel med billet til download af sikkerhedskopi accepteres ikke.",
  "error.reason.HTTP_RELEASE_DOWNLOAD_REQUEST_INVALID":
    "Ugyldig anmodning om download af udgivelse.",
  "error.reason.IDENTITY_ADMINISTRATOR_BOOTSTRAP_SEED_STALE":
    "Standardadministratorens startværdi blev ændret under opstarten.",
  "error.reason.IDENTITY_API_KEY_NOT_ENVIRONMENT_MANAGED":
    "En API-nøgle med dette opslags-id administreres ikke af miljøet.",
  "error.reason.IDENTITY_AUTHENTICATION_SESSION_INVALIDATED":
    "Godkendelsessessionen blev ugyldiggjort.",
  "error.reason.IDENTITY_EMBY_ACCOUNT_DISABLED": "Emby-kontoen er deaktiveret.",
  "error.reason.IDENTITY_EMBY_API_KEY_LIST_ACCESS_DENIED":
    "Emby-administratoren kan ikke vise API-nøgler.",
  "error.reason.IDENTITY_EMBY_AVATAR_ID_INVALID":
    "Ugyldigt id for Emby-avatar.",
  "error.reason.IDENTITY_EMBY_BASE_URL_INVALID":
    "Emby-basis-URL'en er ugyldig.",
  "error.reason.IDENTITY_EMBY_BASE_URL_PATH_FORBIDDEN":
    "Emby-basis-URL'en må ikke indeholde stisegmenter.",
  "error.reason.IDENTITY_EMBY_BASE_URL_UNSAFE":
    "Emby-basis-URL'en skal være en absolut HTTP(S)-URL uden loginoplysninger, forespørgsel eller fragment.",
  "error.reason.IDENTITY_EMBY_CONNECT_CREDENTIALS_INVALID":
    "Ugyldige Emby Connect-loginoplysninger.",
  "error.reason.IDENTITY_EMBY_CONNECT_SERVER_ACCESS_DENIED":
    "Emby Connect-kontoen har ikke adgang til den konfigurerede server.",
  "error.reason.IDENTITY_EMBY_CONNECT_SIGN_IN_FAILED":
    "Login med Emby Connect mislykkedes.",
  "error.reason.IDENTITY_EMBY_CREDENTIALS_INVALID":
    "Ugyldige Emby-loginoplysninger.",
  "error.reason.IDENTITY_EMBY_CREDENTIAL_INVALID":
    "Emby-loginoplysningen er ugyldig.",
  "error.reason.IDENTITY_EMBY_ENDPOINT_URL_INVALID":
    "Emby-endepunktets URL er ugyldig.",
  "error.reason.IDENTITY_EMBY_LOCAL_ADMINISTRATOR_REQUIRED":
    "Emby-kontoen skal være lokal administrator.",
  "error.reason.IDENTITY_EMBY_SERVER_IDENTITY_MISMATCH":
    "Emby-serverens identitet passer ikke til den gemte forbindelse.",
  "error.reason.IDENTITY_EMBY_SERVER_NOT_RECOGNIZED":
    "Den angivne URL er ikke en Emby-server.",
  "error.reason.IDENTITY_EMBY_USER_LIST_ACCESS_DENIED":
    "Emby-API-nøglen er ugyldig eller kan ikke vise brugere.",
  "error.reason.IDENTITY_EMBY_USER_VERIFICATION_FAILED":
    "Verificering af Emby-brugeren mislykkedes.",
  "error.reason.IDENTITY_EXTERNAL_ACCOUNT_IDENTITY_REQUIRED":
    "Den eksterne kontos identitet skal være til stede ved overtagelse.",
  "error.reason.IDENTITY_EXTERNAL_ACCOUNT_NOT_FOUND":
    "Den eksterne konto blev ikke fundet.",
  "error.reason.IDENTITY_JELLYFIN_ADMINISTRATOR_REQUIRED":
    "Jellyfin-kontoen skal være administrator for at oprette en Scryer-API-nøgle.",
  "error.reason.IDENTITY_JELLYFIN_ADMIN_CREDENTIALS_INVALID":
    "Ugyldige Jellyfin-administratorloginoplysninger.",
  "error.reason.IDENTITY_JELLYFIN_API_KEY_LIST_ACCESS_DENIED":
    "Jellyfin-administratortokenet kan ikke vise API-nøgler.",
  "error.reason.IDENTITY_JELLYFIN_API_KEY_UNAVAILABLE":
    "Jellyfin-API-nøglen er ikke tilgængelig.",
  "error.reason.IDENTITY_JELLYFIN_API_KEY_URL_INVALID":
    "URL'en for Jellyfin-API-nøglen er ugyldig.",
  "error.reason.IDENTITY_JELLYFIN_API_KEY_USER_LIST_ACCESS_DENIED":
    "Jellyfin-API-nøglen er ugyldig eller har ikke adgang til brugerlisten.",
  "error.reason.IDENTITY_JELLYFIN_AUTHENTICATION_URL_INVALID":
    "Jellyfins godkendelses-URL er ugyldig.",
  "error.reason.IDENTITY_JELLYFIN_BASE_URL_INVALID":
    "Jellyfin-basis-URL'en er ugyldig.",
  "error.reason.IDENTITY_JELLYFIN_BASE_URL_QUERY_FRAGMENT_FORBIDDEN":
    "Basis-URL'en for Jellyfin-forbindelsen må ikke indeholde en forespørgsel eller et fragment.",
  "error.reason.IDENTITY_JELLYFIN_CREDENTIALS_INVALID":
    "Ugyldige Jellyfin-loginoplysninger.",
  "error.reason.IDENTITY_JELLYFIN_SERVER_NOT_RECOGNIZED":
    "Den angivne URL identificerede sig ikke som en Jellyfin-server.",
  "error.reason.IDENTITY_JELLYFIN_SYSTEM_INFO_URL_INVALID":
    "URL'en for Jellyfins systemoplysninger er ugyldig.",
  "error.reason.IDENTITY_JELLYFIN_USERS_URL_INVALID":
    "URL'en for Jellyfin-brugere er ugyldig.",
  "error.reason.IDENTITY_JELLYFIN_USER_ID_INVALID":
    "Jellyfin-bruger-id'et er ugyldigt.",
  "error.reason.IDENTITY_JELLYFIN_USER_LIST_ACCESS_DENIED":
    "Jellyfin-API-nøglen er ugyldig eller kan ikke vise brugere.",
  "error.reason.IDENTITY_JELLYFIN_USER_URL_INVALID":
    "URL'en for Jellyfin-brugeren er ugyldig.",
  "error.reason.IDENTITY_JELLYFIN_USER_VERIFICATION_FAILED":
    "Verificering af Jellyfin-brugeren mislykkedes.",
  "error.reason.IDENTITY_LAST_SIGN_IN_METHOD_REQUIRED":
    "Den sidste tilgængelige loginmetode kan ikke fjernes.",
  "error.reason.IDENTITY_LOGIN_VERIFICATION_CHALLENGE_NOT_FOUND":
    "Udfordringen til loginverificering blev ikke fundet.",
  "error.reason.IDENTITY_MEDIA_SERVER_BASE_URL_INVALID":
    "Medieserverens basis-URL er ugyldig.",
  "error.reason.IDENTITY_MEDIA_SERVER_REFRESH_API_KEY_REQUIRED":
    "Opdatering af medieserveren kræver en API-nøgle.",
  "error.reason.IDENTITY_MEDIA_SERVER_SCAN_API_KEY_REQUIRED":
    "Katalogscanning af medieserveren kræver en API-nøgle.",
  "error.reason.IDENTITY_MEDIA_SERVER_SIGNAL_USER_ID_REQUIRED":
    "Læsning af et signal fra medieserveren kræver et bruger-id hos udbyderen.",
  "error.reason.IDENTITY_OAUTH_CLIENT_DISABLED_UNAVAILABLE":
    "OAuth-klienten er deaktiveret eller ikke tilgængelig.",
  "error.reason.IDENTITY_OAUTH_GRANT_NOT_FOUND":
    "OAuth-tildelingen blev ikke fundet.",
  "error.reason.IDENTITY_PASSKEY_DELETION_SESSION_STALE":
    "Sessionen til sletning af adgangsnøgle er ikke længere aktuel.",
  "error.reason.IDENTITY_PASSKEY_ENROLLMENT_SESSION_STALE":
    "Sessionen til registrering af adgangsnøgle er ikke længere aktuel.",
  "error.reason.IDENTITY_PASSWORD_CHANGE_NOT_REQUIRED":
    "Det er ikke længere påkrævet at skifte adgangskode.",
  "error.reason.IDENTITY_PLEX_AUTH_TOKEN_INVALID":
    "Ugyldigt Plex-godkendelsestoken.",
  "error.reason.IDENTITY_PLEX_AUTH_TOKEN_REQUIRED":
    "Plex-godkendelsestoken er påkrævet.",
  "error.reason.IDENTITY_PLEX_REFRESH_SERVER_REQUIRED":
    "Opdatering af Plex kræver en valgt server.",
  "error.reason.IDENTITY_PLEX_SCAN_SERVER_REQUIRED":
    "Katalogscanning af Plex kræver en valgt server.",
  "error.reason.IDENTITY_PLEX_SERVER_ACCESS_DENIED":
    "Plex-kontoen har ikke adgang til den konfigurerede server.",
  "error.reason.IDENTITY_PLEX_USER_LIST_ACCESS_DENIED":
    "Plex-tokenet er ugyldigt eller kan ikke vise brugere.",
  "error.reason.IDENTITY_RECOVERY_CODE_SESSION_STALE":
    "Sessionen til udskiftning af gendannelseskoder er ikke længere aktuel.",
  "error.reason.IDENTITY_TOTP_CHALLENGE_NOT_FOUND":
    "TOTP-udfordringen blev ikke fundet.",
  "error.reason.IDENTITY_TOTP_CREDENTIAL_NOT_FOUND":
    "TOTP-loginoplysningen blev ikke fundet.",
  "error.reason.IDENTITY_TOTP_DISABLEMENT_SESSION_STALE":
    "Sessionen til deaktivering af TOTP er ikke længere aktuel.",
  "error.reason.IDENTITY_TOTP_ENROLLMENT_SESSION_STALE":
    "Sessionen til registrering af TOTP er ikke længere aktuel.",
  "error.reason.IDENTITY_USER_NOT_FOUND": "Brugeren blev ikke fundet.",
  "error.reason.IDENTITY_USER_UI_SETTINGS_NOT_FOUND":
    "Brugerens indstillinger for brugerfladen blev ikke fundet.",
  "error.reason.IDENTITY_WEBAUTHN_CHALLENGE_NOT_FOUND":
    "WebAuthn-udfordringen blev ikke fundet.",
  "error.reason.IDENTITY_WEBAUTHN_CREDENTIAL_NOT_FOUND":
    "WebAuthn-loginoplysningen blev ikke fundet.",
  "error.reason.IMPORT_ACTIVE_IMPORT_STREAM_NOT_FOUND":
    "Den aktive importstrøm blev ikke fundet.",
  "error.reason.IMPORT_ARCHIVE_DISCOVERY_DIRECTORY_DEPTH_LIMIT_EXCEEDED":
    "Grænsen for mapper eller dybde ved søgning i arkiver blev overskredet.",
  "error.reason.IMPORT_ARCHIVE_DISCOVERY_ENTRY_LIMIT_EXCEEDED":
    "Grænsen for elementer ved søgning i arkiver blev overskredet.",
  "error.reason.IMPORT_ARCHIVE_ENTRY_ESCAPES_EXTRACTION_DIRECTORY":
    "Et element i arkivet går uden for udpakningsmappen.",
  "error.reason.ARCHIVE_EXTRACTION_IN_PROGRESS":
    "Downloadens arkiver er ved at blive udpakket; importen venter på dem.",
  "error.reason.ARCHIVE_EXTRACTION_WORKSPACE_OCCUPIED":
    "Downloadens udpakningsmappe indeholder noget, som Scryer ikke har oprettet til den; det bliver liggende. Ryd mappen, og prøv derefter importen igen.",
  "error.reason.ARCHIVE_EXTRACTION_WAITING":
    "En tidligere udpakning af downloadens arkiver mislykkedes; næste forsøg er ikke planlagt endnu.",
  "error.reason.ARCHIVE_EXTRACTION_FAILED":
    "Downloadens arkiver kunne ikke udpakkes; importen prøver igen senere.",
  "error.reason.ARCHIVE_EXTRACTION_TIMED_OUT":
    "Udpakningen af downloadens arkiver tog for lang tid; importen prøver igen senere.",
  "error.reason.ARCHIVE_EXTRACTION_BLOCKED":
    "Downloadens arkiver kunne ikke udpakkes ved noget forsøg; prøv importen igen for at forsøge på ny.",
  "error.reason.ARCHIVE_EXTRACTION_HELD":
    "Udpakningen af downloadens arkiver blev blokeret tidligere; prøv importen igen for at forsøge på ny.",
  "error.reason.BLOCKLIST_IMPORT_NOT_AN_UPGRADE":
    "Downloadet, men filen var ikke bedre end den, der allerede er i biblioteket. Blokeret på alle indeksere, så den ikke downloades igen.",
  "error.reason.IMPORT_ARCHIVE_EXTRACTION_REQUIRES_RESOLVED_IMPORT_DESTINATION_BEFORE_STAGING_OUTPUT":
    "Arkivudpakning kræver en afklaret importdestination, før output klargøres.",
  "error.reason.IMPORT_ARCHIVE_HOLDS_ARCHIVES_NESTED_MORE_LEVELS_DEEP":
    "Arkivet indeholder arkiver, der er indlejret mere end 2 niveauer dybt.",
  "error.reason.IMPORT_ARCHIVE_HOLDS_MORE_NESTED_ARCHIVES":
    "Arkivet indeholder mere end 16 indlejrede arkiver.",
  "error.reason.IMPORT_ARCHIVE_MATCHED_TITLE_BUT_EXTRACTED_WORKSPACE_COULD_NOT_MOVED_WITHOUT_COPYING":
    "Arkivet matchede en titel, men de udpakkede filer kunne ikke flyttes til titlens destination uden kopiering.",
  "error.reason.IMPORT_ARCHIVE_OUTPUT_DIRECTORY_NOT_INSIDE_STAGING_WORKSPACE":
    "Arkivets outputmappe ligger ikke inde i klargøringsområdet.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_DOES_NOT_SUPPORT_EXTRACTION":
    "Arkivpluginnet understøtter ikke udpakning af dette arkivformat.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_MANIFEST_OUTPUT_NOT_REGULAR_FILE":
    "Output i arkivpluginnets manifest er ikke en almindelig fil.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_MANIFEST_SIZE_MISMATCH":
    "Arkivpluginnets manifest angiver en anden størrelse for en udpakket fil.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_CONTAINS_SYMLINK":
    "Arkivpluginnets output indeholder et symbolsk link.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_CONTAINS_TOO_MANY_DIRECTORIES":
    "Arkivpluginnets output indeholder for mange mapper.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_CONTAINS_TOO_MANY_ENTRIES":
    "Arkivpluginnets output indeholder for mange elementer.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_CONTAINS_TOO_MANY_FILES":
    "Arkivpluginnets output indeholder for mange filer.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_EXCEEDS_BYTES":
    "Arkivpluginnets output overskrider grænsen på 2 TiB.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_NOT_REGULAR_FILE":
    "Arkivpluginnets output er ikke en almindelig fil.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_TOO_LARGE":
    "Arkivpluginnets output er for stort.",
  "error.reason.IMPORT_ARCHIVE_REEXTRACTION_FAILED":
    "Arkivet matchede en titel, men kunne ikke udpakkes igen under titlens destination.",
  "error.reason.IMPORT_ARCHIVE_SOURCE_LIES_INSIDE_OWN_EXTRACTION_OUTPUT":
    "Arkivets kilde ligger inde i sit eget udpakningsoutput.",
  "error.reason.IMPORT_ARCHIVE_SOURCE_METADATA_ESCAPES_SOURCE_DIRECTORY":
    "Metadata for arkivets kilde går uden for kildemappen.",
  "error.reason.IMPORT_ARCHIVE_SOURCE_METADATA_EXCEEDS_ENTRY_LIMIT":
    "Metadata for arkivets kilde overskrider grænsen for elementer.",
  "error.reason.IMPORT_ARCHIVE_SOURCE_METADATA_MUST_IDENTIFY_REGULAR_FILE":
    "Metadata for arkivets kilde skal angive en almindelig fil.",
  "error.reason.IMPORT_ARCHIVE_SOURCE_NOT_REGULAR_DIRECTORY":
    "Arkivets kilde er ikke en almindelig mappe.",
  "error.reason.IMPORT_ARCHIVE_SOURCE_SYMLINK_FORBIDDEN":
    "Arkivets kilde må ikke være et symbolsk link.",
  "error.reason.IMPORT_ARCHIVE_STAGING_OUTPUT_DIRECTORY_NOT_EMPTY":
    "Arkivets outputmappe til klargøring er ikke tom.",
  "error.reason.IMPORT_ARR_SOURCE_WARMUP_RESULT_NOT_FOUND":
    "Resultaterne af importkontrollen for Sonarr eller Radarr er ikke længere tilgængelige. Start kontrollen igen.",
  "error.reason.IMPORT_CHANGED_WHILE_RETRY_REQUESTED":
    "Importen blev ændret, mens der blev anmodet om et nyt forsøg; opdater dens historik.",
  "error.reason.IMPORT_CLEANUP_ATTRIBUTION_MISSING":
    "Den registrerede oprydning har ingen gyldig routingtilskrivning.",
  "error.reason.IMPORT_CLEANUP_LOCATOR_REUSED_IDENTITY_AMBIGUOUS":
    "Oprydningens lokator er genbrugt, eller identiteten er tvetydig.",
  "error.reason.IMPORT_CLEANUP_STATE_INVALID":
    "Den registrerede oprydningstilstand er ugyldig.",
  "error.reason.IMPORT_CLEANUP_TARGET_IS_OUTPUT_ROOT":
    "Nægter at slette downloadklientens outputrodmappe.",
  "error.reason.IMPORT_CLEANUP_TARGET_OVERLAPS_LIBRARY_ROOT":
    "Nægter at slette downloadklientens indhold, fordi det overlapper en konfigureret rodmappe i biblioteket.",
  "error.reason.IMPORT_CLIENT_DOES_NOT_REPORT_COMPLETED_DOWNLOAD":
    "Klienten melder ikke en færdig download; et nyt importforsøg kan ikke genstarte en mislykket eller aktiv download.",
  "error.reason.IMPORT_CLIENT_JOB_ID_NOW_BELONGS_DIFFERENT_DOWNLOAD":
    "Klientens job-id tilhører nu en anden download; brug manuel import til de bevarede filer.",
  "error.reason.IMPORT_CLIENT_REPORTED_SUBTITLE_NOT_REGULAR_FILE":
    "Underteksten, som klienten meldte, er ikke en almindelig fil.",
  "error.reason.IMPORT_CLIENT_REPORTED_SUBTITLE_REPARSE_POINT":
    "Underteksten, som klienten meldte, er et reparsepunkt.",
  "error.reason.IMPORT_CLIENT_RETURNED_DIFFERENT_DOWNLOAD_IDENTITY":
    "Klienten returnerede en anden downloadidentitet; opdater, og prøv igen.",
  "error.reason.IMPORT_COMPLETED_DOWNLOAD_NOT_OBSERVED_YET":
    "Den færdige download er ikke set endnu; frigiv igen, når den er.",
  "error.reason.IMPORT_COMPLETED_SOURCE_NO_TRUSTWORTHY_DOWNLOAD_IDENTITY":
    "Den færdige kilde har ingen pålidelig downloadidentitet; brug manuel import.",
  "error.reason.IMPORT_COPY_KEPT_SOURCE_GONE":
    "Kopien blev beholdt på destinationen, fordi kilden ikke længere har filen.",
  "error.reason.IMPORT_DESTINATION_ALIAS_UNKNOWN":
    "Kunne ikke afgøre, om den eksisterende destination er selve kildefilen. Intet blev fjernet. Hvis en bevaret sti vises, ligger kilden der i stedet for under sit eget navn.",
  "error.reason.IMPORT_DESTINATION_IS_SOURCE":
    "Den eksisterende destination er selve kildefilen, så hvis kilden fjernes, fjernes den eneste kopi. Intet blev fjernet.",
  "error.reason.IMPORT_DESTINATION_OCCUPIED":
    "Der ligger allerede en fil, som denne import ikke har placeret, på destinationen. Intet blev erstattet.",
  "error.reason.IMPORT_DISC_IMPORT_TARGETS_INVALID":
    "Mål for diskimport skal svare nøjagtigt til dens eksplicitte afsnitstilknytninger.",
  "error.reason.IMPORT_DISC_SELECTION_CANNOT_INCLUDE_SEPARATE_EPISODE_SERIES_MOVIE_TARGET":
    "Diskvalget kan ikke indeholde et separat mål for et afsnit eller en seriefilm.",
  "error.reason.IMPORT_DISC_SELECTION_MAPPING_LIMIT_EXCEEDED_INVALID":
    "Ugyldigt diskvalg, eller grænsen for tilknytninger er overskredet.",
  "error.reason.IMPORT_DISC_TITLES_REQUIRE_DISTINCT_EXPLICIT_SINGLE_EPISODE_MAPPINGS":
    "Disktitler kræver særskilte, eksplicitte tilknytninger til enkelte afsnit.",
  "error.reason.IMPORT_DISK_FULL":
    "Der er ikke nok diskplads til at importere filen.",
  "error.reason.IMPORT_DOWNLOAD_ALREADY_BEING_IMPORTED":
    "Denne download importeres allerede.",
  "error.reason.IMPORT_DOWNLOAD_ALREADY_SETTLED":
    "Downloaden er allerede afklaret; opdater dens historik.",
  "error.reason.IMPORT_DOWNLOAD_AWAITING_IMPORT_RETRY_RECONCILIATION":
    "Denne download venter på afstemning af et nyt importforsøg.",
  "error.reason.IMPORT_DOWNLOAD_BUSY_IMPORT_CHANGED":
    "Downloaden er optaget, eller importen er ændret; opdater, og prøv igen.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_COMPLETED_DOWNLOAD_NOT_FOUND":
    "Downloadklientens færdige download er ikke tilgængelig til oprydning af indhold.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_CONFIGURATION_NO_LONGER_MATCHES_SOURCE":
    "Downloadklientens konfiguration passer ikke længere til denne kilde; brug manuel import.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_NOT_FOUND":
    "Downloadklienten blev ikke fundet.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PATH_MAPPING_UNUSABLE_LOCAL_ROOT":
    "Downloadklientens stitilknytning har en ubrugelig lokal rodmappe.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_CLEANUP_CHECKPOINT_NOT_DIRECTORY":
    "Kontrolpunktet for oprydning af downloadklientens indhold er ikke en mappe.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_CLEANUP_REQUIRES_CONFIGURED_CLIENT_ID":
    "Oprydning af downloadklientens indhold kræver et konfigureret klient-id.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_PATH_INVALID":
    "Stien til downloadklientens indhold skal være absolut.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_PATH_NOT_FILE_DIRECTORY_SYMLINK":
    "Stien til downloadklientens indhold er ikke en fil, mappe eller et symbolsk link.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_PATH_OUTSIDE_OUTPUT_ROOT":
    "Stien til downloadklientens indhold ligger uden for klientens outputrodmappe.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_PATH_TRAVERSES_SYMLINK":
    "Stien til downloadklientens indhold går gennem et symbolsk link.",
  "error.reason.IMPORT_DOWNLOAD_FAILED":
    "Downloaden mislykkedes; prøv downloaden igen før import.",
  "error.reason.IMPORT_DOWNLOAD_HOLDS_MORE_ARCHIVE_SETS":
    "Downloaden indeholder mere end 256 arkivsæt.",
  "error.reason.IMPORT_DOWNLOAD_NO_STABLE_IDENTITY_YET":
    "Denne download har endnu ingen stabil identitet; dens kilder holdes tilbage.",
  "error.reason.IMPORT_DOWNLOAD_NO_TITLE_AUTHORIZE_RELEASE_AGAINST":
    "En import af denne download har ingen titel at godkende frigivelsen op imod.",
  "error.reason.IMPORT_DOWNLOAD_PAYLOAD_DIRECTORY_NO_LONGER_REAL_DIRECTORY":
    "Downloadens indholdsmappe er ikke længere en rigtig mappe.",
  "error.reason.IMPORT_DOWNLOAD_PAYLOAD_DIRECTORY_TOO_MANY_ENTRIES_INVENTORY_SAFELY":
    "Downloadens indholdsmappe har for mange elementer til at kunne opgøres sikkert.",
  "error.reason.IMPORT_DOWNLOAD_PAYLOAD_INVENTORY_ENTRY_NOT_SAFE_RELATIVE_PATH":
    "Et element i opgørelsen af downloadens indhold er ikke en sikker relativ sti.",
  "error.reason.IMPORT_DOWNLOAD_STATE_UNAVAILABLE":
    "Klientens aktuelle downloadtilstand kunne ikke fastslås; prøv igen, når dens historik er tilgængelig.",
  "error.reason.IMPORT_DOWNLOAD_STILL_BEING_IMPORTED":
    "Denne download importeres stadig; frigiv dens kilder, når det er færdigt.",
  "error.reason.IMPORT_DO_NOT_ACCESS_ANY_LIBRARIES":
    "Du har ikke adgang til nogen biblioteker.",
  "error.reason.IMPORT_EPISODE_LOOKUP_FAILED": "Afsnittet kunne ikke indlæses.",
  "error.reason.IMPORT_EPISODE_NOT_FOUND": "Afsnittet blev ikke fundet.",
  "error.reason.IMPORT_EPISODIC_DISCS_REQUIRE_PLAYBACK_TITLE_MAPPINGS":
    "Diske med afsnit kræver tilknytninger af afspilningstitler; filmdiske kan ikke tilknytte afsnit.",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_DEDUPKEY_DUPLICATED":
    "Konfigurationen af ekstern import angiver den samme post mere end én gang.",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_INSTANCEID_DUPLICATED":
    "Dublet af instanceId i konfigurationen af ekstern import.",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_CANNOT_EMPTY":
    "Et udkast til en hemmelighed i konfigurationen af ekstern import må ikke være tomt; ryd udkastet i stedet.",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_OUT_OF_RANGE":
    "En hemmelighed i konfigurationen af ekstern import er for lang.",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_REQUIRED":
    "En hemmelighed i konfigurationen af ekstern import må ikke være tom.",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_SUPPORTS_MOST":
    "Konfigurationen af ekstern import understøtter højst 500 tilsidesættelser af hver type.",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_SUPPORTS_MOST_INSTANCE_API_KEYS":
    "Konfigurationen af ekstern import understøtter højst 25 API-nøgler til instanser.",
  "error.reason.IMPORT_EXTRACTED_ARCHIVE_WORKSPACE_UNAVAILABLE":
    "Arbejdsområdet med udpakkede arkiver er ikke tilgængeligt.",
  "error.reason.IMPORT_FILE_NOT_FOUND": "Kildefilen blev ikke fundet.",
  "error.reason.IMPORT_FILE_PAYLOAD_CHANGED_SINCE_IMPORT":
    "Filens indhold er ændret siden importen; kilden og klientens post bevares.",
  "error.reason.IMPORT_FILE_PAYLOAD_CLEANUP_REQUIRES_DURABLE_JOB_OWNERSHIP":
    "Oprydning af filindhold kræver varigt ejerskab af jobbet.",
  "error.reason.IMPORT_FILE_PAYLOAD_OWNERSHIP_UNVERIFIED":
    "Ejerskabet af filens indhold er ikke verificeret; kilden og klientens post bevares.",
  "error.reason.IMPORT_GRAB_DOWNLOAD_CAME_COULD_NOT_RESOLVED":
    "Den hentning, denne download kom fra, kunne ikke afgøres; frigiv igen, når det er muligt.",
  "error.reason.IMPORT_IMPORTED_VIDEO_NO_FILENAME_STEM":
    "Den importerede video har ingen filnavnsstamme.",
  "error.reason.IMPORT_IMPORTED_VIDEO_NO_PARENT_DIRECTORY":
    "Den importerede video har ingen overordnet mappe.",
  "error.reason.IMPORT_INSUFFICIENT_DISK_ALLOWANCE_SCENE_SUBTITLES":
    "Utilstrækkelig diskkvote til sceneundertekster; arbejdsområdet er bevaret.",
  "error.reason.IMPORT_IO_FAILED": "Filsystemhandlingen mislykkedes.",
  "error.reason.IMPORT_LIBRARY_ACCESS_DENIED":
    "Du har ikke adgang til dette bibliotek.",
  "error.reason.IMPORT_MANUAL_IMPORT_CANDIDATE_IDS_INVALID":
    "Kandidat-id'er til manuel import skal være unikke.",
  "error.reason.IMPORT_MANUAL_IMPORT_CANDIDATE_ID_REQUIRED":
    "Kandidat-id til manuel import er påkrævet.",
  "error.reason.IMPORT_MANUAL_IMPORT_CANDIDATE_REQUIRED":
    "Mindst én kandidat til manuel import er påkrævet.",
  "error.reason.IMPORT_MANUAL_IMPORT_EPISODE_TARGET_DOES_NOT_BELONG_TITLE":
    "Et afsnitsmål for manuel import hører ikke til denne titel.",
  "error.reason.IMPORT_MANUAL_IMPORT_EPISODE_TARGET_UNAVAILABLE":
    "Afsnitsmålet for manuel import er ikke tilgængeligt.",
  "error.reason.IMPORT_MANUAL_IMPORT_FILE_INVALID":
    "Filen til manuel import skal have et filnavn.",
  "error.reason.IMPORT_MANUAL_IMPORT_FILE_OUTSIDE_TRUSTED_SOURCE_ROOT":
    "Filen til manuel import ligger uden for den betroede kilderodmappe.",
  "error.reason.IMPORT_MANUAL_IMPORT_FILE_PATH_OUTSIDE_TRUSTED_SOURCE_ROOT":
    "Filstien til manuel import ligger uden for den betroede kilderodmappe.",
  "error.reason.IMPORT_MANUAL_IMPORT_FILE_UNAVAILABLE":
    "Filen til manuel import er ikke tilgængelig.",
  "error.reason.IMPORT_MANUAL_IMPORT_MAPPING_CANNOT_INCLUDE_BOTH_EPISODE_ID_SERIES_MOVIE_LINK_ID":
    "En tilknytning til manuel import kan pege på et afsnit eller en tilknyttet film, ikke begge.",
  "error.reason.IMPORT_MANUAL_IMPORT_MAPPING_REQUIRES_EPISODE_ID_SERIES_MOVIE_LINK_ID":
    "En tilknytning til manuel import skal pege på et afsnit eller en tilknyttet film.",
  "error.reason.IMPORT_MANUAL_IMPORT_PATH_UNAVAILABLE":
    "Stien til manuel import er ikke tilgængelig.",
  "error.reason.IMPORT_MANUAL_IMPORT_REQUEST_ACTOR_NO_LONGER_EXISTS":
    "Aktøren bag anmodningen om manuel import findes ikke længere.",
  "error.reason.IMPORT_MANUAL_IMPORT_REQUEST_MISSING_ACTOR":
    "Anmodningen om manuel import mangler en aktør.",
  "error.reason.IMPORT_MANUAL_IMPORT_SERIES_MOVIE_TARGET_DOES_NOT_BELONG_TITLE":
    "Et seriefilmmål for manuel import hører ikke til denne titel.",
  "error.reason.IMPORT_MANUAL_IMPORT_SERIES_MOVIE_TARGET_UNAVAILABLE":
    "Seriefilmmålet for manuel import er ikke tilgængeligt.",
  "error.reason.IMPORT_MANUAL_IMPORT_SOURCE_CONFLICTING_CANONICAL_DOWNLOAD_IDENTITY":
    "Kilden til manuel import har en modstridende kanonisk downloadidentitet.",
  "error.reason.IMPORT_MANUAL_IMPORT_SOURCE_NOT_FILE":
    "Kilden til manuel import er ikke en fil.",
  "error.reason.IMPORT_MANUAL_IMPORT_SOURCE_ROOT_NOT_FILE_DIRECTORY":
    "Kilderodmappen til manuel import er ikke en fil eller mappe.",
  "error.reason.IMPORT_MANUAL_IMPORT_SOURCE_ROOT_REQUIRED":
    "Kilderodmappe til manuel import er påkrævet.",
  "error.reason.IMPORT_MANUAL_IMPORT_SOURCE_ROOT_UNAVAILABLE":
    "Kilderodmappen til manuel import er ikke tilgængelig.",
  "error.reason.IMPORT_MANUAL_IMPORT_TITLE_DOES_NOT_MATCH_SCRYER_SUBMISSION_GRABBED_DOWNLOAD":
    "Titlen for manuel import passer ikke til den Scryer-indsendelse, der hentede denne download.",
  "error.reason.IMPORT_MANUAL_TITLE_OUTSIDE_DURABLE_SCRYER_SUBMISSION_TITLE":
    "Den manuelt valgte titel er ikke den titel, denne download blev indsendt for.",
  "error.reason.IMPORT_MAPPED_DISC_EPISODE_NO_LONGER_BELONGS_IMPORT_TITLE":
    "Et tilknyttet diskafsnit hører ikke længere til importens titel.",
  "error.reason.IMPORT_MEDIA_FILE_CHANGED_BEFORE_IMPORT_METADATA_PUBLISHED":
    "Mediefilen blev ændret, før importens metadata blev udgivet.",
  "error.reason.IMPORT_MEDIA_FILE_NOT_FOUND": "Mediefilen blev ikke fundet.",
  "error.reason.IMPORT_MEDIA_ROOT_REQUIRED":
    "Kan ikke opgradere denne fil sikkert, fordi ingen konfigureret medierodmappe kunne afgøres.",
  "error.reason.IMPORT_MULTIPLE_SCENE_SUBTITLES_MAP_SAME_DESTINATION":
    "Flere sceneundertekster peger på samme destination; kilderne er bevaret.",
  "error.reason.IMPORT_NEWER_IMPORT_ATTEMPT_OWNS_DOWNLOAD":
    "Et nyere importforsøg ejer denne download; opdater dens historik.",
  "error.reason.IMPORT_NOT_HOLDING_SOURCES":
    "Denne import holder ikke sine kilder tilbage.",
  "error.reason.IMPORT_NO_COMPLETED_IMPORT_ATTEMPT_UNAVAILABLE":
    "Der er intet færdigt importforsøg at prøve igen; brug manuel import.",
  "error.reason.IMPORT_NZBGET_CLEANUP_IDENTITY_CHANGED":
    "NZBGet-oprydningens identitet er ændret.",
  "error.reason.IMPORT_NZBGET_HISTORY_REMOVAL_WOULD_DELETE_RETAINED_UNVERIFIED_DATA":
    "Fjernelse fra NZBGet-historikken ville slette bevarede eller ikke-verificerede data.",
  "error.reason.IMPORT_NZBGET_NATIVE_DELETION_PARENT_UNAVAILABLE":
    "Den overordnede mappe for NZBGets egen sletning er ikke tilgængelig.",
  "error.reason.IMPORT_NZBGET_NATIVE_DELETION_PATH_UNVERIFIED":
    "Stien for NZBGets egen sletning er ikke verificeret.",
  "error.reason.IMPORT_NZBGET_TERMINAL_CLEANUP_METADATA_NOT_FOUND":
    "NZBGet-oprydningsoplysningerne for denne download er ikke længere tilgængelige.",
  "error.reason.IMPORT_PATH_OUTSIDE_LIBRARY_ROOT":
    "Nægter at opgradere, fordi den gamle fil ligger uden for de nuværende medierodmapper; behold den gamle rodmappe konfigureret, indtil eksisterende filer er flyttet, erstattet eller slettet.",
  "error.reason.IMPORT_PAYLOAD_DIRECTORY_OWNERSHIP_UNVERIFIED":
    "Ejerskabet af indholdsmappen er ikke verificeret; nægter at slette en delt mappe.",
  "error.reason.IMPORT_PAYLOAD_OVERLAPS_RECYCLE_ROOT":
    "Indholdet overlapper en papirkurvsrodmappe.",
  "error.reason.IMPORT_PAYLOAD_PATH_UNSAFE":
    "Stien til downloadklientens indhold må ikke være en filsystemrod eller indeholde mappeskift opad.",
  "error.reason.IMPORT_PERMISSION_DENIED":
    "Filsystemet nægtede importen adgang.",
  "error.reason.IMPORT_PROWLARR_WARMUP_RESULT_NOT_FOUND":
    "Resultaterne af Prowlarrs importkontrol er ikke længere tilgængelige. Start kontrollen igen.",
  "error.reason.IMPORT_RECORD_CONFLICTS_COMPLETED_SOURCE_IDENTITY":
    "Importposten er i modstrid med identiteten på den færdige kilde; brug manuel import.",
  "error.reason.IMPORT_RECYCLE_BIN_CONFIG_REQUIRED":
    "Nægter at opgradere, fordi ingen papirkurvsindstillinger kunne afgøres for den gamle fils rodmappe.",
  "error.reason.IMPORT_REGULAR_FILE_REQUIRED":
    "Nægter at erstatte den gamle fil under opgraderingen, fordi den ikke er en almindelig fil.",
  "error.reason.IMPORT_RELEASING_THESE_SOURCES_ALSO_RELEASES_IMPORT_TITLE_MAY_NOT_RESOLVE_IMPORTS":
    "Frigivelse af disse kilder frigiver også en import for en titel, du ikke må afklare importer for.",
  "error.reason.IMPORT_RESOURCE_NOT_FOUND": "Importen blev ikke fundet.",
  "error.reason.IMPORT_RETRY_ALREADY_RUNNING_AWAITING_RECONCILIATION":
    "Dette nye importforsøg kører allerede eller venter på afstemning.",
  "error.reason.IMPORT_RETRY_IMPORT_RECORD_NOT_FOUND":
    "Importposten til det nye forsøg blev ikke fundet.",
  "error.reason.IMPORT_RETRY_LIMIT_REACHED":
    "Automatiske nye importforsøg er stoppet: gentagne forsøg kom ikke videre. Prøv importen igen, når årsagen er rettet.",
  "error.reason.IMPORT_SAVED_DISC_SELECTION_CHANGED_BEFORE_IMPORT_METADATA_PUBLISHED":
    "Det gemte diskvalg blev ændret, før importens metadata blev udgivet.",
  "error.reason.IMPORT_SCENE_SUBTITLE_AGGREGATE_SIZE_LIMIT_EXCEEDED":
    "Den samlede størrelsesgrænse for sceneundertekster er overskredet; arbejdsområdet er bevaret.",
  "error.reason.IMPORT_SCENE_SUBTITLE_DELIVERY_CONTEXT_UNAVAILABLE":
    "Leveringskonteksten for sceneundertekster er ikke tilgængelig.",
  "error.reason.IMPORT_SCENE_SUBTITLE_DESTINATION_ALREADY_EXISTS_DIFFERENT_CONTENTS":
    "Destinationen for sceneunderteksten findes allerede med andet indhold; kilden er bevaret.",
  "error.reason.IMPORT_SCENE_SUBTITLE_DIRECTORY_ENTRY_LIMIT_EXCEEDED":
    "Grænsen for elementer i mappen med sceneundertekster er overskredet.",
  "error.reason.IMPORT_SCENE_SUBTITLE_DIRECTORY_NESTING_LIMIT_EXCEEDED":
    "Grænsen for mappeniveauer for sceneundertekster er overskredet.",
  "error.reason.IMPORT_SCENE_SUBTITLE_FILE_COUNT_LIMIT_EXCEEDED":
    "Grænsen for antal filer med sceneundertekster er overskredet; arbejdsområdet er bevaret.",
  "error.reason.IMPORT_SCENE_SUBTITLE_HANDLE_LIES_OUTSIDE_OWNED_WORKSPACE_REPARSE_POINT":
    "Sceneundertekstens handle ligger uden for dens eget arbejdsområde eller er et reparsepunkt.",
  "error.reason.IMPORT_SCENE_SUBTITLE_HANDLE_PATH_INVALID_UTF_16":
    "Stien til sceneundertekstens handle er ugyldig UTF-16.",
  "error.reason.IMPORT_SCENE_SUBTITLE_LIES_OUTSIDE_OWNED_WORKSPACE":
    "Sceneunderteksten ligger uden for sit eget arbejdsområde.",
  "error.reason.IMPORT_SCENE_SUBTITLE_NOT_BOUNDED_REGULAR_FILE":
    "Sceneunderteksten er ikke en afgrænset almindelig fil.",
  "error.reason.IMPORT_SCENE_SUBTITLE_NOT_REGULAR_FILE":
    "Sceneunderteksten er ikke en almindelig fil.",
  "error.reason.IMPORT_SCENE_SUBTITLE_PATH_COMPONENT_INVALID":
    "Ugyldig del af stien til sceneunderteksten.",
  "error.reason.IMPORT_SCENE_SUBTITLE_PATH_CONTAINS_SYMLINK":
    "Stien til sceneunderteksten indeholder et symbolsk link.",
  "error.reason.IMPORT_SCENE_SUBTITLE_PATH_INVALID":
    "Ugyldig sti til sceneunderteksten.",
  "error.reason.IMPORT_SCENE_SUBTITLE_PATH_NO_FILENAME":
    "Stien til sceneunderteksten har intet filnavn.",
  "error.reason.IMPORT_SCENE_SUBTITLE_SIZE_LIMIT_EXCEEDED":
    "Størrelsesgrænsen for sceneundertekster er overskredet.",
  "error.reason.IMPORT_SCENE_SUBTITLE_STAGING_REQUIRES_OWNED_ARCHIVE_WORKSPACE":
    "Klargøring af sceneundertekster kræver et eget arkivarbejdsområde.",
  "error.reason.IMPORT_SCENE_SUBTITLE_STAGING_WORKSPACE_UNAVAILABLE":
    "Klargøringsområdet for sceneundertekster er ikke tilgængeligt.",
  "error.reason.IMPORT_SCENE_SUBTITLE_WORKSPACE_IDENTITY_CHANGED":
    "Identiteten på arbejdsområdet for sceneundertekster er ændret.",
  "error.reason.IMPORT_SCHEDULED_SCRIPTS_REQUIRE_SCHEDULE":
    "Planlagte scripts kræver en tidsplan.",
  "error.reason.IMPORT_SCRIPT_NOT_FOUND": "Scriptet blev ikke fundet.",
  "error.reason.IMPORT_SCRIPT_S_TRIGGER_CANNOT_CHANGED_AFTER_CREATED":
    "Et scripts udløser kan ikke ændres, efter det er oprettet.",
  "error.reason.IMPORT_SOURCE_JOB_FAILED": "Kildedownloaden mislykkedes.",
  "error.reason.IMPORT_SOURCE_UNAVAILABLE":
    "Kilden til manuel import er ikke tilgængelig.",
  "error.reason.IMPORT_STATUS_ONLY_FAILED_SKIPPED_IMPORTS_RETRIED":
    "Kun mislykkede eller oversprungne importer kan prøves igen.",
  "error.reason.IMPORT_SYMLINK_REFUSED":
    "Nægter at erstatte den gamle fil under opgraderingen, fordi den er et symbolsk link.",
  "error.reason.IMPORT_UNAVAILABLE": "Importen kan ikke længere annulleres.",
  "error.reason.IMPORT_UNSAFE_ARCHIVE_ENTRY_PATH":
    "Usikker sti til element i arkiv.",
  "error.reason.IMPORT_UPGRADE_PREPARATION_FAILED":
    "Den eksisterende fil blev beholdt, fordi forberedelsen af erstatningen mislykkedes.",
  "error.reason.IMPORT_UPGRADE_RECYCLE_BIN_PATH_UNSAFE":
    "Nægter at opgradere, fordi stien til papirkurven er usikker.",
  "error.reason.INTEGRATION_ACTION_PERMISSION_DENIED":
    "Du har ikke tilladelse til at udføre denne handling.",
  "error.reason.INTEGRATION_API_KEY_APPEARS_MASKED_PLACEHOLDER_ENTER_REAL_KEY":
    "API-nøglen ser ud til at være en maskeret pladsholder – indtast den rigtige nøgle.",
  "error.reason.INTEGRATION_ASSIGN_INDEXER_TEST_HTTP_3_CONNECT_THROUGH_DESTINATION":
    "Tildel en indekser for at teste HTTP/3 CONNECT gennem dens destination.",
  "error.reason.INTEGRATION_BASE_URL_CREDENTIALS_FORBIDDEN":
    "Basis-URL'en må ikke indeholde indlejrede loginoplysninger.",
  "error.reason.INTEGRATION_BASE_URL_HOST_REQUIRED":
    "Basis-URL'en skal indeholde en vært.",
  "error.reason.INTEGRATION_BASE_URL_INVALID":
    "Basis-URL'en skal bruge http eller https.",
  "error.reason.INTEGRATION_CHALLENGE_SOLVER_PROXIES_DO_NOT_ACCEPT_USERNAME_PASSWORD":
    "Proxyer til udfordringsløsning accepterer ikke brugernavn eller adgangskode.",
  "error.reason.INTEGRATION_CLIENT_ID_REQUIRED": "Klient-id er påkrævet.",
  "error.reason.INTEGRATION_CLIENT_NAME_REQUIRED":
    "Klientnavnet må ikke være tomt.",
  "error.reason.INTEGRATION_CLIENT_TYPE_REQUIRED": "Klienttype er påkrævet.",
  "error.reason.INTEGRATION_DOWNLOAD_ALREADY_BEING_PROCESSED":
    "Denne download behandles allerede.",
  "error.reason.INTEGRATION_DOWNLOAD_ALREADY_RESOLVED":
    "Downloaden er allerede afklaret; der er intet at ignorere.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_CONFIG_INVALID":
    "Downloadklientens konfiguration er ugyldig.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_CONFIG_NOT_FOUND":
    "Downloadklientens konfiguration blev ikke fundet.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_DOES_NOT_SUPPORT_ALL_PROTOCOL_FAMILIES_REQUIRED_INDEXER":
    "Downloadklienten understøtter ikke alle de protokolfamilier, indekseren kræver.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_DOES_NOT_SUPPORT_PASSWORD_RETRIES":
    "Denne downloadklient understøtter ikke nye forsøg med adgangskode.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_FIELD_REQUIRED":
    "Mindst ét felt for downloadklienten skal angives.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_ITEM_ID_REQUIRED":
    "Id for elementet i downloadklienten er påkrævet.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_NAME_REQUIRED":
    "Navn på downloadklient er påkrævet.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_TYPE_UNSUPPORTED":
    "Denne type downloadklient understøttes ikke.",
  "error.reason.INTEGRATION_DOWNLOAD_NOT_STATE_IMPORTED_HAND_RIGHT_NOW":
    "Denne download er ikke i en tilstand, hvor den kan importeres manuelt lige nu.",
  "error.reason.INTEGRATION_DOWNLOAD_SUBMISSION_NOT_FOUND":
    "Indsendelsen af downloaden blev ikke fundet.",
  "error.reason.INTEGRATION_DOWNLOAD_UNAVAILABLE":
    "Downloaden er ikke længere tilgængelig for manuel import.",
  "error.reason.INTEGRATION_ENABLE_PROXY_BEFORE_TESTING_OUTBOUND_ROUTE":
    "Aktivér denne proxy, før du tester dens udgående rute.",
  "error.reason.INTEGRATION_FIELD_REQUIRED": "Et påkrævet felt er tomt.",
  "error.reason.INTEGRATION_HELD_SOURCES_COULD_NOT_SETTLED":
    "Tilbageholdte kilder kunne ikke afklares.",
  "error.reason.INTEGRATION_HTTP_3_CONNECT_ENDPOINT_INVALID":
    "HTTP/3 CONNECT-endepunktet skal være https://host[:port] uden sti, forespørgsel eller fragment.",
  "error.reason.INTEGRATION_HTTP_3_CONNECT_REQUIRES_HTTPS_ENDPOINT":
    "HTTP/3 CONNECT kræver et https-endepunkt.",
  "error.reason.INTEGRATION_HTTP_PROXY_BASE_URL_INVALID":
    "HTTP-proxyens basis-URL skal bruge http eller https.",
  "error.reason.INTEGRATION_INDEXER_CONFIG_ID_REQUIRED":
    "Indekserkonfigurationens id er påkrævet.",
  "error.reason.INTEGRATION_INDEXER_CONFIG_INVALID":
    "Indekserens konfiguration er ugyldig.",
  "error.reason.INTEGRATION_INDEXER_CONFIG_JSON_INVALID":
    "Indekserens indstillinger skal være et JSON-objekt.",
  "error.reason.INTEGRATION_INDEXER_CONFIG_NOT_FOUND":
    "Indekserens konfiguration blev ikke fundet.",
  "error.reason.INTEGRATION_INDEXER_CONNECTION_TEST_DID_NOT_RETURN_VALID_NEWZNAB_CAPS_DOCUMENT":
    "Forbindelsestesten af indekseren returnerede ikke et gyldigt Newznab caps-dokument.",
  "error.reason.INTEGRATION_INDEXER_CONNECTION_TEST_FAILED":
    "Forbindelsestesten af indekseren mislykkedes.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_CONNECTION_TEST_FAILED":
    "Forbindelsestesten af downloadklienten mislykkedes.",
  "error.reason.INTEGRATION_INDEXER_CONNECTION_UNREACHABLE":
    "Indekseren kunne ikke nås.",
  "error.reason.INTEGRATION_INDEXER_CONNECTION_URL_REQUIRED":
    "Indekserens forbindelses-URL er påkrævet.",
  "error.reason.INTEGRATION_INDEXER_DOES_NOT_SUPPORT_TORRENTS_SO_SEEDING_PROFILE_CANNOT_ASSIGNED":
    "Denne indekser understøtter ikke torrents, så der kan ikke tildeles den en seedingprofil.",
  "error.reason.INTEGRATION_INDEXER_FIELD_REQUIRED":
    "Mindst ét felt for indekseren skal angives.",
  "error.reason.INTEGRATION_INDEXER_ID_REQUIRED": "Indekser-id er påkrævet.",
  "error.reason.INTEGRATION_INDEXER_NAME_REQUIRED":
    "Indekserens navn må ikke være tomt.",
  "error.reason.INTEGRATION_INDEXER_PROVIDER_DECLARES_MULTIPLE_CONNECTION_URL_CONFIG_FIELDS":
    "Indekserpluginnet angiver mere end ét felt til forbindelses-URL.",
  "error.reason.INTEGRATION_INDEXER_PROVIDER_DOES_NOT_DECLARE_SUPPORTED_PROTOCOL_FAMILY":
    "Indekserudbyderen angiver ingen understøttet protokolfamilie.",
  "error.reason.INTEGRATION_INDEXER_PROVIDER_TYPE_UNSUPPORTED":
    "Denne type indekserudbyder understøttes ikke.",
  "error.reason.INTEGRATION_INDEXER_PROVIDER_UNAVAILABLE":
    "Indekserudbyderen er ikke tilgængelig.",
  "error.reason.INTEGRATION_INDEXER_REQUEST_REJECTED":
    "Indekseren afviste anmodningen.",
  "error.reason.INTEGRATION_INDEXER_SETTINGS_CHANGED_DURING_VALIDATION":
    "Indekserens indstillinger blev ændret under valideringen; genindlæs, og test igen.",
  "error.reason.INTEGRATION_LIBRARY_ACCESS_DENIED":
    "Du har ikke adgang til dette bibliotek.",
  "error.reason.INTEGRATION_MANAGED_CHILD_INDEXERS_CANNOT_SYNCED_DIRECTLY":
    "Administrerede underordnede indeksere kan ikke synkroniseres direkte.",
  "error.reason.INTEGRATION_MANAGED_CHILD_INDEXERS_CONTROLLED_THEIR_PARENT_SYNC":
    "Administrerede underordnede indeksere styres af synkroniseringen fra deres overordnede.",
  "error.reason.INTEGRATION_MANAGED_CHILD_INDEXERS_CONTROLLED_THEIR_PARENT_SYNC_CANNOT_EDITED_DIRECTLY":
    "Administrerede underordnede indeksere styres af synkroniseringen fra deres overordnede og kan ikke redigeres direkte.",
  "error.reason.INTEGRATION_MANAGED_CHILD_INDEXER_REQUIRES_CHILD_KEY":
    "En administreret underordnet indekser kræver en underordnet nøgle.",
  "error.reason.INTEGRATION_MANAGED_CHILD_INDEXER_REQUIRES_PARENT":
    "En administreret underordnet indekser kræver en overordnet.",
  "error.reason.INTEGRATION_MANAGED_CHILD_PLAN_CONTAINS_DUPLICATE_CHILD_KEY":
    "Planen for administrerede underordnede angiver den samme underordnede nøgle mere end én gang.",
  "error.reason.INTEGRATION_MANAGED_CHILD_PLAN_ENTRIES_REQUIRE_CHILD_KEY":
    "Hver post for en administreret underordnet indekser kræver en underordnet nøgle.",
  "error.reason.INTEGRATION_MANAGED_CHILD_REQUIRES_NAME":
    "En administreret underordnet kræver et navn.",
  "error.reason.INTEGRATION_MANAGED_CHILD_REQUIRES_PROVIDER_TYPE":
    "En administreret underordnet kræver en udbydertype.",
  "error.reason.INTEGRATION_MANAGED_CHILD_ROUTING_CONTAINS_DUPLICATE_SCOPE":
    "Routingen for administrerede underordnede angiver det samme omfang mere end én gang.",
  "error.reason.INTEGRATION_MANAGED_CHILD_ROUTING_SCOPE_UNSUPPORTED":
    "Et routingomfang for administrerede underordnede understøttes ikke.",
  "error.reason.INTEGRATION_MANAGED_INDEXERS_CANNOT_USE_PROXY":
    "Administrerede indeksere kan ikke bruge en proxy; den administrerende applikation står for udfordringsløsning.",
  "error.reason.INTEGRATION_MANUAL_IMPORT_CANDIDATE_UNAVAILABLE":
    "Kandidaten til manuel import er ikke tilgængelig.",
  "error.reason.INTEGRATION_MANUAL_IMPORT_FILES_UNAVAILABLE":
    "Filerne til manuel import er ikke længere tilgængelige.",
  "error.reason.INTEGRATION_MANUAL_IMPORT_SELECTION_CHANGED":
    "Valget til manuel import er ændret; åbn importdialogen igen.",
  "error.reason.INTEGRATION_MANUAL_IMPORT_SELECTION_TITLE_UNAVAILABLE":
    "Titlen i valget til manuel import er ikke tilgængelig.",
  "error.reason.INTEGRATION_MANUAL_IMPORT_SELECTION_UNAVAILABLE":
    "Valget til manuel import er ikke tilgængeligt; åbn importdialogen igen.",
  "error.reason.INTEGRATION_MANUAL_IMPORT_TITLE_DOES_NOT_MATCH_SCRYER_SUBMISSION_GRABBED_DOWNLOAD":
    "Titlen for manuel import passer ikke til den Scryer-indsendelse, der hentede denne download.",
  "error.reason.INTEGRATION_MAPPED_DOWNLOAD_CLIENT_NO_LONGER_EXISTS":
    "En tilknyttet downloadklient findes ikke længere.",
  "error.reason.INTEGRATION_MAX_QUERIES_PER_MINUTE_OUT_OF_RANGE":
    "Maks. forespørgsler pr. minut skal være mindst 1 eller tom for intet budget.",
  "error.reason.INTEGRATION_MAX_QUERIES_PER_MINUTE_SET_EACH_MANAGED_INDEXER_NOT_INDEXER_SYNCS_THEM":
    "Maks. forespørgsler pr. minut angives på hver administreret indekser, ikke på den indekser, der synkroniserer dem.",
  "error.reason.INDEXER_MONTHLY_QUOTA_REQUEST_LIMIT_REACHED":
    "Den lokalt konfigurerede månedlige grænse for forespørgsler til denne indekser er nået.",
  "error.reason.INDEXER_MONTHLY_QUOTA_GRAB_LIMIT_REACHED":
    "Den lokalt konfigurerede månedlige grænse for hentninger fra denne indekser er nået.",
  "error.reason.INDEXER_MONTHLY_QUOTA_ACCOUNTING_UNAVAILABLE":
    "Det månedlige forbrug af indekseren kunne ikke kontrolleres pålideligt; forespørgslen blev afvist.",
  "error.reason.INDEXER_MONTHLY_QUOTA_CONFIGURATION_INVALID":
    "Månedlige grænser for forespørgsler og hentninger skal være positive hele tal eller tomme for ingen grænse.",
  "error.reason.INTEGRATION_MINIMUM_SEEDERS_FLOOR_CANNOT_NEGATIVE":
    "Minimumsantallet af seedere kan ikke være negativt.",
  "error.reason.INTEGRATION_NOT_DNS_SERVER_ADDRESS":
    "En DNS-post er ikke en DNS-serveradresse; linjen `DNS` tager IP-adresser.",
  "error.reason.INTEGRATION_NO_INDEXER_MANAGEMENT_CLIENT_AVAILABLE_PROVIDER_TYPE":
    "Der findes ingen klient til indekseradministration for denne udbydertype.",
  "error.reason.INTEGRATION_NO_INDEXER_PROVIDER_AVAILABLE_PROVIDER_TYPE":
    "Der findes ingen indekserudbyder for denne udbydertype.",
  "error.reason.INTEGRATION_ONLY_SSH_TUNNELS_TAKE_PRIVATE_KEY_PASSPHRASE":
    "Kun SSH-tunneler tager en adgangsfrase til den private nøgle.",
  "error.reason.INTEGRATION_ONLY_SSH_TUNNEL_PROXIES_PIN_HOST_KEY":
    "Kun SSH-tunnelproxyer fastlåser en værtsnøgle.",
  "error.reason.INTEGRATION_ONLY_TUNNELS_TAKE_PRIVATE_KEY":
    "Kun tunneler tager en privat nøgle.",
  "error.reason.INTEGRATION_PASSWORD_RETRY_REQUIRES_EXACT_DOWNLOAD_CLIENT":
    "Nyt forsøg med adgangskode kræver en præcis downloadklient.",
  "error.reason.INTEGRATION_PLUGIN_RETURNED_INVALID_CONFIG_FIELDS":
    "Pluginnet returnerede ugyldige konfigurationsfelter.",
  "error.reason.INTEGRATION_PRIVATE_KEY_INVALID":
    "Den private nøgle skal være en PEM-blok, der begynder med -----BEGIN og slutter med -----.",
  "error.reason.INTEGRATION_PROVIDER_TYPE_DOES_NOT_SUPPORT_MANAGED_CHILD_SYNC":
    "Denne udbydertype understøtter ikke synkronisering af administrerede underordnede.",
  "error.reason.INTEGRATION_PROVIDER_TYPE_REQUIRED":
    "Udbydertypen må ikke være tom.",
  "error.reason.INTEGRATION_PROWLARR_INDEXERS_CANNOT_USE_CHALLENGE_SOLVERS":
    "Prowlarr-indeksere kan ikke bruge udfordringsløsere; Prowlarr står for håndtering af udfordringer.",
  "error.reason.INTEGRATION_PROWLARR_MANAGEMENT_PARENTS_CANNOT_ASSIGNED_SEEDING_PROFILE":
    "Overordnede Prowlarr-administrationer kan ikke tildeles en seedingprofil.",
  "error.reason.INTEGRATION_PROWLARR_MANAGEMENT_PARENTS_CANNOT_MAPPED_DOWNLOAD_CLIENT":
    "Overordnede Prowlarr-administrationer kan ikke tilknyttes en downloadklient.",
  "error.reason.INTEGRATION_PROXIES_DO_NOT_USE_CHALLENGE_SOLVER_PROTOCOL":
    "Proxyer af denne type bruger ikke en protokol til udfordringsløsning.",
  "error.reason.INTEGRATION_PROXY_BASE_URL_HOST_REQUIRED":
    "Proxyens basis-URL skal indeholde en vært.",
  "error.reason.INTEGRATION_PROXY_BASE_URL_INVALID":
    "Proxyens basis-URL er ugyldig. Indtast en fuld URL med et understøttet skema, en vært og en port.",
  "error.reason.INTEGRATION_PROXY_BASE_URL_REQUIRED":
    "Proxyens basis-URL er påkrævet.",
  "error.reason.INTEGRATION_PROXY_CONFIGURATION_NOT_FOUND":
    "Proxykonfigurationen blev ikke fundet.",
  "error.reason.INTEGRATION_PROXY_CONFIG_ASSIGNED_ENABLED_DOWNLOAD_CLIENT_S":
    "Proxyen er tildelt aktiverede downloadklienter.",
  "error.reason.INTEGRATION_PROXY_CONFIG_ASSIGNED_ENABLED_INDEXER_S":
    "Proxyen er tildelt aktiverede indeksere.",
  "error.reason.INTEGRATION_PROXY_CONFIG_ASSIGNED_ONE_MORE_DOWNLOAD_CLIENTS":
    "Proxykonfigurationen er tildelt en eller flere downloadklienter.",
  "error.reason.INTEGRATION_PROXY_CONFIG_ASSIGNED_ONE_MORE_INDEXERS":
    "Proxykonfigurationen er tildelt en eller flere indeksere.",
  "error.reason.INTEGRATION_PROXY_CONFIG_ID_REQUIRED":
    "Proxykonfigurationens id er påkrævet.",
  "error.reason.INTEGRATION_PROXY_CONFIG_NOT_FOUND":
    "Proxykonfigurationen blev ikke fundet.",
  "error.reason.INTEGRATION_PROXY_CREDENTIALS_INVALID":
    "Proxyens loginoplysninger er ugyldige.",
  "error.reason.INTEGRATION_PROXY_DISABLED_DOWNLOAD_CLIENT":
    "Proxy er deaktiveret for denne downloadklient.",
  "error.reason.INTEGRATION_PROXY_DISABLED_INDEXER":
    "Proxy er deaktiveret for denne indekser.",
  "error.reason.INTEGRATION_PROXY_FIELD_REQUIRED":
    "Mindst ét felt for proxyen skal angives.",
  "error.reason.INTEGRATION_PROXY_NAME_REQUIRED": "Proxynavn er påkrævet.",
  "error.reason.INTEGRATION_PROXY_PASSWORD_REQUIRES_USERNAME":
    "Proxyadgangskoden kræver et brugernavn.",
  "error.reason.INTEGRATION_PROXY_TIMEOUT_OUT_OF_RANGE":
    "Proxyens timeout skal være mellem 1 og 120 sekunder.",
  "error.reason.INTEGRATION_PROXY_URL_CREDENTIALS_FORBIDDEN":
    "Proxyens basis-URL må ikke indeholde loginoplysninger; brug felterne til brugernavn og adgangskode.",
  "error.reason.INTEGRATION_REMOTE_DNS_APPLIES_ONLY_SOCKS_PROXIES":
    "Fjern-DNS gælder kun for SOCKS-proxyer.",
  "error.reason.INTEGRATION_SEEDING_PROFILE_FIELD_REQUIRED":
    "Mindst ét felt for seedingprofilen skal angives.",
  "error.reason.INTEGRATION_SEEDING_PROFILE_ID_REQUIRED":
    "Seedingprofilens id er påkrævet.",
  "error.reason.INTEGRATION_SEEDING_PROFILE_NOT_FOUND":
    "Seedingprofilen blev ikke fundet.",
  "error.reason.INTEGRATION_SEEDING_PROFILE_STILL_ASSIGNED":
    "Seedingprofilen er stadig tildelt en indekser eller downloadklient.",
  "error.reason.INTEGRATION_SOCKS4_PROXIES_DO_NOT_CARRY_CREDENTIALS":
    "SOCKS4-proxyer bærer ikke loginoplysninger; brug SOCKS5 til en proxy med godkendelse.",
  "error.reason.INTEGRATION_SOCKS4_PROXY_BASE_URL_INVALID":
    "Basis-URL'en for en SOCKS4-proxy skal bruge socks4 eller socks4a.",
  "error.reason.INTEGRATION_SOCKS5H_SOCKS4A_RESOLVE_NAMES_PROXY":
    "Skemaerne socks5h:// og socks4a:// slår navne op hos proxyen. Brug socks5:// eller socks4:// for at slå dem op lokalt.",
  "error.reason.INTEGRATION_SOCKS5_PROXY_BASE_URL_INVALID":
    "Basis-URL'en for en SOCKS5-proxy skal bruge socks5 eller socks5h.",
  "error.reason.INTEGRATION_SSH_PRIVATE_KEY_INVALID":
    "Den private SSH-nøgle kunne ikke læses.",
  "error.reason.INTEGRATION_SSH_TUNNELS_DO_NOT_ACCEPT_PASSWORDS":
    "SSH-tunneler accepterer ikke adgangskoder; brug en privat Ed25519- eller ML-DSA-nøgle.",
  "error.reason.INTEGRATION_SSH_TUNNELS_REQUIRE_ED25519_PRIVATE_KEY":
    "SSH-tunneler kræver en privat Ed25519- eller ML-DSA-nøgle.",
  "error.reason.INTEGRATION_SSH_TUNNELS_REQUIRE_USERNAME":
    "SSH-tunneler kræver et brugernavn.",
  "error.reason.INTEGRATION_SSH_TUNNEL_BASE_URL_INVALID":
    "Basis-URL'en for en SSH-tunnel skal bruge ssh.",
  "error.reason.INTEGRATION_STORED_PROXY_PROTOCOL_DOES_NOT_MATCH_PROVIDER":
    "Den gemte proxyprotokol passer ikke til dens udbyder.",
  "error.reason.INTEGRATION_TEST_URL_INVALID":
    "Test-URL'en skal bruge HTTP eller HTTPS og må ikke indeholde loginoplysninger.",
  "error.reason.INTEGRATION_TRACKED_DOWNLOAD_BUSY_PROCESSING":
    "Denne sporede download er optaget af behandling.",
  "error.reason.INTEGRATION_TRACKED_DOWNLOAD_NOT_FOUND":
    "Den sporede download blev ikke fundet.",
  "error.reason.INTEGRATION_TRACKED_DOWNLOAD_NOT_IGNORABLE":
    "Kun en download, hvis import er blokeret eller mislykket, kan ignoreres.",
  "error.reason.INTEGRATION_TRACKED_DOWNLOAD_NOT_WAITING_FOR_IMPORT_RETRY":
    "Kun en import, der venter på et nyt forsøg, kan prøves igen nu.",
  "error.reason.INTEGRATION_TUNNEL_MTU_OUT_OF_RANGE":
    "Tunnelens MTU er uden for det tilladte interval.",
  "error.reason.INTEGRATION_WIREGUARD_ADDRESS_INVALID":
    "WireGuard-interfacets adresse er ugyldig.",
  "error.reason.INTEGRATION_WIREGUARD_ADDRESS_REQUIRED":
    "WireGuard-tunneler kræver mindst én interfaceadresse; kopiér linjen `Address` fra WireGuard-konfigurationen (for eksempel `10.6.0.2/32`).",
  "error.reason.INTEGRATION_WIREGUARD_BASE_URL_INVALID":
    "Basis-URL'en for WireGuard skal bruge wireguard.",
  "error.reason.INTEGRATION_WIREGUARD_FIELDS_WRONG_TUNNEL_KIND":
    "Kun WireGuard-tunneler tager en offentlig nøgle for peer, delt nøgle, tunneladresser, DNS-servere, MTU eller keepalive.",
  "error.reason.INTEGRATION_WIREGUARD_KEYS_INVALID":
    "WireGuard-nøglerne er ugyldige.",
  "error.reason.INTEGRATION_WIREGUARD_TUNNELS_AUTHENTICATE_KEYS_NOT_USERNAME_PASSWORD":
    "WireGuard-tunneler godkender med nøgler, ikke med brugernavn eller adgangskode.",
  "error.reason.INTEGRATION_WIREGUARD_TUNNELS_NO_HOST_KEY_RESET":
    "WireGuard-tunneler har ingen værtsnøgle at nulstille.",
  "error.reason.INTEGRATION_WIREGUARD_TUNNELS_REQUIRE_PEER_S_PUBLIC_KEY_PEER_SECTION":
    "WireGuard-tunneler kræver peerens offentlige nøgle fra sektionen `[Peer]`.",
  "error.reason.INTEGRATION_WIREGUARD_TUNNELS_REQUIRE_PRIVATE_KEY":
    "WireGuard-tunneler kræver en privat nøgle; WireGuard-nøgler er 32 bytes i base64, præcis som `wg genkey` udskriver dem (44 tegn, der slutter med `=`).",
  "error.reason.JOB_RELEASE_GRAB_JOBS_INVALID":
    "Job til hentning af udgivelser skal startes fra hentningsmutationen.",
  "error.reason.JOB_TASK_FAILED": "Den anmodede baggrundsopgave mislykkedes.",
  "error.reason.JOB_ACQUISITION_SEARCH_JOBS_INVALID":
    "Anskaffelsessøgningsjob skal startes fra mutationen til anskaffelsessøgning.",
  "error.reason.JOB_ACTION_PERMISSION_DENIED":
    "Du har ikke tilladelse til at udføre denne handling.",
  "error.reason.JOB_ALREADY_RUNNING": "Dette job kører allerede.",
  "error.reason.JOB_APPLICATION_UPGRADE_JOBS_INVALID":
    "Opgraderingsjob for applikationen skal startes fra mutationen til applikationsopgradering.",
  "error.reason.JOB_ARTWORK_ENCODING_SHUTTING_DOWN":
    "Kodning af billedmateriale lukker ned.",
  "error.reason.JOB_BACKGROUND_LIBRARY_REFRESH_TEMPORARILY_DISABLED":
    "Opdatering af biblioteket i baggrunden er midlertidigt deaktiveret.",
  "error.reason.JOB_CUSTOM_JOB_RUN_DOES_NOT_NAME_SCRIPT":
    "Kørslen af det brugerdefinerede job angiver intet script.",
  "error.reason.JOB_CUSTOM_JOB_RUN_NEEDS_ID_SCHEDULED_SCRIPT_RUN":
    "En kørsel af et brugerdefineret job kræver id'et på det planlagte script, der skal køres.",
  "error.reason.JOB_DISCOVERY_INCREMENTAL_REQUIRES_ACTIVE_GENERATION":
    "Trinvis opdagelse kræver en aktiv generation.",
  "error.reason.JOB_DISCOVERY_INCREMENTAL_REQUIRES_PREVIOUS_FINGERPRINT":
    "Trinvis opdagelse kræver et tidligere fingeraftryk.",
  "error.reason.JOB_EMPTYING_RECYCLE_BIN_ALREADY_RUNNING":
    "Tømning af papirkurven kører allerede.",
  "error.reason.JOB_FULL_HASH_BACKFILL_SHUTTING_DOWN":
    "Udfyldning af fulde hashes lukker ned.",
  "error.reason.JOB_LIBRARY_ACCESS_DENIED":
    "Du har ikke adgang til dette bibliotek.",
  "error.reason.JOB_LIBRARY_DELETION_JOBS_INVALID":
    "Job til sletning af biblioteker skal startes ved at slette biblioteket.",
  "error.reason.JOB_LOCATION_OPERATIONS_INVALID":
    "Placeringshandlinger skal startes fra mutationen til placeringshandlinger.",
  "error.reason.JOB_IMPORT_JOBS_INVALID":
    "Importer starter, når en download bliver færdig, eller en manuel import sættes i kø.",
  "error.reason.JOB_SERVICE_PASS_JOBS_INVALID":
    "Denne gennemgang starter, når dens baggrundstjeneste kører den.",
  "error.reason.JOB_OWN_FLOW_JOBS_INVALID":
    "Dette job starter fra sin egen skærm, ikke fra joblisten.",
  "error.reason.JOB_MEDIA_FILE_DELETION_JOBS_INVALID":
    "Job til sletning af mediefiler skal startes fra mutationen til sletning af mediefiler.",
  "error.reason.JOB_NO_LIBRARIES":
    "Dette job har ingen biblioteker at køre på.",
  "error.reason.JOB_ONLY_RUN_CONFIGURED_SCHEDULE":
    "Dette job kan kun køre efter sin konfigurerede tidsplan.",
  "error.reason.JOB_PATH_OUTSIDE_LIBRARY_ROOT":
    "Nægter at gendanne denne post fra papirkurven, fordi dens oprindelige sti ligger uden for bibliotekets rodmapper.",
  "error.reason.JOB_RECYCLE_BIN_BATCHES_CANNOT_INCLUDE_SAME_ITEM_MORE_ONCE":
    "Batches fra papirkurven kan ikke indeholde det samme element mere end én gang.",
  "error.reason.JOB_RECYCLE_BIN_BATCHES_LIMITED_ITEMS":
    "Batches fra papirkurven er begrænset til 250 elementer.",
  "error.reason.JOB_RECYCLE_BIN_ITEM_REQUIRED":
    "Vælg mindst ét element i papirkurven.",
  "error.reason.JOB_RECYCLE_ENTRY_NOT_FOUND":
    "Posten i papirkurven blev ikke fundet.",
  "error.reason.JOB_RECYCLE_OPERATION_ALREADY_RUNNING":
    "Der kører allerede en handling for denne post i papirkurven.",
  "error.reason.JOB_RECYCLE_PURGE_JOBS_INVALID":
    "Job til tømning af papirkurven skal startes fra papirkurvsmutationen.",
  "error.reason.JOB_RECYCLE_RESTORE_ALREADY_RUNNING":
    "Der kører allerede en gendannelse for denne post i papirkurven.",
  "error.reason.JOB_RECYCLE_RESTORE_ALREADY_RUNNING_ONE_SELECTED_DESTINATIONS":
    "Der kører allerede en gendannelse fra papirkurven for en af de valgte destinationer.",
  "error.reason.JOB_RECYCLE_RESTORE_JOBS_INVALID":
    "Job til gendannelse fra papirkurven skal startes fra gendannelsesmutationen.",
  "error.reason.JOB_RECYCLE_RESTORE_PREVIEW_STALE":
    "Forhåndsvisningen af gendannelsen fra papirkurven er forældet; gennemgå valget for konflikten igen.",
  "error.reason.JOB_REGULAR_FILE_REQUIRED":
    "Nægter at erstatte gendannelsesdestinationen, fordi den ikke er en almindelig fil.",
  "error.reason.JOB_REPLACE_RECYCLE_BIN_UNAVAILABLE":
    "Nægter at erstatte filen, fordi papirkurven ikke er tilgængelig.",
  "error.reason.JOB_RESTORE_DESTINATION_CHANGED_AFTER_CONFIRMATION":
    "Gendannelsesdestinationen blev ændret efter bekræftelsen; forhåndsvis, og prøv dette element igen.",
  "error.reason.JOB_SCHEDULED_SCRIPT_ALREADY_RUNNING":
    "Dette planlagte script kører allerede.",
  "error.reason.JOB_SCHEDULED_SCRIPT_DISABLED":
    "Dette planlagte script er deaktiveret.",
  "error.reason.JOB_SCHEDULED_SCRIPT_NO_LONGER_EXISTS":
    "Dette planlagte script findes ikke længere.",
  "error.reason.JOB_SCRIPT_NOT_FOUND": "Scriptet blev ikke fundet.",
  "error.reason.JOB_SCRIPT_NOT_SCHEDULED_SCRIPT":
    "Dette script er ikke et planlagt script.",
  "error.reason.JOB_SELECTED_RECYCLE_ENTRIES_CANNOT_SHARE_SAME_RESTORE_DESTINATION":
    "Valgte poster i papirkurven kan ikke have samme gendannelsesdestination.",
  "error.reason.JOB_SELECT_FILES_SEASONS_TITLES_REFRESH_SCORES":
    "Vælg filer, sæsoner eller titler for at opdatere point.",
  "error.reason.JOB_SYMLINK_REFUSED":
    "Nægter at erstatte gendannelsesdestinationen, fordi den er et symbolsk link.",
  "error.reason.JOB_TITLE_DELETION_JOBS_INVALID":
    "Job til sletning af titler skal startes fra mutationen til titelsletning.",
  "error.reason.JOB_TITLE_RENAME_JOBS_INVALID":
    "Job til omdøbning af titler skal startes fra omdøbningsmutationen.",
  "error.reason.JOB_VIEW_RECYCLE_BIN_PERMISSION_DENIED":
    "Du har ikke tilladelse til at se papirkurven.",
  "error.reason.LIBRARY_AUTOMATIC_TITLE_DISCOVERY_DEPTH_LIMIT_REACHED":
    "Dybdegrænsen for automatisk titelopdagelse er nået.",
  "error.reason.LIBRARY_BATCH_SIZE_OUT_OF_RANGE":
    "Batchstørrelsen skal være positiv.",
  "error.reason.LIBRARY_COLLECTION_DOES_NOT_BELONG_TITLE":
    "Samlingen hører ikke til denne titel.",
  "error.reason.LIBRARY_CONFIGURED_ROOT_FOLDER_INVALID":
    "En konfigureret rodmappe er ugyldig.",
  "error.reason.LIBRARY_DEFAULT_LIBRARIES_CANNOT_DELETED":
    "Standardbiblioteker kan ikke slettes.",
  "error.reason.LIBRARY_DEFAULT_LIBRARY_NOT_FOUND":
    "Denne medietype har intet standardbibliotek.",
  "error.reason.LIBRARY_DEFAULT_MONITOR_TYPE_INVALID":
    "Vælg en standard for overvågning, som dette bibliotek understøtter.",
  "error.reason.LIBRARY_DELETE_TARGET_NOT_FILE":
    "Nægter at slette en mappe ved sletning af en enkelt fil.",
  "error.reason.LIBRARY_DELETE_TARGET_OUTSIDE_ROOTS":
    "Nægter at slette denne sti, fordi den ligger uden for de konfigurerede rodmapper.",
  "error.reason.LIBRARY_DELETE_TARGET_PARENT_REQUIRED":
    "Nægter at slette denne sti, fordi den ikke har nogen overordnet mappe.",
  "error.reason.LIBRARY_DELETION_ALREADY_RUNNING":
    "Dette bibliotek er allerede ved at blive slettet.",
  "error.reason.LIBRARY_DESTINATION_FOLDER_CONTAINS_INDEPENDENT_UNRESOLVED_TITLE_BOUNDARY":
    "Destinationsmappen indeholder en uafhængig eller uafklaret titelgrænse.",
  "error.reason.LIBRARY_DESTINATION_OCCUPIED":
    "Nægter at gendanne denne fil fra papirkurven, fordi destinationen er optaget.",
  "error.reason.LIBRARY_EPISODE_FOLDER_OPTIONAL_GROUP_INVALID":
    "Ugyldig valgfri gruppe i afsnitsmappen.",
  "error.reason.LIBRARY_EPISODE_FOLDER_PATTERN_INVALID":
    "Ugyldigt mønster for afsnitsmappe.",
  "error.reason.LIBRARY_EPISODE_ID_REQUIRED":
    "Mindst ét afsnits-id er påkrævet.",
  "error.reason.LIBRARY_EPISODE_SELECTION_REQUIRED":
    "Mindst ét afsnit skal vælges.",
  "error.reason.LIBRARY_EXTERNAL_SUBTITLE_NOT_FOUND":
    "Den eksterne undertekst blev ikke fundet.",
  "error.reason.LIBRARY_FAILED_ATTACH_PENDING_IMPORT_FILE_SELECTED_MOVIE":
    "Kunne ikke knytte den ventende importfil til den valgte film.",
  "error.reason.LIBRARY_FAILED_BIND_PENDING_IMPORT_FILE_SELECTED_EPISODES":
    "Kunne ikke binde den ventende importfil til de valgte afsnit.",
  "error.reason.LIBRARY_FOLDER_NOT_TITLE_BOUNDARY":
    "Destinationsmappen indeholder allerede andre titelmapper; den er en ordningsmappe, ikke en titelmappe.",
  "error.reason.LIBRARY_FOLDER_OWNERSHIP_CONFLICT":
    "Konflikter om ejerskab af mapper kan ikke bindes eller overtages.",
  "error.reason.LIBRARY_LINKED_FOLDER_REQUIRES_EXPLICIT_OWNERSHIP_RESOLUTION_BEFORE_SCANNING":
    "Den tilknyttede mappe kræver en eksplicit afklaring af ejerskab før scanning.",
  "error.reason.LIBRARY_LIFECYCLE_DELETION_FILE_CHANGED":
    "Filen til livscyklussletning er ændret; ny evaluering er påkrævet.",
  "error.reason.LIBRARY_LIFECYCLE_DELETION_FINGERPRINT_CHANGED":
    "Fingeraftrykket for livscyklussletning er ændret.",
  "error.reason.LIBRARY_LIFECYCLE_DELETION_TARGETS_CHANGED":
    "Målene for livscyklussletning er ændret; ny evaluering er påkrævet.",
  "error.reason.LIBRARY_MEDIA_FILE_NOT_FOUND": "Mediefilen blev ikke fundet.",
  "error.reason.LIBRARY_MEDIA_IDENTITY_CONFLICTS_PROPOSED_TITLE_FOLDER":
    "Medieidentiteten er i konflikt med den foreslåede titelmappe.",
  "error.reason.LIBRARY_MEDIA_ROOT_REQUIRED":
    "Nægter at slette eller gendanne denne fil, fordi der ikke er nogen konfigurerede medierodmapper tilgængelige.",
  "error.reason.LIBRARY_NAME_REQUIRED": "Biblioteksnavn er påkrævet.",
  "error.reason.LIBRARY_NO_ROOT_FOLDERS_UNAVAILABLE":
    "Der er ingen konfigurerede rodmapper tilgængelige til sikker sletning.",
  "error.reason.LIBRARY_NUMBERING_CHANGE_REQUIRES_RENAME":
    "Denne titel har filer, så dens biblioteksnummerering ændres kun sammen med den omdøbning, der flytter dem.",
  "error.reason.LIBRARY_NUMBERING_CHOICE_NOT_PENDING":
    "Denne ventende import venter ikke på et valg af biblioteksnummerering.",
  "error.reason.LIBRARY_NUMBERING_SWITCH_PLAN_BLOCKED":
    "Nogle filer kan ikke flyttes til den nye nummerering, så den blev ikke ændret.",
  "error.reason.LIBRARY_LAYOUT_NOT_WRITTEN":
    "Afsnitslayoutet for denne nummerering kunne ikke gemmes, så nummereringen og filerne blev efterladt, som de var.",
  "error.reason.LIBRARY_NUMBERING_RESTORE_FAILED":
    "Nummereringen blev ændret, men dens afsnitslayout kunne ikke gemmes, og den tidligere nummerering kunne ikke genindsættes. Ingen filer blev flyttet.",
  "error.reason.LIBRARY_ONE_MORE_SELECTED_EPISODES_DO_NOT_BELONG_TARGET_TITLE":
    "Et eller flere valgte afsnit hører ikke til måltitlen.",
  "error.reason.LIBRARY_ONLY_PROVIDER_BACKED_DOWNLOADED_SUBTITLES_BLOCKLISTED":
    "Kun downloadede undertekster fra en udbyder kan sættes på blokeringslisten.",
  "error.reason.LIBRARY_OWNED_FOLDER_UNAVAILABLE":
    "Den ejede mappe er ikke tilgængelig.",
  "error.reason.LIBRARY_PATH_CANNOT_ESCAPE_ROOT":
    "Stien kan ikke gå uden for sin rodmappe.",
  "error.reason.LIBRARY_PATH_COMPONENT_INVALID":
    "Stien eller navngivningsskabelonen indeholder en ugyldig stidel; brug kun relative, ikke-tomme dele bortset fra . og ..",
  "error.reason.LIBRARY_PATH_INVALID": "Stien skal være absolut.",
  "error.reason.LIBRARY_PATH_NOT_DIRECTORY":
    "Bibliotekets sti er ikke en mappe.",
  "error.reason.LIBRARY_PATH_OUTSIDE_LIBRARY_ROOT":
    "Nægter at slette eller gendanne denne sti, fordi den ligger uden for de konfigurerede medierodmapper.",
  "error.reason.LIBRARY_PENDING_IMPORT_ALREADY_BEING_RESOLVED":
    "Denne ventende import er allerede ved at blive afklaret.",
  "error.reason.LIBRARY_PENDING_IMPORT_DIRECTORY_CONTAINS_NO_FILES_ATTACH":
    "Mappen for den ventende import indeholder ingen filer at tilknytte.",
  "error.reason.LIBRARY_PENDING_IMPORT_DOES_NOT_KNOWN_TITLE":
    "Den ventende import har ingen kendt titel.",
  "error.reason.LIBRARY_PENDING_IMPORT_FILE_UNAVAILABLE":
    "Filen til den ventende import er ikke tilgængelig.",
  "error.reason.LIBRARY_PENDING_IMPORT_ID_REQUIRED":
    "Id for ventende import er påkrævet.",
  "error.reason.LIBRARY_PENDING_IMPORT_IGNORE_BATCH_TOO_LARGE":
    "For mange ventende importer at ignorere på én gang.",
  "error.reason.LIBRARY_PENDING_IMPORT_NOT_FOUND":
    "Den ventende import blev ikke fundet.",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_FOLDER_NOT_FILE_SO_CANNOT_BOUND_EPISODES":
    "Stien til den ventende import er en mappe, ikke en fil, så den kan ikke bindes til afsnit; dens forældede titellink blev ryddet, så genindlæs ventende importer, og knyt mappen til en titel igen.",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_INVALID":
    "Stien til den ventende import mangler eller er ugyldig.",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_NOT_FILE":
    "Stien til den ventende import er ikke en fil.",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_NOT_FILE_DIRECTORY":
    "Stien til den ventende import er ikke en fil eller mappe.",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_NO_PARENT_FOLDER":
    "Stien til den ventende import har ingen overordnet mappe.",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_UNAVAILABLE":
    "Stien til den ventende import er ikke tilgængelig.",
  "error.reason.LIBRARY_PENDING_IMPORT_REQUIRES_EXPLICIT_EPISODE_BINDING":
    "Den ventende import kræver en eksplicit binding til afsnit.",
  "error.reason.LIBRARY_RECORDED_MEDIA_PATH_NO_FOLDER":
    "Den registrerede mediesti har ingen mappe.",
  "error.reason.LIBRARY_RECORDED_MEDIA_PATH_OUTSIDE_TITLE_S_OWNED_FOLDER":
    "Den registrerede mediesti ligger uden for titlens egen mappe.",
  "error.reason.LIBRARY_RECORDED_SUBTITLE_PATH_OUTSIDE_TITLE_S_OWNED_FOLDER":
    "Den registrerede undertekststi ligger uden for titlens egen mappe.",
  "error.reason.LIBRARY_RECYCLE_BIN_PATH_UNSAFE":
    "Nægter at flytte denne fil til papirkurven, fordi stien til papirkurven er usikker.",
  "error.reason.LIBRARY_RECYCLE_ENTRY_ID_NOT_VALID_OPAQUE_ID":
    "Id'et for posten i papirkurven er ikke et gyldigt uigennemsigtigt id.",
  "error.reason.LIBRARY_REGULAR_FILE_REQUIRED":
    "Nægter at slette eller gendanne denne fil, fordi den ikke er en almindelig fil.",
  "error.reason.LIBRARY_RENAMER_DISABLED":
    "Omdøbning er slået fra for denne medietype.",
  "error.reason.LIBRARY_RENAME_ALREADY_RUNNING":
    "Der kører allerede en omdøbning for denne titel.",
  "error.reason.LIBRARY_RENAME_FOLDERS_OVERLAP":
    "De valgte titelmapper overlapper hinanden.",
  "error.reason.LIBRARY_RENAME_PATH_OUTSIDE_ROOT":
    "Den foreslåede omdøbningssti ligger uden for bibliotekets rodmappe.",
  "error.reason.LIBRARY_RENAME_STALE_PLAN":
    "Filerne er ændret, efter at denne omdøbning blev forhåndsvist. Forhåndsvis omdøbningen igen.",
  "error.reason.LIBRARY_REQUESTED_FACET_DOES_NOT_MATCH_TITLE_FACET":
    "Den anmodede facet passer ikke til titlens facet.",
  "error.reason.LIBRARY_RESOURCE_NOT_FOUND": "Biblioteket blev ikke fundet.",
  "error.reason.LIBRARY_ROOTS_NOT_CONFIGURED":
    "Der er ikke konfigureret nogen biblioteksrodmapper for denne medietype.",
  "error.reason.LIBRARY_ROOT_ALREADY_ASSIGNED":
    "Denne biblioteksrodmappe bruges allerede af et andet bibliotek.",
  "error.reason.LIBRARY_ROOT_CANNOT_USED":
    "Denne biblioteksrodmappe kan ikke bruges.",
  "error.reason.LIBRARY_ROOT_DUPLICATED":
    "Biblioteksrodmapper skal være unikke inden for et bibliotek.",
  "error.reason.LIBRARY_ROOT_ID_DUPLICATED":
    "Den samme rodmappe står to gange. Behold én post for hver rodmappe.",
  "error.reason.LIBRARY_ROOT_REMOVAL_MISMATCH":
    "De rodmapper, der er bekræftet til fjernelse, passer ikke længere til det, der gemmes. Genindlæs biblioteket, og prøv igen.",
  "error.reason.LIBRARY_ROOT_REMOVAL_NOT_ACKNOWLEDGED":
    "Dette ville fjerne rodmapper, der ikke er bekræftet. Genindlæs biblioteket, og gennemgå rodmapperne, før du gemmer.",
  "error.reason.LIBRARY_ROOT_ID_REQUIRED":
    "Den mappe er allerede en rodmappe i dette bibliotek. Behold den eksisterende rodmappe i stedet for at tilføje den igen.",
  "error.reason.LIBRARY_ROOT_REQUIRED":
    "Biblioteker kræver mindst én rodmappe.",
  "error.reason.LIBRARY_ROOT_TITLES_BUSY":
    "En titel under en rodmappe, der fjernes, er optaget af en flytning eller sletning. Prøv igen, når den er færdig.",
  "error.reason.LIBRARY_SCAN_ALREADY_RUNNING":
    "Der kører allerede en biblioteksscanning.",
  "error.reason.LIBRARY_SCAN_CANCEL_UNAVAILABLE":
    "Biblioteksscanningen kan ikke annulleres.",
  "error.reason.LIBRARY_SCAN_FOLDER_BOUNDARY_INVALID":
    "Mappen er ikke en gyldig titelgrænse for scanning.",
  "error.reason.LIBRARY_SCAN_SESSION_NOT_FOUND":
    "Biblioteksscanningen blev ikke fundet.",
  "error.reason.LIBRARY_SCAN_UNSUPPORTED":
    "Biblioteksscanning understøttes ikke for denne facet.",
  "error.reason.LIBRARY_SCOPED_POLICY_DELETION_CANNOT_REMOVE_DIRECTORIES":
    "Afgrænset regelsletning kan ikke fjerne mapper.",
  "error.reason.LIBRARY_SELECTED_FOLDER_ORGANIZING_FOLDER_MIXED_TITLE_LAYOUT":
    "Den valgte mappe er en ordningsmappe eller har et blandet titellayout; vælg den titelmappe, der indeholder medierne.",
  "error.reason.LIBRARY_SYMLINK_REFUSED":
    "Nægter at slette eller gendanne denne fil, fordi den er et symbolsk link.",
  "error.reason.LIBRARY_TEMPLATE_BRACES_UNBALANCED":
    "Navngivningsskabelonen indeholder en tuborgklamme uden modstykke.",
  "error.reason.LIBRARY_TEMPLATE_IDENTITY_TOKEN_REQUIRED":
    "Navngivningsskabelonen skal indeholde et identitetstoken.",
  "error.reason.LIBRARY_TEMPLATE_OPTIONAL_GROUP_INVALID":
    "Skabelonens valgfri gruppe er ugyldig.",
  "error.reason.LIBRARY_TEMPLATE_REQUIRED": "Omdøbningsskabelon er påkrævet.",
  "error.reason.LIBRARY_TEMPLATE_TOKEN_UNSUPPORTED":
    "Navngivningsskabelonen bruger et token, der ikke understøttes.",
  "error.reason.LIBRARY_TITLE_ALREADY_EXISTS_LIBRARY":
    "Titlen findes allerede i dette bibliotek.",
  "error.reason.LIBRARY_TITLE_DIRECTORY_NOT_DIRECTORY":
    "Titelmappen er ikke en mappe.",
  "error.reason.LIBRARY_TITLE_FOLDER_OVERLAPS_ANOTHER_TITLE":
    "Titelmappen overlapper en anden titel; nægter at slette medier.",
  "error.reason.LIBRARY_TITLE_IDENTITY_REQUIRED":
    "En titelidentitet er påkrævet.",
  "error.reason.LIBRARY_TITLE_ID_RENAME_REQUEST_DUPLICATED":
    "Dublet af titel-id i anmodningen om omdøbning.",
  "error.reason.LIBRARY_TITLE_LIBRARY_SCAN_ONLY_SUPPORTED_EPISODIC_TITLES":
    "Biblioteksscanning af titler understøttes kun for titler med afsnit.",
  "error.reason.LIBRARY_TITLE_NO_OWNED_FOLDER": "Titlen har ingen egen mappe.",
  "error.reason.LIBRARY_TITLE_NO_RECORDED_MEDIA":
    "Titlen har ingen registrerede medier.",
  "error.reason.LIBRARY_TITLE_REQUIRED":
    "Mindst én titel er påkrævet til omdøbning.",
  "error.reason.LIBRARY_UNCLOSED_EPISODE_FOLDER_TOKEN":
    "Afsnitsmappetoken er ikke lukket.",
  "error.reason.LIST_ACCOUNT_DISABLED": "Kontoen er deaktiveret.",
  "error.reason.LIST_ACCOUNT_LINK_NOT_FOUND":
    "Listekontoens tilknytning blev ikke fundet.",
  "error.reason.LIST_ACCOUNT_NOT_FOUND": "Listekontoen blev ikke fundet.",
  "error.reason.LIST_ADD_SEARCH_NEED_TITLE_MANAGEMENT_PERMISSION":
    "Tilføjelse og søgning kræver tilladelse til at administrere titler.",
  "error.reason.LIST_COULD_NOT_START_ACCOUNT_LINK":
    "Kunne ikke starte tilknytning af konto.",
  "error.reason.LIST_DEPARTURE_CHANGES_NEED_TITLE_MANAGEMENT_PERMISSION":
    "Ændringer ved udgang fra listen kræver tilladelse til at administrere titler.",
  "error.reason.LIST_EXCLUSION_NOT_FOUND": "Listeundtagelsen blev ikke fundet.",
  "error.reason.LIST_OWNER_DISABLED": "Listens ejer er deaktiveret.",
  "error.reason.LIST_OWNER_NOT_FOUND": "Listens ejer blev ikke fundet.",
  "error.reason.LIST_PERSONAL_LISTS_NOT_ALLOWED_MEMBER":
    "Personlige lister er ikke tilladt for dette medlem.",
  "error.reason.LIST_PROVIDER_NOT_FOUND": "Listeudbyderen blev ikke fundet.",
  "error.reason.LIST_SUBSCRIPTION_CHANGED_NOT_FOUND":
    "Listens konto blev ændret, mens anmodningen kørte. Opdater siden, og prøv igen.",
  "error.reason.LIST_SUBSCRIPTION_NOT_FOUND":
    "Listeabonnementet blev ikke fundet.",
  "error.reason.LIST_TITLE_NOT_FOUND": "Titlen blev ikke fundet.",
  "error.reason.LIST_USER_NOT_FOUND": "Brugeren blev ikke fundet.",
  "error.reason.LOCATION_CATALOG_CANNOT_MAP_FILE_OUTSIDE_RECORDED_FOLDER":
    "Kataloget kan ikke tilknytte en fil uden for titlens registrerede mappe. Ret dens mappetilknytning først.",
  "error.reason.LOCATION_CATALOG_PATH_AMBIGUOUS":
    "Katalogstien for denne titel er tvetydig. Ret dens mappetilknytning, før den flyttes.",
  "error.reason.LOCATION_CONFIRMED_PLAN_NO_INSTRUCTIONS_TITLE":
    "Den bekræftede plan har ingen instruktioner for denne titel.",
  "error.reason.LOCATION_COULD_NOT_COMPARE":
    "Kunne ikke sammenligne filerne. Kontrollér, at de kan læses, og prøv igen; kilden blev bevaret.",
  "error.reason.LOCATION_DESTINATION_CHANGED_DURING_COMPARISON":
    "Destinationen blev ændret under sammenligningen. Kilden blev bevaret; prøv igen, når filerne ikke længere ændres.",
  "error.reason.LOCATION_DESTINATION_COPY_NO_LONGER_HOLDS_CONTENT_MOVE_PROVED_IDENTICAL_SOURCE":
    "Kopien på destinationen har ikke længere det indhold, som denne flytning beviste var identisk med kilden. Kilden blev bevaret; prøv igen for at sammenligne filerne på ny.",
  "error.reason.LOCATION_DESTINATION_NO_SPACE":
    "Destinationen har ikke nok ledig plads til denne fil. Kilden blev bevaret; frigør plads der, og prøv igen.",
  "error.reason.LOCATION_DESTINATION_OCCUPIED":
    "Klargøringsstien på destinationen er optaget af en fil, som denne flytning ikke har skrevet. Begge filer blev bevaret; flyt eller fjern den fil, og prøv igen.",
  "error.reason.LOCATION_DESTINATION_PERMISSION_DENIED":
    "Scryer må ikke skrive denne fil på destinationen. Kilden blev bevaret; kontrollér mappens tilladelser, og prøv igen.",
  "error.reason.LOCATION_DESTINATION_REQUIRED":
    "Vælg et destinationsbibliotek eller en rodmappe.",
  "error.reason.LOCATION_DESTINATION_TITLE_NOT_FOUND":
    "Destinationstitlen blev ikke fundet.",
  "error.reason.LOCATION_EXISTING_PATH_NOT_REGULAR_FILE":
    "En eksisterende sti er ikke en almindelig fil. Afklar den modstridende sti, og prøv igen; kilden blev bevaret.",
  "error.reason.LOCATION_FILE_CHANGED_BEFORE_SOURCE_CLEANUP":
    "En fil blev ændret før oprydning af kilden. Kilden blev bevaret; prøv igen for at sammenligne den på ny.",
  "error.reason.LOCATION_FILE_CHANGED_WHILE_BEING_COMPARED":
    "En fil blev ændret, mens den blev sammenlignet. Kilden blev bevaret; prøv igen, når filerne ikke længere ændres.",
  "error.reason.LOCATION_FILE_CHANGED_WHILE_HASHING":
    "Filen blev ændret under hashberegningen.",
  "error.reason.LOCATION_FOLDER_ALREADY_OWNED_TITLE":
    "Mappen ejes allerede af en anden titel; vælg ombytning eller overtagelse.",
  "error.reason.LOCATION_FOLDER_NOT_INSIDE_ROOT_LIBRARY":
    "Mappen ligger ikke i en rodmappe i dette bibliotek.",
  "error.reason.LOCATION_FOLDER_NOT_OWNED_ANOTHER_TITLE":
    "Mappen ejes ikke af en anden titel, så denne løsning gælder ikke.",
  "error.reason.LOCATION_FOLDER_NOT_TITLE_BOUNDARY":
    "Mappen er en rodmappe i biblioteket, ikke en titelmappe.",
  "error.reason.LOCATION_FOLDER_PATH_REQUIRED": "Mappesti er påkrævet.",
  "error.reason.LOCATION_FULL_HASH_BACKFILL_ALREADY_RUNNING":
    "Udfyldning af fulde hashes kører allerede.",
  "error.reason.LOCATION_FULL_HASH_BACKFILL_CANCELLED":
    "Udfyldning af fulde hashes blev annulleret.",
  "error.reason.LOCATION_LIBRARY_NOT_FOUND": "Biblioteket blev ikke fundet.",
  "error.reason.LOCATION_LIBRARY_ROOT_NOT_FOUND":
    "Bibliotekets rodmappe blev ikke fundet.",
  "error.reason.LOCATION_MERGE_TITLE_INTO_BLOCKED":
    "Sammenlægning af disse titler er blokeret.",
  "error.reason.LOCATION_MERGE_UNAVAILABLE":
    "Sammenlægningen har ingen gyldig identitetstilknytning.",
  "error.reason.LOCATION_MORE_ONE_CATALOG_RECORD_WOULD_POINT":
    "Mere end én katalogpost ville pege på den samme sti. Afklar den katalogkonflikt, før du bekræfter den manuelle flytning.",
  "error.reason.LOCATION_OPERATION_NOT_FOUND":
    "Placeringshandlingen blev ikke fundet.",
  "error.reason.LOCATION_OPERATION_SOURCE_LIBRARIES_UNAVAILABLE":
    "Kildebibliotekerne for placeringshandlingen er ikke tilgængelige.",
  "error.reason.LOCATION_OPERATION_STILL_RUNNING":
    "Denne placeringshandling kører stadig; annuller den, eller vent på, at den stopper først.",
  "error.reason.LOCATION_OWNERSHIP_BUSY":
    "En placeringshandling ejer i øjeblikket disse elementer.",
  "error.reason.LOCATION_PATH_COMPONENT_INVALID":
    "Mappen må ikke indeholde delene . eller ..",
  "error.reason.LOCATION_PATH_NOT_FOUND": "Stien blev ikke fundet.",
  "error.reason.LOCATION_PATH_OUTSIDE_LIBRARY_ROOT":
    "Den valgte mappe peger uden for bibliotekets rodmappe.",
  "error.reason.LOCATION_RECORDED_FOLDER_LIBRARY_ROOT_NOT_FOLDER_SWAP":
    "Titlens registrerede mappe er en rodmappe i biblioteket, ikke en mappe, der kan byttes; overtag mappen i stedet.",
  "error.reason.LOCATION_RECOVERY_ALREADY_RUNNING":
    "Genopretningen kører allerede.",
  "error.reason.LOCATION_RECOVERY_COMMIT_RECEIPT_REQUIRED":
    "Genopretningen er allerede skrevet; en manglende kvittering kan ikke godkende endnu en kopi.",
  "error.reason.LOCATION_RECOVERY_CONTENT_DISCOVERY_LIMIT_REACHED":
    "Grænsen for søgning efter indhold er nået.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_ANCESTOR_NOT_FOUND":
    "Ingen af genopretningsdestinationens overordnede mapper findes.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_BOUNDARY_INVALID":
    "Genopretningsdestinationen er ikke en gyldig titelmappe.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_CHANGED":
    "Destinationen blev ændret under søgningen efter indhold.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_CLAIM_FAILED":
    "Destinationen kunne ikke overtages; de oprindelige og klargjorte filer blev bevaret.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_CONTENT_MISMATCH":
    "Indholdet på destinationen passer ikke; begge filer blev bevaret.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_HASH_AMBIGUOUS":
    "Flere filer på destinationen matcher den manglende kildes hash.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_HASH_NOT_FOUND":
    "Ingen fil på destinationen matcher den manglende kildes hash for hele indholdet.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_NAME_SIZE_AMBIGUOUS":
    "Mere end én fil på destinationen har den manglende kildes navn og størrelse.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_NAME_SIZE_NOT_FOUND":
    "Ingen fil på destinationen har den manglende kildes navn og størrelse.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_INVENTORY_LIMIT_REACHED":
    "Grænsen for den genererede opgørelse af destinationen er overskredet.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_NOT_FOUND":
    "Genopretningsplanen har ingen destination.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_OUTSIDE_LIBRARY":
    "Destinationen ligger uden for titlens bibliotek.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_OWNERSHIP_CONFLICT":
    "En anden titel ejer en overlappende destinationsmappe.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_PARENT_NOT_DIRECTORY":
    "Genopretningsdestinationens overordnede mappe er ikke en mappe.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_PARENT_REQUIRED":
    "Destinationen har ingen overordnet mappe.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_PATH_INVALID":
    "Genopretningens fildestinationer kolliderer eller går uden for titelmappen.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_RECORD_CONFLICT":
    "En destination er allerede knyttet til en anden mediepost.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_ROOT_UNPROVEN":
    "Ingen bevist destinationsrodmappe.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_UNPROVEN":
    "Ingen bevist destination.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_UNRELATED_CONTENT":
    "Den genererede destination indeholder uvedkommende indhold; ejerskabet er stadig uafklaret.",
  "error.reason.LOCATION_RECOVERY_DOT_SEGMENT_PATH_FORBIDDEN":
    "Genopretning følger ikke stier med punktumsegmenter.",
  "error.reason.LOCATION_RECOVERY_FILE_IDENTITY_UNAVAILABLE":
    "Filsystemidentiteten er ikke tilgængelig.",
  "error.reason.LOCATION_RECOVERY_FILE_IDENTITY_UNSUPPORTED":
    "Filsystemidentiteten understøttes ikke.",
  "error.reason.LOCATION_RECOVERY_FILE_NOT_IN_PLAN":
    "Genopretningsfilen er ikke i den gemte plan.",
  "error.reason.LOCATION_RECOVERY_FILE_OWNERSHIP_CONFLICT":
    "En anden titel sporer en kilde- eller destinationsfil.",
  "error.reason.LOCATION_RECOVERY_FOLDER_DISCOVERY_LIMIT_REACHED":
    "Grænsen for mappesøgning er nået; ingen automatisk reparation.",
  "error.reason.LOCATION_RECOVERY_FOLDER_IDENTITY_AMBIGUOUS":
    "Flere mapper identificerer denne titel.",
  "error.reason.LOCATION_RECOVERY_FOLDER_IDENTITY_CHANGED":
    "Mappens nøjagtige identitet er ændret; ejerskabet er stadig uafklaret.",
  "error.reason.LOCATION_RECOVERY_FOLDER_OWNERSHIP_UNPROVEN":
    "Ingen medier eller mappe med nøjagtigt id fastslår ejerskabet.",
  "error.reason.LOCATION_RECOVERY_FOLDER_TITLE_IDENTITY_MISMATCH":
    "Den sporede mappes identitet modsiger titlen.",
  "error.reason.LOCATION_RECOVERY_FULL_HASH_REQUIRED": "Manglende fuld hash.",
  "error.reason.LOCATION_RECOVERY_GENERATED_DESTINATION_IDENTITY_MISMATCH":
    "Den genererede destination er ikke denne genopretnings registrerede mappe.",
  "error.reason.LOCATION_RECOVERY_GENERATED_DESTINATION_NOT_DIRECTORY":
    "Den genererede destination er ikke en mappe.",
  "error.reason.LOCATION_RECOVERY_GENERATED_DESTINATION_UNCLAIMED":
    "Den genererede destination findes allerede uden bevis for ejerskab.",
  "error.reason.LOCATION_RECOVERY_IDENTITY_EVIDENCE_CONFLICT":
    "Beviserne for mappens identitet er modstridende.",
  "error.reason.LOCATION_RECOVERY_IDENTITY_SIDECAR_INVALID":
    "Identitetssidefilen understøttes ikke eller er for stor.",
  "error.reason.LOCATION_RECOVERY_INDEPENDENT_COPY_REQUIRED":
    "Genopretning kræver en uafhængig kopi på destinationen, ikke et hårdt link.",
  "error.reason.LOCATION_RECOVERY_MEDIA_NOT_LOOSE_AT_ANCESTOR":
    "Medierne ligger ikke løst i den beskadigede overordnede mappe.",
  "error.reason.LOCATION_RECOVERY_MEDIA_PARENT_REQUIRED":
    "Medierne har ingen overordnet mappe.",
  "error.reason.LOCATION_RECOVERY_NATIVE_ABSOLUTE_PATH_REQUIRED":
    "Genopretning kræver en absolut sti i det lokale filsystem.",
  "error.reason.LOCATION_RECOVERY_OWNERSHIP_CHANGED":
    "Titlens ejerskab er ændret; originalerne er bevaret.",
  "error.reason.LOCATION_RECOVERY_PATH_UNAVAILABLE":
    "Genopretningsstien er ikke tilgængelig.",
  "error.reason.LOCATION_RECOVERY_PLAN_NOT_FOUND":
    "Genopretningsplanen blev ikke fundet.",
  "error.reason.LOCATION_RECOVERY_PLAN_UNSUPPORTED":
    "Genopretningsplanen understøttes ikke.",
  "error.reason.LOCATION_RECOVERY_RECYCLE_STORAGE_OVERLAP":
    "Genopretningsdestinationen overlapper det konfigurerede papirkurvslager.",
  "error.reason.LOCATION_RECOVERY_REGULAR_FILE_REQUIRED":
    "Genopretning kræver en almindelig fil.",
  "error.reason.LOCATION_RECOVERY_REPARSE_POINT_FORBIDDEN":
    "Genopretning følger ikke reparsepunkter.",
  "error.reason.LOCATION_RECOVERY_ROOTS_CHANGED":
    "Bibliotekets rodmapper er ændret; genopretningen kræver en ny plan.",
  "error.reason.LOCATION_RECOVERY_ROOTS_REQUIRED":
    "Titlens bibliotek har ingen konfigurerede rodmapper.",
  "error.reason.LOCATION_RECOVERY_ROOT_CORRUPTION_REQUIRED":
    "Titlens ejerskab er ikke et tilfælde af beskadiget rodmappe.",
  "error.reason.LOCATION_RECOVERY_ROOT_NOT_FOUND":
    "Bibliotekets rodmappe for denne genopretning er ikke længere konfigureret.",
  "error.reason.LOCATION_RECOVERY_SELECTED_ROOT_NOT_FOUND":
    "Den valgte rodmappe blev ikke fundet.",
  "error.reason.LOCATION_RECOVERY_SELECTED_ROOT_OUTSIDE_ANCESTOR":
    "Den valgte rodmappe ligger ikke under den beskadigede overordnede mappe.",
  "error.reason.LOCATION_RECOVERY_SOURCE_AND_DESTINATION_NOT_FOUND":
    "Både kilden og destinationen mangler.",
  "error.reason.LOCATION_RECOVERY_SOURCE_CHANGED":
    "Kilden blev ændret under verificeringen.",
  "error.reason.LOCATION_RECOVERY_SOURCE_CONTENT_PROOF_REQUIRED":
    "Den manglende kilde har intet bevis for hele indholdet.",
  "error.reason.LOCATION_RECOVERY_SOURCE_FILENAME_REQUIRED":
    "Kildens filnavn er ikke tilgængeligt.",
  "error.reason.LOCATION_RECOVERY_SOURCE_FULL_HASH_REQUIRED":
    "Den manglende kilde har ingen bekræftet fuld hash.",
  "error.reason.LOCATION_RECOVERY_SOURCE_LOCATION_UNPROVEN":
    "Den sporede kilde ligger hverken i den beviste mappe eller løst i den beskadigede overordnede mappe.",
  "error.reason.LOCATION_RECOVERY_SOURCE_PARENT_UNAVAILABLE":
    "Kildens overordnede mappe er ikke tilgængelig.",
  "error.reason.LOCATION_RECOVERY_SYMLINK_FORBIDDEN":
    "Genopretning følger ikke symbolske links.",
  "error.reason.LOCATION_RECOVERY_TITLE_CHANGED":
    "Titlen blev ændret under genopretningen; de oprindelige tilknytninger er bevaret.",
  "error.reason.LOCATION_RECOVERY_TITLE_NOT_FOUND": "Titlen blev ikke fundet.",
  "error.reason.LOCATION_RECOVERY_TRACKED_MEDIA_CHANGED":
    "De sporede medier er ændret; originalerne er bevaret.",
  "error.reason.LOCATION_RELATED_MEDIA_FILE_COULD_NOT_TRANSFERRED":
    "Den relaterede mediefil kunne ikke overføres. Dens ledsagefiler blev bevaret.",
  "error.reason.LOCATION_RELATED_MEDIA_TRANSFER_INTERRUPTED":
    "Overførslen af de relaterede medier blev afbrudt. Kilden blev bevaret.",
  "error.reason.LOCATION_ROOT_MOVE_SPANS_ONE_LIBRARY":
    "En flytning af en rodmappe omfatter ét bibliotek; vælg et destinationsbibliotek for et valg, der omfatter flere.",
  "error.reason.LOCATION_ROOT_NEW_PATH_REQUIRED":
    "Vælg en ny sti til denne rodmappe.",
  "error.reason.LOCATION_ROOT_NOT_FOUND":
    "Denne rodmappe er ikke en konfigureret rodmappe i biblioteket.",
  "error.reason.LOCATION_SELECTED_FOLDER_OVERLAPS_ANOTHER_TITLE_S_FOLDER":
    "Den valgte mappe overlapper en anden titels mappe; intet ejerskab blev ændret.",
  "error.reason.LOCATION_SELECTION_NOTHING_MOVE":
    "Dette valg har intet at flytte.",
  "error.reason.LOCATION_SET_ASIDE_SOURCE_NOT_PUT_BACK":
    "En oprydning lagde kilden til side for at skelne den fra dens kopi, og den kunne ikke lægges tilbage under sit eget navn. Den ligger, hvor den blev lagt til side, og intet blev fjernet.",
  "error.setAsideSourceKeptNamed":
    "En oprydning lagde kilden til side for at skelne den fra dens kopi, og den kunne ikke lægges tilbage under sit eget navn. Den ligger på {{leftBehindPath}}, og intet blev fjernet.",
  "error.reason.LOCATION_SOURCE_CHANGED_BEFORE_CLEANUP":
    "Kilden blev ændret før oprydningen; den blev bevaret.",
  "error.reason.LOCATION_SOURCE_CHANGED_DURING_FILE_PLACEMENT":
    "Kilden blev ændret under placeringen af filer.",
  "error.reason.LOCATION_SOURCE_CHANGED_DURING_TRANSFER":
    "Kilden blev ændret under overførslen. Den blev bevaret; prøv igen, når filen ikke længere ændres.",
  "error.reason.LOCATION_SOURCE_DESTINATION_CHANGED_BEFORE_CLEANUP":
    "Kilden eller destinationen blev ændret før oprydningen.",
  "error.reason.LOCATION_SOURCE_DESTINATION_SAME_PATH":
    "Kilde og destination er den samme sti.",
  "error.reason.LOCATION_STALE_PLAN": "Planen er ændret. Forhåndsvis den igen.",
  "error.reason.LOCATION_TITLE_OWNS_NO_FOLDER_SWAP":
    "Denne titel ejer ingen mappe at bytte; overtag mappen i stedet.",
  "error.reason.LOCATION_TITLE_SELECTION_REQUIRED":
    "Vælg mindst én titel at flytte.",
  "error.reason.LOCATION_TRANSFERRED_FILE_NEEDS_VERIFIED_AGAIN_BEFORE_CATALOG_ENTRY_UPDATED":
    "Den overførte fil skal verificeres igen, før dens katalogpost kan opdateres.",
  "error.reason.LOCATION_TRANSFERRED_FILE_NOT_FINISHED_VERIFICATION":
    "Den overførte fil er ikke færdig med verificeringen. Dens katalogpost blev ikke ændret.",
  "error.reason.LOCATION_UNPROVEN_LINK_NOT_REMOVED":
    "Et link oprettet på destinationen kunne ikke bevises at være kilden og kunne ikke fjernes, så det ligger der stadig. Kilden blev bevaret; kontrollér den sti, før du prøver igen.",
  "error.reason.LOCATION_VERIFICATION_FAILED":
    "Verificeringen af den overførte fil mislykkedes.",
  "error.reason.LOCATION_VERIFICATION_MISMATCH":
    "Destinationen bestod ikke verificeringen.",
  "error.reason.LIFECYCLE_RULE_DELETE_HAS_ACTION_HISTORY":
    "Denne regel har allerede udført handlinger på dit bibliotek, og hvis den slettes, forsvinder registreringen af, hvad den gjorde. Sæt den til »Deaktiveret« i stedet: reglen stopper med det samme, og dens historik bevares.",
  "error.reason.LIFECYCLE_FILE_COVERAGE_AMBIGUOUS":
    "Tvetydig fildækning for livscyklus.",
  "error.reason.LIFECYCLE_ARM_COUNT_MISMATCH":
    "Antallet af kandidater er ændret. Gennemgå det aktuelle antal før aktivering.",
  "error.reason.LIFECYCLE_CHILD_DELETION_SUBJECT_REQUIRED":
    "Sletning af underordnede kræver et afsnit eller en sæson.",
  "error.reason.LIFECYCLE_RULE_DELETE_HAS_ACTIVE_CANDIDATES":
    "Denne regel sporer i øjeblikket titler, og hvis den slettes, forsvinder de sporløst. Sæt den til »Deaktiveret« i stedet, eller ryd kandidaterne først.",
  "error.reason.LIFECYCLE_DELETE_FILES_UNMONITOR_STEP_MISMATCH":
    "DeleteFiles har en uforenelig Unmonitor-forudsætning.",
  "error.reason.LIFECYCLE_DELETE_FILES_UNMONITOR_STEP_MISSING":
    "DeleteFiles kræver et tidligere Unmonitor-trin.",
  "error.reason.LIFECYCLE_EXCLUSION_NOT_FOUND":
    "Livscyklusundtagelsen blev ikke fundet.",
  "error.reason.LIFECYCLE_FIELD_REQUIRED": "Et påkrævet felt er tomt.",
  "error.reason.LIFECYCLE_FILE_OWNERSHIP_CHANGED":
    "Ejerskabet af livscyklusfilen er ændret.",
  "error.reason.LIFECYCLE_FILE_TARGETS_CHANGED":
    "Livscyklussens filmål er ændret; en ny evaluering er påkrævet.",
  "error.reason.LIFECYCLE_GRACE_PERIOD_INVALID":
    "Henstandsperioden skal være nul eller flere dage.",
  "error.reason.LIFECYCLE_GRACE_PERIOD_OUT_OF_RANGE":
    "Henstandsperioden må højst være 3650 dage (ti år).",
  "error.reason.LIFECYCLE_MOVIE_HAS_NO_EPISODES":
    "Filmtitler har ingen afsnitsoversigt.",
  "error.reason.LIFECYCLE_PERSON_TARGETING_PERMISSION_REQUIRED":
    "Denne regel læser oplysninger om bestemte personer, så det kræver tilladelse til at administrere tilladelser at gemme den. Bed en administrator om at gemme den, eller omskriv reglen uden disse oplysninger.",
  "error.reason.LIFECYCLE_PREVIEW_TITLE_LIMIT_EXCEEDED":
    "Forhåndsvisning accepterer højst 50 titler.",
  "error.reason.LIFECYCLE_PREVIEW_SUBJECT_COUNT_OUT_OF_RANGE":
    "Forhåndsvisning kræver mellem et og halvtreds emner.",
  "error.reason.LIFECYCLE_PREVIEW_SUBJECT_OUTSIDE_LIBRARIES":
    "Forhåndsvisningens emne mangler, ligger uden for reglens biblioteker eller hører ikke til de valgte titler og det valgte omfang.",
  "error.reason.LIFECYCLE_RULE_CHANGED_WHILE_CONFIRMING":
    "Reglen blev ændret under bekræftelsen; gennemgå den igen, før sletning aktiveres.",
  "error.reason.LIFECYCLE_ARM_CONFIRMATION_STALE":
    "Regelkonfigurationen skal gennemgås igen, før sletning aktiveres; åbn bekræftelsen igen.",
  "error.reason.LIFECYCLE_RULE_EVALUATION_FAILED":
    "Evaluering af reglen mislykkedes.",
  "error.reason.LIFECYCLE_RULE_COMPILE_FAILED":
    "Livscyklusreglen kunne ikke kompileres.",
  "error.reason.LIFECYCLE_RULE_SET_NOT_FOUND":
    "Livscyklusregelsættet blev ikke fundet.",
  "error.reason.LIFECYCLE_SYSTEM_RULE_READ_ONLY":
    "Denne regel følger med Scryer og kan ikke redigeres. Den kan vises, og dens tilstand kan ændres.",
  "error.reason.LIFECYCLE_SYSTEM_RULE_DELETE_REFUSED":
    "Denne regel følger med Scryer og kan ikke slettes. Sæt den til »Deaktiveret« i stedet.",
  "error.reason.LIFECYCLE_SYSTEM_RULE_RENAME_REFUSED":
    "Denne regel følger med Scryer og kan ikke omdøbes.",
  "error.reason.LIFECYCLE_RULE_SOURCE_INVALID":
    "Livscyklusreglens kilde er ugyldig.",
  "error.reason.LIFECYCLE_RULE_HAS_NO_EFFECT":
    "Denne regels handling ændrer aldrig noget, så den kan kun køre som en prøvekørsel.",
  "error.reason.LIFECYCLE_RULE_VALIDATION_FAILED":
    "Validering af reglen mislykkedes.",
  "error.reason.LIFECYCLE_SEQUENCE_STEP_PARAMETERS_INVALID":
    "Parametrene for livscyklussekvensens trin er ugyldige.",
  "error.reason.LIFECYCLE_SUBJECT_ID_REQUIRED":
    "Livscyklusemnets id er påkrævet.",
  "error.reason.LIFECYCLE_SUBJECT_KIND_INVALID": "Ugyldig type livscyklusemne.",
  "error.reason.LIFECYCLE_SUBJECT_NOT_FOUND":
    "Livscyklusemnet blev ikke fundet eller hører ikke længere til denne titel.",
  "error.reason.LIFECYCLE_CANDIDATE_TITLE_MISMATCH":
    "Identiteten på livscyklussens kandidat til fjernelse af overvågning passer ikke til dens titel.",
  "error.reason.MEDIA_ANALYSIS_INVALID":
    "Resultatet af medieanalysen er ugyldigt.",
  "error.reason.MEDIA_ARTWORK_WORKER_COUNT_INVALID":
    "Antallet af workers til billedmateriale skal være to eller fire.",
  "error.reason.MEDIA_CACHED_AVIF_INVALID":
    "Den cachelagrede JPEG-koder returnerede ugyldig AVIF.",
  "error.reason.MEDIA_CACHED_WEBP_INVALID":
    "Den cachelagrede JPEG-koder returnerede ugyldig WebP.",
  "error.reason.MEDIA_CACHED_IMAGE_NOT_JPEG":
    "Det cachelagrede billede er ikke en JPEG.",
  "error.reason.MEDIA_CACHED_JPEG_DECODE_FAILED":
    "Kunne ikke afkode cachelagret JPEG.",
  "error.reason.MEDIA_CACHED_JPEG_DIMENSIONS_INVALID":
    "Ugyldig størrelse på cachelagret JPEG eller ugyldig målbredde.",
  "error.reason.MEDIA_CACHED_JPEG_KIND_UNSUPPORTED":
    "Typen af cachelagret JPEG understøttes ikke.",
  "error.reason.MEDIA_CACHED_JPEG_TOO_LARGE":
    "Cachelagret JPEG overskrider kildens størrelsesgrænse.",
  "error.reason.MEDIA_CLAIM_EXTENSION_NOT_FUTURE":
    "Forlængelsen af kravet skal ligge i fremtiden.",
  "error.reason.MEDIA_CLAIM_EXTENSION_NOT_LONGER":
    "Forlængelsen af kravet skal forlænge en aktiv, tidsbegrænset lejeaftale.",
  "error.reason.MEDIA_COLLECTION_NOT_FOUND": "Samlingen blev ikke fundet.",
  "error.reason.MEDIA_COLLECTION_UPDATE_EMPTY":
    "Mindst ét felt for samlingen skal angives.",
  "error.reason.MEDIA_DESTINATION_LIBRARY_NOT_FOUND":
    "Destinationsbiblioteket blev ikke fundet.",
  "error.reason.MEDIA_DISC_ANALYSIS_REQUIRES_REVIEW_BEFORE_EPISODES_MADE_AVAILABLE":
    "Diskanalysen kræver gennemgang, før afsnit kan gøres tilgængelige.",
  "error.reason.MEDIA_DISC_EPISODE_MAPPINGS_REQUIRE_ISO_IMAGE":
    "Tilknytninger af diskafsnit kræver et ISO-billede.",
  "error.reason.MEDIA_DISC_EPISODE_MAPPING_DUPLICATE":
    "Dublet af tilknytning af diskafsnit.",
  "error.reason.MEDIA_DISC_EPISODE_MAPPING_INVALID":
    "Ugyldig eller ufuldstændig tilknytning af diskafsnit.",
  "error.reason.MEDIA_DISC_EPISODE_MAPPING_LIMIT_EXCEEDED":
    "Grænsen for tilknytninger af diskafsnit er overskredet.",
  "error.reason.MEDIA_DISC_EPISODE_TITLE_MISMATCH":
    "Diskafsnittet hører til en anden titel eller findes ikke længere.",
  "error.reason.MEDIA_DISC_SELECTION_REQUIRES_ISO_IMAGE":
    "Diskvalg kræver et ISO-billede.",
  "error.reason.MEDIA_DISC_TITLE_RUNTIME_SECONDS_IMPLAUSIBLE_EPISODE":
    "En disktitels spilletid er urimelig for det afsnit, den er knyttet til.",
  "error.reason.MEDIA_EACH_EPISODE_DISTINCT_PLAYBACK_TITLE_OCCUR_ONLY_ONE_MAPPING":
    "Hvert afsnit og hver særskilt afspilningstitel må kun forekomme i én tilknytning.",
  "error.reason.MEDIA_EPISODE_MAPPINGS_REQUIRE_SERIES_TITLE":
    "Afsnitstilknytninger kræver en serietitel.",
  "error.reason.MEDIA_EPISODE_NOT_FOUND": "Afsnittet blev ikke fundet.",
  "error.reason.MEDIA_EPISODE_UPDATE_EMPTY":
    "Mindst ét felt for afsnittet skal angives.",
  "error.reason.MEDIA_EXTERNAL_ID_AMBIGUOUS":
    "Eksterne id'er er allerede knyttet til flere titler.",
  "error.reason.MEDIA_FACET_LIBRARY_NOT_FOUND":
    "Facetbiblioteket blev ikke fundet.",
  "error.reason.MEDIA_FILE_NOT_FOUND": "Mediefilen blev ikke fundet.",
  "error.reason.MEDIA_FILE_OWNERSHIP_CHANGED":
    "Ejerskabet af mediefilen er ændret.",
  "error.reason.MEDIA_IMAGE_DECODE_FAILED": "Kunne ikke afkode billedet.",
  "error.reason.MEDIA_IMAGE_DIMENSIONS_EMPTY":
    "Billedets dimensioner må ikke være nul.",
  "error.reason.MEDIA_IMAGE_DIMENSIONS_TOO_LARGE":
    "Dette billede har flere pixels, end billedmateriale må have.",
  "error.reason.MEDIA_IMAGE_FORMAT_DETECTION_FAILED":
    "Kunne ikke registrere billedformatet.",
  "error.reason.MEDIA_IMAGE_FORMAT_UNSUPPORTED":
    "Billedformatet understøttes ikke.",
  "error.reason.MEDIA_IMAGE_JPEG_SAMPLING_UNSUPPORTED":
    "Denne progressive JPEG bruger et layout for farveundersampling, som Scryer ikke kan afkode.",
  "error.reason.MEDIA_IMAGE_NO_RECOGNIZED_DISC_TITLES":
    "Billedet har ingen genkendte disktitler.",
  "error.reason.MEDIA_IMAGE_PROXY_CONTENT_TYPE_MISMATCH":
    "Bytes i billedproxyens svar passer ikke til dens billedindholdstype.",
  "error.reason.MEDIA_IMAGE_PROXY_CONTENT_TYPE_UNSUPPORTED":
    "Billedproxyens indholdstype understøttes ikke.",
  "error.reason.MEDIA_IMAGE_PROXY_RESPONSE_TOO_LARGE":
    "Billedproxyens svar er for stort.",
  "error.reason.MEDIA_IMAGE_PROXY_SOURCE_UNAPPROVED":
    "Ikke-godkendt kilde for billedproxy.",
  "error.reason.MEDIA_IMAGE_SOURCE_REJECTED":
    "Billedkilden bestod ikke valideringen som offentlig HTTP-URL.",
  "error.reason.MEDIA_IMAGE_TRUNCATED":
    "Billedfilen er ufuldstændig: dataene slutter før den sidste pixel.",
  "error.reason.MEDIA_LIBRARY_NOT_FOUND": "Biblioteket blev ikke fundet.",
  "error.reason.MEDIA_LIBRARY_PATH_NOT_DIRECTORY":
    "Bibliotekets sti skal være en mappe.",
  "error.reason.MEDIA_LIBRARY_PATH_UNAVAILABLE": "Fejl i bibliotekets sti.",
  "error.reason.MEDIA_LIBRARY_ROOT_ALREADY_CONFIGURED":
    "Denne biblioteksrodmappe er allerede konfigureret.",
  "error.reason.MEDIA_LIBRARY_ROOT_NOT_FOUND":
    "Biblioteksrodmappen blev ikke fundet.",
  "error.reason.MEDIA_LIBRARY_ROOT_ID_REQUIRED":
    "Den mappe er allerede en rodmappe i dette bibliotek. Behold den eksisterende rodmappe i stedet for at tilføje den igen.",
  "error.reason.MEDIA_LIBRARY_ROOT_PATH_EMPTY":
    "Stien til en biblioteksrodmappe må ikke være tom.",
  "error.reason.MEDIA_LIBRARY_ROOT_REFERENCED":
    "Biblioteksrodmappen kan ikke fjernes, mens titler henviser til den.",
  "error.reason.MEDIA_LIFECYCLE_CLAIM_NOT_LIVE":
    "Livscykluskravet er ikke længere aktivt.",
  "error.reason.MEDIA_LIST_ACCOUNT_NOT_FOUND": "Listekontoen blev ikke fundet.",
  "error.reason.MEDIA_LIST_EXCLUSION_NOT_FOUND":
    "Listeundtagelsen blev ikke fundet.",
  "error.reason.MEDIA_LIST_MOVIE_SELECTION_MISSING":
    "Filmvalget for listen mangler.",
  "error.reason.MEDIA_LIST_SUBSCRIPTION_NOT_FOUND":
    "Listeabonnementet blev ikke fundet.",
  "error.reason.MEDIA_LOCATION_OPERATION_NOT_FOUND":
    "Placeringshandlingen blev ikke fundet.",
  "error.reason.MEDIA_MAPPED_DISC_TITLE_INCOMPLETE_UNSUPPORTED_ANALYSIS":
    "En tilknyttet disktitel har en ufuldstændig analyse eller en analyse, der ikke understøttes.",
  "error.reason.MEDIA_MAPPED_DISC_TITLE_NO_ESTABLISHED_RUNTIME":
    "En tilknyttet disktitel har ingen fastlagt spilletid.",
  "error.reason.MEDIA_MAPPED_DISC_TITLE_NO_LONGER_EXISTS":
    "En tilknyttet disktitel findes ikke længere; gennemgå tilknytningen.",
  "error.reason.MEDIA_MAPPED_EPISODE_DOES_NOT_BELONG_TITLE":
    "Det tilknyttede afsnit hører ikke til denne titel.",
  "error.reason.MEDIA_MAP_EACH_COMPLETE_DISC_TITLE_ONE_EPISODE":
    "Knyt hver komplet disktitel til ét afsnit; kombinerede afsnit kræver separate, forfattede afspilningstitler.",
  "error.reason.MEDIA_MOST_SEARCH_LANGUAGES_ALLOWED":
    "Der er højst tilladt 16 søgesprog.",
  "error.reason.MEDIA_MOVIE_IDENTITY_UNSUPPORTED":
    "Den valgte film har ingen understøttet identitet.",
  "error.reason.MEDIA_NATIVE_DIAGNOSTICS_NOT_COMPILED_INTO_TARGET":
    "Indbygget diagnosticering er ikke kompileret ind i dette mål.",
  "error.reason.MEDIA_NUMERIC_DISC_TITLE_IDENTITY_INVALID":
    "Ugyldig numerisk identitet for disktitel.",
  "error.reason.MEDIA_PENDING_IMPORT_UNRESOLVED":
    "Den ventende import kunne ikke afklares for titlen.",
  "error.reason.MEDIA_PLAYBACK_CONNECTION_MISMATCH":
    "Forbindelses-id'et for afspilningstilknytningen passer ikke til lagringsmålet.",
  "error.reason.MEDIA_RECOVERY_CANCELED_BEFORE_COMMIT":
    "Genopretningen blev annulleret, før kataloget blev skrevet; de oprindelige tilknytninger er bevaret.",
  "error.reason.MEDIA_RECOVERY_CATALOG_EVIDENCE_LIMIT_EXCEEDED":
    "Grænsen for katalogbeviser for genopretningen er overskredet; ingen ændringer foretaget.",
  "error.reason.MEDIA_RECOVERY_IDENTITY_CHANGED":
    "Genopretningens identitet er ændret.",
  "error.reason.MEDIA_RECOVERY_MEDIA_CHANGED":
    "Medierne blev ændret under genopretningen.",
  "error.reason.MEDIA_RECOVERY_NOT_REPLANNABLE":
    "Genopretningen kan ikke planlægges igen i sin nuværende tilstand.",
  "error.reason.MEDIA_RECOVERY_OPERATION_INVALID":
    "Ugyldig genopretningshandling.",
  "error.reason.MEDIA_RECOVERY_OPERATION_NOT_FOUND":
    "Genopretningshandlingen blev ikke fundet.",
  "error.reason.MEDIA_RECOVERY_PLAN_UNRESOLVED":
    "Genopretningsplanen er ændret eller stadig uafklaret.",
  "error.reason.MEDIA_RECOVERY_ROOT_MISSING":
    "Manglende rodmappe for genopretning.",
  "error.reason.MEDIA_RECOVERY_STAGING_EVIDENCE_LIMIT_EXCEEDED":
    "Grænsen for klargøringsbeviser for genopretningen er overskredet.",
  "error.reason.MEDIA_RECOVERY_TITLE_NOT_FOUND":
    "Genopretningens titel blev ikke fundet.",
  "error.reason.MEDIA_RECOVERY_VERIFICATION_MISMATCH":
    "Genopretning kræver matchende fulde verificeringskvitteringer.",
  "error.reason.MEDIA_RECOVERY_VERIFICATION_RECEIPT_REQUIRED":
    "Genopretningsfilen har ingen varig verificeringskvittering.",
  "error.reason.MEDIA_REGISTERED_MEDIA_PATH_CHANGED_BEFORE_INSPECTION":
    "Den registrerede mediesti blev ændret før inspektionen.",
  "error.reason.MEDIA_RENAME_TARGET_PATH_REQUIRED":
    "Målstien for omdøbning er påkrævet for flytninger.",
  "error.reason.MEDIA_REQUESTED_DISC_TITLE_COULD_NOT_ESTABLISHED":
    "Den anmodede disktitel kunne ikke fastslås; gennemgå dens inspektionsstatus.",
  "error.reason.MEDIA_REQUESTED_DISC_TITLE_DOES_NOT_EXIST":
    "Den anmodede disktitel findes ikke.",
  "error.reason.MEDIA_REQUEST_ADVANCED_MONITORING_ONLY_VALID_SERIES_ANIME_TITLES":
    "Avanceret overvågning gælder kun for serie- og animetitler.",
  "error.reason.MEDIA_REQUEST_APPROVAL_TITLE_CHANGED":
    "Anmodningens titel blev ændret under godkendelsen; prøv igen.",
  "error.reason.MEDIA_REQUEST_APPROVED_QUALITY_PROFILE_NAME_REQUIRED":
    "Navnet på den godkendte kvalitetsprofil er påkrævet.",
  "error.reason.MEDIA_REQUEST_APPROVED_QUALITY_PROFILE_REQUIRED":
    "Godkendt kvalitetsprofil er påkrævet.",
  "error.reason.MEDIA_REQUEST_CLAIM_EXTENSION_MUST_LENGTHEN_FINITE_LEASE_INTO_FUTURE":
    "Forlængelsen af kravet skal forlænge en tidsbegrænset lejeaftale ind i fremtiden.",
  "error.reason.MEDIA_REQUEST_DO_NOT_OWN_MEDIA_REQUEST":
    "Du ejer ikke denne medieanmodning.",
  "error.reason.MEDIA_REQUEST_EXTERNAL_IDS_MAP_MULTIPLE_TITLES":
    "Eksterne id'er er knyttet til flere titler.",
  "error.reason.MEDIA_REQUEST_ID_REQUIRED": "Medieanmodningens id er påkrævet.",
  "error.reason.MEDIA_REQUEST_LIBRARY_FACET_DOES_NOT_MATCH_REQUESTED_MEDIA_FACET":
    "Bibliotekets facet passer ikke til facetten for de anmodede medier.",
  "error.reason.MEDIA_REQUEST_LIBRARY_NOT_FOUND":
    "Biblioteket blev ikke fundet.",
  "error.reason.MEDIA_REQUEST_LIFECYCLE_CLAIM_NOT_FOUND":
    "Livscykluskravet blev ikke fundet.",
  "error.reason.MEDIA_REQUEST_LIST_MOVIE_APPROVAL_MUST_RETAIN_SELECTED_MOVIE":
    "En godkendelse af en listefilm skal beholde sin valgte film.",
  "error.reason.MEDIA_REQUEST_LIST_MOVIE_REQUEST_MUST_RETAIN_SELECTED_MOVIE":
    "En anmodning om en listefilm skal beholde sin valgte film.",
  "error.reason.MEDIA_REQUEST_MEDIA_REQUESTS_INVALID":
    "Medieanmodninger skal indeholde et søgbart SMG-id.",
  "error.reason.MEDIA_REQUEST_MONITORING_TARGET_REQUIRED":
    "Avanceret overvågning kræver mindst én sæson eller seriefilm.",
  "error.reason.MEDIA_REQUEST_MOVIE_METADATA_RESPONSE_MISSING_TITLE_NOT_FOUND":
    "SMG returnerede ingen metadata for denne film.",
  "error.reason.MEDIA_REQUEST_NOT_DISMISSED":
    "Kun en afvist medieanmodning kan genåbnes.",
  "error.reason.MEDIA_REQUEST_NOT_FOUND": "Anmodningen blev ikke fundet.",
  "error.reason.MEDIA_REQUEST_NOT_PENDING": "Anmodningen venter ikke længere.",
  "error.reason.MEDIA_REQUEST_NO_LONGER_PENDING":
    "Medieanmodningen venter ikke længere.",
  "error.reason.MEDIA_REQUEST_ONLY_DISMISSED_MEDIA_REQUEST_REOPENED":
    "Kun en afvist medieanmodning kan genåbnes.",
  "error.reason.MEDIA_REQUEST_QUALITY_PROFILE_ID_REQUIRED":
    "Kvalitetsprofilens id er påkrævet.",
  "error.reason.MEDIA_REQUEST_QUALITY_PROFILE_UNKNOWN":
    "Den valgte kvalitetsprofil er ukendt.",
  "error.reason.MEDIA_REQUEST_RELEASE_REASON_REQUIRED":
    "En årsag til frigivelse er påkrævet.",
  "error.reason.MEDIA_REQUEST_REQUESTED_QUALITY_PROFILE_NOT_ALLOWED_LIBRARY":
    "Den anmodede kvalitetsprofil er ikke tilladt for dette bibliotek.",
  "error.reason.MEDIA_REQUEST_REQUEST_MONITOR_TYPE_UNSUPPORTED":
    "Anmodningens overvågningstype understøttes ikke.",
  "error.reason.MEDIA_REQUEST_REQUEST_TITLE_REQUIRED":
    "Anmodningens titel er påkrævet.",
  "error.reason.MEDIA_REQUEST_RESOURCE_NOT_FOUND":
    "Medieanmodningen blev ikke fundet.",
  "error.reason.MEDIA_REQUEST_STATE_NOT_PENDING":
    "Medieanmodningen venter ikke længere.",
  "error.reason.MEDIA_REQUEST_TITLE_ALREADY_EXISTS_TARGET_LIBRARY":
    "Titlen findes allerede i målbiblioteket.",
  "error.reason.MEDIA_REQUEST_TITLE_BEING_MODIFIED":
    "Titlen er ved at blive ændret; prøv godkendelsen igen.",
  "error.reason.MEDIA_REQUEST_TITLE_CHANGED_DURING_APPROVAL":
    "Titlen blev ændret under godkendelsen; prøv igen.",
  "error.reason.MEDIA_REQUEST_TITLE_NOT_FOUND": "Titlen blev ikke fundet.",
  "error.reason.MEDIA_SCAN_BATCH_SIZE_INVALID":
    "Batchstørrelsen skal være større end 0.",
  "error.reason.MEDIA_SEARCH_LANGUAGE_CHOOSE_LANGUAGE_OFFERED_SEARCH_LANGUAGE_PICKER_UNKNOWN":
    "Et søgesprog er ukendt; vælg et sprog fra vælgeren af søgesprog.",
  "error.reason.MEDIA_SELECTED_ROOT_CHANGED": "Den valgte rodmappe er ændret.",
  "error.reason.MEDIA_SERIES_MOVIE_LINK_NOT_FOUND":
    "Linket til seriefilmen blev ikke fundet.",
  "error.reason.MEDIA_SERVER_ACCOUNT_LISTING_REQUIRES_JELLYFIN_OR_EMBY_CONNECTION":
    "Konti kan kun vælges fra en Jellyfin- eller Emby-server; Plex-konti tilknyttes ved at logge ind med Plex.",
  "error.reason.MEDIA_SERVER_BASE_URL_INVALID":
    "Medieserverens basis-URL skal være en HTTP- eller HTTPS-URL.",
  "error.reason.MEDIA_SERVER_BASE_URL_QUERY_OR_FRAGMENT":
    "Medieserverens basis-URL må ikke indeholde en forespørgsel eller et fragment.",
  "error.reason.MEDIA_SERVER_BASE_URL_REQUIRED":
    "Medieserverens basis-URL er påkrævet.",
  "error.reason.MEDIA_SERVER_BOTH_EMBY_ADMINISTRATOR_USERNAME_PASSWORD_REQUIRED":
    "Både brugernavn og adgangskode for Emby-administratoren er påkrævet.",
  "error.reason.MEDIA_SERVER_BOTH_JELLYFIN_ADMIN_USERNAME_PASSWORD_REQUIRED":
    "Både brugernavn og adgangskode for Jellyfin-administratoren er påkrævet.",
  "error.reason.MEDIA_SERVER_CANNOT_CHANGE_PROVIDER_CONNECTION_LINKED_ACCOUNTS":
    "Udbyderen kan ikke ændres for en forbindelse med tilknyttede konti.",
  "error.reason.MEDIA_SERVER_CHANGING_EMBY_SERVER_URL_REQUIRES_STORED_API_KEY":
    "Ændring af en Emby-servers URL kræver en gemt API-nøgle.",
  "error.reason.MEDIA_SERVER_CHOOSE_EITHER_EMBY_API_KEY_LOCAL_ADMINISTRATOR_CREDENTIALS_NOT_BOTH":
    "Vælg enten en Emby-API-nøgle eller loginoplysninger for en lokal administrator, ikke begge.",
  "error.reason.MEDIA_SERVER_CHOOSE_EITHER_JELLYFIN_API_KEY_JELLYFIN_ADMIN_LOGIN_CREDENTIALS_NOT_BOTH":
    "Vælg enten en Jellyfin-API-nøgle eller loginoplysninger for en Jellyfin-administrator, ikke begge.",
  "error.reason.MEDIA_SERVER_CONNECTION_ID_REQUIRED":
    "Medieserverforbindelsens id er påkrævet.",
  "error.reason.MEDIA_SERVER_CONNECTION_NOT_FOUND":
    "Serverforbindelsen blev ikke fundet.",
  "error.reason.MEDIA_SERVER_CONNECTION_REFERENCED_LINKED_ACCOUNTS":
    "Medieserverforbindelsen bruges af tilknyttede konti; deaktiver den i stedet.",
  "error.reason.MEDIA_SERVER_CONNECTION_REFERENCED_NOTIFICATION_CHANNELS":
    "Medieserverforbindelsen bruges af notifikationskanaler; deaktiver den i stedet.",
  "error.reason.MEDIA_SERVER_DISCOVER_SELECT_PLEX_SERVER_BEFORE_ENABLING_LOGIN_LINKING_AUTO_ADD":
    "Find og vælg en Plex-server, før du aktiverer login, tilknytning eller automatisk tilføjelse.",
  "error.reason.MEDIA_SERVER_EMBY_API_KEY_REQUIRED":
    "Emby-API-nøgle er påkrævet.",
  "error.reason.MEDIA_SERVER_EMBY_AVATAR_NOT_FOUND":
    "Emby-avataren blev ikke fundet.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECTION_NO_VERIFIED_SERVER_IDENTITY":
    "Emby-forbindelsen har ingen verificeret serveridentitet.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECTION_REQUIRES_VERIFIED_INTEGRATION_API_KEY":
    "Emby-forbindelsen kræver en verificeret API-nøgle til integration.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECTION_TEST_REQUIRES_SAVED_INTEGRATION_API_KEY":
    "Forbindelsestesten af Emby kræver en gemt API-nøgle til integration.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_LOCAL_CREDENTIALS_FORBIDDEN":
    "Konfiguration med Emby Connect accepterer ikke en indsat API-nøgle eller loginoplysninger for en lokal administrator.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_LOGIN_REQUIRES_VERIFIED_SERVER_IDENTITY":
    "Login med Emby Connect kræver en verificeret serveridentitet.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_PASSWORD_REQUIRED":
    "Adgangskode til Emby Connect er påkrævet.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_SIGN_DISABLED_CONNECTION":
    "Login med Emby Connect er deaktiveret for denne forbindelse.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_TEST_REQUIRES_EMBY_CONNECTION":
    "Emby Connect-testen kræver en Emby-forbindelse.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_USERNAME_EMAIL_REQUIRED":
    "Brugernavn eller e-mail til Emby Connect er påkrævet.",
  "error.reason.MEDIA_SERVER_EMBY_SERVER_IDENTITY_DOES_NOT_MATCH_SAVED_CONNECTION":
    "Emby-serverens identitet passer ikke til den gemte forbindelse.",
  "error.reason.MEDIA_SERVER_EMBY_USER_LISTING_REQUIRES_EMBY_CONNECTION":
    "Visning af Emby-brugere kræver en Emby-forbindelse.",
  "error.reason.MEDIA_SERVER_EMBY_USER_LISTING_REQUIRES_SAVED_INTEGRATION_API_KEY":
    "Visning af Emby-brugere kræver en gemt API-nøgle til integration.",
  "error.reason.MEDIA_SERVER_ENABLED_EMBY_CONNECTION_MUST_RETAIN_VERIFIED_API_KEY":
    "En aktiveret Emby-forbindelse skal beholde en verificeret API-nøgle.",
  "error.reason.MEDIA_SERVER_EPISODE_NOT_FOUND": "Afsnittet blev ikke fundet.",
  "error.reason.MEDIA_SERVER_EXTERNAL_URL_CREDENTIALS_FORBIDDEN":
    "Medieserverens eksterne URL må ikke indeholde loginoplysninger.",
  "error.reason.MEDIA_SERVER_EXTERNAL_URL_INVALID":
    "Medieserverens eksterne URL skal være en HTTP- eller HTTPS-URL.",
  "error.reason.MEDIA_SERVER_EXTERNAL_URL_QUERY_OR_FRAGMENT":
    "Medieserverens eksterne URL må ikke indeholde en forespørgsel eller et fragment.",
  "error.reason.MEDIA_SERVER_JELLYFIN_USER_LISTING_REQUIRES_JELLYFIN_CONNECTION":
    "Visning af Jellyfin-brugere kræver en Jellyfin-forbindelse.",
  "error.reason.MEDIA_SERVER_JELLYFIN_USER_LISTING_REQUIRES_SAVED_API_KEY":
    "Visning af Jellyfin-brugere kræver en gemt API-nøgle; gem en API-nøgle for at indlæse Jellyfin-brugere.",
  "error.reason.MEDIA_SERVER_LOCAL_EMBY_SETUP_DOES_NOT_ACCEPT_EMBY_CONNECT_CREDENTIALS":
    "Lokal Emby-konfiguration accepterer ikke Emby Connect-loginoplysninger.",
  "error.reason.MEDIA_SERVER_PATH_MAPPINGS_INVALID":
    "Medieserverens stitilknytninger skal have unikke kildestier.",
  "error.reason.MEDIA_SERVER_PLEX_ACCOUNT_DOES_NOT_ACCESS_SELECTED_SERVER":
    "Plex-kontoen har ikke adgang til den valgte server.",
  "error.reason.MEDIA_SERVER_PLEX_DID_NOT_RETURN_ANY_ACCESSIBLE_SERVERS_ACCOUNT":
    "Plex returnerede ingen tilgængelige servere for den konto.",
  "error.reason.MEDIA_SERVER_SELECTED_EMBY_CONNECT_SERVER_IDENTITY_DOES_NOT_MATCH_REACHABLE_SERVER":
    "Den valgte Emby Connect-servers identitet passer ikke til den server, der kan nås.",
  "error.reason.MEDIA_SERVER_SELECTED_PLEX_SERVER_NOT_RETURNED_PLEX_DISCOVERY":
    "Den valgte Plex-server blev ikke returneret af Plex' søgning.",
  "error.reason.MEDIA_SERVER_SELECT_EMBY_CONNECT_SERVER":
    "Vælg en Emby Connect-server.",
  "error.reason.MEDIA_SERVER_SELECT_PLEX_SERVER_BEFORE_SAVING_CONNECTION":
    "Vælg en Plex-server, før du gemmer denne forbindelse.",
  "error.reason.MEDIA_SERVER_SIGN_PLEX_BEFORE_SELECTING_PLEX_SERVER":
    "Log ind med Plex, før du vælger en Plex-server.",
  "error.reason.MEDIA_SERVER_SIGN_PLEX_TEST_CONNECTION":
    "Log ind med Plex for at teste denne forbindelse.",
  "error.reason.MEDIA_SERVER_SILO_API_URL_INVALID":
    "Silo API-adressen skal være en HTTP- eller HTTPS-URL uden loginoplysninger, forespørgsel eller fragment.",
  "error.reason.MEDIA_SERVER_SILO_NOT_DETECTED":
    "Silo API-adressen svarede ikke som Silo.",
  "error.reason.MEDIA_SOURCE_CHANGED_DURING_INSPECTION":
    "Mediekilden blev ændret under inspektionen.",
  "error.reason.MEDIA_SOURCE_SELECTION_CHANGED_DURING_INSPECTION":
    "Mediekilden eller valget blev ændret under inspektionen; opdater, og prøv igen.",
  "error.reason.MEDIA_SOURCE_SELECTION_CHANGED_DURING_MAPPING":
    "Mediekilden eller valget blev ændret under tilknytningen; opdater, og prøv igen.",
  "error.reason.MEDIA_TITLE_FACET_CHANGE_UNSUPPORTED":
    "Ændring af en titels facet understøttes ikke, fordi titler ikke kan flyttes mellem biblioteker.",
  "error.reason.MEDIA_TITLE_IMAGE_CONTENT_TYPE_UNSUPPORTED":
    "Titelbilledets indholdstype understøttes ikke.",
  "error.reason.MEDIA_TITLE_IMAGE_HOST_UNAPPROVED":
    "Værten for titelbilledet er ikke en godkendt udbyder af billedmateriale.",
  "error.reason.MEDIA_TITLE_IMAGE_REDIRECT_FORBIDDEN":
    "Omdirigeringer af titelbilleder er ikke tilladt.",
  "error.reason.MEDIA_TITLE_IMAGE_TOO_LARGE":
    "Titelbilledet er større end den maksimalt tilladte størrelse.",
  "error.reason.MEDIA_TITLE_IMAGE_URL_CREDENTIALS_FORBIDDEN":
    "Titelbilledets URL må ikke indeholde loginoplysninger.",
  "error.reason.MEDIA_TITLE_IMAGE_URL_EMPTY":
    "Titelbilledets URL må ikke være tom.",
  "error.reason.MEDIA_TITLE_IMAGE_URL_HOST_REQUIRED":
    "Titelbilledets URL skal indeholde en vært.",
  "error.reason.MEDIA_TITLE_IMAGE_URL_INVALID": "Ugyldig URL til titelbillede.",
  "error.reason.MEDIA_TITLE_IMAGE_URL_SCHEME_UNSUPPORTED":
    "Titelbilledets URL skal bruge http eller https.",
  "error.reason.MEDIA_TITLE_MERGE_BLOCKED":
    "De valgte titler kan ikke lægges sammen.",
  "error.reason.MEDIA_TITLE_NAME_EMPTY": "Titelnavnet må ikke være tomt.",
  "error.reason.MEDIA_TITLE_SLUG_AMBIGUOUS":
    "Titlens slug peger på flere titler.",
  "error.reason.MEDIA_TITLE_TAG_LIMIT_EXCEEDED":
    "Titlen har nået sin grænse for mærker.",
  "error.reason.MEDIA_TITLE_TAG_NOT_FOUND": "Titelmærket blev ikke fundet.",
  "error.reason.MEDIA_TITLE_UPDATE_EMPTY":
    "Mindst ét felt for titlen skal angives.",
  "error.reason.MEDIA_TRANSFER_DESTINATION_REQUIRED":
    "En overførsel kræver både et destinationsbibliotek og en destinationsrodmappe.",
  "error.reason.MEDIA_VIDEO_NOT_FOUND":
    "Der blev ikke fundet nogen videostream i de valgte medier.",
  "error.reason.NOTIFICATION_CHANNELS_CANNOT_REFERENCE_MEDIA_SERVER_CONNECTIONS":
    "Notifikationskanaler kan ikke henvise til medieserverforbindelser.",
  "error.reason.NOTIFICATION_CHANNEL_DISABLED":
    "Notifikationskanalen er deaktiveret.",
  "error.reason.NOTIFICATION_CHANNEL_MEDIA_SERVER_CONNECTION_PROVIDER_DOES_NOT_MATCH_CHANNEL_TYPE":
    "Udbyderen for notifikationskanalens medieserverforbindelse passer ikke til kanaltypen.",
  "error.reason.NOTIFICATION_CHANNEL_NAME_REQUIRED":
    "Kanalnavnet må ikke være tomt.",
  "error.reason.NOTIFICATION_CHANNEL_NOT_FOUND": "Kanalen blev ikke fundet.",
  "error.reason.NOTIFICATION_CHANNEL_TYPE_INVALID": "Ugyldig kanaltype.",
  "error.reason.NOTIFICATION_CONFIGURATION_INVALID":
    "Notifikationskonfigurationen skal være et JSON-objekt.",
  "error.reason.NOTIFICATION_EVENT_TYPE_NOT_SUBSCRIBABLE":
    "Hændelsestypen for notifikationer kan ikke abonneres på.",
  "error.reason.NOTIFICATION_EVENT_TYPE_UNKNOWN":
    "Ukendt hændelsestype for notifikationer.",
  "error.reason.NOTIFICATION_MEDIA_SERVER_CONNECTION_DISABLED":
    "Medieserverforbindelsen er deaktiveret.",
  "error.reason.NOTIFICATION_MEDIA_SERVER_CONNECTION_NOT_FOUND":
    "Medieserverforbindelsen blev ikke fundet.",
  "error.reason.NOTIFICATION_MEDIA_SERVER_NOTIFICATION_PROVIDERS_INVALID":
    "Notifikationsudbydere for medieservere skal angives gennem medieserverforbindelser.",
  "error.reason.NOTIFICATION_MEDIA_SERVER_NOTIFICATION_TARGETS_INVALID":
    "Notifikationsmål for medieservere skal administreres under Medieservere.",
  "error.reason.NOTIFICATION_MEDIA_SERVER_PROVIDER_INVALID":
    "Medieserverudbyderen er ugyldig.",
  "error.reason.NOTIFICATION_PLEX_MEDIA_SERVER_BASE_URL_INVALID":
    "Basis-URL'en for Plex-medieserveren er ugyldig.",
  "error.reason.NOTIFICATION_PLUGIN_CHANNEL_TYPE_NOT_FOUND":
    "Intet installeret notifikationsplugin håndterer denne kanaltype.",
  "error.reason.NOTIFICATION_PROVIDER_DOES_NOT_SUPPORT_EVENT":
    "Denne notifikationsudbyder understøtter ikke en af de valgte hændelser.",
  "error.reason.NOTIFICATION_PROVIDER_DOES_NOT_SUPPORT_TEST_NOTIFICATIONS":
    "Denne notifikationsudbyder understøtter ikke testnotifikationer.",
  "error.reason.NOTIFICATION_PROVIDER_REQUIRES":
    "Denne notifikationsudbyder mangler en påkrævet indstilling.",
  "error.reason.NOTIFICATION_PROVIDER_UNAVAILABLE":
    "Denne notifikationsudbyder er ikke tilgængelig.",
  "error.reason.NOTIFICATION_SUBSCRIPTION_NOT_FOUND":
    "Abonnementet blev ikke fundet.",
  "error.reason.NOTIFICATION_SUBSCRIPTION_TARGET_REQUIRED":
    "Mål for notifikationsabonnement er påkrævet.",
  "error.reason.NOTIFICATION_TARGET_ID_REQUIRED_TARGET_KIND":
    "Et id for notifikationsmål er påkrævet for denne måltype.",
  "error.reason.NOTIFICATION_TARGET_KIND_INVALID":
    "Ugyldig type notifikationsmål.",
  "error.reason.NOTIFICATION_TARGET_KIND_REQUIRED_WHEN_TARGET_ID_PROVIDED":
    "Type notifikationsmål er påkrævet, når mål-id er angivet.",
  "error.reason.OAUTH_AUTHLESS_AUTHORIZATION_CODE_NO_LONGER_ALLOWED":
    "Autorisationskode uden godkendelse er ikke længere tilladt.",
  "error.reason.OAUTH_AUTHLESS_REFRESH_GRANT_NO_LONGER_ALLOWED":
    "Opdateringstildeling uden godkendelse er ikke længere tilladt.",
  "error.reason.OAUTH_AUTHORIZATION_CODE_BINDING_MISMATCH":
    "Autorisationskodens binding passer ikke.",
  "error.reason.OAUTH_AUTHORIZATION_CODE_EXPIRED_ALREADY_USED":
    "Autorisationskoden er udløbet eller allerede brugt.",
  "error.reason.OAUTH_AUTHORIZATION_CODE_INVALID":
    "Autorisationskoden er ugyldig.",
  "error.reason.OAUTH_AUTHORIZATION_CODE_SESSION_UNAVAILABLE":
    "Autorisationskodens session er ikke længere gyldig.",
  "error.reason.OAUTH_AUTHORIZATION_CODE_UNAVAILABLE":
    "Autorisationskoden er ikke længere gyldig.",
  "error.reason.OAUTH_CLIENT_DISABLED_UNAVAILABLE":
    "OAuth-klienten er deaktiveret eller ikke tilgængelig.",
  "error.reason.OAUTH_CLIENT_DISPLAY_NAME_REQUIRED":
    "OAuth-klientens visningsnavn er påkrævet.",
  "error.reason.OAUTH_CLIENT_DISPLAY_NAME_TOO_LONG":
    "OAuth-klientens visningsnavn må højst være på 120 tegn.",
  "error.reason.OAUTH_CLIENT_NOT_FOUND": "OAuth-klienten blev ikke fundet.",
  "error.reason.OAUTH_CLIENT_UNKNOWN": "Ukendt OAuth-klient.",
  "error.reason.OAUTH_CODE_CHALLENGE_INVALID":
    "code_challenge skal være en gyldig S256 base64url-værdi.",
  "error.reason.OAUTH_CODE_CHALLENGE_METHOD_INVALID":
    "code_challenge_method skal være S256.",
  "error.reason.OAUTH_CODE_VERIFIER_INVALID":
    "code_verifier skal være 43 til 128 ikke-reserverede tegn efter RFC 7636.",
  "error.reason.OAUTH_CUSTOM_OAUTH_REDIRECT_URIS_INVALID":
    "Brugerdefinerede OAuth-omdirigerings-URI'er skal være absolutte HTTPS-URL'er uden loginoplysninger.",
  "error.reason.OAUTH_GRANT_REVOKED_UNAVAILABLE":
    "OAuth-tildelingen er tilbagekaldt eller ikke tilgængelig.",
  "error.reason.OAUTH_INVALID_SCOPE":
    "Det anmodede autorisationsomfang understøttes ikke.",
  "error.reason.OAUTH_JELLYFIN_CONNECTION_AMBIGUOUS":
    "Mere end én Jellyfin-forbindelse passer. Vælg en forbindelse.",
  "error.reason.OAUTH_PKCE_VERIFICATION_FAILED":
    "PKCE-verificering mislykkedes.",
  "error.reason.OAUTH_REDIRECT_URIS_INVALID":
    "OAuth-omdirigerings-URI'er skal være unikke.",
  "error.reason.OAUTH_REDIRECT_URI_FRAGMENT_FORBIDDEN":
    "redirect_uri må ikke indeholde et fragment.",
  "error.reason.OAUTH_REDIRECT_URI_INVALID": "Ugyldig OAuth-omdirigerings-URI.",
  "error.reason.OAUTH_REDIRECT_URI_NOT_ALLOWED_OAUTH_CLIENT":
    "redirect_uri er ikke tilladt for denne OAuth-klient.",
  "error.reason.OAUTH_REDIRECT_URI_REQUIRED":
    "Mindst én OAuth-omdirigerings-URI er påkrævet.",
  "error.reason.OAUTH_REFRESH_TOKEN_CLIENT_MISMATCH":
    "Opdateringstokenets klient passer ikke.",
  "error.reason.OAUTH_REFRESH_TOKEN_INVALID": "Opdateringstokenet er ugyldigt.",
  "error.reason.OAUTH_REFRESH_TOKEN_REUSED":
    "Opdateringstokenet blev genbrugt.",
  "error.reason.OAUTH_REFRESH_TOKEN_REVOKED":
    "Opdateringstokenet er tilbagekaldt.",
  "error.reason.OAUTH_REFRESH_TOKEN_SESSION_UNAVAILABLE":
    "Opdateringstokenets session er ikke længere gyldig.",
  "error.reason.OAUTH_TOKEN_MALFORMED": "OAuth-tokenet er misdannet.",
  "error.reason.OAUTH_USER_NO_LONGER_EXISTS":
    "OAuth-brugeren findes ikke længere.",
  "error.reason.PLUGIN_ALREADY_INSTALLED":
    "Dette plugin er allerede installeret.",
  "error.reason.PLUGIN_ALREADY_VERSION_SELECTED_RELEASE":
    "Pluginnet har allerede den valgte udgivelses version.",
  "error.reason.PLUGIN_ARCHIVE_EXTRACTOR_CONFLICT":
    "Flere aktiverede plugins til arkivudpakning understøtter dette format. Deaktiver et af dem under Indstillinger → Plugins.",
  "error.reason.PLUGIN_ARCHIVE_PATH_OUTSIDE_ROOT":
    "Arkivpluginnets sti ligger uden for den tilladte rodmappe.",
  "error.reason.PLUGIN_ARCHIVE_PATH_UNSAFE":
    "Arkivpluginnets sti er ikke en sikker relativ sti.",
  "error.reason.PLUGIN_ARTIFACT_DIGEST_REQUIRED":
    "Plugin-artefaktet skal indeholde mindst én digest.",
  "error.reason.PLUGIN_ARTIFACT_REDIRECTS_NOT_ALLOWED":
    "Omdirigeringer er ikke tilladt for dette plugin-artefakt.",
  "error.reason.PLUGIN_ARTIFACT_REDIRECT_DID_NOT_INCLUDE_LOCATION_HEADER":
    "En omdirigering af et plugin-artefakt indeholdt ingen Location-header.",
  "error.reason.PLUGIN_ARTIFACT_REDIRECT_INCLUDED_INVALID_LOCATION_HEADER":
    "En omdirigering af et plugin-artefakt indeholdt en ugyldig Location-header.",
  "error.reason.PLUGIN_ARTIFACT_REDIRECT_INCLUDED_INVALID_LOCATION_URL":
    "En omdirigering af et plugin-artefakt indeholdt en ugyldig Location-URL.",
  "error.reason.PLUGIN_ARTIFACT_REDIRECT_LIMIT_EXCEEDED":
    "Download af plugin-artefaktet blev omdirigeret for mange gange.",
  "error.reason.PLUGIN_ARTIFACT_UNTRUSTED":
    "Plugin-artefaktet kunne ikke betros.",
  "error.reason.PLUGIN_BLOCKED_VERSION_SCRYER_SO_CANNOT_TESTED":
    "Dette plugin er blokeret på denne version af Scryer, så det kan ikke testes.",
  "error.reason.PLUGIN_BROTLI_DECOMPRESSION_NOT_COMPILED_INTO_TARGET":
    "Brotli-dekomprimering af plugins er ikke kompileret ind i dette mål.",
  "error.reason.PLUGIN_BUNDLED_PLUGIN":
    "Dette er et medfølgende plugin; afinstaller eventuelle downloadede tilsidesættelser, før du uploader et lokalt build.",
  "error.reason.PLUGIN_CANNOT_REVERT_BUILT_PLUGIN_NO_BUNDLED_DEFINITION_UNAVAILABLE":
    "Kan ikke vende tilbage til dette indbyggede plugin, fordi der ikke er nogen medfølgende definition tilgængelig.",
  "error.reason.PLUGIN_CANNOT_UNINSTALL_BUILT_PLUGINS":
    "Indbyggede plugins kan ikke afinstalleres; deaktiver dem i stedet.",
  "error.reason.PLUGIN_CATALOG_ARTIFACTS_MISSING":
    "Omdirigeringen af pluginkataloget indeholdt ingen artefakter.",
  "error.reason.PLUGIN_CATALOG_REDIRECT_CATALOG_VERSION_OUT_OF_RANGE":
    "catalog_version i en omdirigering af pluginkataloget skal være større end nul.",
  "error.reason.PLUGIN_CATALOG_REDIRECT_DID_NOT_YIELD_USABLE_CATALOG":
    "Omdirigeringen af pluginkataloget gav ikke et brugbart katalog.",
  "error.reason.PLUGIN_CATALOG_REDIRECT_JSON_INVALID":
    "Ugyldig JSON i omdirigering af pluginkataloget.",
  "error.reason.PLUGIN_CATALOG_REDIRECT_OUT_OF_RANGE":
    "Omdirigeringen af pluginkataloget skal indeholde mindst ét artefakt.",
  "error.reason.PLUGIN_CATALOG_REDIRECT_SCHEMA_UNSUPPORTED":
    "Omdirigeringen af pluginkataloget bruger et skema, der ikke understøttes.",
  "error.reason.PLUGIN_CATALOG_SCHEMA_UNSUPPORTED":
    "Pluginkataloget bruger et skema, der ikke understøttes.",
  "error.reason.PLUGIN_CATALOG_V3_JSON_INVALID":
    "Ugyldig JSON i pluginkatalog v3.",
  "error.reason.PLUGIN_CATALOG_VERSION_INVALID": "Katalogversionen er ugyldig.",
  "error.reason.PLUGIN_CATALOG_VERSION_OUT_OF_RANGE":
    "Pluginkatalogets version skal være større end nul.",
  "error.reason.PLUGIN_CHANGED_WHILE_RUNTIME_BEING_PREPARED":
    "Pluginnet blev ændret, mens dets runtime blev forberedt.",
  "error.reason.PLUGIN_CLIENT_CONFIG_JSON_INVALID":
    "Downloadklientens indstillinger er ugyldige.",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_APPROVED_TIER_INVALID":
    "Et fællesskabskatalogs godkendte niveau skal være verified_community.",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_MUST_PUBLISH_EXACTLY_ONE_PLUGIN":
    "En kilde i fællesskabskataloget skal udgive præcis ét plugin.",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_PUBLISHED_PLUGIN":
    "Kilden i fællesskabskataloget udgav et andet plugin end det, den blev godkendt til.",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_SIGNER_REPO_DOES_NOT_MATCH_APPROVED_REPO":
    "Signeringsrepositoriet for kilden i fællesskabskataloget passer ikke til det godkendte repository.",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_SOURCE_REPO_DOES_NOT_MATCH_APPROVED_REPO":
    "Kilderepositoriet for kilden i fællesskabskataloget passer ikke til det godkendte repository.",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_SUPPORT_TIER_DOES_NOT_MATCH_APPROVED_TIER":
    "Supportniveauet for kilden i fællesskabskataloget passer ikke til det godkendte niveau.",
  "error.reason.PLUGIN_COMMUNITY_RULE_PACK_PUBLISH_FORBIDDEN":
    "En kilde i fællesskabskataloget må ikke udgive regelpakker.",
  "error.reason.PLUGIN_COMMUNITY_SOURCE_ID_PLUGIN_CATALOG_DUPLICATED":
    "Pluginkataloget angiver det samme fællesskabskilde-id mere end én gang.",
  "error.reason.PLUGIN_COMMUNITY_SOURCE_NESTING_FORBIDDEN":
    "En kilde i fællesskabskataloget må ikke udgive indlejrede fællesskabskilder.",
  "error.reason.PLUGIN_COMMUNITY_SOURCE_SUPPORT_TIER_INVALID":
    "En fællesskabskildes supportniveau skal være verified_community.",
  "error.reason.PLUGIN_COMPONENT_DESCRIPTOR_DIFFERS_PERSISTED_METADATA":
    "Komponentbeskrivelsen afviger fra dens gemte metadata.",
  "error.reason.PLUGIN_COMPONENT_DESCRIPTOR_MISMATCH":
    "Den initialiserede komponentbeskrivelse afviger fra de indlejrede metadata.",
  "error.reason.PLUGIN_COMPONENT_REPLACEMENT_CHANGED_PLUGIN_IDENTITY":
    "Udskiftning af komponenten ændrede pluginnets identitet.",
  "error.reason.PLUGIN_COMPONENT_UPGRADE_BLOCKED":
    "Opgraderingen af pluginnet er blokeret af installerede komponenter.",
  "error.reason.PLUGIN_DECOMPRESSED_PAYLOAD_EXCEEDS_MAXIMUM_SIZE_BYTES":
    "Det dekomprimerede indhold overskrider sin maksimale størrelse.",
  "error.reason.PLUGIN_DECOMPRESSED_SIZE_LIMIT_EXCEEDS_PLATFORM_S_MAXIMUM_BUFFER_SIZE":
    "Grænsen for dekomprimeret størrelse overskrider denne platforms maksimale bufferstørrelse.",
  "error.reason.PLUGIN_DESCRIPTOR_ID_MISMATCH":
    "Det downloadede plugins beskrivelses-id passer ikke til registrets id.",
  "error.reason.PLUGIN_DIGEST_ALGORITHM_REQUIRED": "Digest-algoritmen mangler.",
  "error.reason.PLUGIN_DIGEST_MISMATCH":
    "Plugin-artefaktets blake3-digest passer ikke.",
  "error.reason.PLUGIN_DIGEST_STRING_INVALID": "Digest-strengen er ugyldig.",
  "error.reason.PLUGIN_DIGEST_VALUE_INVALID":
    "Digest-værdien skal være hexadecimal.",
  "error.reason.PLUGIN_DIGEST_VALUE_REQUIRED": "Digest-værdien mangler.",
  "error.reason.PLUGIN_DOES_NOT_INCLUDE_BLAKE3_DIGEST":
    "Plugin-artefaktet indeholder ingen blake3-digest.",
  "error.reason.PLUGIN_DOWNLOADED_PLUGIN_PLUGIN_TYPE_BUT_REGISTRY_EXPECTS":
    "Det downloadede plugins plugintype passer ikke til det, registret forventer.",
  "error.reason.PLUGIN_DOWNLOADED_PLUGIN_PROVIDER_TYPE_BUT_REGISTRY_EXPECTS":
    "Det downloadede plugins udbydertype passer ikke til det, registret forventer.",
  "error.reason.PLUGIN_DOWNLOADED_PLUGIN_SDK_VERSION_BUT_SELECTED_RELEASE":
    "Det downloadede plugins SDK-version passer ikke til den valgte udgivelse.",
  "error.reason.PLUGIN_DOWNLOADED_PLUGIN_VERSION_BUT_SELECTED_RELEASE":
    "Det downloadede plugins version passer ikke til den valgte udgivelse.",
  "error.reason.PLUGIN_FIELD_REQUIRED": "Et påkrævet felt er tomt.",
  "error.reason.PLUGIN_GITHUB_OWNER_REQUIRED": "GitHub-ejer mangler.",
  "error.reason.PLUGIN_GITHUB_REPOSITORY_INVALID":
    "GitHub-repositoriet skal angive ejer og repo.",
  "error.reason.PLUGIN_GITHUB_REPOSITORY_URL_INVALID":
    "Ugyldig URL til GitHub-repository.",
  "error.reason.PLUGIN_GITHUB_REPO_NAME_REQUIRED":
    "Navnet på GitHub-repoet mangler.",
  "error.reason.PLUGIN_ID_PLUGIN_CATALOG_DUPLICATED":
    "Pluginkataloget angiver det samme plugin-id mere end én gang.",
  "error.reason.PLUGIN_INDEXER_HOST_FORBIDDEN":
    "Indekserværten er ikke tilladt for denne instans.",
  "error.reason.PLUGIN_INSTALLED_PACK_VERSION_INVALID":
    "Ugyldig version af installeret pakke.",
  "error.reason.PLUGIN_INSTALLED_PLUGIN_SETTINGS_DESCRIPTOR_UNAVAILABLE":
    "Indstillingsbeskrivelsen for det installerede plugin er ikke tilgængelig.",
  "error.reason.PLUGIN_INSTALLED_VERSION_INVALID":
    "Den installerede version er ugyldig.",
  "error.reason.PLUGIN_INVALID_PERSISTED_DESCRIPTOR_JSON":
    "Pluginnets gemte beskrivelse er ugyldig.",
  "error.reason.PLUGIN_LIST_LINKED_ACCOUNT_REQUIRED":
    "Listeudbyderen læser kun et medlems egne lister og kræver det medlems tilknyttede konto.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_CATALOG_NOT_UTF_8":
    "Det manuelle pluginkatalog er ikke UTF-8.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_CATALOG_SOURCE_MISSING_GITHUB_REPO":
    "Kilden til det manuelle pluginkatalog mangler sit GitHub-repository.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_MISSING_SOURCE_REPO":
    "Det manuelle plugin mangler sit kilderepository.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_REPOSITORIES_INVALID":
    "Repositorier til manuelle plugins skal ligge på github.com.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_REPO_MUST_PUBLISH_EXACTLY_ONE_PLUGIN_ENTRY":
    "Et repository til et manuelt plugin skal udgive præcis én pluginpost.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_REPO_NO_SDK_COMPATIBLE_RELEASE":
    "Repositoriet til det manuelle plugin har ingen SDK-kompatibel udgivelse.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_REPO_PUBLISHED_PLUGIN_SOURCE_REPO":
    "Repositoriet til det manuelle plugin udgav et plugin fra et andet kilderepository.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_UPLOAD_FILE_NAME_REQUIRED":
    "Filnavn for upload af manuelt plugin er påkrævet.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_UPLOAD_INVALID":
    "Upload af manuelt plugin skal være en .wasm- eller .wasm.zst-fil.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_UPLOAD_PAYLOAD_INVALID":
    "Indholdet i upload af manuelt plugin er ikke gyldig base64.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_UPLOAD_REQUIRES_EXPLICIT_RISK_ACKNOWLEDGEMENT":
    "Upload af manuelt plugin kræver en udtrykkelig accept af risikoen.",
  "error.reason.PLUGIN_MISSING_PERSISTED_DESCRIPTOR_JSON":
    "Pluginnet mangler sin gemte beskrivelse.",
  "error.reason.PLUGIN_MISSING_PERSISTED_WASM_DIGEST_ALGORITHM":
    "Pluginnet mangler sin gemte WASM-digestalgoritme.",
  "error.reason.PLUGIN_MISSING_PERSISTED_WASM_DIGEST_VALUE":
    "Pluginnet mangler sin gemte WASM-digestværdi.",
  "error.reason.PLUGIN_MISSING_PERSISTED_WASM_PAYLOAD":
    "Pluginnet mangler sit gemte WASM-indhold.",
  "error.reason.PLUGIN_MISSING_USABLE_BLAKE3_DIGEST":
    "Plugin-artefaktet mangler en brugbar blake3-digest.",
  "error.reason.PLUGIN_MUST_USE_SUPPORTED_ALGORITHM_HEX_DIGEST":
    "En digest skal bruge et understøttet <algorithm>:<hex>-format.",
  "error.reason.PLUGIN_NETWORK_ENDPOINT_RESOLUTION_FAILED":
    "Indekserens konfigurerede endepunkter kunne ikke slås op.",
  "error.reason.PLUGIN_NEWZNAB_PROFILE_INVALID":
    "Den valgte Newznab-udbyderprofil er ugyldig.",
  "error.reason.PLUGIN_NOT_AVAILABLE_PLUGIN_CATALOG_NOT_FOUND":
    "Dette plugin er ikke tilgængeligt i pluginkataloget.",
  "error.reason.PLUGIN_NO_LONGER_HOST_COMPATIBLE_RELEASE_SCRYER_VERSION":
    "Pluginnet har ikke længere en udgivelse, der er kompatibel med denne Scryer-version.",
  "error.reason.PLUGIN_NO_LONGER_INSTALLED_NOT_FOUND":
    "Dette plugin er ikke længere installeret.",
  "error.reason.PLUGIN_OFFICIAL_NZBGEEK_PLUGIN_NOT_AVAILABLE_BUILTIN_MIGRATION_NOT_FOUND":
    "Det officielle NZBgeek-plugin er ikke tilgængeligt til migreringen fra den indbyggede indekser.",
  "error.reason.PLUGIN_PAYLOAD_EXCEEDS_MAXIMUM_SIZE_BYTES":
    "Indholdet overskrider sin maksimale størrelse.",
  "error.reason.PLUGIN_PAYLOAD_TOO_LARGE_VALIDATE_DECOMPRESSED_SIZE":
    "Indholdet er for stort til at validere dets dekomprimerede størrelse.",
  "error.reason.PLUGIN_PROVIDER_TYPE_RESERVED_FIRST_PARTY_CODE":
    "Denne udbydertype er forbeholdt førstepartskode.",
  "error.reason.PLUGIN_PROXY_CONFIGURATION_NOT_FOUND":
    "Proxykonfigurationen blev ikke fundet.",
  "error.reason.PLUGIN_PROXY_DISABLED_DOWNLOAD_CLIENT":
    "Proxy er deaktiveret for denne downloadklient.",
  "error.reason.PLUGIN_RELEASE_ARTIFACT_BYTES_OUT_OF_RANGE":
    "Størrelsen på et artefakt i en pluginudgivelse skal være større end nul.",
  "error.reason.PLUGIN_RELEASE_ARTIFACT_INVALID":
    "Et artefakt i en pluginudgivelse skal indeholde wasm_digests.",
  "error.reason.PLUGIN_RELEASE_DUPLICATE_ARTIFACT_VARIANT_ENCODING_ROWS":
    "En pluginudgivelse har dublerede rækker for artefaktvariant og kodning.",
  "error.reason.PLUGIN_RELEASE_INVALID_MAX_SCRYER_VERSION":
    "En pluginudgivelse har en ugyldig max_scryer_version.",
  "error.reason.PLUGIN_RELEASE_INVALID_MIN_SCRYER_VERSION":
    "En pluginudgivelse har en ugyldig min_scryer_version.",
  "error.reason.PLUGIN_RELEASE_MIN_SCRYER_VERSION_GREATER_MAX_SCRYER_VERSION":
    "En pluginudgivelse har en min_scryer_version, der er større end dens max_scryer_version.",
  "error.reason.PLUGIN_RELEASE_OUT_OF_RANGE":
    "En udgivelse skal indeholde mindst ét artefakt.",
  "error.reason.PLUGIN_RELEASE_VERSION_INVALID":
    "Pluginudgivelsens version er ugyldig.",
  "error.reason.PLUGIN_RELEASE_VERSION_PLUGIN_DUPLICATED":
    "Et plugin angiver den samme udgivelsesversion mere end én gang.",
  "error.reason.PLUGIN_REQUESTS_HOST_PROCESS_CAPABILITY_WHICH_RESERVED_OFFICIAL_PLUGINS":
    "Pluginnet anmoder om host-process-funktionen, som er forbeholdt officielle plugins.",
  "error.reason.PLUGIN_REQUIRED_PLUGIN_SETTING_REQUIRED":
    "En påkrævet plugin-indstilling mangler.",
  "error.reason.PLUGIN_RESOURCE_NOT_FOUND": "Dette plugin er ikke installeret.",
  "error.reason.PLUGIN_RULE_PACK_CATALOG_CHANGED_DURING_DOWNLOAD":
    "Regelpakkekataloget blev ændret under download.",
  "error.reason.PLUGIN_RULE_PACK_CONTAINS_DUPLICATE_RULE_ID":
    "Regelpakken indeholder et dubleret regel-id.",
  "error.reason.PLUGIN_RULE_PACK_CONTAINS_NO_RULES":
    "Regelpakken indeholder ingen regler.",
  "error.reason.PLUGIN_RULE_PACK_CONTAINS_RULE_REQUIRED_FIELDS_MISSING":
    "Regelpakken indeholder en regel, der mangler påkrævede felter.",
  "error.reason.PLUGIN_RULE_PACK_DOES_NOT_MATCH_CATALOG_ID_VERSION":
    "Regelpakken passer ikke til katalogets id og version.",
  "error.reason.PLUGIN_RULE_PACK_EMPTY":
    "Regelpakken har et tomt påkrævet felt.",
  "error.reason.PLUGIN_RULE_PACK_ID_PLUGIN_CATALOG_DUPLICATED":
    "Pluginkataloget angiver det samme regelpakke-id mere end én gang.",
  "error.reason.PLUGIN_RULE_PACK_INVALID_MIN_SCRYER_VERSION":
    "En regelpakke har en ugyldig min_scryer_version.",
  "error.reason.PLUGIN_RULE_PACK_NOT_FOUND": "Regelpakken blev ikke fundet.",
  "error.reason.PLUGIN_RULE_PACK_NO_COMPATIBLE_ARTIFACT":
    "Regelpakken har intet kompatibelt artefakt.",
  "error.reason.PLUGIN_RULE_PACK_RELEASE_INVALID":
    "En regelpakkeudgivelse skal indeholde rule_pack_digests.",
  "error.reason.PLUGIN_RULE_PACK_RELEASE_VERSION_DUPLICATED":
    "En regelpakke angiver den samme udgivelsesversion mere end én gang.",
  "error.reason.PLUGIN_RULE_PACK_SELECTED_ARTIFACT_UNSUPPORTED_ENCODING":
    "Regelpakkens valgte artefakt har en kodning, der ikke understøttes.",
  "error.reason.PLUGIN_RULE_PACK_USES_UNSUPPORTED_SCHEMA_VERSION":
    "Regelpakken bruger en skemaversion, der ikke understøttes.",
  "error.reason.PLUGIN_SDK_CONSTRAINT_PLUGIN_INVALID":
    "Et plugin har en ugyldig sdk_constraint.",
  "error.reason.PLUGIN_SELECTED_ARTIFACT_BYTES_MISMATCH":
    "Pluginnets valgte artefakt har ikke den størrelse, kataloget angiver.",
  "error.reason.PLUGIN_SELECTED_ARTIFACT_TOO_LARGE_VALIDATE_BYTES":
    "Pluginnets valgte artefakt er for stort til at blive valideret.",
  "error.reason.PLUGIN_SELECTED_ARTIFACT_UNSUPPORTED_ENCODING":
    "Pluginnets valgte artefakt har en kodning, der ikke understøttes.",
  "error.reason.PLUGIN_SETTING_UNKNOWN": "Ukendt plugin-indstilling.",
  "error.reason.PLUGIN_SETTING_VALUE_INVALID":
    "Ugyldig værdi for plugin-indstilling.",
  "error.reason.PLUGIN_SIGNATURE_VERIFICATION_NOT_COMPILED_INTO_TARGET":
    "Verificering af pluginsignaturer er ikke kompileret ind i dette mål.",
  "error.reason.PLUGIN_SIGNER_REPO_DOES_NOT_MATCH_SOURCE_REPO":
    "Pluginnets signeringsrepository passer ikke til dets kilderepository.",
  "error.reason.PLUGIN_SUBTITLE_CONFIG_NOT_OBJECT":
    "Undertekstudbyderens indstillinger skal være et JSON-objekt.",
  "error.reason.PLUGIN_SUBTITLE_HOST_BINDING_REQUIRED":
    "Undertekstudbyderen mangler en påkrævet værtsbinding.",
  "error.reason.PLUGIN_SUBTITLE_INPUT_FILENAME_REQUIRED":
    "Undertekstinputtets sti skal angive en fil.",
  "error.reason.PLUGIN_SUBTITLE_INPUT_TOO_LARGE":
    "Undertekstinputtet overskrider størrelsesgrænsen.",
  "error.reason.PLUGIN_SUBTITLE_INPUT_TOO_LONG":
    "Undertekstinputtet overskrider varighedsgrænsen.",
  "error.reason.PLUGIN_SUBTITLE_SYNC_FILENAME_REQUIRED":
    "Stien til undertekstsynkronisering skal angive en fil.",
  "error.reason.PLUGIN_SUBTITLE_SYNC_OUTPUT_NOT_FILE":
    "Output fra pluginnet til undertekstsynkronisering er ikke en almindelig fil.",
  "error.reason.PLUGIN_SUBTITLE_SYNC_OUTPUT_OUTSIDE_DIRECTORY":
    "Output fra pluginnet til undertekstsynkronisering går uden for outputmappen.",
  "error.reason.PLUGIN_SUBTITLE_SYNC_OUTPUT_PATH_MISMATCH":
    "Pluginnet til undertekstsynkronisering returnerede en uventet outputsti.",
  "error.reason.PLUGIN_SUBTITLE_SYNC_OUTPUT_TOO_LARGE":
    "Outputtet fra undertekstsynkronisering overskrider størrelsesgrænsen.",
  "error.reason.PLUGIN_TEST_CONNECTION_UNSUPPORTED":
    "Forbindelsestest understøttes ikke for denne klienttype.",
  "error.reason.PLUGIN_TYPE_BUILT_PREPARATION_UNSUPPORTED":
    "Denne plugintype understøttes ikke til indbygget forberedelse.",
  "error.reason.PLUGIN_TYPE_BUILT_RESTORE_UNSUPPORTED":
    "Denne plugintype understøttes ikke til indbygget gendannelse.",
  "error.reason.PLUGIN_TYPE_RUNTIME_REMOVAL_UNSUPPORTED":
    "Denne plugintype understøttes ikke til fjernelse under kørsel.",
  "error.reason.PLUGIN_TYPE_RUNTIME_UPSERT_UNSUPPORTED":
    "Denne plugintype understøttes ikke til installation eller opdatering under kørsel.",
  "error.reason.PLUGIN_URL_INVALID":
    "URL'en er ugyldig; den skal bruge http eller https.",
  "error.reason.PLUGIN_USES_UNSUPPORTED_DIGEST_ALGORITHM":
    "Digesten bruger en algoritme, der ikke understøttes.",
  "error.reason.PLUGIN_WASM_ARTIFACT_TOO_LARGE":
    "Pluginnets WASM-artefakt er større end grænsen på 128 MiB.",
  "error.reason.PLUGIN_ZSTD_COMPRESSION_NOT_COMPILED_INTO_TARGET":
    "Zstd-komprimering af plugins er ikke kompileret ind i dette mål.",
  "error.reason.PLUGIN_ZSTD_DECOMPRESSION_NOT_COMPILED_INTO_TARGET":
    "Zstd-dekomprimering af plugins er ikke kompileret ind i dette mål.",
  "error.reason.PORTS_ARTIFACT_DOWNLOAD_UNSUPPORTED":
    "Download af artefakter understøttes ikke af denne klient.",
  "error.reason.PORTS_CACHED_JPEG_ENCODING_UNAVAILABLE":
    "JPEG-kodning til cache er ikke tilgængelig.",
  "error.reason.PORTS_CATEGORY_OUT_OF_RANGE":
    "Kategorien må højst være på 255 bytes uden kontroltegn.",
  "error.reason.PORTS_CLIENT_ROUTING_DISCOVERY_UNSUPPORTED":
    "Søgning efter klientruter understøttes ikke.",
  "error.reason.PORTS_DISC_TITLE_SELECTION_UNSUPPORTED_ANALYZER":
    "Valg af disktitel understøttes ikke af denne analysator.",
  "error.reason.PORTS_INDEXER_CONFIGURATION_NOT_FOUND":
    "Indekserkonfigurationen blev ikke fundet.",
  "error.reason.PORTS_INDEXER_SETTINGS_CHANGED_DURING_VALIDATION":
    "Indekserindstillingerne blev ændret under valideringen; genindlæs, og prøv igen.",
  "error.reason.PORTS_MULTIPLE_TITLES_FOUND_SLUG_LOOKUP":
    "Der blev fundet flere titler ved opslag på slug.",
  "error.reason.PORTS_SELECT_DOWNLOAD_CLIENT": "Vælg en downloadklient.",
  "error.reason.PORTS_STRUCTURAL_DIAGNOSTICS_UNSUPPORTED_ANALYZER":
    "Strukturel diagnosticering understøttes ikke af denne analysator.",
  "error.reason.QUALITY_FILE_NOT_FOUND": "Den valgte fil blev ikke fundet.",
  "error.reason.QUALITY_FILE_SCORE_EVALUATION_FAILED":
    "Evalueringen af filens point mislykkedes; den forrige evaluering er bevaret.",
  "error.reason.QUALITY_FILE_SCORING_INPUTS_CHANGED":
    "Input til filens pointgivning er ændret; opdater igen.",
  "error.reason.QUALITY_MEDIA_FILE_NOT_FOUND": "Mediefilen blev ikke fundet.",
  "error.reason.QUALITY_MEDIA_TITLE_NOT_FOUND": "Medietitlen blev ikke fundet.",
  "error.reason.QUALITY_SCORE_REFRESH_BELONGS_ANOTHER_USER":
    "Opdateringen af point tilhører en anden bruger.",
  "error.reason.QUALITY_SCORE_REFRESH_QUEUE_FULL":
    "Køen til opdatering af point er fuld.",
  "error.reason.QUALITY_SCORE_REFRESH_USER_NO_LONGER_EXISTS":
    "Brugeren bag opdateringen af point findes ikke længere.",
  "error.reason.QUALITY_SEASON_NOT_FOUND": "Den valgte sæson blev ikke fundet.",
  "error.reason.QUALITY_SELECT_BETWEEN_1_1000_FILES_SEASONS_TITLES":
    "Vælg mellem 1 og 1000 filer, sæsoner eller titler.",
  "error.reason.QUALITY_TITLE_NOT_FOUND": "Den valgte titel blev ikke fundet.",
  "error.reason.RELEASE_TOKEN_EXPIRED":
    "Søgeresultaterne er udløbet. Søg igen.",
  "error.reason.RELEASE_TOKEN_INVALID":
    "Valget af udgivelse kunne ikke verificeres. Søg igen.",
  "error.reason.REQUEST_RULE_ENGINE_BUILD_FAILED":
    "Kunne ikke bygge regelmotoren for anmodninger.",
  "error.reason.REQUEST_RULE_FIELD_REQUIRED": "Et påkrævet felt er tomt.",
  "error.reason.REQUEST_RULE_LEASE_OUT_OF_RANGE":
    "En lejeaftale skal være fra 1 til 3650 dage (ti år) eller for altid.",
  "error.reason.REQUEST_RULE_LIBRARY_FACET_MISMATCH":
    "Bibliotekets facet passer ikke til den anmodede medieres facet.",
  "error.reason.REQUEST_RULE_LIBRARY_NOT_FOUND":
    "Biblioteket blev ikke fundet.",
  "error.reason.REQUEST_RULE_DECISION_READ_FORBIDDEN":
    "Du må ikke læse denne anmodnings afgørelse.",
  "error.reason.REQUEST_RULE_MEDIA_REQUESTS_INVALID":
    "Medieanmodninger skal indeholde eksterne SMG-id'er.",
  "error.reason.REQUEST_RULE_MEDIA_REQUEST_ID_REQUIRED":
    "Medieanmodningens id er påkrævet.",
  "error.reason.REQUEST_RULE_MEDIA_REQUEST_NOT_FOUND":
    "Medieanmodningen blev ikke fundet.",
  "error.reason.REQUEST_RULE_PERSON_TARGETING_PERMISSION_REQUIRED":
    "Denne regel læser oplysninger om bestemte personer, så det kræver tilladelse til at administrere tilladelser at gemme den. Bed en administrator om at gemme den, eller omskriv reglen uden disse oplysninger.",
  "error.reason.REQUEST_RULE_TAG_LIMIT_EXCEEDED":
    "En anmodning må højst have 16 mærker.",
  "error.reason.REQUEST_RULE_RULE_EVALUATION_FAILED":
    "Evaluering af reglen mislykkedes.",
  "error.reason.REQUEST_RULE_COMPILE_FAILED": "Reglen kunne ikke kompileres.",
  "error.reason.REQUEST_RULE_RULE_VALIDATION_FAILED":
    "Validering af reglen mislykkedes.",
  "error.reason.REQUEST_RULE_SAMPLE_LIBRARY_NOT_FOUND":
    "Eksempelbiblioteket blev ikke fundet.",
  "error.reason.REQUEST_RULE_SAMPLE_REQUESTER_NOT_FOUND":
    "Eksempelanmoderen blev ikke fundet.",
  "error.reason.REQUEST_RULE_SET_NOT_FOUND":
    "Regelsættet for anmodninger blev ikke fundet.",
  "error.reason.REQUEST_RULE_TAG_TOO_LONG":
    "Et mærke må højst være på 64 tegn.",
  "error.reason.REQUEST_RULE_TAG_CONTAINS_UNSUPPORTED_CHARACTER":
    "Et mærke indeholder et tegn, der ikke understøttes; brug bogstaver, cifre, '.', '_', '-' eller mellemrum.",
  "error.reason.REQUEST_RULE_TAG_REQUIRED": "Mærket må ikke være tomt.",
  "error.reason.REQUEST_RULE_TAG_USES_RESERVED_PREFIX":
    "Et mærke må ikke starte med det reserverede præfiks 'scryer:'.",
  "error.reason.RULE_AUTOMATIC_RULE_PACK_UPDATES_REQUIRE_STABLE_PATCH_INSTALLED_MAJOR_MINOR":
    "Automatiske opdateringer af regelpakker kræver en stabil patch på den installerede major/minor.",
  "error.reason.RULE_BUNDLED_RULE_PACK_INSTALLATION_CONFLICTED_ANOTHER_CHANGE":
    "Installationen af den medfølgende regelpakke kom i konflikt med en anden ændring.",
  "error.reason.RULE_BUNDLED_TRASH_PACK_CONTAINS_NO_TEMPLATES":
    "Den medfølgende TRaSH-pakke indeholder ingen skabeloner.",
  "error.reason.RULE_BUNDLED_TRASH_PACK_INVALID":
    "Ugyldig medfølgende TRaSH-pakke.",
  "error.reason.RULE_BUNDLED_TRASH_PACK_UNSUPPORTED_IDENTITY_SCHEMA":
    "Den medfølgende TRaSH-pakke har en identitet eller et skema, der ikke understøttes.",
  "error.reason.RULE_CANNOT_ADOPT_DUPLICATE_LEGACY_LOCALE_RULES":
    "Kan ikke overtage dublerede ældre sprogregler for denne skabelon.",
  "error.reason.RULE_COPYING_TRACKED_RULE_REQUIRES_DISABLING_SOURCE":
    "Kopiering af en sporet regel kræver, at dens kilde deaktiveres.",
  "error.reason.RULE_COPY_DISABLES_SOURCE_REQUIRES_COPY_SOURCE_RULE_SET":
    "At slå den oprindelige regel fra kræver en regel at kopiere fra.",
  "error.reason.RULE_ENABLED_TEMPLATES_INVALID":
    "Aktiverede skabeloner skal være unikke medlemmer af den valgte pakke.",
  "error.reason.RULE_EPISODE_CANNOT_SELECTED_WHEN_TESTING_MOVIE_RULE":
    "Der kan ikke vælges et afsnit, når en filmregel testes.",
  "error.reason.RULE_EPISODE_DOES_NOT_BELONG_TITLE":
    "Afsnittet hører ikke til denne titel.",
  "error.reason.RULE_EPISODE_NOT_FOUND": "Afsnittet blev ikke fundet.",
  "error.reason.RULE_EPISODE_REQUIRED_WHEN_TESTING_SERIES_ANIME_RULE":
    "Et afsnit er påkrævet, når en serie- eller animeregel testes.",
  "error.reason.RULE_FAILED_BUILD_RULES_ENGINE":
    "Kunne ikke bygge regelmotoren.",
  "error.reason.RULE_INDEXER_LANGUAGES_TOO_LARGE_SCORING_PREVIEW":
    "Indekserens sprog er for store til en forhåndsvisning af point.",
  "error.reason.RULE_INPUT_RETIRED": "Reglen bruger et udfaset inputfelt.",
  "error.reason.RULE_MANAGED_CONVENIENCE_SETTING":
    "Denne regel administreres af en bekvemmelighedsindstilling. Ændr indstillingen i stedet for at redigere reglen direkte.",
  "error.reason.RULE_MANAGED_LOCALE_FILTER_FORBIDDEN":
    "Administrerede sprogpakker fra TRaSH Guides bruger deres foruddefinerede sprogpolitik og kan ikke filtreres.",
  "error.reason.RULE_MANAGED_TRACKED_RULES_INVALID":
    "Administrerede eller sporede regler skal kopieres, før de redigeres.",
  "error.reason.RULE_MEDIA_FILE_DOES_NOT_COVER_EPISODE":
    "Mediefilen dækker ikke dette afsnit.",
  "error.reason.RULE_MEDIA_FILE_NOT_FOUND":
    "Denne mediefil blev ikke fundet på titlen.",
  "error.reason.RULE_ONLY_ONE_ENABLED_RULE_MAY_USE_EXCLUSIVE_GROUP":
    "Kun én aktiveret regel må bruge en eksklusiv gruppe.",
  "error.reason.RULE_PACK_ALREADY_INSTALLED":
    "Denne regelpakke er allerede installeret.",
  "error.reason.RULE_PACK_FACET_INVALID": "Regelpakkens facet er ugyldig.",
  "error.reason.RULE_PACK_INSTALLATION_CONFLICTED_ANOTHER_CHANGE":
    "Installationen af regelpakken kom i konflikt med en anden ændring.",
  "error.reason.RULE_PACK_PRIORITY_TEMPLATE_ID_DUPLICATED":
    "Dubleret prioritetsskabelon-id i regelpakken.",
  "error.reason.RULE_PACK_SETTINGS_REFERENCE_UNKNOWN_REMOVED_TEMPLATE":
    "Regelpakkens indstillinger henviser til en ukendt eller fjernet skabelon.",
  "error.reason.RULE_PACK_TEMPLATE_ID_DUPLICATED":
    "Dubleret skabelon-id i regelpakken.",
  "error.reason.RULE_PACK_UPDATE_INVALID":
    "En opdatering af regelpakken skal være en nyere version.",
  "error.reason.RULE_PACK_UP_TO_DATE": "Regelpakken er allerede opdateret.",
  "error.reason.RULE_PACK_VERSION_DIGEST_DID_NOT_MATCH_VERIFIED_CATALOG_RELEASE":
    "Regelpakkens version eller digest passede ikke til den verificerede katalogudgivelse.",
  "error.reason.RULE_PREVIEW_CANNOT_EDIT_COPY_RULE_SAME_TIME":
    "En forhåndsvisning kan ikke redigere og kopiere en regel på samme tid.",
  "error.reason.RULE_PREVIEW_REQUIRES_EITHER_DRAFT_SAVED_RULE_SET":
    "En forhåndsvisning kræver enten en kladde eller et gemt regelsæt.",
  "error.reason.RULE_PUBLISHED_INVALID":
    "Udgivelsestidspunktet skal være et RFC 2822- eller RFC 3339-tidsstempel.",
  "error.reason.RULE_RELEASE_NAME_TOO_LARGE_SCORING_PREVIEW":
    "Udgivelsesnavnet er for stort til en forhåndsvisning af point.",
  "error.reason.RULE_RULES_PACK_CANNOT_COPIED":
    "Regler fra denne pakke kan ikke kopieres.",
  "error.reason.RULE_SET_FIELD_REQUIRED":
    "Mindst ét felt for regelsættet skal angives.",
  "error.reason.RULE_SET_NOT_FOUND": "Regelsættet blev ikke fundet.",
  "error.reason.RULE_SET_NOT_TRACKED_RULE_PACK":
    "Regelsættet spores ikke af en regelpakke.",
  "error.reason.RULE_SIZE_BYTES_CANNOT_NEGATIVE":
    "Størrelsen i bytes kan ikke være negativ.",
  "error.reason.RULE_SOURCE_INVALID": "Reglens kilde er ugyldig.",
  "error.reason.RULE_SOURCE_USES_RETIRED_FIELDS":
    "Reglens kilde bruger udfasede felter.",
  "error.reason.RULE_STORED_MEDIA_FILE_SCORED_OWN_SIZE_LISTING_FACTS":
    "En gemt mediefil får point ud fra sin egen størrelse og sine egne listeoplysninger; input til størrelse og liste gælder kun for et udgivelsesnavn.",
  "error.reason.RULE_TAG_FILTER_ONLY_APPLIES_MANAGED_RULE_SETS":
    "Et mærkefilter gælder kun for administrerede regelsæt.",
  "error.reason.RULE_TARGETS_PERSON":
    "Anmodningsregler kan ikke målrettes mod en person.",
  "error.reason.RULE_TESTING_SAVED_RULE_CANNOT_INCLUDE_DRAFT_EDIT_COPY_CONTEXT":
    "Test af en gemt regel kan ikke omfatte en kontekst med kladde, redigering eller kopi.",
  "error.reason.RULE_TEST_EITHER_RELEASE_NAME_STORED_MEDIA_FILE_NOT_BOTH":
    "Test enten et udgivelsesnavn eller en gemt mediefil, ikke begge.",
  "error.reason.RULE_TITLE_EITHER_RELEASE_NAME_STORED_MEDIA_FILE_REQUIRED":
    "Titel og enten et udgivelsesnavn eller en gemt mediefil er påkrævet.",
  "error.reason.RULE_TITLE_REQUIRED": "En titel er påkrævet.",
  "error.reason.RULE_TRACKED_COMMUNITY_PACK":
    "Denne regel spores af en fællesskabspakke. Ændr dens indstillinger gennem den sporede pakke, så ændringer i medlemskab forbliver atomare, eller kopier den for at tilpasse dens indhold.",
  "error.reason.RULE_TRACKED_RULE_PACK_AUTOMATIC_UPDATES_DISABLED":
    "Automatiske opdateringer af den sporede regelpakke er deaktiveret.",
  "error.reason.RULE_TRACKED_RULE_PACK_CHANGED":
    "Den sporede regelpakke er ændret; genindlæs, og prøv igen.",
  "error.reason.RULE_TRACKED_RULE_PACK_NOT_FOUND":
    "Den sporede regelpakke blev ikke fundet.",
  "error.reason.RULE_TRACKED_RULE_REQUIRED": "En sporet regel mangler.",
  "error.reason.RULE_VALIDATION_ERROR": "Fejl i validering af regel.",
  "error.reason.RULE_VALIDATION_FAILED": "Validering af reglen mislykkedes.",
  "error.reason.RULE_VERSION_INVALID":
    "Versionen er ikke en gyldig semantisk version.",
  "error.reason.RULE_VOTES_CANNOT_NEGATIVE": "Stemmer kan ikke være negative.",
  "error.reason.SCRIPTS_SCHEDULE_INVALID": "Scriptets tidsplan er ugyldig.",
  "error.reason.STANDBY_NOT_FOUND": "Denne gemte kandidat findes ikke længere.",
  "error.reason.STANDBY_NOT_AVAILABLE":
    "Denne gemte kandidat er ikke længere tilgængelig. Opdater listen, og prøv igen.",
  "error.reason.STANDBY_NOT_QUEUEABLE":
    "Den gemte udgivelse kunne ikke sættes i kø. Den er stadig tilgængelig, så du kan prøve igen.",
  "error.reason.STANDBY_RELEASE_BLOCKLISTED":
    "Denne udgivelse er på titlens blokeringsliste. Fjern den fra blokeringslisten for at sætte den i kø.",
  "error.reason.STANDBY_ALREADY_ACTIVE":
    "Denne udgivelse er allerede i downloadkøen.",
  "error.reason.STANDBY_TITLE_BUSY":
    "En anden søgning eller køhandling for denne titel er i gang. Prøv igen, når den er færdig.",
  "error.reason.SECURITY_ACCOUNT_NO_PASSWORD_SET":
    "Kontoen har ingen adgangskode.",
  "error.reason.SECURITY_ACTOR_CAPABILITY_CLAIM_UNKNOWN":
    "Ukendt krav om aktørfunktion.",
  "error.reason.SECURITY_ADMIN_DISABLED_SCRYER_DISABLE_DEFAULT_ADMIN":
    "Admin er deaktiveret af SCRYER_DISABLE_DEFAULT_ADMIN; fjern den indstilling, og genstart, før du bruger standardadministratoren.",
  "error.reason.SECURITY_ADMIN_PASSWORD_REQUIRED":
    "Adgangskode til admin er påkrævet.",
  "error.reason.SECURITY_ADMIN_RESET_PASSWORD_REQUIRED":
    "SCRYER_ADMIN_PASSWORD_RESET kræver SCRYER_ADMIN_PASSWORD eller SCRYER_ADMIN_PASSWORD_FILE.",
  "error.reason.SECURITY_ADMIN_USERNAME_REQUIRED":
    "Brugernavn til admin er påkrævet.",
  "error.reason.SECURITY_ALTERNATIVE_LOCAL_ADMIN_REQUIRED":
    "SCRYER_DISABLE_DEFAULT_ADMIN kræver en anden aktiveret lokal fuld administrator med en brugbar adgangskode.",
  "error.reason.SECURITY_ANONYMOUS_RESERVED_AUTHLESS_AUDIT_ATTRIBUTION":
    "Anonymous er reserveret til tilskrivning i revisionsloggen uden godkendelse.",
  "error.reason.SECURITY_AUTHENTICATION_SESSION_INVALIDATED":
    "Godkendelsessessionen blev ugyldiggjort.",
  "error.reason.SECURITY_BACKUP_BUNDLE_ENCRYPTED_REQUIRES_PASSWORD":
    "Denne sikkerhedskopi er krypteret og kræver en adgangskode.",
  "error.reason.SECURITY_BACKUP_BUNDLE_ENTRY_TYPE_UNSUPPORTED":
    "Denne sikkerhedskopi indeholder andet end filer og mapper, så den kan ikke gendannes.",
  "error.reason.SECURITY_BACKUP_BUNDLE_INVALID": "Sikkerhedskopien er ugyldig.",
  "error.reason.SECURITY_BACKUP_BUNDLE_NOT_FOUND":
    "Sikkerhedskopien blev ikke fundet.",
  "error.reason.SECURITY_BACKUP_BUNDLE_SCRATCH_SPACE_LOW":
    "Der er ikke nok ledig diskplads til at pakke denne sikkerhedskopi ud til gendannelse.",
  "error.reason.SECURITY_BACKUP_BUNDLE_STILL_BEING_CREATED":
    "Sikkerhedskopien er stadig ved at blive oprettet.",
  "error.reason.SECURITY_BACKUP_BUNDLE_TABLE_SET_DOES_NOT_MATCH_CURRENT_RESTORE_CATALOG":
    "Sikkerhedskopiens tabeller passer ikke til det, denne version af Scryer kan gendanne.",
  "error.reason.SECURITY_BACKUP_BUNDLE_TOO_MANY_ENTRIES":
    "Denne sikkerhedskopi indeholder flere poster, end en Scryer-sikkerhedskopi har, så den kan ikke gendannes.",
  "error.reason.SECURITY_BACKUP_CHECKSUM_MANIFEST_INCOMPLETE":
    "Sikkerhedskopiens kontrolsumsmanifest er ufuldstændigt.",
  "error.reason.SECURITY_BACKUP_CHECKSUM_MISMATCH":
    "En kontrolsum i sikkerhedskopien passer ikke.",
  "error.reason.SECURITY_BACKUP_CREATION_FAILED":
    "Sikkerhedskopien kunne ikke oprettes.",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_SUBJECT_UNKNOWN":
    "Ukendt subjekt for download af sikkerhedskopi.",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_TOKEN_FILENAME_DOES_NOT_MATCH_REQUEST":
    "Filnavnet i tokenet til download af sikkerhedskopi passer ikke til anmodningen.",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_TOKEN_INVALID":
    "Ugyldigt token til download af sikkerhedskopi.",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_TOKEN_KIND_INVALID":
    "Ugyldig type token til download af sikkerhedskopi.",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_TOKEN_SUBJECT_DOES_NOT_MATCH_ACTOR":
    "Subjektet i tokenet til download af sikkerhedskopi passer ikke til aktøren.",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_TOKEN_SUBJECT_EMPTY":
    "Subjektet i tokenet til download af sikkerhedskopi er tomt.",
  "error.reason.SECURITY_BACKUP_ENCRYPTION_METADATA_INVALID":
    "Sikkerhedskopiens krypteringsmetadata er ugyldige.",
  "error.reason.SECURITY_BACKUP_EXPORT_REQUIRES_CONFIGURED_ENCRYPTION_MASTER_KEY":
    "Eksport af sikkerhedskopi kræver en konfigureret krypteringshovednøgle.",
  "error.reason.SECURITY_BACKUP_EXPORT_REQUIRES_NON_EMPTY_PASSWORD":
    "Eksport af sikkerhedskopi kræver en adgangskode, der ikke er tom.",
  "error.reason.SECURITY_BACKUP_FILENAME_INVALID":
    "Ugyldigt filnavn for sikkerhedskopi.",
  "error.reason.SECURITY_BACKUP_FORMAT_VERSION_UNSUPPORTED":
    "Denne formatversion for sikkerhedskopier understøttes ikke.",
  "error.reason.SECURITY_BACKUP_MANIFEST_INVALID":
    "Sikkerhedskopiens manifest er ugyldigt.",
  "error.reason.SECURITY_BACKUP_MANIFEST_MISSING":
    "Sikkerhedskopiens manifest mangler.",
  "error.reason.SECURITY_BACKUP_METADATA_NOT_FOUND":
    "Sikkerhedskopiens metadata blev ikke fundet.",
  "error.reason.SECURITY_BACKUP_PART_PATH_ESCAPES_BUNDLE_ROOT":
    "Stien til en del af sikkerhedskopien går uden for pakkens rodmappe.",
  "error.reason.SECURITY_BACKUP_PART_PATH_INVALID":
    "Stien til en del af sikkerhedskopien skal være en almindelig fil.",
  "error.reason.SECURITY_BACKUP_PART_PATH_UNREADABLE":
    "Stien til en del af sikkerhedskopien kan ikke læses.",
  "error.reason.SECURITY_BACKUP_PASSWORD_REQUIRED_FULL_BACKUPS":
    "Adgangskode til sikkerhedskopi er påkrævet for fulde sikkerhedskopier.",
  "error.reason.SECURITY_BACKUP_SECRETS_PAYLOAD_INVALID":
    "Sikkerhedskopiens hemmelige data er ugyldige.",
  "error.reason.SECURITY_BACKUP_SECRETS_PAYLOAD_MISSING":
    "Sikkerhedskopiens hemmelige data mangler.",
  "error.reason.SECURITY_BOOTSTRAP_ADMINISTRATOR_NO_USABLE_CREDENTIALS":
    "Opstartsadministratoren har ingen brugbare loginoplysninger.",
  "error.reason.SECURITY_BOOTSTRAP_ADMIN_PASSWORD_REQUIRED":
    "En ny opstartsadministrator kræver SCRYER_ADMIN_PASSWORD eller SCRYER_ADMIN_PASSWORD_FILE.",
  "error.reason.SECURITY_CANNOT_CHANGE_LOGIN_STATUS_CURRENT_USER":
    "Kan ikke ændre loginstatus for den aktuelle bruger.",
  "error.reason.SECURITY_CANNOT_CREATE_ADMIN_WHILE_SCRYER_DISABLE_DEFAULT_ADMIN_TRUE":
    "Kan ikke oprette admin, mens SCRYER_DISABLE_DEFAULT_ADMIN er true.",
  "error.reason.SECURITY_CANNOT_DELETE_CURRENT_USER":
    "Kan ikke slette den aktuelle bruger.",
  "error.reason.SECURITY_CANNOT_DELETE_DEFAULT_ADMIN":
    "Kan ikke slette standardadmin; deaktiver dens login i stedet.",
  "error.reason.SECURITY_CANNOT_DELETE_LAST_FULL_ADMINISTRATOR":
    "Kan ikke slette den sidste fulde administrator.",
  "error.reason.SECURITY_CANNOT_DEMOTE_LAST_FULL_ADMINISTRATOR":
    "Kan ikke nedgradere den sidste fulde administrator.",
  "error.reason.SECURITY_CANNOT_DISABLE_ADMIN_WITHOUT_ANOTHER_USABLE_ADMINISTRATOR":
    "Kan ikke deaktivere admin uden en anden brugbar administrator.",
  "error.reason.SECURITY_CANNOT_DISABLE_LAST_USABLE_FULL_ADMINISTRATOR":
    "Kan ikke deaktivere den sidste brugbare fulde administrator.",
  "error.reason.SECURITY_CANNOT_PROVISION_SELECT_ADMIN_WHILE_SCRYER_DISABLE_DEFAULT_ADMIN_TRUE":
    "Kan ikke klargøre eller vælge admin, mens SCRYER_DISABLE_DEFAULT_ADMIN er true.",
  "error.reason.SECURITY_CANNOT_REMOVE_OWN_USER_MANAGEMENT_PERMISSION_MANAGEMENT_ACCESS":
    "Du kan ikke fjerne din egen adgang til at administrere brugere eller tilladelser.",
  "error.reason.SECURITY_CANNOT_RESET_OWN_AUTHENTICATION_FACTORS":
    "Du kan ikke nulstille dine egne godkendelsesfaktorer.",
  "error.reason.SECURITY_CANNOT_RESOLVE_BACKUP_DOWNLOAD_SIGNING_KEY_ACTOR":
    "Kan ikke finde signeringsnøglen til download af sikkerhedskopier for denne bruger.",
  "error.reason.SECURITY_CANNOT_RESOLVE_RELEASE_CANDIDATE_SIGNING_KEY_ACTOR":
    "Kan ikke finde signeringsnøglen til udgivelseskandidater for denne bruger.",
  "error.reason.SECURITY_CONNECTION_DISABLED":
    "Denne loginforbindelse er deaktiveret.",
  "error.reason.SECURITY_CONNECTION_NOT_CONFIGURED":
    "Denne loginforbindelse er ikke konfigureret til eksternt login.",
  "error.reason.SECURITY_COULD_NOT_ALLOCATE_SCRYER_USERNAME_EXTERNAL_ACCOUNT":
    "Kunne ikke tildele et Scryer-brugernavn til den eksterne konto.",
  "error.reason.SECURITY_CREDENTIALS_INVALID": "Ugyldige loginoplysninger.",
  "error.reason.SECURITY_CREDENTIALS_UNAVAILABLE":
    "Loginoplysninger er ikke tilgængelige.",
  "error.reason.SECURITY_CURRENT_PASSWORD_INCORRECT":
    "Den aktuelle adgangskode er forkert.",
  "error.reason.SECURITY_CURRENT_PASSWORD_INVALID":
    "Ugyldig aktuel adgangskode.",
  "error.reason.SECURITY_CURRENT_PASSWORD_REQUIRED":
    "Den aktuelle adgangskode er påkrævet.",
  "error.reason.SECURITY_CURRENT_PASSWORD_REQUIRED_REAUTHENTICATION":
    "Den aktuelle adgangskode er påkrævet for at godkende igen.",
  "error.reason.SECURITY_DISCOVERABLE_PASSKEY_CREDENTIAL_CHANGED_DURING_AUTHENTICATION":
    "Den søgbare adgangsnøgle blev ændret under godkendelsen.",
  "error.reason.SECURITY_DISCOVERABLE_PASSKEY_CREDENTIAL_DOES_NOT_BELONG_RESOLVED_USER":
    "Den søgbare adgangsnøgle tilhører ikke den fundne bruger.",
  "error.reason.SECURITY_DISCOVERABLE_PASSKEY_CREDENTIAL_NOT_FOUND":
    "Den søgbare adgangsnøgle blev ikke fundet.",
  "error.reason.SECURITY_EMBY_ACCOUNT_ALREADY_LINKED_INVITED":
    "Emby-kontoen er allerede tilknyttet eller inviteret.",
  "error.reason.SECURITY_EMBY_CONNECTION_NO_VERIFIED_SERVER_IDENTITY":
    "Emby-forbindelsen har ingen verificeret serveridentitet.",
  "error.reason.SECURITY_EMBY_CONNECT_SIGN_DISABLED_CONNECTION":
    "Login med Emby Connect er deaktiveret for denne forbindelse.",
  "error.reason.SECURITY_EMBY_INVITES_REQUIRE_SAVED_INTEGRATION_API_KEY":
    "Emby-invitationer kræver en gemt API-nøgle til integration.",
  "error.reason.SECURITY_EMBY_INVITES_REQUIRE_SELECTING_EMBY_USER_PICKER":
    "Emby-invitationer kræver, at der vælges en Emby-bruger i vælgeren.",
  "error.reason.SECURITY_EMBY_SIGN_FAILED": "Login med Emby mislykkedes.",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_HEADER_TRUNCATED":
    "Den krypterede sikkerhedskopis header er afkortet.",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_METADATA_HEADER_TRUNCATED":
    "Den krypterede sikkerhedskopis metadataheader er afkortet.",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_METADATA_TRUNCATED":
    "Den krypterede sikkerhedskopis metadata er afkortet.",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_PAYLOAD_LENGTH_INVALID":
    "Længden af den krypterede sikkerhedskopis indhold er ugyldig.",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_PAYLOAD_LENGTH_TRUNCATED":
    "Længden af den krypterede sikkerhedskopis indhold er afkortet.",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_PAYLOAD_TRUNCATED_INVALID":
    "Den krypterede sikkerhedskopis indhold er afkortet eller ugyldigt.",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_VERSION_UNSUPPORTED":
    "Denne version af krypteret sikkerhedskopi understøttes ikke.",
  "error.reason.SECURITY_EXTERNALLY_MANAGED_USERS_CANNOT_SET_SCRYER_PASSWORD":
    "Eksternt administrerede brugere kan ikke angive en Scryer-adgangskode.",
  "error.reason.SECURITY_EXTERNAL_ACCOUNT_DISABLED":
    "Den eksterne konto er deaktiveret.",
  "error.reason.SECURITY_EXTERNAL_ACCOUNT_DISABLED_INVALID":
    "Den eksterne konto er deaktiveret og skal repareres af en administrator.",
  "error.reason.SECURITY_EXTERNAL_ACCOUNT_NOT_FOUND":
    "Den eksterne konto blev ikke fundet.",
  "error.reason.SECURITY_EXTERNAL_ACCOUNT_NOT_INVITED":
    "Den eksterne konto er ikke inviteret.",
  "error.reason.SECURITY_FAILED_COMPUTE_NEXT_BACKUP_DAY":
    "Kunne ikke beregne næste dag for sikkerhedskopiering.",
  "error.reason.SECURITY_FAILED_DECRYPT_BACKUP_BUNDLE":
    "Kunne ikke dekryptere sikkerhedskopien: forkert adgangskode eller beskadigede data.",
  "error.reason.SECURITY_FAILED_DERIVE_BACKUP_ENCRYPTION_KEY_PASSWORD":
    "Kunne ikke udlede krypteringsnøglen til sikkerhedskopien fra adgangskoden.",
  "error.reason.SECURITY_FAILED_FINISH_DISCOVERABLE_PASSKEY_AUTHENTICATION":
    "Kunne ikke afslutte godkendelse med søgbar adgangsnøgle.",
  "error.reason.SECURITY_FAILED_FINISH_PASSKEY_AUTHENTICATION":
    "Kunne ikke afslutte godkendelse med adgangsnøgle.",
  "error.reason.SECURITY_FAILED_FINISH_PASSKEY_REGISTRATION":
    "Kunne ikke afslutte registrering af adgangsnøgle.",
  "error.reason.SECURITY_FAILED_IDENTIFY_DISCOVERABLE_PASSKEY_AUTHENTICATION":
    "Kunne ikke identificere godkendelse med søgbar adgangsnøgle.",
  "error.reason.SECURITY_FAILED_RESOLVE_CONFIGURED_LOCAL_BACKUP_TIME":
    "Kunne ikke fastslå det konfigurerede lokale tidspunkt for sikkerhedskopiering.",
  "error.reason.SECURITY_FAILED_START_DISCOVERABLE_PASSKEY_AUTHENTICATION":
    "Kunne ikke starte godkendelse med søgbar adgangsnøgle.",
  "error.reason.SECURITY_FAILED_START_PASSKEY_AUTHENTICATION":
    "Kunne ikke starte godkendelse med adgangsnøgle.",
  "error.reason.SECURITY_FAILED_START_PASSKEY_REGISTRATION":
    "Kunne ikke starte registrering af adgangsnøgle.",
  "error.reason.SECURITY_JELLYFIN_ACCOUNT_ALREADY_LINKED_INVITED":
    "Jellyfin-kontoen er allerede tilknyttet eller inviteret.",
  "error.reason.SECURITY_JELLYFIN_CONNECTION_AUTHORIZATION_CHANGED":
    "Autorisationen for Jellyfin-forbindelsen er ændret.",
  "error.reason.SECURITY_JELLYFIN_CONNECTION_UNAVAILABLE":
    "Jellyfin-forbindelsen er ikke tilgængelig.",
  "error.reason.SECURITY_JELLYFIN_CREDENTIALS_INVALID":
    "Ugyldige Jellyfin-loginoplysninger.",
  "error.reason.SECURITY_JELLYFIN_INVITES_REQUIRE_SELECTING_JELLYFIN_USER_PICKER":
    "Jellyfin-invitationer kræver, at der vælges en Jellyfin-bruger i vælgeren.",
  "error.reason.SECURITY_JELLYFIN_INVITE_API_KEY_REQUIRED":
    "Jellyfin-invitationer kræver en gemt Jellyfin-API-nøgle, så Scryer kan finde det uforanderlige bruger-id.",
  "error.reason.SECURITY_JELLYFIN_LINK_AUTHORIZATION_CHANGED":
    "Autorisationen for Jellyfin-tilknytningen er ændret.",
  "error.reason.SECURITY_JELLYFIN_USER_ID_INVALID":
    "Jellyfin-bruger-id'et er ugyldigt.",
  "error.reason.SECURITY_JELLYFIN_USER_VERIFICATION_FAILED":
    "Verificering af Jellyfin-brugeren mislykkedes.",
  "error.reason.SECURITY_LAST_EXTERNAL_LOGIN_REMOVAL_FORBIDDEN":
    "Kan ikke fjerne tilknytningen af det sidste eksterne login uden en lokal adgangskode eller adgangsnøgle.",
  "error.reason.SECURITY_LOGIN_VERIFICATION_CHALLENGE_ALREADY_USED":
    "Loginverificeringens udfordring er allerede brugt.",
  "error.reason.SECURITY_LOGIN_VERIFICATION_CHALLENGE_EXPIRED":
    "Loginverificeringens udfordring er udløbet.",
  "error.reason.SECURITY_LOGIN_VERIFICATION_CHALLENGE_INVALIDATED":
    "Loginverificeringens udfordring blev ugyldiggjort.",
  "error.reason.SECURITY_LOGIN_VERIFICATION_CHALLENGE_UNAVAILABLE":
    "Loginverificeringens udfordring er ikke tilgængelig.",
  "error.reason.SECURITY_LOGIN_VERIFICATION_USER_UNAVAILABLE":
    "Loginverificeringens bruger er ikke tilgængelig.",
  "error.reason.SECURITY_MALFORMED_BACKUP_DOWNLOAD_TOKEN":
    "Misdannet token til download af sikkerhedskopi.",
  "error.reason.SECURITY_MALFORMED_TOKEN": "Misdannet token.",
  "error.reason.SECURITY_MANUAL_BACKUP_ALREADY_RUNNING":
    "En manuel sikkerhedskopiering kører allerede.",
  "error.reason.SECURITY_NEW_PASSWORD_MUST_DIFFER_TEMPORARY_PASSWORD":
    "Den nye adgangskode skal være forskellig fra den midlertidige adgangskode.",
  "error.reason.SECURITY_NOT_ENABLED":
    "Denne loginudbyder er ikke aktiveret til dette formål.",
  "error.reason.SECURITY_OAUTH_CLIENT_UNAVAILABLE":
    "OAuth-klienten er ikke tilgængelig.",
  "error.reason.SECURITY_OAUTH_GRANT_UNAVAILABLE":
    "OAuth-tildelingen kan ikke bruges til tilknytning af Jellyfin.",
  "error.reason.SECURITY_OAUTH_TOKENS_CANNOT_CARRY_ACTOR_CAPABILITIES":
    "OAuth-tokens kan ikke indeholde aktørfunktioner.",
  "error.reason.SECURITY_OAUTH_TOKENS_CANNOT_CARRY_APP_PERMISSIONS":
    "OAuth-tokens kan ikke indeholde apptilladelser.",
  "error.reason.SECURITY_OAUTH_TOKEN_CLAIMS_INVALID":
    "Ugyldige krav i OAuth-token.",
  "error.reason.SECURITY_PASSKEY_AUTHENTICATION_NOT_CONFIGURED":
    "Godkendelse med adgangsnøgle er ikke konfigureret.",
  "error.reason.SECURITY_PASSKEY_AUTHENTICATION_RESPONSE_PAYLOAD_INVALID":
    "Ugyldigt indhold i svaret på godkendelse med adgangsnøgle.",
  "error.reason.SECURITY_PASSKEY_AUTHENTICATION_UNAVAILABLE_WHILE_FORM_LOGIN_DISABLED":
    "Godkendelse med adgangsnøgle er ikke tilgængelig, mens formularlogin er deaktiveret.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_DOES_NOT_BELONG_CURRENT_USER":
    "Adgangsnøglens udfordring tilhører ikke den aktuelle bruger.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_DOES_NOT_BELONG_LOGIN_VERIFICATION":
    "Adgangsnøglens udfordring hører ikke til denne loginverificering.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_EXPIRED":
    "Adgangsnøglens udfordring er udløbet.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_NOT_ACTOR_BOUND":
    "Adgangsnøglens udfordring er ikke bundet til en aktør.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_NOT_AUTHENTICATION_CEREMONY":
    "Adgangsnøglens udfordring er ikke en godkendelsesceremoni.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_NOT_FOUND":
    "Adgangsnøglens udfordring blev ikke fundet.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_NOT_REGISTRATION_CEREMONY":
    "Adgangsnøglens udfordring er ikke en registreringsceremoni.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_SESSION_INVALIDATED":
    "Adgangsnøglens udfordringssession er blevet ugyldiggjort.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_STORED_AUTHENTICATION_CEREMONY":
    "Adgangsnøglens udfordring gemte en godkendelsesceremoni.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_STORED_REGISTRATION_CEREMONY":
    "Adgangsnøglens udfordring gemte en registreringsceremoni.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_UNEXPECTED_AUTHENTICATION_PURPOSE":
    "Adgangsnøglens udfordring har et uventet godkendelsesformål.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_UNEXPECTED_REGISTRATION_PURPOSE":
    "Adgangsnøglens udfordring har et uventet registreringsformål.",
  "error.reason.SECURITY_PASSKEY_CREDENTIAL_CHANGED_DURING_AUTHENTICATION":
    "Adgangsnøglen blev ændret under godkendelsen.",
  "error.reason.SECURITY_PASSKEY_CREDENTIAL_DOES_NOT_BELONG_CHALLENGE_USER":
    "Adgangsnøglen tilhører ikke udfordringens bruger.",
  "error.reason.SECURITY_PASSKEY_CREDENTIAL_DOES_NOT_BELONG_LOGIN_VERIFICATION":
    "Adgangsnøglen hører ikke til denne loginverificering.",
  "error.reason.SECURITY_PASSKEY_CREDENTIAL_ID_ALREADY_REGISTERED":
    "En adgangsnøgle med dette id er allerede registreret.",
  "error.reason.SECURITY_PASSKEY_CREDENTIAL_NOT_FOUND":
    "Adgangsnøglen blev ikke fundet.",
  "error.reason.SECURITY_PASSKEY_FACTOR_UNAVAILABLE":
    "Adgangsnøglefaktoren er ikke længere tilgængelig.",
  "error.reason.SECURITY_PASSKEY_REAUTHENTICATION_CHALLENGE_BELONGS_ANOTHER_USER":
    "Udfordringen til fornyet godkendelse med adgangsnøgle tilhører en anden bruger.",
  "error.reason.SECURITY_PASSKEY_REAUTHENTICATION_UNAVAILABLE_ACCOUNT":
    "Fornyet godkendelse med adgangsnøgle er ikke tilgængelig for denne konto.",
  "error.reason.SECURITY_PASSKEY_REGISTRATION_RESPONSE_PAYLOAD_INVALID":
    "Ugyldigt indhold i svaret på registrering af adgangsnøgle.",
  "error.reason.SECURITY_PASSWORD_CHANGE_ENROLLMENT_TOKEN_CLAIMS_INVALID":
    "Ugyldige krav i tokenet til tilmelding ved ændring af adgangskode.",
  "error.reason.SECURITY_PASSWORD_HASH_VERSION_UNSUPPORTED":
    "Versionen af adgangskodens hash understøttes ikke.",
  "error.reason.SECURITY_PASSWORD_OUT_OF_RANGE":
    "Adgangskoden skal være på mindst {{minLength}} tegn.",
  "error.passwordLengthRequirement":
    "Adgangskoden opfylder ikke det konfigurerede længdekrav.",
  "error.reason.SECURITY_PASSWORD_REAUTHENTICATION_UNAVAILABLE_ACCOUNT":
    "Fornyet godkendelse med adgangskode er ikke tilgængelig for denne konto.",
  "error.reason.SECURITY_PASSWORD_REQUIRED": "Adgangskode er påkrævet.",
  "error.reason.SECURITY_PLEX_ACCOUNT_ALREADY_LINKED_INVITED":
    "Plex-kontoen er allerede tilknyttet eller inviteret.",
  "error.reason.SECURITY_PLEX_INVITES_REQUIRE_SELECTING_PLEX_USER_PICKER":
    "Plex-invitationer kræver, at der vælges en Plex-bruger i vælgeren.",
  "error.reason.SECURITY_PLEX_INVITE_TOKEN_REQUIRED":
    "Plex-invitationer kræver et gemt Plex-token, så Scryer kan finde det uforanderlige bruger-id.",
  "error.reason.SECURITY_PLEX_SERVER_DISCOVERY_REQUIRED_BEFORE_USING_PLEX_AUTH":
    "Søgning efter Plex-servere er påkrævet, før Plex kan bruges til godkendelse.",
  "error.reason.SECURITY_PREPARED_BACKUP_DIRECTORY_CONTAINS_UNSUPPORTED_ENTRY":
    "Den forberedte mappe til sikkerhedskopien indeholder en post, der ikke understøttes.",
  "error.reason.SECURITY_RECOVERY_ADMIN_LOGIN_MANAGED_ENVIRONMENT":
    "Login for recovery-admin administreres af miljøet.",
  "error.reason.SECURITY_RECOVERY_ADMIN_USER_EXTERNALLY_MANAGED_CANNOT_REPAIRED_LOCAL_LOGIN":
    "Brugeren recovery-admin administreres eksternt og kan ikke repareres til lokalt login.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_EXPIRED":
    "Udgivelseskandidaten er udløbet; søg igen.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_EMPTY_EPISODE_SET_SCOPE":
    "Tokenet for udgivelseskandidaten har et tomt omfang for afsnitssæt.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_KIND_INVALID":
    "Ugyldig type token for udgivelseskandidat.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_MISSING_COLLECTION_SCOPE_ID":
    "Tokenet for udgivelseskandidaten mangler omfangs-id for samling.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_MISSING_EPISODE_SCOPE_ID":
    "Tokenet for udgivelseskandidaten mangler omfangs-id for afsnit.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_MISSING_EPISODE_SET_SCOPE_ID":
    "Tokenet for udgivelseskandidaten mangler omfangs-id for afsnitssæt.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_MISSING_SERIES_MOVIE_SCOPE_ID":
    "Tokenet for udgivelseskandidaten mangler omfangs-id for seriefilm.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_REQUIRES_SOURCE_HINT":
    "Tokenet for udgivelseskandidaten kræver et kildehint.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_REQUIRES_SOURCE_TITLE":
    "Tokenet for udgivelseskandidaten kræver en kildetitel.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_SCOPE_DOES_NOT_MATCH_REQUEST":
    "Omfanget i tokenet for udgivelseskandidaten passer ikke til anmodningen.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_SUBJECT_DOES_NOT_MATCH_ACTOR":
    "Subjektet i tokenet for udgivelseskandidaten passer ikke til aktøren.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_TITLE_DOES_NOT_MATCH_REQUEST":
    "Titlen i tokenet for udgivelseskandidaten passer ikke til anmodningen.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_UNKNOWN_SCOPE":
    "Tokenet for udgivelseskandidaten har et ukendt omfang.",
  "error.reason.SECURITY_RELEASE_REPORTS_SEEDERS_BELOW_MINIMUM_INDEXER":
    "Udgivelsen angiver færre seedere end minimum for denne indekser.",
  "error.reason.SECURITY_REQUESTED_LOGIN_VERIFICATION_FACTOR_UNAVAILABLE":
    "Den anmodede faktor til loginverificering er ikke tilgængelig.",
  "error.reason.SECURITY_RESERVED_INSTANCE_RECOVERY":
    "Brugernavnet recovery-admin er reserveret til genopretning af instansen.",
  "error.reason.SECURITY_RESTRICTED_AUTHENTICATION_TOKENS_CANNOT_CARRY_ACTOR_CAPABILITIES":
    "Begrænsede godkendelsestokens kan ikke indeholde aktørfunktioner.",
  "error.reason.SECURITY_SCRYER_ADMIN_USERNAME_CONFLICTS_EXISTING_USERNAME":
    "SCRYER_ADMIN_USERNAME er i konflikt med et eksisterende brugernavn; brug dets præcise gemte stavemåde.",
  "error.reason.SECURITY_SCRYER_ADMIN_USERNAME_MUST_NAME_NON_RESERVED_LOCAL_ADMINISTRATOR":
    "SCRYER_ADMIN_USERNAME skal angive en ikke-reserveret lokal administrator.",
  "error.reason.SECURITY_SELECTED_BOOTSTRAP_ACCOUNT_MUST_ALREADY_ENABLED_LOCAL_FULL_ADMINISTRATOR":
    "Den valgte opstartskonto skal allerede være en aktiveret lokal fuld administrator; brug genopretning ved udelukkelse.",
  "error.reason.SECURITY_SELECTED_EMBY_USER_NOT_FOUND_CONFIGURED_SERVER":
    "Den valgte Emby-bruger blev ikke fundet på den konfigurerede server.",
  "error.reason.SECURITY_SELECTED_JELLYFIN_USER_NOT_FOUND_CONFIGURED_SERVER":
    "Den valgte Jellyfin-bruger blev ikke fundet på den konfigurerede server.",
  "error.reason.SECURITY_SELECTED_PLEX_USER_NOT_FOUND_CONFIGURED_ACCOUNT":
    "Den valgte Plex-bruger blev ikke fundet på den konfigurerede konto.",
  "error.reason.SECURITY_SESSION_DURATION_OUT_OF_RANGE":
    "Sessionens varighed skal være mellem 1 og 365 dage.",
  "error.reason.SECURITY_TOKEN_INVALID": "Ugyldigt token.",
  "error.reason.SECURITY_TOKEN_SUBJECT_NO_LONGER_EXISTS":
    "Tokenets subjekt findes ikke længere.",
  "error.reason.SECURITY_TOKEN_SUBJECT_UNKNOWN": "Ukendt tokensubjekt.",
  "error.reason.SECURITY_TOTP_ALREADY_ENABLED": "TOTP er allerede aktiveret.",
  "error.reason.SECURITY_TOTP_CHALLENGE_NOT_FOUND":
    "TOTP-udfordringen er udløbet eller findes ikke. Log ind igen.",
  "error.reason.SECURITY_TOTP_ENROLLMENT_CHALLENGE_EXPIRED":
    "Udfordringen til TOTP-tilmelding er udløbet.",
  "error.reason.SECURITY_USERNAME_REQUIRED": "Brugernavn er påkrævet.",
  "error.reason.SECURITY_USER_ALREADY_EXISTS": "Denne bruger findes allerede.",
  "error.reason.SECURITY_USER_NOT_FOUND": "Brugeren blev ikke fundet.",
  "error.reason.SECURITY_USE_CHANGE_OWN_PASSWORD_UPDATE_OWN_PASSWORD":
    "Skift din egen adgangskode fra din profil, ikke fra brugeradministrationen.",
  "error.reason.SECURITY_V2_PASSWORD_HASH_INVALID":
    "Ugyldig v2-hash af adgangskode.",
  "error.reason.SECURITY_VERIFIED_EXTERNAL_IDENTITY_CONNECTION_DID_NOT_MATCH_REQUESTED_CONNECTION":
    "Den verificerede eksterne identitets forbindelse passede ikke til den anmodede forbindelse.",
  "error.reason.SECURITY_VERIFIED_EXTERNAL_IDENTITY_PROVIDER_DID_NOT_MATCH_REQUESTED_PROVIDER":
    "Den verificerede eksterne identitets udbyder passede ikke til den anmodede udbyder.",
  "error.reason.SERVICES_ACTION_PERMISSION_DENIED":
    "Du har ikke tilladelse til at udføre denne handling.",
  "error.reason.SERVICES_COMPLETED_DOWNLOAD_NOT_FOUND":
    "Den fuldførte download blev ikke fundet.",
  "error.reason.SERVICES_DOWNLOAD_CLIENT_ASSIGNED_PROXY_WHICH_DISABLED":
    "Downloadklienten er tildelt en proxy, der er deaktiveret.",
  "error.reason.SERVICES_DOWNLOAD_CLIENT_ITEM_ID_REQUIRED":
    "Id for element i downloadklienten er påkrævet.",
  "error.reason.SERVICES_DOWNLOAD_CLIENT_REFERENCES_PROXY_CONFIGURATION_WHICH_NOT_FOUND":
    "Denne downloadklient bruger en proxy, der ikke længere findes. Vælg en anden proxy til den.",
  "error.reason.SERVICES_LIBRARY_ACCESS_DENIED":
    "Du har ikke adgang til dette bibliotek.",
  "error.reason.SERVICES_MAINTENANCE_OPERATION_PROGRESS":
    "Vedligeholdelse er i gang.",
  "error.reason.SERVICES_MOVIE_METADATA_RESPONSE_MISSING_TITLE_NOT_FOUND":
    "SMG returnerede ingen metadata for denne film.",
  "error.reason.SERVICES_TITLE_IDENTITY_REQUIRED":
    "En titelidentitet er påkrævet.",
  "error.reason.SERVICES_TITLE_IDS_OUT_OF_RANGE":
    "Titel-id'er skal være positive.",
  "error.reason.SETTINGS_ACQUISITION_POLL_INTERVAL_OUT_OF_RANGE":
    "Anskaffelsens forespørgselsinterval skal være mindst 1 sekund.",
  "error.reason.SETTINGS_ACQUISITION_THRESHOLDS_CANNOT_NEGATIVE":
    "Anskaffelsens tærskler kan ikke være negative.",
  "error.reason.SETTINGS_ACQUISITION_WALK_INTERVAL_OUT_OF_RANGE":
    "Anskaffelsens gennemløbsinterval skal være mindst 1 sekund.",
  "error.reason.SETTINGS_ANIME_SPECIFIC_SETTINGS_REQUIRE_ANIME_LIBRARY":
    "Animespecifikke indstillinger kræver et animebibliotek.",
  "error.reason.SETTINGS_ANIME_SPECIFIC_SETTINGS_REQUIRE_SCOPE_ANIME":
    "Animespecifikke indstillinger kræver omfanget anime.",
  "error.reason.SETTINGS_AUDIO_LANGUAGE_UNKNOWN":
    "Det lydsprog genkender Scryer ikke.",
  "error.reason.SETTINGS_AUTOMATIC_BACKUPS_REQUIRE_BACKUP_KEY":
    "Automatiske sikkerhedskopier kræver en nøgle til sikkerhedskopiering.",
  "error.reason.SETTINGS_AUTOMATIC_BACKUP_KEY_CANNOT_CLEARED_WHILE_AUTOMATIC_BACKUPS_DISABLED":
    "Nøglen til automatisk sikkerhedskopiering kan ikke ryddes, mens automatiske sikkerhedskopier er slået til. Slå automatiske sikkerhedskopier fra først.",
  "error.reason.SETTINGS_AUTOMATIC_BACKUP_KEY_CANNOT_REPLACED_CLEARED_SAME_REQUEST":
    "Nøglen til automatisk sikkerhedskopiering kan ikke erstattes og ryddes i samme anmodning.",
  "error.reason.SETTINGS_AUTOMATIC_BACKUP_KEY_OUT_OF_RANGE":
    "Nøglen til automatisk sikkerhedskopiering skal være på mindst 8 tegn, der ikke er mellemrum.",
  "error.reason.SETTINGS_BACKUP_PATH_INVALID":
    "Stien til sikkerhedskopier skal være en mappe.",
  "error.reason.SETTINGS_BACKUP_PATH_NOT_WRITABLE":
    "Der kan ikke skrives til stien til sikkerhedskopier.",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_GLOBAL_DEFAULT":
    "Kan ikke fjerne denne kvalitetsprofil, fordi den er den globale standard.",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_LIBRARY_ALLOWS_REQUESTS":
    "Kan ikke fjerne denne kvalitetsprofil, fordi et bibliotek tillader den til anmodninger.",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_LIBRARY_REFERENCES":
    "Kan ikke fjerne denne kvalitetsprofil, fordi et bibliotek bruger den.",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_NOT_CONFIGURED":
    "Kan ikke fjerne denne kvalitetsprofil, fordi den er den konfigurerede profil for en medietype.",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_PENDING_MEDIA_REQUEST_S_REFERENCE":
    "Kan ikke fjerne denne kvalitetsprofil, fordi ventende medieanmodninger bruger den.",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_TITLE_S_REFERENCE":
    "Kan ikke fjerne denne kvalitetsprofil, fordi titler bruger den.",
  "error.reason.SETTINGS_CANNOT_SAVE_RESET_TRUSTED_PROXIES_TOGETHER":
    "Kan ikke gemme og nulstille betroede proxyer på samme tid.",
  "error.reason.SETTINGS_CATALOG_VIEW_COLUMNS_INVALID":
    "Katalogvisningens kolonner skal passe til den gemte enhedsklasse og facet.",
  "error.reason.SETTINGS_CERTIFICATE_BUNDLE_EMPTY":
    "Pakken med betroede certifikater indeholdt intet læsbart X.509-certifikat.",
  "error.reason.SETTINGS_CHANGE_DEFAULT_ADMIN_PASSWORD_BEFORE_ENABLING_FORM_LOGIN":
    "Skift standardadministratorens adgangskode, før du aktiverer formularlogin.",
  "error.reason.SETTINGS_CONFIGURE_ENABLED_FULL_ADMINISTRATOR_LOGIN_BEFORE_ENABLING_FORM_LOGIN":
    "Konfigurer et aktiveret login for en fuld administrator, før du aktiverer formularlogin.",
  "error.reason.SETTINGS_CONVERGENCE_PER_CYCLE_SCOPE_CEILING_OUT_OF_RANGE":
    "Konvergensens loft for omfang pr. cyklus skal være mindst 1.",
  "error.reason.SETTINGS_DEFAULT_LIBRARY_NOT_FOUND":
    "Denne medietype har intet standardbibliotek.",
  "error.reason.SETTINGS_DEFAULT_MOVIE_AVAILABILITY_INVALID":
    "Standardtilgængelighed for film skal være en af announced, in_cinemas eller released.",
  "error.reason.SETTINGS_DELAY_PROFILE_ID_REQUIRED":
    "Id for forsinkelsesprofil er påkrævet.",
  "error.reason.SETTINGS_DELAY_PROFILE_NAMES_UNKNOWN_LIBRARY":
    "En forsinkelsesprofil angiver et ukendt bibliotek.",
  "error.reason.SETTINGS_DELAY_PROFILE_NOT_FOUND":
    "Forsinkelsesprofilen blev ikke fundet.",
  "error.reason.SETTINGS_DOWNLOAD_CLIENT_ROUTING_ENTRY_REQUIRES_CLIENT_ID":
    "Hver rutepost for en downloadklient skal angive en downloadklient.",
  "error.reason.SETTINGS_EACH_TRUSTED_CERTIFICATE_ENTRY_INVALID":
    "Hver post med et betroet certifikat skal indeholde præcis ét X.509-certifikat.",
  "error.reason.SETTINGS_FAILED_CREATE_BACKUP_DIRECTORY":
    "Kunne ikke oprette mappen til sikkerhedskopier.",
  "error.reason.SETTINGS_FAILED_PARSE_TRAILING_PEM_CONTENT_TRUSTED_CERTIFICATE":
    "Kunne ikke fortolke efterfølgende PEM-indhold for betroet certifikat.",
  "error.reason.SETTINGS_FAILED_PARSE_TRUSTED_CERTIFICATE_PEM_BLOCK":
    "Kunne ikke fortolke PEM-blok for betroet certifikat.",
  "error.reason.SETTINGS_FAILED_REMOVE_BACKUP_PATH_PROBE":
    "Kunne ikke fjerne testfilen i stien til sikkerhedskopier.",
  "error.reason.SETTINGS_FORM_LOGIN_REQUIRED_DEFAULT_ADMIN_DISABLED":
    "Formularlogin kan ikke slås fra, mens SCRYER_DISABLE_DEFAULT_ADMIN er true, fordi kørsel uden login bruger standardadministratorkontoen; fjern den indstilling, og genstart først.",
  "error.reason.SETTINGS_HISTORY_RETENTION_DAYS_OUT_OF_RANGE":
    "Antal dage for opbevaring af historik skal være mindst 1.",
  "error.reason.SETTINGS_IMAGE_CACHE_MAXIMUM_SIZE_OUT_OF_RANGE":
    "Billedcachens maksimale størrelse skal være mindst 1 MiB.",
  "error.reason.SETTINGS_INDEXER_ROUTING_ENTRY_REQUIRES_INDEXER_ID":
    "Hver rutepost for en indekser skal angive en indekser.",
  "error.reason.SETTINGS_LANGUAGE_OUT_OF_RANGE":
    "Sproget skal være en sprogkode på højst 16 bogstaver, cifre eller bindestreger.",
  "error.reason.SETTINGS_LIBRARY_ACCESS_DENIED":
    "Du har ikke adgang til dette bibliotek.",
  "error.reason.SETTINGS_LIBRARY_NOT_FOUND": "Biblioteket blev ikke fundet.",
  "error.reason.SETTINGS_LIMIT_REQUIRED_OUT_OF_RANGE":
    "Grænsen er påkrævet og skal være større end nul.",
  "error.reason.SETTINGS_MEDIA_SETTING_CHANGE_REQUIRED":
    "Mindst én ændring af en medieindstilling er påkrævet.",
  "error.reason.SETTINGS_METADATA_LANGUAGE_INVALID":
    "Metadatasproget skal være et af eng, spa, fra, deu, ita, por, kor, zho, jpn, nld, ces eller rus.",
  "error.reason.SETTINGS_MONITOR_SPECIALS_ONLY_VALID_ANIME_LIBRARIES":
    "»Overvåg specialafsnit og OVA'er« er kun tilgængelig for animebiblioteker.",
  "error.reason.SETTINGS_MOVIES_TABLE_SETTINGS_CANNOT_INCLUDE_EPISODES_COLUMN":
    "Indstillingerne for filmtabellen kan ikke indeholde kolonnen for afsnit.",
  "error.reason.SETTINGS_MOVIE_AVAILABILITY_SETTINGS_REQUIRE_MOVIE_LIBRARY":
    "Indstillinger for filmtilgængelighed kræver et filmbibliotek.",
  "error.reason.SETTINGS_MOVIE_AVAILABILITY_SETTINGS_REQUIRE_SCOPE_MOVIE":
    "Indstillinger for filmtilgængelighed kræver omfanget film.",
  "error.reason.SETTINGS_MOVIE_RELEASE_MARKET_INVALID":
    "Markedet for filmudgivelser skal være en landekode på to bogstaver efter ISO-3166.",
  "error.reason.SETTINGS_MUST_ABSOLUTE_PATH_COMMAND_NAME_WITHOUT_PATH_SEPARATORS":
    "Fortolkeren skal være en absolut sti eller et kommandonavn uden stiseparatorer.",
  "error.reason.SETTINGS_MUST_RRGGBB_HEX_COLOR":
    "Farven skal være en hexfarve i formatet #RRGGBB.",
  "error.reason.SETTINGS_PASSWORD_MINIMUM_LENGTH_OUT_OF_RANGE":
    "Adgangskodens minimumslængde skal være mindst 8.",
  "error.reason.SETTINGS_PERMISSIONS_CHOWN_GROUP_SETTING_VALUE_INVALID":
    "Tilladelsesgruppen er ugyldig: dens numeriske gruppe-id er uden for intervallet.",
  "error.reason.SETTINGS_PERSONA_REQUIRED_WHEN_INHERIT_GLOBAL_FALSE":
    "Vælg en persona, når denne indstilling ikke arver fra den globale.",
  "error.reason.SETTINGS_PLEXMATCH_WRITE_IMPORT_ONLY_VALID_SERIES_ANIME":
    "»Skriv .plexmatch ved import« er kun tilgængelig for serier og anime.",
  "error.reason.SETTINGS_PLEXMATCH_WRITE_IMPORT_ONLY_VALID_SERIES_ANIME_LIBRARIES":
    "»Skriv .plexmatch ved import« er kun tilgængelig for serie- og animebiblioteker.",
  "error.reason.SETTINGS_PROFILE_ID_REQUIRED":
    "En kvalitetsprofil er påkrævet.",
  "error.reason.SETTINGS_PROFILE_ID_REQUIRED_WHEN_INHERIT_GLOBAL_FALSE":
    "Vælg en kvalitetsprofil, når denne indstilling ikke arver fra den globale.",
  "error.reason.SETTINGS_QUALITY_PROFILE_IDS_DIFFER_ONLY_ASCII_CASE":
    "To kvalitetsprofil-id'er adskiller sig kun ved store og små bogstaver.",
  "error.reason.SETTINGS_QUALITY_PROFILE_ID_AMBIGUOUS_PROFILE_IDS_DIFFER_ONLY_ASCII_CASE":
    "Dette kvalitetsprofil-id er tvetydigt, fordi profil-id'er kun adskiller sig ved store og små bogstaver.",
  "error.reason.SETTINGS_QUALITY_PROFILE_ID_REQUIRED":
    "Kvalitetsprofil-id er påkrævet.",
  "error.reason.SETTINGS_QUALITY_PROFILE_NOT_FOUND":
    "Kvalitetsprofilen blev ikke fundet.",
  "error.reason.SETTINGS_QUALITY_PROFILE_UNKNOWN":
    "Kvalitetsprofilen er ukendt.",
  "error.reason.SETTINGS_RECYCLE_BIN_PATH_UNSAFE":
    "Papirkurvens sti er usikker eller overlapper administrerede medier.",
  "error.reason.SETTINGS_RECYCLE_BIN_RETENTION_OUT_OF_RANGE":
    "Opbevaring i papirkurven skal være mellem 1 og 3650 dage.",
  "error.reason.SETTINGS_REQUEST_QUALITY_PROFILE_UNKNOWN":
    "En kvalitetsprofil for anmodninger er ukendt.",
  "error.reason.SETTINGS_RE_CONVERGE_BACKSTOP_CANNOT_NEGATIVE":
    "Sikkerhedsnettet for genkonvergens kan ikke være negativt.",
  "error.reason.SETTINGS_ROOT_FOLDER_PATH_REQUIRED":
    "Sti til rodmappe er påkrævet.",
  "error.reason.SETTINGS_ROOT_REQUIRED": "Mindst én rodmappe er påkrævet.",
  "error.reason.SETTINGS_SEASON_FOLDERS_ONLY_VALID_SERIES_ANIME_LIBRARIES":
    "Sæsonmapper gælder kun for serie- og animebiblioteker.",
  "error.reason.SETTINGS_SEASON_FOLDER_TEMPLATES_ONLY_SUPPORTED_SERIES_ANIME":
    "Skabeloner for sæsonmapper understøttes kun for serier og anime.",
  "error.reason.SETTINGS_SESSION_DURATION_OUT_OF_RANGE":
    "Sessionens varighed skal være mellem 1 og 365 dage.",
  "error.reason.SETTINGS_SETTING_VALUE_INVALID":
    "Denne indstillingsværdi er ugyldig. En tilladelsesmaske skal være et oktalt tal med 3 eller 4 cifre.",
  "error.reason.SETTINGS_SOURCE_REQUIRED": "Kilde er påkrævet.",
  "error.reason.SETTINGS_SUBTITLE_MINIMUM_SCORE_PERCENTAGES_OUT_OF_RANGE":
    "Minimumspoint i procent for undertekster skal være mellem 0 og 100.",
  "error.reason.SETTINGS_SUBTITLE_SEARCH_INTERVAL_OUT_OF_RANGE":
    "Intervallet for undertekstsøgning skal være mindst 1 time.",
  "error.reason.SETTINGS_SUBTITLE_SYNC_MAX_OFFSET_CANNOT_NEGATIVE":
    "Maksimal forskydning for undertekstsynkronisering kan ikke være negativ.",
  "error.reason.SETTINGS_SUBTITLE_SYNC_THRESHOLD_PERCENTAGES_OUT_OF_RANGE":
    "Tærskelprocenter for undertekstsynkronisering skal være mellem 0 og 100.",
  "error.reason.SETTINGS_TABLE_COLUMN_ORDER_OUT_OF_RANGE":
    "Rækkefølgen af tabelkolonner skal være større end eller lig med 0.",
  "error.reason.SETTINGS_TABLE_COLUMN_UNSUPPORTED":
    "En tabelkolonne understøttes ikke.",
  "error.reason.SETTINGS_TITLE_IMAGE_CACHE_REFRESH_ALREADY_RUNNING":
    "Opdatering af titelbilledcachen kører allerede.",
  "error.reason.SETTINGS_TRUSTED_CERTIFICATE_BUNDLE_INVALID":
    "Pakken med betroede certifikater skal indeholde PEM-kodede X.509-certifikater.",
  "error.reason.SETTINGS_TRUSTED_CERTIFICATE_BUNDLE_MAY_ONLY_CONTAIN_X_509_CERTIFICATE_PEM_BLOCKS":
    "Pakken med betroede certifikater må kun indeholde PEM-blokke med X.509-certifikater.",
  "error.reason.SETTINGS_UI_ALL_FACETS_HIDDEN":
    "Mindst én medietype skal forblive synlig.",
  "error.reason.SETTINGS_ALL_FACETS_DISABLED":
    "Mindst én medietype skal forblive slået til.",
  "error.reason.SETTINGS_FACET_DISABLED":
    "Denne medietype er slået fra for denne instans.",
  "error.reason.SETTINGS_UI_TABLE_COLUMN_SETTING_COLUMN_DUPLICATED":
    "En tabels kolonneindstillinger angiver den samme kolonne mere end én gang.",
  "error.reason.SETTINGS_VIEW_QUALITY_PROFILES_PERMISSION_DENIED":
    "Du har ikke tilladelse til at se kvalitetsprofiler.",
  "error.reason.SETTINGS_VIEW_RECYCLE_BIN_SETTINGS_PERMISSION_DENIED":
    "Du har ikke tilladelse til at se indstillinger for papirkurven.",
  "error.reason.SETTINGS_VIEW_VERIFICATION_SETTINGS_PERMISSION_DENIED":
    "Du har ikke tilladelse til at se indstillinger for verificering.",
  "error.reason.SUBTITLES_ARCHIVE_PLUGIN_DOES_NOT_SUPPORT_SUBTITLE_ARCHIVE_FORMAT":
    "Arkivpluginnet understøtter ikke dette arkivformat for undertekster.",
  "error.reason.SUBTITLES_ARCHIVE_PLUGIN_OUTPUT_ESCAPED_OUTPUT_ROOT":
    "Arkivpluginnets output gik uden for outputrodmappen.",
  "error.reason.SUBTITLES_ARCHIVE_SUBTITLE_NOT_FOUND":
    "Undertekstarkivet indeholdt ingen understøttet undertekstfil.",
  "error.reason.SUBTITLES_FILE_TOO_SMALL_SUBTITLE_FILE_HASH":
    "Filen er for lille til undertekstfilens hash.",
  "error.reason.SUBTITLES_MEDIA_FILE_NOT_FOUND": "Mediefilen blev ikke fundet.",
  "error.reason.SUBTITLES_NO_ENABLED_SUBTITLE_PROVIDERS_NOT_CONFIGURED":
    "Der er ikke konfigureret nogen aktiverede undertekstudbydere.",
  "error.reason.SUBTITLES_SIDECAR_SYMLINK_FORBIDDEN":
    "Undertekstens ledsagefil må ikke være et symbolsk link.",
  "error.reason.SUBTITLES_SUBTITLE_ARCHIVE_CONTAINS_TOO_MANY_FILES":
    "Undertekstarkivet indeholder for mange filer.",
  "error.reason.SUBTITLES_SUBTITLE_ARCHIVE_MULTIPLE_EQUALLY_RANKED_SUBTITLE_FILES":
    "Undertekstarkivet har flere ligeværdigt rangerede undertekstfiler.",
  "error.reason.SUBTITLES_SUBTITLE_ARTIFACTS_CONTAIN_TOO_MANY_FILES":
    "Undertekstartefakterne indeholder for mange filer.",
  "error.reason.SUBTITLES_SUBTITLE_ARTIFACT_EXCEEDS_NESTING_INPUT_LIMITS":
    "Undertekstartefaktet overskrider grænserne for indlejring eller input.",
  "error.reason.SUBTITLES_SUBTITLE_ARTIFACT_EXPANDS_BEYOND_BYTE_LIMIT":
    "Undertekstartefaktet udvides ud over grænsen på 128 MiB.",
  "error.reason.SUBTITLES_SUBTITLE_ARTIFACT_FORMAT_UNSUPPORTED":
    "Formatet for undertekstartefaktet understøttes ikke.",
  "error.reason.SUBTITLES_SUBTITLE_FORMAT_UNSUPPORTED":
    "Undertekstformatet understøttes ikke.",
  "error.reason.SUBTITLES_SUBTITLE_LANGUAGE_CODE_INVALID":
    "Ugyldig sprogkode for undertekst.",
  "error.reason.SUBTITLES_SUBTITLE_PLUGIN_PROVIDER_TYPE_NOT_FOUND":
    "Intet installeret undertekstplugin håndterer denne udbydertype.",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_CONFIG_FIELD_REQUIRED":
    "Mindst ét konfigurationsfelt for undertekstudbyderen skal angives.",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_CONFIG_JSON_INVALID":
    "Undertekstudbyderens indstillinger skal være et gyldigt JSON-objekt.",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_CONFIG_NAME_REQUIRED":
    "Navnet på undertekstudbyderens konfiguration må ikke være tomt.",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_CONFIG_NOT_FOUND":
    "Undertekstudbyderens konfiguration blev ikke fundet.",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_NOT_NOT_FOUND":
    "Denne undertekstudbyder er ikke konfigureret.",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_TYPE_REQUIRED":
    "Undertekstudbyderens type må ikke være tom.",
  "error.reason.SUBTITLES_SUBTITLE_SIDECAR_CHANGED_DURING_CONTENT_PROBE":
    "Undertekstens ledsagefil blev ændret under indholdskontrollen.",
  "error.reason.SUBTITLES_SUBTITLE_SIDECAR_EXCEEDS_CONTENT_PROBE_SIZE_LIMIT":
    "Undertekstens ledsagefil overskrider størrelsesgrænsen for indholdskontrol.",
  "error.reason.SUBTITLES_SUBTITLE_SIDECAR_INVALID":
    "Undertekstens ledsagefil skal være en almindelig fil.",
  "error.reason.SUBTITLES_TITLE_NOT_FOUND": "Titlen blev ikke fundet.",
  "error.reason.TITLE_NOT_FOUND": "Titlen blev ikke fundet.",
  "error.reason.WORKFLOW_ACQUISITION_RECEIPT_REQUIRED":
    "Livscyklussøgning kræver en accepteret kvittering for kørslen af dens anskaffelsesjob.",
  "error.reason.WORKFLOW_CLEANUP_IDENTITY_REQUIRED":
    "Manuel oprydning kræver titel og facet.",
  "error.reason.WORKFLOW_DOWNLOAD_AWAITING_RETRY_RECONCILIATION":
    "Downloaden afventer afstemning af nyt forsøg.",
  "error.reason.WORKFLOW_DOWNLOAD_BINDING_CHANGED_DURING_RETRY":
    "Downloadens binding blev ændret under det nye forsøg; afstemning er påkrævet.",
  "error.reason.WORKFLOW_DOWNLOAD_IDENTITY_UNRESOLVED":
    "Denne download har endnu ingen stabil identitet; dens kilder forbliver tilbageholdt.",
  "error.reason.WORKFLOW_DOWNLOAD_RETRY_OWNERSHIP_LOST":
    "Det nye forsøg på download ejer ikke længere dette job.",
  "error.reason.WORKFLOW_DOWNLOAD_SUBMISSION_NOT_FOUND":
    "Downloadindsendelsen blev ikke fundet.",
  "error.reason.WORKFLOW_IMPORT_NOT_FOUND": "Importen blev ikke fundet.",
  "error.reason.WORKFLOW_IMPORT_RELEASE_STALE":
    "Importen blev ændret, mens dens frigivelse blev anmodet om; opdater køen.",
  "error.reason.WORKFLOW_IMPORT_RETRY_DOWNLOAD_NOT_FOUND":
    "Downloaden til det nye importforsøg blev ikke fundet.",
  "error.reason.WORKFLOW_IMPORT_RUNNING":
    "Denne download er stadig ved at blive importeret; frigiv dens kilder, når det er færdigt.",
  "error.reason.WORKFLOW_IMPORT_SOURCES_HELD":
    "En anden import af denne download holder dens kilder; opdater køen.",
  "error.reason.WORKFLOW_OPERATION_NOT_FOUND": "Handlingen blev ikke fundet.",
  "error.reason.WORKFLOW_PASSWORD_RETRY_AWAITING_RECONCILIATION":
    "Nyt forsøg med adgangskode afventer afstemning; bindingen er bevaret.",
  "error.reason.WORKFLOW_RETRY_DOWNLOAD_MISMATCH":
    "Svaret på det nye forsøg hører til en anden download; afstemning er påkrævet.",
  "error.reason.WORKFLOW_RETRY_PROGRESS_CONFLICT":
    "Svaret på det nye forsøg er i konflikt med den observerede status; afstemning er påkrævet.",
  "error.reason.WORKFLOW_SOURCE_CLEANUP_ALREADY_CLAIMED":
    "Kildeoprydningen ejer allerede denne download.",
  "error.ruleUnknownInputPath":
    "Ukendt inputsti i reglen: {{path}}. Vælg et dokumenteret felt.",
  "error.ruleDynamicInputPath":
    "Denne inputsti i reglen kan ikke fastslås statisk: {{path}}. Angiv feltet direkte.",
  "error.rulePackageRequired": "Reglen skal erklære sin tildelte pakke.",
  "error.ruleInputImportUnsupported":
    "Henvis direkte til reglens input i stedet for at importere det under et andet navn.",
  "error.ruleActionValueNotLiteral":
    "Giv dette hoved en ren literal værdi: en streng i anførselstegn, et heltal for set_lease_days eller en liste af strenge i anførselstegn for hoveder til mærker og lydsprog.",
  "error.ruleActionValueInvalid":
    "Dette hoveds værdi er ugyldig: et navn må ikke være tomt, mærker skal være gyldige mærkenavne, en lejeaftale er 0 til 3650 dage, og værdier for overvågning og sprog skal være nogle, Scryer tilbyder.",
  "error.ruleActionUnknownQualityProfile":
    "Ingen kvalitetsprofil har dette navn, så reglen kan ikke anvende den.",
  "error.ruleActionUndefinedTag":
    "Dette mærke er ikke defineret under Indstillinger › Mærker, så det udelades, når reglen anvendes.",
  "settings.regoSnippet.shapeRequest":
    "Angiv den lejeaftale, en godkendelse skriver, når en betingelse er opfyldt.",
  "settings.regoSnippet.tagRequest":
    "Sæt mærke på den anmodede titel, når en betingelse er opfyldt.",
  "error.ruleHostHelperRedefined":
    "days_since leveres af Scryer og kan ikke omdefineres. Giv din egen hjælpefunktion et andet navn.",
  "error.ruleUnreferencedRule":
    "Denne regel er ikke en handling, og intet andet i kilden bruger den. Kontrollér stavningen, hvis den skulle have været en handling.",
  "error.ruleMatchRequired":
    "Definer en boolesk match-regel for denne livscyklusmatcher.",
  "error.ruleVoteRequired":
    "Definer en stemme (approve, deny eller manual), en værdi, der former godkendelsen, eller add_tags for denne anmodningsregel.",
  "error.reason.INTERFACE_ACTION_DEFINITION_CONFLICT":
    "Vælg en handling eller en handlingssekvens, ikke begge.",
  "error.reason.INTERFACE_ACTION_DEFINITION_REQUIRED":
    "Vælg en handling eller en handlingssekvens.",
  "error.reason.INTERFACE_ACTION_SEQUENCE_INPUT_REQUIRED":
    "Brug et input til handlingssekvens for at oprette en sekvens.",
  "error.reason.INTERFACE_ACTION_SCHEMA_VERSION_INVALID":
    "Skemaversionen for handlingssekvensen kan ikke være negativ.",
  "error.reason.INTERFACE_ACTION_UNMONITOR_PARAMETERS_INVALID":
    "Et trin til fjernelse af overvågning accepterer kun indstillingen for underordnede.",
  "error.reason.INTERFACE_ACTION_UNMONITOR_DESCENDANTS_REQUIRED":
    "Vælg, om trinnet til fjernelse af overvågning omfatter underordnede.",
  "error.reason.INTERFACE_ACTION_QUALITY_PARAMETERS_INVALID":
    "Et kvalitetsprofiltrin accepterer kun en målprofil.",
  "error.reason.INTERFACE_ACTION_QUALITY_PROFILE_REQUIRED":
    "Vælg en målkvalitetsprofil for trinnet.",
  "error.reason.INTERFACE_ACTION_SEARCH_PARAMETERS_INVALID":
    "Et søgetrin accepterer kun en søgebetingelse.",
  "error.reason.INTERFACE_ACTION_SEARCH_CONDITION_REQUIRED":
    "Vælg en søgebetingelse for trinnet.",
  "error.reason.INTERFACE_ACTION_TAG_PARAMETERS_INVALID":
    "Et mærketrin accepterer kun mærker.",
  "error.reason.INTERFACE_ACTION_TAGS_REQUIRED": "Vælg mærker for trinnet.",
  "error.reason.INTERFACE_ACTION_PARAMETERS_UNEXPECTED":
    "Dette handlingstrin accepterer ikke parametre.",
  "error.reason.INTERFACE_REQUEST_SAMPLE_LEASE_CONFLICT":
    "Vælg en varighed for forhåndsvisningens lejeaftale eller en ubegrænset lejeaftale, ikke begge.",
  "error.reason.INTERFACE_MINIMUM_AVAILABILITY_INVALID":
    "Vælg tilgængeligheden annonceret, i biografen eller udgivet.",
  "error.reason.INTERFACE_MINIMUM_AVAILABILITY_FACET_UNSUPPORTED":
    "Minimumstilgængelighed kan kun angives for en film.",
  "error.reason.INTERFACE_SEASON_FOLDERS_FACET_UNSUPPORTED":
    "Sæsonmapper kan kun angives for serier eller anime.",
  "error.reason.INTERFACE_RELEASE_NUMBERING_FACET_UNSUPPORTED":
    "Udgivelsesnummerering kan kun angives for serier eller anime.",
  "error.reason.INTERFACE_LIBRARY_NUMBERING_FACET_UNSUPPORTED":
    "Biblioteksnummerering kan kun angives for serier eller anime.",
  "error.reason.INTERFACE_MONITOR_SELECTION_FACET_UNSUPPORTED":
    "Avanceret overvågning kan kun angives for serier eller anime.",
  "error.reason.INTERFACE_MONITOR_SELECTION_REQUIRED":
    "Vælg mindst én sæson eller seriefilm til avanceret overvågning.",
  "error.reason.INTERFACE_MONITOR_SELECTION_MODE_INVALID":
    "Brug avanceret overvågning til at vælge sæsoner eller seriefilm.",
  "error.reason.INTERFACE_METADATA_LANGUAGE_UNSUPPORTED":
    "Vælg et understøttet metadatasprog.",
  "error.reason.INTERFACE_SEARCH_OPTIONS_LIMIT_EXCEEDED":
    "Vælg højst 32 søgeindstillinger.",
  "error.reason.INTERFACE_SEARCH_ALIAS_INVALID":
    "Søgealiasser skal indeholde mellem 1 og 200 tegn uden kontroltegn.",
  "error.reason.INTERFACE_ROOT_FOLDER_NOT_FOUND":
    "Vælg en konfigureret biblioteksrodmappe.",
  "error.reason.INTERFACE_ROOT_FOLDER_LIBRARY_MISMATCH":
    "Vælg en rodmappe i titlens bibliotek.",
  "error.reason.INTERFACE_TITLE_LIBRARY_UNAVAILABLE":
    "Titlens bibliotek er ikke tilgængeligt.",
  "error.reason.INTERFACE_SEARCH_LANGUAGE_UNSUPPORTED":
    "Vælg et understøttet søgesprog.",
  "error.reason.INTERFACE_CONFIG_JSON_INVALID":
    "Konfigurationen skal være gyldig JSON.",
  "error.reason.INTERFACE_NOTIFICATION_JSON_INVALID":
    "Notifikationskonfigurationen skal være gyldig JSON.",
  "error.reason.INTERFACE_LOGIN_FORM_REQUIRED":
    "Aktivér formularlogin, før du aktiverer login med medieserver.",
  "error.reason.INTERFACE_OAUTH_SESSION_REQUIRED":
    "Brug en OAuth-session til denne handling.",
  "error.reason.INTERFACE_BROWSE_DIRECTORY_MISSING": "Mappen findes ikke.",
  "error.reason.INTERFACE_BROWSE_DIRECTORY_UNREADABLE":
    "Mappen kan ikke læses.",
  "error.reason.INTERFACE_BROWSE_DIRECTORY_UNAVAILABLE":
    "Mappen kan ikke åbnes.",
  "error.reason.INTERFACE_RULE_ACTION_INVALID":
    "Definitionen af livscyklushandlingen er ugyldig.",
  "error.reason.INTERFACE_REQUEST_RULE_SAMPLE_INVALID":
    "Eksemplet for anmodningsreglen er ugyldigt.",
  "error.reason.INTERFACE_ACQUISITION_SCOPE_INVALID":
    "Automatisk søgning kræver en titel og eventuelt en sæson uden filtre for ønskede elementer.",
  "error.reason.INTERFACE_BROWSE_PATH_NOT_ABSOLUTE":
    "Vælg en absolut mappesti.",
  "error.reason.INTERFACE_BROWSE_PATH_NOT_DIRECTORY": "Vælg en mappe.",
  "error.reason.FOLDER_CREATE_NAME_REQUIRED": "Angiv et mappenavn.",
  "error.reason.FOLDER_CREATE_NAME_RESERVED":
    "Det navn er reserveret og kan ikke bruges til en mappe.",
  "error.reason.FOLDER_CREATE_NAME_INVALID_CHARACTERS":
    'Mappenavne må ikke indeholde / \\ : * ? " < > | eller kontroltegn.',
  "error.reason.FOLDER_CREATE_NAME_TRAILING_DOT":
    "Mappenavne må ikke slutte med et punktum.",
  "error.reason.FOLDER_CREATE_NAME_HIDDEN":
    "Mappenavne må ikke starte med et punktum, fordi mappen så bliver skjult.",
  "error.reason.FOLDER_CREATE_NAME_TOO_LONG":
    "Det navn er for langt til dette drev.",
  "error.reason.FOLDER_CREATE_NAME_NOT_ALLOWED":
    "Dette drev accepterer ikke det navn. Prøv et enklere.",
  "error.reason.FOLDER_CREATE_PARENT_NOT_ABSOLUTE": "Vælg en absolut mappesti.",
  "error.reason.FOLDER_CREATE_PARENT_MISSING":
    "Mappen, du er i, findes ikke længere eller kan ikke nås.",
  "error.reason.FOLDER_CREATE_PARENT_NOT_DIRECTORY":
    "Stien, du er i, er en fil, ikke en mappe.",
  "error.reason.FOLDER_CREATE_ALREADY_EXISTS":
    "Der findes allerede en fil eller mappe med det navn her. Nogle drev behandler navne med store og små bogstaver som ens.",
  "error.reason.FOLDER_CREATE_PERMISSION_DENIED":
    "Scryer har ikke tilladelse til at oprette mapper her. Kontrollér mappens tilladelser for den bruger, Scryer kører som (PUID og PGID i Docker).",
  "error.reason.FOLDER_CREATE_READ_ONLY":
    "Dette drev er skrivebeskyttet. Hvis Scryer kører i Docker, så kontrollér, at volumen ikke er monteret skrivebeskyttet (:ro).",
  "error.reason.FOLDER_CREATE_DISK_FULL":
    "Drevet er fuldt, eller dets lagerkvote er brugt op.",
  "error.reason.FOLDER_CREATE_FOLDER_FULL":
    "Denne mappe indeholder allerede så mange undermapper, som drevet tillader.",
  "error.reason.FOLDER_CREATE_NOT_SUPPORTED":
    "Denne placering understøtter ikke oprettelse af mapper.",
  "error.reason.FOLDER_CREATE_DRIVE_UNAVAILABLE":
    "Drevet eller netværksdrevet svarer ikke. Kontrollér, at det er tilsluttet og monteret.",
  "error.reason.FOLDER_CREATE_FAILED":
    "Scryer kunne ikke oprette mappen. Serverloggen har detaljerne.",
  "error.reason.INTERFACE_CATALOG_FILTER_BLANK":
    "Poster i katalogfilteret må ikke være tomme.",
  "error.reason.INTERFACE_CATALOG_RATING_INVALID":
    "Vælg en minimumsvurdering mellem 0 og 10.",
  "error.reason.INTERFACE_CATALOG_TAG_FILTER_INVALID":
    "Vælg gyldige katalogmærker.",
  "error.reason.INTERFACE_CATALOG_YEARS_INVALID":
    "Minimumsåret kan ikke være større end maksimumsåret.",
  "error.reason.INTERFACE_CONFIG_KEY_REQUIRED": "Angiv en konfigurationsnøgle.",
  "error.reason.INTERFACE_CONFIG_NUMBER_INVALID":
    "Angiv et gyldigt endeligt tal.",
  "error.reason.INTERFACE_CONFIG_VALUE_AMBIGUOUS":
    "Angiv præcis én konfigurationsværdi.",
  "error.reason.INTERFACE_CONFIG_VALUE_OUT_OF_RANGE":
    "Konfigurationsværdien er uden for det tilladte interval.",
  "error.reason.INTERFACE_CUSTOM_JOB_ID_REQUIRED":
    "Vælg det brugerdefinerede job, der skal køres.",
  "error.reason.INTERFACE_CUSTOM_JOB_ID_UNEXPECTED":
    "Et id for brugerdefineret job kan kun bruges med et brugerdefineret job.",
  "error.reason.INTERFACE_DISCOVERY_FACET_UNSUPPORTED":
    "Vælg en understøttet medietype.",
  "error.reason.INTERFACE_DISCOVERY_FILTER_BLANK":
    "Poster i opdagelsesfilteret må ikke være tomme.",
  "error.reason.INTERFACE_DISCOVERY_LIMIT_INVALID":
    "Vælg et gyldigt antal resultater pr. sektion.",
  "error.reason.INTERFACE_DISCOVERY_SECTION_BLANK":
    "Vælg en opdagelsessektion at åbne.",
  "error.reason.INTERFACE_DISCOVERY_RATING_INVALID":
    "Vælg en minimumsvurdering mellem 0 og 10.",
  "error.reason.INTERFACE_DISCOVERY_SURFACE_UNSUPPORTED":
    "Vælg en understøttet opdagelsesflade.",
  "error.reason.INTERFACE_DISCOVERY_YEARS_INVALID":
    "Minimumsåret kan ikke være større end maksimumsåret.",
  "error.reason.INTERFACE_DOWNLOAD_CLIENT_NOT_FOUND":
    "Downloadklienten blev ikke fundet.",
  "error.reason.INTERFACE_DOWNLOAD_CLIENT_PROVIDER_MISMATCH":
    "Den valgte downloadklient bruger en anden udbydertype.",
  "error.reason.INTERFACE_DOWNLOAD_ID_INVALID": "Download-id'et er ugyldigt.",
  "error.reason.INTERFACE_HISTORY_EVENT_TYPE_INVALID":
    "Vælg en understøttet hændelsestype for titelhistorik.",
  "error.reason.INTERFACE_IDEMPOTENCY_KEY_DUPLICATE":
    "Hver anmodning skal have en unik idempotensnøgle.",
  "error.reason.INTERFACE_IDEMPOTENCY_KEY_REQUIRED":
    "En idempotensnøgle er påkrævet.",
  "error.reason.INTERFACE_IMPORT_LIBRARY_FACET_MISMATCH":
    "Det valgte bibliotek har en anden medietype.",
  "error.reason.INTERFACE_IMPORT_MAPPING_DUPLICATE":
    "Hver kilderodmappe kan kun tilknyttes én gang.",
  "error.reason.INTERFACE_IMPORT_MAPPING_FACET_MISMATCH":
    "Tilknytningen har en uforenelig medietype.",
  "error.reason.INTERFACE_IMPORT_MAPPING_INCOMPLETE":
    "Tilknyt alle kilderodmapper, før du fortsætter.",
  "error.reason.INTERFACE_IMPORT_MAPPING_REQUIRED":
    "Tilslut en kilde, eller tilføj en tilknytning.",
  "error.reason.INTERFACE_IMPORT_MAPPING_ROOT_UNKNOWN":
    "Opret forbindelse igen for at finde kilderodmappen, før du tilknytter den.",
  "error.reason.INTERFACE_IMPORT_MAPPING_SOURCE_INCOMPLETE":
    "Kildetilknytningen kræver en kildenøgle og -type.",
  "error.reason.INTERFACE_IMPORT_MAPPING_SOURCE_MISMATCH":
    "Tilknytningen passer ikke til den tilsluttede kilde.",
  "error.reason.INTERFACE_IMPORT_MAPPING_SOURCE_UNSELECTED":
    "Tilknytningen henviser til en kilde, der ikke blev valgt.",
  "error.reason.INTERFACE_IMPORT_PROWLARR_SOURCE_CONFLICT":
    "Vælg én Prowlarr-kilde.",
  "error.reason.INTERFACE_IMPORT_ROOT_LIBRARY_MISMATCH":
    "Vælg en rodmappe, der hører til det valgte bibliotek.",
  "error.reason.INTERFACE_IMPORT_SOURCE_NOT_READY":
    "Vent, til søgningen efter kilder er færdig, før du fortsætter.",
  "error.reason.INTERFACE_IMPORT_SOURCE_REQUIRED":
    "Tilslut mindst én Arr- eller Prowlarr-kilde.",
  "error.reason.INTERFACE_IMPORT_URL_REQUIRED":
    "Angiv Arr-instansens basis-URL.",
  "error.reason.INTERFACE_INDEXER_ERROR_LIMIT_INVALID":
    "Vælg mellem 1 og 100 indekserfejl.",
  "error.reason.INTERFACE_INTERACTIVE_SESSION_REQUIRED":
    "Log ind med en interaktiv session for at fortsætte.",
  "error.reason.INTERFACE_LIST_EPISODE_POLICY_INVALID":
    "Vælg én afsnitspolitik for en serie- eller animeliste.",
  "error.reason.INTERFACE_LIST_EXCLUSIONS_INVALID":
    "Vælg gyldige kanoniske undtagelser.",
  "error.reason.INTERFACE_LIST_EXCLUSION_TARGET_REQUIRED":
    "Vælg den liste, der skal udelukkes.",
  "error.reason.INTERFACE_LIST_FACET_REQUIRED":
    "Vælg en medietype for dette listefilter.",
  "error.reason.INTERFACE_LIST_LANGUAGE_UNSUPPORTED":
    "Vælg et understøttet originalsprog.",
  "error.reason.INTERFACE_LIST_NOT_PUBLIC":
    "Kun offentlige lister kan følges her.",
  "error.reason.INTERFACE_LIST_RATING_LIMIT_EXCEEDED":
    "Reducer antallet af filtre for minimumsvurdering.",
  "error.reason.INTERFACE_LIST_RATING_OUT_OF_RANGE":
    "Vælg en minimumsvurdering inden for kildens skala.",
  "error.reason.INTERFACE_LIST_RATING_SCALE_REQUIRED":
    "Vælg en skala for vurderingsfilteret.",
  "error.reason.INTERFACE_LIST_RATING_SOURCE_UNSUPPORTED":
    "Vælg en understøttet vurderingskilde.",
  "error.reason.INTERFACE_LIST_RATING_VALUE_REQUIRED":
    "Angiv en værdi for vurderingsfilteret.",
  "error.reason.INTERFACE_LOCATION_DESTINATION_INVALID":
    "Vælg en destinationssti eller en rodmappe, ikke begge.",
  "error.reason.INTERFACE_LOCATION_TARGET_INVALID":
    "Vælg enten titler eller en biblioteksrodmappe.",
  "error.reason.INTERFACE_LOGIN_MFA_CONFLICT":
    "Vælg ensartede MFA-krav for denne loginmetode.",
  "error.reason.INTERFACE_LOGIN_MFA_REQUIRED":
    "Vælg et MFA-krav for Jellyfin-login.",
  "error.reason.INTERFACE_LIFECYCLE_RULE_NOT_FOUND":
    "Livscyklusreglen blev ikke fundet.",
  "error.reason.INTERFACE_METADATA_DATE_INVALID":
    "Angiv en gyldig metadatadato.",
  "error.reason.INTERFACE_METADATA_ID_INVALID": "Angiv et gyldigt metadata-id.",
  "error.reason.INTERFACE_NOTIFICATION_CHANNEL_NOT_FOUND":
    "Notifikationskanalen blev ikke fundet.",
  "error.reason.INTERFACE_PROXY_PROTOCOL_UNSUPPORTED":
    "Vælg en understøttet proxyprotokol.",
  "error.reason.INTERFACE_PROXY_PROVIDER_UNSUPPORTED":
    "Vælg en understøttet proxyudbyder.",
  "error.reason.INTERFACE_PROXY_TIMEOUT_INVALID":
    "Anmodningens timeout skal være positiv.",
  "error.reason.INTERFACE_QUALITY_PROFILE_ID_REQUIRED":
    "Angiv et id for kvalitetsprofilen.",
  "error.reason.INTERFACE_QUALITY_PROFILE_NAME_REQUIRED":
    "Angiv et navn for kvalitetsprofilen.",
  "error.reason.INTERFACE_QUALITY_PROFILE_PACK_MIN_MISSING_EPISODES_INVALID":
    "Angiv mindst 1 som minimum for manglende afsnit for en pakke.",
  "error.reason.INTERFACE_QUALITY_PROFILE_SERIES_PACK_MIN_MISSING_PERCENT_INVALID":
    "Angiv en procentdel fra 0 til 100 for pakker med flere sæsoner.",
  "error.reason.INTERFACE_QUALITY_PROFILE_TIERS_REQUIRED":
    "Tilføj mindst ét kvalitetsniveau.",
  "error.reason.INTERFACE_QUALITY_PROFILE_VALUE_INVALID":
    "Angiv en gyldig værdi for kvalitetsprofilen.",
  "error.reason.INTERFACE_RELEASE_EXTRA_INVALID":
    "Ekstra data for udgivelsen skal være et JSON-objekt.",
  "error.reason.INTERFACE_RELEASE_SEARCH_EPISODE_INCOMPLETE":
    "Vælg både en sæson og et afsnit.",
  "error.reason.INTERFACE_RELEASE_SEARCH_MOVIE_SCOPE_INVALID":
    "En søgning efter en seriefilm kan ikke omfatte en sæson eller et afsnit.",
  "error.reason.INTERFACE_RELEASE_SEARCH_QUERY_UNSUPPORTED":
    "Denne søgning tager en titel, ikke fritekst. Kør en fritekstsøgning som en interaktiv søgning i stedet.",
  "error.reason.INTERFACE_RELEASE_SEARCH_TITLE_REQUIRED":
    "Vælg en titel at søge efter udgivelser til.",
  "error.reason.INTERFACE_REQUEST_LEASE_CONFLICT":
    "Vælg en varighed for lejeaftalen eller en ubegrænset lejeaftale, ikke begge.",
  "error.reason.INTERFACE_RESERVED_TAG":
    "Brug titelindstillingerne til at ændre reserverede mærker.",
  "error.reason.INTERFACE_RESTORE_SETUP_REQUIRED":
    "Gendannelse er kun tilgængelig, før opsætningen er fuldført.",
  "error.reason.INTERFACE_RESTORE_UNAVAILABLE":
    "Gendannelse er ikke tilgængelig for denne installation.",
  "error.reason.INTERFACE_RESTORE_UPLOAD_ID_INVALID":
    "Undersøg gendannelsespakken igen, før du fortsætter.",
  "error.reason.INTERFACE_RESTORE_UPLOAD_INVALID":
    "Den uploadede gendannelsespakke er ugyldig.",
  "error.reason.INTERFACE_RESTORE_UPLOAD_NOT_FOUND":
    "Gendannelsesuploaden blev ikke fundet. Undersøg pakken igen.",
  "error.reason.INTERFACE_ROOT_FOLDER_REQUIRED": "Vælg en rodmappe.",
  "error.reason.INTERFACE_RULE_EXCLUSION_SUBJECT_REQUIRED":
    "Vælg et subjekt for undtagelser af afsnit eller sæsoner.",
  "error.reason.INTERFACE_RULE_PREVIEW_TARGET_CONFLICT":
    "Vælg en gemt regel eller en ikke-gemt matcher, ikke begge.",
  "error.reason.INTERFACE_RULE_PREVIEW_TARGET_REQUIRED":
    "Vælg en gemt regel, eller angiv en kladde med dens handling.",
  "error.reason.INTERFACE_RULE_SCOPE_CONFLICT":
    "Vælg titler eller et bibliotek, ikke begge.",
  "error.reason.INTERFACE_RULE_SCOPE_REQUIRED":
    "Vælg titler eller et bibliotek at forhåndsvise.",
  "error.reason.INTERFACE_RULE_SOURCE_REQUIRED":
    "Angiv reglens kilde for at forhåndsvise denne matcher.",
  "error.reason.INTERFACE_RULE_SUBJECT_SELECTION_INVALID":
    "Vælg titler, når du vælger subjekter, uden at vælge et bibliotek.",
  "error.reason.INTERFACE_SCRIPT_ACKNOWLEDGEMENT_REQUIRED":
    "Bekræft, at det indlejrede shellscript skal køres.",
  "error.reason.INTERFACE_SCRIPT_NOT_FOUND": "Scriptet blev ikke fundet.",
  "error.reason.INTERFACE_SCRIPT_PATH_NOT_ABSOLUTE":
    "Scriptets sti skal være absolut.",
  "error.reason.INTERFACE_SCRIPT_PATH_REQUIRED":
    "Angiv en sti til en scriptfil.",
  "error.reason.INTERFACE_SCRIPT_SCHEDULE_INCOMPLETE":
    "Udfyld de felter, der kræves for denne tidsplan.",
  "error.reason.INTERFACE_SCRIPT_TRIGGER_IMMUTABLE":
    "Opret et nyt script for at bruge en anden udløser.",
  "error.reason.INTERFACE_SCRIPT_TYPE_INVALID":
    "Vælg en understøttet type efterbehandlingsscript.",
  "error.reason.INTERFACE_SUBTITLE_DELETE_CONFIRMATION_REQUIRED":
    "Forhåndsvis og bekræft undertekstfilerne, før du sletter dem.",
  "error.reason.INTERFACE_TAG_NOT_FOUND": "Titelmærket blev ikke fundet.",
  "error.reason.INTERFACE_TIMESTAMP_INVALID": "Angiv et gyldigt tidsstempel.",
  "error.reason.INTERFACE_UPGRADE_INELIGIBLE":
    "Denne installation er ikke berettiget til den anmodede opgradering.",
  "error.libraryScanAlreadyRunning": "En biblioteksscanning kører allerede.",
  "error.externalImportSessionGone":
    "Denne importsession er udløbet. Opret forbindelse igen for at fortsætte.",
  "error.tagAlreadyExists": "Der findes allerede et mærke med dette navn.",
  "error.ruleTargetsPerson":
    "Det kræver tilladelse til at administrere tilladelser at bruge anmoderfelter i en regel.",
  "error.rulePackUpToDate": "Denne regelpakke er allerede opdateret.",
  "error.lifecycleArmCountMismatch":
    "Antallet af kandidater er ændret. Gennemgå og bekræft det aktuelle antal igen.",
  "error.mfaStepUpRequired":
    "Verificeringen af indstillinger er udløbet. Angiv en kode fra din godkendelsesapp for at fortsætte.",
  "error.reauthenticationRequired": "Bekræft din identitet for at fortsætte.",
  "error.rateLimited": "For mange anmodninger. Prøv igen om lidt.",
  "error.authenticationRequired": "Log ind for at fortsætte.",
  "error.internal": "Intern serverfejl",
  "error.internalReference": "Intern serverfejl. Reference-id: {{id}}",
  "error.disconnected": "Afbrudt",
  "httpRelease.refusal.detailsUnavailable":
    "Denne udgivelses detaljer er ikke længere tilgængelige. Søg igen for at hente den.",
  "httpRelease.refusal.live":
    "Denne udgivelse er en livestream, som ikke kan downloades.",
  "httpRelease.refusal.upcoming":
    "Denne udgivelse er ikke offentliggjort endnu.",
  "httpRelease.refusal.removed": "Denne udgivelse er fjernet af udbyderen.",
  "httpRelease.refusal.unsupportedTransport":
    "Denne udgivelse tilbydes ikke i en form, som HTTP-downloaderen kan hente.",
  "httpRelease.refusal.separateTracks":
    "Denne udgivelse tilbydes kun som separate lyd- og videospor, som ikke kan kombineres.",
  "httpRelease.refusal.noMediaResource":
    "Denne udgivelse har ingen mediefil at downloade.",
  "httpRelease.refusal.noSubtitleResource":
    "Der tilbydes ingen undertekster på et ønsket sprog for denne udgivelse.",
  "httpRelease.refusal.noAudioResource":
    "Ingen medieressource opfylder de påkrævede lydsprog.",
  "httpRelease.refusal.unsupportedAuth":
    "Denne ressource kræver login hos udbyderen, som HTTP-downloaderen ikke kan levere.",
  "httpRelease.refusal.unknownContainer":
    "Det downloadede indhold kunne ikke identificeres som en understøttet videocontainer. Den delvise fil blev bevaret.",
  "httpRelease.refusal.destinationExists":
    "Destinationen findes allerede. Eksisterende filer blev ikke rørt.",
  "httpRelease.refusal.publicationFailed":
    "Downloaden kunne ikke offentliggøres sikkert på dette filsystem. Den delvise fil blev bevaret.",
  "httpRelease.refusal.recoveryUnverified":
    "Det eksisterende output kunne ikke verificeres mod denne download. Det blev bevaret til inspektion.",
  "palette.title": "Farvepalet",
  "palette.description": "Vælg et udseende for din konto på alle enheder.",
  "palette.scryerDefault": "Scryer-standard",
  "palette.slate": "Skifer",
  "palette.ocean": "Hav",
  "palette.forest": "Skov",
  "palette.plum": "Blomme",
  "palette.ember": "Glød",
  "palette.graphite": "Grafit",
  "palette.papyrus": "Papyrus",
  "palette.choose": "Vælg farvepalet",
  "palette.saveFailed":
    "Dit udseende kunne ikke gemmes. Dit tidligere valg er gendannet.",
  "titleDelete.refusal.selection": "Vælg titler uden dubletter.",
  "titleDelete.refusal.busy": "En sletning kører allerede.",
  "titleDelete.refusal.preview":
    "Opdater forhåndsvisningen af sletningen, og bekræft den.",
  "titleDelete.refusal.confirmation":
    "Skriv DELETE for at bekræfte sletningen.",
  "titleDelete.refusal.boundary":
    "Titelmappen skal ligge inde i en biblioteksrodmappe, ikke være selve rodmappen.",
  "titleDelete.refusal.ownership":
    "Ejerskabet af mappen kunne ikke verificeres. Filerne blev bevaret.",
  "titleDelete.refusal.layout":
    "Mappen eller dens indhold er ikke sikker at slette som én titel.",
  "titleDelete.refusal.unavailable":
    "En biblioteksrodmappe er ikke tilgængelig. Genopret adgangen, og forhåndsvis igen.",
  "titleDelete.refusal.outsideRoots":
    "Filstien ligger uden for alle konfigurerede biblioteksrodmapper. Ret biblioteksrodmapperne eller titelmappen, og forhåndsvis igen.",
  "queue.attention.downloadPasswordRetry":
    "Et nyt forsøg med downloadadgangskode afventer afstemning. Fjern denne download, hvis klienten ikke længere har jobbet.",
  "titleDelete.refusal.recycle":
    "Titlen blev slettet, men nogle poster i papirkurven kunne ikke tømmes.",
  "titleDelete.refusal.retry":
    "Oprydningen i kataloget mislykkedes. Hent en ny forhåndsvisning, før du prøver igen.",
  "settings.downloadClientHttpDownloadDir": "Downloadmappe",
  "settings.downloadClientHttpDownloadDirHelp":
    "Hvor færdige filer og deres delvise filer skrives, set fra Scryer. Scryer holder denne downloaders kø i en .scryer-http-mappe inde i den.",
  "settings.downloadClientHttpMaxConcurrentDownloads": "Samtidige downloads",
  "settings.downloadClientHttpMaxConcurrentDownloadsHelp":
    "Hvor mange udgivelser der downloades på én gang (1 til 8).",
  "settings.downloadClientHttpMaxConnectionsPerHost": "Forbindelser pr. vært",
  "settings.downloadClientHttpMaxConnectionsPerHostHelp":
    "Hvor mange downloads der må hente fra den samme server på én gang (1 til 8).",
  "settings.downloadClientHttpBandwidthLimit": "Båndbreddegrænse (KiB/s)",
  "settings.downloadClientHttpBandwidthLimitHelp":
    "Begrænser download til denne maskine, delt af alle downloads i denne klient. Tom eller 0 betyder ubegrænset.",
  "settings.downloadClientTorboxApiKey": "API-token",
  "settings.downloadClientTorboxApiKeyHelp": "TorBox-kontoens API-token.",
  "settings.downloadClientTorboxCachedOnly": "Kun cachelagrede",
  "settings.downloadClientTorboxCachedOnlyHelp":
    "Afvis downloads, som TorBox ikke allerede har i cachen.",
  "httpRelease.refusal.filePathInvalid":
    "En fil i denne download har en sti, der ikke kan gemmes i dens downloadmappe.",
  "httpRelease.refusal.tooManyFiles":
    "Denne download har flere filer, end én download må indeholde.",
  "httpRelease.refusal.linkKeyInvalid":
    "En fil i denne download har ingen brugbar linkreference.",
  "httpRelease.refusal.linkSourceUnavailable":
    "En fil i denne download kræver et link, som denne downloader ikke kan skaffe.",
  "httpRelease.refusal.linkRefused":
    "Serveren blev ved med at afvise downloadlinks til en fil.",
  "httpRelease.refusal.linkUnavailable":
    "Intet downloadlink blev tilgængeligt for en fil.",
  "httpRelease.refusal.diskFull":
    "Disken løb tør for plads, mens en fil blev downloadet.",
  "error.reason.TORBOX_TOKEN_REJECTED": "TorBox afviste API-tokenet.",
  "error.reason.TORBOX_PLAN_RESTRICTED":
    "TorBox-abonnementet omfatter ikke denne funktion.",
  "error.reason.TORBOX_ACTIVE_LIMIT":
    "TorBox-kontoen har nået sin grænse for aktive downloads.",
  "error.reason.TORBOX_COOLDOWN_LIMIT":
    "TorBox-kontoen er i en afkølingsperiode og accepterer endnu ingen nye downloads.",
  "error.reason.TORBOX_MONTHLY_LIMIT":
    "TorBox-kontoen har nået sin månedlige downloadgrænse.",
  "error.reason.TORBOX_HOURLY_LIMIT":
    "Timegrænsen for nye TorBox-downloads er nået.",
  "error.reason.TORBOX_DOWNLOAD_TOO_LARGE":
    "Denne download er større, end TorBox-abonnementet tillader.",
  "error.reason.TORBOX_NOT_CACHED":
    "TorBox har ikke denne download i cachen, og denne klient accepterer kun cachelagrede downloads.",
  "error.reason.TORBOX_INVALID_TORRENT": "TorBox kunne ikke læse torrenten.",
  "error.reason.TORBOX_INVALID_NZB": "NZB'en kunne ikke læses.",
  "error.reason.TORBOX_DUPLICATE_ITEM":
    "Denne download er allerede på TorBox-kontoen.",
  "error.reason.TORBOX_ITEM_NOT_FOUND": "TorBox har ikke dette element.",
  "error.reason.TORBOX_LINK_OFFLINE": "TorBox-downloadlinket er offline.",
  "error.reason.TORBOX_RATE_LIMITED":
    "TorBox begrænser, hvor ofte den accepterer anmodninger.",
  "error.reason.TORBOX_UNAVAILABLE": "TorBox er ikke tilgængelig.",
  "error.reason.TORBOX_FILE_INFECTED":
    "TorBox har markeret en fil i denne download som inficeret.",
  "error.reason.TORBOX_FILE_ZIPPED":
    "TorBox tilbyder kun en fil i denne download som et zip-arkiv.",
  "error.reason.TORBOX_NO_VIDEO_FILE":
    "Denne TorBox-download har ingen videofil.",
  "error.reason.TORBOX_REMOTE_FAILED":
    "TorBox rapporterer, at denne download mislykkedes.",
  "error.reason.TORBOX_ITEM_MISSING": "TorBox har ikke længere denne download.",
  "error.reason.TORBOX_STALLED": "Denne download er gået i stå på TorBox.",
  "error.reason.TORBOX_FILE_PATHS_UNUSABLE":
    "Filnavnene i denne TorBox-download kan ikke gemmes på dette system.",
  "error.reason.TORBOX_SOURCE_MISSING":
    "Denne udgivelse har intet magnetlink, ingen torrentfil og ingen NZB at sende til TorBox.",
  "error.reason.TORBOX_ACTION_UNSUPPORTED":
    "TorBox understøtter ikke denne handling for denne download.",
  "error.reason.TORBOX_JOB_NOT_FOUND":
    "Denne TorBox-klient har ingen sådan download.",
  "error.reason.TORBOX_TOKEN_REQUIRED": "TorBox-klienten har intet API-token.",
  "error.reason.TORBOX_ACCOUNT_TOO_LARGE":
    "TorBox-kontoen indeholder flere elementer, end Scryer kontrollerer en ny download mod. Fjern nogle elementer i TorBox.",
  "settings.publicUrlTitle": "Offentlig URL",
  "settings.publicUrlHelp":
    "Den adresse, som personer og tjenester bruger til at nå Scryer, f.eks. https://scryer.example.com. Kontotilknytning og OAuth bruger en ændring med det samme; adgangsnøgler bruger den, efter at Scryer er genstartet.",
  "settings.publicUrlLabel": "Offentlig URL",
  "settings.publicUrlEnvironmentLocked":
    "Angivet af SCRYER_PUBLIC_URL. Ændr miljøvariablen for at redigere den.",
  "settings.publicUrlInvalid":
    "Den konfigurerede offentlige URL er ugyldig og bruges ikke: {{error}}",
  "settings.publicUrlError.invalid_url":
    "Angiv en absolut http- eller https-URL, f.eks. https://scryer.example.com.",
  "settings.publicUrlError.wildcard_host":
    "Den offentlige URL skal angive én bestemt vært, ikke et jokertegn.",
  "settings.publicUrlError.credentials":
    "Den offentlige URL må ikke indeholde et brugernavn eller en adgangskode.",
  "settings.publicUrlError.query_or_fragment":
    "Den offentlige URL må ikke indeholde en forespørgselsstreng eller et fragment.",
  "settings.publicUrlError.path_not_allowed":
    "Scryer serveres fra roden, så den offentlige URL må ikke indeholde en sti.",
  "settings.publicUrlError.path_mismatch":
    "Den offentlige URLs sti skal være tom eller svare til den basissti, Scryer serveres under.",
  "settings.publicUrlError.environment_locked":
    "Den offentlige URL er angivet af SCRYER_PUBLIC_URL og kan ikke ændres her.",
  "settings.publicUrlError.save_and_reset":
    "Gem en offentlig URL, eller ryd den, ikke begge.",
  "settings.publicUrlError.passkey_acknowledgement_required":
    "Denne ændring får registrerede adgangsnøgler til at holde op med at virke. Bekræft den for at gemme.",
  "settings.publicUrlPasskeyRestart":
    "Adgangsnøgler bruger en ændret offentlig URL, efter at Scryer er genstartet.",
  "settings.publicUrlClear": "Ryd offentlig URL",
  "settings.publicUrlSaved": "Offentlig URL gemt.",
  "settings.publicUrlLoadError": "Kan ikke indlæse den offentlige URL.",
  "settings.publicUrlSaveError": "Kan ikke gemme den offentlige URL.",
  "settings.publicUrlEffectiveValues": "Gældende værdier",
  "settings.publicUrlColumnSetting": "Indstilling",
  "settings.publicUrlColumnValue": "Værdi",
  "settings.publicUrlColumnSource": "Kilde",
  "settings.publicUrlEffective": "Offentlig URL",
  "settings.publicUrlBasePath": "Basissti",
  "settings.publicUrlBindAddress": "Lytteadresse",
  "settings.publicUrlBindPending": "Lytteadresse efter genstart",
  "settings.networkGroupTitle": "Netværk",
  "settings.networkTitle": "Hvem kan nå Scryer",
  "settings.networkHelp":
    "Vælg, om kun denne computer eller også andre computere på dit netværk kan åbne Scryer. Ændringer træder i kraft, når Scryer er genstartet.",
  "settings.networkAdvanced": "Avanceret",
  "settings.networkCustom": "En bestemt adresse på denne computer",
  "settings.networkCustomLabel": "IP-adresse",
  "settings.networkCustomHelp":
    "Angiv en IP-adresse, der tilhører denne computer, f.eks. dens adresse på dit netværk. Scryer beholder sin nuværende port.",
  "settings.networkPinnedEnvironment":
    "Disse kontroller er deaktiveret, fordi SCRYER_BIND i Scryers startkonfiguration tilsidesætter denne indstilling. Udviklingskørsler startet med cargo xtask serve angiver den automatisk. Ændr adressen i din startkonfiguration, og genstart Scryer, eller fjern tilsidesættelsen for at administrere den her.",
  "settings.networkPinnedContainer":
    "Netværksadgang bestemmes af de porte, din container udgiver, så den kan ikke ændres her.",
  "settings.networkClear": "Brug standarden",
  "settings.networkSaved": "Netværksadgang gemt.",
  "settings.networkLoadError": "Kan ikke indlæse netværksadgang.",
  "settings.networkSaveError": "Kan ikke gemme netværksadgang.",
  "settings.networkPendingSource": "Efter genstart",
  "settings.networkRestartPending":
    "Scryer lytter på {{address}}, når den er genstartet.",
  "settings.networkRestartNow": "Genstart nu",
  "settings.networkRestarting": "Genstarter Scryer…",
  "settings.networkRestartUnreachable":
    "Scryer har ikke svaret i 45 sekunder. Hvis du har ændret, hvem der kan nå den, så åbn den på dens nye adresse ({{address}}), eller kontrollér serverens output.",
  "settings.networkRestartFailed": "Kan ikke genstarte Scryer.",
  "settings.networkFallbackTitle":
    "Scryer lytter på {{address}} i stedet for den konfigurerede adresse.",
  "settings.networkFallback.unbindable":
    "Scryer kunne ikke bruge {{address}}, så den kan stadig kun nås fra denne computer. Kontrollér, at adressen tilhører denne computer, og vælg igen.",
  "settings.networkFallback.storedInvalid":
    "Den gemte netværksadresse er ugyldig, så Scryer brugte sin standard. Vælg igen for at erstatte den.",
  "settings.networkFallback.storedUnreadable":
    "Den gemte netværksadresse kunne ikke læses, så Scryer brugte sin standard. Vælg igen for at erstatte den.",
  "settings.publicUrlTrustedProxies": "Betroede proxyer",
  "settings.publicUrlPasskeyRpId": "Adgangsnøglens relying party-id",
  "settings.publicUrlPasskeyRpOrigin": "Adgangsnøglens oprindelse",
  "settings.publicUrlNotSet": "Ikke angivet",
  "settings.publicUrlSourceEnvironment": "Miljø",
  "settings.publicUrlSourceSettings": "Gemte indstillinger",
  "settings.publicUrlSourceDefault": "Standard",
  "settings.publicUrlSourcePublicUrl": "Offentlig URL",
  "settings.publicUrlPasskeyWarningTitle":
    "Eksisterende adgangsnøgler holder op med at virke",
  "settings.publicUrlPasskeyWarningChanged":
    "Adgangsnøgler er registreret til {{rpId}}. Efter næste genstart flytter adgangsnøgler til {{nextRpId}}, og alle eksisterende adgangsnøgler holder op med at kunne logge ind.",
  "settings.publicUrlPasskeyWarningDisabled":
    "Adgangsnøgler er registreret til {{rpId}}. Denne offentlige URL kan ikke bære adgangsnøgler (de kræver et https-domænenavn eller localhost), så efter næste genstart slås adgangsnøgler fra, og alle eksisterende adgangsnøgler holder op med at kunne logge ind.",
  "settings.publicUrlPasskeyWarningCounts":
    "Brugere med adgangsnøgler: {{users}}. Uden en godkendelsesapp som anden faktor: {{passkeyOnly}}. Disse brugere bliver låst ude: de kan slet ikke logge ind, før deres faktorer er nulstillet.",
  "settings.publicUrlPasskeyWarningCountsUnknown":
    "Scryer kunne ikke tælle registrerede adgangsnøgler; gå ud fra, at nogle brugere bliver låst ude.",
  "settings.publicUrlPasskeyWarningRecovery":
    "For at genoprette adgangen kan en administrator, der stadig kan logge ind, åbne {{users}} og bruge {{reset}} for hver udelåst bruger; eller rul den offentlige URL tilbage, og genstart Scryer; eller start Scryer med SCRYER_RECOVERY_ADMIN_PASSWORD for at logge ind som genopretningsadministrator.",
  "settings.publicUrlPasskeyWarningConfirm": "Gem alligevel",
  "settings.pluginSettings": "Plugin-indstillinger",
  "settings.pluginSettingsLoadFailed":
    "Kunne ikke indlæse plugin-indstillinger.",
  "settings.pluginSettingsLoading": "Indlæser plugin-indstillinger…",
  "settings.additionalArchivePasswords": "Yderligere adgangskoder",
  "settings.additionalArchivePasswordsHelp":
    "Én adgangskode pr. linje. Prøves kun, når et arkiv kræver en adgangskode.",
  "settings.pluginSecretSaved":
    "En værdi er gemt. Angiv en erstatning, eller ryd den.",
  "settings.showEnteredPasswords": "Vis indtastede adgangskoder",
  "settings.hideEnteredPasswords": "Skjul indtastede adgangskoder",
  "settings.pluginSettingsSaveFailed": "Kunne ikke gemme plugin-indstillinger.",
  "settings.regoValidationUnavailable":
    "Validering er ikke tilgængelig. Kontrollér din forbindelse, og prøv at gemme igen.",
  "settings.regoValidationFailed":
    "Validering af reglen mislykkedes. Vis fejl.",
  "settings.regoFileAvailability":
    "Kun tilgængelig ved pointgivning af en importeret fil med medieoplysninger. Under udgivelsessøgninger er input.file null; tjek den, før du læser felter.",
  "settings.regoExtraAvailability":
    "Attributter leveret af indekseren. Nøglerne varierer fra indekser til indekser og foreslås ikke.",
  "settings.regoSnippetLabel": "Kodestump",
  "settings.regoHelper.blockScore":
    "Returner standardstraffen for blokering (-10000). Andre pointposter kan stadig opveje denne straf.",
  "settings.regoHelper.sizeGib":
    "Konverter et antal bytes til gibibytes (GiB).",
  "settings.regoHelper.langMatches":
    "Sammenlign en sprogkode med en anden kode eller et understøttet sprogalias.",
  "settings.regoHelper.normalizeSource":
    "Normaliser en kildebetegnelse, f.eks. webdl til WEB-DL.",
  "settings.regoHelper.normalizeCodec":
    "Normaliser en codecbetegnelse, f.eks. x265 til H.265.",
  "settings.regoHelper.lower": "Konverter en streng til små bogstaver.",
  "settings.regoHelper.upper": "Konverter en streng til store bogstaver.",
  "settings.regoHelper.count":
    "Tæl elementer i et array, et sæt eller et objekt eller tegn i en streng.",
  "settings.regoHelper.objectGet":
    "Læs en objektnøgle, og returner standardværdien, hvis den mangler. Brug en navngivet inputoplysning i anmodnings- og livscyklusregler.",
  "settings.regoHelper.startsWith":
    "Returner, om en streng begynder med et præfiks.",
  "settings.regoSnippet.scoreEntry":
    "Tilføj en navngivet pointjustering, når en udgivelsesbetingelse passer.",
  "settings.regoSnippet.tagScore":
    "Tilføj en pointjustering for et titelmærke. Erstat pladsholderne for mærke og point.",
  "settings.regoSnippet.nullableField":
    "Kontrollér, om der er en udgivelsesgruppe, før dens navn sammenlignes med små bogstaver.",
  "settings.regoSnippet.denyRequest":
    "Afvis en anmodning, når dens oplysning om voksenindhold er sand.",
  "settings.regoSnippet.manualRequest":
    "Kræv manuel gennemgang, når antallet af nylige godkendelser når en tærskel.",
  "settings.regoHelper.daysSince":
    "Hele dage mellem et RFC3339-tidsstempel og evalueringstidspunktet. Kun livscyklusregler.",
  "settings.regoSnippet.unmonitorTagged":
    "Fjern overvågning af et subjekt, der har et mærke.",
  "settings.regoSnippet.tagAfterDays":
    "Sæt mærke på et subjekt, der blev tilføjet for mere end et antal dage siden.",
  "settings.regoSnippet.setProfile":
    "Flyt store titler over på en navngivet kvalitetsprofil.",
  "settings.trustedProxiesTitle": "Betroede proxyer til hastighedsbegrænsning",
  "settings.trustedProxiesHelp":
    "Stol kun på X-Forwarded-For fra disse proxyadresser, når klienter identificeres til hastighedsbegrænsning. Det ændrer ikke loginregler, lokal adgang eller undtagelser fra hastighedsbegrænsning. Ændringer træder i kraft med det samme.",
  "settings.trustedProxiesAddresses":
    "IPv4-, IPv6- eller CIDR-adresser (én pr. linje eller kommasepareret)",
  "settings.trustedProxiesEmptyHelp":
    "Gemmes en tom liste, er der ingen betroede proxyer. Gemte indstillinger tilsidesætter SCRYER_RATE_LIMIT_TRUSTED_PROXY_IPS.",
  "settings.trustedProxiesSavedSource": "Kilde: gemte indstillinger",
  "settings.trustedProxiesEnvironmentSource":
    "Kilde: miljø (standard er ingen betroede proxyer)",
  "settings.trustedProxiesReset": "Brug miljø/standard",
  "settings.trustedProxiesSaved": "Politik for betroede proxyer anvendt.",
  "settings.trustedProxiesLoadError":
    "Kan ikke indlæse indstillinger for betroede proxyer.",
  "settings.trustedProxiesSaveError":
    "Kan ikke gemme indstillinger for betroede proxyer.",
  "mediaInfo.discIntactImport":
    "Diskbilledet importeres som én fil. Knyt hver forfattet titel eksplicit til afsnit.",
  "mediaInfo.discReviewRequired": "Diskanalysen skal gennemgås",
  "mediaInfo.discImportMovie": "Importér film",
  "mediaInfo.discSkip": "Spring over (ikke tildelt)",
  "mediaInfo.discAutomaticChoice": "Automatisk længste titel",
  "mediaInfo.discNoTitles":
    "Der blev ikke fundet nogen understøttede disktitler. Kilden bliver liggende.",
  "scoring.mandatoryRejection": "Obligatorisk krav ikke opfyldt",
  "scoring.finalScoreRejection": "Endelig pointsum afvist",
  "label.ready": "Klar",
  "label.moreInfo": "Flere oplysninger",
  "label.search": "Søg",
  "label.autoSearch": "Automatisk søgning",
  "label.interactiveSearch": "Interaktiv søgning",
  "label.interactive": "Interaktiv",
  "label.searching": "Søger",
  "help.autoSearchTooltip":
    "Søg automatisk, og sæt den nyeste matchende udgivelse for dette element i kø.",
  "help.interactiveSearchTooltip":
    "Søg nu efter dette element, og åbn udgivelsesvælgeren for at vælge, hvad der skal i kø.",
  "series.searchSeason": "Søg efter sæsonpakke",
  "help.seasonSearchTooltip":
    "Søg hos indeksere efter en sæsonpakke for denne sæson.",
  "series.interactiveSearchSeason": "Søg i sæson",
  "help.seasonInteractiveSearchTooltip":
    "Søg nu efter hele denne sæson, og vælg, hvilken udgivelse der skal i kø.",
  "label.refresh": "Opdater",
  "label.loadMore": "Indlæs flere",
  "label.refreshing": "Opdaterer…",
  "label.retry": "Prøv igen",
  "label.save": "Gem",
  "label.saving": "Gemmer…",
  "label.loading": "Indlæser…",
  "label.moveUp": "Flyt op",
  "label.moveDown": "Flyt ned",
  "label.update": "Opdater",
  "label.name": "Navn",
  "label.load": "Indlæs",
  "label.edit": "Rediger",
  "label.delete": "Slet",
  "label.account": "Konto",
  "label.actions": "Handlinger",
  "label.advanced": "Avanceret",
  "label.custom": "Brugerdefineret",
  "label.create": "Opret",
  "label.cancel": "Annuller",
  "folderBrowser.selectPath": "Vælg sti",
  "folderBrowser.go": "Gå",
  "folderBrowser.descriptionFileOrFolder":
    "Gennemse stier på Scryer-værten, og vælg en fil eller mappe.",
  "folderBrowser.descriptionFile":
    "Gennemse stier på Scryer-værten, og vælg en fil.",
  "folderBrowser.descriptionFolder":
    "Gennemse stier på Scryer-værten, og vælg en mappe.",
  "folderBrowser.loading": "Indlæser mapper",
  "folderBrowser.emptyFilesAndFolders": "Ingen filer eller undermapper",
  "folderBrowser.emptyFolders": "Ingen undermapper",
  "folderBrowser.error": "Kan ikke gennemse stien.",
  "folderBrowser.browseRoot": "Gennemse /",
  "folderBrowser.selectFolder": "Vælg mappe",
  "folderBrowser.newFolder": "Ny mappe",
  "folderBrowser.newFolderName": "Mappenavn",
  "folderBrowser.create": "Opret",
  "folderBrowser.newFolderFailed": "Mappen kunne ikke oprettes.",
  "label.discard": "Kassér ændringer",
  "label.clear": "Ryd",
  "label.add": "Tilføj",
  "label.remove": "Fjern",
  "label.yes": "Ja",
  "label.no": "Nej",
  "label.filter": "Filter",
  "label.filterOptions": "Filterindstillinger",
  "label.noMatchingOptions": "Ingen matchende muligheder",
  "label.filters": "Filtre",
  "label.enabled": "Aktiveret",
  "label.disabled": "Deaktiveret",
  "label.createEnabled": "Opret aktiveret",
  "label.createDisabled": "Opret deaktiveret",
  "unit.seconds": "sekunder",
  "label.enable": "Aktivér",
  "label.disable": "Deaktiver",
  "label.version": "Version",
  "label.type": "Type",
  "label.title": "Titel",
  "label.status": "Status",
  "label.duration": "Varighed",
  "label.output": "Output",
  "label.testConnection": "Test forbindelse",
  "external.openOn": "Åbn på {{site}}",
  "label.unknown": "Ukendt",
  "label.multiEpisodePack": "Pakke med flere afsnit",
  "label.multiEpisodePackHint":
    "Denne udgivelse dækker mere end det afsnit, du søgte efter.",
  "label.unchanged": "Uændret",
  "label.deleting": "Sletter…",
  "label.default": "standard",
  "label.language": "Sprog",
  "label.movies": "Film",
  "label.series": "Serier",
  "label.anime": "Anime",
  "label.unknownType": "ukendt type",
  "label.yearUnknown": "år ukendt",
  "label.noArt": "intet billede",
  "label.none": "Ingen",
  "nav.dashboard": "Oversigt",
  "nav.movies": "Film",
  "nav.series": "Serier",
  "nav.anime": "Anime",
  "nav.discovery": "Opdagelse",
  "nav.activity": "Aktivitet",
  "nav.calendar": "Kalender",
  "nav.settings": "Indstillinger",
  "nav.library": "Bibliotek",
  "nav.catalog": "Katalog",
  "nav.import": "Import",
  "nav.logs": "Logge",
  "nav.serviceLogs": "Tjenestelogge",
  "nav.auditLogs": "Revisionslogge",
  "nav.users": "Brugere",
  "nav.securityAccess": "Sikkerhed og adgang",
  "nav.mobileTitle": "Scryer-navigation",
  "nav.mobileDescription": "Primær Scryer-navigation",
  "nav.mobileTrigger": "Åbn navigation",
  "nav.group.overview": "Overblik",
  "nav.group.catalogs": "Kataloger",
  "nav.group.discover": "Opdag",
  "nav.group.requests": "Anmodninger",
  "nav.group.automation": "Automatisering",
  "nav.group.integrations": "Integrationer",
  "nav.group.system": "System",
  "nav.group.more": "Mere",
  "dashboard.commandDescription": "Driftsoversigt",
  "dashboard.greetingMorning": "Godmorgen, {{name}}",
  "dashboard.greetingAfternoon": "God eftermiddag, {{name}}",
  "dashboard.greetingEvening": "Godaften, {{name}}",
  "dashboard.attentionCount": "{{count}} elementer kræver opmærksomhed",
  "dashboard.attentionCountOne": "1 element kræver opmærksomhed",
  "dashboard.allClear": "Alt kører, som det skal.",
  "dashboard.sourceRequests": "anmodninger",
  "dashboard.sourceImports": "importer",
  "dashboard.sourcePlugins": "plugins",
  "dashboard.sourceIndexers": "indeksere",
  "dashboard.pluginUpdateCount": "{{count}} plugin-opdateringer",
  "dashboard.pluginUpdateCountOne": "1 plugin-opdatering",
  "dashboard.pluginBreaking": "Inkompatibel",
  "dashboard.pluginUpdateAll": "Opdater alle",
  "dashboard.pluginManage": "Administrer",
  "dashboard.statLibrary": "Bibliotek",
  "dashboard.statWindow": "24 t",
  "dashboard.metricMovies": "film",
  "dashboard.metricSeries": "serier",
  "dashboard.metricAnime": "anime",
  "dashboard.metricQueued": "i kø",
  "dashboard.metricUpgrades": "opgraderinger",
  "dashboard.metricImported": "importeret",
  "dashboard.metricFailed": "mislykket",
  "dashboard.deltaHint": "Ændring i forhold til de foregående 24 timer",
  "dashboard.manualImports": "Manuelle importer",
  "dashboard.recentlyImported": "Senest importeret",
  "dashboard.storage": "Lager",
  "dashboard.activeQueue": "Aktiv kø",
  "dashboard.viewAll": "Alle",
  "dashboard.approveRequest": "Godkend {{name}}",
  "dashboard.dismissRequest": "Afvis {{name}}",
  "dashboard.upgradeBadge": "Opgradering",
  "dashboard.newImportBadge": "Ny import",
  "dashboard.emptyRequests": "Ingen anmodninger venter.",
  "dashboard.emptyImports": "Ingen importer kræver opmærksomhed.",
  "dashboard.emptyImported": "Intet er importeret endnu.",
  "dashboard.emptyIndexers": "Der er ikke konfigureret nogen indeksere.",
  "dashboard.emptyClients": "Der er ikke konfigureret nogen downloadklienter.",
  "dashboard.emptyStorage": "Der er ikke konfigureret nogen rodmapper.",
  "dashboard.emptyQueue": "Intet downloader.",
  "dashboard.columnIndexer": "Indekser",
  "dashboard.columnSearch": "Søgninger",
  "dashboard.columnGrab": "Hentninger",
  "dashboard.columnFail": "Fejl",
  "dashboard.columnQuota": "Kvote",
  "dashboard.columnStatus": "Status",
  "dashboard.columnClient": "Klient",
  "dashboard.columnActive": "Aktive",
  "dashboard.columnQueue": "Kø",
  "dashboard.healthCount": "{{healthy}}/{{total}} sunde",
  "dashboard.erroringCount": "{{count}} med fejl",
  "dashboard.erroringCountOne": "1 med fejl",
  "dashboard.downCount": "{{count}} nede",
  "dashboard.downCountOne": "1 nede",
  "dashboard.unmetered": "Ubegrænset",
  "dashboard.statusOk": "OK",
  "dashboard.statusError": "Fejl",
  "dashboard.rootCount": "{{count}} rodmapper",
  "dashboard.rootCountOne": "1 rodmappe",
  "dashboard.storageFree": "{{size}} ledig",
  "dashboard.storageCaveatDockerDesktop":
    "Docker Desktop rapporterer Mac'ens hoveddisk for denne mappe. Den reelle ledige plads kan være anderledes.",
  "dashboard.storageUnavailable": "Forbrug ikke tilgængeligt",
  "dashboard.storageUsage": "{{used}}/{{total}} TiB",
  "dashboard.storageLibrarySize": "{{size}} i dette bibliotek",
  "dashboard.storageRootSize": "{{size}} her",
  "dashboard.storageRingHint":
    "Denne mappe fylder {{folder}} % af disken. Disken er {{disk}} % fuld.",
  "dashboard.tagLow": "LAV",
  "dashboard.tagCrit": "KRIT",
  "dashboard.queueCount": "{{count}} aktive",
  "dashboard.queueCountOne": "1 aktiv",
  "dashboard.columnType": "Type",
  "dashboard.requestedBy": "Anmodet af {{names}}",
  "dashboard.panel.stats": "Hurtigt overblik",
  "dashboard.panel.statsDescription":
    "Bibliotekets størrelse og de seneste 24 timers hentninger og importer.",
  "dashboard.panel.requestsDescription":
    "Anmodninger, der venter på godkendelse, ældste først.",
  "dashboard.panel.manualImportsDescription":
    "Downloads, der ikke kunne importeres af sig selv.",
  "dashboard.panel.recentlyImportedDescription":
    "De seneste titler og afsnit, der er føjet til biblioteket.",
  "dashboard.panel.indexersDescription":
    "Indeksernes tilstand, søgninger, hentninger og API-kvote.",
  "dashboard.panel.downloadClientsDescription":
    "Downloadklienternes tilstand og aktuelle aktivitet.",
  "dashboard.panel.storageDescription": "Brugt plads på hver rodmappe.",
  "dashboard.panel.activeQueueDescription":
    "Hvad der downloades nu, og hvor lang tid der er tilbage.",
  "dashboard.recycleBin": "Venter på sletning",
  "dashboard.panel.recycleBinDescription":
    "Filer i papirkurven, der skal slettes permanent inden for de næste 72 timer, inklusive forfaldne elementer.",
  "dashboard.recycleBinEmpty":
    "Ingen elementer i papirkurven skal slettes inden for de næste 72 timer.",
  "dashboard.recycleBinWindow": "De næste 72 timer",
  "dashboard.recycleBinDueNow": "Forfalden nu",
  "dashboard.recycleBinDueIn": "Om {{hours}} t",
  "dashboard.lifecycleUpcoming": "Kommende livscyklushandlinger",
  "dashboard.panel.lifecycleUpcomingDescription":
    "Handlinger, som aktiverede livscyklusregler snart udfører, de nærmeste først. Tilføj panelet mere end én gang for at følge forskellige handlinger.",
  "dashboard.lifecycleUpcomingEmpty":
    "Ingen aktiveret livscyklusregel har en kommende handling.",
  "dashboard.lifecycleUpcomingEmptyFiltered":
    "Ingen aktiveret livscyklusregel har en af disse handlinger på vej.",
  "dashboard.lifecycleUpcomingOff":
    "Livscyklusregler er slået fra for denne instans, så ingen handlinger er på vej.",
  "dashboard.lifecycleUpcomingPaused": "Handlinger sat på pause",
  "dashboard.lifecycleUpcomingSettingsDescription":
    "Vælg, hvilke handlinger dette panel følger, og hvad det skal hedde.",
  "dashboard.lifecycleUpcomingName": "Panelnavn",
  "dashboard.lifecycleUpcomingAllActions": "Alle handlinger",
  "dashboard.layout.edit": "Rediger oversigt",
  "dashboard.layout.editing": "Redigerer oversigt",
  "dashboard.layout.editHint":
    "Træk paneler for at flytte dem, og træk i en kant eller et hjørne for at ændre størrelsen.",
  "dashboard.layout.editHintStacked": "Træk paneler for at ændre rækkefølgen.",
  "dashboard.layout.panels": "Paneler",
  "dashboard.layout.reset": "Nulstil til standard",
  "dashboard.layout.resetConfirmTitle": "Nulstil oversigten?",
  "dashboard.layout.resetConfirmDescription":
    "Alle skærmstørrelser vender tilbage til standardlayoutet. Dit gemte arrangement fjernes.",
  "dashboard.layout.unsavedTitle": "Ikke-gemte ændringer i oversigten",
  "dashboard.layout.unsavedDescription":
    "Du har ændret oversigten uden at gemme. Vil du forlade siden og kassere ændringerne?",
  "dashboard.layout.trayTitle": "Oversigtspaneler",
  "dashboard.layout.trayDescription":
    "Træk et panel over på oversigten, eller tilføj det til sidst.",
  "dashboard.layout.placed": "På oversigten",
  "dashboard.layout.addPanel": "Tilføj {{name}}",
  "dashboard.layout.dragPanel": "Træk {{name}} over på oversigten",
  "dashboard.layout.movePanel": "Flyt {{name}}",
  "dashboard.layout.removePanel": "Fjern {{name}}",
  "dashboard.layout.configurePanel": "Konfigurer {{name}}",
  "dashboard.layout.applyPanelSettings": "Anvend",
  "dashboard.layout.empty":
    "Der er ingen paneler på oversigten. Åbn Paneler for at tilføje nogle.",
  "dashboard.layout.saved": "Oversigtens layout er gemt.",
  "dashboard.layout.saveFailed": "Oversigtens layout kunne ikke gemmes.",
  "dashboard.layout.resetDone":
    "Oversigten er nulstillet til standardlayoutet.",
  "dashboard.layout.resetFailed": "Oversigtens layout kunne ikke nulstilles.",
  "dashboard.layout.refusal.columnsOutOfRange":
    "Dette layout bruger et antal kolonner, som serveren ikke accepterer.",
  "dashboard.layout.refusal.tooManyPanels":
    "Dette layout har flere paneler, end serveren tillader.",
  "dashboard.layout.refusal.panelIdInvalid":
    "Dette layout angiver et panel, som serveren ikke genkender.",
  "dashboard.layout.refusal.panelIdDuplicate":
    "Dette layout placerer det samme panel to gange.",
  "dashboard.layout.refusal.outsideGrid":
    "Et panel i dette layout ligger uden for gitteret.",
  "dashboard.layout.refusal.sizeInvalid":
    "Et panel i dette layout har ingen bredde eller højde.",
  "dashboard.layout.refusal.panelSettingsInvalid":
    "Et panel i dette layout har indstillinger, som serveren ikke kan gemme.",
  "discovery.failedToLoad": "Kunne ikke indlæse opdagelse",
  "discovery.featured": "Fremhævet",
  "discovery.add": "Tilføj",
  "discovery.request": "Anmod",
  "discovery.requested": "Anmodet",
  "discovery.openFilters": "Åbn filtre",
  "discovery.closeFilters": "Luk filtre",
  "discovery.filters": "Filtre",
  "discovery.contentType": "Indholdstype",
  "discovery.type.movies": "Film",
  "discovery.type.series": "Serier",
  "discovery.type.anime": "Anime",
  "discovery.genres": "Genrer",
  "discovery.selectGenres": "Vælg genrer...",
  "discovery.tags": "Mærker",
  "discovery.selectTags": "Vælg mærker...",
  "discovery.emptyTitle": "Ingen opdagelseselementer endnu",
  "discovery.emptyDescription":
    "Opdagelsesfeeds vises her, når synkroniseringen har data.",
  "discovery.clearAll": "Ryd alle",
  "discovery.releaseYear": "Udgivelsesår",
  "discovery.studio": "Studie",
  "discovery.section.newOnStreaming": "Nyt på streaming",
  "discovery.section.newOnPhysical": "Nyt på Blu-ray",
  "discovery.section.allTimeFavorites": "Favoritter gennem tiden",
  "discovery.section.rightNow": "Lige nu",
  "discovery.section.fromYourTaste": "Ud fra din smag",
  "discovery.section.fromYourWatchlist": "Fra din ønskeliste",
  "discovery.section.almostComplete": "Næsten komplet",
  "discovery.section.nextAnimeSeason": "Næste animesæson",
  "discovery.section.popularInAnime": "Populært inden for anime",
  "discovery.section.thisSeasonInAnime": "Denne sæson inden for anime",
  "discovery.section.comingSoonMovies": "Kommer snart: film",
  "discovery.section.comingSoonSeries": "Kommer snart: serier",
  "discovery.section.topRatedForYou": "Bedst bedømt til dig",
  "discovery.section.topRated": "Bedst bedømt",
  "discovery.section.recommended": "Anbefalet",
  "discovery.notInterested": "Ikke interesseret",
  "discovery.hiddenTitles": "Skjulte titler",
  "discovery.showHidden": "Vis skjulte",
  "discovery.updatePending": "Opdatering venter",
  "discovery.updatePendingHint":
    "Nye ændringer i biblioteket vises efter næste synkronisering.",
  "settings.profile": "Profil",
  "settings.general": "Generelt",
  "settings.backups": "Sikkerhedskopier",
  "settings.enableFormLogin": "Aktivér login",
  "settings.securityLoginSettings": "Loginindstillinger",
  "settings.securityPasswordMinLength": "Minimumslængde for adgangskode",
  "settings.securitySessionDuration": "Login gyldigt i",
  "settings.securitySessionDurationInvalid":
    "Sessionens varighed skal være et helt tal fra 1 til 365 dage.",
  "settings.securityPasswordMinLengthInvalid":
    "Minimumslængden for adgangskoder skal være mindst {{min}}.",
  "settings.openMediaServers": "Åbn medieservere",
  "settings.securitySkipLocalIps": "Spring over for lokale IP'er",
  "settings.securitySkipLocalIpsHelp":
    "Når det er slået til, kan klienter fra 10.0.0.0/8, 172.16.0.0/12 eller 192.168.0.0/16 få adgang til Scryer uden at logge ind.",
  "settings.securityMcpEnabled": "Tillad MCP-serveren",
  "settings.securityMcpEnabledHelp":
    "Lader kodeagenter bruge Scryers færdigheder over MCP på /mcp med en API-nøgle. Når det er slået fra, afvises alle MCP-anmodninger; API-nøgler virker fortsat med GraphQL-API'et.",
  "settings.securityMcpEnvOverride":
    "SCRYER_MCP_ENABLED er angivet og bestemmer, om MCP-serveren svarer. Det gemte valg gælder, når variablen er fjernet.",
  "settings.securityLocalTrust": "Tillid til lokalt netværk",
  "settings.securityLocalTrustHelp":
    "»Åben administratortilstand« og »Spring over for lokale IP'er« stoler på en anmodning på grund af den adresse, den kommer fra. Disse indstillinger indsnævrer den tillid.",
  "settings.securityLocalTrustProxyWarning":
    "Usikkert bag en reverse proxy, der ikke videresender klientadresser. Alle anmodninger kommer så fra proxyens lokale adresse og springer login over.",
  "settings.securityAuthlessProxyWarning":
    "Uden login lukker Scryer alle klienter fra en lokal adresse ind. Bag en reverse proxy, der ikke videresender klientadresser, kommer alle besøgende fra proxyens lokale adresse og får fuld adgang.",
  "settings.securityRestrictLocalTrustToProxies":
    "Stol kun på videresendte adresser fra betroede proxyer",
  "settings.securityRestrictLocalTrustToProxiesHelp":
    "Når det er slået til, tæller en angivet betroet proxy kun som lokal, når den videresender en lokal klientadresse, og videresendelsesheadere fra alle andre klienter betros ikke. Lokale klienter, der opretter direkte forbindelse, tæller stadig som lokale. Kræver mindst én betroet proxy.",
  "settings.securityLocalTrustAllowedHosts": "Tilladte værtsnavne",
  "settings.securityLocalTrustAllowedHostsHelp":
    "Anmodninger, der betros på grund af deres adresse, skal angive en IP-adresse, localhost, den offentlige URLs vært eller et af disse værtsnavne. Det blokerer DNS-rebinding. Ét navn pr. linje; lad feltet være tomt for at slå kontrollen fra.",
  "settings.securityMfaConfigStepUp":
    "Kræv ekstra MFA-verificering ved konfigurationsændringer",
  "settings.securityMfaConfigStepUpHelp":
    "Når det er slået til, kræver ændringer af system- og facetkonfiguration en nylig MFA-verificering.",
  "settings.securityMfaPasswordLogin": "Kræv MFA ved login med adgangskode",
  "settings.securityMfaPasswordLoginHelp":
    "Når det er slået til, kræver login med Scryer-brugernavn og adgangskode en engangskode. Adgangsnøgler er uændrede.",
  "settings.securityTotpJellyfinLogin": "Kræv MFA ved Jellyfin-login",
  "settings.securityTotpJellyfinLoginHelp":
    "Når det er slået til, kræver login med videresendt Jellyfin-adgangskode brugerens tilmeldte Scryer-adgangsnøgle eller godkendelsesfaktor.",
  "settings.securitySavedPreference": "Gemt præference",
  "settings.securityEffectiveMode": "Gældende kørselstilstand",
  "settings.securityOverrideTitle": "Tilsidesættelse fra udrulningen er aktiv",
  "settings.securityOverrideDescription":
    "Miljøkonfigurationen tilsidesætter i øjeblikket den gemte præference. Ændr udrulningens konfiguration, og genstart Scryer for at få en anden kørselstilstand.",
  "settings.securityOverrideReason": "Kilde til tilsidesættelse: {{override}}",
  "settings.securityModeEnabled": "Formularlogin aktiveret",
  "settings.securityModeDisabled": "Åben administratortilstand",
  "settings.securityConfirmTitle": "Aktivér formularlogin?",
  "settings.securityConfirmDescription":
    "Angiv din adgangskode, før Scryer begynder at kræve login.",
  "settings.securityConfirmPassword": "Adgangskode",
  "settings.securityConfirmAction": "Aktivér",
  "settings.securitySetAdminPasswordTitle": "Angiv administratoradgangskoden",
  "settings.securitySetAdminPasswordDescription":
    "Din konto har endnu ingen adgangskode. Vælg en nu, så aktiverer Scryer login med den.",
  "settings.securitySetAdminPasswordAction": "Angiv adgangskode, og aktivér",
  "settings.securitySetAdminPasswordMinLength": "Mindst {{count}} tegn.",
  "settings.securityPasswordTooShort":
    "Adgangskoden skal være på mindst {{count}} tegn.",
  "settings.securityDisableConfirmTitle": "Deaktiver formularlogin?",
  "settings.securityDisableConfirmDescription":
    "Scryer vender tilbage til åben administratortilstand efter genindlæsning.",
  "settings.securityDisableConfirmAction": "Deaktiver",
  "settings.securityCredentialsInvalid": "Ugyldig adgangskode.",
  "settings.securityCredentialsInsufficient":
    "Den konto kan ikke administrere indstillinger.",
  "settings.mfaStepUpTitle": "Bekræft for at åbne indstillinger",
  "settings.securityAccessControl": "Adgangskontrol",
  "profile.apiKeyMfaTitle": "Bekræft for at oprette en API-nøgle",
  "profile.apiKeyMfaDescription":
    "Angiv en kode fra godkendelsesappen eller en gendannelseskode for at fortsætte med at oprette din API-nøgle.",
  "profile.apiKeyMfaCode": "Kode fra godkendelsesapp eller gendannelseskode",
  "settings.mfaStepUpDescription":
    "Angiv en kode fra godkendelsesappen, før du ser eller ændrer konfigurationsindstillinger.",
  "settings.mfaStepUpSubmit": "Fortsæt",
  "settings.mfaStepUpVerifying": "Verificerer...",
  "settings.mfaStepUpVerified": "Adgang til indstillinger verificeret.",
  "settings.mfaStepUpFailed": "Koden kunne ikke verificeres. Prøv igen.",
  "settings.mfaStepUpRequiredAgain":
    "Din verificering til indstillinger er udløbet. Angiv en ny kode fra godkendelsesappen for at fortsætte.",
  "settings.mfaStepUpPolicyLoadFailed":
    "Status for verificering af indstillinger kunne ikke indlæses",
  "settings.mfaStepUpPolicyLoadFailedDescription":
    "Prøv igen, før du ser eller ændrer konfigurationsindstillinger.",
  "settings.mfaStepUpPolicyRetry": "Prøv igen",
  "settings.securityEnabledSuccess": "Formularlogin aktiveret.",
  "settings.securityDisabledSuccess":
    "Formularlogin deaktiveret. Genindlæser i åben administratortilstand…",
  "settings.securityPreferenceSaved": "Sikkerhedspræference gemt.",
  "settings.securityLoadFailed": "Kunne ikke indlæse sikkerhedsindstillinger.",
  "settings.securitySaveFailed": "Kunne ikke gemme sikkerhedsindstillinger.",
  "settings.externalAuthLoginEnabled": "Login aktiveret",
  "settings.mediaServerLoginRequiresFormLogin":
    "Aktivér formularlogin, før du aktiverer login med medieserver.",
  "settings.openSecuritySettings": "Åbn sikkerhedsindstillinger",
  "settings.externalAuthLinkingEnabled": "Tilknytning aktiveret",
  "settings.externalAccountInvites": "Invitationer til eksterne konti",
  "settings.externalAccountInviteRequired":
    "Vælg en bruger og en medieserverkonto.",
  "settings.externalAccountInviteCreated":
    "Invitation til ekstern konto oprettet.",
  "settings.externalAccountInviteFailed":
    "Kunne ikke oprette invitation til ekstern konto.",
  "settings.mediaServerUser": "Medieserverbruger",
  "settings.mediaServerUserSearchPlaceholder": "Søg efter medieserverbrugere",
  "settings.mediaServerUserSearchFailed":
    "Søgningen efter medieserverbrugere mislykkedes.",
  "settings.mediaServerUserPickerEmpty": "Ingen medieserverbrugere fundet.",
  "settings.mediaServerUserPickerServerEmpty":
    "Ingen brugere fundet på denne server.",
  "settings.previousExternalAccountInvites": "Tidligere invitationer",
  "settings.noExternalAccountInvites":
    "Ingen invitationer til eksterne konti endnu.",
  "settings.externalAccountInviteStatusDisabled": "Deaktiveret",
  "settings.externalAccountInviteStatusLoggedIn": "Logget ind",
  "settings.externalAccountInviteStatusPending": "Venter",
  "settings.externalAccountInviteStatusActive": "Aktiv",
  "settings.externalAccountInviteProviderUser": "Udbyderbruger",
  "settings.externalAccountInviteCreatedAt": "Oprettet",
  "settings.externalAccountInviteLastLogin": "Seneste login",
  "settings.provider": "Udbyder",
  "settings.createInvite": "Opret invitation",
  "settings.users": "Brugere",
  "settings.indexers": "Indeksere",
  "settings.indexerSearch": "Indeksersøgning",
  "settings.indexerClients": "Klientadministration",
  "indexerClients.endpoints": "Endepunkter",
  "indexerClients.existing": "Indekserklienter",
  "indexerClients.none": "Ingen indekserklienter endnu.",
  "indexerClients.key": "Nøgle",
  "indexerClients.protocol.newznab": "Newznab",
  "indexerClients.protocol.torznab": "Torznab",
  "indexerClients.rotateConfirmTitle": "Roter nøglen for {{name}}?",
  "indexerClients.revokeConfirmTitle": "Tilbagekald nøglen for {{name}}?",
  "indexerClients.mfaTitle": "Bekræft for at ændre indekserklienter",
  "indexerClients.mfaDescription":
    "Angiv en kode fra godkendelsesappen eller en gendannelseskode for at fortsætte med at ændre indekserklienter.",
  "indexerClients.secretOnce": "Gem denne nøgle nu. Den vises ikke igen.",
  "indexerClients.apiKey": "API-nøgle",
  "indexerClients.keyActive": "Nøgle aktiv",
  "indexerClients.keyRevoked": "Nøgle tilbagekaldt",
  "indexerClients.lastUsed": "Senest brugt",
  "indexerClients.never": "Aldrig",
  "indexerClients.outcome.caps": "Svar på funktioner forberedt",
  "indexerClients.outcome.search": "Søgesvar forberedt",
  "indexerClients.outcome.partial": "Delvist søgesvar forberedt",
  "indexerClients.outcome.artifact": "Download hentet",
  "indexerClients.outcome.refused": "Anmodning afvist",
  "indexerClients.outcome.unavailable": "Anmodning midlertidigt utilgængelig",
  "indexerClients.outcome.failed": "Anmodning mislykkedes",
  "indexerClients.outcome.unknown": "Resultat ikke tilgængeligt",
  "indexerClients.edit": "Rediger klient",
  "indexerClients.rotate": "Roter nøgle",
  "indexerClients.revoke": "Tilbagekald nøgle",
  "indexerClients.create": "Opret klient",
  "indexerClients.name": "Klientnavn",
  "indexerClients.protocols": "Tilladte protokoller",
  "indexerClients.grants": "Tildelte indeksere",
  "indexerClients.allCategories": "Tillad alle kategorier på denne indekser",
  "indexerClients.grantAll": "Tildel alle indeksere",
  "indexerClients.grantIndexer": "Indekser",
  "indexerClients.granted": "Tildelt",
  "indexerClients.grantAllCategories": "Alle kategorier",
  "indexerClients.enableRequiresKey":
    "Roter nøglen, før du aktiverer denne klient.",
  "indexerClients.error.enableRequiresKey":
    "Denne klients nøgle blev tilbagekaldt. Roter nøglen, før du aktiverer den.",
  "indexerClients.categories": "Tilladte kategorier",
  "indexerClients.noCategories":
    "Ingen kategorier valgt: denne indekser returnerer ingen resultater til klienten.",
  "indexerClients.save": "Gem klient",
  "indexerClients.keyChangeWarning":
    "Den nuværende nøgle og dens hentelinks holder straks op med at virke. Opdater værktøjet med en ny nøgle for at genoprette adgangen.",
  "indexerClients.error.session":
    "Log ind med din konto for at administrere indekserklienter. At springe login over for lokale IP'er gælder ikke for klientnøgler.",
  "indexerClients.error.permissions":
    "Alle programtilladelser kræves for at administrere indekserklienter.",
  "indexerClients.error.key":
    "Klientnøglen er ugyldig, tilbagekaldt eller deaktiveret.",
  "indexerClients.error.unavailable":
    "Administration af indekserklienter er ikke tilgængelig.",
  "indexerClients.error.missing":
    "Denne klient findes ikke længere. Opdater klientlisten.",
  "indexerClients.error.changed":
    "Denne klient er ændret. Opdater klientlisten, og åbn den igen, før du gemmer.",
  "indexerClients.error.name":
    "Angiv et klientnavn på 1 til 120 bytes uden kontroltegn.",
  "indexerClients.error.grant":
    "Vælg eksisterende enkelte indeksere én gang hver med gyldige kategoribegrænsninger.",
  "indexerClients.error.revision":
    "Denne klients kapacitet til revisioner er opbrugt.",
  "settings.proxies": "Proxyer",
  "settings.proxyUsername": "Brugernavn",
  "settings.proxyPassword": "Adgangskode",
  "settings.proxyCredentialsStored": "Loginoplysninger angivet",
  "settings.proxyCredentialUnchanged": "Uændret",
  "settings.proxyClearCredentials": "Ryd gemte loginoplysninger",
  "settings.proxyCredentialsHelp":
    "Loginoplysninger gemmes krypteret og vises aldrig igen. Lad begge felter være tomme, hvis proxyen ikke kræver nogen.",
  "settings.proxyCredentialsStoredHelp":
    "Der er gemt loginoplysninger for denne proxy. Lad felterne være tomme for at beholde dem, eller skriv nye værdier for at erstatte dem.",
  "settings.proxyRemoteDns": "Slå DNS op via proxy",
  "settings.proxyRemoteDnsHelp":
    "DNS-opslag via proxyen er socks5h-adfærd: proxyen slår destinationens værtsnavne op i stedet for denne maskine.",
  "settings.proxiesHelp":
    "Proxyer bærer trafik for de indeksere og downloadklienter, du tildeler dem. En løser besvarer browserudfordringer, en standardproxy er et HTTP- eller SOCKS-hop, og en tunnel opretter forbindelse over sin egen transport.",
  "settings.proxyFamilySolver": "Løser",
  "settings.proxyFamilyStandard": "Standard",
  "settings.proxyFamilyTunnel": "Tunnel",
  "settings.proxyFamilyOther": "Andet",
  "settings.proxyHealth": "Tilstand",
  "settings.proxyLastError": "Seneste fejl",
  "settings.proxyHealthHealthy": "Sund",
  "settings.proxyHealthUnhealthy": "Usund",
  "settings.proxyEmpty": "Ingen proxyer konfigureret.",
  "settings.proxyTest": "Test",
  "settings.proxyTestTitle": "Test {{name}}",
  "settings.proxyTestUrl": "Test-URL",
  "settings.proxyTestDescription":
    "Hent denne URL gennem den gemte proxy, og vis den offentlige IP, som endepunktet rapporterer.",
  "settings.proxyTestSolverDescription":
    "Bed løseren om at hente denne URL og vise dens udgående IP. Det kontrollerer hentningen, men verificerer ikke løsning af udfordringer eller den rute, anden Scryer-trafik bruger.",
  "settings.proxyTestRunning": "Tester den udgående forbindelse…",
  "settings.proxyTestExitIp": "Proxyens udgangs-IP",
  "settings.proxyTestSolverIp": "Løserens udgangs-IP",
  "settings.proxyTestNoIp": "Svaret indeholdt ingen genkendelig IP.",
  "settings.proxyTimeout": "Timeout",
  "settings.proxyCreateNew": "Tilslut proxy",
  "settings.proxyCreate": "Opret proxy",
  "settings.proxyUpdate": "Opdater proxy",
  "settings.proxyDeleteConfirmDescription": "Slet proxyen {{name}}?",
  "settings.proxyValidation": "Et navn og en basis-URL er påkrævet.",
  "settings.proxyEndpoint": "Endepunkt",
  "settings.proxyEndpointHelp":
    "ssh://host:port. Port 22 bruges, hvis du udelader den.",
  "settings.proxyAssignment": "Proxy",
  "settings.proxyDirect": "Direkte (ingen proxy)",
  "settings.proxyMissing": "Manglende proxy",
  "settings.proxyMissingHelp": "Den tildelte proxy blev ikke fundet.",
  "settings.proxyDisabledHelp": "Den tildelte proxy er deaktiveret.",
  "settings.proxyDisabledSuffix": "(deaktiveret)",
  "settings.proxyClearPassword": "Ryd gemt adgangskode",
  "settings.proxyTunnelAuthHelp":
    "SSH kræver et brugernavn og en privat Ed25519- eller ML-DSA-nøgle. Godkendelse med adgangskode understøttes ikke.",
  "settings.proxyPrivateKey": "Privat nøgle",
  "settings.proxyPrivateKeyHelp":
    "Private Ed25519- og ML-DSA-nøgler (ssh-mldsa44-ed25519) understøttes; generer en med `ssh-keygen -t mldsa44-ed25519` (OpenSSH 10.6 eller nyere) eller `ssh-keygen -t ed25519`, og indsæt den private OpenSSH-nøgle",
  "settings.proxyPrivateKeyStored": "Privat nøgle angivet",
  "settings.proxyPrivateKeyUnchanged":
    "Der er gemt en privat nøgle. Indsæt en ny for at erstatte den.",
  "settings.proxyClearPrivateKey": "Ryd gemt privat nøgle",
  "settings.proxyPrivateKeyPassphrase": "Nøglens adgangssætning",
  "settings.proxyPrivateKeyPassphraseHelp":
    "Kun nødvendig, når den private nøgle er beskyttet med en adgangssætning.",
  "settings.proxyHostKey": "Værtsnøgle",
  "settings.proxyHostKeyPinnedAt": "Fastlåst {{time}}.",
  "settings.proxyHostKeyUnpinned":
    "Ikke fastlåst endnu. Den første vellykkede forbindelse fastlåser serverens værtsnøgle.",
  "settings.proxyHostKeyReset": "Nulstil værtsnøgle",
  "settings.proxyHostKeyResetDescription":
    "Glem den fastlåste værtsnøgle. Den næste forbindelse stoler på og fastlåser det, serveren tilbyder, så gør det kun, når du ved, at serverens nøgle virkelig er ændret.",
  "settings.proxyValidationTunnelUsername": "En tunnel kræver et brugernavn.",
  "settings.proxyValidationTunnelAuth":
    "En SSH-tunnel kræver en privat Ed25519- eller ML-DSA-nøgle.",
  "settings.downloadClientProxyHelp":
    "Enhver type proxy kan tildeles. En udfordringsløser har ingen effekt på en indbygget klient, hvis anmodninger ikke foretages af en plugin-gæst.",
  "status.proxyCreated": "Proxy oprettet.",
  "status.proxyUpdated": "Proxy opdateret.",
  "status.proxyDeleted": "Proxyen {{name}} er slettet.",
  "status.proxyTestPassed": "Proxytesten bestået.",
  "status.proxyTestFailed": "Proxytesten mislykkedes.",
  "status.editingProxy": "Redigerer proxyen {{name}}.",
  "status.proxyHostKeyReset":
    "Værtsnøglen er nulstillet for {{name}}. Den næste forbindelse fastlåser serveren igen.",
  "settings.proxyEndpointHelpWireguard":
    "wireguard://host:port. Port 51820 bruges, hvis du udelader den.",
  "settings.proxyPrivateKeyHelpWireguard":
    "WireGuard-nøgler er 32 bytes i base64, præcis som `wg genkey` udskriver dem (44 tegn, der slutter med `=`)",
  "settings.proxyPeerPublicKey": "Peerens offentlige nøgle",
  "settings.proxyPeerPublicKeyHelp":
    "Linjen `PublicKey` fra serverens `[Peer]`-sektion. En offentlig nøgle er offentlig, så den vises i fuld længde.",
  "settings.proxyPresharedKey": "Foruddelt nøgle",
  "settings.proxyPresharedKeyHelp":
    "Valgfri. Linjen `PresharedKey`, når serveren bruger en.",
  "settings.proxyPresharedKeyStored": "Foruddelt nøgle angivet",
  "settings.proxyPresharedKeyUnchanged":
    "Der er gemt en foruddelt nøgle. Indsæt en ny for at erstatte den.",
  "settings.proxyClearPresharedKey": "Ryd gemt foruddelt nøgle",
  "settings.proxyTunnelAddresses": "Adresser",
  "settings.proxyTunnelAddressesHelp":
    "Linjen `Address` fra sektionen `[Interface]`, f.eks. 10.6.0.2/32. Én pr. linje eller kommasepareret.",
  "settings.proxyTunnelDnsServers": "DNS-servere",
  "settings.proxyTunnelDnsServersHelp":
    "Valgfrie navneservere, der nås gennem tunnelen, én pr. linje eller kommasepareret. Uden en skal destinationer angives med IP.",
  "settings.proxyTunnelMtu": "MTU",
  "settings.proxyTunnelMtuHelp":
    "Valgfri, mellem {{min}} og {{max}}. Lad feltet være tomt for standarden på {{default}}.",
  "settings.proxyTunnelKeepalive": "Keepalive",
  "settings.proxyTunnelKeepaliveHelp":
    "Valgfri, i sekunder. Lad feltet være tomt for standarden på {{default}}, eller angiv 0 for at slå keepalive fra.",
  "settings.proxyTunnelPublicKey": "Denne tunnels offentlige nøgle",
  "settings.proxyTunnelPublicKeyHelp":
    "Indsæt denne i serverens `[Peer]`-sektion som dens `PublicKey`-linje.",
  "settings.proxyTunnelPublicKeyPending":
    "Gemmes, når den private nøgle er gemt.",
  "settings.proxyTunnelPublicKeyCopy": "Kopiér",
  "settings.proxyImportConfig": "Importér en WireGuard-konfiguration",
  "settings.proxyImportConfigHelp":
    "Indsæt hele den konfiguration, din VPN-udbyder har givet dig, eller vælg .conf-filen, så udfyldes felterne nedenfor ud fra den. Hvert felt accepterer også en enkelt linje indsat for sig.",
  "settings.proxyImportConfigApply": "Udfyld formularen",
  "settings.proxyImportConfigFile": "Vælg en fil",
  "status.proxyImportConfigFilled":
    "Formularen er udfyldt ud fra WireGuard-konfigurationen.",
  "status.proxyImportConfigUnreadable":
    "Det ligner ikke en WireGuard-konfiguration.",
  "status.proxyImportConfigFirstPeer":
    "Den har {{count}} peers; kun den første blev importeret.",
  "status.proxyImportConfigIgnored":
    "Ignorerede {{keys}}, som en tunnelproxy ikke bruger.",
  "settings.proxyValidationWireguardPrivateKey":
    "WireGuard kræver en privat nøgle.",
  "settings.proxyValidationWireguardPeerPublicKey":
    "WireGuard kræver peerens offentlige nøgle.",
  "settings.proxyValidationWireguardAddresses":
    "WireGuard kræver mindst én interfaceadresse, f.eks. 10.6.0.2/32.",
  "settings.proxyValidationWireguardKeyShape":
    "{{field}} ligner ikke en WireGuard-nøgle: de er 32 bytes i base64, præcis som `wg genkey` udskriver dem (44 tegn, der slutter med `=`).",
  "settings.proxyValidationWireguardMtu":
    "Tunnelens MTU skal være mellem {{min}} og {{max}}.",
  "settings.proxyValidationWireguardKeepalive":
    "Keepalive er et helt antal sekunder, og 0 slår den fra.",
  "status.proxyTunnelPublicKeyCopied": "Offentlig nøgle kopieret.",
  "settings.qualityProfiles": "Kvalitetsprofiler",
  "settings.downloadClients": "Downloadklienter",
  "settings.mediaServers": "Medieservere",
  "settings.downloadClientRouting": "Ruter for downloadklienter",
  "settings.moviesSettings": "Filmindstillinger",
  "settings.seriesSettings": "Serieindstillinger",
  "settings.animeSettings": "Animeindstillinger",
  "facetSettings.general": "Generelt",
  "facetSettings.quality": "Kvalitet",
  "facetSettings.renaming": "Omdøbning",
  "facetSettings.routing": "Ruter",
  "facetSettings.scoringPersona": "Pointpersona",
  "facetSettings.scoringPersonaOverrideLabel": "Tilsidesæt persona",
  "facetSettings.scoringPersonaUseDefault": "Brug profilens standard",
  "facetSettings.scoringBehavior": "Pointadfærd",
  "facetSettings.scoringBehaviorHint":
    "Hvordan udgivelser får point ved søgning. Bestemmes af personaen. Rediger kvalitetsprofilen for finere kontrol.",
  "persona.trait.balanced.source":
    "Kilde: standardpræferencer (BluRay > WEB-DL > WeRip)",
  "persona.trait.balanced.audio": "Lyd: afbalanceret vægtning af codecs",
  "persona.trait.balanced.x265": "x265: straffes under 4K",
  "persona.trait.balanced.size": "Filstørrelse: for store filer straffes",
  "persona.trait.balanced.remux": "Remux: prioriteres ikke som standard",
  "persona.trait.balanced.hdr": "HDR: Dolby Vision og HDR10 belønnes",
  "persona.trait.audiophile.source": "Kilde: BluRay foretrækkes kraftigt",
  "persona.trait.audiophile.audio":
    "Lyd: tabsfri codecs vægtes højt (TrueHD, DTS-X, FLAC)",
  "persona.trait.audiophile.x265": "x265: straffes kraftigt under 4K",
  "persona.trait.audiophile.size": "Filstørrelse: større filer foretrækkes",
  "persona.trait.audiophile.remux": "Remux: meget høj bonus",
  "persona.trait.audiophile.hdr": "HDR: Dolby Vision belønnes højt",
  "persona.trait.efficient.source": "Kilde: WEB-DL og WEB-Rip foretrækkes",
  "persona.trait.efficient.audio":
    "Lyd: tabsgivende codecs er acceptable (DDP foretrækkes)",
  "persona.trait.efficient.x265": "x265: belønnes ved alle opløsninger",
  "persona.trait.efficient.size":
    "Filstørrelse: kompakte kodninger foretrækkes, for store filer straffes kraftigt",
  "persona.trait.efficient.remux": "Remux: prioriteres ikke",
  "persona.trait.efficient.hdr": "HDR: standard",
  "persona.trait.compatible.source": "Kilde: WEB-DL foretrækkes",
  "persona.trait.compatible.audio":
    "Lyd: DDP og AAC prioriteres for bred enhedsunderstøttelse",
  "persona.trait.compatible.x265": "x265: H.264 foretrækkes frem for H.265",
  "persona.trait.compatible.size": "Filstørrelse: for store filer straffes",
  "persona.trait.compatible.remux": "Remux: prioriteres ikke",
  "persona.trait.compatible.hdr":
    "HDR: Dolby Vision straffes (kompatibilitetsrisiko)",
  "settings.moviesLibrarySettings": "Medieindstillinger for film",
  "settings.seriesLibrarySettings": "Medieindstillinger for serier",
  "libraryFilter.all": "Alle biblioteker",
  "libraryFilter.selectedCount": "{{count}} biblioteker",
  "settings.librariesLabel": "Biblioteker",
  "settings.libraryNameLabel": "Biblioteksnavn",
  "settings.libraryNamePlaceholder": "Børn",
  "settings.libraryNewButton": "Nyt bibliotek",
  "settings.librarySaveAndScanButton": "Gem og scan",
  "settings.librarySaveOnlyButton": "Gem kun",
  "settings.libraryDeleteButton": "Slet bibliotek",
  "settings.libraryDeleteConfirm":
    "Slet {{name}}? Mediefiler på disken fjernes ikke.",
  "settings.libraryRemoveRootsTitle": "Fjern rodmapper",
  "settings.libraryRemoveRootsConfirm":
    "Fjernes {{paths}}, fjernes også alle titler under den fra kataloget. Mediefiler på disken fjernes ikke.",
  "settings.libraryRemoveRootsEntry": "{{path}} ({{count}} titler)",
  "settings.libraryRemoveRootsEntry.one": "{{path}} ({{count}} titel)",
  "settings.libraryRootsRemovedTitles":
    "Bibliotek gemt. Titler fjernet fra kataloget: {{count}}.",
  "settings.libraryEmpty": "Ingen biblioteker tilgængelige.",
  "settings.libraryCreated": "Bibliotek oprettet.",
  "settings.librarySaved": "Bibliotek gemt.",
  "settings.libraryDeleted": "Bibliotek slettet.",
  "settings.librarySaveFailed": "Kunne ikke gemme biblioteket.",
  "settings.libraryDeleteFailed": "Kunne ikke slette biblioteket.",
  "settings.libraryDeleteQueued":
    "Sletter biblioteket. Det står på listen, indtil dets titler er fjernet.",
  "settings.libraryDeleteProgressClearing":
    "Rydder titelposter: {{processed}} af {{total}}",
  "settings.libraryDeleteProgressDeleting":
    "Fjerner titler: {{processed}} af {{total}}",
  "settings.librarySettingsLoadFailed":
    "Kunne ikke indlæse biblioteksindstillinger.",
  "settings.libraryRequiredAudioLabel": "Påkrævet lyd",
  "settings.libraryEffectiveAudio": "Gældende: {{value}}",
  "settings.libraryEffectiveValue": "Gældende: {{value}}",
  "settings.searchLanguages": "Søgesprog for udgivelser",
  "settings.searchLanguagesHelp":
    "Udgivelsesnavne, der også skal søges efter, i rækkefølge. Automatiske søgninger falder tilbage til dem; interaktive søgninger prøver dem alle.",
  "settings.searchAliases": "Brugerdefinerede udgivelsesnavne",
  "settings.searchAliasesHelp": "Adskil navne med semikolon",
  "settings.libraryMetadataLanguageLabel": "Metadatasprog",
  "settings.libraryEffectiveMetadataLanguage": "Gældende: {{value}}",
  "settings.librarySeasonFoldersLabel": "Sæsonmapper",
  "settings.libraryEffectiveSeasonFolders": "Gældende: {{value}}",
  "settings.libraryInheritGlobal": "Arv global standard",
  "settings.useSeasonFoldersLabel": "Brug sæsonmapper",
  "settings.useSeasonFoldersHelp":
    "Placer afsnitsfiler i deres sæson- eller specialafsnitsmappe.",
  "settings.libraryQualityProfileLabel": "Kvalitetsprofil",
  "settings.libraryRequestQualityProfilesLabel": "Anmodningsprofiler",
  "settings.libraryRequestQualityProfilesHelp":
    "Lad feltet være tomt for at lade anmodninger bruge bibliotekets kvalitetsprofil.",
  "settings.libraryInheritFacet": "Arv katalogets standard",
  "settings.libraryCustomRouting": "Brugerdefinerede ruter for bibliotek",
  "settings.libraryEffectiveProfile": "Gældende: {{value}}",
  "settings.libraryScoringPersonaLabel": "Pointpersona",
  "settings.libraryEffectivePersona": "Gældende: {{value}}",
  "settings.rootFoldersLabel": "Rodmapper",
  "settings.rootFoldersEmpty":
    "Ingen rodmapper konfigureret. Tilføj mindst én sti.",
  "settings.rootFoldersHelp":
    "Rodmapper er de øverste mapper, hvor medier gemmes. Standardmappen bruges til nye titler.",
  "settings.rootFolderAdd": "Tilføj rodmappe",
  "settings.rootFolderEdit": "Rediger rodmappe",
  "settings.rootFolderConflict":
    "Denne rodmappe bruges allerede af {{libraries}}.",
  "settings.rootFolderSetDefault": "Angiv som standard",
  "settings.rootFolderInvalid": "Ugyldig",
  "settings.rootFolderInvalidTooltip":
    "Scryer kunne ikke gennemse denne rodmappe fra værten.",
  "settings.rootFolderValidationUnavailable":
    "Validering af rodmapper er midlertidigt utilgængelig. Gemte stier er ikke markeret som ugyldige.",
  "settings.unsavedLibraryChangesTitle": "Ikke-gemte ændringer i biblioteket",
  "settings.unsavedLibraryChangesConfirm":
    "Vil du kassere dine ikke-gemte ændringer i biblioteket og forlade denne side?",
  "settings.libraryScanTitle": "Biblioteksscanning",
  "settings.libraryScanButton": "Scan bibliotek",
  "settings.libraryScanRunning": "Scanner bibliotek…",
  "settings.libraryScanSummary":
    "{{imported}} importeret, {{skipped}} sprunget over, {{unmatched}} uden match.",
  "settings.libraryScanFailed": "Biblioteksscanningen mislykkedes.",
  "settings.libraryScanCancel": "Annuller",
  "settings.libraryScanRunInBackground": "Kør i baggrunden",
  "settings.libraryScanCancelFailed":
    "Kunne ikke annullere biblioteksscanningen.",
  "settings.libraryScanCanceledSummary":
    "Biblioteksscanningen er annulleret. {{imported}} importeret, {{skipped}} sprunget over, {{unmatched}} uden match.",
  "settings.libraryScanToastTitle": "Biblioteksscanning: {{facet}}",
  "settings.libraryScanDiscovering": "Finder titler…",
  "settings.libraryScanProgressPending": "Venter på søgning…",
  "settings.libraryScanProgressCalculatingTotal": "Beregner total…",
  "settings.libraryScanProgressScannedCount": "{{count}} scannet",
  "settings.libraryScanTitleMatch": "Titelmatch",
  "settings.libraryScanFilesScanned": "Medieanalyse",
  "settings.libraryScanNoTitleMatchNeeded": "Ingen titelmatchning nødvendig",
  "settings.libraryScanNoFilesToScan": "Ingen medieanalyse nødvendig",
  "settings.libraryScanAlreadyRunning":
    "Biblioteksscanningen for {{facet}} kører allerede.",
  "settings.libraryScanProgressCount": "{{current}} / {{total}}",
  "settings.libraryScanScanningSubtitle":
    "Fandt {{count}} titler · analyserer medier…",
  "settings.libraryScanScanningSubtitle.one":
    "Fandt {{count}} titel · analyserer medier…",
  "settings.libraryScanDoneSubtitle": "Scanning fuldført · {{count}} titler",
  "settings.libraryScanDoneSubtitle.one": "Scanning fuldført · {{count}} titel",
  "settings.libraryScanIssuesSubtitle":
    "Fuldført med problemer · {{count}} titler",
  "settings.libraryScanIssuesSubtitle.one":
    "Fuldført med problemer · {{count}} titel",
  "settings.libraryScanFailedSubtitle": "Scanning mislykkedes",
  "settings.libraryScanCanceledSubtitle": "Scanning annulleret",
  "settings.libraryScanBadgeDone": "Færdig",
  "settings.libraryScanBadgeReview": "Gennemgå",
  "settings.libraryScanBadgeFailed": "Mislykket",
  "settings.libraryScanBadgeCanceled": "Annulleret",
  "settings.libraryScanViewTitles": "Vis {{count}} titler",
  "settings.libraryScanViewTitles.one": "Vis {{count}} titel",
  "settings.libraryScanReviewUnmatched": "Gennemgå {{count}} uden match",
  "jobs.title": "Job",
  "jobs.schedule": "Tidsplan",
  "jobs.never": "Aldrig",
  "jobs.runSummaryCompleted": "Fuldført",
  "jobs.runSummaryRunning": "Kører",
  "jobs.recentRuns": "Seneste kørsler",
  "jobs.loadingRecentRuns": "Indlæser seneste kørsler…",
  "jobs.noRunsYet": "Ingen kørsler registreret endnu.",
  "jobs.healthCheckIssues": "Problemer fra helbredstjek",
  "jobs.fullHashBackfillFailures": "Filer, der ikke kunne hashes",
  "jobs.fullHashBackfillFailuresMore": "…og {{count}} til, som ikke er vist",
  "jobs.nextRunPrefix": "Næste kørsel: {{value}}",
  "jobs.nothingToDo": "Intet at gøre, kontrolleret {{value}}",
  "jobs.startedAt": "Startet {{value}}",
  "activity.jobs.queuedAt": "Sat i kø {{value}}",
  "jobs.completedAt": "Fuldført {{value}}",
  "jobs.failedToTrigger": "Kunne ikke starte job",
  "jobs.column.name": "Navn",
  "jobs.column.schedule": "Tidsplan",
  "jobs.column.nextRun": "Næste kørsel",
  "jobs.column.lastRun": "Seneste kørsel",
  "jobs.column.status": "Status",
  "jobs.action.run": "Kør",
  "jobs.scheduleReason.SCRIPTS_SCHEDULE_INVALID":
    "Denne tidsplan er ikke længere gyldig, så scriptet kører ikke efter den. Rediger scriptet for at vælge en ny tidsplan.",
  "jobs.scheduleReason.unknown":
    "Denne tidsplan kan ikke evalueres, så scriptet kører ikke efter den.",
  "jobs.action.runNow": "Kør nu",
  "jobs.cancelSearchRequested":
    "Annullering anmodet. Det aktuelle søgetrin afsluttes, før de resterende trin stopper.",
  "jobs.cancelSearchNotRunning": "Denne søgning kører ikke længere.",
  "jobs.cancelSearchFailed": "Søgningen kunne ikke annulleres.",
  "jobs.action.runArtworkNow": "Kør nu (tilsidesæt tidsplan)",
  "jobs.status.idle": "Inaktiv",
  "jobs.status.queued": "I kø",
  "jobs.status.discovering": "Søger",
  "jobs.status.running": "Kører",
  "jobs.status.completed": "Fuldført",
  "jobs.status.warning": "Advarsel",
  "jobs.status.failed": "Mislykket",
  "jobs.status.paused": "Sat på pause",
  "jobs.status.cancelling": "Annullerer",
  "jobs.status.cancelled": "Annulleret",
  "jobs.healthCheckReason.ARCHIVE_WORKSPACE_SCRATCH_IN_USE":
    "Downloadarbejdsområder ({{workspaces}}) indeholder {{bytes}} bytes udpakkede arkiver",
  "jobs.healthCheckReason.ARCHIVE_WORKSPACE_EXTRACTIONS_BLOCKED":
    "Downloads, der ikke kunne udpakkes i noget forsøg: {{blocked}}; prøv deres import igen for at forsøge igen",
  "jobs.healthCheckReason.ARCHIVE_WORKSPACE_UNMARKED_ENTRIES":
    "Elementer i .scry-ex-mapperne i biblioteksrodmapper, som ikke er lavet af Scryer og bliver liggende: {{unmarked}}",
  "jobs.triggerSource.manual": "Manuel",
  "jobs.triggerSource.scheduledStartup": "Planlagt ved opstart",
  "jobs.triggerSource.scheduledInterval": "Planlagt interval",
  "jobs.triggerSource.scheduledDaily": "Planlagt dagligt",
  "jobs.triggerSource.systemInternal": "Internt i systemet",
  "jobs.triggerSource.rule": "Regel",
  "jobs.triggerSource.qualityProfile": "Kvalitetsprofil",
  "jobs.builtin.title": "Jobtidsplan",
  "jobs.custom.title": "Dine job",
  "jobs.custom.description":
    "Scripts, du kører efter en tidsplan eller efter behov.",
  "jobs.custom.add": "Tilføj job",
  "jobs.custom.addTitle": "Tilføj job",
  "jobs.custom.editTitle": "Rediger job",
  "jobs.custom.editorDescription":
    "Skriv et script, eller peg på et på disken, og vælg derefter, hvornår det skal køre.",
  "jobs.custom.empty":
    "Ingen job endnu. Tilføj et script for at køre det efter en tidsplan.",
  "jobs.custom.edit": "Rediger job",
  "jobs.custom.enable": "Aktivér job",
  "jobs.custom.disable": "Deaktiver job",
  "jobs.custom.disabled": "Deaktiveret",
  "jobs.custom.delete": "Slet job",
  "jobs.custom.capturedOutput": "Opfanget output",
  "jobs.custom.noOutput": "Ingen kørsler med opfanget output endnu.",
  "jobs.custom.started": "Startet",
  "jobs.custom.duration": "Varighed",
  "jobs.custom.exitCode": "Afslutningskode",
  "deletePreview.counting": "Tæller filer, der skal slettes...",
  "deletePreview.error": "Kan ikke forberede forhåndsvisning af sletning.",
  "deletePreview.folderUnknown":
    "Scryer kan ikke afgøre, hvilken mappe der indeholder denne titels filer, så den sletter intet fra disken.",
  "deletePreview.removeFromCatalogOnly": "Fjern kun fra kataloget",
  "deletePreview.files": "Filer",
  "deletePreview.media": "Medier",
  "deletePreview.subtitles": "Undertekster",
  "deletePreview.images": "Billeder",
  "deletePreview.other": "Andet",
  "deletePreview.folders": "Mapper",
  "deletePreview.samplePaths": "Eksempelstier",
  "deletePreview.confirmPrompt": "Skriv DELETE for at bekræfte denne sletning.",
  "settings.movieSettingsSaved": "Filmindstillinger gemt.",
  "settings.seriesSettingsSaved": "Serieindstillinger gemt.",
  "settings.qualityProfileSection": "Kvalitetsprofil",
  "settings.qualityProfileGlobalLabel": "Standardkvalitetsprofil (global)",
  "settings.qualityProfileNameRequired": "Kvalitetsprofilens navn er påkrævet.",
  "settings.qualityProfileNameDuplicate":
    "Kvalitetsprofilernes navne skal være unikke.",
  "settings.qualityProfileGlobalHelp":
    "Bruges, når en kategori ikke tilsidesætter den.",
  "settings.qualityProfileOverrideLabel":
    "Kvalitetstilsidesættelse for {{category}}",
  "settings.qualityProfileOverridesLabel":
    "Tilsidesættelser af kvalitetsprofil pr. kategori",
  "settings.qualityProfileOverrideHelp":
    "Brug arv for at falde tilbage til den globale standard for denne indholdskategori.",
  "settings.qualityProfileInheritLabel": "Arv fra global",
  "settings.qualityProfileInheritNamed": "Arv fra global ({{name}})",
  "settings.qualityProfileCatalogInvalid":
    "Kataloget over kvalitetsprofiler er ikke gyldig JSON.",
  "settings.qualityProfileUnknown": "Ukendt kvalitetsprofil-id »{{id}}«.",
  "settings.qualitySettingsSaved": "Kvalitetsindstillinger gemt.",
  "settings.audioLanguagePreferences": "Præferencer for lydsprog",
  "settings.audioLanguagePreferencesInfo":
    "Rangér udgivelser efter lydsprog uden at afvise nogen. I modsætning til påkrævede sprog tages en udgivelse uden disse sprog stadig, når der ikke findes noget bedre, og erstattes, når en bedre dukker op.",
  "settings.libraryAudioLanguagePreferencesHelp":
    "Tilsidesættelser for dette bibliotek. En tom liste eller et valg om arv bruger katalogets standard.",
  "settings.audioPreferredLanguages": "Foretrukne sprog",
  "settings.audioPreferredLanguagesHint":
    "I prioriteret rækkefølge. En udgivelse med det første sprog rangeres over en, der kun har det andet, og så videre. En fil uden nogen af dem forbliver et mål for opgradering.",
  "settings.audioPreferredMoveUp": "Flyt {{language}} op",
  "settings.audioPreferredMoveDown": "Flyt {{language}} ned",
  "settings.audioOptionalLanguages": "Valgfrie sprog",
  "settings.audioOptionalLanguagesHint":
    "Rart at have. Blandt udgivelser af samme kvalitet vinder den, der har flest af disse sprog.",
  "settings.audioOptionalKeepSearching":
    "Bliv ved med at søge efter valgfrie sprog",
  "settings.audioOptionalKeepSearchingHint":
    "Når det er slået til, forbliver en fil, der mangler valgfrie sprog, et mål for opgradering. Når det er slået fra, erstatter sådanne udgivelser den stadig, når de findes, men der søges ikke efter dem.",
  "settings.downloadClientRoutingSaved": "Ruter for downloadklienter gemt.",
  "settings.downloadClientRoutingSavedFor":
    "Ruter for downloadklienter gemt for »{{name}}«.",
  "settings.delayProfiles": "Forsinkelsesprofiler",
  "settings.acquisition": "Anskaffelse",
  "settings.acquisitionSaved": "Indstillinger for anskaffelse gemt.",
  "settings.acquisitionIntro":
    "RSS er den faste vej til anskaffelse: hvert ønsket element søges aktivt én gang pr. indekser og overvåges derefter via RSS. Aktiv opfyldning sker i et afmålt tempo og er begrænset.",
  "settings.acquisitionEnabled": "Aktivér automatisk anskaffelse",
  "settings.acquisitionEnabledHelp":
    "Kører anskaffelsesløkken i baggrunden: konvergenssøgninger og RSS-matchning.",
  "qualityProfile.minUpgradeScoreDelta":
    "Minimum pointforskel inden for samme niveau",
  "qualityProfile.minUpgradeScoreDeltaInfo":
    "En udgivelse i samme kvalitetsniveau skal slå den nuværende fils point med mindst så meget.",
  "qualityProfile.minMissingEpisodesForPack":
    "Minimum manglende afsnit for en pakke",
  "qualityProfile.minMissingEpisodesForPackInfo":
    "Der søges kun efter en sæsonpakke, når mindst så mange af sæsonens afsnit mangler. Standard 2. Ved 1 kan en automatisk søgning efter ét manglende afsnit også tage en pakke, som kan downloade afsnit, du allerede har.",
  "qualityProfile.minMissingPercentForSeriesPack":
    "Minimum manglende afsnit for en pakke med flere sæsoner (%)",
  "qualityProfile.minMissingPercentForSeriesPackInfo":
    "En pakke med flere sæsoner overvejes kun, når mere end denne procentdel af seriens afsnit mangler. Standard 30. Ved 0 er ethvert manglende afsnit nok; ved 100 tages pakker med flere sæsoner aldrig.",
  "settings.acquisitionConvergence": "Konvergens og tempo",
  "settings.acquisitionPollIntervalSeconds": "Kontrolinterval (sekunder)",
  "settings.acquisitionPollIntervalSecondsHelp":
    "Hvor ofte downloadklienter kontrolleres for mislykkede downloads.",
  "settings.acquisitionWalkIntervalSeconds":
    "Interval for søgegennemløb (sekunder)",
  "settings.acquisitionWalkIntervalSecondsHelp":
    "Hvor ofte biblioteket kontrolleres for manglende medier og medier, der kan opgraderes, og en portion titler søges. Når en titel tilføjes, en kvalitetsprofil redigeres og lignende, startes et gennemløb med det samme. Et gennemløb kører aldrig oftere end kontrolintervallet.",
  "settings.acquisitionWalkIntensity": "Intensitet for søgegennemløb",
  "settings.acquisitionWalkIntensityHelp":
    "Hvor meget af maskinen søgegennemløbet må bruge. Normal skifter selv til Stille, når mere end 10.000 elementer mangler eller ligger under deres kvalitetsgrænse, så et stort bibliotek forbliver i baggrunden. Ivrig skifter aldrig.",
  "settings.acquisitionWalkIntensity.QUIET":
    "Stille: omkring en tiendedel af tiden, én titel ad gangen",
  "settings.acquisitionWalkIntensity.NORMAL":
    "Normal: omkring en femtedel af tiden, to titler ad gangen",
  "settings.acquisitionWalkIntensity.EAGER":
    "Ivrig: omkring halvdelen af tiden, fire titler ad gangen",
  "settings.acquisitionMaxScopesPerCycle":
    "Maks. elementer evalueret pr. cyklus",
  "settings.acquisitionMaxScopesPerCycleHelp":
    "Loft for evaluering i én opfyldningscyklus. Indekserens hastighedsgrænser – ikke dette antal – bestemmer den faktiske anmodningshastighed.",
  "settings.acquisitionReconvergeDays": "Genkonverger efter (dage)",
  "settings.acquisitionReconvergeDaysHelp":
    "0 deaktiverer det (anbefalet): konvergerede elementer overvåges via RSS. Aktivér kun som en nødkontrol, når et feed viser sig at være ufuldstændigt.",
  "settings.movieAvailability": "Filmtilgængelighed",
  "settings.libraryMovieAvailabilityDescription":
    "Tilsidesæt filmfacettens indstillinger for tilgængelighed for dette bibliotek. Hver film kan stadig angive sin egen minimumstilgængelighed.",
  "settings.movieAvailabilityFacetDescription":
    "Hvornår automatisk søgning begynder at lede efter en film. Hvert filmbibliotek kan tilsidesætte disse indstillinger, og hver film kan angive sin egen minimumstilgængelighed.",
  "settings.movieDefaultAvailability": "Standard minimumstilgængelighed",
  "settings.movieDefaultAvailabilityHelp":
    "Gælder for alle film, der ikke angiver deres egen minimumstilgængelighed.",
  "settings.movieReleaseMarket": "Udgivelsesmarked",
  "settings.movieReleaseMarketHelp":
    "Landekode på to bogstaver efter ISO-3166, der bruges til at vælge biograf-, digitale og fysiske datoer.",
  "settings.movieAvailabilityDelay": "Forskydning af tilgængelighed (dage)",
  "settings.movieAvailabilityDelayHelp":
    "Negative værdier tillader tidlig anskaffelse; positive værdier forsinker den. Nul starter på udgivelsesdatoen.",
  "settings.movieAvailabilityStatus.available": "Tilgængelig",
  "settings.movieAvailabilityStatus.waiting": "Venter",
  "settings.movieAvailabilityStatus.unknown": "Ukendt",
  "settings.movieAvailability.known": "Kendt dato",
  "settings.movieAvailability.estimated": "Anslået dato",
  "settings.movieAvailability.reason.available": "Den valgte tærskel er nået.",
  "settings.movieAvailability.reason.release_dates_unknown":
    "Udgivelsesdatoerne er endnu ikke kendt.",
  "settings.movieAvailability.reason.release_market_refresh_pending":
    "Opdaterer datoer for det valgte marked.",
  "settings.movieAvailability.reason.theatrical_release_date_unknown":
    "Biografpremierens dato er ukendt.",
  "settings.movieAvailability.reason.home_release_date_unknown":
    "Datoen for digital eller fysisk udgivelse er ukendt.",
  "settings.movieAvailability.reason.home_release_date_unusable":
    "Den kendte dato for hjemmeudgivelse kunne ikke læses.",
  "settings.movieAvailability.reason.home_release_date_estimated_worldwide":
    "Anslået ud fra den tidligste digitale eller fysiske udgivelse på et hvilket som helst marked.",
  "settings.movieAvailability.reason.home_release_date_estimated_from_worldwide_theatrical":
    "Anslået 90 dage efter den tidligste biografpremiere på et hvilket som helst marked.",
  "settings.movieAvailability.reason.theatrical_release_date_estimated_worldwide":
    "Anslået ud fra den tidligste biografpremiere på et hvilket som helst marked.",
  "settings.movieAvailability.reason.theatrical_release_date_estimated_from_worldwide_home":
    "Anslået ud fra den tidligste hjemmeudgivelse på et hvilket som helst marked.",
  "settings.movieAvailability.reason.waiting_for_release_date":
    "Venter på udgivelsesdato.",
  "settings.movieAvailability.reason.effective_release_date_out_of_range":
    "Den gældende udgivelsesdato er uden for intervallet.",
  "settings.delayProfileExisting": "Eksisterende forsinkelsesprofiler",
  "settings.delayProfileNone":
    "Ingen forsinkelsesprofiler konfigureret. Udgivelser hentes med det samme.",
  "settings.delayProfileCreate": "Opret profil",
  "settings.delayProfileCreateNew": "Opret ny forsinkelsesprofil",
  "settings.delayProfileEdit": "Rediger profil",
  "settings.delayProfileConfirmDiscardTitle":
    "Kassér de aktuelle ændringer i forsinkelsesprofilen?",
  "settings.delayProfileConfirmDiscardDescription":
    "Dine aktuelle ændringer i forsinkelsesprofilen går tabt.",
  "settings.delayProfileDeleteConfirm": "Slet denne forsinkelsesprofil?",
  "settings.delayProfileNameLabel": "Navn",
  "settings.delayProfileNamePlaceholder": "f.eks. Vent på bedre kvalitet",
  "settings.delayProfileNameRequired":
    "Forsinkelsesprofilens navn er påkrævet.",
  "settings.delayProfileUsenetDelay": "Usenet-forsinkelse (minutter)",
  "settings.delayProfileUsenetDelayHelp":
    "Hvor længe usenet-udgivelser holdes tilbage, før de hentes. 0 = hent med det samme.",
  "settings.delayProfileTorrentDelay": "Torrent-forsinkelse (minutter)",
  "settings.delayProfileTorrentDelayHelp":
    "Hvor længe torrent-udgivelser holdes tilbage, før de hentes. 0 = hent med det samme.",
  "settings.delayProfileProtocolModeLabel": "Protokoltilstand",
  "settings.delayProfileProtocolModeHelp":
    "Forsinkelser måles fra det tidspunkt, din indekser offentliggjorde udgivelsen. Den foretrukne protokol vælger mellem ellers ligeværdige udgivelser og styrer, om forsinkelsen kan omgås.",
  "settings.delayProfileProtocolMode.preferUsenet": "Foretræk Usenet",
  "settings.delayProfileProtocolMode.preferTorrent": "Foretræk torrent",
  "settings.delayProfileProtocolMode.onlyUsenet": "Kun Usenet",
  "settings.delayProfileProtocolMode.onlyTorrent": "Kun torrent",
  "settings.delayProfileMinAge": "Minimumsalder (minutter)",
  "settings.delayProfileMinAgeHelp":
    "Kun Usenet. Fast grænse – udgivelser, der er yngre end dette, holdes tilbage uanset point. Forhindrer hentning af ufuldstændige NZB'er. 0 = deaktiveret.",
  "settings.delayProfileBypassLabel": "Pointtærskel for omgåelse",
  "settings.delayProfileBypassPlaceholder":
    "Lad feltet være tomt for aldrig at omgå",
  "settings.delayProfileBypassHelp":
    "Hvis en udgivelse på den foretrukne protokol får point på eller over denne tærskel, så hent den med det samme uanset forsinkelsen.",
  "settings.delayProfileBypassHighestQualityLabel":
    "Omgå forsinkelse for højeste kvalitet",
  "settings.delayProfileBypassHighestQualityHelp":
    "Hent den berettigede udgivelse med højeste kvalitet med det samme, når den er på den foretrukne protokol.",
  "settings.delayProfileFacetsLabel": "Gælder for",
  "settings.delayProfileFacetsHelp":
    "Hvilke indholdstyper denne profil gælder for. Lad alle være umarkerede for alle typer.",
  "settings.delayProfileLibrariesLabel": "Biblioteker",
  "settings.delayProfileLibrariesHelp":
    "Biblioteker, som denne profil gælder for. Lad alle være valgt for at gælde for alle biblioteker. Sletning af en profils sidste bibliotek deaktiverer profilen.",
  "settings.delayProfileUnknownLibrary": "Ukendt bibliotek",
  "settings.delayProfileAllFacets": "Alle",
  "settings.delayProfileTagsLabel": "Mærker",
  "settings.delayProfileTagsPlaceholder":
    "Kommaseparerede mærker (tomt = standard for alt andet)",
  "settings.delayProfileTagsHelp":
    "Match titler efter mærke. Tomt betyder, at denne profil er standard for alt andet.",
  "settings.delayProfilePriorityLabel": "Prioritet",
  "settings.delayProfilePriorityHelp":
    "Lavere tal = højere prioritet. Den første matchende profil vinder.",
  "settings.delayProfileEnabledLabel": "Aktiveret",
  "settings.delayProfilesSaved": "Forsinkelsesprofiler gemt.",
  "settings.delayProfileSaveError": "Kunne ikke gemme forsinkelsesprofiler.",
  "settings.seedingProfiles": "Seedingprofiler",
  "settings.seedingProfileExisting": "Eksisterende seedingprofiler",
  "settings.seedingProfileNone":
    "Ingen seedingprofiler konfigureret. Torrents hentes uden seedingmål fra Scryer og følger downloadklientens egne grænser.",
  "settings.seedingProfileCreate": "Opret profil",
  "settings.seedingProfileCreateNew": "Opret ny seedingprofil",
  "settings.seedingProfileEdit": "Rediger profil",
  "settings.seedingProfileConfirmDiscardTitle":
    "Kassér de aktuelle ændringer i seedingprofilen?",
  "settings.seedingProfileConfirmDiscardDescription":
    "Dine aktuelle ændringer i seedingprofilen går tabt.",
  "settings.seedingProfileDeleteConfirm": "Slet denne seedingprofil?",
  "settings.seedingProfileNameLabel": "Navn",
  "settings.seedingProfileNamePlaceholder":
    "f.eks. Privat tracker – forhold 1,0",
  "settings.seedingProfileGoalPlaceholder":
    "Lad feltet være tomt for at bruge klientens egen grænse",
  "settings.seedingProfileRatioLabel": "Forhold",
  "settings.seedingProfileRatioHelp":
    "Stop seeding, når dette deleforhold er nået. Angiv 0.00 for ingen seedingforpligtelse; overholdte minimumskrav fra trackere kan hæve det. Tomt overlader det til downloadklientens egen grænse.",
  "settings.seedingProfileNameRequired": "Angiv et navn til denne profil.",
  "settings.seedingProfileRatioInvalid":
    "Angiv et tal på nul eller mere, eller lad feltet være tomt.",
  "settings.seedingProfileDurationInvalid":
    "Angiv en varighed som 90m, 36h, 1d 12h eller 2w, eller lad feltet være tomt.",
  "settings.seedingProfileMinimumSeedersInvalid":
    "Angiv et helt tal på 0 eller mere, eller lad feltet være tomt.",
  "settings.seedingProfileSeedTimeFormatHint":
    "Varighed som 90m, 36h, 1d 12h eller 2w. Et tal alene er minutter.",
  "settings.seedingProfileSeedTimeLabel": "Seedingtid",
  "settings.seedingProfileMinimumSeedersLabel": "Minimum seedere",
  "settings.seedingProfileMinimumSeedersHelp":
    "Udgivelser fra en indekser, der bruger denne profil, skal have mindst så mange seedere for at blive hentet. Lad feltet være tomt for at bruge systemets standard; angiv 0 for at slå kontrollen fra.",
  "settings.seedingProfileMinimumSeedersUnknownHelp":
    "Indeksere, der ikke rapporterer et antal seedere, er altid berettigede.",
  "settings.seedingProfileMinimumSeedersRoutingHelp":
    "En profil, der kun er tildelt gennem en rutepost for en downloadklient, anvender ikke sit minimum: kontrollen kører, før en klient vælges, så den ser på indekserens profil, derefter en profil importeret fra Prowlarr og derefter standardprofilen.",
  "settings.seedingProfileMinimumSeedersInheritHelp":
    "Et tomt felt arver indstillingen »Standard minimum seedere«, ikke en værdi importeret fra Prowlarr – tildeles denne profil til en indekser, der administreres af Prowlarr, erstatter den det importerede minimum.",
  "settings.seedingProfileMinimumSeedersPlaceholder":
    "Lad feltet være tomt for at bruge systemets standard",
  "settings.seedingProfileMinimumSeedersOffBadge": "Seederkontrol slået fra",
  "settings.seedingProfileMinimumSeedersBadge": "≥ {{value}} seedere",
  "settings.seedingMinimumSeedersFloorLabel": "Standard minimum seedere",
  "settings.seedingMinimumSeedersFloorHelp":
    "Anvendes, når ingen seedingprofil dækker den indekser, en udgivelse kom fra. Angiv 0 for at tillade udgivelser uden seedere overalt.",
  "settings.seedingMinimumSeedersFloorSaved": "Standard minimum seedere gemt.",
  "settings.seedingProfileSeedTimeHelp":
    "Stop seeding, når torrenten har seedet så længe. Tomt overlader det til downloadklientens egen grænse.",
  "settings.seedingProfileSeedTimeTransmissionHelp":
    "Transmission har ingen samlet grænse for seedingtid, så dette svarer der til dens grænse for inaktivitet.",
  "settings.seedingProfileBehaviorColumn": "Adfærd",
  "settings.seedingProfileSeasonPackSummary": "Sæsonpakker: {{value}}",
  "settings.seedingProfileIgnoresMinimums": "Ignorerer trackeres minimumskrav",
  "settings.seedingProfileNoneAvailable":
    "Ingen profiler endnu – opret en under Indstillinger → Seedingprofiler",
  "settings.seedingProfileSeasonPackAdvanced":
    "Tilsidesættelser for sæsonpakker (avanceret)",
  "settings.seedingProfileSeasonPackModeLabel": "Mål for sæsonpakker",
  "settings.seedingProfileSeasonPackModeHelp":
    "»Arv« bruger målene ovenfor også for sæsonpakker. »Tilsidesæt« anvender i stedet målene for sæsonpakker.",
  "settings.seedingProfileSeasonPackInherit": "Arv",
  "settings.seedingProfileSeasonPackOverride": "Tilsidesæt",
  "settings.seedingProfileSeasonPackRatioLabel": "Forhold for sæsonpakker",
  "settings.seedingProfileSeasonPackSeedTimeLabel":
    "Seedingtid for sæsonpakker",
  "settings.seedingProfileSeasonPackGoalsHelp":
    "Bruges kun i tilsidesættelsestilstand. Et forhold på 0.00 giver ingen seedingforpligtelse; overholdte minimumskrav fra trackere kan hæve det. Et tomt felt overlader det mål til downloadklienten.",
  "settings.seedingProfileHonorTrackerMinimumsLabel":
    "Overhold trackeres minimumskrav",
  "settings.seedingProfileHonorTrackerMinimumsHelp":
    "Hæv de fastlagte mål til det minimumsforhold og den seedingtid, en udgivelse angiver, så private trackere ikke registrerer et hit-and-run.",
  "settings.seedingProfilePostImportTrackingLabel": "Efter import",
  "settings.seedingProfilePostImportTrackingHelp":
    "Om Scryer fortsat administrerer torrenten, når filerne er importeret.",
  "settings.seedingProfilePostImportTrackingPark":
    "Fortsæt med at administrere, indtil målene er nået",
  "settings.seedingProfilePostImportTrackingHandOff":
    "Overlad til downloadklienten",
  "settings.seedingProfilePostImportTrackingHandOffBadge": "Overladt",
  "settings.seedingProfilePostImportTrackingHandOffHelp":
    "Efter import holder Scryer op med at administrere denne torrent: posten bliver i klienten, fjernes aldrig automatisk og forlader køen. Seedingmål og handlingen ved nået mål gælder ikke længere – klientens egne grænser tager over. Filer importeres stadig via hårdt link eller kopi, mens torrenten seeder.",
  "settings.seedingProfileGoalMetActionLabel": "Når målet er nået",
  "settings.seedingProfileGoalMetActionHelp":
    "Hvad der sker med torrenten, når dens seedingmål er nået.",
  "settings.seedingProfileGoalMetRemoveEntry": "Fjern post",
  "settings.seedingProfileGoalMetStopSeeding": "Stop seeding",
  "settings.seedingProfileGoalMetKeep": "Fortsæt seeding",
  "settings.seedingProfileNeverRemoveLabel": "Fjern aldrig",
  "settings.seedingProfileNeverRemoveHelp":
    "Blokerer al automatisk fjernelse af torrents hentet under denne profil, også når målet er nået. Du skal selv fjerne dem.",
  "settings.seedingProfileNeverRemoveBadge": "Fjernes aldrig",
  "settings.seedingProfileDefaultTitle": "Standard seedingprofil",
  "settings.seedingProfileDefaultLabel":
    "Gælder, når intet mere specifikt passer",
  "settings.seedingProfileDefaultHelp":
    "Bruges til torrenthentninger, når hverken indekseren eller downloadklientens rutepost angiver en profil.",
  "settings.seedingProfileDefaultNone":
    "Ingen standard – brug klientens egne grænser",
  "settings.seedingProfileDefaultBadge": "Standard",
  "settings.seedingProfileMissing": "Manglende profil »{{id}}«",
  "settings.seedingProfileSaved": "Seedingprofil gemt.",
  "settings.seedingProfileSaveError": "Kunne ikke gemme seedingprofilen.",
  "settings.seedingProfileDeleted": "Seedingprofil slettet.",
  "settings.seedingProfileDeleteError": "Kunne ikke slette seedingprofilen.",
  "settings.seedingProfileDefaultSaved": "Standard seedingprofil gemt.",
  "settings.seedingProfileProwlarrManaged": "Administreres af Prowlarr",
  "settings.seedingProfileProwlarrManagedMinimum":
    "Administreres af Prowlarr · minimum {{count}} seedere",
  "settings.seedingProfileProwlarrManagedMinimumOne":
    "Administreres af Prowlarr · minimum 1 seeder",
  "settings.seedingProfileProwlarrManagedMinimumOff":
    "Administreres af Prowlarr · seederkontrol slået fra",
  "settings.seedingProfileInherit": "Arv standard",
  "settings.seedingProfileInheritProwlarrMinimum":
    "Arv standard · Prowlarr-minimum {{count}} seedere",
  "settings.seedingProfileInheritProwlarrMinimumOne":
    "Arv standard · Prowlarr-minimum 1 seeder",
  "settings.seedingProfileInheritProwlarrMinimumOff":
    "Arv standard · Prowlarrs seederkontrol slået fra",
  "settings.seedingProfileRoutingInherit": "Arv global standard",
  "settings.seedingProfileColumn": "Seedingprofil",
  "settings.seedingProfileIndexerLabel": "Seedingprofil for {{name}}",
  "settings.seedingProfileRoutingLabel": "Seedingprofil for {{name}}",
  "settings.seedingProfileNotApplicable": "Kun torrentindeksere",
  "status.indexerSeedingProfileSaving": "Gemmer seedingprofil…",
  "status.indexerSeedingProfileSaved": "Seedingprofil gemt for »{{name}}«.",
  "settings.mediaServersSection": "Medieserverforbindelser",
  "settings.mediaServerCreate": "Gem medieserver",
  "settings.mediaServerCreateNew": "Tilslut en ny medieserver",
  "settings.mediaServerUpdate": "Opdater medieserver",
  "settings.mediaServerConfirmDiscardTitle":
    "Kassér de aktuelle ændringer i medieserveren?",
  "settings.mediaServerConfirmDiscardDescription":
    "Dine aktuelle ændringer i medieserveren går tabt.",
  "settings.mediaServerAuthCapabilities": "Tilladelser",
  "settings.mediaServerAutoAddEnabled":
    "Tilføj automatisk nye verificerede brugere",
  "settings.mediaServerRefreshOffer":
    "Opdater denne servers bibliotek, når Scryer importerer, omdøber, sletter eller flytter medier",
  "settings.mediaServerRefreshOfferHelp":
    "Abonnerer denne forbindelse under Notifikationer på: {{events}}. Du kan ændre eller fjerne det der.",
  "settings.mediaServerRefreshPluginMissing":
    "Opdatering af biblioteket efter import kræver denne servers notifikationsplugin, som ikke er installeret. For at installere det skal du åbne",
  "settings.mediaServerSiloApiUrl": "Silo API-adresse",
  "settings.mediaServerSiloApiUrlHelp":
    "For en Jellyfin-forbindelse, der serveres af Silo: Silos egen API-adresse, som Scryer bruger til det, Jellyfins API ikke kan, f.eks. at sende overlays. Lad feltet være tomt for Jellyfin.",
  "settings.mediaServerSiloDetected": "Silo fundet",
  "settings.mediaServerPathMappings": "Stitilknytninger",
  "settings.mediaServerPathMappingsHelp":
    "Hver regel gemmes som serversti => Scryer-sti.",
  "settings.mediaServerValidation": "Navn og basis-URL er påkrævet.",
  "settings.noMediaServersFound": "Ingen medieserverforbindelser fundet.",
  "settings.capabilities": "Funktioner",
  "settings.credentials": "Loginoplysninger",
  "settings.watchHistory": "Visningshistorik",
  "settings.watchHistoryNotRead": "Ikke læst endnu",
  "settings.watchHistoryLastFullRead": "Seneste fulde læsning {{time}}",
  "settings.watchHistoryIncomplete": "Seneste læsning ufuldstændig",
  "settings.watchHistoryIncompleteHelp":
    "Livscyklusregler behandler visningshistorik som ukendt, indtil alle aktiverede medieservere er læst fuldt ud. Årsag: {{reason}}",
  "settings.watchHistorySignalCount":
    "Sete elementer: {{count}} · tilknyttede konti: {{accounts}}",
  "settings.watchHistoryDisabled": "Læses ikke, mens den er deaktiveret",
  "settings.watchHistoryStale": "Forældet",
  "settings.watchHistoryStaleHelp":
    "Livscyklusregler behandler visningshistorik som ukendt, indtil alle aktiverede medieservere for nylig er læst fuldt ud.",
  "settings.watchSyncReason.credentialMissing":
    "Der er ikke gemt nogen API-nøgle for denne forbindelse.",
  "settings.watchSyncReason.providerUnsupported":
    "Denne type medieserver understøtter ikke læsning af visningshistorik.",
  "settings.watchSyncReason.baseUrlInvalid":
    "Forbindelsens basis-URL er ikke en brugbar adresse.",
  "settings.watchSyncReason.plexServerNotSelected":
    "Der er ikke valgt nogen Plex-server for denne forbindelse.",
  "settings.watchSyncReason.plexServerUnreachable":
    "Den valgte Plex-server er ikke angivet på kontoen eller angiver ingen adresse, den kan nås på.",
  "settings.watchSyncReason.plexAccountIdInvalid":
    "En tilknyttet Plex-konto har et id, serveren ikke kan slå op.",
  "settings.watchSyncReason.participantIdMissing":
    "En tilknyttet konto har intet medieserverbruger-id.",
  "settings.watchSyncReason.accessDenied": "Medieserveren nægtede adgang.",
  "settings.watchSyncReason.requestRejected":
    "Medieserveren afviste anmodningen.",
  "settings.watchSyncReason.requestFailed": "Medieserveren kunne ikke nås.",
  "settings.watchSyncReason.responseUnreadable":
    "Medieserveren sendte et svar, som Scryer ikke kunne læse.",
  "settings.watchSyncReason.itemsUnreadable":
    "Nogle sete elementer kunne ikke læses.",
  "settings.watchSyncReason.pagingNotHonoured":
    "Medieserveren returnerede ikke sin visningshistorik side for side som anmodet.",
  "settings.watchSyncReason.filterNotHonoured":
    "Medieserveren returnerede usete elementer, da der blev bedt om sete.",
  "settings.watchSyncReason.unmappedPlayedMovies":
    "Nogle sete film kunne ikke matches med en titel i biblioteket.",
  "settings.watchSyncReason.unplacedFavorites":
    "Nogle favoritter kunne ikke matches med medier i biblioteket, så den kontos favoritter regnes ikke som kendte.",
  "settings.watchSyncReason.storeFailed":
    "Scryer kunne ikke gemme den visningshistorik, den læste.",
  "settings.watchSyncReason.sourceUnavailable":
    "Læsning af visningshistorik er ikke tilgængelig i dette build.",
  "settings.apiKeyConfigured": "API-nøgle gemt",
  "settings.apiKeyMissing": "API-nøgle mangler",
  "settings.plexServerSelected": "Plex-server valgt",
  "settings.plexServerMissing": "Plex-server ikke valgt",
  "settings.discoverPlexServers": "Log ind med Plex for at finde servere",
  "settings.plexServer": "Plex-server",
  "settings.plexServerDiscoveryEmpty":
    "Plex returnerede ingen tilgængelige servere.",
  "settings.plexServerDiscoveryRequired":
    "Log ind med Plex, og vælg en server, før du aktiverer Plex-login, tilknytning eller automatisk tilføjelse.",
  "settings.setupViaApiKey": "Konfiguration via API-nøgle",
  "settings.loginAsAdmin": "Log ind som administrator",
  "settings.clearSavedApiKey": "Ryd gemt API-nøgle",
  "settings.adminUsername": "Administratorbrugernavn",
  "settings.adminPassword": "Administratoradgangskode",
  "settings.downloadClientCreate": "Tilslut en downloadklient",
  "settings.downloadClientCreateNew": "Tilslut en downloadklient",
  "settings.downloadClientUpdate": "Opdater downloadklient",
  "settings.downloadClientConfirmDiscardTitle":
    "Kassér de aktuelle ændringer i downloadklienten?",
  "settings.downloadClientConfirmDiscardDescription":
    "Dine aktuelle ændringer i downloadklienten går tabt.",
  "settings.downloadClientUseSsl": "Brug SSL",
  "settings.downloadClientUrlBase": "URL-base",
  "settings.downloadClientUrlPreview": "Beregnet basis-URL",
  "settings.downloadClientCategory": "Kategori",
  "settings.downloadClientRecentPriority": "Prioritet for nye i kø",
  "settings.downloadClientOlderPriority": "Prioritet for ældre i kø",
  "settings.downloadClientPriorityForce": "Tving",
  "settings.downloadClientPriorityVeryHigh": "Meget høj",
  "settings.downloadClientPriorityHigh": "Høj",
  "settings.downloadClientPriorityNormal": "Normal",
  "settings.downloadClientPriorityLow": "Lav",
  "settings.downloadClientPriorityVeryLow": "Meget lav",
  "settings.downloadClientPriority": "Prioritet",
  "settings.downloadClientRemoveCompleted": "Fjern fuldførte",
  "settings.downloadClientRemoveFailed": "Fjern mislykkede",
  "settings.downloadClientRemoveFailedTorrentHelp":
    "»Fjern mislykkede« omfatter downloads, der mislykkedes i klienten. En torrent, hvis import Scryer afviste, ryddes altid op som en importeret: den seeder til sit mål, og derefter fjerner klienten den.",
  "settings.downloadClientUseSslInfo":
    "Brug SSL/TLS ved forbindelse til denne downloadklient.",
  "settings.downloadClientFilesystemPathMapping":
    "Tilknytning af filsystemstier (avanceret)",
  "settings.downloadClientFilesystemPathMappingHelp":
    "Fjernstitilknytninger er sjældent nødvendige. Brug dem kun, når Scryer og denne downloadklient ser den samme downloadmappe under forskellige filsystemstier.",
  "settings.downloadClientRemotePathMappings": "Fjernstitilknytninger",
  "settings.downloadClientRemotePathMappingsHelp":
    "Hver regel gemmes som FJERN => LOKAL.",
  "settings.downloadClientRemotePathMappingsRemoteLabel": "Fjernsti",
  "settings.downloadClientRemotePathMappingsRemoteHelp":
    "Sti rapporteret af downloadklienten.",
  "settings.downloadClientRemotePathMappingsLocalLabel": "Lokal sti",
  "settings.downloadClientRemotePathMappingsLocalHelp":
    "Sti, som Scryer skal bruge på denne maskine.",
  "settings.downloadClientRemotePathMappingsAdd": "Tilføj tilknytning",
  "settings.downloadClientRemotePathMappingsEmptyState":
    "Der er endnu ikke konfigureret nogen stitilknytninger. Tilføj kun en, hvis Scryer ikke kan læse den sti, downloadklienten rapporterer.",
  "settings.downloadClientRemotePathMappingsExampleLabel": "Eksempel",
  "settings.downloadClientRemotePathMappingsRemoteRequired":
    "Fjernsti er påkrævet, når der findes en tilknytningsrække.",
  "settings.downloadClientRemotePathMappingsLocalRequired":
    "Lokal sti er påkrævet, når der findes en tilknytningsrække.",
  "settings.downloadClientRemotePathMappingsLocalAbsolute":
    "Lokal sti skal være en absolut sti.",
  "settings.downloadClientRemotePathMappingsRemoteDuplicate":
    "Fjernstien er en dublet af en anden tilknytning i denne klient.",
  "settings.downloadClientSabnzbdAuthHelp":
    "SABnzbd understøtter enten en API-nøgle eller brugernavn/adgangskode. For Decypharr er det typisk vært :8282, URL-base /sabnzbd, brugernavn = din Arr-URL, adgangskode = dit Arr-token.",
  "settings.downloadClientSabnzbdNzbdavHelp":
    "For NzbDav skal du pege SAB-kompatible fuldførte downloads på den monterede sti med completed-symlinks, sikre dig, at Scryer kan læse den montering lokalt, og tilføje fjernstitilknytninger, hvis NzbDav rapporterer en anden synlig sti.",
  "settings.downloadClientQbittorrentDecypharrHelp":
    "For qBittorrent med Decypharr bag skal du bruge din Arr-URL som brugernavn og dit Arr-token som adgangskode. Angiv det tilsvarende Arr-navn, f.eks. radarr eller sonarr, under Ruter for downloadklienter for den facet.",
  "settings.downloadClientDecypharrFilesystemHelp":
    "Import af fuldførte downloads virker kun fra stier, Scryer kan læse lokalt. For Decypharr og NzbDav importerer Scryer fra den mappe med symbolske links til fuldførte downloads, som klienten rapporterer, så montér den sti i Scryer, og tilføj fjernstitilknytninger, når de rapporterede stier er forskellige.",
  "settings.downloadClientNamePlaceholder": "Min downloadklient",
  "settings.downloadClientHostPlaceholder": "download.example.com",
  "settings.downloadClientUrlBasePlaceholder": "f.eks. api",
  "settings.downloadClientPortPlaceholder": "8080",
  "settings.downloadClientCategoryPlaceholder": "series",
  "settings.downloadClientStatus": "Status",
  "settings.downloadClientLastError": "Fejl",
  "settings.downloadClientLastSeen": "Set {{time}}",
  "settings.downloadClientNoActivity": "Ingen aktivitet",
  "settings.downloadClientRoutingScope":
    "Downloadklientens metadata for {{scope}}",
  "settings.downloadClientRoutingGloballyEnabled": "Globalt aktiveret",
  "settings.downloadClientRoutingEnabled": "Aktiveret",
  "settings.noDownloadClientsFound": "Ingen downloadklienter fundet.",
  "settings.indexerRoutingScope": "Indekserens metadata for {{scope}}",
  "settings.indexerRoutingCategories": "Kategorier",
  "settings.indexerRoutingGloballyEnabled": "Globalt aktiveret",
  "settings.indexerRoutingEnabled": "Aktiveret",
  "settings.indexerRoutingCategoriesPlaceholder": "Vælg kategorier",
  "settings.indexerRoutingNoIndexers": "Ingen indeksere fundet.",
  "settings.indexerRoutingCustomCategories": "Brugerdefinerede koder",
  "settings.indexerRoutingCustomCategoryPlaceholder":
    "Numerisk id fra indekserens funktioner",
  "settings.indexerRoutingCustomCategoryAdd": "Tilføj",
  "settings.indexerRoutingIndexerCategories": "Også på denne indekser",
  "settings.indexerCategorySeries": "Serier",
  "settings.indexerCategoryMovies": "Film",
  "settings.indexerCategoryOther": "Andet",
  "settings.indexerCategoryForeign": "Udenlandsk",
  "settings.indexerCategorySd": "SD",
  "settings.indexerCategoryHd": "HD",
  "settings.indexerCategoryUhd": "UHD",
  "settings.indexerCategorySport": "Sport",
  "settings.indexerCategoryAnime": "Anime",
  "settings.indexerCategoryDocumentary": "Dokumentar",
  "settings.indexerCategoryBluRay": "Blu-ray",
  "settings.indexerCategoryThreeD": "3D",
  "settings.indexerCategoryMisc": "Diverse",
  "indexerCategory.labelCategory": "Kategori",
  "settings.downloadClientValidation": "Navn og vært er påkrævet.",
  "settings.downloadClientBaseUrlRequired":
    "En gyldig vært og port er påkrævet.",
  "settings.folderTemplateLabel": "Mappeskabelon",
  "settings.folderTemplatePlaceholder": "Pladsholder",
  "settings.folderTemplateRequired": "Mappeskabelon er påkrævet.",
  "settings.seasonFolderTemplateLabel": "Skabelon for sæsonmappe",
  "settings.seasonFolderTemplatePlaceholder": "Sæson {season}",
  "settings.seasonFolderTemplateRequired":
    "Skabelon for sæsonmappe er påkrævet.",
  "settings.specialsFolderTemplateLabel": "Skabelon for specialafsnitsmappe",
  "settings.specialsFolderTemplatePlaceholder": "Specialafsnit",
  "settings.specialsFolderTemplateRequired":
    "Skabelon for specialafsnitsmappe er påkrævet.",
  "settings.seasonFolderTemplateMustContainSeason":
    "Skabelonen for sæsonmappe skal indeholde {season}.",
  "settings.seasonFolderValidationUnknownToken":
    "Skabeloner for sæsonmapper understøtter {season}, titel, år og eksterne id-tokens. Ugyldigt token: {{token}}",
  "settings.folderRenameSectionTitle": "Omdøbning af mapper",
  "settings.folderValidationUnknownToken":
    "Mappeskabeloner understøtter {title}, {year} og eksterne id-tokens. Ugyldigt token: {{token}}",
  "settings.folderValidationEmpty": "Mappeskabelonen må ikke være tom",
  "settings.folderValidationLeafTitleToken":
    "Den sidste mappe i skabelonen skal indeholde en titel eller et eksternt id-token",
  "settings.folderValidationIllegalCharacter":
    "Mappeskabelonen indeholder et ugyldigt filsystemtegn: {{character}}",
  "settings.renameTemplateLabel": "Omdøbningsskabelon",
  "settings.renameTemplateNoExtensionTitle": "Gem uden {ext}?",
  "settings.renameTemplateNoExtensionDescription":
    "Denne omdøbningsskabelon har intet {ext}-token. Scryer tilføjer hver fils filtypenavn til slutningen af navnet.",
  "settings.renameTemplateNoExtensionConfirm": "Gem alligevel",
  "settings.renameTemplatePlaceholder": "Pladsholder",
  "settings.renameTemplateRequired": "Omdøbningsskabelon er påkrævet.",
  "settings.renameCollisionPolicyLabel": "Politik for kollisioner",
  "settings.renameCollisionPolicySkip": "Spring over",
  "settings.renameCollisionPolicyError": "Fejl",
  "settings.renameCollisionPolicyReplaceIfBetter": "Erstat, hvis bedre",
  "settings.renameMissingMetadataPolicyLabel": "Politik for manglende metadata",
  "settings.renameMissingMetadataPolicyFallbackTitle": "Fald tilbage til titel",
  "settings.renameMissingMetadataPolicySkip": "Spring over",
  "settings.renameSectionTitle": "Omdøbning af filer",
  "settings.renameReferenceTitle": "Reference",
  "settings.renameReferenceTokens": "Tokens",
  "settings.renameReferenceFunctions": "Funktioner",
  "settings.renameReferenceFiles": "Filer",
  "settings.renameReferenceFolders": "Mapper",
  "settings.renameLiteralBracesLabel": "Bogstavelige klammer",
  "settings.renameFunctionTruncateTitle": "Længde",
  "settings.renameFunctionOptionalGroupTitle": "Valgfri gruppe",
  "settings.renameOptionalGroupDescription":
    "Vis kun gruppen, når dens vagttoken har en værdi. Valgfrie grupper kan ikke indlejres.",
  "settings.renameFunctionWhitespaceTitle": "Mellemrum",
  "settings.renameFunctionWhitespaceDescription":
    "Brug ét mellemrumsfilter til at vælge skilletegnet for tokentekst.",
  "settings.renameFunctionPaddingTitle": "Taludfyldning",
  "settings.renameFunctionChainTitle": "Kædning",
  "settings.renameFunctionBracesTitle": "Klammer",
  "settings.renameTruncateFilterLabel":
    "Begræns et token til de første N tegn.",
  "settings.renameNumberPaddingLabel": "Udfyld numeriske tokens til N cifre.",
  "settings.renameSpaceUnderscoreFilterLabel":
    "Erstat mellemrum med understregninger.",
  "settings.renameSpaceDotFilterLabel": "Erstat mellemrum med punktummer.",
  "settings.renameSpaceDashFilterLabel": "Erstat mellemrum med bindestreger.",
  "settings.renameSpaceRemoveFilterLabel":
    "Fjern mellemrum fra tokenets værdi.",
  "settings.renameFilterChainLabel": "Kør filtre fra venstre mod højre.",
  "settings.renameTokenTitle": "Titelnavn",
  "settings.renameTokenYear": "Udgivelsesår",
  "settings.renameTokenTitleWithYear":
    "Titelnavn efterfulgt af året, kun tilføjet, når navnet ikke allerede slutter med det",
  "settings.renameTokenTitleWithoutYear":
    "Titelnavn med et eventuelt år i slutningen fjernet",
  "settings.renameTokenTitleWithArticle":
    "Titel med en indledende artikel flyttet til slutningen ud fra dens metadatasprog",
  "settings.renameTokenTitleFirstCharacter":
    "Første bogstav eller ciffer efter sprogbevidst sortering af artikler; bevarer ikke-latinske tegn og falder tilbage til _",
  "rename.namingLanguage": "Navngivningssprog: {{language}}",
  "rename.organizingFolderChanges":
    "Titler, der skifter ordningsmappe: {{count}}",
  "settings.renameTokenQuality": "Kvalitet (f.eks. 1080p)",
  "settings.renameTokenEdition": "Udgave (f.eks. Director's Cut)",
  "settings.renameTokenImdbId": "IMDb-id",
  "settings.renameTokenTmdbId": "TMDb-id",
  "settings.renameTokenTvdbId": "TVDb-id",
  "settings.renameTokenAnidbId": "AniDB-id",
  "settings.renameTokenMalId": "MAL-id",
  "settings.renameTokenAnilistId": "AniList-id",
  "settings.renameTokenSource": "Kilde (f.eks. BluRay, WEB-DL)",
  "settings.renameTokenDynamicRange":
    "Dynamisk område (f.eks. HDR10, DV, HDR10+)",
  "settings.renameTokenRevision": "Udgivelsesrevision (Proper/REPACK)",
  "settings.renameTokenIs3d": "3D-markør",
  "settings.renameTokenVideoCodec": "Videocodec (f.eks. x265)",
  "settings.renameTokenAudioCodec": "Lydcodec (f.eks. DTS)",
  "settings.renameTokenAudioChannels": "Lydkanaler (f.eks. 5.1)",
  "settings.renameTokenAudioLanguages": "Sprog i lydspor (f.eks. JPN+ENG)",
  "settings.renameTokenVideoBitDepth": "Videobitdybde (f.eks. 10)",
  "settings.renameTokenSeason": "Sæsonnummer",
  "settings.renameTokenSeasonOrder": "Sæsonrækkefølge (placering i handlingen)",
  "settings.renameTokenSeasonName": "Sæsonnavn under fællesskabsnummerering",
  "settings.renameTokenEpisode": "Afsnitsnummer",
  "settings.renameTokenAbsoluteEpisode": "Absolut afsnitsnummer",
  "settings.renameTokenEpisodeTitle": "Afsnitstitel",
  "settings.renameTokenGroup": "Udgivelsesgruppe",
  "settings.renameTokenExt": "Filtypenavn",
  "settings.renameValidationUnmatchedOpen": "Uparret åbningsklamme '{'",
  "settings.renameValidationUnmatchedClose": "Uparret lukkeklamme '}'",
  "settings.renameValidationUnknownToken": "Ukendt token: {{token}}",
  "settings.renameValidationInvalidPadding":
    "Numerisk udfyldning skal være et ASCII-heltal fra 0 til 240: {{padding}}",
  "settings.renameValidationInvalidFilter": "Ugyldigt tokenfilter: {{filter}}",
  "settings.renameValidationEmpty": "Omdøbningsskabelonen må ikke være tom",
  "settings.renameValidationInvalidOptionalGroup": "Ugyldig valgfri gruppe",
  "settings.renameValidationNestedOptionalGroup":
    "Valgfrie grupper kan ikke indlejres",
  "settings.renameValidationUnsupportedOptionalFallback":
    "Valgfrie grupper understøtter ikke reservegrene",
  "settings.mediaSettingsSaved": "Medieindstillinger gemt.",
  "rename.previewButton": "Forhåndsvis omdøbning",
  "rename.previewing": "Forhåndsviser…",
  "rename.applyButton": "Udfør omdøbning",
  "rename.applying": "Udfører…",
  "rename.currentPath": "Nuværende",
  "rename.proposedPath": "Foreslået",
  "rename.planSummary":
    "Elementer: {{total}}, kan omdøbes: {{renamable}}, uændrede: {{noop}}, konflikter: {{conflicts}}, fejl: {{errors}}",
  "rename.noRenamableFiles": "Ingen filer skal omdøbes.",
  "rename.blockedFiles":
    "{{count}} filer kan ikke omdøbes og forhindrer, at denne titel omdøbes.",
  "rename.blockedFiles.one":
    "{{count}} fil kan ikke omdøbes og forhindrer, at denne titel omdøbes.",
  "rename.sampleNote":
    "Viser de første {{shown}} af {{renamable}} filer, der skal omdøbes.",
  "settings.sectionTitle": "Indstillinger • {{section}}",
  "settings.generalText": "Generelle programindstillinger.",
  "settings.generalPlaceholder":
    "Konfigurer sprog og andre globale præferencer.",
  "settings.dateTimeFormatLabel": "Dato- og tidsformat",
  "settings.dateTimeFormatLocale": "Regional standard",
  "settings.dateTimeFormatIso24h": "YYYY-MM-DD, 24-timersformat",
  "settings.dateTimeFormatHelp":
    "Styrer, hvordan datoer og tidspunkter vises i brugerfladen.",
  "settings.historyRetentionTitle": "Opbevaring af historik",
  "settings.historyRetentionHelp":
    "Dette bevarer Scryers brugervendte historik og revisionsspor. Ændringer træder i kraft ved næste oprydningskørsel.",
  "settings.historyRetentionExternalHelp":
    "Driftsoprydning af anskaffelsens midlertidige data kører stadig, og dette styrer ikke historik, der opbevares af SABnzbd, NZBGet eller Weaver.",
  "settings.featuresHeader": "Funktioner",
  "settings.apiExplorerLabel": "Aktivér API-stifinder",
  "settings.apiExplorerHelp":
    "Tilføjer GraphiQL til navigationspunktet API for brugere med »Administrer systemindstillinger«. Anmodninger kører med API-nøglens eller OAuth-bibliotekstilladelserne.",
  "apiExplorer.accessMode": "Adgang som",
  "apiExplorer.renameTab": "Omdøb fane",
  "apiExplorer.tabName": "Fanenavn",
  "apiExplorer.apiKey": "API-nøgle",
  "apiExplorer.oauth": "OAuth-app",
  "apiExplorer.apiKeyHelp":
    "Dine app- og bibliotekstilladelser uden interaktiv kontoadgang. Abonnementer er ikke tilgængelige.",
  "apiExplorer.oauthHelp":
    "Kun dine bibliotekstilladelser. Appindstillinger og kontohandlinger er ikke tilgængelige.",
  "apiExplorer.sessionHelp":
    "Bruger din aktuelle session. Ingen loginoplysninger eller klientopsætning er nødvendige.",
  "settings.experimentalFeaturesLabel": "Aktivér eksperimentelle funktioner",
  "settings.experimentalFeaturesHelp":
    "Eksperimentelle funktioner kan ændres når som helst uden varsel. Vi gør vores bedste for at bevare kompatibiliteten med tidligere ændringer, men kan ikke garantere den.",
  "settings.personalizedDiscoveryLabel": "Personlig opdagelse",
  "settings.personalizedDiscoveryHelp":
    "Sender et resumé af dit bibliotek til metadatagatewayen, så Opdagelse kan anbefale titler ud fra det, du har. Slå fra for kun at bruge offentlige feeds i Opdagelse.",
  "settings.disabledFacetsLabel": "Medietyper",
  "settings.disabledFacetsHelp":
    "Slå en medietype fra for alle. Den forsvinder fra navigation, opdagelse, søgning og vælgere, og dens søgninger, scanninger og opdateringer stopper. Titler, du allerede har, kan stadig nås.",
  "settings.disabledFacetsLastEnabled":
    "Mindst én medietype skal forblive slået til.",
  "settings.srrdbFilenameRecoveryLabel":
    "Gendan slørede filnavne fra srrdb.com",
  "settings.srrdbFilenameRecoveryHelp":
    "Når en automatisk import fra SABnzbd eller NZBGet indeholder videofiler med slørede navne, sender Scryer hver fils CRC-32-kontrolsum og størrelse til srrdb.com, en tredjepartstjeneste, for at slå det oprindelige filnavn op. Intet andet om dit bibliotek eller filen sendes. Filer på disken omdøbes aldrig.",
  "discovery.personalizedDisabled":
    "Personlig opdagelse er slået fra for denne instans.",
  "discovery.browseBy.action": "Action",
  "discovery.browseBy.adventure": "Eventyr",
  "discovery.browseBy.comedy": "Komedie",
  "discovery.browseBy.crime": "Krimi",
  "discovery.browseBy.documentary": "Dokumentarer",
  "discovery.browseBy.drama": "Drama",
  "discovery.browseBy.family": "Familie",
  "discovery.browseBy.fantasy": "Fantasy",
  "discovery.browseBy.history": "Historie",
  "discovery.browseBy.horror": "Gyser",
  "discovery.browseBy.mystery": "Mysterium",
  "discovery.browseBy.romance": "Romantik",
  "discovery.browseBy.science-fiction": "Science fiction",
  "discovery.browseBy.thriller": "Thrillere",
  "discovery.browseBy.war": "Krig",
  "discovery.browseBy.western": "Westerns",
  "discovery.browseBy.sports": "Sport",
  "discovery.browseBy.supernatural": "Overnaturligt",
  "discovery.browseBy.coming-of-age": "Opvækst",
  "discovery.browseBy.found-family": "Valgt familie",
  "discovery.browseBy.revenge": "Hævn",
  "discovery.browseBy.heist": "Kup",
  "discovery.browseBy.time-travel": "Tidsrejser",
  "discovery.browseBy.dystopia": "Dystopi",
  "discovery.browseBy.cyberpunk": "Cyberpunk",
  "discovery.browseBy.superhero": "Superhelte",
  "discovery.browseBy.vampire": "Vampyrer",
  "discovery.browseBy.zombie": "Zombier",
  "discovery.browseBy.survival": "Overlevelse",
  "discovery.browseBy.space": "Rummet",
  "discovery.browseBy.detective": "Detektiver",
  "discovery.browseBy.organized-crime": "Organiseret kriminalitet",
  "discovery.browseBy.period-drama": "Kostumedramaer",
  "discovery.browseBy.psychological": "Psykologisk",
  "discovery.browseBy.mythology": "Mytologi",
  "discovery.browseBy.isekai": "Isekai",
  "discovery.browseBy.mecha": "Mecha",
  "discovery.browseBy.martial-arts": "Kampsport",
  "discovery.browseBy.music": "Musik",
  "discovery.browseBy.workplace": "Arbejdsplads",
  "discovery.browseBy.medical": "Hospital",
  "discovery.browseBy.military": "Militær",
  "discovery.browseBy.spy": "Spioner",
  "discovery.browseBy.royal-politics": "Kongelige intriger",
  "discovery.browseBy.first-love": "Første kærlighed",
  "discovery.browseBy.forbidden-love": "Forbudt kærlighed",
  "discovery.browseBy.lgbtq": "LGBTQ+",
  "discovery.browseBy.samurai": "Samurai",
  "discovery.browseBy.magical-girl": "Magiske piger",
  "discovery.browseBy.genreHeading": "Gennemse efter genre",
  "discovery.browseBy.themeHeading": "Gennemse efter tema",
  "discovery.browseBy.titleCount": "{{count}} titler",
  "discovery.browseBy.titleCount.one": "{{count}} titel",
  "discovery.railScroll.right": "{{heading}}: rul til højre",
  "discovery.railScroll.left": "{{heading}}: rul til venstre",
  "discovery.section.seeAll": "Se alle",
  "discovery.section.seeAllLabel": "Se alle: {{section}}",
  "discovery.section.backToDiscovery": "Tilbage til Opdagelse",
  "discovery.section.titleCount": "{{count}} titler",
  "discovery.section.titleCount.one": "{{count}} titel",
  "discovery.section.sortLabel": "Sortér efter",
  "discovery.section.sort.relevance": "Relevans",
  "discovery.section.sort.popularity": "Popularitet",
  "discovery.section.sort.rating": "Bedømmelse",
  "discovery.section.sort.releaseDate": "Udgivelsesdato",
  "discovery.section.sort.title": "Titel",
  "discovery.section.hideOwned": "Skjul dem, jeg har",
  "discovery.section.hideRequested": "Skjul anmodede",
  "discovery.section.empty": "Ingen titler passer til disse filtre.",
  "discovery.section.loadMore": "Indlæs flere",
  "discovery.section.preferenceSaveFailed":
    "Gitterpræferencen kunne ikke gemmes.",
  "discovery.rail.becauseYouLike.action": "Fordi du kan lide action",
  "discovery.rail.becauseYouLike.adventure": "Fordi du kan lide eventyr",
  "discovery.rail.becauseYouLike.comedy": "Fordi du kan lide komedie",
  "discovery.rail.becauseYouLike.crime": "Fordi du kan lide krimi",
  "discovery.rail.becauseYouLike.documentary": "Fordi du kan lide dokumentarer",
  "discovery.rail.becauseYouLike.drama": "Fordi du kan lide drama",
  "discovery.rail.becauseYouLike.family": "Fordi du kan lide familiefavoritter",
  "discovery.rail.becauseYouLike.fantasy": "Fordi du kan lide fantasy",
  "discovery.rail.becauseYouLike.history": "Fordi du kan lide historie",
  "discovery.rail.becauseYouLike.horror": "Fordi du kan lide gyser",
  "discovery.rail.becauseYouLike.mystery": "Fordi du kan lide mysterier",
  "discovery.rail.becauseYouLike.romance": "Fordi du kan lide romantik",
  "discovery.rail.becauseYouLike.science-fiction":
    "Fordi du kan lide science fiction",
  "discovery.rail.becauseYouLike.thriller": "Fordi du kan lide thrillere",
  "discovery.rail.becauseYouLike.war": "Fordi du kan lide krigshistorier",
  "discovery.rail.becauseYouLike.western": "Fordi du kan lide westerns",
  "discovery.rail.becauseYouLike.sports": "Fordi du kan lide sportshistorier",
  "discovery.rail.becauseYouLike.supernatural":
    "Fordi du kan lide det overnaturlige",
  "discovery.rail.becauseYouLike.coming-of-age":
    "Fordi du kan lide opvækstfortællinger",
  "discovery.rail.becauseYouLike.found-family":
    "Fordi du kan lide valgte familier",
  "discovery.rail.becauseYouLike.revenge": "Fordi du kan lide hævnfortællinger",
  "discovery.rail.becauseYouLike.heist": "Fordi du kan lide kupfilm",
  "discovery.rail.becauseYouLike.time-travel": "Fordi du kan lide tidsrejser",
  "discovery.rail.becauseYouLike.dystopia": "Fordi du kan lide dystopier",
  "discovery.rail.becauseYouLike.cyberpunk": "Fordi du kan lide cyberpunk",
  "discovery.rail.becauseYouLike.superhero": "Fordi du kan lide superhelte",
  "discovery.rail.becauseYouLike.vampire": "Fordi du kan lide vampyrer",
  "discovery.rail.becauseYouLike.zombie": "Fordi du kan lide zombier",
  "discovery.rail.becauseYouLike.survival":
    "Fordi du kan lide overlevelsesfortællinger",
  "discovery.rail.becauseYouLike.space": "Fordi du kan lide rumeventyr",
  "discovery.rail.becauseYouLike.detective":
    "Fordi du kan lide detektivhistorier",
  "discovery.rail.becauseYouLike.organized-crime":
    "Fordi du kan lide organiseret kriminalitet",
  "discovery.rail.becauseYouLike.period-drama":
    "Fordi du kan lide kostumedramaer",
  "discovery.rail.becauseYouLike.psychological":
    "Fordi du kan lide psykologiske fortællinger",
  "discovery.rail.becauseYouLike.mythology": "Fordi du kan lide mytologi",
  "discovery.rail.becauseYouLike.isekai": "Fordi du kan lide isekai",
  "discovery.rail.becauseYouLike.mecha": "Fordi du kan lide mecha",
  "discovery.rail.becauseYouLike.martial-arts": "Fordi du kan lide kampsport",
  "discovery.rail.becauseYouLike.music": "Fordi du kan lide musikfortællinger",
  "discovery.rail.becauseYouLike.workplace":
    "Fordi du kan lide arbejdspladsfortællinger",
  "discovery.rail.becauseYouLike.medical": "Fordi du kan lide hospitalsdramaer",
  "discovery.rail.becauseYouLike.military":
    "Fordi du kan lide militærfortællinger",
  "discovery.rail.becauseYouLike.spy": "Fordi du kan lide spionhistorier",
  "discovery.rail.becauseYouLike.royal-politics":
    "Fordi du kan lide kongelige intriger",
  "discovery.rail.becauseYouLike.first-love":
    "Fordi du kan lide fortællinger om første kærlighed",
  "discovery.rail.becauseYouLike.forbidden-love":
    "Fordi du kan lide forbudt kærlighed",
  "discovery.rail.becauseYouLike.lgbtq":
    "Fordi du kan lide LGBTQ+-fortællinger",
  "discovery.rail.becauseYouLike.samurai": "Fordi du kan lide samurai",
  "discovery.rail.becauseYouLike.magical-girl":
    "Fordi du kan lide magiske piger",
  "settings.keepHistoryForever": "Behold historik for altid",
  "settings.historyRetentionDaysHeader": "Behold historik i",
  "settings.historyRetentionDaysSuffix": "dage",
  "settings.securitySessionDurationSuffix": "dage",
  "settings.generalSaved": "Generelle indstillinger gemt.",
  "settings.verificationDepthHelp":
    "Hvor grundigt Scryer verificerer en kopieret fil, før den rører kilden.",
  "settings.verificationDepthLabel": "Verificeringsdybde",
  "settings.verificationDepthFull": "Fuld tilbagelæsning",
  "settings.verificationDepthFullHelp":
    "Læser hele kopien tilbage og sammenligner den med den kontrolsum, der blev beregnet under kopieringen.",
  "settings.verificationDepthQuick": "Hurtig kontrol (standard)",
  "settings.verificationDepthQuickHelp":
    "Sammenligner filstørrelsen og stikprøver af indholdet i starten og slutningen. Hurtigere, men en svagere garanti.",
  "settings.verificationDepthSaved": "Verificeringsdybde gemt.",
  "settings.uiSaved": "Visningsindstillinger gemt.",
  "settings.historyRetentionValidation":
    "Antal dage for opbevaring af historik skal være mindst 1, medmindre historik beholdes for altid.",
  "settings.imageCacheTitle": "Billedcache",
  "settings.imageCacheMaxSizeLabel": "Billedcachens størrelse",
  "settings.imageCacheMbSuffix": "MiB",
  "settings.imageCacheEnvOverride":
    "SCRYER_IMAGE_CACHE_MAX_BYTES er aktiv. Dens værdi gælder; den gemte grænse anvendes, når miljøtilsidesættelsen er fjernet.",
  "settings.imageCacheMaxSizeValidation":
    "Billedcachens maksimale størrelse skal være mindst 1 MiB.",
  "settings.clearImageCache": "Ryd billedcache",
  "settings.clearingImageCache": "Rydder billedcache…",
  "settings.imageCacheClearQueued": "Nulstilling af billedcache sat i kø.",
  "settings.pluginHttpTrustTitle": "Betroede HTTPS-certifikater for plugins",
  "settings.pluginHttpTrustAdvancedLabel": "Avanceret funktion",
  "settings.pluginHttpTrustStoredCount": "{{count}} gemt",
  "settings.pluginHttpTrustDescription":
    "Udvid den udgående HTTPS-tillid for WASM-plugins med yderligere private eller selvadministrerede certifikatudstedere.",
  "settings.pluginHttpTrustWarningTitle":
    "Brug kun dette, når du stoler på certifikatudstederen",
  "settings.pluginHttpTrustWarningBody":
    "Disse certifikater udvider HTTPS-tilliden for pluginnernes udgående anmodninger. Upload kun filer fra certifikatudstedere, som du kontrollerer eller udtrykkeligt stoler på.",
  "settings.pluginHttpTrustUploadButton": "Upload betroede certifikater",
  "settings.pluginHttpTrustClearButton": "Ryd alle",
  "settings.pluginHttpTrustEmpty":
    "Der er ikke uploadet nogen ekstra betroede certifikater.",
  "settings.pluginHttpTrustEntryLabel": "Betroet certifikat",
  "settings.pluginHttpTrustUploadMissingCertificate":
    "Den uploadede fil indeholdt ingen PEM-certifikatblok eller DER-certifikat.",
  "settings.pluginHttpTrustUploadTrailingText":
    "Den uploadede PEM-fil indeholdt uventet tekst, der ikke er et certifikat.",
  "settings.pluginHttpTrustUploadInvalidCertificate":
    "Det uploadede certifikat kunne ikke fortolkes.",
  "settings.pluginHttpTrustUploadReadError":
    "Den uploadede certifikatfil kunne ikke behandles.",
  "settings.languageChangeTitle": "Skift sprog",
  "settings.languageChangeWarning":
    "Skift til {{language}} henter metadata for alle titler i dit bibliotek (navne, beskrivelser, sorteringstitler) igen på det nye sprog. Brugerfladen skifter med det samme, men det kan tage op til 24 timer, før alt sprogindhold er skiftet.",
  "settings.languageChangeConfirm": "Skift sprog",
  "settings.metadataRehydrationStarted":
    "Genindlæsning af metadata startet. Titler opdateres i baggrunden.",
  "settings.metadataLanguageMismatch":
    "Titler og beskrivelser hentes på {{current}}.",
  "settings.metadataLanguageApply": "Brug {{language}} til metadata",
  "theme.label": "Tema",
  "theme.light": "Lyst",
  "theme.dark": "Mørkt",
  "theme.system": "System",
  "search.globalPlaceholder":
    "Søg i film, serier, anime, handlinger og indstillinger…",
  "search.globalPlaceholderNoLibrary":
    "Søg i film, serier, anime, handlinger og indstillinger…",
  "search.overlayPlaceholder":
    "Søg i dine biblioteker, handlinger, indstillinger og alt andet…",
  "search.overlayPlaceholderNoLibrary":
    "Søg i film, serier, anime, handlinger og indstillinger…",
  "search.shortcutHint": "⌘K",
  "search.shortcutHintControl": "Ctrl+K",
  "search.title": "Global søgning",
  "search.subtitle":
    "Søg i film, serier, anime, dit bibliotek, handlinger og indstillinger.",
  "search.subtitleNoLibrary":
    "Søg i film, serier, anime, handlinger og indstillinger.",
  "search.subtitleWithQuery": "Resultater for »{{query}}«",
  "search.statusLoading": "Søger efter »{{query}}«…",
  "search.statusResultOne": "1 resultat for »{{query}}«",
  "search.statusResultOther": "{{count}} resultater for »{{query}}«",
  "search.statusNoResults": "Ingen resultater for »{{query}}«",
  "search.tabAll": "Alle",
  "search.tabLibrary": "I biblioteket",
  "search.inLibrary": "I biblioteket",
  "search.actionsAndSettings": "Handlinger og indstillinger",
  "search.alreadyInCollection": "allerede i din samling",
  "search.resultCountOne": "1 resultat",
  "search.resultCountOther": "{{count}} resultater",
  "search.monitored": "Overvåget",
  "search.unmonitored": "Ikke overvåget",
  "search.view": "Vis",
  "search.viewAll": "Vis alle",
  "search.add": "Tilføj",
  "search.addToAnotherLibrary": "Tilføj til et andet bibliotek",
  "search.requestForAnotherLibrary": "Anmod til et andet bibliotek",
  "search.chooseLibraryToView": "Vælg et bibliotek at vise {{name}} i",
  "search.footerTip":
    "Kan du ikke finde det? Prøv et andet ord, eller kontrollér dine indeksere.",
  "search.searchTips": "Søgetips",
  "search.tipTitles":
    "Søg efter titel på film, serie eller anime, katalognavn, handling eller indstilling.",
  "search.tipTitlesNoLibrary":
    "Søg efter titel på film, serie eller anime, handling eller indstilling.",
  "search.tipTabs":
    "Brug faner til at indsnævre resultaterne til dit bibliotek eller én katalogtype.",
  "search.tipTabsNoLibrary":
    "Brug faner til at indsnævre resultaterne til én katalogtype.",
  "search.tipIndexers":
    "Brug et bredere søgeord, før du kontrollerer indeksere for titler, der ikke er i metadataresultaterne.",
  "search.noMatchesFor": "Ingen resultater for »{{query}}«",
  "search.emptyHint":
    "Prøv en anden titel på film, serie eller anime, et katalognavn, en handling eller en indstilling.",
  "search.emptyHintNoLibrary":
    "Prøv en anden titel på film, serie eller anime, en handling eller en indstilling.",
  "search.minimumQueryTitle": "Skriv videre",
  "search.minimumQueryHint":
    "Skriv mindst 2 tegn for at søge i dit bibliotek og i metadata.",
  "search.minimumQueryHintNoLibrary":
    "Skriv mindst 2 tegn for at søge i metadata.",
  "search.noCatalogMatches":
    "Ingen resultater i det administrerede katalog endnu.",
  "search.noMetadataMatches": "Ingen metadataresultater i denne sektion endnu.",
  "search.alreadyCataloged": "Allerede i kataloget",
  "search.cataloged": "Katalogiseret",
  "search.unavailable": "Ikke tilgængelig",
  "search.configureAdd": "Konfigurer indstillinger for tilføjelse",
  "search.addConfigLibrary": "Bibliotek",
  "search.addConfigQualityProfile": "Kvalitetsprofil",
  "search.addConfigRequiredAudio": "Påkrævet lydsprog",
  "search.addConfigPreferredAudio": "Foretrukket lydsprog",
  "search.addConfigAudioChoose": "Vælg sprog",
  "search.addConfigAudioRequireNone": "Kræv intet",
  "search.addConfigInheritLibrary": "Arv fra bibliotek",
  "search.addConfigRootFolder": "Rodmappe",
  "search.addConfigSeasonFolder": "Sæsonmappe",
  "search.addConfigMinAvailabilityNoReleaseDate":
    "Der kendes endnu ingen udgivelsesdato. Automatiske søgninger venter, til der er en.",
  "search.addConfigMonitorType": "Overvågningstype",
  "search.addConfigNoQualityProfiles": "Ingen kvalitetsprofiler konfigureret.",
  "search.seasonFolder.enabled": "Aktiveret",
  "search.seasonFolder.disabled": "Deaktiveret",
  "search.monitorType.monitored": "Overvåget",
  "search.monitorType.unmonitored": "Ikke overvåget",
  "search.monitorType.futureEpisodes": "Fremtidige afsnit",
  "search.monitorType.missingAndFutureEpisodes":
    "Manglende + fremtidige afsnit",
  "search.monitorType.allEpisodes": "Alle afsnit",
  "search.monitorType.firstSeason": "Første sæson",
  "search.monitorType.pilot": "Pilotafsnit",
  "search.monitorType.allSeasonPilots": "Første afsnit i hver sæson",
  "search.monitorType.none": "Ingen",
  "search.monitorType.advanced": "Avanceret",
  "monitorSelection.seasons": "Sæsoner",
  "monitorSelection.seriesMovies": "Seriefilm",
  "monitorSelection.specials": "Specialafsnit",
  "monitorSelection.season": "Sæson {{number}}",
  "monitorSelection.seasonNamed": "Sæson {{number}}: {{name}}",
  "monitorSelection.selectAll": "Vælg alle",
  "monitorSelection.clear": "Ryd",
  "monitorSelection.retry": "Prøv igen",
  "monitorSelection.loading": "Indlæser sæsoner…",
  "monitorSelection.loadFailed": "Kunne ikke indlæse sæsoner for denne titel.",
  "monitorSelection.noSeasons":
    "Der blev ikke returneret nogen sæsoner for denne titel.",
  "monitorSelection.unavailable":
    "Avanceret overvågning kræver et TVDB-match, som dette resultat ikke har.",
  "monitorSelection.emptyHint": "Vælg mindst én sæson eller seriefilm.",
  "monitorSelection.summaryPrefix": "Anmodet: {{selection}}",
  "monitorSelection.summaryMovies": "Film: {{movies}}",
  "search.adding": "Tilføjer…",
  "search.request": "Anmod",
  "search.requesting": "Anmoder…",
  "search.facetMovie": "Film",
  "search.facetSeries": "Serie",
  "search.facetAnime": "Anime",
  "search.metadataSearch": "Metadatasøgning",
  "toast.catalogAdded": "Føjet til kataloget",
  "toast.catalogAddedAutoSearch": "Automatisk søgning sat i kø.",
  "toast.releaseGrabbed": "Udgivelse hentet",
  "toast.titleImported": "Titel importeret",
  "toast.viewInCatalog": "Vis i kataloget",
  "toast.viewInActivity": "Vis i aktivitet",
  "label.back": "Tilbage",
  "label.close": "Luk",
  "label.dismiss": "Afvis",
  "label.copy": "Kopiér",
  "label.copied": "Kopieret",
  "pwa.offline":
    "Du er offline. Nogle funktioner er muligvis ikke tilgængelige.",
  "pwa.installApp": "Installer Scryer",
  "pwa.iosInstallHint":
    "Tryk på knappen Del, og vælg »Føj til hjemmeskærm« for at installere.",
  "smgUpgrade.deprecatedTitle": "Opdatering af Scryer anbefales",
  "smgUpgrade.deprecatedBody":
    "Denne Scryer-version nærmer sig slutningen af sin support. Opgrader snart for at fortsætte med at bruge Scryer.",
  "smgUpgrade.blockedTitle": "Opdatering af Scryer påkrævet",
  "smgUpgrade.blockedBody":
    "Denne Scryer-version understøttes ikke længere. Opgrader nu for at fortsætte med at bruge Scryer.",
  "smgUpgrade.minimumVersion": "Mindste understøttede version: {{version}}",
  "smgUpgrade.deadline": "Support ophører: {{date}}",
  "smgUpdate.title": "Opdatering af Scryer tilgængelig",
  "smgUpdate.body": "Du kører {{current}}. Nyeste er {{latest}}.",
  "smgUpdate.releaseNotes": "Udgivelsesnoter",
  "title.addAndQueue": "Tilføj titel og sæt i kø",
  "title.addToCatalog": "Føj til kataloget",
  "title.name": "Titelnavn",
  "title.namePlaceholder": "Søg i TVDB efter titel",
  "title.facet": "Facet",
  "title.manageMovies": "Administrer film",
  "title.manageSeries": "Administrer serier",
  "title.manageAnime": "Administrer anime",
  "title.monitored": "Overvåget",
  "title.unmonitored": "Ikke overvåget",
  "title.ended": "Afsluttet",
  "title.continuing": "Fortsætter",
  "title.upcoming": "Kommende",
  "title.backToFacet": "Tilbage til {{facet}}",
  "title.notFound": "Titlen blev ikke fundet.",
  "title.noPoster": "Ingen plakat",
  "title.addedAt": "Tilføjet {{date}}",
  "title.monitorAction": "Overvåg",
  "title.unmonitorAction": "Fjern overvågning",
  "title.renameAction": "Omdøb",
  "title.moveAction": "Flyt",
  "title.filterPlaceholder": "Filtrer administrerede titler",
  "title.loading": "Ingen data indlæst",
  "title.noManaged": "Ingen titler fundet i denne sektion.",
  "title.statusTemplate": "{{count}} titler indlæst.",
  "title.statusTemplate.one": "{{count}} titel indlæst.",
  "title.contextPanelTitle": "Titeldetaljer",
  "title.contextTitleList": "Titelliste",
  "title.contextListDisclosure": "Liste",
  "title.showTitleList": "Vis liste",
  "title.sortBy": "Sortér efter",
  "title.sortAscending": "Stigende",
  "title.sortDescending": "Faldende",
  "title.sameFilmAsSeriesMovie": "Spores også som seriefilm under {{titles}}.",
  "title.sameFilmAsMovieTitle": "Spores også som film: {{titles}}.",
  "title.sameFilmBeforeAdd": "Spores allerede som seriefilm under {{titles}}.",
  "title.sameFilmMarker": "Spores også som film",
  "title.hideTitleList": "Skjul liste",
  "title.contextForYouTitle": "Opdag",
  "title.contextForYouTop": "Top",
  "title.contextPopular": "Populært",
  "title.contextForYouTopMoviesThisWeek": "Topfilm denne uge",
  "title.contextForYouTopSeriesThisWeek": "Topserier denne uge",
  "title.contextForYouTopAnimeThisWeek": "Topanime denne uge",
  "title.contextForYouGenre": "Fordi du kan lide {{genre}}",
  "title.contextForYouTag": "Fordi du kan lide {{tag}}",
  "title.contextForYouAcclaimed": "Roste – ikke i dit bibliotek",
  "title.contextForYouCompleteCollection": "Fuldfør samlingen",
  "title.contextForYouReasonTop": "Stærkt match med dit bibliotek",
  "title.contextForYouReasonWeekly": "Ugentligt signal fra biblioteket",
  "title.contextForYouReasonGenre": "Passer til din {{genre}}-hylde",
  "title.contextForYouReasonTag": "Passer til din {{tag}}-hylde",
  "title.contextForYouReasonAcclaimed": "Højt vurderet og ikke i dit bibliotek",
  "title.contextForYouReasonCollection": "Del af en samling, du har",
  "title.contextForYouEmptyTitle": "Ingen anbefalinger endnu",
  "title.contextForYouEmptyBody":
    "Tilføj eller scan titler for at opbygge denne biblioteksvisning.",
  "title.topBilledCast": "Hovedrolleindehavere",
  "title.dubCast": "Stemmer i eftersynkronisering",
  "title.dubCastLanguage": "Sprog",
  "title.contextMoreLikeThis": "Mere i samme stil",
  "title.contextBlockedReleases": "Blokerede udgivelser",
  "title.clearBlockedRelease": "Fjern {{releaseName}} fra blokeringslisten",
  "title.clearBlockedReleaseHint":
    "Fjern denne udgivelse fra blokeringslisten, så den kan hentes igen",
  "title.markedBadFile": "Markeret som dårlig",
  "title.badFileEntry": "Dårlig fil ({{size}})",
  "title.unmarkBadFile": "Fjern markering som dårlig fil for {{releaseName}}",
  "title.unmarkBadFileAction": "Fjern markering som dårlig",
  "title.unmarkBadFileHint":
    "Fjern markeringen af denne fil, så det samme indhold kan importeres igen.",
  "title.contextAdded": "Tilføjet",
  "title.columns": "Kolonner",
  "title.toggleColumns": "Vis/skjul kolonner",
  "title.table.groupCore": "Grundlæggende",
  "title.table.groupRatings": "Vurderinger",
  "title.table.groupMedia": "Medier",
  "title.table.groupOperational": "Drift",
  "title.table.facet": "Facet",
  "title.table.library": "Bibliotek",
  "title.table.monitored": "Overvåget",
  "title.table.qualityTier": "Kvalitet",
  "title.table.profile": "Profil",
  "title.table.episodes": "Afsnit",
  "title.table.year": "År",
  "title.table.runtime": "Spilletid",
  "title.table.avgRuntime": "Gns. spilletid",
  "title.table.episodeProgressTooltip": "{{owned}} / {{total}} afsnit",
  "title.table.episodeProgressExpectedTooltip":
    "{{onDisk}} / {{expected}} afsnit (i alt: {{total}})",
  "title.table.status": "Status",
  "title.table.root": "Rodmappe",
  "title.table.popularity": "Popularitet",
  "title.table.resolution": "Opløsning",
  "title.table.hdr": "HDR",
  "title.table.audioCodec": "Lydcodec",
  "title.table.size": "Størrelse",
  "title.viewModeToggle": "Visningstilstand",
  "title.viewModeCompact": "Kompakt",
  "title.viewModePosterTable": "Liste",
  "title.viewModePoster": "Plakatvisning",
  "title.viewModeGraph": "Grafvisning",
  "libraryGraph.regionLabel": "Biblioteksgraf",
  "libraryGraph.resetView": "Tilpas graf",
  "libraryGraph.clustersLabel": "Klynger",
  "libraryGraph.clusterAroundTitle": "Omkring {{title}}",
  "libraryGraph.unplaced": "Alt andet",
  "libraryGraph.collapsedCluster": "{{name}} ({{count}} titler)",
  "libraryGraph.collapsedCluster.one": "{{name}} ({{count}} titel)",
  "libraryGraph.linkedBy": "Forbundet via",
  "libraryGraph.empty":
    "Ingen titler i denne visning er endnu i biblioteksgrafen.",
  "libraryGraph.edgeKind.semantic": "Lignende",
  "libraryGraph.edgeKind.sequel": "Efterfølger",
  "libraryGraph.edgeKind.prequel": "Forløber",
  "libraryGraph.edgeKind.coWatch": "Ses ofte sammen",
  "libraryGraph.edgeKind.relation": "Relateret",
  "libraryGraph.edgeKind.affinity": "Fælles interesse: {{label}}",
  "libraryGraph.edgeKind.sharedTaste": "Fælles interesse",
  "libraryGraph.edgeKind.other": "Forbundet",
  "libraryGraph.edgeKind.recommendation": "Anbefalet",
  "libraryGraph.notBuilt": "Biblioteksgrafen er ikke bygget endnu.",
  "discovery.refusal.neighborTargetKeyUnsupported":
    "Denne titel kan ikke udforskes yderligere.",
  "discovery.refusal.neighborTargetKeyFacetMismatch":
    "Denne titel passer ikke til bibliotekets medietype, så den kan ikke udforskes her.",
  "libraryGraph.moreLikeThisEmpty": "Intet mere i samme stil endnu.",
  "libraryGraph.backToOverview": "Tilbage til overblikket",
  "libraryGraph.findingMoreLikeThis": "Finder mere i samme stil…",
  "libraryGraph.reason.recommendedBy": "Anbefalet på {{sources}}",
  "libraryGraph.reason.similarOn": "Lignende på {{sources}}",
  "libraryGraph.reason.shares": "Fælles: {{terms}}",
  "libraryGraph.recommendationGroupsLabel": "Anbefalingsgrupper",
  "libraryGraph.notInLibrary": "Ikke i dit bibliotek",
  "libraryGraph.inLibrary": "I dit bibliotek",
  "libraryGraph.focusedOutsideLibrary": "{{title}}, ikke i dit bibliotek",
  "libraryGraph.trailLabel": "Udforsket",
  "libraryGraph.canvasLabel":
    "Biblioteksgraf. Brug piletasterne til at flytte mellem titler i en klynge og Enter til at åbne en.",
  "title.bulkSelectionCount": "{{count}} valgt",
  "title.bulkSelectionPanelTitle": "Massevalg",
  "title.bulkEditTitle": "Rediger valgte titler",
  "title.bulkEditDescription": "Anvend ændringer på {{count}} valgte titler.",
  "title.bulkEditDescription.one": "Anvend ændringer på {{count}} valgt titel.",
  "title.bulkDeleteTitle": "Slet valgte titler",
  "title.bulkDeleteDescription": "Fjern {{count}} valgte titler fra kataloget.",
  "title.bulkDeleteDescription.one":
    "Fjern {{count}} valgt titel fra kataloget.",
  "title.bulkRenameTitle": "Omdøb valgte titler",
  "title.bulkRenameDescription":
    "Forhåndsvis og udfør omdøbninger for {{count}} valgte titler.",
  "title.bulkRenameDescription.one":
    "Forhåndsvis og udfør omdøbninger for {{count}} valgt titel.",
  "title.selectTitle": "Vælg {{name}}",
  "title.selectAllTitles": "Vælg alle synlige titler",
  "title.seasonMonitored": "Sæson overvåget",
  "title.episodeMonitored": "Afsnit overvåget",
  "title.seriesMovieMonitored": "Seriefilm overvåget",
  "title.deleteFilesOnDisk": "Slet filer permanent fra disken",
  "title.seasonsAndEpisodes": "Sæsoner og afsnit",
  "title.noTrackedSeasons": "Der spores endnu ingen sæsoner for denne serie.",
  "title.fetchingData": "Henter data",
  "title.files": "Filer",
  "title.noFilesTracked": "Ingen filer spores.",
  "title.noFilesTrackedHint":
    "Kør en biblioteksscanning for at finde filer på disken.",
  "title.configureRootFoldersHint":
    "Konfigurer dine roddatamapper i facetindstillingerne, før du scanner dette bibliotek.",
  "title.invalidRootFoldersTitle": "En eller flere rodmapper er ugyldige.",
  "title.invalidRootFoldersHint":
    "Ret dine konfigurerede roddatamapper i facetindstillingerne, før du kører en biblioteksscanning.",
  "title.configureRootFoldersButton": "Konfigurer roddatamapper",
  "title.descriptionUnavailable": "Ingen beskrivelse tilgængelig.",
  "title.canon": "Kanon",
  "title.mixed": "Blandet",
  "title.specials": "Specialafsnit",
  "title.seasonNumber": "Sæson {{number}}",
  "title.episodeRange": "Afsnit {{start}} - {{end}}",
  "title.episodeCountOne": "{{count}} afsnit",
  "title.episodeCountOther": "{{count}} afsnit",
  "title.contextReleaseSearchSummary":
    "{{releaseCount}} udgivelser · {{indexerCount}} indeksere gennemsøgt",
  "title.contextReleaseSearchProgress":
    "{{releaseCount}} udgivelser · {{done}}/{{total}} indeksere",
  "title.contextReleaseSearchSummaryDetailed":
    "{{releaseCount}} udgivelser · {{searched}}/{{total}} indeksere gennemsøgt",
  "title.contextReleaseSearchIndexerFailures":
    "{{count}} indeksere mislykkedes: {{names}}",
  "title.contextReleaseSearchIndexerFailures.one":
    "{{count}} indekser mislykkedes: {{names}}",
  "title.contextReleaseSearchIndexerSkipped":
    "{{count}} indeksere sprunget over: {{names}}",
  "title.contextReleaseSearchIndexerSkipped.one":
    "{{count}} indekser sprunget over: {{names}}",
  "title.contextReleaseSearchIndexerPartlySearched":
    "{{count}} indeksere delvist gennemsøgt, over deres forespørgselsbudget: {{names}}",
  "title.contextReleaseSearchIndexerPartlySearched.one":
    "{{count}} indekser delvist gennemsøgt, over sit forespørgselsbudget: {{names}}",
  "title.contextReleaseSearchIndexerRetryAfter":
    "{{name}}: kan forespørges igen om {{seconds}} s",
  "title.contextReleaseSearchUnroutable.noUsenetClient":
    "{{count}} Usenet-udgivelser skjult, ingen aktiveret Usenet-downloadklient: {{names}}",
  "title.contextReleaseSearchUnroutable.noUsenetClient.one":
    "{{count}} Usenet-udgivelse skjult, ingen aktiveret Usenet-downloadklient: {{names}}",
  "title.contextReleaseSearchUnroutable.noTorrentClient":
    "{{count}} torrentudgivelser skjult, ingen aktiveret torrent-downloadklient: {{names}}",
  "title.contextReleaseSearchUnroutable.noTorrentClient.one":
    "{{count}} torrentudgivelse skjult, ingen aktiveret torrent-downloadklient: {{names}}",
  "title.contextReleaseSearchUnroutable.noHttpClient":
    "{{count}} direkte downloadudgivelser skjult, ingen aktiveret HTTP-downloadklient: {{names}}",
  "title.contextReleaseSearchUnroutable.noHttpClient.one":
    "{{count}} direkte downloadudgivelse skjult, ingen aktiveret HTTP-downloadklient: {{names}}",
  "title.contextReleaseSearchUnroutable.usenetClientPluginUnavailable":
    "{{count}} Usenet-udgivelser skjult, plugin for en aktiveret downloadklient er ikke indlæst: {{names}}",
  "title.contextReleaseSearchUnroutable.usenetClientPluginUnavailable.one":
    "{{count}} Usenet-udgivelse skjult, plugin for en aktiveret downloadklient er ikke indlæst: {{names}}",
  "title.contextReleaseSearchUnroutable.torrentClientPluginUnavailable":
    "{{count}} torrentudgivelser skjult, plugin for en aktiveret downloadklient er ikke indlæst: {{names}}",
  "title.contextReleaseSearchUnroutable.torrentClientPluginUnavailable.one":
    "{{count}} torrentudgivelse skjult, plugin for en aktiveret downloadklient er ikke indlæst: {{names}}",
  "title.contextReleaseSearchUnroutable.httpClientPluginUnavailable":
    "{{count}} direkte downloadudgivelser skjult, plugin for en aktiveret downloadklient er ikke indlæst: {{names}}",
  "title.contextReleaseSearchUnroutable.httpClientPluginUnavailable.one":
    "{{count}} direkte downloadudgivelse skjult, plugin for en aktiveret downloadklient er ikke indlæst: {{names}}",
  "title.contextReleaseSearchUnroutable.unknown":
    "{{count}} udgivelser skjult, ingen aktiveret downloadklient accepterer dem: {{names}}",
  "title.contextReleaseSearchUnroutable.unknown.one":
    "{{count}} udgivelse skjult, ingen aktiveret downloadklient accepterer den: {{names}}",
  "title.noReleasesFound": "Ingen udgivelser fundet for {{name}}.",
  "title.searchNeedsDownloadClientTitle": "Søgning kræver en downloadklient",
  "title.searchNeedsDownloadClientDescription":
    "Konfigurer mindst én downloadklient, før du bruger søgning eller interaktiv søgning fra denne titelside.",
  "title.searchNeedsDownloadClientAction": "Åbn downloadklienter",
  "title.qualityProfile": "Kvalitetsprofil",
  "title.rootFolder": "Rodmappe",
  "title.catalogFilters.allRootFolders": "Alle rodmapper",
  "title.catalogFilters.selectedCount": "{{count}} valgt",
  "title.catalogFilters.minimumYear": "Tidligste udgivelsesår",
  "title.catalogFilters.maximumYear": "Seneste udgivelsesår",
  "title.catalogFilters.loadError":
    "Filterindstillingerne kunne ikke opdateres.",
  "title.catalogFilters.retry": "Prøv filterindstillingerne igen",
  "title.defaultRootFolder": "Standard ({{path}})",
  "title.inheritDefault": "Arv standard",
  "title.inheritQualityProfile": "Arv ({{name}})",
  "title.monitoredSection": "Overvågede {{facet}}",
  "title.searchReleasesAction": "Søg efter udgivelser",
  "title.queueLatest": "Sæt nyeste i kø",
  "title.preferredAudioLanguages": "Foretrukne lydsprog",
  "title.requiredAudioLanguages": "Påkrævede lydsprog",
  "title.originalAudioLanguagePerTitle": "Originalsprog (pr. titel)",
  "title.requiredAudioLanguagesFacetInfo":
    "Disse sprog håndhæves ved valg af udgivelse og validering af import for denne facet.",
  "title.fixMatchHeading": "Ret metadatamatch",
  "title.fixMatchAction": "Ret match",
  "title.fixMatchDescriptionMovie":
    "Ret TVDB-matchet for denne film. Lokal titel og mappenavngivning forbliver de samme.",
  "title.fixMatchDescriptionSeries":
    "Ret TVDB-matchet for denne titel. Lokal titel og mappenavngivning forbliver de samme.",
  "title.fixMatchDialogTitle": "Ret match",
  "title.fixMatchDialogDescription":
    "Ret TVDB-matchet for {{name}}. Den lokale titel og mappenavnet forbliver de samme. Serier og anime genopbygger sæsoner og afsnit internt.",
  "title.fixMatchUnnamed": "denne titel",
  "title.fixMatchSearchPlaceholder": "Søg i TVDB-titler",
  "title.fixMatchCurrentTvdbId": "Nuværende TVDB-id",
  "title.fixMatchCurrentTvdbNone": "intet",
  "title.fixMatchSearching": "Søger i metadata…",
  "title.fixMatchNoResults": "Ingen metadatamatch fundet.",
  "title.fixMatchSelected": "Valgt",
  "title.fixMatchChoose": "Vælg",
  "title.fixMatchApplying": "Retter match…",
  "title.fixMatchApply": "Anvend match",
  "title.fixMatchSearchFailed": "Kunne ikke søge i metadata.",
  "title.fixMatchApplyFailed": "Kunne ikke rette titlens match.",
  "title.changeFolderHeading": "Skift mappe",
  "title.changeFolderDescription":
    "Ret, hvilken eksisterende mappe denne titel ejer. Ingen filer flyttes.",
  "title.changeFolderAction": "Skift mappe",
  "title.changeFolderDialogTitle": "Skift mappe",
  "title.changeFolderDialogDescription":
    "Vælg den mappe, der hører til {{name}}. Scryer omfordeler ejerskabet og scanner mappen igen; ingen filer flyttes.",
  "title.changeFolderLibrary": "Bibliotek",
  "title.changeFolderCurrentFolder": "Nuværende mappe",
  "title.changeFolderCurrentFolderUnknown": "Vises, når du vælger en mappe",
  "title.changeFolderCurrentRoot": "Nuværende rod",
  "title.changeFolderCurrentRootUnknown": "Ukendt",
  "title.changeFolderRootLabel": "Rod",
  "title.changeFolderRootScopeHelp":
    "Kun mapper inden for denne titels biblioteksrødder kan vælges.",
  "title.changeFolderNoRoots":
    "Denne titels bibliotek har ingen rødder at gennemse.",
  "title.changeFolderBrowseLoading": "Indlæser mapper…",
  "title.changeFolderBrowseEmpty": "Ingen undermapper her.",
  "title.changeFolderBrowseFailed": "Kunne ikke vise mapper.",
  "title.changeFolderUp": "Et niveau op",
  "title.changeFolderOpen": "Åbn",
  "title.changeFolderSelectPrompt":
    "Vælg en mappe for at forhåndsvise ændringen.",
  "title.changeFolderPreviewLoading": "Kontrollerer den valgte mappe…",
  "title.changeFolderPreviewFailed": "Kunne ikke forhåndsvise mappeændringen.",
  "title.changeFolderSelectedFolder": "Valgt mappe",
  "title.changeFolderOwnershipUnowned": "Ingen titel ejer denne mappe.",
  "title.changeFolderOwnershipThisTitle":
    "Denne titel ejer allerede denne mappe.",
  "title.changeFolderOwnershipAnother": "{{name}} ejer denne mappe.",
  "title.changeFolderNoOpHelp":
    "Intet bliver sendt. Vælg en anden mappe, eller luk denne dialog.",
  "title.changeFolderTrackedMediaCurrent":
    "Sporede medier i den nuværende mappe: {{count}}",
  "title.changeFolderTrackedMediaSelected":
    "Sporede medier i den valgte mappe: {{count}}",
  "title.changeFolderNoFilesMoved":
    "Ingen filer flyttes. Kun mappematchet og de medietilknytninger, der er afledt af det, ændres.",
  "title.changeFolderConflictHeading":
    "Denne mappe tilhører allerede en anden titel",
  "title.changeFolderChooseResolution":
    "Vælg »Byt mapper« eller »Overtag mappe« for at fortsætte.",
  "title.changeFolderSwapAction": "Byt mapper",
  "title.changeFolderSwapExplanation":
    "{{owner}} får denne titels nuværende mappe, og denne titel får {{folder}}. Begge titler scannes igen.",
  "title.changeFolderTakeOverAction": "Overtag mappe",
  "title.changeFolderTakeOverExplanation":
    "Denne titel får {{folder}}. {{owner}} står uden mappe, bliver umatchet og skal repareres under Ventende importer.",
  "title.changeFolderConfirm": "Skift mappe",
  "title.changeFolderApplying": "Skifter mappe…",
  "title.changeFolderApplyFailed": "Kunne ikke ændre mappematchet.",
  "title.changeFolderOutcomeAssigned": "{{name}} ejer nu {{folder}}.",
  "title.changeFolderOutcomeSwapped":
    "{{name}} og {{other}} har byttet mapper.",
  "title.changeFolderOutcomeAlreadyOwned":
    "{{name}} ejede allerede den mappe; intet blev ændret.",
  "title.changeFolderDetachedMedia":
    "{{count}} medietilknytninger blev fjernet.",
  "title.changeFolderDetachedMedia.one":
    "{{count}} medietilknytning blev fjernet.",
  "title.changeFolderScanSummary":
    "Scanning: {{scanned}} scannet • {{matched}} matchet • {{imported}} importeret • {{unmatched}} umatchet",
  "title.changeFolderDisplacedNote":
    "{{name}} mistede {{folder}} og er nu umatchet. Reparer den under Ventende importer, hvor den vises med årsagen »Mappeejerskab ændret af bruger«.",
  "pendingImports.title": "Ventende importer",
  "pendingImports.description":
    "Afklar umatchede elementer på disken for {{facet}} ved at vælge det korrekte metadatamatch.",
  "pendingImports.unresolvedCountOne": "1 uafklaret",
  "pendingImports.unresolvedCountOther": "{{count}} uafklarede",
  "pendingImports.loading": "Indlæser ventende importer…",
  "pendingImports.loadFailed": "Kunne ikke indlæse ventende importer.",
  "pendingImports.empty": "Ingen ventende importer for denne facet.",
  "pendingImports.path": "Sti",
  "pendingImports.searchPlaceholder": "Søg i metadatatitler",
  "pendingImports.searchYearLabel": "År",
  "pendingImports.searchYearPlaceholder": "År",
  "pendingImports.searchYearClear": "Ryd år",
  "pendingImports.searchYearHint":
    "Året kommer fra scanningen. Ryd det for at udvide søgningen, når årstallet i filnavnet er forkert.",
  "pendingImports.searching": "Søger i metadata…",
  "pendingImports.searchFailed": "Kunne ikke søge i metadata.",
  "pendingImports.searchRequestFailed":
    "Metadatasøgning mislykkedes: {{error}}",
  "pendingImports.noSearchResults": "Ingen metadatamatch fundet.",
  "pendingImports.searchAction": "Søg og match",
  "pendingImports.match": "Vælg",
  "pendingImports.alreadyInLibrary": "Allerede i dette bibliotek",
  "pendingImports.attachToExistingTitle": "Knyt til eksisterende titel",
  "pendingImports.attachSuccess":
    "Den ventende import blev knyttet til {{name}}.",
  "pendingImports.ignoredSection": "Ignorerede importer",
  "pendingImports.ignore": "Ignorer",
  "pendingImports.ignoreConfirmTitle": "Ignorer import?",
  "pendingImports.selectItem": "Vælg {{name}}",
  "pendingImports.selectAll": "Vælg alle importer",
  "pendingImports.bulkIgnoreConfirmTitle": "Ignorer valgte importer?",
  "pendingImports.bulkIgnoreConfirmDescription":
    "Flyt {{count}} valgte importer til Ignorerede importer?",
  "pendingImports.bulkIgnoreConfirmDescription.one":
    "Flyt {{count}} valgt import til Ignorerede importer?",
  "pendingImports.bulkIgnoreResult":
    "Ignorerede importer: {{ignored}}; mislykkedes: {{failed}}.",
  "pendingImports.ignoreSuccess": "Import for {{name}} ignoreret.",
  "pendingImports.ignoreFailed": "Kunne ikke ignorere den ventende import.",
  "pendingImports.resolveSuccess": "Ventende import for {{name}} afklaret.",
  "pendingImports.resolveFailed": "Kunne ikke afklare den ventende import.",
  "pendingImports.prev": "Forrige",
  "pendingImports.next": "Næste",
  "pendingImports.pageRange": "{{start}}–{{end}} / {{total}}",
  "pendingImports.library": "Bibliotek:",
  "pendingImports.knownTitle": "Kendt titel:",
  "pendingImports.reason.invalid_title_folder_ownership":
    "Titelmappen skal genoprettes",
  "pendingImports.invalidOwnershipHelp":
    "Denne titel gør fejlagtigt krav på en biblioteksrod eller dens overmappe. Se genopretning af titelmapper under Aktivitet. De originale filer bevares; flyt ikke filer ind i den registrerede rod.",
  "pendingImports.reason.title_already_owns_another_folder":
    "Titlen ejer allerede en anden mappe",
  "pendingImports.reason.metadata_id_lookup_unresolved":
    "Metadataopslag kunne ikke afklare mappens eksterne id; næste scanning prøver igen",
  "pendingImports.reason.folder_ownership_changed_by_user":
    "Mappeejerskab ændret af bruger",
  "pendingImports.folderOwnershipChangedHelp":
    "Denne mappe blev givet til en anden titel, så denne titel har ikke længere en. Åbn titlen, og brug »Skift mappe« til at pege den på den rigtige mappe, eller brug »Ignorer« for at skjule elementet.",
  "pendingImports.ownershipConflictHelp":
    "Denne titel er tildelt {{folder}}. Flyt mappens filer derhen, eller slet dubletmappen, og scan derefter igen.",
  "pendingImports.bindEpisodes": "Bind afsnit",
  "pendingImports.bindPreviewLoadFailed":
    "Kunne ikke indlæse forhåndsvisning af binding",
  "pendingImports.bindFailed": "Kunne ikke binde den ventende import.",
  "pendingImports.selectAtLeastOneEpisode": "Vælg mindst ét afsnit.",
  "pendingImports.loadingEpisodeBindings": "Indlæser afsnitsbindinger...",
  "pendingImports.parsedHints": "Fortolkede hints:",
  "pendingImports.parsedHintSeason": " sæson {{season}}",
  "pendingImports.parsedHintEpisodes": " • afsnit {{episodes}}",
  "pendingImports.parsedHintAbsolute": " • absolut {{absolute}}",
  "pendingImports.useSuggested": "Brug forslag",
  "pendingImports.specials": "Specialafsnit",
  "pendingImports.seasonNumber": "Sæson {{number}}",
  "pendingImports.selectSeason": "Vælg sæson",
  "pendingImports.bindSelectedEpisodes": "Bind valgte afsnit",
  "pendingImports.episodeNumberLabel": "Afsnit {{number}}",
  "tvdb.searchResults": "Resultater af metadatasøgning",
  "tvdb.searchPrompt": "Søg i metadata ved at indtaste en titel ovenfor.",
  "tvdb.searchByTvdb": "Søg i metadata",
  "nzb.searchResultsFor": "NZB-resultater for {{name}}",
  "nzb.audioLanguagePreferred": "Foretrukket sprog",
  "nzb.audioLanguagePreferredRank": "Foretrukket sprog nr. {{rank}}",
  "nzb.audioLanguageNotPreferred": "Intet foretrukket sprog",
  "nzb.audioLanguageOptionalHits": "+{{count}} valgfri",
  "nzb.audioLanguageHint":
    "Hvordan denne udgivelse placerer sig i forhold til præferencerne for lydsprog",
  "nzb.noResultsYet": "Ingen udgivelsesmatch endnu.",
  "nzb.currentFile": "Nuværende fil",
  "nzb.searchFailed": "Søgning efter udgivelser mislykkedes.",
  "nzb.queue": "Sæt i kø",
  "nzb.movieAvailabilityWarning": "Automatisk søgning venter: {{reason}}",
  "nzb.queueAdditionalFile": "Sæt i kø som ekstra fil",
  "nzb.noConsideredResults": "Ingen udgivelser bestod kvalitetsprofilen.",
  "nzb.showScoringLog": "Vis pointlog",
  "nzb.hideScoringLog": "Skjul pointlog",
  "nzb.score": "Point",
  "nzb.recommended": "Anbefalet",
  "nzb.size": "Størrelse",
  "nzb.scoringLog": "Pointlog",
  "nzb.total": "I alt",
  "media.posterAlt": "Plakat for {{name}}",
  "activity.filterBarLabel": "Filter for downloadaktivitet",
  "activity.import": "Import",
  "activity.activity": "Aktivitet",
  "activity.history": "Historik",
  "activity.jobs": "Job",
  "activity.jobs.running": "Kører nu",
  "activity.jobs.noRunning": "Ingen job kører.",
  "activity.jobs.noHistory":
    "Ingen afsluttede kørsler passer til disse filtre.",
  "activity.jobs.runsInScryer": "Kører i Scryer",
  "activity.jobs.runsOnWorker": "Kører på {{worker}}",
  "activity.jobs.finishesAt": "Forventes færdig {{value}}",
  "activity.jobs.pause": "Sæt på pause",
  "activity.jobs.resume": "Genoptag",
  "activity.jobs.cancel": "Annuller",
  "activity.jobs.controlFailed": "Kunne ikke ændre jobbet.",
  "activity.jobs.services.title": "Baggrundstjenester",
  "activity.jobs.services.wantedWalk": "Gennemløb af ønskede",
  "activity.jobs.services.titleHydration": "Titelmetadata",
  "activity.jobs.services.posterOverlays": "Plakatoverlays",
  "activity.jobs.services.mediaServerPlayback": "Matchning med medieserver",
  "activity.jobs.services.downloadQueue": "Downloadkø",
  "activity.jobs.services.weaverBridge": "Weaver-bro",
  "activity.jobs.services.jobScheduler": "Jobplanlægger",
  "activity.jobs.services.libraryRefresh": "Opdatering af bibliotek",
  "activity.jobs.services.artworkSchedule": "Kodning af billedmateriale",
  "activity.jobs.services.fullHashBackfill": "Opfyldning af fuld hash",
  "activity.jobs.services.subtitleSchedule": "Undertekstsøgning",
  "activity.jobs.services.autoBackupSchedule": "Automatisk sikkerhedskopi",
  "activity.jobs.services.customJobSchedule": "Planlagte scripts",
  "activity.jobs.services.manualImports": "Manuelle importer",
  "activity.jobs.services.downloadDeletes": "Fjernelse af downloads",
  "activity.jobs.services.notifications": "Notifikationer",
  "activity.jobs.services.navigationBadges": "Navigationsmærkater",
  "activity.jobs.services.storageCapacity": "Lagerplads",
  "activity.jobs.services.lifecyclePlaybackWatch":
    "Livscyklusovervågning af afspilning",
  "activity.jobs.services.runtimeHealth": "Kørselstilstand",
  "activity.jobs.services.imageCache": "Billedcache",
  "activity.jobs.services.state.idle": "Inaktiv",
  "activity.jobs.services.state.working": "Arbejder",
  "activity.jobs.services.state.waiting": "Venter",
  "activity.jobs.services.state.failing": "Fejler",
  "activity.jobs.services.lastActivity": "Sidst aktiv {{value}}",
  "activity.jobs.services.nextWake": "Vågner næste gang {{value}}",
  "activity.jobs.services.noActivity": "Ingen aktivitet, siden Scryer startede",
  "activity.jobs.filter.kind": "Job",
  "activity.jobs.filter.allKinds": "Alle job",
  "activity.jobs.filter.state": "Tilstand",
  "activity.jobs.filter.allStates": "Alle tilstande",
  "activity.jobs.filter.starter": "Startet af",
  "activity.jobs.filter.allStarters": "Alle",
  "activity.jobs.filter.servicePasses": "Vis tjenestegennemløb",
  "activity.jobs.starter.user": "En bruger",
  "activity.jobs.starter.schedule": "Tidsplan",
  "activity.jobs.starter.system": "Scryer",
  "activity.jobs.progress.items": "{{done}} af {{total}} elementer",
  "activity.jobs.progress.files": "{{done}} af {{total}} filer",
  "activity.jobs.progress.titles": "{{done}} af {{total}} titler",
  "activity.jobs.progress.bytes": "{{done}} af {{total}}",
  "activity.jobs.progress.frames": "{{done}} af {{total}} billeder",
  "activity.jobs.progress.seconds": "{{done}} af {{total}} kodet",
  "activity.jobs.progressDone.items": "Elementer: {{done}}",
  "activity.jobs.progressDone.files": "Filer: {{done}}",
  "activity.jobs.progressDone.titles": "Titler: {{done}}",
  "activity.jobs.progressDone.bytes": "{{done}}",
  "activity.jobs.progressDone.frames": "Billeder: {{done}}",
  "activity.jobs.progressDone.seconds": "{{done}} kodet",
  "activity.jobs.refusal.notActive": "Dette job er allerede afsluttet.",
  "activity.jobs.refusal.notCancellable": "Dette job kan ikke annulleres.",
  "activity.jobs.refusal.notPausable": "Dette job kan ikke sættes på pause.",
  "activity.jobs.refusal.notPaused": "Dette job er ikke sat på pause.",
  "activity.jobs.refusal.cancelRequested":
    "Dette job er allerede ved at blive annulleret.",
  "activity.jobs.refusal.controlDenied":
    "Kun den, der startede jobbet, eller en administrator kan ændre det.",
  "activity.jobs.refusal.sharedCancelDenied":
    "Dette job kører for alle brugere, så kun en administrator kan annullere det.",
  "activity.jobs.outcome.cancelled": "Annulleret",
  "activity.jobs.outcome.abandoned": "Stoppet uden at rapportere et resultat",
  "activity.jobs.imagePhase.waitingForScans": "Venter på biblioteksscanninger",
  "activity.jobs.imagePhase.encoding": "Koder billedmateriale",
  "activity.jobs.imagePhase.refreshingUrls":
    "Opdaterer links til billedmateriale",
  "activity.jobs.imagePhase.clearingCache": "Rydder billedcachen",
  "activity.jobs.imagePhase.rendering": "Gengiver plakater",
  "activity.jobs.imageOutcome.outsideWindow":
    "Stoppet, da natvinduet lukkede; resten venter på næste vindue",
  "activity.jobs.imageOutcome.imagesFailed":
    "Nogle billeder mislykkedes; de forsøges igen i en senere kørsel",
  "activity.jobs.imageOutcome.collectionSyncFailed":
    "Plakaterne blev opdateret, men synkronisering af samlinger til medieserverne mislykkedes",
  "activity.jobs.queuePosition": "Nr. {{position}} i køen · {{reason}}",
  "transcoding.job.reason.passFailed": "Kodningen blev ved med at mislykkes.",
  "transcoding.job.reason.passEnd.ffmpegFailed":
    "Kodningen blev ved med at mislykkes: ffmpeg stoppede med en fejl.",
  "transcoding.job.reason.passEnd.stalled":
    "Kodningen blev ved med at mislykkes: ffmpeg gjorde ingen fremskridt i for lang tid.",
  "transcoding.job.reason.passEnd.uploadFailed":
    "Kodningen blev ved med at mislykkes: arbejderen kunne ikke sende sit output til Scryer.",
  "transcoding.job.reason.passEnd.workerError":
    "Kodningen blev ved med at mislykkes: arbejderen kunne ikke starte eller overvåge ffmpeg.",
  "transcoding.job.reason.passEnd.sourceFailed":
    "Kodningen blev ved med at mislykkes: læsning af kilden mislykkedes under kodningen.",
  "transcoding.job.reason.passEnd.scratchLow":
    "Kodningen blev ved med at mislykkes: arbejderens midlertidige plads var ved at slippe op.",
  "transcoding.job.reason.passEnd.workerPanicked":
    "Kodningen blev ved med at mislykkes: arbejderen selv fejlede under kørslen.",
  "transcoding.job.reason.passEnd.sshRunStalled":
    "Kodningen blev ved med at mislykkes: værtens ffmpeg gjorde ingen fremskridt i for lang tid.",
  "transcoding.job.reason.passEnd.sshRunScratchFull":
    "Kodningen blev ved med at mislykkes: Scryers midlertidige mappe til transkodning løb tør for plads.",
  "transcoding.job.reason.passRefused": "Arbejderen nægtede at køre kodningen.",
  "transcoding.job.reason.workerRefused": "Arbejderen ville ikke tage jobbet.",
  "transcoding.job.reason.sourceSizeOutOfRange":
    "Kildefilen er større eller mindre, end en arbejder tager.",
  "transcoding.job.reason.sourceUnreadable": "Kildefilen kunne ikke læses.",
  "transcoding.job.reason.sourceChanged":
    "Kildefilen ændrede størrelse, efter jobbet blev sat i kø.",
  "transcoding.job.reason.sourceMoved":
    "Kildefilen blev erstattet, flyttet eller slettet, efter jobbet blev sat i kø.",
  "transcoding.job.reason.assemblyUnavailable":
    "Alle dele er modtaget, men denne Scryer kan endnu ikke samle dem til én fil.",
  "transcoding.job.reason.assemblyFailed":
    "Samling af delene til én fil mislykkedes.",
  "transcoding.job.reason.scratchUnavailable":
    "Scryers midlertidige mappe til transkodning kunne ikke bruges.",
  "transcoding.job.reason.waitingForScratchSpace":
    "Venter på ledig plads i Scryers midlertidige mappe til transkodning.",
  "transcoding.job.reason.pausedByOperator":
    "Sat på pause af en administrator.",
  "transcoding.job.reason.pausedBySchedule":
    "Sat på pause uden for transkodningstidsplanen.",
  "transcoding.job.reason.pausedByPauseSwitch":
    "Sat på pause, fordi transkodning er sat på pause.",
  "transcoding.job.reason.waitingForSchedule":
    "Venter på, at transkodningstidsplanen tillader det.",
  "transcoding.job.reason.waitingForPauseSwitch":
    "Venter på, at transkodning genoptages.",
  "transcoding.job.reason.waitingForWorker":
    "Venter på, at en arbejder opretter forbindelse.",
  "transcoding.job.reason.waitingForFreeWorker": "Venter på en ledig arbejder.",
  "transcoding.job.reason.waitingForCapableWorker":
    "Venter på en arbejder, der har profilens encoder.",
  "transcoding.job.reason.waitingForTenBitEncoder":
    "Venter på en arbejder, hvis encoder skriver 10-bit video.",
  "transcoding.job.reason.waitingForNewerWorker":
    "Venter på en arbejder, der er ny nok til at køre dette job.",
  "transcoding.job.reason.attachmentsLost":
    "Den kodede fil mangler vedhæftninger, som kilden har.",
  "transcoding.job.reason.guardBitDepth":
    "Encoderen kan ikke skrive profilens bitdybde for denne kilde.",
  "transcoding.job.reason.guardFilter":
    "Arbejderens ffmpeg mangler et filter, kodningen kræver.",
  "transcoding.job.reason.guardSubtitle":
    "Arbejderens ffmpeg kan ikke konvertere et undertekstspor, kodningen kræver.",
  "transcoding.job.reason.waitingInQueue": "Venter på tidligere job.",
  "transcoding.job.reason.waitingForWorkerReturn":
    "Venter på, at dens arbejder genopretter forbindelsen.",
  "transcoding.job.reason.waitingAfterSshHostRun":
    "Venter på at køre igen. {{reason}}",
  "transcoding.job.reason.sshHostRunNotHeld":
    "Venter på at køre igen: dens seneste kørsel på en SSH-vært kunne ikke starte eller mistede værten.",
  "transcoding.job.reason.waitingForSourceForward":
    "Venter på en vært, der kan læse dens kilde. SSH-værter, der ikke kan åbne en videresendelse, kører kun job, hvis kilde er tilknyttet på dem.",
  "transcoding.job.reason.notWorthEncoding":
    "Transkodningen er ikke mindre end originalen, så den blev ikke føjet til biblioteket.",
  "transcoding.job.reason.outputRejected":
    "Transkodningen bestod ikke verificeringen, så den blev ikke føjet til biblioteket.",
  "transcoding.job.reason.placementFailed":
    "Transkodningen kunne ikke placeres i biblioteket. Originalen blev efterladt uændret.",
  "transcoding.job.reason.destinationTaken":
    "Der ligger allerede en anden fil, hvor transkodningen skulle placeres. Intet blev overskrevet.",
  "transcoding.job.reason.originalNotChosen":
    "Kvalitetsprofilen har intet valg om at beholde eller slette originalen, så originalen blev efterladt uændret.",
  "transcoding.job.reason.episodeUnlinked":
    "Filen er ikke længere knyttet til noget afsnit, så dens transkodning blev ikke placeret, og originalen blev efterladt uændret.",
  "transcoding.job.reason.diedWithScryer":
    "Scryer stoppede, mens den selv kørte denne transkodning, så transkodningen blev ikke startet igen.",
  "transcoding.job.reason.runPanicked":
    "Transkodningen stoppede på en intern fejl i Scryer.",
  "transcoding.job.reason.ffmpegCrashed":
    "ffmpeg gik ned under kodningen, så transkodningen blev ikke forsøgt igen. Originalen blev efterladt uændret.",
  "transcoding.job.phase.encoding": "Koder",
  "transcoding.job.phase.assembling": "Samler dele",
  "transcoding.job.phase.placing": "Verificerer og placerer",
  "transcoding.job.source.mapped":
    "Læser kilden fra lager, der er tilknyttet på arbejderens vært.",
  "transcoding.job.source.link": "Læser kilden over forbindelsen.",
  "transcoding.job.source.linkFallback":
    "Læser kilden over forbindelsen: {{reason}}",
  "transcoding.job.sourceFallback.invalid":
    "den tilknyttede sti kan ikke bruges",
  "transcoding.job.sourceFallback.inScratch":
    "den tilknyttede sti ligger i arbejderens midlertidige mappe",
  "transcoding.job.sourceFallback.notFound":
    "den tilknyttede fil blev ikke fundet",
  "transcoding.job.sourceFallback.notAFile":
    "den tilknyttede sti er ikke en fil",
  "transcoding.job.sourceFallback.permissionDenied":
    "arbejderen må ikke læse den tilknyttede fil",
  "transcoding.job.sourceFallback.sizeDiffers":
    "den tilknyttede fils størrelse er anderledes",
  "transcoding.job.sourceFallback.sampleDiffers":
    "den tilknyttede fils indhold er anderledes",
  "transcoding.job.sourceFallback.ioError":
    "læsning af den tilknyttede fil mislykkedes",
  "transcoding.job.sourceFallback.timedOut":
    "læsning af den tilknyttede fil tog for lang tid",
  "transcoding.job.sourceFallback.readFailed":
    "den tilknyttede fil holdt op med at blive læst under et gennemløb",
  "transcoding.job.sourceFallback.failedEarlier":
    "den tilknyttede fil mislykkedes i et tidligere gennemløb",
  "transcoding.job.sourceFallback.sourceUnreadable":
    "Scryer kunne ikke læse kilden for at bevise den",
  "transcoding.job.sourceFallback.proofMalformed":
    "kildens gemte indholdsbevis er misdannet",
  "activity.importFilter.pending": "Ventende",
  "activity.importFilter.blocked": "Blokeret",
  "activity.importFilter.failed": "Mislykket",
  "activity.activityFilter.downloading": "Downloader",
  "activity.activityFilter.queued": "I kø",
  "activity.activityFilter.paused": "På pause",
  "activity.activityFilter.postProcessing": "Efterbehandling",
  "activity.activityFilter.seeding": "Seeder",
  "activity.activityFilter.warning": "Advarsel",
  "activity.historyFilter.all": "Alle",
  "activity.scryerSubmitted": "Sendt af Scryer",
  "activity.selectAllImportItems": "Vælg alle importelementer",
  "activity.selectImportItem": "Vælg importelement",
  "activity.selectedImportCount": "{{count}} valgt",
  "activity.importEmpty": "Ingen importelementer.",
  "activity.activityEmpty": "Ingen aktive downloads.",
  "activity.queueStale":
    "Kødata er forældede; viser den seneste vellykkede opdatering.",
  "queue.title": "Titel",
  "queue.client": "Klient",
  "queue.status": "Status",
  "queue.source": "Kilde",
  "queue.progress": "Fremskridt",
  "queue.size": "Størrelse",
  "queue.state.queued": "I kø",
  "queue.state.downloading": "Downloader",
  "queue.state.verifying": "Verificerer",
  "queue.state.repairing": "Reparerer",
  "queue.state.extracting": "Udpakker",
  "queue.state.postProcessing": "Efterbehandling",
  "queue.state.paused": "På pause",
  "queue.state.completed": "Fuldført",
  "queue.state.importedSeeding": "Importeret · Seeder",
  "queue.state.importing": "Importerer",
  "queue.state.importPending": "Import venter",
  "queue.state.waitingForDiskSpace": "Venter på diskplads",
  "activity.refreshTimedOut": "Opdateringen fik timeout",
  "activity.refreshBehind":
    "Opdateringen af køen nåede ikke den seneste ændring. Prøv igen.",
  "activity.retry": "Prøv igen",
  "activity.loadMore": "Indlæs flere",
  "activity.staleData":
    "Viser det seneste vellykkede resultat. Opdateringen mislykkedes.",
  "activity.countUnknown":
    "Antallet af importer, der kræver opmærksomhed, er endnu ikke tilgængeligt",
  "activity.runningJobs": "Langvarige job: {{count}}",
  "activity.countStale":
    "Antallet af importer, der kræver opmærksomhed, kan være forældet",
  "queue.state.importBlocked": "Import blokeret",
  "queue.state.warning": "Advarsel",
  "queue.state.failed": "Mislykket",
  "queue.state.ignored": "Ignoreret",
  "queue.state.unknown": "Ukendt",
  "queue.retryImportNow": "Prøv import igen nu",
  "queue.retryImportNowSuccess": "Importen kører om lidt.",
  "queue.retryImportNowFailed": "Kunne ikke prøve importen igen.",
  "queue.manualImport": "Manuel import",
  "queue.manualImporting": "Sætter i kø…",
  "queue.transfer.copying": "Kopierer",
  "queue.transfer.extracting": "Udpakker",
  "queue.transfer.finalizing": "Afslutter",
  "queue.manualImportQueued": "Manuel import sat i kø.",
  "queue.manualImportFailed": "Manuel import mislykkedes.",
  "queue.manualImportMultipleEpisodes": "Flere afsnit i denne fil",
  "queue.manualImportMultipleEpisodesLabel":
    "Tildel flere afsnit til denne fil",
  "queue.manualImportApplySuggestions": "Anvend forslag på alle",
  "queue.manualImportVerdict.UPGRADE": "Opgradering",
  "queue.manualImportVerdict.EQUAL": "Samme kvalitet",
  "queue.manualImportVerdict.DOWNGRADE": "Nedgradering",
  "queue.manualImportVerdict.NO_CURRENT_FILE": "Ny fil",
  "queue.manualImportVerdictEstimated": "anslået",
  "queue.manualImportApplySuggestionsSelected": "Anvend forslag på valgte",
  "queue.manualImportSelectAll": "Vælg alle",
  "queue.manualImportSelectNone": "Vælg ingen",
  "queue.manualImportSelectInvert": "Omvend markering",
  "queue.manualImportSelectMatching": "Vælg matchende",
  "queue.manualImportSelectMatchingLabel": "Filnavnet indeholder…",
  "queue.manualImportSelectedCount": "{{count}} valgt",
  "queue.manualImportSkipSelected": "Spring valgte over",
  "queue.manualImportAssignSelected": "Tildel mål til valgte…",
  "queue.removeFailed": "Fjern mislykkede",
  "queue.manualImportTooltip":
    "Manuel import er tilgængelig for køelementer, der kræver opmærksomhed.",
  "queue.releaseTitle": "Udgivelse",
  "queue.blockReason": "Årsag til blokering",
  "queue.blockReasonFallbackUnassigned":
    "Automatisk import kunne ikke identificere en titel i biblioteket. Tildel en titel for at fortsætte.",
  "queue.blockReasonFallbackEpisodic":
    "Automatisk import kunne ikke fastslå en entydig tilknytning til sæson og afsnit. Åbn Manuel import, og tildel den korrekte sæson og det korrekte afsnit.",
  "queue.blockReasonFallbackReview":
    "Automatisk import kræver gennemgang af en administrator. Åbn Manuel import, og bekræft filtilknytningen for at fortsætte.",
  "queue.seeding.stateSeeding": "Seeder",
  "queue.seeding.stateGoalMet": "Seedingmål nået",
  "queue.seeding.stateHeldPrivate": "Seeder · privat",
  "queue.seeding.stateNeverRemove": "Seeder for altid",
  "queue.seeding.ratio": "Forhold {{value}}",
  "queue.seeding.seedTime": "Seedet {{value}}",
  "queue.seeding.private": "Privat tracker",
  "queue.seeding.privateTooltip":
    "Privat tracker. Scryer fjerner aldrig selv denne torrent fra klienten, medmindre et mål i en seedingprofil er nået.",
  "queue.errorCode": "Fejlkode",
  "queue.showDetails": "Vis detaljer",
  "queue.hideDetails": "Skjul detaljer",
  "queue.assignTitle": "Tildel titel",
  "queue.reassignTitle": "Skift titel",
  "queue.assignTitleTitle": "Tildel titel til download",
  "queue.assignTitleDescription":
    "Vælg den titel i biblioteket, som denne blokerede download hører til. Scryer kontrollerer importen igen efter tildelingen.",
  "queue.assignTitlePlaceholder": "Søg i titler...",
  "queue.assignTitleResults": "Matchende titler",
  "queue.assignTitleEmpty": "Ingen matchende titler fundet.",
  "queue.assignTitleSearchHint": "Skriv et titelnavn for at søge…",
  "queue.assignTitleQueued": "Titel tildelt. Importen vurderes igen.",
  "queue.assignTitleFailed": "Kunne ikke tildele titel.",
  "queue.assignTitleBeforeImport":
    "Tildel en titel, før du starter manuel import.",
  "queue.ignore": "Ignorer",
  "queue.dismissImportWarning": "Afvis advarsel – fortsæt med at seede",
  "queue.resumeImportTracking": "Genoptag importsporing",
  "queue.state.importDismissed": "Importadvarsel afvist",
  "activity.importFilter.dismissed": "Afviste advarsler",
  "queue.importTrackingFailed": "Kunne ikke ændre importsporingen.",
  "queue.importDismissedSuccess":
    "Advarslen er afvist. Downloadklientens post, seeding og filer blev ikke ændret. Find den under Afviste advarsler for at genoptage sporingen.",
  "queue.importTrackingResumed":
    "Importsporing genoptaget. Normale importkontroller gælder stadig.",
  "error.reason.INTEGRATION_IMPORT_TRACKING_STATE_NOT_ELIGIBLE":
    "Kun en blokeret import kan afvises, og kun en afvist import kan genoptages. Opdater køen, og prøv igen.",
  "error.reason.INTEGRATION_DOWNLOAD_NOT_GRABBED":
    "Denne download har ingen verificeret hentehistorik i Scryer. Den blev ikke sat på blokeringslisten eller slettet, og der blev ikke anmodet om en erstatningssøgning.",
  "error.reason.INTEGRATION_IMPORT_TRACKING_DOWNLOAD_CHANGED":
    "Dette klientelement tilhører nu en anden download. Opdater køen, og prøv igen.",
  "error.reason.INTEGRATION_IMPORT_TRACKING_ALREADY_RESOLVED":
    "Denne download er allerede importeret, mislykket eller ignoreret, så dens advarsel kan ikke længere ændres.",
  "queue.ignoreSuccess": "Download ignoreret.",
  "queue.ignoreFailed": "Kunne ikke ignorere download.",
  "queue.releaseHeldSources": "Frigiv tilbageholdte kilder",
  "queue.releaseHeldSourcesConfirmTitle": "Frigiv tilbageholdte kilder?",
  "queue.releaseHeldSourcesConfirmDescription":
    "{{download}} i {{client}} er færdig med at importere, men dens kilder holdes stadig tilbage. Frigivelse fjerner tilbageholdelsen for alle importer af denne download. Midlertidige udpakningsmapper fjernes kun, når alle videoer i dem er importeret, og intet andet bruger dem.",
  "queue.releaseHeldSourcesClientRemoves":
    "{{client}} er indstillet til at fjerne fuldførte downloads. Når Scryer bekræfter importen, fjernes denne download og dens filer fra downloadklienten.",
  "queue.releaseHeldSourcesClientKeeps":
    "{{client}} er indstillet til at beholde fuldførte downloads, så denne download bliver i downloadklienten.",
  "queue.releaseHeldSourcesSuccess": "Tilbageholdte kilder frigivet.",
  "queue.releaseHeldSourcesFailed": "Kunne ikke frigive tilbageholdte kilder.",
  "queue.releaseHeldSourcesReasonSubtitlesPending":
    "Kilderne holdes tilbage for undertekster, der stadig kræver opmærksomhed. Frigivelse stopper ventetiden på dem og rydder advarslen.",
  "queue.releaseHeldSourcesReasonSourceCleanupIncomplete":
    "Kilderne holdes tilbage, fordi fjernelsen af de filer, denne import erstattede, ikke blev fuldført.",
  "queue.releaseHeldSourcesReasonArchiveExtractionFailed":
    "Udpakning af arkiver mislykkedes for denne download, og dens uudpakkede arkiver blev aldrig importeret. Frigivelse markerer downloaden som importeret, så downloadklienten kan fjerne den, men kun hvis alle filer, den skal indeholde, beviseligt er importeret; alt, der aldrig blev importeret, fjernes sammen med den.",
  "queue.releaseHeldSourcesReasonUnknown":
    "Scryer har ingen registrering af, hvorfor disse kilder holdes tilbage. Frigivelse markerer downloaden som importeret, så downloadklienten kan fjerne den, men kun hvis alle filer, den skal indeholde, beviseligt er importeret; alt i den, der aldrig blev importeret, fjernes sammen med den.",
  "queue.releaseHeldSourcesTitles": "Denne udgivelse dækker: {{titles}}",
  "queue.releaseHeldSourcesClientRemovesAfterSeeding":
    "{{client}} fjerner fuldførte downloads, når deres seedingkrav er opfyldt. Når Scryer bekræfter importen, fjernes denne download og dens filer, når seedingen er færdig.",
  "queue.releaseHeldSourcesClientPolicyUnknown":
    "Scryer kunne ikke fastslå, hvad {{client}} gør med denne download efter frigivelsen.",
  "queue.releaseHeldSourcesAwaitingImport":
    "Tilbageholdte kilder frigivet. Downloaden er ikke fuldt importeret, så den gik tilbage til import, og intet blev fjernet.",
  "queue.releaseHeldSourcesNotSettled":
    "Tilbageholdte kilder frigivet, men downloaden kunne ikke opdateres. Frigiv igen for at afslutte.",
  "queue.releaseHeldSourcesUnproven":
    "Tilbageholdte kilder frigivet, men intet beviser, at alle downloadens filer blev importeret, så den blev ikke markeret som importeret, og intet blev ryddet op. Importer resten, eller fjern den selv.",
  "queue.releaseHeldSourcesNotSettledNothingCleaned":
    "Tilbageholdte kilder frigivet, men downloaden blev ikke afsluttet, og intet blev ryddet op.",
  "queue.releaseHeldSourcesWorkspacesPreserved":
    "Nogle midlertidige udpakningsmapper blev beholdt: {{reasons}}.",
  "queue.releaseHeldSourcesPreservedNotOwned":
    "ejerskabet kunne ikke bekræftes",
  "queue.releaseHeldSourcesPreservedUnsafe": "uventet eller ulæseligt indhold",
  "queue.releaseHeldSourcesPreservedHoldsUnimportedVideo":
    "indeholder en video, der aldrig blev importeret",
  "queue.releaseHeldSourcesPreservedInUse":
    "stadig nødvendig for en anden import",
  "queue.releaseHeldSourcesPreservedUnverified":
    "importerede filer kunne ikke bekræftes",
  "queue.releaseHeldSourcesPreservedRemovalFailed": "fjernelse mislykkedes",
  "queue.releaseHeldSourcesPreservedDownloadNotImported":
    "downloaden blev ikke beviseligt importeret",
  "queue.releaseHeldSourcesPreservedLookupIncomplete":
    "ikke alle mapper kunne kontrolleres",
  "queue.markFailedSearchAgain":
    "Sæt på blokeringsliste, slet data og søg igen",
  "queue.markFailedOnly": "Sæt på blokeringsliste og slet data",
  "queue.markFailedSearchSuccess":
    "Blokeringsliste og fjernelse af data anmodet; genanskaffelse aktiveret.",
  "queue.markFailedOnlySuccess":
    "Blokeringsliste og fjernelse af data anmodet uden genanskaffelse.",
  "queue.markFailedFailed": "Kunne ikke markere download som mislykket.",
  "queue.bulkIgnoreSuccess": "Downloads ignoreret: {{count}}.",
  "queue.bulkIgnorePartial":
    "Downloads ignoreret: {{count}}; mislykkedes: {{failed}}.",
  "queue.bulkIgnoreFailed": "Kunne ikke ignorere de valgte downloads.",
  "queue.pause": "Sæt på pause",
  "queue.pauseSuccess": "Download sat på pause.",
  "queue.pauseFailed": "Kunne ikke sætte download på pause.",
  "queue.resume": "Genoptag",
  "queue.resumeSuccess": "Download genoptaget.",
  "queue.passwordRetryAccepted":
    "Adgangskode opdateret, og nyt forsøg accepteret.",
  "queue.passwordRetryRefused":
    "Downloadklienten afviste det nye forsøg. Downloaden er bevaret.",
  "queue.passwordRetryUncertain":
    "Resultatet af det nye forsøg er usikkert. Downloaden bevares, mens den afventer afstemning; der er ikke sendt endnu et forsøg.",
  "queue.passwordRetryFailed":
    "Det nye forsøg med adgangskode kunne ikke startes. Opdater jobbet for at se dets aktuelle tilstand.",
  "queue.resumeFailed": "Kunne ikke genoptage download.",
  "queue.deleting": "Sletter…",
  "queue.deleteQueued": "Fjernelse fra downloadklienten sat i kø.",
  "queue.deleteFailed": "Kunne ikke fjerne download fra downloadklienten.",
  "queue.removeFromDownloader": "Fjern fra downloadklienten",
  "queue.deleteConfirmTitle": "Fjern fra downloadklienten",
  "queue.deleteConfirmDescription":
    "Fjern denne download fra downloadklienten? Den ignoreres, når downloadklienten bekræfter fjernelsen.",
  "queue.bulkDeleteQueued":
    "Fjernelse fra downloadklienten sat i kø for {{count}} downloads.",
  "queue.bulkDeleteQueued.one":
    "Fjernelse fra downloadklienten sat i kø for {{count}} download.",
  "queue.bulkDeletePartial":
    "Fjernelse sat i kø for {{count}} downloads; {{failed}} mislykkedes.",
  "queue.bulkDeletePartial.one":
    "Fjernelse sat i kø for {{count}} download; {{failed}} mislykkedes.",
  "queue.bulkDeleteFailed": "Kunne ikke slette de valgte downloads.",
  "queue.bulkDeleteConfirmTitle": "Fjern valgte fra downloadklienten",
  "queue.bulkDeleteConfirmDescription":
    "Fjern {{count}} valgte downloads fra downloadklienten? Deres filer bliver på disken. De ignoreres, når fjernelsen er lykkedes.",
  "queue.bulkDeleteConfirmDescription.one":
    "Fjern {{count}} valgt download fra downloadklienten? Dens filer bliver på disken. Den ignoreres, når fjernelsen er lykkedes.",
  "queue.removeDialog.deleteFiles": "Slet hentede filer",
  "queue.removeDialog.filesDeleted":
    "Downloadklienten sletter denne downloads filer sammen med den.",
  "queue.removeDialog.filesKept":
    "Downloadens filer bliver på disken. Kun downloadklientens post fjernes.",
  "queue.seedingWarning.unmet":
    "Denne torrent har ikke nået sit seedingmål. Fjernes den, stopper seedingen nu.",
  "queue.seedingWarning.unknown":
    "Scryer kan ikke afgøre, om denne torrent har nået sit seedingmål. Fjernes den, stopper seedingen nu.",
  "queue.markFailedConfirmDescription":
    "Udgivelsen sættes på blokeringslisten, og downloadklienten sletter denne download og dens filer.",
  "queue.manualUnavailableForResult":
    "Manuel kø er ikke tilgængelig for dette resultat.",
  "queue.belowMinimumSeeders":
    "For få seedere i forhold til denne indeksers minimum.",
  "importHistory.retry": "Prøv import igen",
  "importHistory.retryHelp":
    "Vurder eksisterende hentede filer igen ud fra den aktuelle titel og kvalitetsprofil.",
  "importHistory.retryWithPassword": "Prøv igen med adgangskode",
  "importHistory.passwordRequired": "Adgangskode påkrævet",
  "importHistory.passwordPlaceholder": "Arkivadgangskode",
  "importHistory.showPassword": "Vis adgangskode",
  "importHistory.hidePassword": "Skjul adgangskode",
  "importHistory.retrySuccess": "Nyt importforsøg startet",
  "system.title": "Systemtilstand",
  "system.diagnosticsBundle.download": "Hent diagnosticeringspakke",
  "system.diagnosticsBundle.preparing": "Forbereder diagnosticering…",
  "system.diagnosticsBundle.helper":
    "Logfiler, målinger og et resumé af indstillinger i én fil til vedligeholderen. Pakken renses efter bedste evne og er sikker at dele i en Discord-sag, men det frarådes at dele den i GitHub-issues eller offentlige Discord-kanaler.",
  "system.diagnosticsBundle.failed": "Kunne ikke hente diagnosticeringspakken.",
  "system.diagnosticsBundle.refusal.authenticationRequired":
    "Log ind igen for at hente diagnosticering.",
  "system.diagnosticsBundle.refusal.permissionDenied":
    "Hentning af diagnosticering kræver tilladelsen til systemindstillinger.",
  "system.diagnosticsBundle.refusal.failed":
    "Diagnosticeringspakken kunne ikke bygges. Se serverloggen for detaljer.",
  "system.jobsTitle": "Job",
  "system.auditTitle": "Revision",
  "system.auditLoaded": "Revisionslog indlæst.",
  "system.auditEmpty": "Ingen revisionshændelser fundet.",
  "system.auditTarget": "Mål",
  "system.auditStream": "Strøm",
  "system.loaded": "Systemtilstand indlæst.",
  "system.notReady": "Tjenesten er ikke klar.",
  "system.serviceReady": "Tjenesten er klar",
  "system.monitoredTitlesLabel": "Overvågede titler",
  "system.dbPathLabel": "DB-sti",
  "system.totalTitlesLabel": "Titler i alt",
  "system.usersLabel": "Brugere",
  "system.facetLabel": "Facetter",
  "system.recentEventSample": "Udsnit af seneste hændelser",
  "system.sourcesTitle": "Datakilder",
  "system.sourcesSupport":
    "Hvis disse tjenester hjælper med at drive dit bibliotek, så overvej at støtte dem med en donation, hvis du kan.",
  "system.sourceTvdbName": "TheTVDB",
  "system.sourceTmdbName": "The Movie Database (TMDB)",
  "system.sourceMalName": "MyAnimeList",
  "system.sourceAniBridgeName": "AniBridge",
  "settings.knownUsers": "Kendte brugere",
  "settings.user": "Bruger",
  "settings.createUser": "Opret bruger",
  "settings.username": "Brugernavn",
  "settings.password": "Adgangskode",
  "settings.passwordMinLengthError":
    "Adgangskoden skal være på mindst {{min}} tegn.",
  "settings.permissions": "Tilladelser",
  "settings.noUsers": "Ingen brugere indlæst.",
  "settings.temporaryPassword": "Midlertidig adgangskode",
  "settings.resetPassword": "Nulstil adgangskode",
  "settings.setTemporaryPassword": "Angiv midlertidig adgangskode",
  "settings.temporaryPasswordHelp":
    "Brugeren skal erstatte denne adgangskode efter lokalt login. Send den via en sikker kanal uden for systemet.",
  "settings.passwordChangeRequired": "Skift af adgangskode påkrævet",
  "settings.temporaryPasswordResetTitle": "Angiv en midlertidig adgangskode?",
  "settings.temporaryPasswordResetDescription":
    "Dette tilbagekalder {{name}}s aktive sessioner og kræver, at brugeren vælger en ny adgangskode efter lokalt login.",
  "settings.apiKey": "API-nøgle",
  "settings.existingIndexers": "Eksisterende indeksere",
  "settings.indexerProvider": "Udbyder",
  "settings.indexerInteractiveSearch": "Interaktiv",
  "settings.indexerAutoSearch": "Automatisk",
  "settings.indexerStatus": "Status",
  "settings.indexerDisabledUntil": "Deaktiveret indtil {{time}}",
  "settings.indexerCoolingDownUntil": "Holder pause · genoptages {{time}}",
  "settings.indexerCoolingDownHelp":
    "Indekseren bad Scryer om at sætte farten ned. Søgning genoptages automatisk.",
  "settings.indexerLastError": "Fejl {{time}}",
  "settings.indexerLastSearched": "Søgt {{time}}",
  "settings.indexerNoActivity": "Ingen aktivitet",
  "settings.indexerSyncNow": "Synkroniser nu",
  "settings.indexerUpdate": "Opdater indekser",
  "settings.indexerCreate": "Tilslut en indekser",
  "settings.indexerCreateNew": "Tilslut en indekser",
  "settings.indexerManagedParentHint":
    "Prowlarr-overordnede konfigurationer er kun til administration. Søgetilstande kommer fra synkroniserede underordnede indeksere.",
  "settings.indexerConfirmDiscardTitle":
    "Kassér de aktuelle ændringer i indekseren?",
  "settings.indexerConfirmDiscardDescription":
    "Dine aktuelle ændringer i indekseren går tabt.",
  "settings.indexerFilterPlaceholder": "Filtrer efter udbydertype",
  "settings.noIndexersFound": "Ingen indeksere fundet.",
  "settings.indexerConfig": "Udbyderkonfiguration",
  "settings.indexerDynamicFieldsLoading": "Indlæser felterne for dette valg…",
  "settings.indexerDynamicFieldsError":
    "Kunne ikke indlæse felterne for dette valg: {{error}}",
  "settings.indexerLoginChallengeLoading": "Indlæser loginbilledet…",
  "settings.indexerLoginChallengeImageAlt": "Loginbillede",
  "settings.indexerLoginChallengeError":
    "Kunne ikke indlæse loginbilledet: {{error}}",
  "settings.indexerLoginChallengeRefresh": "Nyt billede",
  "settings.indexerLoginChallengeRefusal.malformed":
    "Pluginnets loginbillede kunne ikke læses.",
  "settings.indexerLoginChallengeRefusal.kindUnsupported":
    "Denne indekser beder om en type loginkontrol, som Scryer ikke kan vise.",
  "settings.indexerLoginChallengeRefusal.imageTypeUnsupported":
    "Loginbilledet er i et format, Scryer ikke viser.",
  "settings.indexerLoginChallengeRefusal.imageTooLarge":
    "Loginbilledet er for stort til at blive vist.",
  "settings.advancedConfig": "Avanceret",
  "settings.managedIndexerBadge": "Administreret",
  "settings.managedByIndexer": "Administreres af {{name}}",
  "settings.managedByParent": "Administreres af overordnet",
  "settings.managesIndexerCount": "Administrerer {{count}} indeksere",
  "settings.managesIndexerCount.one": "Administrerer {{count}} indekser",
  "settings.managedIndexerReadOnly":
    "Administrerede indeksere styres af deres overordnede synkronisering og kan ikke redigeres direkte.",
  "settings.indexerRateLimits": "Hastighedsgrænser",
  "settings.indexerDownloadClient": "Downloadklient",
  "settings.indexerDownloadClientLabel": "Downloadklient for {{name}}",
  "settings.indexerDownloadClientAutomatic": "Automatisk",
  "settings.indexerDownloadClientLoading": "Indlæser downloadklienter…",
  "settings.indexerDownloadClientLoadRetry":
    "Prøv at indlæse downloadklienter igen",
  "settings.indexerDownloadClientCatalogStale":
    "Valgmulighederne for downloadklienter kan være forældede.",
  "settings.indexerDownloadClientSelectionInvalid":
    "Vælg Automatisk eller en downloadklient, der er kompatibel med denne indekser.",
  "settings.indexerDownloadClientNotApplicable": "Ikke relevant",
  "settings.indexerDownloadClientDisabled": "Deaktiveret",
  "settings.indexerDownloadClientDisabledWarning":
    "{{name}} er deaktiveret. Hentninger mislykkes, indtil den aktiveres.",
  "settings.indexerDownloadClientChooseAutomatic": "Vælg Automatisk",
  "settings.indexerDownloadClientInvalidOption": "Ugyldig: {{name}}",
  "settings.indexerDownloadClientInvalidMissing":
    "Den tilknyttede downloadklient mangler. Vælg en gyldig klient eller Automatisk.",
  "settings.indexerDownloadClientInvalidIncompatible":
    "Den tilknyttede downloadklient er ikke kompatibel med denne indekser.",
  "settings.indexerDownloadClientInvalidUnavailable":
    "Den tilknyttede downloadklient er ikke tilgængelig. Vælg en gyldig klient eller Automatisk.",
  "settings.downloadClientDeleteConfirmDescription":
    "Slet {{name}}? Indeksere, der er tilknyttet den, går tilbage til Automatisk.",
  "settings.mfa": "MFA",
  "settings.passkey": "Adgangsnøgle",
  "settings.setUp": "Konfigureret",
  "settings.notSetUp": "Ikke konfigureret",
  "settings.resetMfa": "Nulstil godkendelsesfaktorer",
  "settings.resetMfaConfirm":
    "Nulstil godkendelsesfaktorer for {{name}}? Alle aktive sessioner og registrerede godkendelsesfaktorer tilbagekaldes. Brugeren skal bruge sine primære loginoplysninger igen. Hvis loginpolitikken kræver MFA, skal brugeren tilmelde en ny adgangsnøgle eller godkendelsesapp; ellers lykkes næste login med adgangskode uden tilmelding.",
  "settings.loginEnabled": "Login aktiveret",
  "settings.loginDisabled": "Login deaktiveret",
  "settings.accountOrigin.scryer": "Scryer-konto",
  "settings.accountOrigin.mediaServerLogin":
    "Oprettet ved login med {{provider}}",
  "settings.accountOrigin.mediaServerLoginUnknown":
    "Oprettet ved login via medieserver",
  "settings.linkedMediaServer": "Tilknyttet {{provider}}",
  "settings.enableLogin": "Aktivér login",
  "settings.disableLogin": "Deaktiver login",
  "settings.disableLoginConfirm":
    "Deaktiver login for {{name}}? Loginoplysninger og faktorer bevares, men eksisterende sessioner tilbagekaldes.",
  "settings.rules": "Brugerdefinerede regler",
  "settings.noRulesFound": "Ingen brugerdefinerede regler konfigureret.",
  "settings.trashPacksTitle": "Sprogpakker fra TRaSH Guides",
  "settings.trashPacksHelp":
    "Pakker kun med point, afledt af TRaSH Guides. Vælg en pakke for at anvende dens foruddefinerede sprogpolitik.",
  "settings.trashPackFrenchConflict":
    "»{{name}}« er allerede aktiveret. Deaktiver den, før du aktiverer en anden fransk pakke.",
  "settings.ruleCreate": "Opret regel",
  "settings.ruleCreateNew": "Opret ny regel",
  "settings.ruleCopyAsCustom": "Kopiér som brugerdefineret regel",
  "settings.ruleUpdate": "Opdater regel",
  "settings.ruleApplyTemplate": "Anvend skabelon",
  "settings.ruleConfirmDiscardTitle": "Kassér de aktuelle ændringer i reglen?",
  "settings.ruleConfirmDiscardDescription":
    "Dine aktuelle ændringer i reglen går tabt.",
  "settings.ruleDescription": "Beskrivelse",
  "settings.ruleRegoSource": "Rego-kilde",
  "settings.ruleAppliedFacets": "Anvendte facetter",
  "settings.ruleAppliedFacetsHelp":
    "Lad feltet være tomt for at anvende på alle medietyper.",
  "settings.ruleValidating": "Validerer…",
  "settings.ruleValid": "Reglen er gyldig.",
  "settings.ruleValidationRequired": "Navn og Rego-kilde er påkrævet.",
  "settings.ruleLibrary": "Regelbibliotek",
  "settings.ruleLibraryDescription":
    "Færdige regler, du kan tilføje med ét klik. Vælg en skabelon for at udfylde editoren.",
  "settings.ruleLibraryAll": "Alle",
  "settings.scoringNavRules": "Regler",
  "settings.scoringNavCommunity": "Fællesskab",
  "settings.communityRulePacks": "Tilgængelige regelpakker",
  "settings.communityRulePacksAllInstalled":
    "Alle regelpakker fra fællesskabet er allerede installeret.",
  "settings.rulePackAuthor": "Forfatter",
  "settings.rulePackInstall": "Installer",
  "settings.rulePackInstalling": "Installerer…",
  "settings.rulePackTagFilter": "Mærkefilter",
  "settings.rulePackTagFilterAll": "Alle titler",
  "settings.ruleLibraryCommunityEmpty":
    "Ingen regelpakker fra fællesskabet tilgængelige. Opdater pluginregistret for at se efter nye pakker.",
  "settings.arrImportAction": "Importer fra Arr",
  "settings.ruleAiPrompt": "AI-prompt",
  "settings.ruleAiPromptTitle": "Opret en regel med AI",
  "settings.ruleAiPromptDescription":
    "Beskriv det resultat, du ønsker, og kopiér derefter prompten ind i en AI-assistent.",
  "settings.ruleAiPromptOutcome": "Ønsket resultat",
  "settings.ruleAiPromptOutcomePlaceholder":
    "For eksempel: Giv 100 point til udgivelser med japansk lyd.",
  "settings.ruleAiPromptCopy": "Kopiér prompt",
  "settings.ruleAiPromptCopied": "Kopieret",
  "settings.arrImportTitle": "Importer brugerdefinerede formater fra Arr",
  "settings.arrImportSource": "Kildeprogram",
  "settings.arrImportJson": "JSON med brugerdefinerede formater",
  "settings.arrImportJsonPlaceholder":
    "Indsæt ét brugerdefineret format eller en liste af brugerdefinerede formater.",
  "settings.arrImportReviewAction": "Gennemgå formater",
  "settings.arrImportReview":
    "{{count}} brugerdefinerede formater klar til oversættelse",
  "settings.arrImportReview.one":
    "{{count}} brugerdefineret format klar til oversættelse",
  "settings.arrImportNoFormats":
    "Der blev ikke fundet nogen gyldige brugerdefinerede formater i denne JSON.",
  "settings.arrImportInvalidJson":
    "Indsæt gyldig JSON eksporteret fra Sonarr eller Radarr.",
  "settings.arrImportRefusalTooLarge": "Indsæt højst {{maxBytes}} bytes JSON.",
  "settings.arrImportRefusalEmpty": "Indsæt mindst ét brugerdefineret format.",
  "settings.arrImportRefusalTooMany":
    "Indsæt højst {{maxFormats}} brugerdefinerede formater ad gangen.",
  "settings.arrImportReviewFailed":
    "Kunne ikke gennemgå disse brugerdefinerede formater.",
  "settings.arrImportScore": "Point",
  "settings.arrImportScoreRequired":
    "Angiv et heltal som point for {{name}}, før du oversætter.",
  "settings.arrImportSuggestedScore": "Foreslåede point: {{score}}.",
  "settings.arrImportUseSuggestion": "Brug forslag",
  "settings.arrImportScoreReasonExported":
    "Bruger de point, der følger med eksporten.",
  "settings.arrImportScoreReasonDefault":
    "Bruger eksportens standardpoint; andre profilvalg er tilgængelige nedenfor.",
  "settings.arrImportScoreReasonPreference":
    "Formatnavnet udtrykker en præference.",
  "settings.arrImportScoreReasonPenalty": "Formatnavnet angiver noget uønsket.",
  "settings.arrImportScoreReasonExtras":
    "Formatet ser ud til at angive ekstramateriale eller prøver.",
  "settings.arrImportAmbiguousScore":
    "Dette format har mere end ét forslag til point. Vælg de point, du vil anvende.",
  "settings.arrImportTranslate": "Oversæt til Rego",
  "settings.arrImportTranslationFailed":
    "Oversættelsen mislykkedes. Din indsatte JSON er stadig tilgængelig til gennemgang eller et nyt forsøg.",
  "settings.arrImportResultSummary":
    "{{translated}} oversat; {{disabled}} deaktiveret til manuel reparation.",
  "settings.arrImportDraftName":
    "Importerede brugerdefinerede formater fra Arr",
  "settings.arrImportDraftDescription":
    "Importeret fra JSON med brugerdefinerede formater fra Arr.",
  "settings.arrImportDiagnostics": "Oversættelsesnoter",
  "settings.arrImportApply": "Brug importeret kladde",
  "settings.arrImportDialogDescription":
    "Importer brugerdefinerede formater fra Sonarr eller Radarr som pointregler.",
  "settings.arrImportTabConnect": "Tilslut",
  "settings.arrImportTabPaste": "Indsæt JSON",
  "settings.arrImportBaseUrl": "Basis-URL",
  "settings.arrImportApiKey": "API-nøgle",
  "settings.arrImportStart": "Start import",
  "settings.arrImportStartAnother": "Importer igen",
  "settings.arrImportRunning": "Importerer brugerdefinerede formater…",
  "settings.arrImportRunFailed":
    "Importen stoppede, før den kunne gemme nogen regler.",
  "settings.arrImportCounts":
    "Brugerdefinerede formater: {{total}} ({{saved}} gemt, {{review}} til gennemgang, {{skipped}} sprunget over, {{failed}} mislykkedes)",
  "settings.arrImportStateSaved": "Gemt, deaktiveret",
  "settings.arrImportStateNeedsReview": "Gemt, deaktiveret, kræver gennemgang",
  "settings.arrImportStateSavedFailedTranslation": "Gemt uden oversættelse",
  "settings.arrImportStateSkipped": "Findes allerede, sprunget over",
  "settings.arrImportStatePending": "Venter",
  "settings.arrImportStateFailed": "Ikke importeret",
  "settings.arrImportUnmatchedProfiles":
    "Kvalitetsprofiler uden en Scryer-profil med samme navn: {{names}}",
  "settings.arrImportDuplicateProfiles":
    "Kvalitetsprofilnavne, som kilden gentager med forskellige point: {{names}}",
  "settings.arrImportDiagnosticAt": "{{message}} ({{location}})",
  "settings.maintainerrImportAction": "Migrer fra Maintainerr",
  "settings.maintainerrImportTitle": "Migrer fra Maintainerr",
  "settings.maintainerrImportDescription":
    "Scryer læser regelgrupperne fra en kørende Maintainerr og gemmer hver af dem som en livscyklusregel.",
  "settings.maintainerrImportBaseUrl": "Maintainerr-URL",
  "settings.maintainerrImportStart": "Start import",
  "settings.maintainerrImportStartAnother": "Importer igen",
  "settings.maintainerrImportRunning": "Importerer regelgrupper…",
  "settings.maintainerrImportRunningCount":
    "Importerer regelgrupper… {{done}} af {{total}}",
  "settings.maintainerrImportRunFailed":
    "Importen stoppede, før alle regelgrupper var gemt.",
  "settings.maintainerrImportCounts":
    "Regelgrupper: {{total}} ({{saved}} gemt, {{untranslated}} gemt uoversat, {{skipped}} sprunget over, {{failed}} ikke importeret)",
  "settings.maintainerrImportStateSaved": "Gemt, deaktiveret",
  "settings.maintainerrImportStateSavedFailedTranslation":
    "Gemt uoversat, deaktiveret",
  "settings.maintainerrImportStateSkipped": "Findes allerede, sprunget over",
  "settings.maintainerrImportStatePending": "Venter",
  "settings.maintainerrImportStateFailed": "Ikke importeret",
  "settings.maintainerrImportSeverityError": "Ikke oversat",
  "settings.maintainerrImportSeverityWarning": "Kontrollér",
  "settings.maintainerrImportDiagnostic": "{{severity}}: {{message}}",
  "settings.maintainerrImportDiagnosticAtRule":
    "{{severity}}: {{message}} (regel {{rule}})",
  "settings.maintainerrImportCode.groupInvalid":
    "Gruppens regler kan, som Maintainerr kombinerer dem, aldrig give et match.",
  "settings.maintainerrImportCode.groupRulesDisabled":
    "Gruppen bruger ikke regler.",
  "settings.maintainerrImportCode.groupRulesEmpty": "Gruppen har ingen regler.",
  "settings.maintainerrImportCode.groupRulesTooMany":
    "Gruppen har flere regler, end én livscyklusregel kan rumme.",
  "settings.maintainerrImportCode.groupMediaTypeUnsupported":
    "Gruppens medietype er ikke en, Scryer handler på.",
  "settings.maintainerrImportCode.ruleInvalid": "En regel er misdannet.",
  "settings.maintainerrImportCode.ruleSecondValueMissing":
    "En regel sammenligner med en anden egenskab, som mangler.",
  "settings.maintainerrImportCode.ruleUsernameMissing":
    "En regel pr. bruger angiver ingen bruger.",
  "settings.maintainerrImportCode.applicationUnknown":
    "En regel læser et program, Maintainerr ikke angiver – som regel et, den ikke er forbundet til.",
  "settings.maintainerrImportCode.propertyUnknown":
    "En regel læser en egenskab, Maintainerr ikke angiver.",
  "settings.maintainerrImportCode.propertyUnmapped":
    "En regel læser en egenskab, som Scryer ikke har et tilsvarende faktum for.",
  "settings.maintainerrImportCode.propertyCollectionUnsupported":
    "En regel læser samlinger, playlister eller etiketter fra medieserveren.",
  "settings.maintainerrImportCode.propertyLevelUnsupported":
    "En regel læser en egenskab, som Scryer kun har for en anden medietype.",
  "settings.maintainerrImportCode.comparatorUnsupported":
    "En regels sammenligning kan ikke udtrykkes præcist i Scryer.",
  "settings.maintainerrImportCode.comparatorDateEqualityUnsupported":
    "En regel sammenligner datoer for lighed, hvilket afhænger af Maintainerrs tidszone.",
  "settings.maintainerrImportCode.comparatorPartialListWidens":
    "En regel læser en liste, som Scryer kun har en del af, på en måde, der kan matche titler, Maintainerr ikke ville matche.",
  "settings.maintainerrImportCode.comparatorAbsenceWidens":
    "En regel matcher, at en værdi mangler, og den kan mangle i Scryer, hvor Maintainerr har den.",
  "settings.maintainerrImportCode.comparatorDateDriftWidens":
    "En regel sammenligner en dato, som Scryer kan registrere anderledes end Maintainerr, i en retning, der kan matche titler, Maintainerr ikke ville matche.",
  "settings.maintainerrImportCode.usernameUnknownWidens":
    "En regel angiver en bruger, som ingen Scryer-bruger hedder, og den ville matche alle titler uden afspilninger fra vedkommende.",
  "settings.maintainerrImportCode.scopeAllLibraries":
    "Gruppen gælder ét medieserverbibliotek i Maintainerr; den importerede regel gælder alle Scryer-biblioteker.",
  "settings.maintainerrImportCode.customValueInvalid":
    "En regels værdi kan ikke læses, som Maintainerr læser den.",
  "settings.maintainerrImportCode.actionMissing": "Gruppen har ingen handling.",
  "settings.maintainerrImportCode.actionUnsupported":
    "Gruppens handling har ingen tilsvarende handling i Scryer for dens medietype.",
  "settings.maintainerrImportCode.qualityProfileUnresolved":
    "Gruppens kvalitetsprofil er ikke en, Sonarr eller Radarr angiver.",
  "settings.maintainerrImportCode.qualityProfileNotInScryer":
    "Ingen kvalitetsprofil i Scryer har navnet på gruppens kvalitetsprofil.",
  "settings.maintainerrImportCode.sourceTooLarge":
    "Den oversatte regel er større, end en livscyklusregel må være.",
  "settings.maintainerrImportCode.sourceInvalid":
    "Den oversatte regel bestod ikke valideringen af livscyklusregler.",
  "settings.maintainerrImportCode.usernameUnknown":
    "En regel angiver en bruger, som ingen Scryer-bruger hedder, så den matcher intet for den bruger.",
  "settings.maintainerrImportCode.factApproximate":
    "En regel læser et faktum i Scryer, der afviger lidt fra Maintainerrs.",
  "settings.maintainerrImportCode.actionApproximate":
    "Gruppens handling svarer til handlinger i Scryer, der afviger lidt fra Maintainerrs.",
  "settings.arrImportDiagnosticAtCondition":
    "{{message}} (betingelse {{number}})",
  "settings.refTitle": "Reference for inputkontekst",
  "settings.refSubtitle":
    "Klik for at udvide den fulde reference for alle felter, der er tilgængelige for dine Rego-regler.",
  "settings.refIntro":
    "Hver regel modtager et inputobjekt med fem dokumenter på øverste niveau. Din Rego-kode tilgår dem via input.release, input.profile, input.context, input.builtin_score og input.file. input.file er null, når et indekserresultat vurderes, og udfyldes, når selve filen er analyseret: ved importkontrollen efter download, og når en fil, der allerede er i biblioteket, vurderes igen.",
  "settings.refColField": "Felt",
  "settings.refColType": "Type",
  "settings.refColDescription": "Beskrivelse",
  "settings.refColFunction": "Funktion",
  "settings.refColReturns": "Returnerer",
  "settings.refSectionRelease": "— Fortolkede udgivelsesmetadata",
  "settings.refReleaseRawTitle":
    "Den oprindelige, ufortolkede udgivelsestitel fra indekseren",
  "settings.refReleaseQuality":
    "Registreret kvalitetsniveau med små bogstaver (f.eks. 2160p, 1080p, 720p)",
  "settings.refReleaseSource":
    "Mediekilde som fortolket fra navnet (f.eks. WEB-DL, WEBRip, BluRay, HDTV). scryer.normalize_source giver formen med store bogstaver (WEBDL, WEBRIP, BLURAY)",
  "settings.refReleaseVideoCodec": "Videocodec (f.eks. H.265, H.264, AV1)",
  "settings.refReleaseAudio":
    "Primært lydcodec (f.eks. DDP, AAC, TRUEHD, DTSMA)",
  "settings.refReleaseAudioCodecs": "Alle registrerede lydcodecs som en liste",
  "settings.refReleaseNormalizedTokens":
    "Ordnede, normaliserede tokens fra udgivelsesfortolkeren",
  "settings.refReleaseAudioChannels":
    "Lydkanalkonfiguration (f.eks. 5.1, 7.1, 2.0)",
  "settings.refReleaseLangsAudio":
    "ISO 639-3-koder for lydsprog (f.eks. eng, jpn). Omfatter de sprog, indekserens opslag rapporterede, fastfrosset da udgivelsen blev hentet, og sprog, Scryer udleder: en dual-audio- eller MULTi-markør tilføjer titlens originalsprog (og eng, når intet sprog er nævnt), og en umærket udgivelse tilføjer originalsproget, når profilen kræver lydsprog. Filer, der blev scannet ind, overtaget eller importeret, før øjebliksbilleder af opslag blev gemt, bidrager kun med det, navnet og filen viser",
  "settings.refReleaseIndexerLanguages":
    "ISO 639-3-koder for lydsprog, som indekserens opslag selv rapporterede, fastfrosset da udgivelsen blev hentet. Udledes aldrig fra navnet eller titlen; tom, når indekseren intet sagde",
  "settings.refReleaseLangsSub": "ISO 639-3-koder for undertekstsprog",
  "settings.refReleaseIsDualAudio":
    "true, når udgivelsesnavnet har en dual-audio-markør",
  "settings.refReleaseIsAtmos": "true, når der er Dolby Atmos-lyd",
  "settings.refReleaseIsDV": "true, når der registreres Dolby Vision-metadata",
  "settings.refReleaseHasHdrFallback":
    "true, når udgivelsesfortolkeren registrerer et HDR-reservelag",
  "settings.refReleaseDetectedHdr": "true, når HDR registreres (ikke DV)",
  "settings.refReleaseIsRemux": "true for fuld remux (ingen transkodning)",
  "settings.refReleaseIsBdDisk": "true for Blu-ray-disk som kilde",
  "settings.refReleaseStereoscopy":
    "Præsentation, som udgivelsesnavnet angiver; null betyder ukendt",
  "settings.refSectionStereoscopy": "— Stereoskopisk præsentation",
  "settings.refStereoPresentation":
    "two_d, three_d eller mixed_2d_3d; det er påstande i navnet, ikke verificerede egenskaber ved strømmen",
  "settings.refStereoLayout":
    "side_by_side, top_bottom, frame_sequential, row_interleaved, column_interleaved, checkerboard eller anaglyph; null, når den ikke er angivet, er modstridende eller blandet",
  "settings.refStereoSampling":
    "half eller full for side-by-side eller top/bottom; null, når ukendt",
  "settings.refStereoEncoding":
    "mvc, når det udtrykkeligt bekræftes af en 3D-markør; null, når ukendt",
  "settings.refReleaseStereoscopyTokens":
    "Kanoniske stereotokens: stereo:two_d, stereo:three_d, stereo:mixed_2d_3d, stereo:has_3d, stereo:layout:<layout>, stereo:sampling:half/full, stereo:encoding:mvc og stereo:<field>_conflict. Tom betyder ukendt. Rå normalized_tokens bevarer deres oprindelige betydning.",
  "settings.refReleaseRevision":
    "Numerisk udgivelsesrevision: 0 for original, 1 for PROPER/REPACK/RERIP, 2 for REPACK2 og så videre",
  "settings.refReleaseIsProper": "true, når udgivelsen er mærket som Proper",
  "settings.refReleaseIsRepack": "true, når udgivelsen er mærket som Repack",
  "settings.refReleaseIsAiEnhanced":
    "true, når fortolkeren registrerede en markør for AI-forbedret kodning",
  "settings.refReleaseIsHardcodedSubs":
    "true, når der registreres indbrændte undertekster i udgivelsesnavnet",
  "settings.refReleaseIsPasswordProtected":
    "true, når indekserens opslag markerede udgivelsen som adgangskodebeskyttet. Et faktum fra indekserens opslag, fastfrosset da udgivelsen blev hentet; null, når indekseren intet sagde, og null for filer, der blev scannet ind, overtaget eller importeret, før øjebliksbilleder af opslag blev gemt",
  "settings.refReleaseIsHdr10Plus":
    "true, når HDR10+ registreres ud fra udgivelsens metadata",
  "settings.refReleaseIsHlg":
    "true, når HLG registreres ud fra udgivelsens metadata",
  "settings.refReleaseIs10Bit":
    "true, når 10-bit video registreres ud fra udgivelsens metadata",
  "settings.refReleaseIsUncensored":
    "true, når udgivelsen er mærket som ucensureret",
  "settings.refReleaseIsDubsOnly":
    "true, når udgivelsen er mærket som kun eftersynkroniseret",
  "settings.refReleaseHasReleaseGroup":
    "true, når en ikke-tom udgivelsesgruppe blev fortolket",
  "settings.refReleaseIsObfuscated": "true, når udgivelsesnavnet ser sløret ud",
  "settings.refReleaseIsRetagged":
    "true, når udgivelsesnavnet ser genmærket eller genudgivet ud",
  "settings.refReleaseStreamingService":
    "Registreret streamingtjenestemærke, hvis det findes",
  "settings.refReleaseEdition":
    "Udgavemærke som extended, IMAX eller criterion",
  "settings.refReleaseAnimeVersion":
    "Animeversionsnummer som v2 eller v3, når det findes",
  "settings.refReleaseEpisodeReleaseType":
    "Afsnitsindpakning som single_episode, multi_episode, season_pack eller unknown",
  "settings.refReleaseIsSeasonPack":
    "true, når udgivelsen ser ud til at indeholde en hel eller delvis sæsonpakke",
  "settings.refReleaseIsMultiEpisode":
    "true, når udgivelsen ser ud til at indeholde flere afsnit",
  "settings.refReleaseGroup": "Udgivelsesgruppe eller uploaderens navn",
  "settings.refReleaseYear": "Udgivelsesår",
  "settings.refReleaseParseConf":
    "Sikkerhedsscore for fortolkningen (0.0 til 1.0)",
  "settings.refReleaseSizeBytes":
    "Filstørrelse i bytes (brug scryer.size_gib() til at konvertere)",
  "settings.refReleaseAgeDays":
    "Hele dage fra indekserens udgivelsestidspunkt til det tidspunkt, udgivelsen blev hentet. Et faktum fra indekserens opslag, fastfrosset ved hentningen: alderen ved hentning, som ikke ændres bagefter. En udgivelse, der endnu ikke er hentet, får sin alder beregnet nu. null, når udgivelsestidspunktet er ukendt, og null for filer, der blev scannet ind, overtaget eller importeret, før øjebliksbilleder af opslag blev gemt",
  "settings.refReleaseThumbsUp":
    "Indekserens tommel op-stemmer. Et faktum fra indekserens opslag, fastfrosset da udgivelsen blev hentet; null, når indekseren ikke rapporterede stemmer, og null for filer, der blev scannet ind, overtaget eller importeret, før øjebliksbilleder af opslag blev gemt",
  "settings.refReleaseThumbsDown":
    "Indekserens tommel ned-stemmer. Et faktum fra indekserens opslag, fastfrosset da udgivelsen blev hentet; null, når indekseren ikke rapporterede stemmer, og null for filer, der blev scannet ind, overtaget eller importeret, før øjebliksbilleder af opslag blev gemt",
  "settings.refReleaseExtra":
    "Indekserspecifikke opslagsattributter (enkeltværdier og lister af værdier), der kan læses som input.release.extra.<key>. Fakta fra indekserens opslag, fastfrosset da udgivelsen blev hentet; et tomt objekt for filer, der blev scannet ind, overtaget eller importeret, før øjebliksbilleder af opslag blev gemt, så hvert opslag i input.release.extra.<key> er undefined (ikke null), og en sammenligning som == null matcher ikke",
  "settings.refReleaseProtocol":
    "Downloadprotokol: usenet, torrent eller http; null, når ukendt. Fastfrosset fra opslaget til import og senere ny vurdering. Historiske filer forbliver ukendte, medmindre deres opslag bevarede protokolmetadata.",
  "settings.ruleTestListingProtocol": "Downloadprotokol",
  "settings.ruleTestModeLabel": "Hvad der skal testes",
  "settings.ruleTestModeRelease": "Udgivelsesnavn",
  "settings.ruleTestModeStoredFile": "Test en gemt fil",
  "settings.ruleTestStoredFile": "Gemt fil",
  "settings.ruleTestStoredFileHelp":
    "Vurderes med filens egen størrelse og de fakta fra indekserens opslag, der blev fastfrosset, da den blev hentet.",
  "settings.ruleTestStoredFileSelectTitle": "Vælg først en titel i biblioteket",
  "settings.ruleTestStoredFileLoading": "Indlæser filer…",
  "settings.ruleTestStoredFilePlaceholder": "Vælg en fil",
  "settings.ruleTestStoredFileNone":
    "Ingen filer for denne titel eller dette afsnit",
  "settings.ruleTestStoredFileFilter": "Filtrer filer",
  "settings.ruleTestStoredFileLoadFailed": "Kunne ikke indlæse titlens filer.",
  "settings.ruleTestListingFacts": "Fakta fra opslag",
  "settings.ruleTestListingFactsHelp":
    "Valgfrie fakta fra indekserens opslag. Alt, der efterlades tomt, er ukendt (null) for reglerne. Udgivelsens alder beregnes fra dens udgivelsestidspunkt til nu.",
  "settings.ruleTestListingPublishedAt": "Udgivet",
  "settings.ruleTestListingPublishedAtPlaceholder":
    "2024-01-31, 2024-01-31T12:00:00Z eller Wed, 31 Jan 2024 12:00:00 +0000",
  "settings.ruleTestListingThumbsUp": "Tommel op",
  "settings.ruleTestListingThumbsDown": "Tommel ned",
  "settings.ruleTestListingPasswordProtected": "Adgangskodebeskyttet",
  "settings.ruleTestListingUnknown": "Ukendt",
  "settings.ruleTestListingYes": "Ja",
  "settings.ruleTestListingNo": "Nej",
  "settings.ruleTestListingIndexerLanguages":
    "Indekserens sprog (kommasepareret)",
  "settings.ruleTestListingExtra": "Ekstra attributter (JSON-objekt)",
  "settings.ruleTestListingPublishedAtInvalid":
    "»Udgivet« skal være en dato (2024-01-31), et RFC 3339-tidspunkt med sekunder og zone (2024-01-31T12:00:00Z) eller en RFC 2822-dato (Wed, 31 Jan 2024 12:00:00 +0000).",
  "settings.ruleTestListingVotesInvalid":
    "Stemmer skal være hele tal på nul eller derover.",
  "settings.ruleTestListingExtraInvalid":
    "Ekstra attributter skal være et JSON-objekt.",
  "settings.ruleTestResultRelease": "Vurderet udgivelse",
  "settings.ruleTestResultListingUnknown":
    "Fakta fra opslag ukendte: denne fil blev scannet ind, overtaget eller importeret, før øjebliksbilleder af opslag blev gemt, så alle fakta fra opslaget er null for reglerne.",
  "settings.ruleTestResultAgeDays": "Alder (dage)",
  "settings.ruleTestResultAgeAtGrab": "{{days}} ved hentning",
  "settings.ruleTestResultCapturedAt": "Registreret",
  "settings.refSectionProfile": "— Konfiguration af aktiv kvalitetsprofil",
  "settings.refProfileId": "Profilens unikke id",
  "settings.refProfileName": "Profilens visningsnavn",
  "settings.refProfileMain":
    "Om dette er titlens primære kvalitetsprofil; false for en tilføjet kvalitetsprofil",
  "settings.refProfileQualityTiers":
    "Ordnet liste over acceptable kvalitetsniveauer",
  "settings.refProfileArchivalQuality":
    "Højeste kvalitetsniveau, der regnes for arkivkvalitet",
  "settings.refProfileAllowUnknown": "Om ukendte kvaliteter accepteres",
  "settings.refProfileSourceAllow":
    "Tilladte kilder (tom betyder alle tilladt)",
  "settings.refProfileSourceBlock": "Blokerede kilder",
  "settings.refProfileVCodecAllow":
    "Tilladte videocodecs (tom betyder alle tilladt)",
  "settings.refProfileVCodecBlock": "Blokerede videocodecs",
  "settings.refProfileACodecAllow":
    "Tilladte lydcodecs (tom betyder alle tilladt)",
  "settings.refProfileACodecBlock": "Blokerede lydcodecs",
  "settings.refProfileAtmosPreferred":
    "Profilen foretrækker Dolby Atmos, når det er tilgængeligt",
  "settings.refProfileDVAllowed": "Dolby Vision-udgivelser accepteres",
  "settings.refProfileHdrAllowed": "HDR-udgivelser accepteres",
  "settings.refProfilePreferRemux":
    "Profilen foretrækker fulde remux-udgivelser",
  "settings.refProfileAllowBdDisk": "Blu-ray-disk som kilde accepteres",
  "settings.refProfileAllowUpgrades":
    "Opgradering af eksisterende filer er tilladt",
  "settings.refProfilePreferDualAudio":
    "Profilen foretrækker dual-audio-udgivelser",
  "settings.refProfileRequiredLangs":
    "Obligatoriske lydsprog (ISO 639-3-koder)",
  "settings.refProfileScoringPersona":
    "Fastlagt persona: balanced, audiophile, efficient eller compatible",
  "settings.refProfileScoringOverrides":
    "Udtrykkelige profilvalg; null lader personaens standard være uændret",
  "settings.refSectionScoringOverrides": "— Tilsidesættelser af point",
  "settings.refOverrideX265":
    "Tillad HEVC under 4K; null arver personaens standard",
  "settings.refOverrideDolbyVision":
    "Afvis Dolby Vision uden reservelag; null arver personaens standard",
  "settings.refOverrideCompact":
    "Foretræk kompakte kodninger; null arver personaens standard",
  "settings.refOverrideLossless":
    "Foretræk tabsfri lyd; null arver personaens standard",
  "settings.refOverrideUpscaled":
    "Straf opskalerede udgivelser; null arver personaens standard",
  "settings.refCtxCoverageTotalRuntime":
    "Samlet spilletid i minutter for det, udgivelsen dækker, når den kendes",
  "settings.refCtxCoverageMemberRuntime":
    "Ét dækket medlems spilletid i minutter, når den kendes",
  "settings.refCtxCoverageMemberCount":
    "Antal dækkede medlemmer, når det kendes",
  "settings.refSectionContext": "— Titel- og søgekontekst",
  "settings.refCtxTitleId":
    "Internt Scryer-titel-id, når en konkret titel allerede kendes",
  "settings.refCtxLibraryName":
    "Fastlagt biblioteksnavn, når evalueringen er afgrænset til et bestemt bibliotek",
  "settings.refCtxMediaType":
    "Den mediefacet, der evalueres, typisk movie, series eller anime",
  "settings.refCtxCategory":
    "Kategorihint, der bruges til point og regelevaluering",
  "settings.refCtxOriginalLanguage":
    "Normaliseret originalsprog for titlen, når metadata angiver et",
  "settings.refCtxOriginalCountry":
    "Normaliseret oprindelsesland for titlen, når metadata angiver et",
  "settings.refCtxInferredOriginalAudioLanguage":
    "Normaliseret originalt lydsprog, udledt for umærkede udgivelser",
  "settings.refCtxTags":
    "Brugerdefinerede mærker på titlen med små bogstaver fra mærkeregistret, som en administrator vedligeholder under Indstillinger; reserverede scryer:-indstillingsposter er udeladt",
  "settings.refCtxHasExisting":
    "true, når en fil allerede udfylder denne plads. Angives kun ved importkontrollen efter download; altid false, når et indekserresultat vurderes",
  "settings.refCtxExistingScore":
    "Fulde point for den fil, der allerede er på pladsen, inklusive regler. Angives kun ved importkontrollen efter download; ellers null",
  "settings.refCtxSearchMode":
    "Hvor pointene bruges: canonical (søgning, hentning og vurdering af biblioteket) eller post_download (importkontrollen af den hentede fil)",
  "settings.refCtxRuntimeMin":
    "Spilletid i minutter for det, der vurderes; lagt sammen på tværs af afsnit for en udgivelse med flere afsnit eller en hel sæson",
  "settings.refCtxIsAnime": "true, når titlen er kategoriseret som anime",
  "settings.refCtxIsFiller": "true, når afsnittet er markeret som fyldafsnit",
  "settings.refSectionBuiltinScore":
    "— Resultater fra den indbyggede pointmotor",
  "settings.refBuiltinTotal":
    "Samlede point fra den indbyggede pointmotor. Når der findes grundlinjeregler, ser senere regler grundlinjens subtotal her i stedet, og en grundlinjeregel ser selv 0",
  "settings.refBuiltinBlocked":
    "true, når indbyggede regler blokerede denne udgivelse",
  "settings.refBuiltinCodes":
    "Liste over anvendte pointkoder (f.eks. quality_resolution_1080p). Når der findes grundlinjeregler, er deres koder medtaget",
  "settings.refSectionFile":
    "— Metadata for analyseret fil (null, når et indekserresultat vurderes)",
  "settings.refFileVideoCodec": "Verificeret videocodec fra medieanalysen",
  "settings.refFileVideoWidth": "Verificeret videobredde i pixels",
  "settings.refFileVideoHeight": "Verificeret videohøjde i pixels",
  "settings.refFileVideoBitrateKbps": "Verificeret videobitrate i kbps",
  "settings.refFileVideoBitDepth": "Verificeret videobitdybde",
  "settings.refFileVideoHdrFormat":
    "Verificeret HDR-format som Dolby Vision, HDR10, HDR10+ eller HLG",
  "settings.refFileDoviProfile": "Dolby Vision-profilnummer, når det findes",
  "settings.refFileDoviBlCompatId":
    "Dolby Vision-id for baselagskompatibilitet, når det findes",
  "settings.refFileVideoFrameRate":
    "Verificeret billedfrekvens som tekst fra medieanalysen",
  "settings.refFileVideoProfile":
    "Verificeret codecprofil som Main 10 eller High",
  "settings.refFileAudioCodec": "Primært verificeret lydcodec",
  "settings.refFileAudioProfile":
    "Primær verificeret lydprofil eller udvidelsesetiket, f.eks. LC, Dolby TrueHD + Dolby Atmos eller DTS-HD MA + DTS:X IMAX",
  "settings.refFileAudioChannels": "Primært verificeret antal lydkanaler",
  "settings.refFileAudioBitrateKbps": "Primær verificeret lydbitrate i kbps",
  "settings.refFileAudioLanguages":
    "Alle registrerede lydsprog fra selve filen",
  "settings.refFileAudioStreams":
    "Detaljer pr. lydstrøm; se input.file.audio_streams[] nedenfor",
  "settings.refFileSubtitleLanguages":
    "Alle registrerede undertekstsprog fra selve filen",
  "settings.refFileSubtitleCodecs":
    "Alle registrerede undertekstcodecs fra selve filen",
  "settings.refFileSubtitleStreams":
    "Detaljer pr. undertekststrøm; se input.file.subtitle_streams[] nedenfor",
  "settings.refFileHasMultiAudio":
    "true, når der er flere lydstrømme i selve filen",
  "settings.refFileDurationSeconds": "Verificeret spilletid i sekunder",
  "settings.refFileNumChapters":
    "Verificeret antal kapitler, når containeren viser kapitler",
  "settings.refFileContainerFormat":
    "Verificeret containerformat som matroska eller mp4",
  "settings.refSectionAudioStreams": "— Indlejrede lydstrømsposter",
  "settings.refAudioStreamCodec": "Lydcodec pr. strøm",
  "settings.refAudioStreamProfile":
    "Verificeret lydprofil eller udvidelsesetiket pr. strøm",
  "settings.refAudioStreamChannels": "Antal kanaler pr. strøm",
  "settings.refAudioStreamLanguage": "Sprogkode pr. strøm",
  "settings.refAudioStreamName": "Lydsporets titel pr. strøm, hvis tilgængelig",
  "settings.refAudioStreamBitrateKbps": "Bitrate pr. strøm i kbps",
  "settings.refSectionSubtitleStreams": "— Indlejrede undertekststrømsposter",
  "settings.refSubtitleStreamCodec": "Undertekstcodec pr. strøm",
  "settings.refSubtitleStreamLanguage": "Sprogkode pr. strøm",
  "settings.refSubtitleStreamName":
    "Undertekstsporets titel pr. strøm, hvis tilgængelig",
  "settings.refSubtitleStreamForced":
    "true, når undertekststrømmen er markeret som tvungen",
  "settings.refSubtitleStreamDefault":
    "true, når undertekststrømmen er markeret som standard",
  "settings.refSectionBuiltins": "Brugerdefinerede Scryer-funktioner",
  "settings.refBuiltinsIntro":
    "Disse hjælpefunktioner er tilgængelige i dine Rego-regler ud over de grundlæggende indbyggede Rego-funktioner, regex og time. Andre grupper af indbyggede OPA-funktioner, f.eks. encoding, glob, semver, net og http, er ikke tilgængelige.",
  "settings.refFnBlockScore":
    "Returnerer -10000 som en straf, andre point kan opveje",
  "settings.refFnSizeGib":
    "Konverterer bytes til GiB (f.eks. scryer.size_gib(input.release.size_bytes) > 50)",
  "settings.refFnLangMatches":
    'Matcher ISO 639-3-koder med aliasser (f.eks. er scryer.lang_matches("jpn", "ja") true)',
  "settings.refFnNormalizeSource":
    'Normaliserer kildenavne (f.eks. bliver "webdl" til "WEB-DL")',
  "settings.refFnNormalizeCodec":
    'Normaliserer codecnavne (f.eks. bliver "h264" til "H.264")',
  "settings.refSectionSandbox": "Sandkasse og begrænsninger",
  "settings.refSandboxIntro":
    "Alle brugerregler kører i en Rego-evaluator i en sandkasse med følgende begrænsninger:",
  "settings.refSandboxNoIO":
    "Ingen adgang til netværk eller filsystem – regler kan ikke foretage HTTP-anmodninger, læse filer eller udføre nogen I/O. Standardfunktioner i OPA som http.send er ikke tilgængelige.",
  "settings.refSandboxPkgIsolation":
    "Pakkeisolation – hver regel placeres automatisk i sin egen pakke og kan ikke ændre en anden regel. En regel, der ikke er en grundlinjeregel, kan læse en anden regels output via data.scryer.rules.user.<id>.",
  "settings.refSandboxReadOnly":
    "Skrivebeskyttet input – regler kan kun læse inputdokumentet. De kan ikke ændre programmets tilstand eller gemme data mellem evalueringer.",
  "settings.refSandboxOutputRestricted":
    "Output begrænset til score_entry – kun score_entry-tabellen udtrækkes fra hver regel. Alle andre definitioner eller tildelinger ignoreres.",
  "settings.refSandboxIntegerOnly":
    "Kun heltal som pointændringer – værdier i score_entry skal være heltal inden for i32-området. Kommatal afvises under valideringen (brug round() eller ceil() til at konvertere).",
  "settings.refSandboxValidation":
    "Validering før gemning – regler kompileres og testkøres mod syntetisk input, før de kan gemmes. Ugyldige regler afvises.",
  "settings.refSandboxErrorIsolation":
    "Fejlisolation – hvis én regel fejler under kørsel, fortsætter alle andre regler med at blive evalueret normalt. Under vurderingen logges fejlen, og reglen bidrager med 0. Ved importkontrollen efter download sætter en fejl i din regel importen i bero til gennemgang.",
  "settings.refSectionOutput": "Format for regeloutput",
  "settings.refOutputIntro":
    "Regler skal definere en score_entry-regel, der returnerer en tabel med strengnøgler (pointkoder) og heltalsværdier (pointændringer). Positive værdier løfter udgivelsen, negative værdier straffer den, og scryer.block_score() bidrager med en straf på -10000, der kan opvejes. Berettigelse afgøres efter alle bidrag; obligatoriske profilkrav blokerer fortsat. Filbaserede regler gør naturligt intet før download, fordi input.file er null indtil evalueringen efter download.",
  "settings.subtitles": "Undertekster",
  "settings.overlays.title": "Overlays",
  "settings.overlays.navTemplates": "Biblioteksskabeloner",
  "settings.overlays.navCollections": "Lister og samlinger",
  "settings.overlays.navSync": "Synkroniseringsindstillinger",
  "settings.overlays.collectionsDescription":
    "Plakater til de lister, der vises i Plex som samlinger. Vælg, hvilke lister der bliver til samlinger, og deres rækkefølge, på siden Lister.",
  "settings.overlays.description":
    "Kvalitetsmærkater (opløsning, HDR, lyd, udgave) tegnet oven på plakater ud fra hver titels egne mediefiler. Originalerne bevares, og plakaterne genopbygges automatisk efter importer og opgraderinger.",
  "settings.overlays.loadError": "Overlayindstillingerne kunne ikke indlæses.",
  "settings.overlays.saveError": "Ændringen kunne ikke gemmes.",
  "settings.overlays.revertError": "Plakaterne kunne ikke gendannes.",
  "settings.overlays.validateError": "Skabelonen kunne ikke kontrolleres.",
  "settings.overlays.statusTitle": "Status",
  "settings.overlays.counts":
    "{{rendered}} af {{total}} plakater i aktiverede biblioteker har overlays.",
  "settings.overlays.failedCount": "Kunne ikke gengives: {{count}}.",
  "settings.overlays.noArtworkCount":
    "Uden plakatbillede at tegne på endnu: {{count}}; de gengives, når metadata leverer en plakat.",
  "settings.overlays.rebuild": "Genopbyg nu",
  "settings.overlays.rebuildQueued":
    "Genopbygning af overlays startet. Uændrede plakater springes over.",
  "settings.overlays.passRunning":
    "Genopbygger: {{processed}} af {{total}} titler kontrolleret, {{rendered}} gengivet igen.",
  "settings.overlays.passQueued": "Genopbygning sat i kø.",
  "settings.overlays.pushTitle": "Medieservere",
  "settings.overlays.pushHelp":
    "Uploader hver plakat med overlay til det element, titlen er matchet med på serveren. Plex-plakater låses, og Plex lades i fred i dets planlagte vedligeholdelsestimer. En Jellyfin-forbindelse, der registreres som Silo, får plakater via Silos egen API. En plakat, du ændrer på serveren bagefter, lades i fred. Når en server slås fra, lægges hver plakat tilbage uden sit overlay.",
  "settings.overlays.pushFor": "Send plakater til {{server}}",
  "settings.overlays.pushOn": "Plakater sendes til {{server}}.",
  "settings.overlays.pushOff":
    "Plakater uden overlay lægges tilbage i {{server}}.",
  "settings.overlays.pushCounts": "Aktuelle: {{count}}",
  "settings.overlays.pushChangedCount": "Ændret dér og ladt i fred: {{count}}",
  "settings.overlays.pushFailedCount": "Mislykkedes: {{count}}",
  "settings.overlays.pushItemSeasons": "Sæsonplakater:",
  "settings.overlays.pushItemEpisodes": "Titelkort for afsnit:",
  "settings.overlays.pushItemBadged":
    "Viser billedmateriale fra Scryer: {{count}}",
  "settings.overlays.pushItemUnsupported":
    "Understøttes ikke af serveren: {{count}}",
  "settings.overlays.pushItemSkipped": "Sprunget over: {{count}}",
  "settings.overlays.pushUnavailable":
    "Kan ikke nås: forbindelsen er slået fra eller har ingen loginoplysninger.",
  "settings.overlays.pushSilo": "Silo",
  "settings.overlays.pushNoServers":
    "Ingen medieserverforbindelser endnu. Tilføj en under Medieservere.",
  "settings.overlays.pushLoadError": "Kunne ikke indlæse medieservere.",
  "settings.overlays.refusal.unavailable":
    "Overlays er ikke tilgængelige på denne server.",
  "settings.overlays.refusal.reconcileIntervalTooShort":
    "Den fulde kontrol skal ligge mindst 15 minutter fra hinanden.",
  "settings.overlays.refusal.templateNameEmpty": "Giv skabelonen et navn.",
  "settings.overlays.refusal.previewFacetUnknown":
    "Forhåndsvisningsplakater kommer fra film-, serie- eller animebiblioteker.",
  "settings.overlays.refusal.pushProviderUnsupported":
    "Plakater kan ikke sendes til denne type server.",
  "settings.overlays.refusal.pushFormatUnsupported":
    "Serveren modtager ikke plakater i dette billedformat.",
  "settings.overlays.refusal.pushImageTooLarge":
    "Plakaten var stadig for stor til at blive sendt efter nedskalering.",
  "settings.overlays.refusal.plexCollectionsUnavailable":
    "Plex-samlinger er ikke tilgængelige på denne server.",
  "settings.overlays.refusal.collectionListNotPublic":
    "Kun offentlige lister kan vises i Plex som samlinger.",
  "settings.overlays.refusal.collectionNotShown":
    "Vis først denne liste i Plex som en samling.",
  "settings.overlays.refusal.collectionProviderNotShown":
    "Ingen af denne udbyders lister vises i Plex.",
  "settings.overlays.refusal.collectionColourInvalid":
    "Brug en farve skrevet som #rrggbb.",
  "settings.overlays.refusal.collectionTextTooLong":
    "Etiketten må højst være på 60 tegn.",
  "settings.overlays.refusal.collectionLogoTooLarge":
    "Logoet må højst være på 2 MB.",
  "settings.overlays.refusal.collectionLogoUnsupported":
    "Logoer kan være PNG-, JPEG- eller WebP-billeder.",
  "settings.overlays.refusal.collectionLogoSourceUnknown":
    "Logoet skal komme fra udbyderen, en upload eller udelades.",
  "settings.overlays.refusal.episodeFacetUnsupported":
    "Afsnitsoverlays er kun til serie- og animebiblioteker.",
  "settings.overlays.refusal.episodeStillFetchFailed":
    "Afsnittets stillbillede kunne ikke hentes. Det forsøges igen senere.",
  "settings.overlays.revertAll": "Gendan alle til originalerne",
  "settings.overlays.revertConfirmTitle": "Gendan alle plakater?",
  "settings.overlays.revertConfirm":
    "Overlays slås fra i alle biblioteker, og alle plakater serveres igen fra deres originaler. Gengivne overlays fjernes; originalerne bevares.",
  "settings.overlays.reverted":
    "Plakater gendannet til deres originaler: {{count}}.",
  "settings.overlays.librariesTitle": "Biblioteker",
  "settings.overlays.library": "Bibliotek",
  "settings.overlays.template": "Skabelon",
  "settings.overlays.enabled": "Aktiveret",
  "settings.overlays.enableFor": "Plakatoverlays for {{library}}",
  "settings.overlays.episodes": "Afsnit",
  "settings.overlays.episodesFor": "Afsnitsoverlays for {{library}}",
  "settings.overlays.enablePostersTitle": "Slå plakatoverlays til?",
  "settings.overlays.enablePostersConfirm":
    "Scryer gemmer en gengivet plakat for hver titel i {{library}} i sin datamappe. Sørg for, at der er plads til det.",
  "settings.overlays.enableEpisodesTitle": "Slå afsnitsoverlays til?",
  "settings.overlays.enableEpisodesConfirm":
    "Scryer gemmer sit eget billede for hvert afsnit med en fil i {{library}} i sin datamappe, hvilket kan fylde meget på disken. Scryer erstatter medieserverens afsnitsbilleder med sin egen kopi af afsnittets stillbillede fra kilden. Slår du det fra senere, lægges det almindelige stillbillede tilbage, ikke et brugerdefineret titelkort, der var der før.",
  "settings.overlays.diskEstimatePosters":
    "Anslået diskplads: {{size}} til {{count}} titler.",
  "settings.overlays.diskEstimatePosters.one":
    "Anslået diskplads: {{size}} til {{count}} titel.",
  "settings.overlays.diskEstimateEpisodes":
    "Anslået diskplads: {{size}} til {{count}} afsnit med en fil.",
  "settings.overlays.diskEstimateLoading": "Anslår diskplads…",
  "settings.overlays.diskEstimateError": "Diskpladsen kunne ikke anslås.",
  "settings.overlays.episodeStillsTitle": "Stillbilleder fra afsnit",
  "settings.overlays.episodeStillsHelp":
    "Scryer gemmer en kopi af hvert afsnits stillbillede at tegne afsnitsoverlays på. Optællingen læser alle afsnit i disse biblioteker, så den kører kun, når du beder om det.",
  "settings.overlays.episodeStillsFailed":
    "Kunne ikke hentes: {{count}}. Hyppigst: {{reason}}",
  "settings.overlays.episodeStillsNoFailures": "Ingen mislykkede hentninger.",
  "settings.overlays.episodeStillsCount": "Tæl afsnit",
  "settings.overlays.episodeStillsCounting": "Tæller…",
  "settings.overlays.episodeStillsCounts":
    "Afsnit med en fil: {{withFile}}. Gemte stillbilleder: {{ready}}. Venter: {{pending}}.",
  "settings.overlays.episodeStillsLoadError":
    "Fremskridt for stillbilleder fra afsnit kunne ikke indlæses.",
  "settings.overlays.episodeStillsCountError": "Afsnittene kunne ikke tælles.",
  "settings.overlays.turnOn": "Slå til",
  "settings.overlays.builtinTemplate": "Indbygget",
  "settings.overlays.countdownTitle": "Nedtælling til sletning",
  "settings.overlays.countdownTemplate": "Skabelon for nedtælling",
  "settings.overlays.countdownTemplateHelp":
    "Tegner mærkatet, der fortæller, hvornår en titel forsvinder, på daterede plakater i Scryer og på medieservere. Titelkort for afsnit beholder det indbyggede mærkat på én linje.",
  "settings.overlays.countdownStyle.cornerRibbon":
    "Hjørnebånd, øverst til højre",
  "settings.overlays.countdownStyle.cornerRibbonLeft":
    "Hjørnebånd, øverst til venstre",
  "settings.overlays.countdownStyle.flag": "Flag",
  "settings.overlays.countdownStyle.bookmark": "Bogmærke",
  "settings.overlays.countdownStyle.badge": "Mærkat",
  "settings.overlays.newCountdownTemplate": "Ny skabelon for nedtælling",
  "settings.overlays.refusal.countdownTemplateUnknown":
    "Den skabelon for nedtælling findes ikke længere. Vælg en anden.",
  "settings.overlays.renderingTitle": "Gengivelse",
  "settings.overlays.reconcileHours": "Sikkerhedskontrol (timer)",
  "settings.overlays.reconcileHelp":
    "Hvor ofte alle plakater kontrolleres igen for oversete ændringer og nyt billedmateriale. Kontroller kører kun om natten mellem kl. 3 og 9.",
  "settings.overlays.settingsSaved": "Overlayindstillinger gemt.",
  "settings.overlays.settingsInvalid": "Angiv et tal for begge indstillinger.",
  "settings.overlays.templatesTitle": "Skabeloner",
  "settings.overlays.newTemplate": "Ny skabelon",
  "settings.overlays.noTemplates":
    "Ingen brugerdefinerede skabeloner. Biblioteker bruger den indbyggede skabelon.",
  "settings.overlays.templateName": "Navn",
  "settings.overlays.templateNameRequired": "Giv skabelonen et navn.",
  "settings.overlays.templateSvg": "SVG",
  "settings.overlays.templateHelp":
    "Skabelonformat version {{version}}. Felter: {{fields}}.",
  "settings.overlays.validate": "Kontrollér skabelon",
  "settings.overlays.addBadge": "Tilføj mærkat",
  "settings.overlays.badges": "Mærkater",
  "settings.overlays.noBadges": "Ingen mærkater endnu. Tilføj et ovenfor.",
  "settings.overlays.removeBadge": "Fjern mærkat",
  "settings.overlays.badgeKindResolution": "Opløsning",
  "settings.overlays.badgeKindHdr": "HDR",
  "settings.overlays.badgeKindAudio": "Lyd",
  "settings.overlays.badgeKindEdition": "Udgave",
  "settings.overlays.badgeKindStatus": "Seriestatus",
  "settings.overlays.badgeKindRatings": "Vurderinger",
  "settings.overlays.ratingSources": "Kilder",
  "settings.overlays.ratingSourcesNone": "Vælg kilder",
  "settings.overlays.ratingsHelp":
    "Hver kilde får en flise med sit logo og sin bedømmelse. Fliser for kilder, en titel ikke har en bedømmelse fra, udelades, og resten rykker sammen. Forhåndsvisningen viser forhåndsvisningstitlens bedømmelser.",
  "settings.overlays.ratingLayout": "Logo",
  "settings.overlays.ratingLayoutAbove": "Over bedømmelsen",
  "settings.overlays.ratingLayoutBeside": "Ved siden af bedømmelsen",
  "settings.overlays.stackDirection": "Stabling",
  "settings.overlays.stackDown": "Nedad",
  "settings.overlays.stackUp": "Opad",
  "settings.overlays.stackRight": "Mod højre",
  "settings.overlays.stackLeft": "Mod venstre",
  "settings.overlays.stackGap": "Mellemrum",
  "settings.overlays.textFit": "Teksttilpasning",
  "settings.overlays.textFitOff": "Fast størrelse",
  "settings.overlays.textFitShrink": "Formindsk for at passe",
  "settings.overlays.textFitWrap": "Ombryd, op til {{lines}} linjer",
  "settings.overlays.formatLogos": "Vis formatlogoer",
  "settings.overlays.formatLogosHelp":
    "Tegner Dolby Vision, HDR10+, HDR, Dolby Atmos, TrueHD, Digital Plus, DTS-HD og IMAX som deres logoer, tilpasset teksten. Andre værdier forbliver tekst.",
  "settings.overlays.badgeKindCodec": "Videocodec",
  "settings.overlays.badgeKindSource": "Kilde",
  "settings.overlays.badgeKindCountdown": "Nedtælling til sletning",
  "settings.overlays.countdownToday": "Forsvinder i dag",
  "settings.overlays.countdownTomorrow": "Forsvinder i morgen",
  "settings.overlays.countdownInDays": "Forsvinder om {{count}} dage",
  "settings.overlays.previewOn": "Forhåndsvis på en plakat fra",
  "settings.overlays.episodeCoordinatesHelp":
    "Placeringer og størrelser ligger på et gitter på {{width}} x {{height}}, der skaleres til hvert afsnitsbillede. Træk et mærkat i forhåndsvisningen for at flytte det.",
  "settings.overlays.previewOnEpisodes": "Forhåndsvis på et afsnit fra",
  "settings.overlays.previewEpisodePlaceholder":
    "Vist på en pladsholder. Der er endnu ikke gemt noget afsnitsbillede fra dit bibliotek.",
  "settings.overlays.episodeTemplatesTitle": "Afsnitsskabeloner",
  "settings.overlays.newEpisodeTemplate": "Ny afsnitsskabelon",
  "settings.overlays.noEpisodeTemplates":
    "Ingen brugerdefinerede afsnitsskabeloner. Biblioteker bruger den indbyggede afsnitsskabelon.",
  "settings.overlays.episodeTemplate": "Afsnitsskabelon",
  "settings.overlays.episodeTemplateFor": "Afsnitsskabelon for {{library}}",
  "settings.overlays.duplicateTemplate": "Dupliker",
  "settings.overlays.templateCopyName": "{{name}} (kopi)",
  "settings.overlays.deleteEpisodeTemplateConfirm":
    "Biblioteker, der bruger »{{name}}«, skifter til den indbyggede afsnitsskabelon, og deres afsnitsbilleder tegnes igen.",
  "settings.overlays.refusal.templateShapeMismatch":
    "Denne skabelon er til en anden billedform. Brug en plakatskabelon til plakater og en afsnitsskabelon til afsnit.",
  "settings.overlays.previewOnMovies": "Film",
  "settings.overlays.previewOnSeries": "Serier",
  "settings.overlays.previewOnAnime": "Anime",
  "settings.overlays.previewShuffle": "Bland",
  "settings.overlays.previewLibraryPosterTitle":
    "Vist på {{title}} fra dit bibliotek.",
  "settings.overlays.previewCatalogPosterTitle":
    "Vist over den lille biblioteksplakat for {{title}}; den rigtige gengivelse bruger plakaten i fuld størrelse.",
  "settings.overlays.badgeKindCustom": "Tekst",
  "settings.overlays.badgeText": "Tekst",
  "settings.overlays.badgeTextHelp":
    "Fast tekst og feltpladsholdere, for eksempel {{example}}.",
  "settings.overlays.showWhen": "Vis når",
  "settings.overlays.hideWhen": "Skjul når",
  "settings.overlays.conditionHelp":
    "Mærkatet vises for de værdier, der er afkrydset under »Vis når«, undtagen dem, der er afkrydset under »Skjul når«. »Skjul« vinder.",
  "settings.overlays.conditionTextOnly":
    "Disse betingelser bruger syntaks, rullemenuerne ikke kan vise, så de redigeres som tekst: et felt (det har en værdi), field=a|b eller field!=a|b med ; mellem leddene.",
  "settings.overlays.conditionField": "Vis for",
  "settings.overlays.conditionFieldNone": "Altid (ingen betingelse)",
  "settings.overlays.conditionAll": "Alle",
  "settings.overlays.conditionNever": "Aldrig",
  "settings.overlays.editionValuesHelp":
    "Udgavenavne adskilt af kommaer, for eksempel Director's Cut, Extended. Lad »Vis når« være tom for at vise for alle udgaver. »Skjul« vinder.",
  "settings.overlays.positionX": "X",
  "settings.overlays.positionY": "Y",
  "settings.overlays.width": "Bredde",
  "settings.overlays.height": "Højde",
  "settings.overlays.fontSize": "Skriftstørrelse",
  "settings.overlays.letterSpacing": "Tegnafstand",
  "settings.overlays.cornerRadius": "Hjørneradius",
  "settings.overlays.backgroundOpacity": "Baggrundens uigennemsigtighed (%)",
  "settings.overlays.textColor": "Tekstfarve",
  "settings.overlays.backgroundColor": "Baggrundsfarve",
  "settings.overlays.textAlign": "Tekstjustering",
  "settings.overlays.alignLeft": "Venstre",
  "settings.overlays.alignCenter": "Centreret",
  "settings.overlays.alignRight": "Højre",
  "settings.overlays.coordinatesHelp":
    "Placeringer og størrelser ligger på et gitter på {{width}} x {{height}}, der skaleres til hver plakat. Træk et mærkat i forhåndsvisningen for at flytte det.",
  "settings.overlays.editAsSvg": "Rediger som SVG",
  "settings.overlays.unsupportedTemplate":
    "Denne skabelon bruger SVG, som den visuelle editor ikke kan vise, så den kan kun redigeres som SVG nedenfor.",
  "settings.overlays.resetToBuiltin":
    "Start forfra fra den indbyggede skabelon",
  "settings.overlays.preview": "Forhåndsvisning",
  "settings.overlays.previewRendering": "Gengiver forhåndsvisning",
  "settings.overlays.previewLibraryPoster":
    "Vist på en plakat fra dit bibliotek.",
  "settings.overlays.previewPlaceholder":
    "Vist på en pladsholder: der er endnu ingen gengivet plakat fra denne type bibliotek.",
  "settings.overlays.previewError": "Forhåndsvisningen kunne ikke gengives.",
  "settings.overlays.sampleTitle": "Forhåndsvisningsværdier",
  "settings.overlays.sampleChannels": "Kanaler",
  "settings.overlays.sampleNone": "Ingen",
  "settings.overlays.sampleEditionDefault": "Director's Cut",
  "settings.overlays.templateValid": "Skabelonen er gyldig.",
  "settings.overlays.deleteTemplateTitle": "Slet skabelon?",
  "settings.overlays.deleteTemplateConfirm":
    "Biblioteker, der bruger »{{name}}«, skifter til den indbyggede skabelon, og deres plakater genopbygges.",
  "settings.subtitlesDescription":
    "Konfigurer undertekstsprog, matchtærskler, synkronisering og udbyderforbindelser.",
  "settings.existingSubtitleProviders": "Konfigurerede undertekstudbydere",
  "settings.subtitleProviderType": "Udbyder",
  "settings.subtitleProviderStatus": "Status",
  "settings.subtitleProviderFacets": "Indholdstyper",
  "settings.subtitleProviderFacetsHelp":
    "Scryer søger kun hos denne udbyder for de valgte indholdstyper. Pluginanbefalinger udfylder disse standarder, men begrænser ikke dine valg.",
  "settings.subtitleProviderEmpty":
    "Ingen undertekstudbydere konfigureret endnu.",
  "settings.subtitleProviderCreate": "Tilføj undertekstudbyder",
  "settings.subtitleProviderCreateNew": "Opret ny undertekstudbyder",
  "settings.subtitleProviderEdit": "Rediger undertekstudbyder",
  "settings.subtitleProviderConfirmDiscardTitle":
    "Kassér de aktuelle ændringer i undertekstudbyderen?",
  "settings.subtitleProviderConfirmDiscardDescription":
    "Dine aktuelle ændringer i undertekstudbyderen går tabt.",
  "settings.subtitleProviderNamePlaceholder": "OpenSubtitles",
  "settings.subtitleProviderCreated": "Undertekstudbyder oprettet.",
  "settings.subtitleProviderUpdated": "Undertekstudbyder opdateret.",
  "settings.subtitleProviderDeleted": "{{name}} slettet.",
  "settings.subtitleProviderNoActivity": "Ingen aktivitet endnu",
  "settings.subtitleProviderDisabledUntil": "Deaktiveret indtil {{time}}",
  "settings.subtitleProviderLastError": "Seneste fejl {{time}}",
  "settings.subtitleProviderUnknownType":
    "Denne udbydertype er installeret, men dens feltskema er endnu ikke tilgængeligt.",
  "settings.subtitleProviderSecretStored":
    "Den gemte værdi bevares, medmindre den erstattes",
  "settings.sub.languages": "Undertekstsprog",
  "settings.sub.languagePickerAriaLabel": "Vælg undertekstsprog",
  "settings.sub.languagePickerSelect": "Vælg sprog...",
  "settings.sub.languagePickerSearch": "Søg efter sprog...",
  "settings.sub.languagePickerEmpty": "Ingen sprog fundet",
  "settings.sub.languagePickerRemove": "Fjern {{language}}",
  "settings.sub.hiPreference": "Hørehæmmede",
  "settings.sub.forcedOnly": "Kun tvungne undertekster",
  "settings.sub.minScoreSeries": "Mindste matchprocent for serier",
  "settings.sub.minScoreMovie": "Mindste matchprocent for film",
  "settings.sub.minScoreHelp":
    "Undertekster under denne matchprocent springes over. Serier kræver en højere tærskel, fordi matchning på afsnitsniveau skal være præcis.",
  "settings.sub.searchInterval": "Søgeinterval (timer)",
  "settings.sub.autoDownload": "Hent automatisk ved import",
  "settings.sub.excludeAi": "Udelad AI-oversatte undertekster",
  "settings.sub.excludeMachine": "Udelad maskinoversatte undertekster",
  "settings.sub.syncEnabled": "Ret automatisk underteksttiming",
  "settings.sub.syncEnabledHelp":
    "Bruger lydanalyse til at rette tidsforskydning i hentede undertekster.",
  "settings.sub.syncThresholdSeries":
    "Ret automatisk ved eller under denne procent (serier)",
  "settings.sub.syncThresholdMovie":
    "Ret automatisk ved eller under denne procent (film)",
  "settings.sub.syncThresholdHelp":
    "Undertekster med lav score har oftere timingproblemer. Undertekster over denne matchprocent antages at have god timing.",
  "settings.sub.syncMaxOffset": "Største korrektion (sekunder)",
  "settings.sub.syncMaxOffsetHelp":
    "Spring timingændringer over, der er større end denne værdi, for ikke at ødelægge en undertekst, der sandsynligvis allerede er tæt nok på.",
  "settings.sub.syncPluginRequiredTitle":
    "Forbedret undertekstsynkronisering påkrævet",
  "settings.sub.syncPluginRequiredDescription":
    "Installer {{plugin}} for at låse op for indstillinger for automatisk timingkorrektion.",
  "settings.sub.syncPluginLoadingCatalog": "Kontrollerer pluginkataloget...",
  "settings.sub.syncPluginInstall": "Installer plugin",
  "settings.sub.syncPluginInstalling": "Installerer...",
  "settings.sub.syncPluginUnavailable":
    "Enhanced Subtitle Sync er ikke tilgængelig i pluginkataloget.",
  "settings.sub.syncPluginBlocked":
    "Enhanced Subtitle Sync kan ikke installeres: {{reason}}",
  "settings.sub.syncPluginDisabled":
    "Enhanced Subtitle Sync er installeret, men deaktiveret. Aktivér det under Plugins for at bruge timingkorrektion.",
  "settings.sub.syncPluginInstalled": "{{plugin}} installeret",
  "settings.sub.syncPluginLoadFailed": "Kunne ikke indlæse pluginkataloget.",
  "settings.sub.syncPluginInstallFailed":
    "Kunne ikke installere {{plugin}}: {{error}}",
  "settings.postProcessing": "Efterbehandling",
  "settings.pp.title": "Efterbehandlingsscripts",
  "settings.pp.description":
    "Scripts kører automatisk, efter medier er importeret. Blokerende scripts udføres i prioriteret rækkefølge. Fire-and-forget-scripts kører parallelt uden at forsinke importforløbet.",
  "settings.pp.noScripts": "Ingen efterbehandlingsscripts konfigureret.",
  "settings.pp.name": "Scriptnavn",
  "settings.pp.namePlaceholder": "f.eks. Underret Plex",
  "settings.pp.descriptionLabel": "Beskrivelse",
  "settings.pp.descriptionPlaceholder": "Hvad gør dette script?",
  "settings.pp.scriptType": "Scripttype",
  "settings.pp.filePath": "Filsti",
  "settings.pp.filePathHelp":
    "Absolut sti til et eksekverbart script på serveren. Argumenter, omdirigering og shell-udvidelse anvendes ikke.",
  "settings.pp.blocking": "Blokerende",
  "settings.pp.fireAndForget": "Fire-and-forget",
  "settings.pp.executionMode": "Kørselstilstand",
  "settings.pp.timeout": "Timeout (sekunder)",
  "settings.pp.timeoutLabel": "Timeout",
  "settings.pp.priority": "Prioritet",
  "settings.pp.priorityHelp": "Lavere tal kører først.",
  "settings.pp.facets": "Gælder for",
  "settings.pp.debug": "Opfang scriptets output",
  "settings.pp.runHistory": "Kørselshistorik",
  "settings.pp.noRuns": "Ingen kørsler endnu.",
  "settings.pp.outputNotCaptured":
    "Output blev ikke opfanget. Aktivér fejlfindingstilstand for dette script for at se output.",
  "settings.pp.envHeading": "Miljøvariabler",
  "settings.pp.envDescription":
    "Scripts modtager en JSON-nyttelast i SCRYER_METADATA samt de praktiske variabler, der vises nedenfor. Værdier kan være null, når Scryer ikke har dem.",
  "settings.pp.created": "Script oprettet.",
  "settings.pp.updated": "Script opdateret.",
  "settings.pp.deleted": "Script slettet.",
  "settings.pp.toggled": "Script {{state}}.",
  "settings.pp.createNewScript": "Opret nyt script",
  "settings.pp.confirmDiscardTitle":
    "Kassér de aktuelle ændringer i efterbehandlingsscriptet?",
  "settings.pp.confirmDiscardDescription":
    "Dine aktuelle ændringer i efterbehandlingsscriptet går tabt.",
  "settings.pp.inlineShellConfirmTitle": "Tillad indlejret shell-script?",
  "settings.pp.inlineShellConfirmDescription":
    "Indlejrede efterbehandlingsscripts kører via serverens shell efter importer. Gem kun scripts, du har gennemgået og stoler på.",
  "settings.pp.inlineShellConfirm": "Tillad indlejret shell",
  "settings.plugins": "Plugins",
  "settings.scripts": "Scripts",
  "settings.pluginRuntimeMemoryEstimate":
    "Anslået hukommelsesforbrug for pluginkørsel",
  "settings.pluginsRefresh": "Opdater katalog",
  "settings.pluginAutoUpdateEnabled": "Opdater automatisk pluginrettelser",
  "settings.pluginAutoUpdateEnabledHelp":
    "Når det er aktiveret, opdaterer den planlagte »Opdatering af pluginkatalog« (eller en manuel kørsel af det job) officielle plugins til deres seneste rettelsesversion, f.eks. 1.0.1 → 1.0.2, og installerer optimerede builds af den installerede version, når der findes et. Minor- og major-versioner styrer administratoren selv.",
  "settings.pluginsUpdateAll": "Opdater alle",
  "settings.pluginsUpdatingAll": "Opdaterer alle…",
  "settings.host": "Vært",
  "settings.port": "Port",
  "settings.baseUrl": "Basis-URL",
  "settings.externalUrl": "Ekstern URL",
  "settings.externalUrlHint":
    "URL, som browseren bruger til afspilningslinks til Jellyfin eller Emby.",
  "label.watchIn": "Se i",
  "settings.pluginsInstalled": "Installeret",
  "settings.pluginsAvailable": "Tilgængelige",
  "settings.pluginsNoInstalled": "Ingen plugins installeret.",
  "settings.pluginsNoAvailable":
    "Ingen plugins passer til det aktuelle filter.",
  "settings.pluginsNoPlugins":
    "Ingen plugins fundet. Opdater kataloget for at se efter tilgængelige plugins.",
  "settings.pluginAllCategories": "Alle kategorier",
  "settings.pluginCategoryIndexer": "Indekser",
  "settings.pluginCategoryUsenetIndexer": "Usenet-indekser",
  "settings.pluginCategoryTorrentIndexer": "Torrentindekser",
  "settings.pluginCategoryDownloadClient": "Downloadklient",
  "settings.pluginCategoryArchiveExtractor": "Arkivudpakning",
  "settings.pluginCategoryNotification": "Notifikation",
  "settings.pluginCategorySubtitleProvider": "Undertekstudbyder",
  "settings.pluginOfficialOnly": "Kun officielle",
  "settings.pluginInstall": "Installer",
  "settings.pluginInstalling": "Installerer…",
  "settings.pluginInstallDownloading": "Henter",
  "settings.pluginInstallVerifying": "Verificerer",
  "settings.pluginInstallInstalling": "Installerer",
  "settings.pluginUninstall": "Afinstaller",
  "settings.pluginRevertToBundled": "Gå tilbage til medfølgende",
  "settings.pluginRevert": "Gå tilbage",
  "settings.pluginUninstallWarning":
    "Afinstallation af dette plugin sletter permanent alle dets indstillinger. Deaktiver i stedet pluginnet for at beholde dine indstillinger.",
  "settings.pluginRevertToBundledWarning":
    "Dette fjerner den hentede tilsidesættelse for '{{name}}' og går tilbage til det medfølgende indbyggede plugin.",
  "settings.pluginBuiltin": "Indbygget",
  "settings.pluginInstalled": "Installeret",
  "settings.pluginOfficial": "Officiel",
  "settings.pluginVerifiedCommunity": "Verificeret fællesskab",
  "settings.pluginUnverified": "Ikke verificeret",
  "settings.pluginBeta": "Beta",
  "settings.pluginDeprecated": "Forældet",
  "settings.pluginBlocked": "Blokeret",
  "settings.pluginBlockedNotRunning": "Kører ikke",
  "settings.pluginSource": "Kilde",
  "settings.pluginDocs": "Dokumentation",
  "settings.pluginInstallManually": "Installer manuelt",
  "settings.pluginManualUploadTitle": "Upload af lokal fil",
  "settings.pluginManualUploadHelp":
    "Upload et lokalt plugin-build for hurtig iteration. Scryer accepterer rå .wasm-filer og .wasm.zst-pakker.",
  "settings.pluginManualUploadSelect": "Vælg pluginfil",
  "settings.pluginManualUploadInstall": "Gennemgå og installer fil",
  "settings.pluginManualUploadNoFile": "Ingen pluginfil valgt.",
  "settings.pluginManualUploadFormats":
    "Accepterede formater: .wasm og .wasm.zst",
  "settings.pluginManualFileUnsupported":
    "Manuel upload af plugin skal være en .wasm- eller .wasm.zst-fil.",
  "settings.pluginManualUploadConfirmTitle": "Installer lokal pluginfil?",
  "settings.pluginManualUploadConfirmDescription":
    "Du er ved at køre ikke-verificeret lokal plugin-kode i Scryer. Installer kun filer, du selv har bygget eller udtrykkeligt stoler på.",
  "settings.pluginManualUploadConfirmCheckbox":
    "Jeg forstår, at dette plugin kører brugerdefineret kode med de tilladelser, dets manifest angiver.",
  "settings.pluginManualUploadConfirmAction": "Installer lokalt plugin",
  "settings.pluginManualRepoTitle": "Installation fra GitHub-repo",
  "settings.pluginManualRepoHelp":
    "Installer et ikke-verificeret plugin direkte fra et GitHub-pluginrepo, der udgiver Scryers pluginkatalogformat.",
  "settings.pluginManualRepoUrl": "GitHub-pluginrepo",
  "settings.pluginInspectManual": "Undersøg repo",
  "settings.pluginOverride": "Tilsidesættelse",
  "settings.pluginVersion": "v{{version}}",
  "settings.pluginUpdateAvailable": "Opdatering: v{{version}}",
  "settings.pluginUpgrade": "Opgrader til v{{version}}",
  "settings.pluginOptimizedBuildAvailable": "Optimeret build tilgængeligt",
  "settings.pluginInstallOptimizedBuild": "Installer optimeret build",
  "status.pluginInstalled": "Pluginnet '{{name}}' er installeret.",
  "status.pluginInstallAlreadyInProgress":
    "Pluginnet '{{name}}' er allerede ved at blive installeret eller opgraderet.",
  "status.pluginInstallFailedWithReason":
    "Kunne ikke installere pluginnet '{{name}}': {{reason}}",
  "status.pluginRevertedToBundled":
    "Pluginnet '{{name}}' er gået tilbage til den medfølgende indbyggede version.",
  "status.pluginUninstalled": "Pluginnet '{{name}}' er afinstalleret.",
  "status.pluginUpgraded":
    "Pluginnet '{{name}}' er opgraderet til v{{version}}.",
  "status.pluginsUpgradeQueued":
    "Opgraderinger sat i kø for {{count}} plugins.",
  "status.pluginsUpgradeQueued.one":
    "Opgradering sat i kø for {{count}} plugin.",
  "status.pluginAutoUpdateSettingsSaved":
    "Indstilling for automatisk opdatering af plugins gemt.",
  "status.pluginToggled": "Pluginnet '{{name}}' {{state}}.",
  "status.catalogRefreshed": "Pluginkataloget er opdateret.",
  "form.indexerNamePlaceholder": "Min Newznab-indekser",
  "form.indexerRateLimitSeconds": "Mindste antal sekunder mellem forespørgsler",
  "form.indexerRateLimitSecondsPlaceholder": "Ingen forsinkelse",
  "form.indexerRateLimitSecondsInvalid":
    "Mindste antal sekunder mellem forespørgsler skal være et helt tal eller tomt for ingen forsinkelse.",
  "form.indexerMaxQueriesPerMinute": "Maks. forespørgsler pr. minut",
  "form.indexerMaxQueriesPerMinutePlaceholder": "Ingen grænse",
  "form.indexerMaxQueriesPerMinuteInvalid":
    "Maks. forespørgsler pr. minut skal være et helt tal på mindst 1 eller tomt for ingen grænse.",
  "form.indexerMaxRequestsPerMonth": "Maks. anmodninger pr. måned",
  "form.indexerMaxGrabsPerMonth": "Maks. hentninger pr. måned",
  "form.indexerMonthlyLimitPlaceholder": "Ingen grænse",
  "form.indexerMonthlyLimitHelp":
    "Tæller kun trafik, som denne Scryer-instans har registreret. En hentning reserveres, før udgivelsen hentes, og tælles fortsat med, hvis resultatet er usikkert. Grænserne nulstilles kl. 00:00 UTC den første i hver måned.",
  "form.indexerMaxRequestsPerMonthInvalid":
    "Maks. anmodninger pr. måned skal være et helt tal på mindst 1 eller tomt for ingen grænse.",
  "form.indexerMaxGrabsPerMonthInvalid":
    "Maks. hentninger pr. måned skal være et helt tal på mindst 1 eller tomt for ingen grænse.",
  "form.providerTypePlaceholder": "Udbydertype",
  "form.subtitleProviderValidation": "Navn og udbydertype er påkrævet.",
  "form.subtitleProviderFacetsRequired":
    "Vælg mindst én indholdstype. Scryer søger aldrig hos en udbyder, der ingen har.",
  "form.apiKeyInputPlaceholder": "API-nøgle",
  "form.apiKeyStoredPlaceholder": "gemt (lad være tom for at beholde)",
  "form.usernamePlaceholder": "brugernavn",
  "form.passwordPlaceholder": "adgangskode",
  "form.newPasswordPlaceholder": "ny adgangskode",
  "form.indexerValidation": "Navn, udbydertype og basis-URL er påkrævet.",
  "qualityProfile.noProfilesFound": "Ingen profiler fundet.",
  "qualityProfile.createNewProfile": "Opret ny kvalitetsprofil",
  "qualityProfile.editProfile": "Rediger kvalitetsprofil",
  "qualityProfile.confirmDiscardTitle":
    "Kassér de aktuelle ændringer i kvalitetsprofilen?",
  "qualityProfile.confirmDiscardDescription":
    "Dine aktuelle ændringer i kvalitetsprofilen går tabt.",
  "qualityProfile.profileNameLabel": "Profilnavn",
  "qualityProfile.qualityTiersAndArchival":
    "Kvalitetsniveauer og arkivkvalitet",
  "qualityProfile.qualityPreference": "Kvalitetspræference",
  "qualityProfile.qualityPreferenceHelp":
    "Højeste præference først. Udgivelser sammenlignes efter denne rækkefølge på trinnet for kvalitetsniveau i beslutningsrækkefølgen. Nye niveauer tilføjes med laveste præference.",
  "qualityProfile.moveQualityTierUp": "Flyt {{value}} op",
  "qualityProfile.moveQualityTierDown": "Flyt {{value}} ned",
  "qualityProfile.dragQualityTier": "Træk for at omarrangere {{value}}",
  "qualityProfile.noQualityTiersSelected": "Ingen kvalitetsniveauer valgt.",
  "qualityProfile.removeQualityTier": "Fjern kvalitetsniveauet {{value}}",
  "qualityProfile.addQualityTier": "Føj {{value}} til valget",
  "qualityProfile.availableQualityTiers": "Tilgængelige kvalitetsniveauer",
  "qualityProfile.allQualityTiersSelected":
    "Alle kendte kvalitetsniveauer er valgt.",
  "qualityProfile.archivalQuality": "Arkivkvalitet",
  "qualityProfile.archivalQualityInfo":
    "Det kvalitetsniveau, der skal beholdes til langtidsopbevaring. Scryer kan hente en højere kvalitet først, hvis der endnu ikke findes en i arkivkvalitet, og erstatte den senere, når en udgivelse i arkivkvalitet findes.",
  "qualityProfile.qualityTiers": "Kvalitetsniveauer",
  "qualityProfile.allowHdr": "HDR",
  "qualityProfile.detectedHdrAllowed": "HDR tilladt",
  "qualityProfile.detectedHdrAllowedInfo":
    "Tillad udgivelser, der registreres som HDR (HDR10, HLG, Dolby Vision osv.). Bemærk: mange udgivelsesnavne nævner ikke HDR udtrykkeligt, så dette garanterer ikke, at HDR-udgivelser filtreres fra.",
  "qualityProfile.allowUnknownQuality": "Ukendt kvalitet tilladt",
  "qualityProfile.allowUnknownQualityInfo":
    "Tillad udgivelser, hvor kvaliteten ikke kan identificeres af fortolkerens regler. Det kan hjælpe med usædvanlige kodninger, men kan tillade match med lavere sikkerhed.",
  "qualityProfile.dolbyVisionAllowed": "Dolby Vision",
  "qualityProfile.dolbyVisionInfo":
    "Tillad Dolby Vision-udgivelser. Nogle skærme kan ikke gengive Dolby Vision-indhold korrekt, så det er måske ikke ønskeligt for alle.",
  "qualityProfile.preferRemux": "Remux foretrækkes",
  "qualityProfile.preferRemuxInfo":
    "Remux er kopier af fysiske medier i fuld kvalitet. Det er mest nyttigt med personaen Audiofil.",
  "qualityProfile.allowBdDisk": "BD-disk",
  "qualityProfile.allowBdDiskInfo":
    "Tillad udgivelser med BD-/diskaftryk (udgivelser i ISO-/Blu-ray-diskstil) at bestå profilen.",
  "qualityProfile.allowDv": "Dolby Vision",
  "qualityProfile.allowUpgrades": "Opgraderinger tilladt",
  "qualityProfile.allowUpgradesInfo":
    "Tillad, at administrerede kopier senere erstattes af et bedre match, men aldrig over den valgte arkivkvalitet.",
  "qualityProfile.sourceAllowlist": "Kilder",
  "qualityProfile.videoCodecAllowlist": "Videocodecs",
  "qualityProfile.audioCodecAllowlist": "Lydcodecs",
  "qualityProfile.sourceAllowlistInfo":
    "Tillad kun udgivelser, der passer til en af de valgte kildeværdier (for eksempel WEB-DL, HDTV).",
  "qualityProfile.sourceBlocklistDefault":
    "Ingen kildeblokeringer anvendes som standard.",
  "qualityProfile.videoCodecAllowlistInfo":
    "Tillad kun udgivelser kodet med et af disse videocodecs.",
  "qualityProfile.videoCodecBlocklistDefault":
    "Ingen blokerede videocodecs som standard.",
  "qualityProfile.audioCodecAllowlistInfo":
    "Tillad kun udgivelser med matchende lydcodecs.",
  "qualityProfile.audioCodecBlocklistDefault":
    "Ingen blokerede lydcodecs som standard.",
  "qualityProfile.noSelectedItems": "Intet valgt.",
  "qualityProfile.aboutSection": "Om {{title}}",
  "qualityProfile.useDefaultQualityFallback":
    "Brug standardkvalitet som reserve",
  "qualityProfile.defaultCategoryProfiles": "Standardprofiler for kategorier",
  "qualityProfile.scoringAndPreferences": "Point og præferencer",
  "qualityProfile.scoringAndPreferencesInfo":
    "Styr, hvordan udgivelser rangeres og filtreres. Angiv en pointpersona, præferencer og opgraderingsadfærd.",
  "qualityProfile.facetPersonaUseDefault": "Brug standard",
  "qualityProfile.scoringPersona": "Pointpersona",
  "qualityProfile.scoringPersonaInfo":
    "Foruddefinerede pointvægte, der prioriterer forskellige udgivelseskvaliteter. Afbalanceret anbefales til de fleste brugere.",
  "qualityProfile.personaBalanced": "Afbalanceret",
  "qualityProfile.personaAudiophile": "Audiofil",
  "qualityProfile.personaEfficient": "Effektiv",
  "qualityProfile.personaCompatible": "Kompatibel",
  "qualityProfile.scoringOverrides": "Tilsidesættelser af point",
  "qualityProfile.scoringOverridesInfo":
    "Tilsidesæt bestemte pointregler uanset den valgte persona. Lad stå på 'Standard' for at bruge personaens indstilling.",
  "qualityProfile.overrideAllowX265Non4k": "Tillad x265 under 4K",
  "qualityProfile.overrideAllowX265Non4kInfo":
    "Tillad x265/HEVC-kodede udgivelser i opløsninger under 4K. Nogle enheder har svært ved x265 i lavere opløsninger.",
  "qualityProfile.overrideBlockDvNoFallback": "Bloker DV uden reservelag",
  "qualityProfile.overrideBlockDvNoFallbackInfo":
    "Bloker Dolby Vision-udgivelser, der mangler et HDR10-reservelag, som kan se grønne/lilla ud på skærme uden DV.",
  "qualityProfile.overridePreferCompact": "Foretræk kompakte kodninger",
  "qualityProfile.overridePreferCompactInfo":
    "Belønner mindre, båndbreddeeffektive kodninger. Nyttigt ved begrænset lagerplads eller streaming over langsommere forbindelser.",
  "qualityProfile.overridePreferLossless": "Foretræk tabsfri lyd",
  "qualityProfile.overridePreferLosslessInfo":
    "Giv bonuspoint til udgivelser med tabsfri lydspor (TrueHD, FLAC, DTS-HD MA).",
  "qualityProfile.overrideBlockUpscaled": "Bloker AI-opskalerede",
  "qualityProfile.overrideBlockUpscaledInfo":
    "Bloker udgivelser, der er opskaleret med AI. Disse udgivelser har ofte artefakter og er ikke i ægte native opløsning.",
  "qualityProfile.cutoffTier": "Kvalitetsgrænse",
  "qualityProfile.cutoffTierInfo":
    "Stop opgradering, når dette kvalitetsniveau (eller bedre) er hentet. Forhindrer unødvendige nye downloads.",
  "qualityProfile.cutoffNone": "Ingen kvalitetsgrænse",
  "qualityProfile.minScoreToGrab": "Mindste point for hentning",
  "qualityProfile.minScoreToGrabInfo":
    "Hent kun udgivelser med point på eller over denne tærskel. Lad feltet være tomt for intet minimum.",
  "qualityProfile.minScorePlaceholder": "Intet minimum",
  "qualityProfile.confirmDeleteTitle": "Slet kvalitetsprofil",
  "qualityProfile.confirmDeleteDescription":
    "Er du sikker på, at du vil slette kvalitetsprofilen »{{name}}«? Det kan ikke fortrydes.",
  "qualityProfile.deleteDisabledInUse":
    "Denne profil er i brug. Fjern den fra alle titler og kategoristandarder, før du sletter den.",
  "episode.details": "Detaljer",
  "episode.search": "Søg",
  "episode.blocklist": "Blokeringsliste",
  "episode.overview": "Oversigt",
  "episode.fileOnDisk": "Fil på disken",
  "episode.airDate": "Sendedato",
  "episode.numberLabel": "Afsnit",
  "episode.quality": "Kvalitet",
  "episode.missing": "Mangler",
  "episode.noBlockedReleases":
    "Der er ikke registreret nogen blokerede udgivelser for dette afsnit.",
  "episode.untitledRelease": "Unavngivet udgivelse",
  "episode.filler": "Fyldafsnit",
  "episode.recap": "Resumé",
  "episode.titleTba": "TBA",
  "episode.special": "Specialafsnit",
  "episode.ova": "OVA",
  "episode.ona": "ONA",
  "episode.alternate": "Alternativ",
  "seasonSection.seasonSearchResults": "Søgeresultater for {{season}}",
  "seasonSection.noEpisodeRecords": "Ingen afsnitsposter for denne sæson.",
  "seriesOverview.selectColumn": "Vælg",
  "seriesOverview.layoutSeasonOther": "Andre afsnit",
  "seriesOverview.officialEpisodeNumber": "Officielt nummer: {{number}}",
  "seriesOverview.selectEpisodeForDelete": "Vælg {{name}}",
  "seriesOverview.selectSeasonForDelete": "Vælg alle afsnit i {{name}}",
  "seriesOverview.deleteSelectedEpisodeFiles": "Slet {{count}} valgte",
  "seriesOverview.deleteSelectedEpisodeFiles.one": "Slet {{count}} valgt",
  "seriesOverview.deleteEpisodeFilesTitle": "Slet valgte afsnitsfiler",
  "seriesOverview.deleteEpisodeFilesDescription":
    "Dette sletter permanent filerne på disken for de valgte afsnit. Afsnitsposterne bevares.",
  "seriesOverview.deleteEpisodeFilesSummary":
    "{{files}} filer fordelt på {{episodes}} afsnit",
  "seriesOverview.deleteEpisodeFilesPreviewFailures":
    "{{count}} filer kunne ikke forhåndsvises og kan mislykkes ved sletning.",
  "seriesOverview.deleteEpisodeFilesPreviewFailures.one":
    "{{count}} fil kunne ikke forhåndsvises og kan mislykkes ved sletning.",
  "mediaFile.pendingScan": "Venter på scanning",
  "mediaFile.scanFailed": "Scanning mislykkedes",
  "mediaFile.reviewRequired": "Gennemgang påkrævet",
  "mediaFile.discReviewInventory":
    "Titler fra den seneste inspektion. Gemt valg og afsnitstilknytninger forbliver, indtil du gemmer et valideret valg.",
  "scoring.current": "Nuværende point",
  "scoring.score": "Point",
  "scoring.previous": "Tidligere point",
  "scoring.change": "Ændring",
  "scoring.decision": "Beslutning",
  "scoring.manualOverride": "Manuelt valg",
  "scoring.needsRefresh": "Skal opdateres",
  "scoring.timeSensitive": "Tidsfølsom",
  "scoring.customRule": "Brugerdefineret regel",
  "scoring.systemRule": "Systemregel",
  "scoring.rejected": "Afvist",
  "scoring.refreshOne": "Opdater point",
  "scoring.refreshSelected": "Opdater point",
  "scoring.refreshFailed":
    "Kunne ikke opdatere point. Kontrollér dit valg og dine tilladelser.",
  "mediaFile.primary": "Primær",
  "mediaFile.additional": "Ekstra",
  "mediaFile.makePrimary": "Gør primær",
  "mediaFile.audioCount": "{{count}} lyd",
  "mediaFile.commentary": "Kommentarspor",
  "mediaFile.audioDescription": "Synstolkning",
  "mediaFile.hearingImpaired": "Hørehæmmede",
  "mediaFile.program": "Program {{id}}",
  "mediaFile.discTitle": "Afspilningstitel på disk",
  "mediaFile.discReviewAction": "Disken kræver opmærksomhed",
  "mediaFile.discOutcomeAutomatic":
    "Afspiller titel {{id}} ({{duration}}), valgt automatisk som den længste komplette titel.",
  "mediaFile.discOutcomeManual":
    "Afspiller titel {{id}} ({{duration}}), valgt af dig. Automatisk valg er slået fra for denne disk.",
  "mediaFile.discOutcomeUnselected":
    "Der kunne ikke vælges nogen afspillelig titel. Vælg en nedenfor.",
  "mediaFile.discOutcomeIncomplete":
    "Inspektionen af den valgte titel blev ikke fuldført ({{status}}). Vælg en komplet titel, eller kontrollér filen igen.",
  "mediaFile.discChooseTitle": "Hvilken titel der skal afspilles",
  "mediaFile.discAutomaticCurrent": "Aktuelt titel {{id}}",
  "mediaFile.discTitleChapterCount": "{{count}} kapitel/kapitler",
  "mediaFile.discTitleAudioCount": "{{count}} lydspor",
  "mediaFile.discTitleNotSelectable": "Inspektion {{status}}",
  "mediaFile.discTitleMissing": "Ikke længere på disken",
  "mediaFile.discPlaying": "Afspiller",
  "mediaFile.discUseTitle": "Brug denne titel",
  "mediaFile.discStreamsAndChapters": "Strømme og kapitler",
  "mediaFile.discTechnicalDetails": "Tekniske detaljer",
  "mediaFile.discTitleIdentity": "Titel {{id}}",
  "mediaFile.discInspectTitles": "Inspicér titlens strømme og kapitler",
  "mediaFile.discAngleInventory":
    "{{count}} vinkel/vinkler. Medieinspektionen dækker den første vinkel, når den er tilgængelig.",
  "mediaFile.discTitleAliases": "Tilsvarende titel-id'er: {{ids}}",
  "mediaFile.discTitleBudgetExhausted":
    "Inspektionen af denne titel nåede sit analysebudget.",
  "mediaFile.discTitleStreams": "Titlens strømme",
  "mediaFile.discTitleStreamsUnknown":
    "Der blev ikke fundet nogen strømmetadata for denne titel.",
  "mediaFile.discTitleChapters": "Titlens kapitler",
  "mediaFile.discTitleChaptersUnknown":
    "Der blev ikke fundet nogen kapitelmetadata for denne titel.",
  "mediaFile.discChapterIdentity": "Kapitel {{id}}",
  "mediaFile.discEpisodeMapping": "Knyt disktitler til afsnit",
  "mediaFile.discMappingScope":
    "Vælg ét afsnit for hver forfattet afspilningstitel. Titler uden tilknytning gør ikke afsnit tilgængelige. ISO-filen forbliver én fil.",
  "mediaFile.discMappingSave": "Gem afsnitstilknytninger",
  "mediaFile.discMappingFailed": "Kunne ikke gemme afsnitstilknytningerne",
  "mediaFile.discMappingLoading": "Indlæser afsnit…",
  "mediaFile.discMappingNone": "Intet afsnit",
  "mediaFile.discAutomatic": "Automatisk længste gyldige titel",
  "mediaFile.discSaving": "Inspicerer titel…",
  "mediaFile.discSelectionFailed": "Kunne ikke gemme valget af disktitel",
  "mediaFile.analysisHeading": "Medieinspektion {{status}}",
  "mediaFile.analysisLatestInspection":
    "Seneste inspektion {{status}} {{time}}",
  "mediaFile.analysisPreviousRetained":
    "Den tidligere gemte inspektion bevares.",
  "mediaFile.analysisNoneSaved":
    "Der er ikke gemt nogen inspektion for denne fil.",
  "mediaFile.analysisBudgetExhausted": "Inspektionsbudgettet blev opbrugt.",
  "mediaFile.analysisSummary":
    "Varighed {{duration}} · samlet {{overall}} · video {{video}}",
  "mediaFile.analysisBudgetStopped":
    "Inspektionen stoppede ved sit analysebudget.",
  "mediaFile.analysisProgram": "Program {{id}}",
  "mediaFile.analysisProgramStreams": "strømme {{ids}}",
  "mediaFile.analysisSelected": "valgt",
  "mediaFile.analysisChapters": "Kapitler",
  "mediaFile.analysisAttachments": "Vedhæftninger",
  "mediaFile.analysisUnknownType": "ukendt type",
  "mediaFile.analysisBytes": "{{count}} byte",
  "mediaFile.analysisBytes.one": "{{count}} byte",
  "mediaFile.analysisCaptionService":
    "{{standard}}-teksttjeneste {{number}} · {{language}}",
  "mediaFile.analysisUnknownLanguage": "ukendt sprog",
  "mediaFile.streamUnknownCodec": "ukendt codec",
  "mediaFile.streamLanguage": "Sprog",
  "mediaFile.streamProfileLevel": "Profil/niveau",
  "mediaFile.streamBitrate": "Bitrate",
  "mediaFile.streamEstimatedBitrate": "Anslået bitrate",
  "mediaFile.streamDimensions": "Dimensioner",
  "mediaFile.streamPixelFormat": "Pixelformat/-dybde",
  "mediaFile.streamFieldOrder": "Feltrækkefølge",
  "mediaFile.streamAspectRotation": "Billedformat/rotation",
  "mediaFile.streamDeclaredFrameRate": "Angivet billedfrekvens",
  "mediaFile.streamObservedFrameRate": "Observeret billedfrekvens",
  "mediaFile.streamVfrUnknown": "variabel billedfrekvens ukendt",
  "mediaFile.streamVfrObserved": "variabel billedfrekvens observeret",
  "mediaFile.streamVfrNotObserved": "konstant billedfrekvens",
  "mediaFile.streamHdr": "HDR-signaler",
  "mediaFile.streamNoHdr": "ingen",
  "mediaFile.streamColor": "Farveprimærer/overføring/matrix",
  "mediaFile.streamContentLight": "MaxCLL/MaxFALL",
  "mediaFile.streamMasteringLuminance": "Mastering-luminans",
  "mediaFile.streamDolbyVision": "Dolby Vision-profil/-kompatibilitet",
  "mediaFile.streamChannels": "Kanaler/layout",
  "mediaFile.streamSampleRate": "Samplingfrekvens/-format",
  "mediaFile.streamSampleDepth": "Samplingdybde",
  "mediaFile.streamUnknownLayout": "ukendt layout",
  "mediaFile.diagnose": "Inspicér strukturelle headere",
  "mediaFile.diagnosing": "Inspicerer headere…",
  "mediaFile.diagnosticsFailed": "Kunne ikke inspicere denne fil",
  "mediaFile.diagnosticsScope":
    "Afgrænset stikprøve af headere validerer ikke hver pakke eller alt afkodet billed- og lydindhold.",
  "mediaFile.diagnosticsRead": "{{bytes}} bytes læst på {{milliseconds}} ms",
  "mediaFile.diagnosticsSamples":
    "{{packets}} transportpakker og {{frames}} billedheadere udtaget som stikprøve",
  "mediaFile.diagnosticsCoverage": "{{percent}} % af kildens bytes inspiceret",
  "mediaFile.diagnosticsRanges": "Inspicerede byteområder",
  "mediaFile.diagnosticsTruncated":
    "Nogle områder eller advarsler blev udeladt, fordi rapportens grænse blev nået.",
  "mediaFile.subtitleCount": "{{count}} undertekster",
  "mediaFile.subtitleCount.one": "{{count}} undertekst",
  "mediaFile.delete": "Slet fil",
  "mediaFile.markBad": "Markér som dårlig",
  "mediaFile.markBadFile": "Markér som dårlig: {{file}}",
  "mediaFile.numberedVersion": "Filversion {{number}}",
  "mediaFile.markBadDescription":
    "Rapportér {{file}} som dårlig. Rapportregler eller en administrator afgør, hvad der sker derefter.",
  "mediaFile.markBadOnly": "Markér kun som dårlig",
  "mediaFile.markBadOnlyHint":
    "Behold filen på disken, og markér den som dårlig, så den samme fil ikke importeres igen for denne titel.",
  "mediaFile.markBadDeleteSearch": "Markér som dårlig, slet og søg",
  "mediaFile.markBadDeleteSearchHint":
    "Bed også en administrator om at slette filen og søge efter en erstatning.",
  "mediaFile.markBadReason": "Hvad er der galt med denne fil?",
  "mediaIssue.reasonLabel": "Årsag",
  "mediaIssue.reason.corrupted": "Afspilles ikke eller afspilles beskadiget",
  "mediaIssue.reason.wrongContent": "Forkert film eller afsnit",
  "mediaIssue.reason.wrongLanguage": "Forkert lydsprog",
  "mediaIssue.reason.audioOutOfSync": "Lyd ude af synkronisering",
  "mediaIssue.reason.poorQuality": "Langt dårligere, end kvaliteten antyder",
  "mediaIssue.reason.other": "Noget andet",
  "mediaFile.submitBadReport": "Indsend rapport",
  "mediaFile.markBadSubmitted": "Rapport om dårligt medie indsendt",
  "mediaFile.markBadApplied": "Fil markeret som dårlig",
  "mediaFile.markBadDeleting":
    "Fil markeret som dårlig. Sletter den og søger efter en erstatning.",
  "mediaFile.markBadSubmitFailed":
    "Rapporten kunne ikke indsendes. Kontrollér, at denne version stadig er tilgængelig, og prøv igen.",
  "mediaIssue.reviewTitle": "Gennemgang af dårlige medier",
  "mediaIssue.reviewHint":
    "En fil, der er markeret som dårlig, kan få fjernet markeringen fra titlens blokerede udgivelser.",
  "mediaIssue.library": "Bibliotek",
  "mediaIssue.reviewStatus": "Gennemgangsstatus",
  "mediaIssue.pending": "Afventer gennemgang",
  "mediaIssue.approved": "Accepteret",
  "mediaIssue.rejected": "Afvist",
  "mediaIssue.canceled": "Annulleret",
  "mediaIssue.allReports": "Alle rapporter",
  "mediaIssue.noPending":
    "Ingen rapporter venter på gennemgang i dette bibliotek.",
  "mediaIssue.noReports":
    "Ingen rapporter om dårlige medier i dette bibliotek.",
  "mediaIssue.reportsFailed":
    "Kunne ikke indlæse rapporterne. Opdater for at prøve igen.",
  "mediaIssue.previousPage": "Forrige side",
  "mediaIssue.nextPage": "Næste side",
  "mediaIssue.viewReport": "Vis rapport",
  "mediaIssue.hideReport": "Skjul rapport",
  "mediaIssue.episodes": "Afsnit",
  "mediaIssue.requestedAction": "Ønsket handling",
  "mediaIssue.approvedAction": "Udført handling",
  "mediaIssue.executionError": "Fejl under udførelse",
  "mediaIssue.notStarted": "Ingen handling startet",
  "mediaIssue.blocked": "Markeret som dårlig",
  "mediaIssue.deleting": "Sletter",
  "mediaIssue.deleteFailed": "Sletning mislykkedes",
  "mediaIssue.noEligibleRelease": "Ingen egnet erstatningsudgivelse",
  "mediaIssue.downloadQueued": "Erstatningsdownload sat i kø",
  "mediaIssue.replacementImported": "Erstatning importeret",
  "mediaIssue.searching": "Søgning efter erstatning",
  "mediaIssue.delete": "Slet",
  "mediaIssue.deleteTitle": "Slet denne fil, og søg igen?",
  "mediaIssue.deleteHint":
    "Filen markeres som dårlig og slettes sammen med en eventuel kopi i dens downloadmappe. Scryer søger derefter efter en erstatning.",
  "mediaIssue.deleteRecycleHint":
    "Filen markeres som dårlig og flyttes til papirkurven sammen med en eventuel kopi i dens downloadmappe. Scryer søger derefter efter en erstatning.",
  "mediaIssue.deletePermanentHint":
    "Papirkurven er slået fra. Filen markeres som dårlig og slettes permanent sammen med en eventuel kopi i dens downloadmappe. Scryer søger derefter efter en erstatning.",
  "mediaIssue.deleteAndSearch": "Slet og søg",
  "mediaIssue.markBadKeepFile": "Markér som dårlig, behold fil",
  "mediaIssue.markBadTitle": "Markér denne fil som dårlig?",
  "mediaIssue.markBadHint":
    "Filen bliver på disken. Den samme fil importeres ikke igen for denne titel.",
  "mediaIssue.rejectTitle": "Afvis denne rapport?",
  "mediaIssue.hardLinkedPair":
    "Denne fil er hårdt linket til sin kopi i downloadmappen, så begge navne peger på de samme data. Sletning frigør kun pladsen, hvis begge navne fjernes. Slet begge navne, eller annuller.",
  "mediaIssue.deleteBothNames": "Slet begge navne",
  "mediaIssue.unexpectedPreviewScope":
    "Forhåndsvisningen identificerer ikke præcis én mediefil, så denne fil kan ikke slettes.",
  "mediaIssue.reviewSaved":
    "Gennemgang gemt. Skift til Alle rapporter for at se dens udførelsesstatus.",
  "mediaIssue.recycleBinUnavailable":
    "Papirkurven er slået til, men kan ikke bruges, så intet blev slettet. Kontrollér dens indstillinger, eller markér filen som dårlig, og behold den.",
  "mediaIssue.remediationUnavailable":
    "Denne rapport kan ikke bruges til den valgte handling.",
  "mediaIssue.reportedFileChanged":
    "Den rapporterede fil passer ikke længere til rapporten. Bed om en ny rapport for den aktuelle fil.",
  "mediaIssue.reject": "Afvis",
  "mediaIssue.rejectHint":
    "Filen markeres ikke som dårlig, og intet på disken ændres.",
  "subtitle.batchProgress":
    "Søger efter undertekster: {{completed}} af {{total}} behandlet.",
  "subtitle.batchCompleted":
    "Undertekstsøgning afsluttet: {{downloaded}} hentet, {{warnings}} elementer med advarsler.",
  "subtitle.batchRunFailed":
    "Undertekstsøgning mislykkedes. Se jobdetaljerne, og prøv igen.",
  "subtitle.batchSearch": "Søg efter undertekster",
  "subtitle.batchQueued": "Undertekstsøgning sat i kø i baggrunden.",
  "subtitle.batchFailed": "Kunne ikke sætte undertekstsøgning i kø.",
  "subtitle.batchSelectionInvalid":
    "Vælg mellem ét og 1000 afsnit fra samme serie.",
  "subtitle.batchLanguagesRequired":
    "Konfigurer ønskede undertekstsprog, før du søger.",
  "subtitle.batchAlreadyRunning":
    "En undertekstkørsel for afsnit kører allerede.",
  "subtitle.search": "Søg efter undertekster",
  "subtitle.searching": "Søger...",
  "subtitle.download": "Hent",
  "subtitle.downloading": "Henter...",
  "subtitle.noResults": "Ingen undertekster fundet",
  "subtitle.score": "Point",
  "subtitle.scoreWithValue": "Point: {{score}}",
  "subtitle.hearingImpaired": "HI",
  "subtitle.forced": "Tvungen",
  "subtitle.aiTranslated": "AI",
  "subtitle.machineTranslated": "Maskine",
  "subtitle.external": "Ekstern",
  "subtitle.manualSearch": "Manuel søgning",
  "subtitle.providersRequiredTitle": "Undertekstudbyder påkrævet",
  "subtitle.providersRequiredBody":
    "Tilføj og aktivér mindst én undertekstudbyder, før du søger efter undertekster.",
  "subtitle.providersRequiredAction": "Åbn undertekstudbydere",
  "subtitle.providerUnavailableTitle": "Undertekstjeneste ikke tilgængelig",
  "subtitle.providerUnavailableBody":
    "Undertekstjenesten er ikke tilgængelig for denne fil lige nu.",
  "subtitle.subtitlesDisabledTitle": "Hentning af undertekster er slået fra",
  "subtitle.subtitlesDisabledBody":
    "Slå hentning af undertekster til i undertekstindstillingerne, før du søger efter undertekster.",
  "subtitle.blocklist": "Blokeringsliste",
  "subtitle.blocklisted": "Undertekst føjet til blokeringslisten",
  "subtitle.deleted": "Undertekst slettet",
  "subtitle.onDisk": "På disken",
  "subtitle.releaseInfo": "Udgivelse",
  "subtitle.provider": "Udbyder",
  "subtitle.flags": "Flag",
  "subtitle.synced": "Synkroniseret",
  "settings.fillerPolicyLabel": "Politik for fyldafsnit",
  "settings.fillerPolicyDownloadAll": "Hent alle afsnit",
  "settings.fillerPolicySkipFiller": "Spring fyldafsnit over",
  "settings.recapPolicyLabel": "Politik for resuméafsnit",
  "settings.recapPolicyDownloadAll": "Hent alle afsnit",
  "settings.recapPolicySkipRecap": "Spring resuméafsnit over",
  "settings.releaseNumberingLabel": "Nummerering i udgivelser",
  "settings.releaseNumberingAuto": "Automatisk",
  "settings.releaseNumberingOfficial": "Officiel rækkefølge",
  "settings.releaseNumberingAlternate": "Alternativ rækkefølge",
  "settings.releaseNumberingDvd": "DVD-rækkefølge",
  "settings.releaseNumberingHelper":
    "Hvordan afsnitsnumre i udgivelsesnavne læses.",
  "settings.libraryNumberingLabel": "Nummerering i biblioteket",
  "settings.libraryNumberingOfficial": "Officielle sæsoner",
  "settings.libraryNumberingCommunity": "Fællesskabets sæsoner",
  "settings.libraryNumberingSameAsOfficial":
    "Samme som officiel for denne serie",
  "settings.libraryNumberingSwitchTitle":
    "Omdøb filer til den nye biblioteksnummerering",
  "settings.libraryNumberingSwitched": "Biblioteksnummerering ændret",
  "settings.monitorSpecialsLabel": "Overvåg specialafsnit og OVA'er",
  "settings.monitorSpecialsDescription":
    "Overvåg automatisk specialafsnit og OVA'er, når der tilføjes anime",
  "settings.interSeasonMoviesLabel": "Film mellem sæsoner",
  "settings.interSeasonMoviesDescription":
    "Opret handlingsposter for kanoniske film mellem sæsoner",
  "settings.monitorFillerMoviesLabel": "Overvåg fyldfilm",
  "settings.monitorFillerMoviesDescription":
    "Medtag film, der er klassificeret som fyld, i downloadkøen",
  "settings.importModeLabel": "Importtilstand",
  "settings.importModeDescription":
    "Vælg, om Scryer bevarer filen på downloadsiden eller fjerner den efter en verificeret import til biblioteket.",
  "settings.importModeHardlinkCopy": "Hårdt link/kopi",
  "settings.importModeMove": "Flyt",
  "settings.setPermissionsLinuxLabel": "Angiv Unix-tilladelser",
  "settings.setPermissionsLinuxDescription":
    "Anvend den konfigurerede filtilstand og gruppe ved Unix-importer. Numeriske grupper behandles som GID'er.",
  "settings.fileChmodLabel": "Fil-chmod",
  "settings.folderChmodLabel": "Mappe-chmod",
  "settings.chownGroupLabel": "Gruppeejer",
  "settings.fileChmodDeriveFromFolder": "Afled fra mappe-chmod",
  "settings.chmodPresetOwnerWriteEveryoneRead":
    "Ejer skriver, alle andre læser",
  "settings.chmodPresetOwnerGroupWriteOtherRead":
    "Ejer og gruppe skriver, andre læser",
  "settings.chmodPresetOwnerGroupWrite": "Ejer og gruppe skriver",
  "settings.chmodPresetOwnerWriteGroupRead": "Ejer skriver, gruppe læser",
  "settings.chmodPresetEveryoneWrite": "Alle skriver",
  "settings.chmodPresetCustom": "Brugerdefineret",
  "settings.sidecarFilesTitle": "Ledsagefiler",
  "settings.libraryFullHashBackfillTitle": "Hashing i baggrunden",
  "settings.libraryFullHashBackfillLabel": "Hash filer om natten",
  "settings.libraryFullHashBackfillDescription":
    "Læser hver fil i dette bibliotek én gang om natten for at registrere dens fulde indholdshash. Slå det fra for biblioteker på diske, du holder nedlukkede; en fils hash læses så kun, når en flytning, import eller kontrol kræver det.",
  "settings.libraryFullHashBackfillDisableTitle": "Slå natlig hashing fra?",
  "settings.libraryFullHashBackfillDisableWarning":
    "Hvis du deaktiverer dette, mindskes Scryers mulighed for at sikre, at visse filflytninger er 100 % sikre.",
  "settings.libraryFullHashBackfillDisableConfirm": "Slå fra",
  "settings.libraryFullHashBackfillEnabledStatus":
    "Natlig hashing er slået til for dette bibliotek.",
  "settings.libraryFullHashBackfillDisabledStatus":
    "Natlig hashing er slået fra for dette bibliotek.",
  "settings.identityStorageTitle": "Identitet og lager",
  "settings.mediaProfilesTitle": "Medieprofiler",
  "settings.mediaProfilesHelp":
    "Lad »Arv katalogets standard« stå for at følge kataloget, eller tilsidesæt pr. bibliotek. Den fastlagte værdi vises under hver kontrol.",
  "settings.importBehaviorTitle": "Importadfærd",
  "settings.libraryUnsavedChanges": "Ikke-gemte ændringer",
  "settings.nfoWriteOnImportLabel": "Skriv NFO ved import",
  "settings.nfoWriteOnImportDescription":
    "Skriv Kodi/Jellyfin/Emby-kompatible .nfo-metadatafiler ved siden af importerede medier; en eksisterende .nfo-fil overskrives aldrig",
  "settings.plexmatchWriteOnImportLabel": "Skriv .plexmatch ved import",
  "settings.plexmatchWriteOnImportDescription":
    "Skriv Plex-hintfiler for præcis matchning af serier uden gætteri ud fra navne",
  "settings.minAvailabilityLabel": "Minimum tilgængelighed",
  "settings.minAvailability.default": "Brug bibliotekets standard",
  "settings.minAvailability.announced": "Annonceret",
  "settings.minAvailability.in_cinemas": "I biografen",
  "settings.minAvailability.released": "Udgivet",
  "status.titleRequired": "Titel er påkrævet.",
  "status.facetRequired": "Facet er påkrævet.",
  "status.catalogAddSuccess": "{{name}} føjet til kataloget.",
  "status.catalogAddSuccessAutoSearch":
    "{{name}} føjet til kataloget. Automatisk søgning sat i kø.",
  "status.requestSubmitted": "Anmodning indsendt for {{name}}.",
  "status.queueSuccess": "{{name}} sat i kø",
  "status.primaryMovieFileUpdated": "Primær filmfil opdateret",
  "status.blocklistEntryCleared": "Blokeret udgivelse fjernet",
  "status.episodeFilesDeleteQueued":
    "Sletning af {{count}} afsnitsfiler sat i kø",
  "status.episodeFilesDeleteQueued.one":
    "Sletning af {{count}} afsnitsfil sat i kø",
  "status.episodeFilesDeleted": "{{count}} afsnitsfiler slettet",
  "status.episodeFilesDeleted.one": "{{count}} afsnitsfil slettet",
  "status.mediaFileDeleteQueued": "Sletning af mediefilen sat i kø",
  "status.mediaFileDeleted": "Mediefilen er slettet",
  "status.queuedLatest": "Nyeste udgivelse for {{name}} sat i kø",
  "status.nothingFound": "Ingen resultater fundet.",
  "status.searchingTvdb": "Søger i TVDB-metadata efter »{{query}}«.",
  "status.foundTvdb": "Fandt {{count}} TVDB-resultater.",
  "status.foundTvdb.one": "Fandt {{count}} TVDB-resultat.",
  "status.foundNzb": "Fandt {{count}} NZBGeek-resultater.",
  "status.foundNzb.one": "Fandt {{count}} NZBGeek-resultat.",
  "status.renamePreviewGenerated":
    "Forhåndsvisning af omdøbning klar. Filer, der kan omdøbes: {{renamable}} af {{total}}.",
  "status.renameQueued":
    "Omdøber i baggrunden; fremskridt vises under Aktivitet.",
  "status.releaseMissingCandidateToken":
    "Den valgte udgivelse mangler et verificeret kandidattoken.",
  "status.searchResultsExpired":
    "Søgeresultaterne er udløbet, søg venligst igen",
  "status.deleteCatalogConfirm":
    "Fjern {{name}} fra kataloget? Brug indstillingen nedenfor for også at fjerne lokale filer.",
  "status.bulkMonitorSuccess": "Titler overvåget: {{count}}.",
  "status.bulkMonitorPartial":
    "Titler overvåget: {{count}}; mislykkedes: {{failed}}.",
  "status.bulkMonitorFailed": "Kunne ikke overvåge de valgte titler.",
  "status.bulkUnmonitorSuccess": "Overvågning fjernet for titler: {{count}}.",
  "status.bulkUnmonitorPartial":
    "Overvågning fjernet for titler: {{count}}; mislykkedes: {{failed}}.",
  "status.bulkUnmonitorFailed":
    "Kunne ikke fjerne overvågning af de valgte titler.",
  "status.bulkTitleUpdateSuccess": "Titler opdateret: {{count}}.",
  "status.bulkTitleUpdatePartial":
    "Titler opdateret: {{count}}; mislykkedes: {{failed}}.",
  "status.bulkTitleUpdateFailed": "Kunne ikke opdatere de valgte titler.",
  "status.bulkDeletePreviewFailed":
    "Kunne ikke forberede forhåndsvisning af sletning for valgte titler: {{failed}}.",
  "status.bulkTitleDeleteFailed": "Kunne ikke slette de valgte titler.",
  "status.bulkRenamePreviewFailed":
    "Kunne ikke forhåndsvise omdøbninger for titler: {{failed}}.",
  "status.bulkRenameFailed": "Kunne ikke omdøbe de valgte titler.",
  "status.bulkRenameQueued":
    "Omdøber {{count}} titler i baggrunden; fremskridt vises under Aktivitet.",
  "status.bulkRenameQueued.one":
    "Omdøber {{count}} titel i baggrunden; fremskridt vises under Aktivitet.",
  "status.bulkRenameForbidden":
    "Du har ikke tilladelse til at omdøbe titler i alle de valgte biblioteker.",
  "status.titleMatchUpdated": "Match for {{name}} opdateret.",
  "status.languageChanged": "Brugerfladens sprog er sat til {{language}}.",
  "status.languageSaveFailed":
    "Sproget kunne ikke gemmes i din profil; andre browsere beholder deres nuværende sprog.",
  "status.catalogViewSaveFailed":
    "Dette layout kunne ikke gemmes i din profil; det gælder kun i denne browser.",
  "status.editingIndexer": "Redigerer indekseren {{name}}",
  "status.editingDownloadClient": "Redigerer downloadklienten {{name}}",
  "status.editingSubtitleProvider": "Redigerer undertekstudbyderen {{name}}",
  "status.deletingUser": "Slet brugeren {{name}}?",
  "status.deletingUserListsWarning":
    "De lister, brugeren følger, og deres synkroniseringshistorik slettes også.",
  "status.userDeleted": "Brugeren {{name}} er slettet.",
  "status.userLoginEnabled": "Login aktiveret for {{name}}.",
  "status.userLoginDisabled": "Login deaktiveret for {{name}}.",
  "status.deletingIndexer": "Slet indekseren {{name}}?",
  "status.deletingSubtitleProvider": "Slet undertekstudbyderen {{name}}?",
  "status.userRequired": "Brugernavn og adgangskode er påkrævet.",
  "status.passwordRequired": "Adgangskode er påkrævet.",
  "status.failedToCreate": "Kunne ikke oprette elementet.",
  "status.failedToDelete": "Kunne ikke slette elementet.",
  "status.failedToLoad": "Kunne ikke indlæse data.",
  "status.failedToUpdate": "Kunne ikke opdatere elementet.",
  "status.managePermissionsRequired":
    "»Administrer tilladelser« kræves for at redigere tilladelser.",
  "status.indexerCreated": "Indekser gemt.",
  "status.indexerUpdated": "Indekser opdateret.",
  "status.indexerSynced":
    "Indeksere administreret af {{name}} er synkroniseret.",
  "status.mismatchRecoveryQueued":
    "{{count}} elementer til genopretning efter uoverensstemmelse sat i kø.",
  "status.mismatchRecoveryQueued.one":
    "{{count}} element til genopretning efter uoverensstemmelse sat i kø.",
  "status.titleScanSuccess":
    "Scanning fuldført. {{imported}} importeret, {{skipped}} sprunget over, {{unmatched}} umatchet.",
  "status.titleMonitoringEnabled": "Overvågning af titel aktiveret.",
  "status.titleMonitoringDisabled": "Overvågning af titel deaktiveret.",
  "status.indexerDeleted": "Indekseren {{name}} er slettet.",
  "plugins.failure.invalidConfig":
    "Pluginnet kunne ikke bruge disse indstillinger. Kontrollér dem, og prøv igen.",
  "plugins.failure.authFailed":
    "Tjenesten afviste loginoplysningerne. Kontrollér API-nøglen, brugernavnet eller adgangskoden.",
  "plugins.failure.rateLimited":
    "Tjenesten bad Scryer om at sætte farten ned. Prøv igen om lidt.",
  "plugins.failure.upstreamUnavailable":
    "Tjenesten kunne ikke nås eller svarede ikke. Kontrollér adressen, og prøv igen.",
  "plugins.failure.unsupported": "Pluginnet understøtter ikke dette.",
  "plugins.failure.temporary":
    "Pluginnet stødte på et midlertidigt problem. Prøv igen om lidt.",
  "plugins.failure.permanent":
    "Anmodningen kunne ikke fuldføres. Et nyt forsøg hjælper ikke, før noget ændres.",
  "plugins.failure.hostFailure":
    "Pluginnet stoppede uventet. Scryer-loggen har detaljerne.",
  "plugins.failure.timedOut": "Pluginnet var for længe om at svare.",
  "plugins.failure.resourceLimit": "Pluginnet løb tør for hukommelse.",
  "plugins.failure.withDetail": "{{reason}} Detaljer: {{detail}}",
  "plugins.failure.invalidUsernamePassword":
    "Tjenesten afviste brugernavnet eller adgangskoden. Kontrollér begge, og prøv igen.",
  "plugins.failure.invalidApiKey":
    "Tjenesten afviste API-nøglen. Kontrollér nøglen, og prøv igen.",
  "plugins.failure.invalidPasskey":
    "Tjenesten afviste passkey'en. Kontrollér passkey'en, og prøv igen.",
  "plugins.failure.invalidCookie":
    "Tjenesten afviste sessionscookien. Kopiér en ny cookie fra din browser, og prøv igen.",
  "plugins.failure.captchaRequired":
    "Tjenesten beder om en CAPTCHA. Log ind én gang på dens websted, og prøv derefter igen.",
  "plugins.failure.twoFactorRequired":
    "Tjenesten kræver en tofaktorkode for dette login. Brug i stedet en API-nøgle eller en appadgangskode.",
  "plugins.failure.accountBanned":
    "Tjenesten har udelukket denne konto. Kontakt tjenesten for at løse det.",
  "plugins.failure.accountDisabled":
    "Tjenesten har deaktiveret denne konto. Kontrollér kontoen på tjenestens websted.",
  "plugins.failure.endpointNotFound":
    "Tjenesten kunne ikke findes på denne adresse. Kontrollér URL'en og basisstien.",
  "plugins.failure.tlsError":
    "En sikker forbindelse til tjenesten mislykkedes. Kontrollér adressen og dens certifikat.",
  "plugins.failure.invalidResponse":
    "Tjenesten sendte et svar, pluginnet ikke kunne læse. Kontrollér, at adressen peger på den rigtige tjeneste.",
  "plugins.failure.quotaExceeded":
    "Kontoen har brugt sin kvote hos tjenesten. Vent på, at den nulstilles, eller hæv grænsen.",
  "plugins.failure.itemNotFound": "Tjenesten har ikke længere dette element.",
  "plugins.failure.downloadRejected":
    "Downloadklienten afviste denne download.",
  "plugins.failure.pathNotWritable":
    "Pluginnet kunne ikke skrive til den konfigurerede mappe. Kontrollér, at den findes og er skrivbar.",
  "plugins.failure.unknown": "Pluginnet rapporterede et problem: {{code}}.",
  "status.testingIndexerConnection": "Tester forbindelse…",
  "status.indexerConnectionTestPassed": "Test af indekserforbindelse lykkedes.",
  "status.indexerConnectionTestFailed":
    "Test af indekserforbindelse mislykkedes.",
  "status.testingSubtitleProviderConnection":
    "Tester forbindelse til undertekstudbyder…",
  "status.subtitleProviderConnectionTestPassed":
    "Test af forbindelse til undertekstudbyder lykkedes.",
  "status.subtitleProviderConnectionTestFailed":
    "Test af forbindelse til undertekstudbyder mislykkedes.",
  "status.ruleCreated": "Regel gemt.",
  "status.ruleUpdated": "Regel opdateret.",
  "status.ruleDeleted": "Reglen {{name}} er slettet.",
  "status.ruleToggled": "Reglen {{name}} {{state}}.",
  "status.editingRule": "Redigerer reglen {{name}}",
  "status.deletingRule": "Slet reglen {{name}}?",
  "status.mediaServerCreated": "Medieserverforbindelse gemt.",
  "status.mediaServerRefreshSubscriptionFailed":
    "Medieserverforbindelsen er gemt, men disse abonnementer på biblioteksopdatering blev ikke oprettet: {{events}}. {{reason}}",
  "status.mediaServerUpdated": "Medieserverforbindelse opdateret.",
  "status.mediaServerDeleted": "Medieserveren {{name}} er slettet.",
  "status.plexServersDiscovered": "Plex-servere indlæst.",
  "status.editingMediaServer": "Redigerer medieserveren {{name}}",
  "status.deletingMediaServer": "Slet medieserveren {{name}}?",
  "status.testingMediaServerConnection": "Tester forbindelse til {{server}}…",
  "status.mediaServerConnectionTestPassed":
    "Test af forbindelse til {{server}} lykkedes.",
  "status.mediaServerConnectionTestFailed":
    "Test af forbindelse til {{server}} mislykkedes.",
  "status.downloadClientCreated": "Downloadklient gemt.",
  "status.downloadClientUpdated": "Downloadklient opdateret.",
  "status.downloadClientDeletedWithMappings":
    "Downloadklienten {{name}} er slettet. {{count}} indeksere er gået tilbage til Automatisk.",
  "status.downloadClientDeletedWithMappings.one":
    "Downloadklienten {{name}} er slettet. {{count}} indekser er gået tilbage til Automatisk.",
  "status.indexerDownloadClientMappingSaving":
    "Gemmer ruter for downloadklienter…",
  "status.indexerDownloadClientMappingSaved":
    "Ruter for downloadklienter gemt for {{name}}.",
  "status.testingDownloadClient": "Tester forbindelse til {{client}}…",
  "status.downloadClientConnectionTestPassed":
    "Test af forbindelse til {{client}} lykkedes.",
  "status.downloadClientConnectionTestFailed":
    "Test af forbindelse til {{client}} mislykkedes.",
  "status.autoSearchNoCandidates":
    "Ingen udgivelse fundet for {{name}}: ingen indekser returnerede en kandidat. Kontrollér indekserens rutekategorier og indekserens tilstand.",
  "status.autoSearchAllRejected":
    "Ingen udgivelse fundet for {{name}}: automatisk søgning afviste alle {{count}} kandidater. {{reasons}}",
  "status.autoSearchAllRejected.one":
    "Ingen udgivelse fundet for {{name}}: automatisk søgning afviste den eneste kandidat. {{reasons}}",
  "status.queueFailed": "Køhandlingen mislykkedes.",
  "status.grabFailed": "Hentningen mislykkedes.",
  "status.grabResultUnavailable":
    "Hentningen blev afsluttet, men resultatet er ikke længere tilgængeligt. Kontrollér downloadkøen.",
  "status.grabOutcomeUnknown":
    "Hentningen kunne ikke følges til ende. Kontrollér downloadkøen.",
  "status.apiError": "Anmodningen mislykkedes",
  "status.permissionDenied": "Du har ikke tilladelse til denne handling.",
  "user.created": "Brugeren {{name}} er oprettet.",
  "user.permissionsUpdated": "Tilladelser opdateret for {{name}}.",
  "user.passwordUpdated": "Adgangskode opdateret for {{name}}.",
  "user.mfaReset": "Godkendelsesfaktorer nulstillet for {{name}}.",
  "profile.accountInfo": "Konto",
  "profile.appearance": "Udseende",
  "profile.facetVisibility": "Medietyper",
  "profile.facetVisibilityDescription":
    "Vælg, hvilke medietyper der vises i navigation, opdagelse, søgning og vælgere. Titler, du allerede har, kan stadig nås.",
  "profile.facetVisibilityLastVisible":
    "Mindst én medietype skal forblive synlig.",
  "profile.facetVisibilityDisabledByAdmin":
    "En administrator har slået denne medietype fra for alle.",
  "profile.facetVisibilitySaved": "Præference for medietyper gemt.",
  "profile.appearanceDescription":
    "Tilpas, hvordan Scryer ser ud for din konto.",
  "profile.highlightColor": "Fremhævningsfarve",
  "profile.highlightColorHelp":
    "Bruges til markering, aktiv navigation, mærkater og primære handlinger.",
  "profile.highlightColorCustom": "Brugerdefineret farve",
  "profile.highlightColorModel": "Farvemodel",
  "profile.highlightColorApply": "Anvend farve",
  "profile.highlightColorCancel": "Annuller",
  "profile.highlightColorSaved": "Fremhævningsfarve opdateret.",
  "profile.highlightColorSaveFailed": "Kunne ikke opdatere fremhævningsfarven.",
  "color.indigo": "Indigo",
  "color.violet": "Violet",
  "color.sky": "Himmel",
  "color.teal": "Blågrøn",
  "color.emerald": "Smaragd",
  "color.green": "Grøn",
  "color.cyan": "Cyan",
  "color.rose": "Rosa",
  "color.red": "Rød",
  "color.fuchsia": "Fuchsia",
  "color.magenta": "Magenta",
  "color.crab": "Krabbe",
  "profile.changePassword": "Skift adgangskode",
  "profile.currentPassword": "Nuværende adgangskode",
  "profile.newPassword": "Ny adgangskode",
  "profile.confirmPassword": "Bekræft adgangskode",
  "profile.passwordMismatch": "Adgangskoderne er ikke ens",
  "profile.passwordUpdated": "Adgangskoden er opdateret.",
  "profile.passkeys": "Adgangsnøgler",
  "profile.passkeysDescription":
    "Tilføj eller fjern adgangsnøgler for hurtigere login på dine enheder.",
  "profile.passkeyAdd": "Tilføj adgangsnøgle",
  "profile.passkeyAdding": "Tilføjer adgangsnøgle…",
  "profile.passkeyLabel": "Adgangsnøgle",
  "profile.passkeyCreatedAt": "Oprettet",
  "profile.passkeyLastUsedAt": "Sidst brugt",
  "profile.passkeyNeverUsed": "Aldrig brugt",
  "profile.passkeyAdded": "Adgangsnøgle tilføjet.",
  "profile.passkeyDeleted": "Adgangsnøgle slettet.",
  "profile.passkeyDeleteConfirmTitle": "Slet adgangsnøgle?",
  "profile.passkeyDeleteConfirmDescription":
    "Denne adgangsnøgle kan ikke længere bruges til at logge ind på din konto.",
  "profile.passkeyDeleteFailed": "Kunne ikke slette adgangsnøglen.",
  "profile.passkeyOperationFailed": "Anmodning om adgangsnøgle mislykkedes.",
  "profile.totp": "Godkendelsesapp",
  "profile.totpDescription":
    "Brug en engangskode fra 1Password eller en anden godkendelsesapp til ekstra verificering.",
  "profile.totpStartEnrollment": "Konfigurer godkendelsesapp",
  "profile.totpOpenSetupLink": "Åbn konfigurationslink",
  "profile.totpSecret": "Konfigurationsnøgle",
  "profile.totpCode": "Engangskode",
  "profile.totpVerifyAndEnable": "Verificer og aktivér",
  "profile.totpEnabled": "Godkendelsesapp aktiveret.",
  "profile.totpDisabled": "Godkendelsesapp frakoblet.",
  "profile.totpEnabledAt": "Aktiveret",
  "profile.totpLastUsedAt": "Sidst brugt",
  "profile.totpRecoveryRemaining": "Resterende gendannelseskoder",
  "profile.totpRecoveryCodes": "Gendannelseskoder",
  "profile.totpActionDescription":
    "Indtast en kode fra godkendelsesappen for at administrere den.",
  "profile.totpDisable": "Frakobl godkendelsesapp",
  "profile.totpRegenerateRecoveryCodes": "Nye gendannelseskoder",
  "profile.totpRecoveryCodesRegenerated":
    "Gendannelseskoderne er genereret igen.",
  "profile.totpOperationFailed": "Anmodning til godkendelsesappen mislykkedes.",
  "profile.linkedAccountsEmpty":
    "Der er endnu ikke tilknyttet nogen eksterne konti.",
  "profile.linkedAccountsLoadFailed": "Kunne ikke indlæse tilknyttede konti.",
  "profile.linkAccountLoadFailed":
    "Kunne ikke indlæse valgmuligheder for tilknytning.",
  "profile.linkedAccountConnection": "Forbindelse",
  "profile.linkedAccountUnknownConnection": "Ukendt forbindelse",
  "profile.linkedAccountStatus": "Status",
  "profile.linkJellyfinAccount": "Tilknyt Jellyfin/Silo",
  "profile.linkPlexAccount": "Tilknyt Plex",
  "profile.linkAccountConnection": "Forbindelse",
  "profile.linkAccountUsername": "Brugernavn",
  "profile.linkAccountChooseAccount": "Vælg en konto",
  "profile.linkAccountAlreadyLinked": "{{username}} (allerede tilknyttet)",
  "profile.linkAccountPassword": "Adgangskode",
  "profile.linkAccountPasswordlessHint":
    "Lad feltet være tomt, hvis denne Jellyfin-konto ikke har en adgangskode. Konti uden adgangskode kan tilknyttes, men kan ikke bruges til at logge ind på Scryer.",
  "profile.linkAccountSubmit": "Tilknyt konto",
  "profile.linkAccountCancel": "Annuller",
  "profile.linkAccountNoConnections": "Ingen egnet forbindelse tilgængelig.",
  "profile.linkAccountLinked": "Ekstern konto tilknyttet.",
  "profile.linkAccountFailed": "Kunne ikke tilknytte ekstern konto.",
  "profile.signInWithPlexToLink": "Log ind med Plex",
  "profile.unlinkAccount": "Fjern tilknytning",
  "profile.linkedAccountUnlinked": "Tilknyttet konto fjernet.",
  "profile.linkedAccountUnlinkFailed":
    "Kunne ikke fjerne tilknytningen af kontoen.",
  "auth.signIn": "Log ind",
  "auth.signingIn": "Logger ind…",
  "auth.username": "Brugernavn",
  "auth.password": "Adgangskode",
  "auth.totpCode": "Engangskode",
  "auth.signInFailedGeneric":
    "Login mislykkedes. Kontrollér dine loginoplysninger, og prøv igen.",
  "auth.signInRateLimited":
    "For mange loginforsøg. Vent et øjeblik, og prøv igen.",
  "auth.signInWithScryerPassword": "Log ind med Scryer-adgangskode",
  "auth.signInWithJellyfin": "Log ind med Jellyfin/Silo",
  "auth.jellyfinFailed": "Login med Jellyfin mislykkedes.",
  "auth.signInWithPlex": "Log ind med Plex",
  "auth.plexFailed": "Login med Plex mislykkedes.",
  "auth.plexPinFlowPending": "Fuldfør login i Plex-vinduet.",
  "auth.passkeySigningIn": "Logger ind med adgangsnøgle…",
  "auth.passkeyUnsupported": "Denne browser understøtter ikke adgangsnøgler.",
  "auth.passkeyCancelled": "Anmodningen om adgangsnøgle blev annulleret.",
  "auth.totpCodeRequired":
    "Indtast din engangskode til Scryer for at fuldføre login.",
  "auth.mfaSetupTitle": "Konfigurer MFA i Scryer",
  "auth.mfaSetupDescription":
    "Dit login lykkedes. Konfigurer engangskoder til Scryer nu, så fremtidige login kan verificeres.",
  "auth.mfaSetupStartFailed": "Kunne ikke starte konfiguration af MFA.",
  "auth.mfaSetupCompleteFailed": "Kunne ikke fuldføre konfiguration af MFA.",
  "auth.mfaSetupCancel": "Tilbage til login",
  "auth.mfaRecoveryCodesDescription":
    "Gem disse gendannelseskoder et sikkert sted. Hver kode kan bruges én gang, hvis du ikke har adgang til din godkendelsesapp.",
  "auth.continue": "Fortsæt",
  "auth.logoutButton": "Log ud",
  "nav.wanted": "Ønskede",
  "nav.requests": "Anmodninger",
  "requests.empty": "Ingen ventende anmodninger for dette filter.",
  "requests.emptyMine": "Ingen anmodninger for dette filter.",
  "requests.mode.admin": "Kø",
  "requests.mode.mine": "Mine",
  "requests.approve": "Godkend",
  "requests.approveTitle": "Godkend anmodning",
  "requests.approvedQualityProfile": "Godkendt kvalitetsprofil",
  "requests.approvedMonitorType": "Godkendt overvågning",
  "requests.dismiss": "Afvis",
  "requests.reopen": "Genåbn",
  "requests.requesterFilter.label": "Anmoder",
  "requests.requesterFilter.all": "Alle anmodere",
  "status.requestReopened": "Anmodningen om {{name}} er genåbnet.",
  "requests.modify": "Rediger",
  "requests.modifyTitle": "Rediger anmodning",
  "requests.saveChanges": "Gem ændringer",
  "requests.cancelRequest": "Annuller anmodning",
  "requests.requesters": "Anmodere",
  "requests.requestedQualityProfile": "Ønsket kvalitetsprofil",
  "requests.requestedAudioLanguages": "Ønskede lydsprog",
  "requests.requestedRequiredAudio": "Påkrævet: {{languages}}",
  "requests.requestedPreferredAudio": "Foretrukket: {{languages}}",
  "requests.requestedMonitorType": "Ønsket overvågning",
  "requests.libraryDefaultProfile": "Bibliotekets standard",
  "requests.updated": "Opdateret",
  "requests.status.pending": "Venter",
  "requests.status.approved": "Godkendt",
  "requests.status.canceled": "Annulleret",
  "status.requestApproved": "{{name}} er godkendt.",
  "status.requestApprovedSearchFailed":
    "{{name}} er godkendt, men søgningen efter ønskede blev ikke sat i kø: {{error}}",
  "status.requestDismissed": "Anmodningen om {{name}} er afvist.",
  "status.requestUpdated": "Anmodningen om {{name}} er opdateret.",
  "status.requestCanceled": "Anmodningen om {{name}} er annulleret.",
  "wanted.title": "Ønskede elementer",
  "wanted.refreshing": "Opdaterer…",
  "wanted.filterTitle": "Titelfilter",
  "wanted.filterTitlePlaceholder": "Filtrer titler…",
  "wanted.totalCount": "{{count}} elementer",
  "wanted.totalCount.one": "{{count}} element",
  "wanted.colTitle": "Titel",
  "wanted.colType": "Type",
  "wanted.colStatus": "Status",
  "wanted.colConvergence": "Konvergens",
  "wanted.colLastSearch": "Seneste søgning",
  "wanted.colIndexers": "Indeksere",
  "wanted.convergence.searching": "Søger {{covered}}/{{routed}}",
  "wanted.convergence.converged": "Overvåger RSS",
  "wanted.convergence.convergedHint":
    "Alle indeksere er gennemsøgt – nye udgivelser kommer via RSS. Kør en søgning for at kontrollere igen.",
  "wanted.convergence.deferred": "Venter på indekserkvote",
  "wanted.convergence.deferredHint":
    "Alle resterende indeksere holder pause eller har brugt deres kvote; søgningen genoptages automatisk.",
  "wanted.convergence.queuedHot": "I kø · nylig",
  "wanted.convergence.queuedCold": "I kø · lang hale",
  "wanted.searchJobStarted": "Søgning startet.",
  "wanted.searchJobProgress":
    "{{processed}}/{{total}} søgetrin fuldført. {{title}}",
  "wanted.searchNoEligibleWork":
    "Ingen overvågede elementer skal hentes eller opgraderes.",
  "wanted.searchNoAcceptableReleases":
    "Søgningen er fuldført; der blev ikke fundet nogen acceptable udgivelser.",
  "wanted.searchSnapshotMissing":
    "Svaret på søgningen var ufuldstændigt. Se Aktivitet, før du prøver igen.",
  "wanted.searchInvalidSeason":
    "Denne sæson kunne ikke identificeres. Opdater titlen, og prøv igen.",
  "wanted.searchJobComplete":
    "Søgning afsluttet: {{processed}} søgt, {{grabbed}} hentet, {{failed}} mislykkedes.",
  "wanted.searchJobCancelled":
    "Søgningen blev annulleret. Behandlet: {{processed}}, hentet: {{grabbed}}.",
  "wanted.colPhase": "Fase",
  "wanted.colLatestDecision": "Seneste beslutning",
  "wanted.colScore": "Point",
  "wanted.searchNow": "Søg nu",
  "wanted.pause": "Sæt på pause",
  "wanted.resume": "Genoptag",
  "wanted.actionRecoverMismatch": "Genopret uoverensstemmelse",
  "wanted.status.wanted": "Ønsket",
  "wanted.status.grabbed": "Hentet",
  "wanted.status.completed": "Fuldført",
  "wanted.status.paused": "På pause",
  "wanted.type.movie": "Film",
  "wanted.type.episode": "Afsnit",
  "wanted.type.seriesMovie": "Seriefilm",
  "wanted.decision.eligible": "Egnet",
  "wanted.decision.titleMismatch": "Titlen passer ikke",
  "wanted.decision.titleYearMismatch": "Andet år",
  "wanted.decision.episodicReleaseForMovie": "Afsnit, ikke en film",
  "wanted.decision.episodeMismatch": "Afsnittet passer ikke",
  "wanted.decision.categoryMismatch": "Kategorien passer ikke",
  "wanted.decision.ambiguousIdentity": "Tvetydig identitet",
  "wanted.decision.qualityBlocked": "Kvalitet blokeret",
  "wanted.decision.episodeAvailabilityBlocked": "Venter på sendedato",
  "wanted.decision.minimumSeeders": "For få seedere",
  "wanted.decision.packBelowMissingThreshold":
    "Pakke under grænsen for manglende",
  "wanted.decision.packForSingleEpisode": "Pakke til et enkelt afsnit",
  "wanted.decision.upgradeRejected": "Opgradering afvist",
  "wanted.decision.pendingDelay": "Afventer forsinkelse",
  "wanted.decision.alreadyActive": "Allerede aktiv",
  "wanted.decision.queuedItemBlocksUpgrade": "Venter på den aktuelle download",
  "wanted.decision.acceptInitial": "Accepter første",
  "wanted.decision.acceptUpgrade": "Accepter opgradering",
  "wanted.decision.rejectInsufficientDelta": "Utilstrækkelig forskel",
  "wanted.decision.rejectCooldown": "Ventetid",
  "wanted.decision.rejectNotAllowed": "Ikke tilladt",
  "wanted.loadingDecisions": "Indlæser udgivelsesbeslutninger…",
  "wanted.noDecisions":
    "Der er endnu ikke registreret nogen udgivelsesbeslutninger.",
  "wanted.standby": "Reserve · {{count}}",
  "wanted.standbyTooltip":
    "{{count}} gemte kandidater forsøges, hvis den aktuelle hentning mislykkes.",
  "wanted.standbyTooltip.one":
    "{{count}} gemt kandidat forsøges, hvis den aktuelle hentning mislykkes.",
  "wanted.standbyScopeNote":
    "Tæller rækker knyttet til dette omfang; sæsonpakker tælles på sæsonens ankerafsnit.",
  "wanted.loadingStandby": "Indlæser gemte kandidater…",
  "wanted.standbyCandidates": "Reservekandidater · {{count}}",
  "wanted.downloadStandby": "Hent",
  "wanted.downloadStandbyLabel": "Hent {{name}}",
  "wanted.standbyConflictTitle": "Downloads er allerede i gang",
  "wanted.standbyConflictDescription":
    "Sæt {{name}} i kø sammen med disse downloads, eller annuller dem, og sæt den i kø i stedet.",
  "wanted.standbyQueue": "Sæt i kø",
  "wanted.standbyQueuedRefreshFailed":
    "Udgivelsen blev sat i kø, men listen kunne ikke opdateres. Opdater siden for at se den aktuelle status.",
  "wanted.standbyCancelAndQueue": "Annuller og sæt i kø",
  "wanted.standbyQueuedCancelFailed":
    "Udgivelsen blev sat i kø, men {{count}} modstridende downloads kunne ikke annulleres og kører stadig.",
  "wanted.standbyQueuedCancelFailed.one":
    "Udgivelsen blev sat i kø, men {{count}} modstridende download kunne ikke annulleres og kører stadig.",
  "wanted.standbyRank": "Rang {{rank}}",
  "wanted.standbyIndexer": "Indekser",
  "wanted.standbySize": "Størrelse",
  "wanted.standbySeeders": "Seedere",
  "wanted.standbyScore": "Point",
  "wanted.standbyAge": "Alder",
  "wanted.seasonPack": "Sæsonpakke",
  "wanted.noStandbyCandidates": "ingen reservekandidater",
  "wanted.noItems": "Ingen ønskede elementer fundet.",
  "wanted.context.movie": "Ønsket film",
  "wanted.context.episode": "Ønsket afsnit",
  "wanted.context.seasonEpisode": "Ønsket afsnit i sæson {{seasonNumber}}",
  "wanted.context.seriesMovie": "Ønsket seriefilm",
  "wanted.prev": "Forrige",
  "wanted.next": "Næste",
  "wanted.timeNow": "nu",
  "wanted.timeHoursMinutes": "{{hours}} t {{minutes}} m",
  "wanted.timeMinutes": "{{minutes}} m",
  "wanted.decRelease": "Udgivelse",
  "wanted.decDecision": "Beslutning",
  "wanted.decScore": "Point",
  "wanted.decDelta": "Forskel",
  "wanted.decSize": "Størrelse",
  "wanted.decDate": "Dato",
  "wanted.scoreBreakdown": "Pointfordeling",
  "wanted.tabWanted": "Ønskede elementer",
  "wanted.tabCutoff": "Kvalitetsgrænse ikke nået",
  "wanted.tabWaiting": "Venter",
  "waiting.title": "Venter på tilgængelighed",
  "waiting.noItems": "Ingen overvågede film venter på at blive tilgængelige.",
  "cutoff.title": "Opgraderinger",
  "cutoff.searchAll": "Søg i alle",
  "cutoff.searchProgress": "Søger {{current}} af {{total}}…",
  "cutoff.colTitleEpisode": "Titel/afsnit",
  "cutoff.colCurrentQuality": "Nuværende",
  "cutoff.colTargetQuality": "Mål",
  "cutoff.noItems":
    "Alle overvågede film og afsnit opfylder kvalitetsgrænsen i deres kvalitetsprofil.",
  "cutoff.totalCount": "{{count}} elementer under kvalitetsgrænsen",
  "cutoff.totalCount.one": "{{count}} element under kvalitetsgrænsen",
  "cutoff.filterFacet": "Type",
  "cutoff.allFacets": "Alle typer",
  "settings.notifications": "Notifikationer",
  "settings.notificationChannels": "Kanaler",
  "settings.notificationSubscriptions": "Abonnementer",
  "settings.notificationChannelCreate": "Tilføj kanal",
  "settings.notificationChannelCreateNew": "Opret ny kanal",
  "settings.notificationChannelUpdate": "Opdater kanal",
  "settings.notificationSubscriptionCreate": "Tilføj abonnement",
  "settings.notificationSubscriptionCreateNew": "Opret nyt abonnement",
  "settings.notificationSubscriptionUpdate": "Opdater abonnement",
  "settings.notificationChannelConfirmDiscardTitle":
    "Kassér de aktuelle ændringer i kanalen?",
  "settings.notificationChannelConfirmDiscardDescription":
    "Dine aktuelle ændringer i notifikationskanalen går tabt.",
  "settings.notificationSubscriptionConfirmDiscardTitle":
    "Kassér de aktuelle ændringer i abonnementet?",
  "settings.notificationSubscriptionConfirmDiscardDescription":
    "Dine aktuelle ændringer i notifikationsabonnementet går tabt.",
  "settings.notificationNoChannels": "Ingen notifikationskanaler konfigureret.",
  "settings.notificationNoSubscriptions":
    "Ingen notifikationsabonnementer konfigureret.",
  "settings.notificationEventType": "Hændelsestype",
  "settings.notificationScope": "Omfang",
  "settings.notificationScope.global": "Globalt",
  "settings.notificationScope.facet": "Facet",
  "settings.notificationScope.title": "Titel",
  "settings.notificationScopeId": "Omfangs-id",
  "settings.notificationScopeIdPlaceholderTitle": "Titel-id",
  "settings.notificationChannel": "Kanal",
  "settings.notificationTest": "Test",
  "settings.notificationTestSuccess": "Testnotifikation sendt.",
  "settings.notificationTestFailed": "Testnotifikation mislykkedes.",
  "settings.notificationProviderType": "Udbydertype",
  "settings.notificationNoProviders":
    "Ingen notifikationsplugins installeret. Installer først et notifikationsplugin fra siden Plugins.",
  "settings.notificationJellyfinSubscriptionHint":
    "»Import fuldført« er den sædvanlige udløser for en Jellyfin/Silo-scanning efter import. Kun Jellyfin/Silo-hændelser, der kan opdatere biblioteket, er tilgængelige her.",
  "settings.notificationEvent.grab": "Udgivelse hentet",
  "settings.notificationEvent.download": "Download mislykkedes",
  "settings.notificationEvent.upgrade": "Opgradering importeret",
  "settings.notificationEvent.importComplete": "Import fuldført",
  "settings.notificationEvent.importRejected": "Import afvist",
  "settings.notificationEvent.rename": "Fil omdøbt",
  "settings.notificationEvent.titleAdded": "Titel tilføjet",
  "settings.notificationEvent.titleDeleted": "Titel slettet",
  "settings.notificationEvent.titleMoved": "Titel flyttet",
  "settings.notificationEvent.fileDeleted": "Fil slettet",
  "settings.notificationEvent.fileDeletedForUpgrade":
    "Fil slettet for opgradering",
  "settings.notificationEvent.fileRestored": "Fil gendannet",
  "settings.notificationEvent.postProcessingCompleted":
    "Efterbehandling fuldført",
  "settings.notificationEvent.subtitleDownloaded": "Undertekst hentet",
  "settings.notificationEvent.subtitleSearchFailed":
    "Undertekstsøgning mislykkedes",
  "settings.notificationEvent.mediaRequestSubmitted": "Medieanmodning indsendt",
  "settings.notificationEvent.mediaRequestApproved": "Medieanmodning godkendt",
  "settings.notificationEvent.mediaRequestRejected": "Medieanmodning afvist",
  "settings.notificationEvent.mediaRequestCanceled":
    "Medieanmodning annulleret",
  "settings.notificationEvent.healthIssue": "Tilstandsproblem",
  "settings.notificationEvent.healthRestored": "Tilstand genoprettet",
  "settings.notificationEvent.applicationUpdate": "Programopdatering",
  "settings.notificationEvent.manualInteractionRequired":
    "Manuel handling påkrævet",
  "settings.notificationEvent.test": "Testnotifikation",
  "settings.notificationEvent.listTitleAdded": "Liste tilføjede titel",
  "settings.notificationEvent.listRequestSubmitted": "Listeanmodning indsendt",
  "settings.notificationEvent.listItemHeld": "Listeelement tilbageholdt",
  "settings.notificationEvent.listTitleLeft": "Titel forlod liste",
  "settings.notificationEvent.listSyncFailed":
    "Listesynkronisering mislykkedes",
  "settings.notificationEvent.listUnfollowed": "Liste ikke længere fulgt",
  "status.notificationChannelCreated": "Notifikationskanal gemt.",
  "status.notificationChannelUpdated": "Notifikationskanal opdateret.",
  "status.notificationChannelDeleted":
    "Notifikationskanalen {{name}} er slettet.",
  "status.notificationSubscriptionCreated": "Notifikationsabonnement gemt.",
  "status.notificationSubscriptionUpdated":
    "Notifikationsabonnement opdateret.",
  "status.notificationSubscriptionDeleted": "Notifikationsabonnement slettet.",
  "status.editingNotificationChannel": "Redigerer kanalen {{name}}",
  "status.deletingNotificationChannel": "Slet notifikationskanalen {{name}}?",
  "status.editingNotificationSubscription": "Redigerer abonnement",
  "status.deletingNotificationSubscription":
    "Slet dette notifikationsabonnement?",
  "wanted.tabPending": "Venter",
  "pending.title": "Ventende udgivelser",
  "pending.noItems": "Ingen ventende udgivelser.",
  "pending.colRelease": "Udgivelse",
  "pending.colScore": "Point",
  "pending.colSize": "Størrelse",
  "pending.colIndexer": "Indekser",
  "pending.colAddedAt": "Tilføjet",
  "pending.colDelayUntil": "Tilgængelig",
  "pending.colReason": "Årsag",
  "pending.colRole": "Rolle",
  "pending.role.primary": "Primær",
  "pending.role.fallback": "Reserve",
  "pending.status.needsReview": "Kræver gennemgang",
  "pending.phase.needsReview": "Gennemgang",
  "pending.forceGrab": "Hent nu",
  "pending.dismiss": "Afvis",
  "pending.grabbed": "Udgivelse hentet.",
  "pending.grabRejected":
    "Hentning afvist – udgivelsen er blokeret eller ikke tilgængelig.",
  "pending.dismissed": "Udgivelse afvist.",
  "setup.welcomeTitle": "Velkommen til Scryer",
  "setup.welcomeDescription":
    "Lad os konfigurere det vigtigste, så du kan komme i gang.",
  "setup.freshSetup": "Konfigurer fra bunden",
  "setup.freshSetupDescription":
    "Konfigurer mediestier, installer udbydere som qBittorrent, og tilføj klienter og indeksere trin for trin.",
  "setup.importSetup": "Importer fra Sonarr/Radarr",
  "setup.importSetupDescription":
    "Overfør din eksisterende konfiguration til Scryer.",
  "setup.restoreSetup": "Gendan fra sikkerhedskopi",
  "setup.restoreSetupDescription":
    "Upload en Scryer-sikkerhedskopipakke, og gendan denne nye instans.",
  "setup.stepPersona": "Persona",
  "setup.stepMediaPaths": "Mediestier",
  "setup.stepPlugins": "Plugins",
  "setup.stepDownloadClient": "Downloadklient",
  "setup.stepIndexer": "Indekser",
  "setup.stepSummary": "Oversigt",
  "setup.stepConnect": "Tilslut",
  "setup.stepRestore": "Gendan",
  "setup.restoreTitle": "Gendan fra en sikkerhedskopipakke",
  "setup.restoreDropTargetTitle": "Træk og slip en sikkerhedskopipakke her",
  "setup.restoreDropTargetFormats":
    "Kun krypterede .enc-sikkerhedskopier understøttes.",
  "setup.restoreSelectFile": "Vælg fil",
  "setup.restoreClearFile": "Ryd valg",
  "setup.restoreNoFile": "Vælg en sikkerhedskopipakke for at fortsætte.",
  "setup.restorePasswordRequired":
    "Indtast pakkens adgangskode, før du fortsætter.",
  "setup.restoreInspect": "Undersøg pakke",
  "setup.restoreApply": "Gendan nu",
  "setup.restoreChooseAnother": "Vælg en anden pakke",
  "setup.restoreSummaryTitle": "Pakkens indhold",
  "setup.restoreConfirmDescription":
    "Dette erstatter databasen fra den nye opsætning, skriver gendannede instanshemmeligheder og genstarter Scryer i den gendannede instans.",
  "setup.restoreRefusal.deadlineExceeded":
    "Gendannelsen overskred sin grænse på én time og blev stoppet sikkert. Prøv igen.",
  "setup.restoreRefusal.maintenanceActive":
    "En gendannelse eller genopretning er allerede i gang. Vent, til den er færdig.",
  "setup.restoreRefusal.interrupted":
    "Gendannelsen blev afbrudt, før den var færdig. Prøv igen.",
  "setup.restoreRefusal.attemptNotFound":
    "Dette gendannelsesforsøg findes ikke længere. Start gendannelsen igen.",
  "setup.restoreRefusal.recoveryRequired":
    "Det kunne ikke bekræftes, at gendannelsen var sikker. Se serverloggene, før du prøver igen.",
  "setup.restoreRefusal.operationInvalid":
    "Gendannelsesanmodninger skal sendes alene. Genindlæs siden, og prøv igen.",
  "setup.restoreRefusal.restartFailed":
    "Gendannelsen blev forberedt, men Scryer kunne ikke genstarte i den. »Prøv gendannelse igen« kører genstarten igen uden at klargøre sikkerhedskopien to gange, eller genstart Scryer for at afslutte.",
  "setup.restoreCreatedAt": "Oprettet",
  "setup.restoreSourceVersion": "Kildeversion",
  "setup.restoreSourceEngine": "Kildemotor",
  "setup.restoreMigrationKey": "Kildens migreringsnøgle",
  "setup.restoreTotalRows": "Rækker i alt",
  "setup.personaTitle": "Kvalitetspræferencer",
  "setup.personaDescription":
    "Vælg et kvalitetsmål og et pointfokus for hver indholdstype.",
  "setup.facetMovies": "Film",
  "setup.facetSeries": "Serier",
  "setup.facetAnime": "Anime",
  "setup.qualityTarget": "Kvalitet",
  "setup.scoringFocus": "Persona",
  "setup.personaBalancedDesc":
    "Fornuftige standarder til de fleste opsætninger. God kvalitet uden at jagte remux-udgivelser.",
  "setup.personaAudiophileDesc":
    "Maksimal troskab. Prioriterer BluRay, remux, tabsfri lyd, HDR og store filer.",
  "setup.personaEfficientDesc":
    "Bedste kvalitet pr. GB. Foretrækker x265, WEB-DL og kompakte kodninger.",
  "setup.personaCompatibleDesc":
    "Afspilles på alt. H.264 frem for H.265, undgår Dolby Vision, bred enhedsunderstøttelse.",
  "setup.pluginsTitle": "Installer de udbydere, du vil bruge",
  "setup.pluginsDescription":
    "Nogle tjenester, som qBittorrent, tilføjes som plugins, før de kan konfigureres i Scryer.",
  "setup.pluginsBuiltInTitle": "Allerede inkluderet",
  "setup.pluginsBuiltInDescription":
    "NZBGet og SABnzbd kan konfigureres uden at installere noget ekstra.",
  "setup.pluginsAvailableHint":
    "Installer de officielle plugins, du har tænkt dig at bruge på denne vært. Du kan stadig ændre dem senere under Indstillinger.",
  "setup.pluginsNoneFound":
    "Der blev ikke fundet nogen plugins. Opdater registret, eller fortsæt med indbyggede udbydere.",
  "setup.recommendedHeading": "Anbefalet",
  "setup.recommendedHint":
    "De plugins, de fleste opsætninger har brug for. Installer dem, der passer til, hvordan du bruger Scryer.",
  "setup.recommendedArchiveTitle": "Arkivudpakning",
  "setup.recommendedArchiveReason":
    "Installer, hvis du bruger torrents eller henter undertekster. Begge kommer ofte pakket i RAR- eller ZIP-arkiver.",
  "setup.recommendedQbittorrentTitle": "qBittorrent",
  "setup.recommendedSubtitlesTitle": "Undertekster",
  "setup.recommendedSubtitlesReason":
    "Installer, hvis Scryer administrerer dine undertekster. Enhanced Sync tilpasser undertekster til din video, OpenSubtitles dækker film og tv, og Jimaku og AnimeTosho dækker anime.",
  "setup.recommendedAdvancedIndexersTitle": "Avancerede indeksere",
  "setup.recommendedAdvancedIndexersReason":
    "Installer, hvis du bruger Prowlarrs mere komplekse indeksere, dem der er bygget på dens Cardigann-motor.",
  "setup.recommendedMediaServerTitle": "Medieserver",
  "setup.recommendedMediaServerReason":
    "Opdaterer din medieserver, når Scryer importerer noget. Vælg den, du bruger.",
  "setup.rulePacksHeading": "Regelpakker",
  "setup.rulePacksHint":
    "Pointregler fra fællesskabet, der hjælper Scryer med at vælge den bedste udgivelse. Du kan justere dem senere under Indstillinger → Regler.",
  "setup.rulePackTrashTitle": "TRaSH Guides",
  "setup.rulePackTrashReason":
    "Giver udgivelser point efter TRaSH Guides' anbefalinger for udgivelsesgrupper, lyd, HDR, størrelse og uønskede udgivelser.",
  "setup.rulePackSeadexTitle": "SeaDex",
  "setup.rulePackSeadexReason":
    "Slå til, hvis du samler på anime. Foretrækker de udgivelser, SeaDex angiver som de bedste tilgængelige.",
  "setup.rulePackUnavailable":
    "Ikke tilgængelig lige nu. Opdater registret for at prøve igen.",
  "setup.otherPluginsHeading": "Flere plugins",
  "setup.mediaPathsTitle": "Hvor er dine medier gemt?",
  "setup.mediaPathsDescription":
    "Angiv de rodmapper, hvor Scryer skal organisere dine film og serier.",
  "setup.moviesPath": "Sti til film",
  "setup.seriesPath": "Sti til serier",
  "setup.animePath": "Sti til anime",
  "setup.optional": "(valgfri)",
  "setup.browse": "Gennemse",
  "setup.addMediaFolder": "Tilføj mappe",
  "setup.removeMediaFolder": "Fjern mappe",
  "setup.mediaPathsNoneChosen":
    "Ingen mapper valgt, så dette bibliotek beholder de mapper, det har.",
  "setup.mediaPathNotReachable": "Kan ikke nås endnu",
  "setup.mediaPathsNotReachableWarning":
    "Nogle mediestier kan ikke nås endnu. De er gemt og kan ændres senere under Indstillinger.",
  "setup.mediaPathsStoredRootsLoaded":
    "Dine bibliotekers gemte mapper er indlæst og har erstattet listen. Gennemgå mapperne, og tryk derefter på Næste igen.",
  "setup.mediaPathsVerificationUnavailable":
    "Kunne ikke verificere disse stier. Du kan fortsætte og ændre dem senere under Indstillinger.",
  "setup.downloadClientTitle": "Tilføj en downloadklient",
  "setup.downloadClientDescription":
    "Scryer sender downloads til din foretrukne klient. Plugins, der blev installeret i det forrige trin, vises her.",
  "setup.indexerTitle": "Tilføj en indekser",
  "setup.indexerDescription":
    "Indeksere leverer den udgivelsesdatabase, Scryer søger i.",
  "setup.summaryTitle": "Du er klar",
  "setup.summaryDescription":
    "Her er, hvad du har konfigureret. Du kan ændre alt dette senere under Indstillinger.",
  "setup.summaryPersona": "Persona",
  "setup.summaryMediaPaths": "Mediestier",
  "setup.summaryDownloadClient": "Downloadklient",
  "setup.summaryIndexer": "Indekser",
  "setup.next": "Næste",
  "setup.back": "Tilbage",
  "setup.finish": "Afslut opsætning",
  "setup.importOnly": "Kun import",
  "setup.importAndScan": "Importer og scan",
  "setup.connectionSuccess": "Forbindelse lykkedes",
  "setup.connectionFailed": "Forbindelse mislykkedes",
  "setup.saved": "Gemt",
  "setup.required": "Dette felt er påkrævet",
  "setup.skip": "Spring over",
  "setup.skipSetup": "Spring helt over opsætningen",
  "setup.skipping": "Springer over…",
  "setup.findApiKey": "Find din API-nøgle",
  "setup.connectAndScan": "Tilslut og scan",
  "setup.connectError": "Forbindelse mislykkedes",
  "setup.connected": "forbundet",
  "setup.notSupported": "Ikke understøttet",
  "setup.importing": "Importerer…",
  "setup.summaryImportedClients": "Importerede downloadklienter",
  "setup.summaryImportedIndexers": "Importerede indeksere",
  "setup.monitorWarmupTitle": "Forbereder import af overvågningsstatus",
  "setup.monitorWarmupDescription":
    "Scryer henter overvågningsstatus i baggrunden, så det sidste importtrin går hurtigere.",
  "setup.monitorWarmupQueued": "Venter på detaljer om fremskridt…",
  "setup.monitorWarmupLoadingIndexers": "Finder indeksere",
  "setup.monitorWarmupLoadingMovies": "Indlæser film",
  "setup.monitorWarmupLoadingSeries": "Indlæser serier",
  "setup.monitorWarmupLoadingEpisodes": "Indlæser afsnit",
  "setup.monitorWarmupBuildingSnapshot": "Bygger øjebliksbillede",
  "setup.monitorWarmupReady": "Klar",
  "setup.monitorWarmupFailed":
    "Forberedelsen i baggrunden stødte på en fejl. Scryer prøver igen, når du starter importen.",
  "setup.monitorWarmupCanceled":
    "Forberedelsen i baggrunden blev annulleret. Scryer genstarter den, hvis det er nødvendigt.",
  "setup.importFinalizeFailed":
    "Scryer kunne ikke afslutte forberedelsen af overvågningsstatus for denne import.",
  "setup.apiKeyMasked":
    "Sonarr/Radarr skjuler denne API-nøgle. Indtast den manuelt for at fortsætte importen:",
  "setup.stepLibraries": "Biblioteker",
  "setup.stepQuality": "Kvalitet",
  "setup.stepSources": "Kilder",
  "setup.continue": "Fortsæt",
  "setup.finishImport": "Afslut import",
  "setup.connectMultiTitle": "Tilslut Sonarr, Radarr og Prowlarr",
  "setup.connectMultiDescription":
    "Tilføj URL og API-nøgle for hver instans, Scryer skal hente fra. Tilslut gerne flere af hver – mindst én er påkrævet.",
  "setup.librariesTitle": "Biblioteker og tilknytning",
  "setup.librariesDescription":
    "Opret et bibliotek for hver måde, du vil sortere indhold på, og knyt derefter hver kilderod til det.",
  "setup.qualityPersonaTitle": "Kvalitet og persona",
  "setup.qualityPersonaDescription":
    "Vælg kvalitetsprofil og tuningpersona for hvert bibliotek, du har tilknyttet.",
  "setup.sourcesTitle": "Klienter og indeksere",
  "setup.sourcesDescription":
    "Vælg, hvilke downloadklienter og indeksere der skal overføres.",
  "setup.importReadyTitle": "Klar til import",
  "setup.importReadyDescription": "Gennemgå alt, før Scryer henter det ind.",
  "setup.addInstance": "Tilføj {{product}}",
  "setup.instanceName": "Instansnavn",
  "setup.unnamedInstance": "Unavngivet instans",
  "setup.removeInstance": "Fjern instans",
  "setup.testing": "Tester…",
  "setup.couldntConnect": "Kunne ikke oprette forbindelse",
  "setup.enterUrlAndKey": "Angiv URL og API-nøgle for at verificere",
  "setup.apiKeyHelpHint": "Indstillinger → Generelt",
  "setup.secretDraftOtherUserWarning":
    "En anden bruger har en gemt importkladde. Hvis du indtaster dine egne nøgler her, erstattes vedkommendes gemte loginoplysninger.",
  "setup.sourceRoots": "Kilderødder",
  "setup.addSourceRoot": "Tilføj kilderod",
  "setup.chooseFolder": "Vælg mappe…",
  "setup.unmappedCountOne": "1 ikke tilknyttet",
  "setup.unmappedCountMany": "{{count}} ikke tilknyttet",
  "setup.allRootsMapped":
    "Alle kilderødder er tilknyttet – træk en tilbage hertil for at fjerne tildelingen",
  "setup.dragRootIntoLibrary": "Træk hver rod ind i et bibliotek",
  "setup.dropRootsHere": "Slip rødder her",
  "setup.removeSourceRoot": "Fjern kilderod",
  "setup.manualRootPathAria": "Manuel sti til kilderod",
  "setup.renameLibraryAria": "Omdøb {{name}}",
  "setup.previewLoading": "Indlæser kilderødder fra dine instanser…",
  "setup.previewError": "Kunne ikke indlæse kilderødder.",
  "setup.retry": "Prøv igen",
  "setup.noCompatibleLibrary": "Intet kompatibelt bibliotek endnu.",
  "setup.createFacetLibrary": "Opret et {{facet}}-bibliotek",
  "setup.addLibrary": "Tilføj bibliotek",
  "setup.newLibraryFor": "Nyt bibliotek til…",
  "setup.cancel": "Annuller",
  "setup.renameLibrary": "Omdøb",
  "setup.renameInstance": "Omdøb",
  "setup.deleteLibrary": "Slet bibliotek",
  "setup.remap": "Tilknyt igen",
  "setup.assignToLibrary": "Tildel til bibliotek",
  "setup.moveToAnotherLibrary": "Flyt til et andet bibliotek",
  "setup.assignSheetTitle": "Tildel til bibliotek",
  "setup.moveToUnassigned": "Flyt til ikke tildelt",
  "setup.noPathSet": "(ingen sti angivet)",
  "setup.remapTitle": "Tilknyt sti igen",
  "setup.remapExplain":
    "Scryer beholder den sti, {{instance}} rapporterer, som oprindelse, så den kan genanvende overvågningsstatus korrekt. Hvis filerne ligger under en anden sti på Scryer-værten, så angiv den nedenfor.",
  "setup.remapAsReported": "Som rapporteret af kilden",
  "setup.remapScryerHostPath": "Sti på Scryer-værten",
  "setup.remapResetToSource": "Nulstil til kilde",
  "setup.remapSave": "Gem ny tilknytning",
  "setup.mappedPathValidationChecking":
    "Kontrollerer, at Scryer kan tilgå alle tilknyttede kildestier…",
  "setup.invalidMappedPathTitle":
    "Scryer kan ikke tilgå denne tilknyttede kildesti",
  "setup.invalidMappedPathsTitle":
    "Scryer kan ikke tilgå {{count}} tilknyttede kildestier",
  "setup.invalidMappedPathsHelp":
    "Disse rødder er tildelt, men deres stier er ikke synlige for Scryer. Knyt hver af dem til den tilsvarende mappe på Scryer-værten, før du fortsætter.",
  "setup.remapInvalidRootAria": "Tilknyt {{name}} igen fra {{path}}",
  "setup.library": "Bibliotek",
  "setup.qualityProfile": "Kvalitetsprofil",
  "setup.persona": "Persona",
  "setup.qualityNoLibraries":
    "Knyt mindst én kilderod til et bibliotek for at angive dets kvalitet.",
  "setup.persona.balanced.name": "Afbalanceret",
  "setup.persona.balanced.desc": "Solid kvalitet i en rimelig størrelse",
  "setup.persona.audiophile.name": "Audiofil",
  "setup.persona.audiophile.desc": "Maksimal troskab, større filer",
  "setup.persona.efficient.name": "Effektiv",
  "setup.persona.efficient.desc": "Mindre kodninger, sparer disk",
  "setup.persona.compatible.name": "Kompatibel",
  "setup.persona.compatible.desc":
    "Velegnet til direkte afspilning, bred understøttelse",
  "setup.downloadClients": "Downloadklienter",
  "setup.indexers": "Indeksere",
  "setup.merged": "SAMLET",
  "setup.from": "FRA",
  "setup.passwordRequired": "Adgangskode er påkrævet.",
  "setup.indexerApiKeyHelpLink": "Find din indeksers API-nøgle",
  "setup.provenanceSource": "Kilde",
  "setup.provenanceScryer": "Scryer",
  "setup.sourcesLoading": "Indlæser klienter og indeksere…",
  "setup.duplicatesMerged": "Dubletter samlet på tværs af instanser",
  "setup.summaryLibraries": "Biblioteker",
  "setup.summaryLibrariesDetail": "På tværs af film, serier og anime",
  "setup.summaryInstancesConnected": "Forbundne instanser",
  "setup.summaryInstancesConnectedDetail":
    "{{sonarr}} Sonarr · {{radarr}} Radarr",
  "setup.summaryRootsMapped": "Tilknyttede kilderødder",
  "setup.summaryRootsMappedDetail": "Sendt til et Scryer-bibliotek",
  "setup.summaryPathsRemapped": "Stier tilknyttet igen",
  "setup.summaryPathsRemappedDetail":
    "Oprindelse bevaret for overvågningsstatus",
  "setup.summaryClientsMerged": "Samlet på tværs af instanser",
  "setup.summaryIndexersEnabled": "Understøttet og aktiveret",
  "setup.sourceImportProgress": "Importerer kilder",
  "setup.sourceImportInvalidRequest":
    "En valgt kilde er ikke tilgængelig. Opdater kildeopdagelsen, og vælg den igen.",
  "setup.sourceImportSelectionChanged":
    "Indsendte kildevalg ligger fast. Prøv mislykkede kilder igen fra Oversigt.",
  "setup.sourceImportNotOwned":
    "Denne kildeimport er ikke tilgængelig for din konto.",
  "setup.sourceImportQueueFull":
    "Kapaciteten til kildeimport er fuld. Prøv igen, når en anden import er færdig.",
  "setup.sourceImportActive": "Denne kildeimport kører stadig.",
  "setup.sourceImportNotRetryable":
    "Kun mislykkede eller afbrudte kilder kan prøves igen eller springes over.",
  "setup.sourceImportUnresolved":
    "Prøv uafklarede kilder igen, eller spring dem udtrykkeligt over, før du afslutter opsætningen.",
  "setup.sourceImportCredentialRequired":
    "Indtast kildens loginoplysninger, før du fortsætter.",
  "setup.sourceImportConfigConflict":
    "Den reserverede konfiguration er ændret. Gennemgå kilden, før du prøver igen.",
  "setup.sourceImportSourceNotReady":
    "Vent, til kildeopdagelsen er færdig, før du fortsætter.",
  "setup.sourceImportResume": "Genopret forbindelse til fremskridt",
  "setup.sourceImportLoading": "Indlæser fremskridt for kildeimport",
  "setup.sourceImportCredential": "Rettede loginoplysninger for {{name}}",
  "setup.sourceImportRetry": "Prøv mislykkede kilder igen",
  "setup.sourceImportSkip": "Spring denne kilde over",
  "setup.sourceImportItemFailed":
    "Kontrollér forbindelsen og loginoplysningerne, og prøv derefter igen, eller spring over.",
  "setup.sourceImportState.queued": "I kø",
  "setup.sourceImportState.installing": "Installerer udbyder",
  "setup.sourceImportState.checking": "Kontrollerer forbindelse",
  "setup.sourceImportState.saving": "Gemmer konfiguration",
  "setup.sourceImportState.succeeded": "Importeret",
  "setup.sourceImportState.failed": "Mislykket",
  "setup.sourceImportState.interrupted": "Afbrudt",
  "setup.sourceImportState.skipped": "Sprunget over",
  "setup.fetchingMonitoredStatus": "Henter overvågningsstatus…",
  "setup.fetchingMonitoredStatusDetail":
    "Henter hver titels overvågningsstatus fra dine instanser i baggrunden.",
  "setup.monitoredStatusSynced": "Overvågningsstatus synkroniseret",
  "setup.monitoredStatusSyncedDetail":
    "Alle titlers overvågningsstatus blev hentet fra dine instanser.",
  "setup.importGateHint":
    "Importen kan ikke afsluttes, før synkroniseringen af overvågningsstatus er fuldført.",
  "setup.importGateDoneHint": "Færdig – du kan afslutte importen nu.",
  "setup.titlesFetched": "{{fetched}} / {{total}} titler",
  "setup.importWarmupFailedTitle":
    "Synkronisering af overvågningsstatus mislykkedes",
  "setup.importWarmupFailedDetail":
    "Scryer kunne ikke afslutte hentningen af overvågningsstatus fra dine instanser. Kontrollér forbindelserne, og prøv igen.",
  "setup.importWarmupRetrying": "Genstarter synkronisering…",
  "setup.importWarmupSessionExpiredTitle":
    "Forberedelsen af importen er udløbet",
  "setup.importWarmupSessionExpired":
    "Din importforberedelse er ikke længere tilgængelig – Scryer er måske blevet genstartet, eller den har været inaktiv for længe. Opret forbindelse til dine instanser igen for at starte en ny import.",
  "setup.importReconnect": "Opret forbindelse igen",
  "setup.applyingImport": "Anvender import…",
  "setup.applyingImportDetail":
    "Skriver den importerede overvågningsstatus til dine biblioteker. Det fortsætter, selv om du forlader siden.",
  "setup.importApplied": "Import anvendt",
  "setup.importAppliedDetail":
    "Alle importerede titlers overvågningsstatus blev skrevet til dine biblioteker.",
  "setup.importFinalizeFailedTitle": "Afslutningen af importen mislykkedes",
  "setup.importFileEvidence":
    "{{source}} leverede udgivelsesdetaljer for {{direct}} filer direkte og {{history}} flere via downloadhistorikken.",
  "setup.importFileEvidencePartial":
    "Nogle fildetaljer eller noget af downloadhistorikken kunne ikke læses. Scanningen bruger de tilgængelige udgivelsesdetaljer.",
  "settings.libraryScanArrEvidence":
    "Udgivelsesdetaljer kom fra Arr-filer for {{direct}} filer og fra tilknyttet historik for {{history}} flere. Konflikter sprunget over: {{conflicts}}.",
  "setup.titlesApplied": "{{applied}} / {{total}} titler",
  "setup.importUnmappedRootsNotice":
    "Nogle fundne kildemapper mangler stadig et bibliotek. Gå tilbage til trinnet Biblioteker for at tilknytte dem, før du afslutter.",
  "settings.runSetupWizard": "Kør opsætningsguiden",
  "history.title": "Historik",
  "history.empty": "Ingen historikhændelser",
  "history.loadError": "Historikken kunne ikke indlæses.",
  "history.retry": "Prøv igen",
  "history.event": "Hændelse",
  "history.initial": "Første",
  "history.upgrade": "Opgradering",
  "history.prospectiveEpisodes": "Fremtidige afsnit",
  "history.titleColumn": "Titel",
  "history.date": "Dato",
  "history.actor": "Aktør",
  "history.allEvents": "Alle hændelser",
  "history.eventTypes": "Hændelsestyper",
  "history.eventTypesSelected": "{{count}} hændelsestyper",
  "history.eventTypesSelected.one": "{{count}} hændelsestype",
  "history.grabbed": "Hentet",
  "history.downloadFailed": "Download mislykkedes",
  "history.blocklisted": "Sat på blokeringsliste",
  "history.scanned": "Scannet",
  "history.imported": "Importeret",
  "history.importFailed": "Import mislykkedes",
  "history.importSkipped": "Import sprunget over",
  "history.importRejectedByRule": "Afvist af regel",
  "history.downloadCompleted": "Downloadet",
  "history.fileUpgraded": "Opgraderet",
  "history.fileRecycled": "Flyttet til papirkurven",
  "history.fileDeleted": "Slettet",
  "history.fileRestored": "Gendannet",
  "history.markedBad": "Markeret som dårlig",
  "history.fileRenamed": "Omdøbt",
  "history.titleMoved": "Flyttet",
  "history.rematched": "Matchet igen",
  "history.seedingStarted": "Seeder",
  "history.seedingCompleted": "Seeding færdig",
  "history.subtitleDownloaded": "Undertekst hentet",
  "history.subtitleFailed": "Undertekst mislykkedes",
  "history.subtitleDeleted": "Undertekst slettet",
  "history.subtitleBlocklisted": "Undertekst sat på blokeringsliste",
  "history.downloadIgnored": "Ignoreret",
  "history.downloadMissing": "Ikke synlig i klienten",
  "history.actions": "Handlinger",
  "history.expandDetails": "Udvid hændelsesdetaljer",
  "history.collapseDetails": "Skjul hændelsesdetaljer",
  "history.collectionId": "Samlings-id",
  "history.episodeCountSingle": "1 afsnit",
  "history.episodeCountMultiple": "{{count}} afsnit",
  "history.unknownEvent": "Ukendt",
  "history.noMore": "Ikke flere hændelser",
  "history.pageRange": "{{start}}–{{end}}",
  "history.loadMore": "Indlæs flere",
  "history.placement": "Placering",
  "history.placementHardLink": "Hårdt linket",
  "history.placementCopy": "Kopieret",
  "history.placementSymlink": "Symbolsk linket",
  "history.placementRenamed": "Flyttet på plads",
  "history.placementAlreadyPresent": "Allerede i biblioteket",
  "history.linkFallbackFailed": "Kopieret, fordi det hårde link mislykkedes",
  "history.linkFallbackNotPossible":
    "Kopieret, fordi et hårdt link ikke er muligt her",
  "history.linkFallbackUnverifiable":
    "Kopieret, fordi det hårde link ikke kunne verificeres",
  "history.linkFallbackError": "fejl {{code}}",
  "indexerErrors.title": "Fejlhistorik for indeksere",
  "indexerErrors.scopedTitle": "{{indexer}} – fejlhistorik",
  "indexerErrors.history": "Fejlhistorik",
  "indexerErrors.refresh": "Opdater",
  "indexerErrors.retry": "Prøv igen",
  "indexerErrors.loading": "Indlæser indekserfejl…",
  "indexerErrors.loadingResponse": "Indlæser det opfangede svar…",
  "indexerErrors.loadMore": "Indlæs flere",
  "indexerErrors.noMore": "Ikke flere opfangede svar",
  "indexerErrors.loadError":
    "Fejlhistorikken for indeksere kunne ikke indlæses.",
  "indexerErrors.detailLoadError": "Det opfangede svar kunne ikke indlæses.",
  "indexerErrors.detailMissing":
    "Dette opfangede svar er ikke længere tilgængeligt.",
  "indexerErrors.empty":
    "Der er ikke registreret nogen indekserfejl inden for de seneste 30 dage.",
  "indexerErrors.retentionNotice":
    "Indekserfejl opbevares i 30 dage. HTTP-svar omfatter opfangede headere og brødtekst; transportfejl gemmer kun diagnosticeringsdata.",
  "indexerErrors.occurred": "Tidspunkt",
  "indexerErrors.indexer": "Indekser",
  "indexerErrors.operation": "Handling",
  "indexerErrors.http": "HTTP",
  "indexerErrors.classification": "Klassificering",
  "indexerErrors.message": "Meddelelse",
  "indexerErrors.contentType": "Indholdstype",
  "indexerErrors.providerCode": "Udbyderkode {{code}}",
  "indexerErrors.expand": "Udvid opfanget svar",
  "indexerErrors.collapse": "Skjul opfanget svar",
  "indexerErrors.response": "Opfanget HTTP-svar",
  "indexerErrors.noHttpResponse":
    "Der blev ikke modtaget noget HTTP-svar; denne transportfejl har kun diagnosticeringsdetaljer.",
  "indexerErrors.headers": "Svarheadere",
  "indexerErrors.noHeaders": "Der blev ikke opfanget nogen svarheadere.",
  "indexerErrors.body": "Svarets brødtekst",
  "indexerErrors.formatted": "Formateret",
  "indexerErrors.raw": "Rå",
  "indexerErrors.redacted": "[skjult før lagring]",
  "indexerErrors.base64Value": "Base64",
  "indexerErrors.previewTruncated":
    "Forhåndsvisningen er begrænset til den første 1 MiB af {{size}}. Hent hele brødteksten for at inspicere alle opfangede bytes.",
  "indexerErrors.emptyBody": "Svarets brødtekst er tom.",
  "indexerErrors.binaryBody":
    "Dette svar på {{size}} er ikke gyldig UTF-8. Hent det for at inspicere de opfangede bytes.",
  "indexerErrors.downloadFullBody": "Hent hele brødteksten",
  "settings.autoBackupsTitle": "Automatiske sikkerhedskopier",
  "settings.autoBackupsDisabledMissingKeyToastTitle":
    "Automatiske sikkerhedskopier blev deaktiveret",
  "settings.autoBackupsDisabledMissingKeyToastDescription":
    "Automatiske sikkerhedskopier kræver nu en gemt sikkerhedskopinøgle. Åbn Sikkerhedskopier for at angive en nøgle og aktivere dem igen.",
  "settings.autoBackupsDisabledMissingKeyToastAction": "Åbn Sikkerhedskopier",
  "settings.autoBackupsTime": "Tidspunkt for daglig sikkerhedskopi",
  "settings.autoBackupsHour": "Time",
  "settings.autoBackupsMinute": "Minut",
  "settings.autoBackupsNextRun": "Næste automatiske sikkerhedskopi",
  "settings.autoBackupsNextRunNeedsKey": "Deaktiveret (gem først adgangskoden)",
  "settings.autoBackupsKeyLabel": "Nøgle til automatisk sikkerhedskopi",
  "settings.autoBackupsKeyHelpLabel": "Om nøglen til automatisk sikkerhedskopi",
  "settings.autoBackupsSetKey": "Angiv nøgle til automatisk sikkerhedskopi",
  "settings.autoBackupsKeyAlreadySetHint":
    "(sikkerhedskopinøgle allerede angivet)",
  "settings.autoBackupsKeyCleared": "Sikkerhedskopinøglen er ryddet.",
  "settings.autoBackupsClearKeyTitle": "Ryd sikkerhedskopinøgle?",
  "settings.autoBackupsClearKeyConfirm":
    "Den gemte nøgle til automatisk sikkerhedskopi fjernes. Eksisterende sikkerhedskopier lavet med den kræver den stadig ved gendannelse.",
  "settings.autoBackupsClearKeyConfirmBackupsOff":
    "Den gemte nøgle til automatisk sikkerhedskopi fjernes, og automatiske sikkerhedskopier slås fra, indtil en ny nøgle gemmes. Eksisterende sikkerhedskopier lavet med den kræver den stadig ved gendannelse.",
  "settings.autoBackupsKeyClearedBackupsOff":
    "Sikkerhedskopinøglen er ryddet. Automatiske sikkerhedskopier er slået fra, indtil en ny nøgle gemmes.",
  "settings.autoBackupsKeyHelp":
    "Lad feltet være tomt for at beholde den eksisterende gemte nøgle. Indtast en ny værdi på mindst {{count}} tegn, der ikke er mellemrum, for at erstatte den.",
  "settings.autoBackupsKeyRequired":
    "Automatiske sikkerhedskopier kræver en gemt sikkerhedskopinøgle på mindst {{count}} tegn, der ikke er mellemrum.",
  "settings.autoBackupsKeyTooShort":
    "Nøgler til automatisk sikkerhedskopi skal være på mindst {{count}} tegn, der ikke er mellemrum.",
  "settings.autoBackupsShowKey": "Vis nøgle til automatisk sikkerhedskopi",
  "settings.autoBackupsHideKey": "Skjul nøgle til automatisk sikkerhedskopi",
  "settings.autoBackupsSaved":
    "Indstillinger for automatisk sikkerhedskopi gemt.",
  "settings.backupLocationTitle": "Placering af sikkerhedskopier",
  "settings.backupLocationCustomPath": "Mappe til sikkerhedskopier",
  "settings.backupLocationBrowse": "Gennemse",
  "settings.backupLocationEffectivePath": "Sikkerhedskopier gemmes i",
  "settings.backupLocationReset": "Brug standard",
  "settings.backupLocationResetTitle":
    "Brug standardmappen til sikkerhedskopier?",
  "settings.backupLocationResetConfirm":
    "Nye sikkerhedskopier gemmes i {{path}}. Eksisterende sikkerhedskopier bliver, hvor de er, og er skjult, indtil du skifter tilbage.",
  "settings.backupLocationPickerTitle": "Vælg mappe til sikkerhedskopier",
  "settings.backupLocationSaved": "Placering af sikkerhedskopier gemt.",
  "settings.backupsEmpty": "Der er endnu ikke oprettet nogen sikkerhedskopier.",
  "settings.backupsCreate": "Opret sikkerhedskopi",
  "settings.backupsCreateTitle": "Opret sikkerhedskopipakke",
  "settings.backupsCreateDescription":
    "Beskyt denne sikkerhedskopi med en adgangskode. Den samme adgangskode kræves ved gendannelse.",
  "settings.backupsConfirmPassword": "Bekræft adgangskode",
  "settings.backupsPasswordMismatch": "Adgangskoderne er ikke ens",
  "settings.backupsQueued":
    "Oprettelse af sikkerhedskopi startet i baggrunden.",
  "settings.backupsDeletedCount": "{{count}} sikkerhedskopier slettet.",
  "settings.backupsDeletedCount.one": "{{count}} sikkerhedskopi slettet.",
  "settings.backupsDeleteFailedCount":
    "Kunne ikke slette {{count}} sikkerhedskopier.",
  "settings.backupsDeleteFailedCount.one":
    "Kunne ikke slette {{count}} sikkerhedskopi.",
  "settings.backupsCreating": "Opretter",
  "settings.backupsReady": "Klar",
  "settings.backupsInvalid": "Ugyldig",
  "settings.backupsFailed": "Mislykket",
  "settings.backupsEncrypted": "Krypteret",
  "settings.backupsPlaintext": "Klartekst",
  "settings.backupsManual": "Manuel",
  "settings.backupsAutomatic": "Automatisk",
  "settings.backupsDownload": "Hent",
  "settings.backupsDelete": "Slet",
  "settings.backupsDeleteConfirm":
    "Slet denne sikkerhedskopipakke fra serveren? En eventuel hentet kopi påvirkes ikke.",
  "settings.backupsDeleteSelected": "Slet valgte",
  "settings.backupsDeleteSelectedConfirm":
    "Slet {{count}} valgte sikkerhedskopipakker fra serveren? Eventuelle hentede kopier påvirkes ikke.",
  "settings.backupsDeleteSelectedConfirm.one":
    "Slet {{count}} valgt sikkerhedskopipakke fra serveren? En eventuel hentet kopi påvirkes ikke.",
  "settings.backupsSelect": "Vælg {{name}}",
  "settings.backupsSelectAll": "Vælg alle sikkerhedskopier",
  "settings.unsavedBackupChangesTitle":
    "Ikke-gemte indstillinger for sikkerhedskopi",
  "settings.unsavedBackupChangesConfirm":
    "Du har ikke-gemte ændringer i indstillingerne for sikkerhedskopi. Vil du gå uden at gemme?",
  "settings.recycleBin": "Papirkurv",
  "settings.recycleBinEnabled": "Aktivér papirkurv",
  "settings.recycleBinEnabledHelp":
    "Slettede og erstattede mediefiler flyttes til papirkurven før permanent fjernelse.",
  "settings.recycleBinEnabledReadonly":
    "Papirkurvens status styres af brugere, der kan administrere konfigurationen.",
  "settings.recycleBinPath": "Mappe til papirkurv",
  "settings.recycleBinPathPlaceholder": ".scryer-recycle i hver biblioteksrod",
  "settings.recycleBinPathHelp":
    "Lad feltet være tomt for at bruge en .scryer-recycle-mappe i hver biblioteksrod. En brugerdefineret mappe skal være en absolut sti uden for alle biblioteksrødder.",
  "settings.recycleBinPathFilesystemWarning":
    "Hold mappen på samme filsystem som dine medier. På et andet filsystem kopieres hver fil og originalen slettes derefter, hvilket er langsommere og bryder hårde links, der deles med din downloadklient.",
  "settings.recycleBinPathExistingItems":
    "Når mappen ændres, flyttes elementer, der allerede er i papirkurven, til den nye mappe. Et element, der ikke kan flyttes, bliver i den forrige mappe og vises her efter gemning.",
  "settings.recycleBinRetentionDays": "Behold filer i papirkurven i (dage)",
  "settings.recycleBinRetentionDaysHelp":
    "Filer i papirkurven slettes permanent efter dette antal dage.",
  "settings.recycleBinRetentionDaysInvalid":
    "Angiv et helt antal dage fra {{min}} til {{max}}.",
  "settings.recycleBinEffectivePaths":
    "Slettede filer flyttes i øjeblikket til:",
  "settings.recycleBinNoEffectivePaths":
    "Der er endnu ikke konfigureret nogen biblioteksrødder.",
  "settings.recycleBinValidationError":
    "Automatisk oprydning er sat på pause, indtil dette er rettet: {{error}}",
  "settings.recycleBinSection": "Administrer mediefiler i papirkurven",
  "settings.recycleBinLibraryFilter": "Biblioteker",
  "settings.recycleBinEmpty": "Papirkurven er tom.",
  "settings.recycleBinNoManageableLibraries":
    "Der er ingen biblioteker tilgængelige til administration af elementer i papirkurven.",
  "settings.recycleBinRestore": "Gendan",
  "settings.recycleBinDelete": "Slet",
  "settings.recycleBinEmptyAll": "Tøm papirkurv",
  "settings.recycleBinEmptyConfirm":
    "Slet permanent {{count}} elementer i den aktuelle visning af papirkurven? Det kan ikke fortrydes.",
  "settings.recycleBinEmptyConfirm.one":
    "Slet permanent {{count}} element i den aktuelle visning af papirkurven? Det kan ikke fortrydes.",
  "settings.recycleBinReason": "Årsag",
  "settings.recycleBinSize": "Størrelse",
  "settings.recycleBinRecycled": "Flyttet til papirkurven",
  "settings.recycleBinScheduledDeletion": "Planlagt sletning",
  "settings.recycleBinFilterPlaceholder": "Filtrer efter fil- eller titelnavn",
  "settings.recycleBinFilterAria":
    "Filtrer filer i papirkurven efter fil- eller titelnavn",
  "settings.recycleBinSelectedCount": "{{count}} valgt",
  "settings.recycleBinRestoreSelected": "Gendan valgte",
  "settings.recycleBinDeleteSelected": "Slet valgte",
  "settings.recycleBinClearSelection": "Ryd valg",
  "settings.recycleBinNoFilterMatches":
    "Ingen filer i papirkurven passer til dette filter.",
  "settings.recycleBinSelectAllFiltered":
    "Vælg alle filtrerede filer i papirkurven",
  "settings.recycleBinSelectTitle": "Vælg {{title}}",
  "settings.recycleBinSelectFile": "Vælg {{name}}",
  "settings.recycleBinUnassociatedFiles": "Filer uden tilknytning",
  "settings.recycleBinHistory": "Relateret titelhistorik",
  "settings.recycleBinHistoryFor": "Vis relateret historik for {{name}}",
  "settings.recycleBinHistoryEmpty":
    "Der er ingen tilknyttet historik tilgængelig i denne instans. Titlen eller hændelserne mangler måske, eller posten kan være ældre end de bevarede fil- og anskaffelseslinks.",
  "settings.recycleBinHistoryTruncated":
    "Dette resumé viser op til 50 relaterede hændelser fra titlens seneste 5.000 anskaffelses- og filhændelser. Ældre relateret historik er måske ikke medtaget.",
  "settings.recycleBinFileCountOne": "{{count}} fil",
  "settings.recycleBinFileCountOther": "{{count}} filer",
  "settings.recycleBinBatchLimit":
    "Vælg højst {{count}} filer i papirkurven ad gangen.",
  "settings.recycleBinRestoreQueuedOne":
    "Gendannelse af {{count}} fil i papirkurven sat i kø.",
  "settings.recycleBinRestoreQueuedOther":
    "Gendannelse af {{count}} filer i papirkurven sat i kø.",
  "settings.recycleBinDeleteQueuedOne":
    "Sletning af {{count}} fil i papirkurven sat i kø.",
  "settings.recycleBinDeleteQueuedOther":
    "Sletning af {{count}} filer i papirkurven sat i kø.",
  "settings.recycleBinRestoreSelectedTitle": "Gendan filer fra papirkurven",
  "settings.recycleBinRestoreOccupiedOne":
    "{{count}} destination er optaget. Vælg, om begge filer skal beholdes, eller om den aktuelle fil skal flyttes til papirkurven før gendannelsen.",
  "settings.recycleBinRestoreOccupiedOther":
    "{{count}} destinationer er optaget. Vælg, om begge filer skal beholdes, eller om den aktuelle fil skal flyttes til papirkurven før gendannelsen.",
  "settings.recycleBinRestoreDescriptionOne":
    "Gendan {{count}} valgt fil til dens oprindelige sti.",
  "settings.recycleBinRestoreDescriptionOther":
    "Gendan {{count}} valgte filer til deres oprindelige stier.",
  "settings.recycleBinRestoreBadFileOne":
    "1 element er en fil, der er markeret som dårlig for sin titel.",
  "settings.recycleBinRestoreBadFileOther":
    "{{count}} elementer er filer, der er markeret som dårlige for deres titler.",
  "settings.recycleBinRestoreClearBadFiles":
    "Gendan dem alligevel, og fjern markeringen. Det kræver tilladelse til at administrere de titler.",
  "settings.recycleBinDeleteSelectedConfirmOne":
    "Slet permanent {{count}} valgt fil fra papirkurven. Det kan ikke fortrydes.",
  "settings.recycleBinDeleteSelectedConfirmOther":
    "Slet permanent {{count}} valgte filer fra papirkurven. Det kan ikke fortrydes.",
  "settings.recycleBinKeepBothAndRestore": "Behold begge, og gendan",
  "settings.recycleBinReplaceExistingAndRestore":
    "Erstat eksisterende, og gendan",
  "settings.recycleBinKeepBoth": "Behold begge",
  "settings.recycleBinKeepBothDescription":
    "Gendan filer i konflikt med suffikset -restored.",
  "settings.recycleBinReplaceExisting": "Erstat eksisterende",
  "settings.recycleBinReplaceExistingDescription":
    "Flyt hver aktuel fil til papirkurven, og gendan derefter den valgte fil på dens plads.",
  "status.recycleBinSettingsSaved": "Indstillinger for papirkurv gemt.",
  "settings.recycleBinRelocatedOne":
    "{{count}} element i papirkurven blev flyttet til den nye mappe.",
  "settings.recycleBinRelocatedOther":
    "{{count}} elementer i papirkurven blev flyttet til den nye mappe.",
  "settings.recycleBinRelocationFailedOne":
    "{{count}} element i papirkurven kunne ikke flyttes:",
  "settings.recycleBinRelocationFailedOther":
    "{{count}} elementer i papirkurven kunne ikke flyttes:",
  "status.recycleBinSettingsSavedWithRelocationFailures":
    "Indstillinger for papirkurv gemt, men nogle elementer i papirkurven kunne ikke flyttes.",
  "appUpgrade.title": "Programopgradering",
  "appUpgrade.subtitle": "Administration af version og opgradering",
  "appUpgrade.upgradeNow": "Opgrader nu",
  "appUpgrade.confirmTitle": "Opgrader programmet?",
  "appUpgrade.confirmDescription": "Opgrader til {{version}}?",
  "appUpgrade.confirmAction": "Start opgradering",
  "appUpgrade.restartNotice": "Scryer genstarter under denne opgradering.",
  "appUpgrade.uacNotice":
    "Windows viser en lokal anmodning om forhøjede rettigheder.",
  "appUpgrade.startFailed": "Opgraderingen kunne ikke startes.",
  "appUpgrade.targetChanged":
    "Den tilgængelige opdatering er ændret. Gennemgå den, og prøv igen.",
  "appUpgrade.loading": "Indlæser opgraderingsstatus…",
  "appUpgrade.currentVersion": "Nuværende version",
  "appUpgrade.availableVersion": "Tilgængelig version",
  "appUpgrade.noUpdate": "Ingen opdatering tilgængelig",
  "appUpgrade.installationKind": "Installationstype",
  "appUpgrade.managementOwner": "Opgraderingsansvarlig",
  "appUpgrade.owner.inApp": "Scryer",
  "appUpgrade.owner.operator": "Operatør",
  "appUpgrade.eligibility": "Opgraderingsmulighed",
  "appUpgrade.eligibility.eligible":
    "Denne installation kan opgraderes i programmet.",
  "appUpgrade.eligibility.managed_by_docker":
    "Denne installation administreres af Docker.",
  "appUpgrade.eligibility.managed_by_homebrew":
    "Denne installation administreres af Homebrew.",
  "appUpgrade.eligibility.managed_by_winget":
    "Denne installation administreres af winget.",
  "appUpgrade.eligibility.windows_supervised":
    "Denne Windows-installation overvåges eksternt.",
  "appUpgrade.eligibility.disabled_by_operator":
    "Opgraderinger i programmet er deaktiveret af operatøren.",
  "appUpgrade.eligibility.unsupported_layout":
    "Dette installationslayout understøttes ikke.",
  "appUpgrade.eligibility.install_dir_not_writable":
    "Installationsmappen er ikke skrivbar.",
  "appUpgrade.eligibility.app_bundle_translocated":
    "macOS kører Scryer fra en midlertidig kopi. Flyt Scryer til din Programmer-mappe, og åbn den derfra.",
  "appUpgrade.eligibility.app_bundle_read_only_volume":
    "Scryer kører fra et skrivebeskyttet drev. Træk Scryer til din Programmer-mappe, og åbn den derfra.",
  "appUpgrade.eligibility.app_bundle_not_tray_supervised":
    "Denne app blev ikke startet af Scryer-appen, så den kan ikke genstartes efter en opgradering.",
  "appUpgrade.eligibility.unknown": "Opgraderingsmulighed er ikke tilgængelig.",
  "appUpgrade.rebootRequired":
    "Genstart Windows for at afslutte denne opgradering.",
  "appUpgrade.activeRun": "Opgradering i gang",
  "appUpgrade.latestRun": "Seneste opgradering",
  "appUpgrade.runStatusLabel": "Status: {{status}}",
  "appUpgrade.runStatus.queued": "I kø",
  "appUpgrade.runStatus.discovering": "Forbereder",
  "appUpgrade.runStatus.running": "Kører",
  "appUpgrade.runStatus.completed": "Fuldført",
  "appUpgrade.runStatus.warning": "Fuldført med advarsler",
  "appUpgrade.runStatus.failed": "Mislykket",
  "appUpgrade.phase.checking": "Kontrollerer",
  "appUpgrade.phase.downloading": "Henter",
  "appUpgrade.phase.verifying": "Verificerer",
  "appUpgrade.phase.staging": "Klargør",
  "appUpgrade.phase.applying": "Anvender",
  "appUpgrade.phase.awaiting_elevation": "Venter på forhøjede rettigheder",
  "appUpgrade.phase.restarting": "Genstarter",
  "appUpgrade.phase.reboot_required": "Genstart påkrævet",
  "appUpgrade.phase.unknown": "Arbejder",
  "appUpgrade.downloadProgress": "{{downloaded}} af {{total}} hentet",
  "appUpgrade.downloadedBytes": "{{downloaded}} hentet",
  "appUpgrade.operatorGuidance": "Operatørstyret opgradering",
  "appUpgrade.guidance.winget":
    "Kør denne kommando i en terminal med forhøjede rettigheder.",
  "appUpgrade.guidance.wingetCommand": "winget upgrade ScryerMedia.Scryer",
  "appUpgrade.guidance.docker":
    "Hent det nye image, og genopret containeren med din udrulningskonfiguration.",
  "appUpgrade.guidance.homebrew": "Kør denne kommando i en terminal.",
  "appUpgrade.guidance.homebrewCommand": "brew upgrade scryer",
  "appUpgrade.guidance.disabled":
    "Opgraderinger i programmet er deaktiveret af en miljøindstilling.",
  "appUpgrade.guidance.disabledVariable": "SCRYER_DISABLE_SELF_UPGRADE",
  "appUpgrade.guidance.other":
    "Brug den opgraderingsmetode, som denne installations operatør stiller til rådighed.",
  "appUpgrade.installationKind.portable": "Bærbar",
  "appUpgrade.installationKind.directMsi": "Direkte MSI",
  "appUpgrade.installationKind.macosAppBundle": "macOS-app",
  "appUpgrade.installationKind.docker": "Docker",
  "appUpgrade.installationKind.homebrew": "Homebrew",
  "appUpgrade.installationKind.winget": "winget",
  "appUpgrade.installationKind.windowsSupervised": "Windows-overvåget",
  "appUpgrade.installationKind.disabled": "Deaktiveret",
  "appUpgrade.installationKind.unsupported": "Ikke understøttet",
  "appUpgrade.success": "Opgraderet til {{version}}",
  "appUpgrade.failed": "Opgradering mislykkedes.",
  "settings.lifecycleRules": "Livscyklusregler",
  "nav.rules": "Regler",
  "settings.rulesScoring": "Pointregler",
  "settings.lifecycleNavRules": "Regler",
  "settings.lifecycleNavTry": "Afprøv en regel",
  "settings.lifecycleNavHistory": "Historik",
  "settings.lifecycleRuleAction": "Handlinger",
  "settings.lifecycleActionSequence": "Handlingsrækkefølge",
  "settings.lifecycleSequenceObserveOnly": "Kun prøvekørsel",
  "settings.lifecycleSequenceHistoryWaiting": "venter på et tidligere trin",
  "settings.lifecycleSequenceHistorySearchRequested": "søgning anmodet",
  "settings.lifecycleSequenceHistorySearchAccepted": "accepteret",
  "settings.lifecycleSequenceHistoryJob": "job {{id}}",
  "settings.lifecycleSequenceStepUnmonitor": "Stop overvågning",
  "settings.lifecycleSequenceStepDeleteFiles": "Slet filer",
  "settings.lifecycleSequenceStepChangeQualityProfile": "Skift kvalitetsprofil",
  "settings.lifecycleSequenceStepSearch": "Søg",
  "settings.lifecycleSequenceStepAddTags": "Tilføj mærker",
  "settings.lifecycleSequenceStepRemoveTags": "Fjern mærker",
  "settings.lifecycleSequenceStepDeleteTitleAndFiles": "Slet titel og filer",
  "settings.lifecycleRuleGraceDays": "Henstandsdage",
  "settings.lifecycleRuleGraceDaysHelp":
    "Dage efter hvert emnes første match, før dets handling forfalder.",
  "settings.lifecycleRuleScheduleHelp":
    "Hver regel kører efter sin egen tidsplan. En kørsel evaluerer reglen og anvender derefter de kandidater, hvis henstandsperiode er udløbet. Ændring af tidsplanen bevarer reglens tilstand. Daglige, ugentlige og cron-tidspunkter bruger serverens lokale tid.",
  "settings.lifecycleRuleScheduleManualHelp":
    "Denne regel kører aldrig af sig selv. Start den fra Kørsler og historik.",
  "settings.lifecycleRuleLibraries": "Anvendte biblioteker",
  "settings.lifecycleRuleLibrariesHelp":
    "Lad være tom for at anvende på alle biblioteker.",
  "settings.lifecycleRuleLibrariesAll": "Alle biblioteker",
  "settings.lifecycleRuleCreate": "Opret livscyklusregel",
  "settings.lifecycleRuleUpdate": "Opdater livscyklusregel",
  "settings.lifecycleRuleCopy": "Kopier som en ny regel",
  "settings.lifecycleRuleCreateNew": "Opret ny livscyklusregel",
  "settings.lifecycleRuleValidationRequired":
    "Navn, matcherkilde og en handling er påkrævet.",
  "settings.lifecycleRuleConfirmDiscardTitle": "Kassér ikke-gemte ændringer?",
  "settings.lifecycleRuleConfirmDiscardDescription":
    "Editoren til livscyklusregler har ikke-gemte ændringer, der går tabt.",
  "settings.lifecycleRuleDeleting": "Slet livscyklusreglen {{name}}?",
  "settings.noLifecycleRulesFound": "Ingen livscyklusregler endnu.",
  "settings.lifecycleActionDoNothing": "Gør intet",
  "settings.lifecycleActionUnmonitorScopeKeepFiles":
    "Stop overvågning af omfanget, behold filer",
  "settings.lifecycleActionDeleteTitleAndFiles": "Slet titlen og dens filer",
  "settings.lifecycleActionUnmonitorTitleDeleteAllFiles":
    "Stop overvågning af titlen, slet alle filer",
  "settings.lifecycleActionUnmonitorShowDeleteExistingFiles":
    "Stop overvågning af serien, slet eksisterende filer",
  "settings.lifecycleActionUnmonitorScopeDeleteFiles":
    "Stop overvågning af omfanget, slet dets filer",
  "settings.lifecycleActionUnmonitorSeasonDeleteFilesThenDeleteShowIfEmpty":
    "Stop overvågning af sæsonen, slet dens filer, og slet derefter serien, hvis den er tom",
  "settings.lifecycleActionUnmonitorSeasonThenUnmonitorShowIfEmpty":
    "Stop overvågning af sæsonen, og stop derefter overvågning af serien, hvis den er tom",
  "settings.lifecycleActionChangeQualityProfileAndSearchIfChanged":
    "Skift kvalitetsprofil, og søg, hvis den blev ændret",
  "settings.lifecyclePreviewTitle": "Forhåndsvisning",
  "settings.lifecyclePreviewSubtitle":
    "Kør matcheren mod titler, sæsoner eller afsnit i dens omfang. Forhåndsvisningen viser, hvad der ville matche, og ændrer intet.",
  "settings.lifecyclePreviewLibrary": "Bibliotek",
  "settings.lifecyclePreviewLibraryPlaceholder": "Vælg et bibliotek",
  "settings.lifecyclePreviewLimit": "Emner",
  "settings.lifecyclePreviewLimitHelp": "Op til {{max}} emner pr. kørsel.",
  "settings.lifecyclePreviewRun": "Kør forhåndsvisning",
  "settings.lifecyclePreviewRunning": "Kører forhåndsvisning…",
  "settings.lifecyclePreviewNoTitles": "Ingen titler blev evalueret.",
  "settings.lifecyclePreviewColOutcome": "Udfald",
  "settings.lifecyclePreviewColReasons": "Årsagskoder",
  "settings.lifecyclePreviewOutcomeMatch": "MATCH",
  "settings.lifecyclePreviewOutcomeNoMatch": "INGEN MATCH",
  "settings.lifecyclePreviewOutcomeUnknown": "UKENDT",
  "settings.lifecyclePreviewOutcomeError": "FEJL",
  "settings.lifecyclePreviewMeta": "Evalueret {{time}} · matcher {{hash}}",
  "settings.lifecyclePreviewRuleSelect": "Regel",
  "settings.lifecyclePreviewRuleSelectPlaceholder": "Vælg en gemt regel",
  "settings.lifecycleRuleUpdated": "Livscyklusregel opdateret.",
  "settings.lifecycleRuleCreated":
    "Livscyklusregel oprettet og gemt som deaktiveret.",
  "settings.lifecycleRuleDeleted": "Livscyklusreglen {{name}} er slettet.",
  "settings.lifecycleRuleState": "Tilstand",
  "settings.lifecycleRuleStateHelp":
    "Deaktiverede regler evalueres aldrig. Prøvekørsel registrerer kandidater uden at handle på dem. Aktiverede regler handler på deres kandidater, når hver henstandsperiode er udløbet.",
  "settings.lifecycleRuleStateUpdated": "{{name}} opdateret.",
  "settings.lifecycleRuleStateDisabled": "Deaktiveret",
  "settings.lifecycleRuleStateDisabledHelp": "Evalueres aldrig.",
  "settings.lifecycleRuleStateDryRun": "Prøvekørsel",
  "settings.lifecycleRuleStateDryRunHelp":
    "Registrerer kandidater; foretager sig intet.",
  "settings.lifecycleRuleStateEnabled": "Aktiveret",
  "settings.lifecycleRuleStateEnabledHelp":
    "Handler på kandidater, når deres henstandsperiode udløber.",
  "settings.lifecycleRuleEditedSinceEnabled":
    "Redigeret, efter den blev aktiveret. Gennemgå kandidaterne, og aktivér den igen.",
  "settings.lifecycleRuleSystemOwned": "Indbygget",
  "settings.lifecycleRuleView": "Vis",
  "settings.lifecycleRuleViewTitle": "Vis indbygget regel",
  "settings.lifecycleRuleSystemOwnedNote":
    "Denne regel følger med Scryer og kan ikke redigeres. Angiv dens tilstand fra reglelisten.",
  "settings.lifecycleSwitchEnabled": "Livscyklus",
  "settings.lifecycleSwitchEnabledHelp":
    "Evaluer regler, og vis deres kandidater på denne instans.",
  "settings.lifecycleSwitchActionsPaused": "Sæt alle handlinger på pause",
  "settings.lifecycleSwitchActionsPausedHelp":
    "Mens der er pause, bliver aktiverede regler ved med at registrere kandidater, men intet får stoppet overvågning, ændres eller slettes.",
  "settings.lifecycleSwitchesLocked":
    "Læsning af livscyklusindstillingerne kræver tilladelse til systemindstillinger. Spørg en administrator, om livscyklusregler er slået til, og om handlinger er sat på pause.",
  "settings.lifecycleSwitchesUpdated": "Livscyklusindstillinger opdateret.",
  "settings.lifecycleUnpauseConfirmTitle": "Genoptag livscyklushandlinger?",
  "settings.lifecycleUnpauseConfirmBody":
    "Aktiverede regler handler på deres kandidater, efterhånden som hver henstandsperiode udløber, herunder regler, der sletter filer.",
  "settings.lifecycleUnpauseConfirmAction": "Genoptag handlinger",
  "settings.lifecycleCandidatesEmptyLifecycleOff":
    "Livscyklusregler er ikke slået til for denne instans, så der vises ingen kandidater.",
  "settings.lifecycleCandidatesEmptyAllDisabled":
    "Alle regler er deaktiveret, så intet evalueres. Sæt først en regel til Prøvekørsel.",
  "settings.lifecycleArmDestructiveIntro":
    "{{name}} sletter filer. Når den er aktiveret, handler den på kandidaterne nedenfor, efterhånden som hver henstandsperiode udløber, medmindre handlinger er sat på pause.",
  "settings.lifecycleArmDestructiveTitle":
    "Aktivér en regel, der sletter filer?",
  "settings.lifecycleArmDestructiveLoading":
    "Tæller de kandidater, reglen allerede har…",
  "settings.lifecycleArmDestructiveCount":
    "{{count}} kandidater kan blive handlet på.",
  "settings.lifecycleArmDestructiveCount.one":
    "{{count}} kandidat kan blive handlet på.",
  "settings.lifecycleArmDestructiveNoCandidates":
    "Reglen har ingen kandidater, der kan handles på lige nu.",
  "settings.lifecycleArmDestructiveCountChanged":
    "Antallet af kandidater er ændret: reglen har nu {{count}}. Bekræft det aktuelle antal for at fortsætte.",
  "settings.lifecycleArmDestructiveAcknowledge":
    "Aktivér sletning af filer for {{count}} titler.",
  "settings.lifecycleArmDestructiveAcknowledge.one":
    "Aktivér sletning af filer for {{count}} titel.",
  "settings.lifecycleArmDestructiveConfirm": "Aktivér",
  "settings.lifecycleCandidatesTitle": "Forsvinder snart",
  "settings.lifecycleCandidatesSubtitle":
    "Titler, som en regel har matchet, med de tidligst forfaldne først. Der er endnu ikke handlet på noget her.",
  "settings.lifecycleCandidatesFilterRule": "Regel",
  "settings.lifecycleCandidatesFilterState": "Tilstand",
  "settings.lifecycleCandidatesFilterLibrary": "Bibliotek",
  "settings.lifecycleCandidatesAllRules": "Alle regler",
  "settings.lifecycleCandidatesAllStates": "Alle tilstande",
  "settings.lifecycleCandidatesAllLibraries": "Alle biblioteker",
  "settings.lifecycleCandidatesColRule": "Regel",
  "settings.lifecycleCandidatesColState": "Tilstand",
  "settings.lifecycleCandidatesColFirstMatched": "Første match",
  "settings.lifecycleCandidatesColDue": "Forfalder",
  "settings.lifecycleCandidatesHeldSince": "Tilbageholdt siden {{time}}",
  "settings.lifecycleCandidatesEmpty":
    "Ingen kandidater passer til disse filtre.",
  "settings.lifecycleCandidateExclude": "Udelad denne titel",
  "settings.lifecycleCandidateStateObserving": "Observerer",
  "settings.lifecycleCandidateStatePendingAction": "Afventer handling",
  "settings.lifecycleCandidateStateDue": "Forfalden",
  "settings.lifecycleCandidateStateExecuting": "Udfører",
  "settings.lifecycleCandidateStateSucceeded": "Lykkedes",
  "settings.lifecycleCandidateStateFailed": "Mislykket",
  "settings.lifecycleCandidateStateCanceled": "Annulleret",
  "settings.lifecycleCandidateStateExcluded": "Udeladt",
  "settings.lifecycleCandidateStateBlocked": "Blokeret",
  "settings.lifecycleCountdownDueNow": "Forfalder nu",
  "settings.lifecycleCountdownInMinutes": "om {{count}} min",
  "settings.lifecycleCountdownInHours": "om {{count}} t",
  "settings.lifecycleCountdownInDays": "om {{count}} d",
  "settings.lifecycleCountdownOverdueMinutes": "{{count}} min forsinket",
  "settings.lifecycleCountdownOverdueHours": "{{count}} t forsinket",
  "settings.lifecycleCountdownOverdueDays": "{{count}} d forsinket",
  "settings.lifecycleRunScope": "Omfang",
  "settings.lifecycleRunScopeAll": "Alle regler",
  "settings.lifecycleRunEvaluationNow": "Evaluer nu",
  "settings.lifecycleRunEvaluationRunning": "Evaluerer…",
  "settings.lifecycleRunActionsNow": "Kør handlinger nu",
  "settings.lifecycleRunActionsRunning": "Kører handlinger…",
  "settings.lifecycleRunActionsNeedsRule":
    "Vælg én regel ovenfor for at handle på den nu.",
  "settings.lifecycleRunActionsHeldHelp":
    "At handle nu evaluerer først reglen, ligesom hver planlagt kørsel gør, så den ser på tilbageholdte titler igen. En titel, som evalueringen tilføjer, og som allerede er forfalden, f.eks. under en regel uden henstandsperiode, bliver handlet på i samme kørsel, sletninger inklusive.",
  "error.reason.LIFECYCLE_ACTION_RUN_RULE_REQUIRED":
    "Vælg den regel, der skal handles på. Regler handler kun for sig selv, så at handle nu kræver én regel.",
  "settings.lifecycleRunStarted": "Kørsel startet.",
  "settings.lifecycleRunNotStarted": "Intet blev startet: {{message}}",
  "settings.lifecycleEvaluationRunsTitle": "Evalueringskørsler",
  "settings.lifecycleEvaluationRunsEmpty":
    "Der er endnu ikke registreret nogen evalueringskørsler.",
  "settings.lifecycleActionRunsTitle": "Handlingskørsler",
  "settings.lifecycleActionRunsEmpty":
    "Der er endnu ikke registreret nogen handlingskørsler.",
  "settings.lifecycleRunColStarted": "Startet",
  "settings.lifecycleRunColStatus": "Status",
  "settings.lifecycleRunColCounts": "Antal",
  "settings.lifecycleRunColDuration": "Varighed",
  "settings.lifecycleRunCounts":
    "{{evaluated}} evalueret · {{matched}} matchet · {{noMatch}} intet match · {{unknown}} ukendt · {{errors}} fejl",
  "settings.lifecycleRunDuration": "{{seconds}} s",
  "settings.lifecycleRunRevision": "rev. {{revision}}",
  "settings.lifecycleRunStatusRunning": "Kører",
  "settings.lifecycleRunStatusSucceeded": "Lykkedes",
  "settings.lifecycleRunStatusFailed": "Mislykket",
  "settings.lifecycleRunStatusHeld": "Tilbageholdt",
  "settings.lifecycleRunStatusAlreadySatisfied": "Allerede opfyldt",
  "settings.lifecycleRunStatusSkipped": "Sprunget over",
  "settings.lifecycleActionRunColAttempt": "Forsøg",
  "settings.lifecycleExclusionsTitle": "Undtagelser",
  "settings.lifecycleExclusionsSubtitle":
    "Titler, som en livscyklusregel aldrig må handle på. En global undtagelse gælder for alle regler.",
  "settings.lifecycleExclusionsEmpty": "Ingen undtagelser.",
  "settings.lifecycleExclusionColScope": "Omfang",
  "settings.lifecycleExclusionColReason": "Årsag",
  "settings.lifecycleExclusionColCreated": "Tilføjet",
  "settings.lifecycleExclusionScopeGlobal": "Alle regler",
  "settings.lifecycleExclusionRemove": "Fjern undtagelse",
  "settings.lifecycleExclusionRemoved": "Undtagelsen for {{title}} er fjernet.",
  "settings.lifecycleExclusionRemoving": "Fjern undtagelsen for {{title}}?",
  "settings.lifecycleExcludeTitle": "Undtag fra livscyklusregler",
  "settings.lifecycleExcludeBody":
    "{{title}} undtages fra og med næste evaluering, og dens kandidat flyttes til undtaget.",
  "settings.lifecycleExcludeScope": "Omfang",
  "settings.lifecycleExcludeScopeGlobal": "Alle regler",
  "settings.lifecycleExcludeReason": "Årsag",
  "settings.lifecycleExcludeReasonPlaceholder":
    "Hvorfor denne titel undtages (valgfrit)",
  "settings.lifecycleExcludeConfirm": "Undtag",
  "settings.lifecycleExcluded": "{{title}} er undtaget fra livscyklusregler.",
  "settings.refLifecycleTitle": "Reference for livscyklusinput",
  "settings.refLifecycleIntro":
    "Hver livscyklusregel modtager ét inputobjekt pr. emne: input.subject angiver, hvad der evalueres, input.library angiver, hvor det ligger, input.facts indeholder faktaøjebliksbilledet, og evalueringskonvolutten ligger direkte på input. Et faktum er en almindelig værdi, og nøglen mangler simpelthen, når der ikke er noget at rapportere – så skriv input.facts.monitored, ikke en statuskontrol. Hvis en regel læser et faktum, som Scryer ikke kunne observere for det emne, tilbageholder Scryer emnet for dig; du behøver aldrig selv at skrive den kontrol.",
  "settings.refLifecycleOutputTitle": "Regeloutput",
  "settings.refLifecycleOutputIntro":
    "En regel angiver, hvad der skal gøres, ved at definere actions plus de valgfrie unknown og reasons. Et emne matcher, når mindst én handling gælder for det. En beslutning, der ikke har præcis denne form, afvises i stedet for at blive tvunget om.",
  "settings.refLifecycleOutputUnknown":
    "unknown – boolesk. Sæt den, når reglen selv ikke kan se nok til at afgøre; unknown slår altid et match. Fakta, som Scryer ikke kunne observere, håndteres allerede for dig, så dette er kun til dine egne vurderinger.",
  "settings.refLifecycleOutputReasons":
    "reasons – en liste eller et sæt med op til 32 korte maskinkoder på højst 120 tegn hver, der forklarer beslutningen. De gemmes på kandidaten og vises i forhåndsvisningen.",
  "settings.refLifecycleOutputNoPackage":
    "Skriv ikke en package- eller import-linje. Scryer tilføjer begge, når reglen gemmes, og fjerner dem igen til editoren.",
  "settings.refLifecycleSectionInput": "– Evalueringskonvolutten",
  "settings.refLifecycleInputSchemaVersion":
    "Version af det livscyklusinputdokument, reglen er skrevet til",
  "settings.refLifecycleInputEvaluationTime":
    "RFC3339-tidspunkt, der registreres én gang pr. kørsel, så alle emner sammenlignes med det samme ur. Brug det til datoberegninger – time.now_ns() findes, men det ville få det samme emne til at afgøre forskelligt ved et nyt forsøg.",
  "settings.refLifecycleSectionSubject":
    "– Titlen, sæsonen eller afsnittet, der evalueres",
  "settings.lifecycleFileSummary": "{{count}} filer · {{size}}",
  "settings.lifecycleFileSummary.one": "{{count}} fil · {{size}}",
  "settings.lifecycleTestTitle": "Vælg en titel at teste",
  "settings.lifecyclePreviewExcluded": "Undtaget fra handlinger",
  "settings.lifecyclePreviewEstimatedDue": "Hvis matchet nu: {{time}}",
  "settings.lifecyclePreviewDue": "Henstandsfrist: {{time}}",
  "settings.lifecyclePreviewSubject": "Testemne",
  "settings.lifecyclePreviewSample": "Biblioteksudsnit",
  "settings.lifecycleRuleTemplate": "Skabelon",
  "settings.lifecycleRuleTemplatePlaceholder": "Start fra en skabelon",
  "settings.lifecycleFileDeleted": "Slettet",
  "settings.lifecycleFilePending": "Venter",
  "settings.lifecycleFileColPath": "Fil",
  "settings.lifecycleFileResults": "Filresultater",
  "settings.lifecycleFileProgress":
    "{{completed}} slettet · {{remaining}} tilbage",
  "settings.refLifecycleSubjectId":
    "Scryer-titel-, samlings- eller afsnits-id for det valgte omfang",
  "settings.refLifecycleCollectionId":
    "Id for den ejende sæsonsamling for sæson- og afsnitsemner, når det kendes",
  "settings.refLifecycleSubjectKind":
    "Granularitet, der evalueres: title, season eller episode",
  "settings.refLifecycleSubjectTitleId":
    "Scryer-id for den titel, emnet tilhører",
  "settings.refLifecycleSubjectSeasonNumber":
    "Sæsonnummer for sæson- og afsnitsemner, når det kendes",
  "settings.refLifecycleSubjectEpisodeId":
    "Afsnits-id; kun til stede for afsnitsemner",
  "settings.refLifecycleSubjectFacet":
    "Titlens mediefacet (movie, series, anime)",
  "settings.refLifecycleSubjectName":
    "Visningsnavn for titlen, sæsonen eller afsnittet",
  "settings.refLifecycleSubjectYear": "Titlens udgivelsesår, når det kendes",
  "settings.refLifecycleSectionLibrary": "– Det bibliotek, emnet ligger i",
  "settings.refLifecycleLibraryId":
    "Id for det bibliotek, der indeholder emnet",
  "settings.refLifecycleLibraryName": "Visningsnavn for det bibliotek",
  "settings.refLifecycleSectionQualityProfile":
    "– Den kvalitetsprofil, evalueringen gælder",
  "settings.refLifecycleQualityProfileId":
    "Kvalitetsprofilens id, når det kendes",
  "settings.refLifecycleQualityProfileName":
    "Kvalitetsprofilens navn, når det kendes",
  "settings.refLifecycleQualityProfileMain":
    "Om det er titlens primære kvalitetsprofil",
  "settings.refLifecycleQualityProfileEvaluation":
    '"title" afgør handlinger for hele titlen over alle filer; "quality_profile" afgør fil-, søge-, kvalitetsprofil- og underteksthandlinger kun for denne profils filer',
  "settings.refLifecycleSectionSeason": "Sæson (kun sæsonhandlinger)",
  "settings.refLifecycleSeasonId": "Id for den sæson, der afgøres.",
  "settings.refLifecycleSeasonFacts":
    "Sæsonens egne fakta, læst af sæsonhandlinger som delete_season_files.",
  "settings.refLifecycleSeasonObservations":
    "Observationskonvolutter for sæsonens fakta.",
  "settings.refLifecycleSectionEpisode": "Afsnit (kun afsnitshandlinger)",
  "settings.refLifecycleEpisodeId": "Id for det afsnit, der afgøres.",
  "settings.refLifecycleEpisodeNumber":
    "Afsnitsnummer i sæsonen, når det kendes.",
  "settings.refLifecycleEpisodeFacts":
    "Afsnittets egne fakta, læst af afsnitshandlinger som delete_episode_files.",
  "settings.refLifecycleEpisodeObservations":
    "Observationskonvolutter for afsnittets fakta.",
  "settings.refLifecycleFactsStorageRoots":
    "Én post for hver konfigureret rod, emnets filer ligger på, med rodens ledige plads. Ukendt, når nogen af de rødder ikke kan læses.",
  "settings.refLifecycleSectionStorageRoots": "Lagerrod",
  "settings.refLifecycleStorageRootId": "Id for den konfigurerede rod.",
  "settings.refLifecycleStorageRootPath": "Sti til den konfigurerede rod.",
  "settings.refLifecycleStorageRootAvailableBytes":
    "Ledige bytes på rodens drev.",
  "settings.refLifecycleStorageRootTotalBytes": "Samlede bytes på rodens drev.",
  "settings.refLifecycleStorageRootAvailablePercent":
    "Ledig plads på rodens drev i procent af det samlede.",
  "settings.refLifecycleFactsStorageRootsValue":
    "De rødder, emnets filer ligger på, når det kendes.",
  "settings.refLifecycleSectionFacts":
    "– Faktaøjebliksbilledet; hvert faktum er en almindelig værdi, og nøglen mangler, når faktummet er fraværende eller ikke kunne observeres",
  "settings.refLifecycleFactsMonitored": "Om emnet er overvåget",
  "settings.refLifecycleFactsTags":
    "Brugerdefinerede mærker arvet fra den ejende titel, med små bogstaver, fra det mærkeregister, en administrator vedligeholder under Indstillinger; reserverede scryer:-indstillingsposter er udeladt",
  "settings.refLifecycleFactsQualityProfileId":
    "Kvalitetsprofil arvet fra den ejende titel",
  "settings.refLifecycleFactsAddedAt":
    "Hvornår emnet blev føjet til biblioteket",
  "settings.refLifecycleFactsAddedByUserId":
    "Hvilken bruger der tilføjede emnet; fraværende, når en scanning eller opdagelse oprettede det",
  "settings.refLifecycleFactsAddedByUsername":
    "Navn på den bruger, der tilføjede emnet",
  "settings.refLifecycleFactsRequested": "Om en medieanmodning oprettede emnet",
  "settings.refLifecycleFactsRequestedByUserIds":
    "Brugere, der anmodede om emnet: indsenderen plus eventuelle yderligere anmodere",
  "settings.refLifecycleFactsRequestedByUsernames": "Navne på disse anmodere",
  "settings.refLifecycleFactsRequestedAt":
    "Hvornår der første gang blev anmodet om titlen",
  "settings.refLifecycleFactsFirstImportedAt":
    "Hvornår en fil første gang blev importeret for emnet",
  "settings.refLifecycleFactsLastUpgradedAt":
    "Hvornår emnet sidst fik en opgradering. Indsamles endnu ikke, så det er altid ukendt.",
  "settings.refLifecycleFactsHasFile": "Om emnet har mindst én fil på disken",
  "settings.refLifecycleFactsFileCount": "Hvor mange filer emnet har på disken",
  "settings.refLifecycleFactsTotalFileSizeBytes":
    "Samlet størrelse på disken af emnets filer",
  "settings.refLifecycleFactsFiles": "Emnets filer med mediedetaljer pr. fil",
  "settings.refLifecycleFactsEpisodeCount": "Hvor mange afsnit emnet dækker",
  "settings.refLifecycleFactsEpisodeFileCount":
    "Hvor mange af disse afsnit der har en fil",
  "settings.refLifecycleFactsMonitoredEpisodeCount":
    "Hvor mange af disse afsnit der er overvåget",
  "settings.refLifecycleFactsPolicySkippedEpisodeCount":
    "Hvor mange af disse afsnit der ikke overvåges, fordi politikken for fyld- eller resuméafsnit springer dem over",
  "settings.refLifecycleFactsEpisodePositionByAirDate":
    "Afsnittets rang efter sendedato i serien",
  "settings.refLifecycleFactsSeasonPositionByAirDate":
    "Sæsonens rang efter nyeste egnede downloadede afsnit",
  "settings.refLifecycleFactsActiveDownloads":
    "Om emnet har en download i gang. Indsamles endnu ikke, så det er altid ukendt.",
  "settings.refLifecycleFactsWatchedByUserIds":
    "Brugere, der har set emnet. For en sæson eller en hel serie kun brugere, der har set alle sendte afsnit i den, også afsnit med manglende filer. Fremtidige afsnit er udeladt; uafklarede sendedatoer eller ufuldstændige signaler er ukendte. En sæson eller serie uden sendte afsnit er aldrig fuldført.",
  "settings.refLifecycleFactsLastWatchedAt":
    "Hvornår emnet sidst blev afspillet af nogen",
  "settings.refLifecycleFactsWatchedByUsernames":
    "Navne på de brugere, der har set emnet",
  "settings.refLifecycleFactsWatchedByUsers":
    "Hver bruger, der har set emnet, med deres seneste afspilning og hvor mange gange de har afspillet det",
  "settings.refLifecycleFactsWatchedByAnyRequester":
    "Om mindst én af emnets anmodere har afspillet det",
  "settings.refLifecycleFactsWatchedByAllRequesters":
    "Om alle emnets anmodere har afspillet det",
  "settings.refLifecycleFactsRequestLeaseState":
    "Samlet tilstand for emnets anmodningslejeaftaler: none, dormant, active eller expired",
  "settings.refLifecycleFactsRequestLeaseExpiresAt":
    "Hvornår den sidste aktive lejeaftale på emnet udløber",
  "settings.refLifecycleFactsActiveRetentionClaims":
    "Hvor mange anmodningslejeaftaler der stadig holder emnet",
  "settings.refLifecycleFactsListsAddedByList":
    "Om en liste i stedet for en person føjede emnet til biblioteket",
  "settings.refLifecycleFactsListsOnEnabledList":
    "Om en aktiveret liste, offentlig eller personlig, stadig har emnet",
  "settings.refLifecycleFactsListsNames":
    "Navne på de aktiverede offentlige lister, der stadig har emnet",
  "settings.refLifecycleFactsListsLeftAll":
    "Om alle lister, der nogensinde har haft emnet, har droppet det",
  "settings.refLifecycleFactsListsLeftAt":
    "Hvornår den sidste liste droppede emnet",
  "settings.refLifecycleFactsListsLastListName":
    "Den offentlige liste, emnet senest forlod",
  "settings.refLifecycleFactsListsEnabledIds":
    "Id'er for de aktiverede lister, offentlige eller personlige, der stadig har emnet",
  "settings.refLifecycleFactsListsPublicCount":
    "Hvor mange offentlige lister der stadig har emnet",
  "settings.refLifecycleFactsListsPersonalCount":
    "Hvor mange personlige lister der stadig har emnet",
  "settings.refLifecycleFactsListsFirstSeenAt":
    "Hvornår en liste, der stadig har emnet, første gang havde det",
  "settings.refLifecycleFactsListsLastSeenAt":
    "Hvornår en liste, der stadig har emnet, sidst havde det",
  "settings.refLifecycleFactsListsDaysOnList":
    "Hele dage, siden en liste, der stadig har emnet, første gang havde det",
  "settings.refLifecycleFactsListsBestRank":
    "Den bedste (laveste) rang, en liste, der stadig har emnet, giver det",
  "settings.refLifecycleFactsListsOnLeave":
    "Hvad de aktiverede lister, der har emnet, gør, når de dropper det",
  "settings.refLifecycleFactsListsLeftHandled":
    "Om hver listeafgang har fået sin afgangshandling anvendt",
  "settings.refLifecycleFactsListsMembershipStates":
    "Emnets tilstande på de lister, der stadig har det",
  "settings.refLifecycleFactsRequestOrigin":
    "Hvor anmodningen, der oprettede titlen, kom fra",
  "settings.refLifecycleFactsRequestListName":
    "Den offentlige liste, der anmodede om titlen",
  "settings.refLifecycleObsStatus":
    "known, absent eller unknown. absent betyder, at kilden svarede, og at der ingen værdi er; unknown betyder, at Scryer ikke kunne finde ud af det. Test dette, før du læser value – et ukendt faktum tvinges aldrig om til false, 0 eller en tom streng.",
  "settings.refLifecycleSectionObservations":
    "– De samme fakta som fulde konvolutter til regler, der skal skelne absent fra unknown eller læse årsagen. Når du læser et faktum her, fravælger du den automatiske tilbageholdelse for det faktum: du tager ansvaret for det treværdige svar.",
  "settings.refLifecycleSectionObsFiles":
    "– Én post pr. fil i input.observations.files.value",
  "settings.refLifecycleObsObservedAt":
    "Hvornår værdien blev observeret, hvis kilden registrerede et tidspunkt",
  "settings.refLifecycleObsReason":
    "Stabil maskinkode, der forklarer, hvorfor faktummet er ukendt, eller hvorfor et fraværende faktum ingen værdi har",
  "settings.refLifecycleFactsMonitoredValue": "true, når emnet er overvåget",
  "settings.refLifecycleFactsTagsValue":
    "Brugerdefinerede mærkenavne med små bogstaver fra administratorens mærkeregister; aldrig reserverede scryer:-indstillingsposter",
  "settings.refLifecycleFactsQualityProfileIdValue":
    "Id for den tildelte kvalitetsprofil",
  "settings.refLifecycleFactsAddedAtValue":
    "RFC3339-tidsstempel for, hvornår emnet blev tilføjet",
  "settings.refLifecycleFactsAddedByUserIdValue":
    "Id for den bruger, der tilføjede emnet; årsagen er title_added_by_system, når ingen gjorde det",
  "settings.refLifecycleFactsAddedByUsernameValue":
    "Brugernavn for den bruger; unknown med årsagen user_not_found, når kontoen er væk",
  "settings.refLifecycleFactsRequestedValue":
    "true, når mindst én medieanmodning oprettede emnet; ellers et bekræftet false",
  "settings.refLifecycleFactsRequestedByUserIdsValue":
    "Anmoder-id'er uden dubletter; en tom liste, når der ikke blev anmodet om emnet",
  "settings.refLifecycleFactsRequestedByUsernamesValue":
    "Anmodernes brugernavne; unknown med årsagen user_not_found, når nogen af disse konti er væk",
  "settings.refLifecycleFactsRequestedAtValue":
    "RFC 3339-tidspunkt for den ældste anmodning, der oprettede titlen; absent med årsagen title_not_requested, når ingen anmodning oprettede den",
  "settings.refLifecycleFactsFirstImportedAtValue":
    "RFC3339-tidsstempel for den første import",
  "settings.refLifecycleFactsLastUpgradedAtValue":
    "Altid unknown med årsagen not_yet_collected: Scryer registrerer endnu ikke opgraderinger, så en regel, der læser det, tilbageholdes",
  "settings.refLifecycleFactsHasFileValue":
    "true, når mindst én fil er på disken",
  "settings.refLifecycleFactsFileCountValue": "Antal filer på disken",
  "settings.refLifecycleFactsTotalFileSizeBytesValue":
    "Samlet størrelse af disse filer i bytes",
  "settings.refLifecycleFactsFilesValue":
    "Én post pr. fil; se input.observations.files.value[] nedenfor",
  "settings.refLifecycleFactsEpisodeCountValue": "Antal afsnit i omfanget",
  "settings.refLifecycleFactsEpisodeFileCountValue":
    "Antal af disse afsnit, der har en fil",
  "settings.refLifecycleFactsMonitoredEpisodeCountValue":
    "Antal af disse afsnit, der er overvåget",
  "settings.refLifecycleFactsPolicySkippedEpisodeCountValue":
    "Antal af disse afsnit, der ikke overvåges på grund af politikken for fyld- eller resuméafsnit; altid 0 for en titel, der ikke er anime",
  "settings.refLifecycleFactsEpisodePositionByAirDateValue":
    "Rang 1 er det nyeste egnede downloadede, sendte afsnit, der ikke er et specialafsnit. Ved ens sendedatoer bruges sæson- og afsnitsnumre og derefter stabile id'er.",
  "settings.refLifecycleFactsSeasonPositionByAirDateValue":
    "Rang 1 er sæsonen med det nyeste egnede downloadede, sendte afsnit, der ikke er et specialafsnit. Beskyttede filer optager stadig en rang.",
  "settings.refLifecycleFactsActiveDownloadsValue":
    "Altid unknown med årsagen not_yet_collected: downloadtilstand læses endnu ikke, så en regel, der læser det, tilbageholdes",
  "settings.refLifecycleFactsWatchedByUserIdsValue":
    "Id'er for alle, der har afspillet det, sorteret og uden dubletter; en tom liste betyder, at ingen har. For en sæson eller serie tæller en person først, når vedkommende har set alle sendte afsnit i den, også manglende filer. Fremtidige afsnit er udeladt; manglende afsnitshistorik eller uafklarede sendedatoer er ukendte. Afspilningsfakta er ukendte, når ingen medieserver er forbundet (no_media_server_connection), når en forbindelse aldrig er synkroniseret fejlfrit (signal_sync_never_succeeded), når den seneste fejlfri synkronisering er over 48 timer gammel (signals_stale), når ingen har en verificeret tilknyttet medieserverkonto (no_linked_participants), når tilknyttede konti findes, men ingen synkronisering har læst dem endnu (participants_not_yet_swept), og når en afspilning ikke kan tilskrives en Scryer-bruger (signal_identity_missing).",
  "settings.refLifecycleFactsWatchedByUsernamesValue":
    "Brugernavne for watched_by_user_ids i samme rækkefølge; unknown, når disse id'er er det, og unknown med årsagen user_not_found, når nogen af disse konti er væk",
  "settings.refLifecycleFactsWatchedByUsersValue":
    "Én post pr. bruger i watched_by_user_ids i samme rækkefølge, samlet over alle observerede medieservere; unknown, når watched_by_usernames er det",
  "settings.refLifecycleFactsLastWatchedAtValue":
    "RFC3339-tidsstempel for den seneste afspilning; absent med årsagen never_watched, når ingen har afspillet det, og unknown med årsagen play_time_missing, når en afspilning ikke har et registreret tidspunkt",
  "settings.refLifecycleFactsWatchedByAnyRequesterValue":
    "true, når mindst én anmoder har afspillet det; kendt false for en sæson eller serie uden sendte afsnit; absent med årsagen title_not_requested, når ingen anmodede om emnet, og unknown med årsagen requester_not_linked, når en anmoder ikke har en tilknyttet medieserverkonto, eller requester_not_yet_swept, når en anmoders tilknyttede konto endnu ikke er læst af en synkronisering",
  "settings.refLifecycleFactsWatchedByAllRequestersValue":
    "true, når alle anmodere har afspillet det; kendt false for en sæson eller serie uden sendte afsnit; absent med årsagen title_not_requested, når ingen anmodede om emnet, og unknown med årsagen requester_not_linked, når en anmoder ikke har en tilknyttet medieserverkonto, eller requester_not_yet_swept, når en anmoders tilknyttede konto endnu ikke er læst af en synkronisering",
  "settings.refLifecycleFactsRequestLeaseStateValue":
    "none, når der aldrig er skrevet en anmodningslejeaftale for emnet, dormant, når en lejeaftale venter på den første import, active, mens en lejeaftale løber, og expired, når alle lejeaftaler er udløbet. En lejeaftale, der blev frigivet eller konverteret, er trukket tilbage i stedet for brugt op, så den gør ikke tilstanden expired. Udløb måles mod evalueringstidspunktet, så en lejeaftale læses som expired, i samme øjeblik dens vindue lukker.",
  "settings.refLifecycleFactsRequestLeaseExpiresAtValue":
    "RFC3339-tidsstempel for det seneste udløb blandt de aktive lejeaftaler; absent med årsagen no_live_lease, når intet holder emnet",
  "settings.refLifecycleFactsActiveRetentionClaimsValue":
    "Antal lejeaftaler, der stadig holder emnet, inklusive dormant",
  "settings.refLifecycleFactsListsAddedByListValue":
    "true, når en listesynkronisering oprettede titlen; unknown med årsagen list_store_unreadable, når listelageret ikke kunne læses",
  "settings.refLifecycleFactsListsOnEnabledListValue":
    "true, så længe mindst én aktiveret liste har emnet",
  "settings.refLifecycleFactsListsNamesValue":
    "Kun navne på offentlige lister, sorteret; et medlems personlige liste nævnes aldrig ved navn",
  "settings.refLifecycleFactsListsLeftAllValue":
    "true, når alle lister, der havde emnet, har droppet det; false, mens én stadig har det, eller når ingen liste nogensinde havde det",
  "settings.refLifecycleFactsListsLeftAtValue":
    "RFC3339-tidsstempel; absent med årsagen not_left_every_list, så længe en liste stadig har emnet",
  "settings.refLifecycleFactsListsLastListNameValue":
    "Navnet på den offentlige liste; absent med årsagen no_public_list_left, når emnet aldrig har forladt en offentlig liste",
  "settings.refLifecycleFactsListsEnabledIdsValue":
    "Liste-id'er, sorteret; aldrig et listenavn",
  "settings.refLifecycleFactsListsPublicCountValue":
    "Antal offentlige lister, aktiverede eller på pause",
  "settings.refLifecycleFactsListsPersonalCountValue":
    "Antal personlige lister, aktiverede eller på pause",
  "settings.refLifecycleFactsListsFirstSeenAtValue":
    "RFC3339-tidsstempel; absent med årsagen not_on_a_list, når ingen liste har emnet",
  "settings.refLifecycleFactsListsLastSeenAtValue":
    "RFC3339-tidsstempel; absent med årsagen not_on_a_list, når ingen liste har emnet",
  "settings.refLifecycleFactsListsDaysOnListValue":
    "Hele dage til evalueringstidspunktet; absent med årsagen not_on_a_list, når ingen liste har emnet",
  "settings.refLifecycleFactsListsBestRankValue":
    "Rangnummer; absent med årsagen no_list_rank, når ingen liste, der har emnet, rangerer det",
  "settings.refLifecycleFactsListsOnLeaveValue":
    "Sorterede værdier blandt keep, log, unmonitor og tag",
  "settings.refLifecycleFactsListsLeftHandledValue":
    "true, når hver afgang er håndteret; absent med årsagen no_list_left, når ingen liste har droppet emnet",
  "settings.refLifecycleFactsListsMembershipStatesValue":
    "Sorterede tilstande som in_library, added, requested eller held",
  "settings.refLifecycleFactsRequestOriginValue":
    "En af manual, public_list eller personal_list; absent med årsagen title_not_requested, når ingen anmodning oprettede titlen",
  "settings.refLifecycleFactsRequestListNameValue":
    "Navnet på den offentlige liste; absent med årsagen no_public_request_list for manuelle anmodninger og anmodninger fra personlige lister, fordi en personlig liste aldrig nævnes ved navn",
  "settings.refLifecycleSectionFiles": "– Én post pr. fil i input.facts.files",
  "settings.refLifecycleFileSizeBytes": "Filens størrelse i bytes",
  "settings.refLifecycleFileQuality":
    "Filens registrerede kvalitet (f.eks. 2160P, 1080P)",
  "settings.refLifecycleFileVideoCodec":
    "Filens videocodec (f.eks. H.265, H.264)",
  "settings.refLifecycleFileIs3d":
    "true, når mediemetadata angiver 3D-video. false betyder ikke registreret, inklusive filer, der endnu ikke er analyseret.",
  "settings.refLifecycleFileVideoWidth": "Videobredde i pixels",
  "settings.refLifecycleFileVideoHeight": "Videohøjde i pixels",
  "settings.refLifecycleFactsRuntimeMinutes":
    "Spilletid i minutter som angivet af metadataudbyderen",
  "settings.refLifecycleFactsOriginalLanguage": "Titlens originalsprog",
  "settings.refLifecycleFactsSeriesStatus":
    "En series status som angivet af metadataudbyderen, f.eks. continuing eller ended",
  "settings.refLifecycleFactsFirstAired":
    "Dato for seriens første udsendelse (ÅÅÅÅ-MM-DD)",
  "settings.refLifecycleFactsNetwork": "Den kanal, der sender serien",
  "settings.refLifecycleFactsStudio": "Det studie, der lavede titlen",
  "settings.refLifecycleFactsCountry": "Oprindelsesland",
  "settings.refLifecycleFactsPopularity":
    "Popularitetsscore fra metadataudbyderen",
  "settings.refLifecycleFactsReleaseDate":
    "En films udgivelsesdato (ÅÅÅÅ-MM-DD)",
  "settings.refLifecycleFactsDaysSinceAdded":
    "Hele dage, siden emnet blev tilføjet",
  "settings.refLifecycleFactsMaxVideoHeight":
    "Den højeste videostream blandt emnets filer i pixels",
  "settings.refLifecycleFactsSeasonCount":
    "Antal sæsoner i serien, specialafsnit ikke medregnet",
  "settings.refLifecycleFactsAiredEpisodeCount":
    "Antal almindelige afsnit af serien, der er sendt",
  "settings.refLifecycleFactsUnairedEpisodeCount":
    "Antal almindelige afsnit af serien, der ikke er sendt",
  "settings.refLifecycleFactsMissingEpisodeCount":
    "Antal sendte, overvågede afsnit af serien uden en fil",
  "settings.refLifecycleFactsAiredEpisodeFilePercent":
    "Sendte afsnit med en fil i procent af sendte afsnit",
  "settings.refLifecycleFactsLatestSeasonNumber":
    "Nummer på seriens seneste sæson",
  "settings.refLifecycleFactsLatestAiredEpisodeDate":
    "Sendedato for seriens senest sendte afsnit (ÅÅÅÅ-MM-DD)",
  "settings.refLifecycleFactsNextEpisodeAirDate":
    "Sendedato for seriens næste planlagte afsnit (ÅÅÅÅ-MM-DD)",
  "settings.refLifecycleFactsGenres": "Genrenavne fra titlens gemte metadata",
  "settings.refLifecycleFactsRating": "Titlens gemte vurderingsoversigt",
  "settings.refLifecycleFactsRatings":
    "Alle eksterne vurderinger bag vurderingsoversigten",
  "settings.refLifecycleFactsPlayCountTotal":
    "Afspilninger af emnet fra alle konti på alle aktiverede medieservere lagt sammen; den nævner ingen ved navn",
  "settings.refLifecycleFactsWatchlistedByUserIds":
    "Brugere, hvis ønskelister indeholder titlen",
  "settings.refLifecycleFactsWatchlistedByUsernames":
    "Brugernavne på de brugere, hvis ønskelister indeholder titlen",
  "settings.refLifecycleFactsWatchlistedByAnyone":
    "Om nogen brugers ønskeliste indeholder titlen",
  "settings.refLifecycleFactsWatchlistedByAnyRequester":
    "Om ønskelisten for en af titlens anmodere indeholder den",
  "settings.refLifecycleFactsWatchlistAddedAt":
    "Hvornår Scryer første gang så titlen på en ønskeliste",
  "settings.refLifecycleFactsWatchlistOrigins":
    "Udbydere, hvis ønskelister indeholder titlen nu",
  "settings.refLifecycleFactsFavoritedByUserIds":
    "Brugere, der har markeret emnet som favorit på Jellyfin eller Emby",
  "settings.refLifecycleFactsFavoritedByUsernames":
    "Brugernavne på de brugere, der har markeret emnet som favorit på Jellyfin eller Emby",
  "settings.refLifecycleFactsFavoritedByAnyone":
    "Om nogen bruger har markeret emnet som favorit på Jellyfin eller Emby",
  "settings.refLifecycleFactsFavoritedByAnyRequester":
    "Om en af titlens anmodere har markeret emnet som favorit på Jellyfin eller Emby",
  "settings.refLifecycleFactsSeasonProgress":
    "Én post pr. sæson i omfanget med, hvor langt dens seere er nået, specialafsnit ikke medregnet",
  "settings.refLifecycleFactsRequesterFurthestSeasonNumber":
    "Sæsonen for det fjerneste afsnit, en af titlens anmodere har afspillet eller afspiller nu",
  "settings.refLifecycleFactsRequesterFurthestEpisodeNumber":
    "Nummeret på det fjerneste afsnit, en af titlens anmodere har afspillet eller afspiller nu, i dets sæson",
  "settings.refLifecycleFactsRequesterFurthestSeasonProgressPercent":
    "Andel af den fjerneste sæsons sendte afsnit, som anmoderen har afspillet, fra 0 til 100; ukendt, når sæsonen har et afsnit, hvis udsendelse ikke kan afgøres",
  "settings.refLifecycleFactsRequesterLastWatchedSeasonNumber":
    "Sæsonen for det afsnit, en anmoder senest har afspillet eller afspiller nu",
  "settings.refLifecycleFactsRequesterLastWatchedEpisodeNumber":
    "Nummeret på det afsnit, en anmoder senest har afspillet eller afspiller nu, i dets sæson",
  "settings.refLifecycleFactsWatchProgressByUser":
    "Én post pr. tilknyttet bruger, der har afspillet et afsnit i omfanget, med hvor langt vedkommende er nået",
  "settings.refLifecycleFileAudioCodec":
    "Lydcodec for filens primære lydstream",
  "settings.refLifecycleFileAudioChannels": "Antal lydkanaler",
  "settings.refLifecycleFileAudioBitrateKbps": "Lydbitrate i kbps",
  "settings.refLifecycleFileVideoBitrateKbps": "Videobitrate i kbps",
  "settings.refLifecycleFileVideoBitDepth": "Videobitdybde",
  "settings.refLifecycleFileVideoHdrFormat":
    "Videoens HDR-format, f.eks. HDR10 eller Dolby Vision",
  "settings.refLifecycleSectionRatings":
    "– Én post pr. ekstern vurdering i input.facts.ratings",
  "settings.refLifecycleSectionObsRatings":
    "– Én post pr. ekstern vurdering i input.observations.ratings.value",
  "settings.refLifecycleSectionWatchedByUsers":
    "– Én post pr. seer i input.facts.watched_by_users",
  "settings.refLifecycleSectionObsWatchedByUsers":
    "– Én post pr. seer i input.observations.watched_by_users.value",
  "settings.refLifecycleWatcherUserId": "Id for Scryer-brugeren.",
  "settings.refLifecycleWatcherUsername": "Scryer-brugerens brugernavn",
  "settings.refLifecycleWatcherLastPlayedAt":
    "Hvornår vedkommende sidst afspillede emnet; null, når en af vedkommendes afspilninger ikke har et tidspunkt",
  "settings.refLifecycleWatcherPlayCount":
    "Hvor mange gange vedkommende har afspillet emnet, lagt sammen på tværs af medieservere",
  "settings.refLifecycleSectionSeasonProgress":
    "– Én post pr. sæson i input.facts.season_progress",
  "settings.refLifecycleSectionObsSeasonProgress":
    "– Én post pr. sæson i input.observations.season_progress.value",
  "settings.refLifecycleSectionWatchProgressByUser":
    "– Én post pr. seer i input.facts.watch_progress_by_user",
  "settings.refLifecycleSectionObsWatchProgressByUser":
    "– Én post pr. seer i input.observations.watch_progress_by_user.value",
  "settings.refLifecycleSeasonProgressSeasonNumber": "Sæsonnummeret",
  "settings.refLifecycleSeasonProgressAiredEpisodeCount":
    "Afsnit i sæsonen, der er sendt; null, når et af dens afsnit har en udsendelse, der ikke kan afgøres",
  "settings.refLifecycleSeasonProgressRequesterWatchedEpisodeCount":
    "Det højeste antal sendte afsnit i sæsonen, én anmoder har afspillet; null, når ingen anmodede om titlen, eller antallet af sendte er null",
  "settings.refLifecycleSeasonProgressRequesterFurthestEpisodeNumber":
    "Det højeste afsnit i sæsonen, én anmoder har afspillet eller afspiller nu, uanset sendedato; null, når ingen har",
  "settings.refLifecycleSeasonProgressAnyoneLinkedWatchedEpisodeCount":
    "Sendte afsnit i sæsonen, som en tilknyttet bruger har afspillet; null, når antallet af sendte er null",
  "settings.refLifecycleWatchProgressUserId": "Id for Scryer-brugeren.",
  "settings.refLifecycleWatchProgressUsername": "Scryer-brugerens brugernavn",
  "settings.refLifecycleWatchProgressIsRequester":
    "Om brugeren anmodede om titlen",
  "settings.refLifecycleWatchProgressWatchedEpisodeCount":
    "Afsnit i omfanget, som brugeren har afspillet, sendt eller ej",
  "settings.refLifecycleWatchProgressFurthestSeasonNumber":
    "Sæson for det fjerneste afsnit, brugeren har afspillet eller afspiller nu",
  "settings.refLifecycleWatchProgressFurthestEpisodeNumber":
    "Nummeret på det fjerneste afsnit, brugeren har afspillet eller afspiller nu, i dets sæson",
  "settings.refLifecycleWatchProgressLastWatchedSeasonNumber":
    "Sæson for brugerens seneste afspilning, inklusive et afsnit, der afspilles nu; null, når en af vedkommendes afspilninger ikke har et tidspunkt",
  "settings.refLifecycleWatchProgressLastWatchedEpisodeNumber":
    "Afsnitsnummer for brugerens seneste afspilning, inklusive et afsnit, der afspilles nu; null, når en af vedkommendes afspilninger ikke har et tidspunkt",
  "settings.refLifecycleWatchProgressLastPlayedAt":
    "Hvornår brugeren sidst afspillede et afsnit i omfanget eller sidst blev set afspille et; null, når en af vedkommendes afspilninger ikke har et tidspunkt",
  "settings.refLifecycleRatingSource": "Vurderingens kilde",
  "settings.refLifecycleRatingValue":
    "Vurderingen på kildens egen skala, når kilden angiver en",
  "settings.refLifecycleRatingNormalized":
    "Vurderingen på Scryers fælles skala, sammenlignelig på tværs af kilder",
  "settings.refLifecycleRatingVotes":
    "Antal stemmer bag vurderingen, når kilden angiver det",
  "settings.refLifecycleFactsRuntimeMinutesValue":
    "Spilletid i minutter; absent, når metadataudbyderen ikke angav nogen værdi",
  "settings.refLifecycleFactsOriginalLanguageValue":
    "Originalsprog; absent, når metadataudbyderen ikke angav nogen værdi",
  "settings.refLifecycleFactsSeriesStatusValue":
    "Seriestatus som angivet af udbyderen; absent for en film, eller når udbyderen ikke angav nogen værdi",
  "settings.refLifecycleFactsFirstAiredValue":
    "Første sendedato (ÅÅÅÅ-MM-DD), en dato og ikke et tidsstempel; absent for en film, eller når udbyderen ikke angav nogen værdi",
  "settings.refLifecycleFactsNetworkValue":
    "Kanalnavn; absent, når udbyderen ikke angav nogen værdi",
  "settings.refLifecycleFactsStudioValue":
    "Studienavn; absent, når udbyderen ikke angav nogen værdi",
  "settings.refLifecycleFactsCountryValue":
    "Oprindelsesland; absent, når udbyderen ikke angav nogen værdi",
  "settings.refLifecycleFactsPopularityValue":
    "Popularitetsscore; absent, når udbyderen ikke angav nogen værdi",
  "settings.refLifecycleFactsReleaseDateValue":
    "Udgivelsesdato (ÅÅÅÅ-MM-DD): den tidligste udgivelsesdato, Scryer kender for filmen, af enhver art og fra ethvert marked. absent for en serie, eller når de hentede udgivelsesdatoer ingen indeholder; unknown med årsagen not_yet_collected, mens filmen ingen dato har, og dens udgivelsesdatoer ikke er hentet",
  "settings.refLifecycleFactsDaysSinceAddedValue":
    "Hele dage, siden emnet blev tilføjet, talt mod evalueringsuret",
  "settings.refLifecycleFactsMaxVideoHeightValue":
    "Højde i pixels for den højeste videostream blandt filerne; absent, når ingen fil angiver en. unknown med årsagen not_yet_collected, indtil alle titlens filer har en fuldført scanning, inklusive en fil, hvis scanning mislykkedes eller kræver gennemgang",
  "settings.refLifecycleFactsSeasonCountValue":
    "Sæsoner i seriens samlede afsnitsliste, specialafsnit ikke medregnet, uanset emnet; absent for film, unknown med årsagen episode_store_unreadable, når afsnitslageret ikke kunne læses, og med årsagen episode_list_empty, når serien endnu ikke har noget almindeligt afsnit gemt",
  "settings.refLifecycleFactsAiredEpisodeCountValue":
    "Almindelige afsnit, hvis sendedato er på eller før evalueringsdagen; et afsnit uden sendedato tæller som ikke sendt. absent for film, unknown med årsagen episode_store_unreadable, når afsnitslageret ikke kunne læses, og med årsagen episode_list_empty, når serien endnu ikke har noget almindeligt afsnit gemt",
  "settings.refLifecycleFactsUnairedEpisodeCountValue":
    "Almindelige afsnit uden sendedato eller med en efter evalueringsdagen; absent for film, unknown med årsagen episode_store_unreadable, når afsnitslageret ikke kunne læses, og med årsagen episode_list_empty, når serien endnu ikke har noget almindeligt afsnit gemt",
  "settings.refLifecycleFactsMissingEpisodeCountValue":
    "Almindelige afsnit, der er sendt, er overvåget og ingen fil har; absent for film, unknown med årsagen episode_store_unreadable, når afsnitslageret ikke kunne læses, og med årsagen episode_list_empty, når serien endnu ikke har noget almindeligt afsnit gemt",
  "settings.refLifecycleFactsAiredEpisodeFilePercentValue":
    "Procentdel af sendte afsnit, der har en fil; absent med årsagen no_aired_episode, når intet er sendt, unknown med årsagen episode_store_unreadable, når afsnitslageret ikke kunne læses, og med årsagen episode_list_empty, når serien endnu ikke har noget almindeligt afsnit gemt",
  "settings.refLifecycleFactsLatestSeasonNumberValue":
    "Højeste almindelige sæsonnummer; absent for film eller en serie uden sæsoner, unknown med årsagen episode_store_unreadable, når afsnitslageret ikke kunne læses, og med årsagen episode_list_empty, når serien endnu ikke har noget almindeligt afsnit gemt",
  "settings.refLifecycleFactsLatestAiredEpisodeDateValue":
    "Sendedato (ÅÅÅÅ-MM-DD) for det senest sendte almindelige afsnit; absent med årsagen no_aired_episode, når intet er sendt, unknown med årsagen episode_store_unreadable, når afsnitslageret ikke kunne læses, og med årsagen episode_list_empty, når serien endnu ikke har noget almindeligt afsnit gemt",
  "settings.refLifecycleFactsNextEpisodeAirDateValue":
    "Tidligste sendedato (ÅÅÅÅ-MM-DD) efter evalueringsdagen; absent med årsagen no_scheduled_episode, når intet er planlagt, unknown med årsagen episode_store_unreadable, når afsnitslageret ikke kunne læses, og med årsagen episode_list_empty, når serien endnu ikke har noget almindeligt afsnit gemt",
  "settings.refLifecycleFactsGenresValue":
    "Genrenavne; unknown med årsagen metadata_unreadable, når de gemte metadata ikke kunne læses",
  "settings.refLifecycleFactsRatingValue":
    "Vurderingsoversigt; absent, når ingen kilde har vurderet titlen, unknown med årsagen metadata_unreadable, når vurderingslageret ikke kunne læses",
  "settings.refLifecycleFactsRatingsValue":
    "Én post pr. ekstern vurdering; unknown med årsagen metadata_unreadable, når vurderingslageret ikke kunne læses",
  "settings.refLifecycleFactsAgeRating":
    "Minimumsalder fra titlens gemte aldersklassificeringer",
  "settings.refLifecycleFactsCertifications":
    "Alle certificeringer i titlens gemte aldersklassificeringer; se input.facts.certifications[] nedenfor",
  "settings.refLifecycleFactsCertificationLabel":
    "Amerikansk certificeringsbetegnelse (f.eks. G, PG, PG-13, R)",
  "settings.refLifecycleFactsCertificationRank":
    "Den betegnelse som et tal, laveste først, så regler kan sammenligne i stedet for at opremse betegnelser",
  "settings.refLifecycleFactsAwardCount":
    "Hvor mange priser titlen har vundet, fra dens gemte metadata",
  "settings.refLifecycleFactsAwards":
    "Alle priser, titlen har vundet; se input.facts.awards[] nedenfor",
  "settings.refLifecycleFactsAgeRatingValue":
    "Minimumsalder, som de gemte aldersklassificeringer angiver, den amerikanske først; absent med årsagen no_age_rating, når ingen angiver en, unknown med årsagen metadata_not_stored, indtil titlens metadata er gemt, efter at Scryer begyndte at gemme dem, eller igen efter et nyt match, og med årsagen metadata_unreadable, når lageret ikke kunne læses",
  "settings.refLifecycleFactsCertificationsValue":
    "Én post pr. certificering; absent med årsagen no_certifications, når der ingen er, unknown med årsagen metadata_not_stored, indtil titlens metadata er gemt, efter at Scryer begyndte at gemme dem, eller igen efter et nyt match, og med årsagen metadata_unreadable, når lageret ikke kunne læses",
  "settings.refLifecycleFactsCertificationLabelValue":
    "Den amerikanske certificeringsbetegnelse; absent med årsagen no_us_certification, når der ingen er, unknown med årsagen metadata_not_stored, indtil titlens metadata er gemt, efter at Scryer begyndte at gemme dem, eller igen efter et nyt match, og med årsagen metadata_unreadable, når lageret ikke kunne læses",
  "settings.refLifecycleFactsCertificationRankValue":
    "Den betegnelse som et tal, laveste først; absent med årsagen no_us_certification, når der ikke er nogen amerikansk betegnelse, og unrankable_certification, når Scryer ikke rangerer den, unknown med årsagen metadata_not_stored, indtil titlens metadata er gemt, efter at Scryer begyndte at gemme dem, eller igen efter et nyt match, og med årsagen metadata_unreadable, når lageret ikke kunne læses",
  "settings.refLifecycleFactsAwardCountValue":
    "Antal vundne priser; et kendt nul, når den ingen har vundet, unknown med årsagen metadata_not_stored, indtil titlens metadata er gemt, efter at Scryer begyndte at gemme dem, eller igen efter et nyt match, og med årsagen metadata_unreadable, når lageret ikke kunne læses",
  "settings.refLifecycleFactsAwardsValue":
    "Én post pr. vundet pris; en kendt tom liste, når den ingen har vundet, unknown med årsagen metadata_not_stored, indtil titlens metadata er gemt, efter at Scryer begyndte at gemme dem, eller igen efter et nyt match, og med årsagen metadata_unreadable, når lageret ikke kunne læses",
  "settings.refLifecycleSectionCertifications":
    "– Én post pr. certificering i input.facts.certifications",
  "settings.refLifecycleSectionObsCertifications":
    "– Én post pr. certificering i input.observations.certifications.value",
  "settings.refLifecycleSectionAwards":
    "– Én post pr. vundet pris i input.facts.awards",
  "settings.refLifecycleSectionObsAwards":
    "– Én post pr. vundet pris i input.observations.awards.value",
  "settings.refLifecycleCertCountry":
    "Det land, certificeringen blev udstedt i",
  "settings.refLifecycleCertValue": "Selve certificeringen (f.eks. PG-13)",
  "settings.refLifecycleCertSource": "Hvor certificeringen kom fra",
  "settings.refLifecycleAwardName": "Prisens navn",
  "settings.refLifecycleAwardId": "Prisens Wikidata-id (f.eks. Q102427)",
  "settings.refLifecycleAwardYear": "Året, prisen blev vundet, når det kendes",
  "settings.refLifecycleAwardRecipient":
    "Hvem der vandt den: selve titlen eller den person, der vandt den for titlen",
  "settings.refLifecycleAwardRecipientId": "Modtagerens Wikidata-id",
  "settings.refLifecycleAwardGivenTo":
    "work, når titlen vandt den, person, når en person vandt den for titlen",
  "settings.refLifecycleFactsPlayCountTotalValue":
    "Afspilninger fra alle konti på alle aktiverede medieservere, tilknyttet en Scryer-bruger eller ej, lagt sammen. unknown med årsagen audience_not_read, indtil alle konti er læst for nylig, og med de sædvanlige årsager for afspilningsfakta, når afspilningsfakta er ukendte.",
  "settings.refLifecycleFactsWatchlistedByUserIdsValue":
    "Id'er for de brugere, hvis ønskelister indeholder titlen. En ønskeliste er en brugers egen aktiverede, påloggede Plex-, Trakt-, TMDb- eller MDBList-ønskeliste, Simkl- eller MyAnimeList-»plan to watch«-liste eller AniList-planlægningsliste. unknown med årsagen watchlist_not_synced, så længe en ønskeliste aldrig er synkroniseret, sidst mislykkedes, er slået fra, er sat til ikke at synkronisere eller har mistet sin konto, og med årsagen watchlist_stale, så længe en ikke er synkroniseret for nylig.",
  "settings.refLifecycleFactsWatchlistedByUsernamesValue":
    "Brugernavne på de brugere, hvis ønskelister indeholder titlen; unknown med årsagen user_not_found, når en af dem ikke længere findes, og med årsagen watchlist_not_synced eller watchlist_stale, så længe en ønskeliste ikke er synkroniseret for nylig",
  "settings.refLifecycleFactsWatchlistedByAnyoneValue":
    "true, når en brugers ønskeliste indeholder titlen; unknown med årsagen watchlist_not_synced eller watchlist_stale, så længe en ønskeliste ikke er synkroniseret for nylig",
  "settings.refLifecycleFactsWatchlistedByAnyRequesterValue":
    "true, når en anmoders ønskeliste indeholder titlen; absent med årsagen title_not_requested, når ingen anmodede om den, unknown med årsagen watchlist_not_synced eller watchlist_stale, så længe en ønskeliste ikke er synkroniseret for nylig",
  "settings.refLifecycleFactsWatchlistAddedAtValue":
    "RFC3339-tidsstempel for, hvornår Scryer første gang så titlen på en ønskeliste; absent med årsagen not_on_a_watchlist, når ingen ønskeliste indeholder den, unknown med årsagen watchlist_not_synced eller watchlist_stale, så længe en ønskeliste ikke er synkroniseret for nylig",
  "settings.refLifecycleFactsWatchlistOriginsValue":
    "Udbydere, hvis ønskelister indeholder titlen nu; unknown med årsagen watchlist_not_synced eller watchlist_stale, så længe en ønskeliste ikke er synkroniseret for nylig",
  "settings.refLifecycleFactsFavoritedByUserIdsValue":
    "Id'er for de brugere, der har markeret emnet som favorit på en aktiveret Jellyfin- eller Emby-server. En titel tæller alle favoritter af den; en serie- eller sæsonfavorit tæller for alle seriens sæsoner og afsnit; en afsnitsfavorit tæller for det afsnit, dets sæson og serien. Scryer kan ikke læse Plex-favoritter: unknown med årsagen favorites_unsupported, når alle aktiverede servere er Plex, og med årsagen favorite_member_unobservable, så længe en tilknyttet bruger kun kan ses via Plex. unknown med årsagen favorites_member_not_read, så længe en tilknyttet brugers favoritter ikke har en nylig fuldstændig læsning, og med årsagen favorites_unreadable, når de gemte favoritter ikke kunne læses. Efter en opgradering forbliver favoritfakta ukendte, indtil den første gennemgang har læst favoritter.",
  "settings.refLifecycleFactsFavoritedByUsernamesValue":
    "Brugernavne på de brugere, der har markeret emnet som favorit, talt som for favorited_by_user_ids; unknown med årsagen user_not_found, når en af dem ikke længere findes, og af de samme årsager som favorited_by_user_ids.",
  "settings.refLifecycleFactsFavoritedByAnyoneValue":
    "true, når en favorit læst fra Jellyfin eller Emby dækker emnet, talt som for favorited_by_user_ids, uanset om kontoen er tilknyttet en Scryer-bruger. false, når alle konti på alle aktiverede Jellyfin- og Emby-servere har fået deres favoritter fuldt læst for nylig, og ingen dækker emnet. unknown med årsagen audience_favorites_not_read, så længe en konto på en sådan server ikke har en nylig fuldstændig læsning, med årsagen audience_favorites_unsupported, så længe en Plex-server er aktiveret, da Plex-konti kan have favoritter, som Scryer ikke kan læse, og med årsagen favorites_unsupported, favorite_member_unobservable eller favorites_unreadable som for favorited_by_user_ids.",
  "settings.refLifecycleFactsFavoritedByAnyRequesterValue":
    "true, når en anmoder har markeret emnet som favorit, talt som for favorited_by_user_ids; absent med årsagen title_not_requested, når ingen anmodede om det, unknown med årsagen requester_not_linked, når en anmoder ikke har en tilknyttet medieserverkonto, med årsagen favorites_member_not_read, når en anmoders favoritter ikke har en nylig fuldstændig læsning, og med årsagen favorites_unsupported, favorite_member_unobservable eller favorites_unreadable som for favorited_by_user_ids.",
  "settings.refLifecycleFactsSeasonProgressValue":
    "Én post pr. sæson i omfanget efter sæsonnummer. Et afspillet afsnit tæller med i, hvor langt en seer er nået, uanset hvad dets sendedato siger; en sæson med et afsnit, hvis udsendelse ikke kan afgøres, har null som antal sendte og sete. Anmodertallene er den bedste enkelte anmoders og null, når ingen anmodede om titlen. unknown med årsagen requester_not_linked eller requester_not_yet_swept, når en anmoder ikke kan observeres. unknown, så længe afspilningssignaler er ufuldstændige eller forældede, eller så længe et afspillet element ikke har en tilknyttet bruger; absent med årsagen not_a_series for en film.",
  "settings.refLifecycleFactsRequesterFurthestSeasonNumberValue":
    "Den højeste sæson og det højeste afsnit, en anmoder har afspillet eller afspiller nu; gensyn af et tidligere afsnit sænker det aldrig. absent med årsagen title_not_requested, når ingen anmodede om titlen, og med årsagen never_watched, når ingen anmoder har afspillet eller afspiller et afsnit i omfanget; unknown med årsagen requester_not_linked eller requester_not_yet_swept, når en anmoder ikke kan observeres. unknown, så længe afspilningssignaler er ufuldstændige eller forældede, eller så længe et afspillet element ikke har en tilknyttet bruger; absent med årsagen not_a_series for en film.",
  "settings.refLifecycleFactsRequesterFurthestEpisodeNumberValue":
    "Afsnitsnummeret for requester_furthest_season_numbers fjerneste afsnit i dets sæson. absent med årsagen title_not_requested, når ingen anmodede om titlen, og med årsagen never_watched, når ingen anmoder har afspillet eller afspiller et afsnit i omfanget; unknown med årsagen requester_not_linked eller requester_not_yet_swept, når en anmoder ikke kan observeres. unknown, så længe afspilningssignaler er ufuldstændige eller forældede, eller så længe et afspillet element ikke har en tilknyttet bruger; absent med årsagen not_a_series for en film.",
  "settings.refLifecycleFactsRequesterFurthestSeasonProgressPercentValue":
    "De sendte afsnit i den fjerneste sæson, som anmoderen dér har afspillet, i procent af sæsonens sendte afsnit. Et afsnit, der afspilles nu, flytter den fjerneste sæson, men tæller først som afspillet, når en gennemgang har registreret afspilningen. unknown med årsagen episode_air_date_unresolved, når sæsonen har et afsnit, hvis udsendelse ikke kan afgøres. absent med årsagen title_not_requested, når ingen anmodede om titlen, og med årsagen never_watched, når ingen anmoder har afspillet eller afspiller et afsnit i omfanget; unknown med årsagen requester_not_linked eller requester_not_yet_swept, når en anmoder ikke kan observeres. unknown, så længe afspilningssignaler er ufuldstændige eller forældede, eller så længe et afspillet element ikke har en tilknyttet bruger; absent med årsagen not_a_series for en film.",
  "settings.refLifecycleFactsRequesterLastWatchedSeasonNumberValue":
    "Sæsonen for en anmoders seneste afspilning, inklusive et afsnit, der afspilles nu. unknown med årsagen episode_play_time_missing, når en af vedkommendes afspilninger ikke har et tidspunkt. absent med årsagen title_not_requested, når ingen anmodede om titlen, og med årsagen never_watched, når ingen anmoder har afspillet eller afspiller et afsnit i omfanget; unknown med årsagen requester_not_linked eller requester_not_yet_swept, når en anmoder ikke kan observeres. unknown, så længe afspilningssignaler er ufuldstændige eller forældede, eller så længe et afspillet element ikke har en tilknyttet bruger; absent med årsagen not_a_series for en film.",
  "settings.refLifecycleFactsRequesterLastWatchedEpisodeNumberValue":
    "Afsnitsnummeret for en anmoders seneste afspilning, inklusive et afsnit, der afspilles nu, i dets sæson. unknown med årsagen episode_play_time_missing, når en af vedkommendes afspilninger ikke har et tidspunkt. absent med årsagen title_not_requested, når ingen anmodede om titlen, og med årsagen never_watched, når ingen anmoder har afspillet eller afspiller et afsnit i omfanget; unknown med årsagen requester_not_linked eller requester_not_yet_swept, når en anmoder ikke kan observeres. unknown, så længe afspilningssignaler er ufuldstændige eller forældede, eller så længe et afspillet element ikke har en tilknyttet bruger; absent med årsagen not_a_series for en film.",
  "settings.refLifecycleFactsWatchProgressByUserValue":
    "Én post pr. tilknyttet bruger, der har afspillet et afsnit i omfanget, efter bruger-id. unknown med årsagen user_not_found, når en af dem ikke længere findes. unknown, så længe afspilningssignaler er ufuldstændige eller forældede, eller så længe et afspillet element ikke har en tilknyttet bruger; absent med årsagen not_a_series for en film.",
  "settings.refLifecycleFileAudioLanguages": "Lydsprog i filen",
  "settings.refLifecycleFileSubtitleLanguages": "Undertekstsprog i filen",
  "settings.refLifecycleFileAddedAt":
    "RFC3339-tidsstempel for, hvornår filen blev tilføjet",
  "settings.refLifecycleFactsSeriesMovies":
    "Film knyttet til seriens tidslinje, hver med sine egne mærker. Kun til stede for serier: nøglen mangler helt for et filmemne og er kendt tom for en serie uden tilknyttede film. add_tags og remove_tags skriver aldrig disse; de virker på emnets titel.",
  "settings.refLifecycleFactsSeriesMoviesValue":
    "Én post pr. tilknyttet film; se input.observations.series_movies.value[] nedenfor",
  "settings.refLifecycleSectionSeriesMovies":
    "– Én post pr. tilknyttet film i input.facts.series_movies",
  "settings.refLifecycleSectionObsSeriesMovies":
    "– Én post pr. tilknyttet film i input.observations.series_movies.value",
  "settings.refLifecycleSeriesMovieLinkId": "Id for serie-film-tilknytningen",
  "settings.refLifecycleSeriesMovieName": "Den tilknyttede films titel",
  "settings.refLifecycleSeriesMovieYear":
    "Den tilknyttede films udgivelsesår, når det kendes",
  "settings.refLifecycleSeriesMovieMonitored":
    "Om anskaffelse er aktiveret for denne tilknyttede film",
  "settings.refLifecycleSeriesMovieHasFile":
    "Om denne tilknyttede film har en fil på disken",
  "settings.refLifecycleSeriesMovieTags":
    "Brugerdefinerede mærker på denne tilknyttede film fra samme register som titelmærker. En seriefilm har sine egne mærker; den arver ikke seriens.",
  "settings.ruleBuilderModeLabel": "Editor",
  "settings.ruleBuilderModeSimple": "Enkel",
  "settings.ruleBuilderUnavailable":
    "Denne regels kilde er redigeret manuelt eller kom ikke fra den enkle builder, så den kan kun redigeres som Rego.",
  "settings.ruleBuilderEditAsRego": "Rediger som Rego",
  "settings.ruleBuilderEditAsRegoTitle": "Rediger denne regel som Rego?",
  "settings.ruleBuilderEditAsRegoIntro":
    "Når du redigerer koden, skal den forblive en avanceret regel og kan ikke længere åbnes i Enkel, heller ikke efter du har gemt den.",
  "settings.ruleBuilderIncomplete":
    "Nogle valg er ikke færdige. Ret de markerede elementer i builderen, og gem derefter.",
  "settings.ruleBuilderConditions": "Betingelser",
  "settings.ruleBuilderJoinAll": "Alle betingelser matcher",
  "settings.ruleBuilderJoinAny": "En vilkårlig betingelse matcher",
  "settings.ruleBuilderAddCondition": "Tilføj betingelse",
  "settings.ruleBuilderActionSubject": "Virker på",
  "settings.ruleBuilderAction": "Handling",
  "settings.ruleBuilderActionPlaceholder": "Vælg en handling",
  "settings.ruleBuilderActionConditions": "Kun når",
  "settings.ruleBuilderActionConditionsHelp":
    "Denne handling kører kun, når disse også matcher, ud over reglens betingelser. Andre handlinger påvirkes ikke.",
  "settings.ruleBuilderAddActionCondition":
    "Tilføj en betingelse kun for denne handling",
  "settings.ruleBuilderAddAction": "Tilføj handling",
  "settings.ruleBuilderProblemActionRequired": "Vælg en handling.",
  "settings.ruleBuilderFact": "Faktum",
  "settings.ruleBuilderFactPlaceholder": "Vælg et faktum",
  "settings.ruleBuilderOperator": "Sammenligning",
  "settings.ruleBuilderValue": "Værdi",
  "settings.ruleBuilderDays": "Dage",
  "settings.lifecycleBuilderActionsHelp":
    "Handlinger kører i den viste rækkefølge. Handlinger, der ikke kan kombineres, deaktiveres, når en modstridende er valgt.",
  "settings.ruleBuilderOutputConflict": "Kan ikke kombineres med {{outputs}}.",
  "settings.ruleBuilderQualityProfilePlaceholder": "Vælg en kvalitetsprofil",
  "settings.ruleBuilderUserPlaceholder": "Vælg en bruger",
  "settings.ruleBuilderListPlaceholder": "Vælg en liste",
  "settings.lifecycleBuilderLibraryPlaceholder": "Vælg et bibliotek",
  "settings.lifecycleBuilderRootPlaceholder": "Vælg en rodmappe",
  "settings.ruleBuilderTagsPlaceholder": "Vælg mærker",
  "settings.ruleBuilderNoTags": "Der er endnu ikke oprettet nogen mærker.",
  "settings.ruleBuilderActionChoice": "Valgmulighed",
  "settings.ruleBuilderActionChoicePlaceholder": "Vælg en mulighed",
  "settings.ruleBuilderProblemActionChoiceRequired":
    "Vælg en mulighed for denne handling.",
  "settings.ruleBuilderTranscodeProfilePlaceholder":
    "Vælg en transkodningsprofil",
  "settings.ruleBuilderNoTranscodeProfiles":
    "Der er endnu ikke oprettet nogen transkodningsprofiler.",
  "settings.lifecycleSequenceStepTranscodeKeep":
    "Transkod, og behold originalen",
  "settings.lifecycleSequenceStepTranscodeReplace":
    "Transkod, og erstat originalen",
  "settings.lifecycleExecutionReason.transcodeProfileUnresolved":
    "Tilbageholdt: ingen transkodningsprofil har det navn, reglen angiver.",
  "settings.lifecycleExecutionReason.transcodeRefused":
    "Tilbageholdt: en fil kunne ikke sættes i kø til transkodning. Filerne forbliver, som de er, og trinnet prøves igen.",
  "error.reason.LIFECYCLE_TRANSCODE_PROFILE_NOT_FOUND":
    "Ingen transkodningsprofil har det navn, reglen angiver.",
  "settings.refLifecycleFileTranscoded":
    "true, når Scryers transkodning har lavet denne fil",
  "settings.refLifecycleFileTranscodeProfile":
    "Navn på den transkodningsprofil, der lavede denne fil; absent, når filen ikke er transkodet",
  "settings.refLifecycleFileSource":
    "Fakta om den fil, denne blev lavet ud fra; for en fil, der ikke er transkodet, selve filen",
  "settings.refLifecycleSectionFileSource":
    "– Kilden til hver fil i input.facts.files",
  "settings.refLifecycleSectionObsFileSource":
    "– Kilden til hver fil i input.observations.files.value",
  "settings.ruleBuilderOpIsTrue": "er sand",
  "settings.ruleBuilderOpIsFalse": "er falsk",
  "settings.ruleBuilderOpEquals": "er lig med",
  "settings.ruleBuilderOpNotEquals": "er ikke lig med",
  "settings.ruleBuilderOpGreaterThan": "er større end",
  "settings.ruleBuilderOpGreaterOrEqual": "er mindst",
  "settings.ruleBuilderOpLessThan": "er mindre end",
  "settings.ruleBuilderOpLessOrEqual": "er højst",
  "settings.ruleBuilderOpContains": "indeholder",
  "settings.ruleBuilderOpNotContains": "indeholder ikke",
  "settings.ruleBuilderOpIsEmpty": "er tom",
  "settings.ruleBuilderOpIsNotEmpty": "er ikke tom",
  "settings.ruleBuilderOpMoreThanDaysAgo": "er mere end N dage siden",
  "settings.ruleBuilderOpLessThanDaysAgo": "er mindre end N dage siden",
  "settings.ruleBuilderOpHasValue": "har en værdi",
  "settings.ruleBuilderOpHasNoValue": "har ingen værdi",
  "settings.ruleBuilderProblemNoConditions": "Tilføj mindst én betingelse.",
  "settings.ruleBuilderOpIsOneOf": "er en af",
  "settings.ruleBuilderOpIsNotOneOf": "er ikke en af",
  "settings.ruleBuilderOpContainsAny": "indeholder en af",
  "settings.ruleBuilderOpContainsNone": "indeholder ingen af",
  "settings.ruleBuilderValues": "Værdier",
  "settings.ruleBuilderValuesPerLine": "Én værdi pr. linje",
  "settings.ruleBuilderProblemNoOutputs": "Vælg mindst ét udfald.",
  "settings.ruleBuilderProblemFactRequired": "Vælg et faktum.",
  "settings.ruleBuilderProblemFactUnknown":
    "Dette faktum er ikke tilgængeligt for denne regel.",
  "settings.ruleBuilderProblemOperatorInvalid":
    "Vælg en sammenligning for dette faktum.",
  "settings.ruleBuilderProblemValueRequired": "Indtast en værdi.",
  "settings.ruleBuilderProblemValueNotNumber": "Indtast et tal.",
  "settings.ruleBuilderProblemValueNotDays":
    "Indtast et helt antal dage, op til 100000.",
  "settings.ruleBuilderProblemValueUnrepresentable":
    "Denne værdi indeholder tegn, som en regel ikke kan rumme.",
  "settings.ruleBuilderProblemValueDuplicate":
    "Hver post kan kun angives én gang.",
  "settings.ruleBuilderProblemOutputNotInScope":
    "Denne mulighed er ikke tilgængelig for denne regel.",
  "settings.ruleBuilderProblemOutputsConflict":
    "Denne mulighed kan ikke kombineres med en anden valgt mulighed.",
  "settings.ruleBuilderProblemOutputRequired": "Vælg en af: {{outputs}}.",
  "settings.ruleBuilderProblemValueNotWhole": "Indtast et helt tal.",
  "settings.ruleBuilderProblemValueOutOfRange":
    "Tallet ligger uden for det tilladte interval.",
  "settings.ruleBuilderProblemValueNotOffered":
    "Vælg en af de tilbudte værdier.",
  "settings.ruleBuilderProblemValueInvalid":
    "Denne værdi har tegn, der ikke er tilladt her.",
  "settings.ruleBuilderProblemValueTooLong": "Denne værdi er for lang.",
  "settings.ruleBuilderProblemValueTooMany":
    "Denne liste har for mange poster.",
  "settings.ruleBuilderProblemOutputUnknown":
    "Denne regel nævner en mulighed, som denne version ikke kender.",
  "settings.ruleBuilderProblemOutputNeedsOther":
    "Denne mulighed kræver også {{outputs}}.",
  "settings.ruleBuilderProblemValueNotInCatalog":
    "Tilbydes ikke længere: {{values}}. Reglen beholder den, indtil du vælger en anden.",
  "settings.ruleBuilderSchemaLoading":
    "Indlæser den enkle editor. Rego-editoren virker i mellemtiden.",
  "settings.ruleBuilderSchemaFailed":
    "Den enkle editor kunne ikke indlæses. Rediger reglen som Rego, eller genåbn siden for at prøve igen.",
  "settings.scoringBuilderOutputs": "Point",
  "settings.scoringBuilderOutputsHelp":
    "Vælg én: læg point til udgivelsens score, eller bloker udgivelsen. Koden navngiver pointposten i beslutningsspor.",
  "settings.scoringBuilderAdjustScore": "Juster point",
  "settings.scoringBuilderBlock": "Bloker udgivelse",
  "settings.scoringBuilderCode": "Kode",
  "settings.scoringBuilderCodePlaceholder": "example_code",
  "settings.scoringBuilderPoints": "Point",
  "settings.requestBuilderOutputs": "Beslutning og ændringer",
  "settings.requestBuilderOutputsHelp":
    "Vælg højst én stemme: godkend, afvis eller tilbagehold til gennemgang. En regel kan også ændre, hvad en godkendelse skriver, tilføje mærker eller sende en notifikation, med eller uden en stemme. Årsagskoder kan følge med alle disse.",
  "settings.requestBuilderMonitorPlaceholder": "Vælg overvågning",
  "settings.requestBuilderLanguagesPlaceholder": "Vælg sprog",
  "settings.requestDeclaredActionsTitle": "Hvad denne regel kan gøre",
  "settings.requestDeclaredActionsNone": "Intet angivet",
  "settings.requestRuleWarningsTitle": "Advarsler",
  "settings.requestRuleWarningLocation": "Linje {{line}}, kolonne {{column}}:",
  "settings.requestBuilderOriginManual": "Anmodet manuelt",
  "settings.requestBuilderOriginPublicList": "Fra en offentlig liste",
  "settings.requestBuilderOriginPersonalList": "Fra en personlig liste",
  "settings.lifecycleDeclaredActionsNone": "Ingen handlinger",
  "settings.lifecycleDecidedActionsNone": "Ingen handlinger",
  "settings.lifecycleRuleWarningsTitle": "Advarsler",
  "settings.lifecycleRuleWarningLocation":
    "Linje {{line}}, kolonne {{column}}:",
  "settings.refLifecycleOutputFlagHeads":
    "Handlinger uden en værdi er booleske: definer dem med if, og handlingen gælder, når kroppen holder. For titlen: unmonitor, monitor, search, fetch_subtitles, delete_files og delete_title. For én sæson af en serie: monitor_season, unmonitor_season, delete_season_files og fetch_season_subtitles. For ét afsnit: monitor_episode, unmonitor_episode, delete_episode_files og fetch_episode_subtitles.",
  "settings.refLifecycleOutputValueHeads":
    "Handlinger med en værdi tildeler en literal med :=. set_quality_profile, move_to_library, move_to_root, notify, notify_season og notify_episode tager en streng; add_tags og remove_tags tager en liste af strenge. En else-kæde kan vælge mellem literaler; en beregnet værdi afvises.",
  "settings.refLifecycleOutputHelpers":
    "Alle andre regelnavne er dine egne hjælpere. De har kun en virkning, når en handling, unknown eller reasons bruger dem.",
  "settings.refLifecycleActionsTitle": "Handlinger",
  "settings.refLifecycleActionsOrder":
    "Scryer anvender et emnes handlinger i denne rækkefølge, uanset hvilken rækkefølge kilden angiver dem i: {{order}}.",
  "settings.refLifecycleActionsDaysSince":
    "days_since(timestamp) returnerer antallet af hele dage mellem et RFC3339-tidsstempel og evalueringstidspunktet, så days_since(input.facts.added_at) > 180 betyder tilføjet for mere end 180 dage siden.",
  "settings.refLifecycleActionsNotify":
    "notify sender sin meddelelse én gang, efter at reglens andre handlinger faktisk har ændret noget, eller med det samme, når notify er reglens eneste handling. Der sendes intet, når alle handlinger allerede var på plads. Forhåndsvisninger og prøvekørsler sender den aldrig.",
  "settings.refLifecycleActionsConflicts":
    "Modstridende handlinger tilbageholdes med en årsag i stedet for at anvende nogen af dem. Det gælder for ét emne, f.eks. monitor med unmonitor eller det samme mærke både tilføjet og fjernet, og også for en titel over for dens sæsoner eller afsnit og en sæson over for dens afsnit, f.eks. at overvåge en serie og samtidig slette filerne i en af dens sæsoner.",
  "settings.refLifecycleTagActionsTitle": "Taghandlinger",
  "settings.refLifecycleTagActionsNote":
    "add_tags og remove_tags skriver brugermærker på den matchede titel. Alle mærker skal findes i det mærkeregister, en administrator vedligeholder under Indstillinger, og mærker gemmes med små bogstaver – en regel, der nævner et mærke, som siden er slettet, tilbageholdes med tag_not_defined i stedet for at skrive det.",
  "settings.refLifecycleTagOscillationNote":
    "To regler, der skriver den modsatte ændring for samme mærke på samme titel, tilbageholder begge kandidater med tag_patch_conflict i stedet for at lade den, der kørte sidst, vinde. En regel, der tilføjer en mærke, og en anden, der fjerner den ved en senere kørsel, fanges ikke på den måde: det er en fejl i reglerne, der får mærket til at skifte frem og tilbage for evigt, så afgræns de to, så de ikke begge kan matche.",
  "settings.lifecycleTemplateGallery": "Startskabeloner",
  "settings.lifecycleTemplateApply": "Brug skabelon",
  "settings.lifecycleTemplateFacetMovie": "Film",
  "settings.lifecycleTemplateFacetShow": "Serier",
  "settings.lifecycleTemplateGraceBadge": "{{count}} dages henstand",
  "settings.lifecycleTemplateNoGraceBadge": "Ingen henstandsperiode",
  "settings.lifecycleTemplateNeedsProfileBadge": "Angiv en målprofil",
  "settings.lifecycleTemplateDeadWantedTitle": "Døde ønskede poster",
  "settings.lifecycleTemplateDeadWantedDescription":
    "Titler, du stadig overvåger, som der aldrig er kommet en fil til. Fakta er almindelige værdier, så en titel, hvis overvågnings- eller filtilstand Scryer ikke kan se, tilbageholdes i stedet for at matche. Efter en henstandsperiode på 30 dage stoppes overvågningen af omfanget, og alt, der allerede er på disken, lades i fred.",
  "settings.lifecycleTemplateLibraryAgingTitle": "Aldring af biblioteket",
  "settings.lifecycleTemplateLibraryAgingDescription":
    "Advarsel: denne skabelon sletter titlen og dens filer. Alt, der har en fil, ældes ud, medmindre det har mærket »keep«. En henstandsperiode på 180 dage løber først, og instansens spærringer plus denne regels egen aktivering skal stadig være enige, før noget fjernes.",
  "settings.lifecycleTemplateAddedLongAgoTitle":
    "Tilføjet for over 180 dage siden",
  "settings.lifecycleTemplateAddedLongAgoDescription":
    "Matcher titler, der blev tilføjet for mere end 180 dage siden. Overvågningen af omfanget stoppes, og filerne bliver. En titel uden registreret tilføjelsesdato matcher ikke.",
  "settings.lifecycleTemplateOversizedTitle": "Overdimensionerede udgivelser",
  "settings.lifecycleTemplateOversizedDescription":
    "Titler, hvis filer i alt fylder mere end 40 GB. Flytter titlen til en navngivet kvalitetsprofil og søger igen. Erstat pladsholderen »Compact 1080p« med en af dine profiler, før du gemmer.",
  "settings.lifecycleTemplateFourKPurgeTitle": "4K-udrensning",
  "settings.lifecycleTemplateFourKPurgeDescription":
    "Alle titler med en 2160p-fil. Efter en henstandsperiode på 7 dage flyttes den til en navngivet kvalitetsprofil og søges igen. Erstat pladsholderen »Compact 1080p« i kilden med en af dine profiler, før du gemmer.",
  "settings.lifecycleTemplateRequestedExpiryTitle": "Udløb af anmodede medier",
  "settings.lifecycleTemplateRequestedExpiryDescription":
    "Advarsel: denne skabelon sletter titlen og dens filer. Titler, der kom ind via en anmodning, ældes ud efter 120 dage, medmindre de har mærket »keep«.",
  "settings.lifecycleTemplateDepartedRequesterTitle": "Anmoder, der er rejst",
  "settings.lifecycleTemplateDepartedRequesterDescription":
    "Advarsel: denne skabelon sletter titlen og dens filer. Den matcher titler anmodet af én navngiven bruger – skift pladsholderen »departed-user« til det brugernavn, du mener, før du gemmer, ellers matcher den intet.",
  "settings.lifecycleTemplateSystemAddedTitle": "Oprydning af systemtilføjede",
  "settings.lifecycleTemplateSystemAddedDescription":
    "Titler, som en scanning har fundet, i stedet for at en person har tilføjet dem, og som har en fil. Efter 60 dage stoppes overvågningen af omfanget, og filerne bliver, hvor de er.",
  "settings.lifecycleTemplateWatchedRequestedTitle":
    "Set af alle, der bad om det",
  "settings.lifecycleTemplateWatchedRequestedDescription":
    "Advarsel: denne skabelon sletter titlen og dens filer. Den matcher anmodede film, som alle deres anmodere nu har afspillet, efter en henstandsperiode på 30 dage. Kun film: Scryer registrerer afspilninger pr. film og pr. afsnit, aldrig pr. serie, så en serie tilbageholdes i stedet for at matche. Den tilbageholdes også, når en anmoder ikke har en tilknyttet medieserverkonto, eller når den seneste signalsynkronisering er over 48 timer gammel – et ufuldstændigt billede af afspilninger er ikke grundlag for sletning.",
  "settings.lifecycleTemplateExpiredLeasesTitle":
    "Udløbne anmodningslejeaftaler",
  "settings.lifecycleTemplateExpiredLeasesDescription":
    "Advarsel: denne skabelon sletter titlen og dens filer. Den matcher titler, hvis anmodningslejeaftaler alle er udløbet, efter en henstandsperiode på 7 dage. En lejeaftale, der endnu ikke er startet – titlen er ikke importeret – lades i fred, og det samme gælder en titel, der aldrig har haft en lejeaftale.",
  "settings.lifecycleTemplateNoProfileTitle": "Ingen kvalitetsprofil",
  "settings.lifecycleTemplateNoProfileDescription":
    "Titler uden tildelt kvalitetsprofil. Tilføjer mærket needs-review, så en person kan vælge en profil; intet andet ændres.",
  "settings.lifecycleTemplateNewestEpisodesTitle":
    "Behold de 3 nyeste downloadede afsnit",
  "settings.lifecycleTemplateNewestEpisodesDescription":
    "Advarsel: denne skabelon på afsnitsniveau stopper overvågningen af og sletter downloadede afsnit, der efter sendedato er ældre end de tre nyeste. Specialafsnit, fremtidige afsnit, manglende filer og uafklarede datoer får ingen rang, så de matcher ikke. Beskyttede afsnit optager stadig pladser blandt de tre nyeste.",
  "settings.lifecycleTemplateNewestSeasonsTitle":
    "Behold de 2 nyeste downloadede sæsoner",
  "settings.lifecycleTemplateNewestSeasonsDescription":
    "Advarsel: denne skabelon på sæsonniveau stopper overvågningen af og sletter filer fra sæsoner, der er ældre end de to nyeste, målt på hver sæsons nyeste egnede downloadede afsnit. Specialafsnit, fremtidige afsnit, manglende filer og uafklarede datoer får ingen rang; beskyttede sæsoner optager stadig pladser.",
  "settings.lifecycleTemplateLeftEveryListTitle": "Forladt alle lister",
  "settings.lifecycleTemplateLeftEveryListDescription":
    "Titler, som alle lister, offentlige eller personlige, har droppet, når hver afgang er håndteret, og den sidste er mere end 30 dage gammel. Overvågningen af omfanget stoppes, og filerne bliver, hvor de er.",
  "settings.lifecycleTemplateListAddedUnwatchedTitle":
    "Tilføjet af en liste og aldrig set",
  "settings.lifecycleTemplateListAddedUnwatchedDescription":
    "Tilføjer mærket needs-review til titler, som en liste tilføjede for mere end 90 dage siden, og som ingen har afspillet. Tilbageholdes, når billedet af afspilninger er ufuldstændigt. Intet slettes.",
  "settings.lifecycleTemplateRollingSeasonsTitle":
    "Næste sæson, når en anmoder er 80 % igennem",
  "settings.lifecycleTemplateRollingSeasonsDescription":
    "Overvåger en sæson, når en anmoder er nået 80 % af vejen gennem den forrige sæsons sendte afsnit, f.eks. afsnit 8 af 10, hvilket også søger efter den. Det sker inden for ca. 15 minutter efter, at anmoderen starter det afsnit. Anmod kun om første sæson, så følger hver senere sæson, efterhånden som den ses. En sæson, anmoderen allerede har set færdig, lades i fred. Tilbageholdes, når billedet af afspilninger er ufuldstændigt. Intet slettes.",
  "settings.lifecycleTemplatePulsarrPilotRollingTitle":
    "Pulsarr: Pilot Rolling",
  "settings.lifecycleTemplatePulsarrPilotRollingDescription":
    "Til serier tilføjet med overvågningstypen Pilotafsnit. Når en seer starter pilotafsnittet, overvåges resten af sæson 1, og hver senere sæson overvåges, når en seer er to afsnit fra slutningen af sæsonen før. Overvågning af en sæson søger også efter den. Det sker inden for ca. 15 minutter efter, at afsnittet er startet. En sæson, som nogen allerede har set færdig, lades i fred. Tilbageholdes, når billedet af afspilninger er ufuldstændigt. Intet slettes.",
  "settings.lifecycleTemplatePulsarrFirstSeasonRollingTitle":
    "Pulsarr: First Season Rolling",
  "settings.lifecycleTemplatePulsarrFirstSeasonRollingDescription":
    "Til serier tilføjet med overvågningstypen Første sæson. Hver senere sæson overvåges, når en seer er to afsnit fra slutningen af sæsonen før, hvilket også søger efter den. Det sker inden for ca. 15 minutter efter, at afsnittet er startet. En sæson, der allerede er fuldt overvåget, eller som nogen allerede har set færdig, lades i fred. Tilbageholdes, når billedet af afspilninger er ufuldstændigt. Intet slettes.",
  "settings.lifecycleTemplatePulsarrAllSeasonPilotRollingTitle":
    "Pulsarr: All Season Pilot Rolling",
  "settings.lifecycleTemplatePulsarrAllSeasonPilotRollingDescription":
    "Til serier tilføjet med overvågningstypen Første afsnit af hver sæson. Når en seer starter en sæsons første afsnit, overvåges resten af den sæson, hvilket også søger efter den. Det sker inden for ca. 15 minutter efter, at afsnittet er startet. En sæson, som nogen allerede har set færdig, lades i fred. Tilbageholdes, når billedet af afspilninger er ufuldstændigt. Intet slettes.",
  "settings.requestRules": "Anmodningsregler",
  "settings.noRequestRulesFound": "Ingen anmodningsregler endnu.",
  "settings.requestRulesDefault":
    "Uden en aktiveret regel godkendes anmodninger fra medlemmer med automatisk godkendelse, og alle andre anmodninger venter på gennemgang.",
  "settings.requestRuleEnabledUpdated": "{{name}} opdateret.",
  "settings.requestRuleRequesterFieldsHint":
    "Denne regel læser anmoderfelter og kræver tilladelsen Administrer for at blive gemt.",
  "settings.requestRuleLibraries": "Anvendte biblioteker",
  "settings.requestRuleLibrariesAll": "Alle biblioteker",
  "settings.requestRuleLibrariesHelp":
    "Lad være tom for at anvende på alle biblioteker.",
  "settings.requestRuleCopy": "Kopier regel",
  "settings.requestRuleCreate": "Opret regel",
  "settings.requestRuleUpdate": "Opdater regel",
  "settings.requestRuleCreateNew": "Ny anmodningsregel",
  "settings.requestRuleCreated":
    "Anmodningsregel oprettet. Den forbliver deaktiveret, indtil du aktiverer den.",
  "settings.requestRuleUpdated": "Anmodningsregel opdateret.",
  "settings.requestRuleDeleted": "Anmodningsreglen {{name}} er slettet.",
  "settings.requestRuleDeleting":
    "Slet anmodningsreglen {{name}}? Dens registrerede beslutninger bevares.",
  "settings.requestRuleValidationRequired":
    "En anmodningsregel kræver et navn og en matcher.",
  "settings.requestRuleConfirmDiscardTitle": "Kassér ikke-gemte ændringer?",
  "settings.requestRuleConfirmDiscardDescription":
    "Matcheren i editoren er ikke gemt. Hvis du fortsætter, erstattes den.",
  "settings.requestPreviewTitle": "Afprøv denne regel på en anmodning",
  "settings.requestPreviewSubtitle":
    "Kører én matcher mod en anmodning, du beskriver. Intet indsendes, og intet registreres.",
  "settings.requestPreviewRuleSelect": "Regel",
  "settings.requestPreviewRuleSelectPlaceholder": "Vælg en regel",
  "settings.requestPreviewUser": "Anmoder",
  "settings.requestPreviewUserPlaceholder": "Vælg en konto",
  "settings.requestPreviewLibrary": "Bibliotek",
  "settings.requestPreviewLibraryPlaceholder": "Vælg et bibliotek",
  "settings.requestPreviewProfile": "Kvalitetsprofil",
  "settings.requestPreviewProfilePlaceholder": "Vælg en profil",
  "settings.requestPreviewMonitor": "Overvågning",
  "settings.requestPreviewLease": "Behold i",
  "settings.requestPreviewLeaseDays": "Dage",
  "settings.requestPreviewMedia": "Medie",
  "settings.requestPreviewMediaPlaceholder": "Søg efter en titel",
  "settings.requestPreviewMediaSelected": "Bruger {{title}}.",
  "settings.requestPreviewRun": "Kør forhåndsvisning",
  "settings.requestPreviewRunning": "Kører…",
  "settings.requestPreviewMetadataPartial": "Metadata ufuldstændige",
  "settings.requestPreviewShowInput": "Vis det input, matcheren så",
  "settings.requestPreviewHideInput": "Skjul input",
  "settings.requestPreviewInputUnavailable":
    "Inputdokumentet kunne ikke læses tilbage.",
  "settings.requestPreviewUndefinedTags":
    "Definer disse under Indstillinger › Mærker, før de kan anvendes.",
  "settings.requestDecisionsTitle": "Seneste beslutninger",
  "settings.requestNavRules": "Regler",
  "settings.requestNavTry": "Afprøv en anmodning",
  "settings.requestNavDecisions": "Beslutninger",
  "settings.requestDecisionsOutcomeFilter": "Udfald",
  "settings.requestDecisionsOutcomeAll": "Ethvert udfald",
  "settings.requestDecisionsColTime": "Evalueret",
  "settings.requestDecisionsColOutcome": "Udfald",
  "settings.requestDecisionsColVotes": "Stemmer",
  "settings.requestDecisionsColReasons": "Årsager",
  "settings.requestDecisionsEmpty":
    "Der er endnu ikke registreret nogen beslutninger.",
  "settings.requestDecisionsPolicySaid": "Reglerne sagde {{outcome}}.",
  "settings.requestDecisionNoVotes": "Ingen regel stemte.",
  "settings.requestDecisionOtherRules": "Andre evaluerede regler: {{count}}",
  "settings.requestDecisionHeld": "tilbageholdt",
  "settings.requestTemplateGallery": "Startregler",
  "settings.requestTemplateGalleryTagNote":
    "En skabelon, der udsender et mærke, kræver, at mærket er defineret under Indstillinger › Mærker; udefinerede mærker droppes, når en anmodning afgøres.",
  "settings.requestTemplateApply": "Indlæs i editoren",
  "settings.requestTemplatePersonTargetedBadge": "Nævner personer",
  "settings.requestTemplateNamedRequestersTitle":
    "Navngivne anmodere, familievenlige medier",
  "settings.requestTemplateNamedRequestersDescription":
    "Godkender anmodninger fra tre navngivne personer, når aldersgrænsen er familievenlig, og mærker den mest familievenlige af dem. Navnene er pladsholdere: brug kontovælgeren til at erstatte dem, før du gemmer.",
  "settings.requestTemplateShortLeaseTitle": "Korte lejeaftaler fra én person",
  "settings.requestTemplateShortLeaseDescription":
    "Godkender én navngiven persons anmodninger, når vedkommende beder om at beholde mediet i to uger eller mindre. En anmodning om at beholde det for altid har intet antal dage, så den godkendes ikke her.",
  "settings.requestTemplateLowResolutionTitle": "Anmodninger i lav opløsning",
  "settings.requestTemplateLowResolutionDescription":
    "Godkender én navngiven persons anmodninger, når den valgte kvalitetsprofil højst går op til 720p.",
  "settings.requestTemplateDenyAdultTitle": "Afvis voksenindhold",
  "settings.requestTemplateDenyAdultDescription":
    "Afviser alle anmodninger om medier, som metadata markerer som voksenindhold, og registrerer hvorfor. Nævner ingen, så den gælder for alle anmodere.",
  "settings.requestTemplateMonthlyQuotaTitle": "Månedlig godkendelseskvote",
  "settings.requestTemplateMonthlyQuotaDescription":
    "Sender en anmodning til gennemgang, når anmoderen har fået fem godkendt inden for de seneste tredive dage. Den afviser aldrig; den beder en person om at se på det.",
  "settings.requestTemplateHoldApprovalListsTitle":
    "Tilbagehold listeanmodninger fra medlemmer med godkendelsespolitik",
  "settings.requestTemplateHoldApprovalListsDescription":
    "Sender en listeanmodning til gennemgang, når listens ejer har listepolitikken Godkendelse. Manuelle anmodninger lades i fred.",
  "settings.requestTemplateDenyPersonalListAbove1080pTitle":
    "Afvis anmodninger fra personlige lister over 1080p",
  "settings.requestTemplateDenyPersonalListAbove1080pDescription":
    "Afviser en anmodning fra et medlems personlige liste, når dens kvalitetsprofil går over 1080p. Offentlige lister og manuelle anmodninger lades i fred.",
  "settings.refReqTitle": "Reference for anmodningsinput",
  "settings.refReqIntro":
    "En anmodningsregel læser ét dokument, der beskriver anmodningen, personen, der lavede den, det bibliotek, den er rettet mod, og hvad Scryer ved om mediet. Fakta er almindelige værdier. Et faktum, som Scryer ikke kunne observere, mangler simpelthen, og en regel, der læser et manglende faktum, tilbageholder anmodningen til en person i stedet for at gætte – du skriver aldrig selv den kontrol.",
  "settings.refReqOutputTitle": "Hvad en anmodningsregel definerer",
  "settings.refReqOutputIntro":
    "En regel skal definere en stemme, en værdi, der former godkendelsen, eller add_tags; en regel, der ikke definerer nogen af disse, afvises, når du gemmer den. Handlinger med værdi tager almindelige literaler med :=.",
  "settings.refReqOutputApprove":
    "approve – anmodningen kan imødekommes, uden at en person ser den.",
  "settings.refReqOutputDeny":
    "deny – anmodningen afvises. På tværs af regler slår en afvisning alle andre stemmer; inden for én regel rangerer manual over deny.",
  "settings.refReqOutputManual":
    "manual – anmodningen går til en person, medmindre en anden regel afviser den. En regel, der fejler eller tilbageholdes, tæller som manual.",
  "settings.refReqOutputTags":
    'add_tags := ["…"] – mærker til titlen, kun anvendt ved en godkendelse.',
  "settings.refReqOutputSetQualityProfile":
    'set_quality_profile := "Profile name" – godkend med denne kvalitetsprofil i stedet for den anmodede.',
  "settings.refReqOutputSetLeaseDays":
    "set_lease_days := 30 – godkend med denne lejeaftale. 0 beholder titlen for altid; ellers 1 til 3650 dage.",
  "settings.refReqOutputSetMonitor":
    'set_monitor := "FUTURE_EPISODES" – godkend med denne overvågning: MONITORED eller UNMONITORED for film; FUTURE_EPISODES, MISSING_AND_FUTURE_EPISODES, ALL_EPISODES, PILOT, ALL_SEASON_PILOTS eller NONE for serier og anime.',
  "settings.refReqOutputSetMonitorSeasons":
    "set_monitor_seasons := [1] – godkend med overvågning af kun disse sæsoner, for serier og anime. Den erstatter den anmodede overvågning og kan ikke kombineres med set_monitor.",
  "settings.refReqOutputSetAudioLanguages":
    'set_required_audio_languages := ["eng"] og set_preferred_audio_languages := ["jpn", "eng"] – erstatter de anmodede lister over lydsprog.',
  "settings.refReqOutputNotify": 'notify := "…" – send denne notifikation.',
  "settings.refReqOutputShapingOutcome":
    "En automatisk godkendt anmodning får disse værdier. En anmodning, der er tilbageholdt til gennemgang, viser dem til godkenderen som forslag, og en afvist anmodning viser dem kun i sit spor. Når to regler sætter forskellige værdier for det samme, tilbageholdes anmodningen til gennemgang.",
  "settings.refReqOutputNoSchedule":
    "Anmodningsregler har ingen tidsplan: de kører ved hver anmodning og ved anmoderens forudgående kontrol.",
  "settings.refReqOutputReasons":
    'reasons contains "…" – stabile koder, som anmoderen får vist.',
  "settings.refReqOutputNoPackage":
    "Skriv ikke en package- eller import-linje. Scryer genererer begge og fjerner dem igen, når matcheren gives til denne editor.",
  "search.keepFor": "Behold i",
  "search.keepForForever": "For altid",
  "search.keepForDays": "{{count}} dage",
  "search.keepForCustom": "Et antal dage…",
  "search.keepForCustomLabel": "Dage at beholde",
  "search.keepForHelp":
    "Hvor længe Scryer beholder dette medie for dig. Når tiden er gået, kan en livscyklusregel fjerne det; at beholde det for altid udløber aldrig.",
  "requests.preflightAutoApprove": "Dette godkendes automatisk",
  "requests.preflightManualReview": "Dette kræver godkendelse",
  "requests.preflightDeny": "Dette ville blive afvist: {{reasons}}",
  "requests.preflightTags": "Det får mærket {{tags}}.",
  "requests.shapingTitle": "En godkendelse ville blive ændret til",
  "requests.shapingSetBy": "sat af {{rule}}",
  "requests.shapingConflict":
    "{{head}}: reglerne sætter forskellige værdier, så en person afgør det",
  "requests.shapingSuggested": "Foreslået af reglen {{rule}}",
  "requests.shapingLeaseDays": "{{count}} dage",
  "requests.shapingLeaseDays.one": "{{count}} dag",
  "requests.shapingSeasons": "Sæson {{seasons}}",
  "requests.fallbackShapingConflict":
    "Reglerne sætter forskellige værdier for det samme, så en person afgør det.",
  "requests.fallbackShapingInvalid":
    "Reglerne ville godkende, men en værdi, de sætter, kan ikke anvendes på denne anmodning, så en person afgør det.",
  "requests.fallbackReportConflict":
    "Rapportregler er uenige om denne rapport, så en person afgør det.",
  "settings.refReqSectionReport":
    "– Den rapport om en dårlig fil, som en rapportregel afgør; absent for en medieanmodning",
  "settings.refReqReportReason":
    "corrupted, wrong_content, wrong_language, audio_out_of_sync, poor_quality eller other",
  "settings.refReqReportRemediation":
    "Hvad rapportøren bad om: mark_bad eller recycle_and_search",
  "settings.refReqReportProvenance":
    "grabbed, når filen kom fra en kendt hentning, ellers unknown",
  "settings.refReqReportHasDetails": "Om rapportøren beskrev problemet",
  "settings.refReqReportTitleId": "Den rapporterede fils titel",
  "settings.refReqReportMediaFileId":
    "Den rapporterede fil; stier eksponeres ikke",
  "settings.refReqReportAffectedEpisodeIds":
    "Afsnit, som den rapporterede fil indeholder",
  "settings.refReqReportAffectedSeriesMovieLinkIds":
    "Serie-til-film-tilknytninger, som den rapporterede fil betjener",
  "settings.refReqSectionReportFacts":
    "– Hvad Scryer ved om rapportøren og mediet",
  "settings.refReqSectionReportObservations":
    "– Om hvert rapportfaktum er kendt",
  "settings.refReqReportFactsReporterRequestedMedia":
    "true, når en godkendt anmodning fra rapportøren oprettede titlen og dækkede det rapporterede medie",
  "settings.refReqReportFactsReporterRequestedMediaValue":
    "Faktummets værdi, når den kendes",
  "settings.requestPreviewReportReview":
    "Indsendelse af denne eksempelrapport ville efterlade den til gennemgang.",
  "settings.requestPreviewReportReject":
    "Indsendelse af denne eksempelrapport ville afvise den.",
  "settings.requestPreviewReportMarkBad":
    "Indsendelse af denne eksempelrapport ville markere filen som dårlig. En anmodet sletning og søgning ville stadig vente på en operatør.",
  "requests.preflightReason": "Årsag: {{reason}}.",
  "requests.preflightMetadataPartial":
    "Scryer kunne ikke læse alt om denne titel, så en person afgør det.",
  "requests.leaseForever": "Beholdes for altid",
  "requests.leaseRequested": "Anmodet om {{count}} dage",
  "requests.leaseRequested.one": "Anmodet om {{count}} dag",
  "requests.leaseDormant": "{{count}} dage fra første import",
  "requests.leaseDormant.one": "{{count}} dag fra første import",
  "requests.leaseActive": "Beholdes til {{date}}",
  "requests.leaseExpired": "Lejeaftale udløbet",
  "requests.leaseReleased": "Lejeaftale frigivet",
  "requests.decisionTitle": "Sådan blev det afgjort",
  "requests.decisionPolicySaid":
    "Reglerne sagde {{outcome}}; noget andet afgjorde anmodningen.",
  "requests.decisionVotes": "Regelstemmer",
  "requests.decisionNothingToShow":
    "Ingen regel havde noget at sige om denne anmodning.",
  "requests.decisionOutcomeAutoApprove": "Godkendt af regel",
  "requests.decisionOutcomeManualReview": "Sendt til gennemgang",
  "requests.decisionOutcomeDeny": "Afvist af regel",
  "requests.denyReason": "Afvist, fordi: {{reasons}}",
  "requests.policyTagsLabel": "Ville få mærkerne",
  "requests.voteApprove": "godkend",
  "requests.voteDeny": "afvis",
  "requests.voteManual": "gennemgang",
  "requests.voteAbstain": "ingen mening",
  "requests.voteNone": "ingen stemme",
  "requests.voteFailed": "kunne ikke køre",
  "requests.fallbackRuleManual": "En regel bad om, at en person ser på dette.",
  "requests.fallbackHeld":
    "En regel kunne ikke afgøre det, fordi noget, den læser, var ukendt.",
  "requests.fallbackError":
    "En regel kunne ikke køre, så anmodningen gik til en person.",
  "requests.fallbackErrorRules":
    "{{rules}} kunne ikke køre, så anmodningen gik til en person.",
  "requests.fallbackNoRuleMatched": "Ingen regel matchede denne anmodning.",
  "requests.fallbackLibraryPermission":
    "Godkendt af anmoderens tilladelse til at godkende anmodninger automatisk.",
  "requests.approvedLease": "Behold i",
  "requests.approvedLeaseKeepForever": "For altid, som anmodet",
  "requests.approvedLeaseKeepRequested": "{{count}} dage, som anmodet",
  "requests.approvedLeaseKeepRequested.one": "{{count}} dag, som anmodet",
  "requests.approvedAudioLanguages": "Lydsprog",
  "requests.approvedTags": "Mærker",
  "requests.approvedTagsHelp":
    "Anvendes på titlen, når du godkender. Udfyldt på forhånd med det, reglerne udsendte; tilføj eller fjern et hvilket som helst mærke, en administrator har defineret under Indstillinger > Mærker.",
  "requests.approvedTagsNone": "Der anvendes ingen mærker.",
  "requests.claimsShow": "Opbevaring",
  "requests.claimsHide": "Skjul opbevaring",
  "requests.claimsEmpty": "Intet holder på denne titel.",
  "requests.claimExpiresAt": "Holdes til {{date}}",
  "requests.claimDurationDays": "{{count}} dage fra første import",
  "requests.claimDurationDays.one": "{{count}} dag fra første import",
  "requests.claimReleasedReason": "Frigivet: {{reason}}",
  "requests.claimStateDormant": "Venter på import",
  "requests.claimStateActive": "Holder",
  "requests.claimStateExpired": "Udløbet",
  "requests.claimStateReleased": "Frigivet",
  "requests.claimStateConverted": "Erstattet",
  "requests.claimExtend": "Forlæng",
  "requests.claimExtendTitle": "Forlæng dette krav",
  "requests.claimExtendUntil": "Hold til",
  "requests.claimMakePermanent": "Behold permanent",
  "requests.claimRelease": "Frigiv",
  "requests.claimReleaseTitle": "Frigiv dette krav",
  "requests.claimReleaseReason": "Årsag",
  "requests.claimReleaseReasonPlaceholder": "Hvorfor dette krav ophæves",
  "requests.claimReleaseReasonHelp":
    "En årsag er påkrævet; den registreres på kravet.",
  "status.requestApprovedClaimFailed":
    "{{name}} er godkendt, men intet holder på den: {{error}}",
  "status.claimExtended": "Krav forlænget.",
  "status.claimMadePermanent": "Titlen holdes nu permanent.",
  "status.claimReleased": "Krav frigivet.",
  "settings.refReqSectionInput": "– Den anmodning, der afgøres",
  "settings.refReqInputSchemaVersion":
    "Version af dette dokuments form; den ændres kun, når der tilføjes felter",
  "settings.refReqInputEvaluationTime":
    "RFC3339-tidsstempel for, hvornår anmodningen blev evalueret",
  "settings.refReqSectionNow":
    "– Uret på evalueringstidspunktet til regler, der afhænger af, hvornår en anmodning kommer",
  "settings.refReqNowWeekday":
    "Ugedag i UTC, med små bogstaver og på engelsk (monday … sunday)",
  "settings.refReqNowHourUtc": "Time på dagen i UTC, 0 til 23",
  "settings.refReqSectionRequester":
    "– Den person, der lavede anmodningen. En matcher, der læser nogen af disse, kræver ret til at administrere tilladelser for at blive gemt",
  "settings.refReqRequesterUserId": "Id for den anmodende konto",
  "settings.refReqRequesterUsername": "Brugernavn for den anmodende konto",
  "settings.refReqRequesterAccountKind":
    "Hvordan kontoen blev oprettet: local eller external_auto_provisioned for en konto, der blev oprettet ved første login via en identitetsudbyder",
  "settings.refReqRequesterAppPermissions":
    "Programdækkende tilladelser, kontoen har",
  "settings.refReqRequesterLibraryPermissions":
    "Tilladelser, kontoen har på det bibliotek, der anmodes fra",
  "settings.refReqRequesterLinkedProviders":
    "Medieserver- og identitetsudbydere, kontoen har tilknyttet",
  "settings.refReqRequesterCreatedAt":
    "Hvornår kontoen blev oprettet; absent for en konto oprettet, før Scryer registrerede det",
  "settings.refReqRequesterLastLoginAt":
    "Hvornår kontoen sidst loggede ind; absent, når Scryer ikke har registreret et login",
  "settings.refReqRequesterAccountAgeDays":
    "Hele dage, siden kontoen blev oprettet; absent, når oprettelsestidspunktet er det",
  "settings.refReqSectionLibrary": "– Det bibliotek, anmodningen er rettet mod",
  "settings.refReqLibraryId": "Bibliotekets id",
  "settings.refReqLibraryName": "Bibliotekets navn",
  "settings.refReqLibraryFacet":
    "Den slags medier, biblioteket indeholder (movie, series eller anime)",
  "settings.refReqLibraryIsDefault":
    "true, når dette er standardbiblioteket for dets slags",
  "settings.refReqSectionRequest": "– Hvad der blev anmodet om",
  "settings.refReqRequestOrigin":
    "Hvor anmodningen kom fra: manual, public_list eller personal_list",
  "settings.refReqRequestTitle": "Titel, som den lød på anmodningstidspunktet",
  "settings.refReqRequestYear": "Udgivelsesår, når udbyderen kendte et",
  "settings.refReqRequestExternalIds":
    "Udbyder-id'er; se input.request.external_ids nedenfor",
  "settings.refReqRequestQualityProfileId":
    "Id for den kvalitetsprofil, anmoderen valgte",
  "settings.refReqRequestQualityProfileName": "Navn på den profil",
  "settings.refReqRequestMonitorType":
    "Den overvågning, anmoderen bad om, med små bogstaver og uden mellemrum, bindestreger og understregninger (f.eks. allepisodes)",
  "settings.refReqRequestMonitorSelectionSeasonCount":
    "Hvor mange sæsoner et avanceret overvågningsvalg nævnte",
  "settings.refReqRequestMonitorSelectionSeasons":
    "Sæsonnumre, et avanceret overvågningsvalg nævnte, laveste først; null, når der intet valg er",
  "settings.refReqRequestLeaseForever":
    "true, når anmoderen bad om at beholde mediet for altid",
  "settings.refReqRequestLeaseDays":
    "Hvor mange dage anmoderen bad om at beholde det; null, når der blev bedt om for altid",
  "settings.refReqRequestRequiredAudioLanguages":
    "Lydsprog, som anmoderen sagde, titlen skal have. null overlader det til biblioteket; en tom liste beder om intet krav",
  "settings.refReqRequestPreferredAudioLanguages":
    "Lydsprog, som anmoderen foretrækker, i rækkefølge. null overlader det til biblioteket",
  "settings.refReqRequestList":
    "Den liste, der indsendte anmodningen; se input.request.list nedenfor. absent for en manuel anmodning",
  "settings.refReqSectionExternalIds":
    "– Udbyder-id'er på input.request.external_ids",
  "settings.refReqSectionRequestList":
    "– Listen bag en listeanmodning på input.request.list. absent for en manuel anmodning, og når listen ikke kunne læses",
  "settings.refReqRequestListSubscriptionId": "Listens id",
  "settings.refReqRequestListName":
    "Listens navn; absent for en personlig liste, som aldrig nævnes ved navn",
  "settings.refReqRequestListScope": "public eller personal",
  "settings.refReqRequestListMode":
    "Hvad listen gør med sine elementer: add, hold, request eller discover",
  "settings.refReqRequestListProvider": "Listeudbyderen",
  "settings.refReqRequestListOwnerIsRequester":
    "true, når listens ejer er anmoderen",
  "settings.refReqRequestListOwnerListPolicy":
    "Ejerens listepolitik: auto, approval eller none; approval, når ingen er gemt",
  "settings.refReqRequestListRank":
    "Elementets rang på listen; absent, når listen ikke rangerer det",
  "settings.refReqRequestListIsWatchlist":
    "true, når listen er ejerens egen se-senere-liste på en tilknyttet konto",
  "settings.refReqRequestListSourceType":
    "Listens type hos udbyderen, med små bogstaver (f.eks. watchlist, plantowatch eller list)",
  "settings.refReqExternalIdsTmdb": "TMDB-id, når udbyderen havde et",
  "settings.refReqExternalIdsImdb": "IMDb-id, når udbyderen havde et",
  "settings.refReqExternalIdsTvdb": "TVDB-id, når udbyderen havde et",
  "settings.refReqSectionFacts":
    "– Hvad Scryer ved om mediet og om denne anmoders historik. Et faktum, som Scryer ikke kunne observere, mangler, og læsning af et manglende faktum tilbageholder anmodningen til en person",
  "settings.refReqFactsAgeRating": "Minimumsalder, som aldersgrænsen indebærer",
  "settings.refReqFactsCertifications":
    "Alle certificeringer i metadataene; se input.facts.certifications[] nedenfor",
  "settings.refReqFactsCertificationLabel":
    "Amerikansk certificeringsbetegnelse (f.eks. G, PG, PG-13, R)",
  "settings.refReqFactsCertificationRank":
    "Den betegnelse som et tal, laveste først, så regler kan sammenligne i stedet for at opremse betegnelser",
  "settings.refReqFactsCommonsenseRecommended":
    "Om Common Sense Media anbefaler titlen til dens aldersgruppe",
  "settings.refReqFactsGenres": "Titlens genrenavne",
  "settings.refReqFactsCanonicalTagKeys":
    "Scryers kanoniske mærkenøgler for titlen",
  "settings.refReqFactsThemes": "Titlens temanavne",
  "settings.refReqFactsIsAdult":
    "Om metadataene markerer titlen som voksenindhold",
  "settings.refReqFactsRating": "Samlet metadatavurdering",
  "settings.refReqFactsRatingsBySource":
    "De samme vurderinger med den kilde, der gav dem, som nøgle",
  "settings.refReqFactsTmdbVoteAverage": "TMDB's gennemsnitlige stemme",
  "settings.refReqFactsTmdbVoteCount":
    "Hvor mange stemmer gennemsnittet består af",
  "settings.refReqFactsPopularity": "Udbyderens popularitetsscore",
  "settings.refReqFactsRuntimeMinutes": "Spilletid i minutter",
  "settings.refReqFactsOriginalLanguage": "Kode for originalsprog",
  "settings.refReqFactsCountry": "Oprindelsesland",
  "settings.refReqFactsNetwork": "Den kanal, der sendte den",
  "settings.refReqFactsStudio": "Det studie, der lavede den",
  "settings.refReqFactsContentStatus":
    "Udbyderens indholdsstatus (f.eks. Continuing, Ended)",
  "settings.refReqFactsReleaseDate": "Udgivelsesdato, for film",
  "settings.refReqFactsFirstAired": "Første sendedato, for serier",
  "settings.refReqFactsReleaseAgeDays":
    "Hvor mange dage siden den blev udgivet eller første gang sendt",
  "settings.refReqFactsAwardCount": "Hvor mange priser metadataene registrerer",
  "settings.refReqFactsQualityProfileTiers":
    "Navne på kvalitetsniveauer i den kvalitetsprofil, anmoderen valgte",
  "settings.refReqFactsQualityProfileMaxResolution":
    "Højeste lodrette opløsning, profilen tillader, i pixels",
  "settings.refReqFactsQualityProfileAllowsUpgrades":
    "Om profilen bliver ved med at opgradere efter en første hentning",
  "settings.refReqFactsExistsInLibraryIds":
    "Biblioteker, der allerede har denne titel",
  "settings.refReqFactsPreviousRequestCount":
    "Hvor mange gange nogen tidligere har anmodet om denne titel",
  "settings.refReqFactsPreviouslyDenied":
    "Om en af de tidligere anmodninger blev afvist",
  "settings.refReqFactsPreviouslyApproved":
    "Om en af de tidligere anmodninger blev godkendt",
  "settings.refReqFactsPendingRequestCount":
    "Hvor mange af denne anmoders anmodninger der stadig venter",
  "settings.refReqFactsApprovedLast30d":
    "Hvor mange af denne anmoders anmodninger der blev godkendt inden for de seneste tredive dage",
  "settings.refReqFactsDeniedLast30d":
    "Hvor mange der blev afvist inden for de seneste tredive dage",
  "settings.refReqFactsTotalApproved":
    "Hvor mange af denne anmoders anmodninger der nogensinde er blevet godkendt",
  "settings.refReqFactsActiveLeaseCount":
    "Hvor mange titler denne anmoder i øjeblikket har en lejeaftale på",
  "settings.refReqFactsDaysSinceLastRequest":
    "Dage, siden denne anmoder sidst anmodede om noget",
  "settings.refReqFactsLibraryTitleCount":
    "Hvor mange titler målbiblioteket har",
  "settings.refReqFactsSeasonCount":
    "Hvor mange sæsoner serien har, for serier",
  "settings.refReqFactsEpisodeCount":
    "Hvor mange almindelige afsnit serien har, for serier",
  "settings.refReqFactsAiredEpisodeCount":
    "Hvor mange af disse afsnit der er sendt på evalueringsdagen",
  "settings.refReqFactsUnairedEpisodeCount":
    "Hvor mange af disse afsnit der endnu ikke er sendt",
  "settings.refReqFactsNextEpisodeAirDate": "Hvornår det næste afsnit sendes",
  "settings.refReqFactsTheatricalReleaseDate": "Biografpremieredato, for film",
  "settings.refReqFactsDigitalReleaseDate": "Digital udgivelsesdato, for film",
  "settings.refReqFactsPhysicalReleaseDate":
    "Fysisk udgivelsesdato (disk), for film",
  "settings.refReqFactsHomeReleaseAvailable":
    "Om filmen er udkommet digitalt eller på disk",
  "settings.refReqFactsDaysUntilRelease": "Dage til filmens første udgivelse",
  "settings.refReqFactsOtherRequesterCount":
    "Hvor mange andre medlemmer der har anmodet om denne titel",
  "settings.refReqFactsPendingByOtherRequester":
    "Om et andet medlems anmodning om denne titel venter",
  "settings.refReqFactsOnRequesterWatchlist":
    "Om titlen er på anmoderens egen ønskeliste",
  "settings.refReqFactsRequesterWatchlistDays":
    "Hvor længe titlen har været på anmoderens ønskeliste",
  "settings.refReqFactsListExcluded":
    "Om en listeundtagelse dækker denne titel",
  "settings.refReqFactsRequesterTitlesInLibraryCount":
    "Hvor mange titler denne anmoders anmodninger har føjet til målbiblioteket",
  "settings.refReqFactsStorageRootId":
    "Den rodmappe, titlen ville blive gemt i",
  "settings.refReqFactsStorageAvailableBytes": "Ledig plads på roden i bytes",
  "settings.refReqFactsStorageTotalBytes":
    "Samlet størrelse af rodens filsystem i bytes",
  "settings.refReqFactsStorageAvailablePercent":
    "Ledig plads på roden i procent",
  "settings.refReqSectionCertifications":
    "– Én post pr. certificering i input.facts.certifications",
  "settings.refReqCertCountry": "Det land, certificeringen blev udstedt i",
  "settings.refReqCertValue": "Selve certificeringen (f.eks. PG-13)",
  "settings.refReqCertSource": "Hvor certificeringen kom fra",
  "settings.refReqSectionObservations":
    "– De samme fakta som fulde konvolutter til regler, der skal skelne absent fra unknown eller læse årsagen. Når du læser et faktum her, fravælger du den automatiske tilbageholdelse for det faktum: du tager ansvaret for det treværdige svar.",
  "settings.refReqObsStatus":
    "known, absent eller unknown. absent betyder, at kilden svarede, og at der ingen værdi er; unknown betyder, at Scryer ikke kunne finde ud af det. Test dette, før du læser value – et ukendt faktum tvinges aldrig om til false, 0 eller en tom streng.",
  "settings.refReqObsObservedAt":
    "Hvornår værdien blev observeret, hvis kilden registrerede et tidspunkt",
  "settings.refReqObsReason":
    "Stabil maskinkode, der forklarer, hvorfor faktummet er ukendt, eller hvorfor et fraværende faktum ingen værdi har",
  "settings.refReqSectionObsCertifications":
    "– Én post pr. certificering i input.observations.certifications.value",
  "settings.refReqFactsAgeRatingValue":
    "Minimumsalder, som certificeringen indebærer; absent med årsagen no_age_rating, når metadataene ikke angiver nogen",
  "settings.refReqFactsCertificationsValue":
    "Én post pr. certificering; se input.observations.certifications.value[] nedenfor",
  "settings.refReqFactsCertificationLabelValue":
    "Den amerikanske certificeringsbetegnelse; absent, når metadataene ikke har nogen amerikansk certificering",
  "settings.refReqFactsCertificationRankValue":
    "Den betegnelse som et tal, laveste først; absent, når betegnelsen er en, Scryer ikke rangerer",
  "settings.refReqFactsCommonsenseRecommendedValue":
    "true, når Common Sense Media anbefaler titlen til dens aldersgruppe",
  "settings.refReqFactsGenresValue":
    "Genrenavne uden dubletter; en tom liste, når metadataene ingen nævner",
  "settings.refReqFactsCanonicalTagKeysValue":
    "Kanoniske mærkenøgler uden dubletter",
  "settings.refReqFactsThemesValue": "Temanavne uden dubletter",
  "settings.refReqFactsIsAdultValue":
    "true, når metadataene markerer titlen som voksenindhold",
  "settings.refReqFactsRatingValue": "Den samlede vurdering som et tal",
  "settings.refReqFactsRatingsBySourceValue":
    "Et objekt med kildenavn som nøgle og hver kildes vurdering som værdi",
  "settings.refReqFactsTmdbVoteAverageValue":
    "TMDB's gennemsnitlige stemme som et tal",
  "settings.refReqFactsTmdbVoteCountValue":
    "Hvor mange stemmer gennemsnittet består af",
  "settings.refReqFactsPopularityValue": "Popularitetsscoren som et tal",
  "settings.refReqFactsRuntimeMinutesValue": "Spilletid i hele minutter",
  "settings.refReqFactsOriginalLanguageValue": "Originalsprog som en kode",
  "settings.refReqFactsCountryValue": "Oprindelsesland",
  "settings.refReqFactsNetworkValue": "Kanalens navn",
  "settings.refReqFactsStudioValue": "Studiets navn",
  "settings.refReqFactsContentStatusValue":
    "Udbyderens indholdsstatus som streng",
  "settings.refReqFactsReleaseDateValue":
    "Udgivelsesdato, som kilden angiver den, RFC3339 eller ÅÅÅÅ-MM-DD",
  "settings.refReqFactsFirstAiredValue":
    "Første sendedato, som kilden angiver den, RFC3339 eller ÅÅÅÅ-MM-DD",
  "settings.refReqFactsReleaseAgeDaysValue":
    "Hele dage siden udgivelse eller første udsendelse",
  "settings.refReqFactsAwardCountValue":
    "Antal registrerede priser; et bekræftet nul, når der ingen er",
  "settings.refReqFactsAwards":
    "Alle priser, titlen har vundet; se input.facts.awards[] nedenfor",
  "settings.refReqFactsAwardsValue":
    "Én post pr. vundet pris; en kendt tom liste, når den ingen har vundet. Se input.observations.awards.value[] nedenfor",
  "settings.refReqSectionAwards":
    "– Én post pr. vundet pris i input.facts.awards",
  "settings.refReqSectionObsAwards":
    "– Én post pr. vundet pris i input.observations.awards.value",
  "settings.refReqAwardName": "Prisens navn",
  "settings.refReqAwardId": "Prisens Wikidata-id (f.eks. Q102427)",
  "settings.refReqAwardYear": "Året, prisen blev vundet, når det kendes",
  "settings.refReqAwardRecipient":
    "Hvem der vandt den: selve titlen eller den person, der vandt den for titlen",
  "settings.refReqAwardRecipientId": "Modtagerens Wikidata-id",
  "settings.refReqAwardGivenTo":
    "work, når titlen vandt den, person, når en person vandt den for titlen",
  "settings.refReqFactsQualityProfileTiersValue":
    "Navne på kvalitetsniveauer i den valgte profil i profilens rækkefølge",
  "settings.refReqFactsQualityProfileMaxResolutionValue":
    "Højeste lodrette opløsning, profilen tillader, i pixels",
  "settings.refReqFactsQualityProfileAllowsUpgradesValue":
    "true, når profilen bliver ved med at opgradere efter en første hentning",
  "settings.refReqFactsExistsInLibraryIdsValue":
    "Id'er for biblioteker, der allerede har titlen; en tom liste, når ingen har",
  "settings.refReqFactsPreviousRequestCountValue":
    "Antal tidligere anmodninger fra enhver anmoder om denne titel",
  "settings.refReqFactsPreviouslyDeniedValue":
    "true, når en af de tidligere anmodninger blev afvist",
  "settings.refReqFactsPreviouslyApprovedValue":
    "true, når en af de tidligere anmodninger blev godkendt",
  "settings.refReqFactsPendingRequestCountValue":
    "Antal af denne anmoders anmodninger, der stadig venter på en beslutning",
  "settings.refReqFactsApprovedLast30dValue":
    "Antal godkendte inden for de seneste tredive dage, målt mod evalueringstidspunktet",
  "settings.refReqFactsDeniedLast30dValue":
    "Antal afviste inden for de seneste tredive dage, målt mod evalueringstidspunktet",
  "settings.refReqFactsTotalApprovedValue":
    "Antal af denne anmoders anmodninger, der nogensinde er godkendt",
  "settings.refReqFactsActiveLeaseCountValue":
    "Antal titler, denne anmoder i øjeblikket har en lejeaftale på, inklusive dormant lejeaftaler",
  "settings.refReqFactsDaysSinceLastRequestValue":
    "Hele dage siden anmoderens forrige anmodning; absent med årsagen no_previous_request, når dette er vedkommendes første",
  "settings.refReqFactsLibraryTitleCountValue": "Antal titler i målbiblioteket",
  "settings.refReqFactsSeasonCountValue":
    "Antal sæsoner; absent med årsagen not_a_series for en film, unknown med årsagen metadata_unavailable, når anmodningen ikke har nogen serieform",
  "settings.refReqFactsEpisodeCountValue":
    "Antal almindelige afsnit; absent og unknown som for season_count",
  "settings.refReqFactsAiredEpisodeCountValue":
    "Afsnit sendt, da anmodningen blev lavet, plus dem, der er planlagt på eller før evalueringsdagen",
  "settings.refReqFactsUnairedEpisodeCountValue":
    "episode_count minus aired_episode_count, aldrig under nul",
  "settings.refReqFactsNextEpisodeAirDateValue":
    "ÅÅÅÅ-MM-DD for det første afsnit efter evalueringsdagen; absent med årsagen no_scheduled_episode, når intet er planlagt",
  "settings.refReqFactsTheatricalReleaseDateValue":
    "ÅÅÅÅ-MM-DD; absent med årsagen no_theatrical_release_date, når der ingen er, med årsagen not_a_movie for en serie; unknown med årsagen not_yet_collected eller metadata_unavailable, når datoerne ikke blev indsamlet",
  "settings.refReqFactsDigitalReleaseDateValue":
    "ÅÅÅÅ-MM-DD; absent med årsagen no_digital_release_date, når der ingen er; ellers som theatrical_release_date",
  "settings.refReqFactsPhysicalReleaseDateValue":
    "ÅÅÅÅ-MM-DD; absent med årsagen no_physical_release_date, når der ingen er; ellers som theatrical_release_date",
  "settings.refReqFactsHomeReleaseAvailableValue":
    "true, når en digital eller fysisk dato er på eller før evalueringsdagen",
  "settings.refReqFactsDaysUntilReleaseValue":
    "Hele dage til den tidligste kendte dato; absent med årsagen already_released, når den er udkommet, eller no_release_date, når ingen dato kendes",
  "settings.refReqFactsOtherRequesterCountValue":
    "Antal forskellige andre anmodere; unknown med årsagen catalog_unavailable, når Scryer ikke kunne læse sine anmodninger",
  "settings.refReqFactsPendingByOtherRequesterValue":
    "true, når et andet medlems anmodning stadig venter på en beslutning; unknown som for other_requester_count",
  "settings.refReqFactsOnRequesterWatchlistValue":
    "true, når en synkroniseret ønskeliste, anmoderen har tilknyttet, indeholder titlen; absent med årsagen no_watchlist_linked, når vedkommende ikke har tilknyttet nogen; unknown med årsagen watchlist_not_synced, watchlist_stale eller list_store_unreadable, når listerne ikke kan stoles på",
  "settings.refReqFactsRequesterWatchlistDaysValue":
    "Hele dage, siden den første gang dukkede op dér; absent med årsagen not_on_a_watchlist, når den ikke er på en; ellers som on_requester_watchlist",
  "settings.refReqFactsListExcludedValue":
    "true, når en undtagelse for alle lister eller for listen bag denne anmodning nævner titlen; unknown med årsagen list_exclusions_unavailable, når de ikke kunne læses",
  "settings.refReqFactsRequesterTitlesInLibraryCountValue":
    "Antal titler i målbiblioteket oprettet ud fra denne anmoders anmodninger; unknown med årsagen requester_titles_unavailable, når de ikke kunne tælles",
  "settings.refReqFactsStorageRootIdValue":
    "Id for bibliotekets standardrod eller dets første rod; unknown med årsagen storage_root_unavailable, når biblioteket ingen har",
  "settings.refReqFactsStorageAvailableBytesValue":
    "Ledige bytes, da Scryer sidst målte roden, højst ti minutter før; observed_at angiver hvornår. unknown, aldrig nul, med årsagen storage_not_sampled, storage_sample_stale eller storage_capacity_unavailable",
  "settings.refReqFactsStorageTotalBytesValue":
    "Samlede bytes fra samme måling; unknown som for storage_available_bytes",
  "settings.refReqFactsStorageAvailablePercentValue":
    "Ledige bytes gange 100 divideret med samlede bytes fra samme måling; unknown som for storage_available_bytes",
  "move.dialogTitle": "Flyt titler",
  "move.destinationLibrary": "Målbibliotek",
  "move.destinationRoot": "Målrod",
  "move.destinationRootPlaceholder": "Vælg en rod",
  "move.actionHeading": "Flyt til…",
  "move.actionDescription":
    "Flyt denne titels filer til en anden rodmappe eller til et andet bibliotek.",
  "move.actionButton": "Flyt til…",
  "move.kindRootHeading": "Flyt til en anden rod",
  "move.kindLibraryHeading": "Flyt til et andet bibliotek",
  "move.noOtherRoots":
    "Dette bibliotek har ingen anden rodmappe at flytte til. Føj en til biblioteket, eller flyt titlen til et andet bibliotek.",
  "move.back": "Tilbage",
  "move.next": "Næste",
  "move.destinationNoSelection": "Ingen titler er valgt.",
  "move.destinationMixedSourceLibraries":
    "Valget spænder over flere biblioteker; flyt ét bibliotek ad gangen.",
  "move.destinationCrossLibraryNotice":
    "Disse titler forlader deres nuværende bibliotek og bliver en del af {{library}}.",
  "move.transferIntoLibrary": "Overføres til {{library}}.",
  "move.sameNameWarning":
    "{{library}} har allerede en titel med navnet »{{title}}«. Scryer fletter aldrig efter navn, så denne overførsel efterlader to titler med det navn.",
  "move.ambiguousDestinationHelp":
    "Flere titler i målbiblioteket deler denne titels identitet, og Scryer gætter ikke mellem dem. Afklar identiteten i målbiblioteket først, og flyt derefter denne titel igen.",
  "move.ambiguousCandidateShared": "Deler {{identities}}",
  "move.mergeStatement":
    "Flettes ind i »{{title}}«. De to bliver én titel: denne titels identitet opsuges, og indstillingerne for »{{title}}« vinder.",
  "move.mergeSummaryHeading": "Hvad denne fletning gør",
  "move.mergeNoDetails": "Denne fletning overfører intet andet.",
  "move.mergeBlockedHeading":
    "Denne fletning kan ikke køre: disse poster kan ikke overføres.",
  "move.mergeCarried":
    "Følger med: mediefiler ({{files}}) og historikposter ({{history}}).",
  "move.mergeDropped":
    "Andre poster på denne titel (mærker, anmodninger, anskaffelsestilstand), der udgår sammen med den: {{count}}.",
  "move.mergeRoleChangesHeading":
    "Filer, der bliver ekstra kopier: {{demotions}}",
  "move.mergeRoleChangesHeadingPlain": "Filroller",
  "move.mergeRoleGroup.DESTINATION_PRIMARY_RETAINED":
    "»{{title}}« har allerede en primær fil til disse afsnit. De indkommende filer beholdes som ekstra kopier, og intet, der allerede er der, erstattes.",
  "move.mergeRoleGroup.DESTINATION_PRIMARY_RETAINED_TITLE":
    "»{{title}}« har allerede en primær fil. Den indkommende fil beholdes som en ekstra kopi, og intet, der allerede er der, erstattes.",
  "move.mergeRoleGroup.SOURCE_PRIMARY_ALREADY_CLAIMED":
    "En anden fil i denne flytning er allerede den primære for disse afsnit, så disse beholdes som ekstra kopier.",
  "move.mergeRoleGroup.SOURCE_PRIMARY_ALREADY_CLAIMED_TITLE":
    "En anden fil i denne flytning er allerede den primære, så denne beholdes som en ekstra kopi.",
  "move.mergeRoleGroup.COLLAPSED_SOURCE_EPISODES":
    "Disse filer er opført under to afsnit her, som er ét afsnit på destinationen. Hver af dem opføres én gang dér.",
  "move.mergeRoleUnnamedFile": "fil {{id}}",
  "move.catalogOnlyFastPath":
    "Disse titler har ingen filer på disken, så dette er en ren katalogomfordeling: intet flyttes, og der skal ikke vælges nogen metode.",
  "move.selectDestinationPrompt": "Vælg en målrod for at se planen.",
  "move.previewLoading": "Samler alle oplysninger…",
  "move.gatheringInfo": "Samler alle oplysninger…",
  "move.methodManaged": "Scryer flytter filerne",
  "move.methodManual": "Jeg flytter selv filerne",
  "move.manualLoading": "Indlæser mappeinstruktioner…",
  "move.manualInstructions":
    "Flyt filerne, og kom derefter tilbage og klik på Næste.",
  "move.changeDestination": "Skift destination",
  "move.manualMappingChanged":
    "Katalogplaceringer er ændret. Gennemgå de opdaterede mapper, før du klikker på Næste igen.",
  "move.manualStructure":
    "Brug destinationsmapperne nedenfor, og bevar filnavne og relative mapper. Næste opdaterer kataloget og stoler på, at du har flyttet filerne; Scryer kontrollerer eller ændrer dem ikke.",
  "move.manualSource": "Nuværende mappe",
  "move.manualDestination": "Flyt til mappe",
  "move.retryInstructions": "Genindlæs instruktioner",
  "move.previewFailed": "Forhåndsvisning af flytningen mislykkedes.",
  "move.planChanged":
    "Planen er ændret, siden du så forhåndsvisningen. Gennemgå den nye plan, før du bekræfter.",
  "move.rePreview": "Forhåndsvis igen",
  "move.summaryTitles": "Titler",
  "move.summaryFiles": "Filer",
  "move.summarySize": "Samlet størrelse",
  "move.sampledItems": "udsnit",
  "move.blockedHeading": "Titler, der ikke kan flyttes endnu: {{count}}",
  "move.blockedHelp":
    "Fravælg dem for at flytte resten, eller vent, til deres arbejde er færdigt.",
  "move.deselect": "Fravælg",
  "move.deselectedCount": "Titler fjernet fra denne flytning: {{count}}.",
  "move.restoreSelection": "Gendan valg",
  "move.titleFileSummary": "Filer: {{files}} · {{size}}",
  "move.freeSpaceRequired":
    "Kræver {{required}} på destinationen; {{available}} ledig.",
  "move.freeSpaceUnknown": "ukendt",
  "move.freeSpaceInsufficient": "Destinationen har ikke nok ledig plads.",
  "move.startRefusedNoSpace":
    "Destinationen har ikke nok ledig plads til denne flytning. Frigør plads, eller flyt færre titler, og prøv igen.",
  "move.freeSpaceNotProbed": "Destinationsdrevet kunne ikke måles.",
  "move.freeSpaceRecycleOtherVolume":
    "Papirkurven ligger på et andet drev og kræver {{required}}.",
  "move.typedConfirmationPrompt": "Skriv sætningen for at bekræfte",
  "move.confirm": "Start flytning",
  "move.startFailed": "Flytningen kunne ikke startes.",
  "move.operationLoading": "Indlæser handlingen…",
  "move.operationLoadFailed": "Handlingen kunne ikke indlæses.",
  "move.operationMissing": "Den handling findes ikke længere.",
  "move.operationProgress": "Titler {{titles}} · Filer {{files}} · {{bytes}}",
  "move.transferShowMore": "Vis flere",
  "move.groupShowing": "Viser {{shown}} af {{total}}",
  "move.groupShowMore": "Vis {{count}} til",
  "move.transferFilesForTitle": "Vis filer for {{title}}",
  "move.transferFilePath": "Fil",
  "move.transferCopyProgress": "Placering",
  "move.transferPlacementAwaitingComparison": "Venter på sammenligning",
  "move.transferVerifyProgress": "Verificering",
  "move.transferNoFiles": "Ingen filoverførsler for denne titel.",
  "move.transferFileState.QUEUED": "I kø",
  "move.transferFileState.WAITING_FOR_STORAGE":
    "Venter på lager · kontrollerer hvert 2. min",
  "move.transferFileState.DUPLICATE": "Dublet (ingen kopi)",
  "move.transferFileState.MOVING": "Flytter",
  "move.transferFileState.VERIFYING": "Verificerer",
  "move.transferFileState.COMPARING": "Sammenligner filer",
  "move.transferFileState.RECORDING": "Registrerer resultat",
  "move.transferFileState.DONE": "Færdig",
  "move.transferFileState.FAILED": "Fejl",
  "move.transferFileState.BLOCKED": "Blokeret",
  "move.transferFileState.CANCELED": "Annulleret",
  "move.transferFileState.NOT_PROCESSED": "Ikke behandlet",
  "move.transferShowLess": "Vis færre",
  "move.transferOverallProgress": "Samlet fremskridt",
  "move.transferEstimating": "Anslår…",
  "move.transferDisconnected": "Genopretter forbindelse…",
  "move.transferEta": "Ca. {{minutes}} min tilbage",
  "move.transferColumnTitle": "Titel",
  "move.transferColumnStatus": "Status",
  "move.transferColumnFiles": "Filer færdige/i alt",
  "move.transferColumnCurrentFile": "Nuværende fil",
  "move.transferColumnProgress": "Fremskridt",
  "move.transferRange": "{{from}}–{{to}} af {{total}}",
  "move.transferPrevious": "Forrige",
  "move.transferNext": "Næste",
  "move.transferActive": "{{copying}} flytter · {{verifying}} verificerer",
  "move.transferActiveRecording":
    "{{copying}} flytter · {{verifying}} verificerer · {{recording}} registrerer",
  "move.transferTitleRecording": "Registrerer resultater",
  "move.transferDetailPending": "Ingen yderligere detaljer tilgængelige.",
  "move.assetRenamedAs": "{{from}} → {{to}}",
  "move.assetDeduplicatedAgainst": "{{from}} deduplikeret mod {{to}}",
  "move.cancelAction": "Annuller handling",
  "move.cancelRequested":
    "Annullering anmodet; afslutter igangværende arbejde sikkert.",
  "move.cancelNotPossible": "Handlingen er allerede afsluttet.",
  "move.cancelFailed": "Annulleringen kunne ikke anmodes om.",
  "move.cancelDraining": "Afslutter igangværende arbejde",
  "move.resumeAction": "Genoptag",
  "move.resumeRequested":
    "Genoptager fra det seneste verificerede kontrolpunkt.",
  "move.resumeNotPossible": "Denne handling kan ikke genoptages.",
  "move.resumeFailed": "Handlingen kunne ikke genoptages.",
  "move.retryAction": "Prøv igen",
  "move.retryRequested":
    "Prøver igen fra det seneste verificerede kontrolpunkt.",
  "move.retryNotPossible": "Denne handling kan ikke prøves igen.",
  "move.retryFailed": "Handlingen kunne ikke prøves igen.",
  "move.abandonAction": "Opgiv",
  "move.abandonRequested":
    "Opgivet. Dens titler og rødder er frigivet; færdige titler er uændrede, og »Prøv igen« flytter resten, når lageret er tilbage.",
  "move.abandonNotPossible": "Denne handling er allerede stoppet.",
  "move.abandonFailed": "Handlingen kunne ikke opgives.",
  "move.stalledNoRunner": "Ingen udfører",
  "move.stalledGuidance":
    "Ingen udfører arbejder på denne handling. Hvis lageret er tilbage, så tryk på Genoptag. Hvis det ikke kommer tilbage, så tryk på Opgiv for at frigive dens titler og rødder; »Prøv igen« er tilgængelig derefter.",
  "move.planAgainAction": "Planlæg igen",
  "move.planAgainTitleAction": "Planlæg denne titel igen",
  "move.planAgainFailed": "Flyttedialogen kunne ikke åbnes.",
  "move.planAgainCatalogBlocked":
    "Titler udeladt fra »Planlæg igen«, fordi deres katalogopdatering ikke blev færdig, efter at filerne var verificeret: {{count}}. »Prøv igen« gør dem færdige.",
  "move.reason.ownership_conflict":
    "En anden handling ejer stadig nogle af disse titler eller rødder. Vent, til den er færdig (eller annuller den), og prøv derefter igen.",
  "move.reason.storage_error":
    "En fil kunne ikke læses eller skrives. Intet blev fjernet fra kilden. Ret lagerproblemet (ledig plads, tilladelser, monteringen), og prøv igen; filer, der allerede er verificeret, kopieres ikke igen.",
  "move.reason.verification_mismatch":
    "En kopieret fil svarede ikke til kilden. Kilden er urørt, og kopien stoles der ikke på. Prøv igen; hvis den samme fil fejler igen, så kontrollér destinationsdisken.",
  "move.reason.stale_plan":
    "Noget ændrede sig under planen, efter forhåndsvisningen blev lavet. Fuldførte titler er konsistente. Planlæg flytningen igen for at fortsætte med en ny forhåndsvisning.",
  "move.reason.merge_unavailable":
    "Denne titel kan ikke længere flettes ind i sin destination. Ret destinationstitlen (eller fravælg den), og planlæg derefter flytningen igen.",
  "move.reason.catalog_write_failed":
    "Filerne blev kopieret og verificeret, men katalogopdateringen mislykkedes. Intet blev fjernet fra kilden. Prøv igen for at gøre katalogopdateringen færdig; planlæg ikke en ny flytning af denne titel, før det lykkes.",
  "move.reason.source_cleanup_failed":
    "Flytningen blev fuldført, men den gamle kopi kunne ikke fjernes. Prøv igen for at fjerne den, eller bekræft, at titlen afspilles fra sin nye placering, og slet selv den gamle mappe.",
  "move.reason.stranded":
    "Denne handling blev accepteret, men kørte aldrig. Prøv den igen, eller planlæg flytningen igen.",
  "move.reason.canceled":
    "Annulleret ved en titelgrænse. Fuldførte titler er uændrede; prøv igen for at flytte resten.",
  "move.reason.abandoned":
    "Opgivet. Fuldførte titler er uændrede. Prøv igen, når lageret er tilbage.",
  "move.reason.root_unavailable":
    "En rod, som denne handling kræver, er ikke tilgængelig. Genoptag, når den er monteret igen, eller opgiv handlingen for at frigive dens titler.",
  "move.class.ROOT_MOVE": "Flytter til målroden",
  "move.class.CROSS_LIBRARY_TRANSFER": "Overfører til et andet bibliotek",
  "move.class.CATALOG_ONLY": "Kun katalog (ingen filer på disken)",
  "move.class.NO_OP": "Allerede på destinationen",
  "move.class.NEEDS_RESOLUTION": "Kræver en beslutning",
  "move.class.INCOMPATIBLE": "Kan ikke flyttes dertil",
  "move.planKind.MOVE": "Flytninger",
  "move.planKind.RENAME": "Omdøbninger",
  "move.planKind.MERGE": "Fletninger",
  "move.planKind.DEDUP": "Kan flettes med identiske filer",
  "move.planKind.CATALOG_CHANGE": "Katalogændringer",
  "move.planKind.ROLE_CHANGE": "Rolleændringer",
  "move.planKind.NO_OP": "Ingen ændring",
  "move.planKind.BLOCKED": "Blokeret",
  "move.planKind.UNMANAGED_CONTENT": "Ikke-administreret indhold",
  "move.planKind.WARNING": "Advarsler",
  "move.operationState.QUEUED": "I kø",
  "move.operationState.PREPARING": "Forbereder",
  "move.operationState.MOVING": "Flytter",
  "move.operationState.VERIFYING": "Verificerer",
  "move.transferDismiss": "Afvis",
  "move.operationState.RECONCILING": "Afslutter",
  "move.operationState.CLEANING_UP": "Afslutter",
  "move.operationState.COMPLETED": "Fuldført",
  "move.operationState.COMPLETED_WITH_WARNINGS": "Fuldført med advarsler",
  "move.operationState.CANCELED": "Annulleret",
  "move.operationState.FAILED": "Mislykket",
  "move.checkpointState.PENDING": "Venter",
  "move.checkpointState.MOVING": "Flytter",
  "move.checkpointState.VERIFYING": "Verificerer",
  "move.checkpointState.RECONCILING": "Afslutter",
  "move.checkpointState.CLEANING_UP": "Afslutter",
  "move.checkpointState.COMPLETED": "Fuldført",
  "move.checkpointState.COMPLETED_WITH_WARNINGS": "Fuldført med advarsler",
  "move.checkpointState.SKIPPED": "Sprunget over",
  "move.checkpointState.BLOCKED": "Blokeret",
  "move.checkpointState.FAILED": "Mislykket",
  "move.operationType.TITLE_FOLDER_RECOVERY":
    "Gendannelse af titelmappe (originaler bevaret)",
  "move.operationType.FOLDER_REASSIGNMENT": "Omfordeling af mapper",
  "move.operationType.ROOT_MOVE": "Flytning af rod",
  "move.operationType.ROOT_CHANGE": "Ændring af rod",
  "move.operationType.ROOT_CONSOLIDATION": "Sammenlægning af rødder",
  "move.operationType.CROSS_LIBRARY_TRANSFER": "Overførsel mellem biblioteker",
  "move.toastPreparing": "Forbereder…",
  "move.toastTitlesProgress": "{{current}} / {{total}} titler",
  "move.toastDoneSubtitle": "Flytning fuldført · {{count}} titler",
  "move.toastDoneSubtitle.one": "Flytning fuldført · {{count}} titel",
  "move.toastWarningsSubtitle": "Fuldført med advarsler · {{count}} titler",
  "move.toastWarningsSubtitle.one": "Fuldført med advarsler · {{count}} titel",
  "move.toastWarningsChip": "Nogle titler skal ses efter under Aktivitet.",
  "move.toastFailedSubtitle": "Flytning mislykkedes",
  "move.toastCanceledSubtitle": "Flytning annulleret",
  "move.startedHeading": "Flytningen er startet. Følg den under Aktivitet.",
  "move.viewInActivity": "Vis under Aktivitet",
  "rootChange.rowAction": "Skift rod",
  "rootChange.unavailableWhileUnsaved":
    "Gem eller kassér de ventende ændringer af rødder først.",
  "rootChange.dialogTitle": "Skift rod",
  "rootChange.dialogDescription":
    "Alt på {path} flyttes. En handling for hele roden kan ikke efterlade en titel.",
  "rootChange.destinationHeading": "Hvor denne rod skal hen",
  "rootChange.destinationNewPath": "En ny sti",
  "rootChange.destinationNewPathHelp":
    "Roden beholder sin identitet og sine titeltildelinger; kun dens sti ændres.",
  "rootChange.destinationExistingRoot": "En anden rod i dette bibliotek",
  "rootChange.destinationExistingRootHelp":
    "Denne rod lægges sammen med den, du vælger, og dens konfiguration udfases.",
  "rootChange.destinationNoOtherRoots":
    "Dette bibliotek har ingen anden rod at lægge sammen med.",
  "rootChange.destinationPathPlaceholder": "/mnt/new-disk/movies",
  "rootChange.planChanged":
    "Planen er ændret, siden du så forhåndsvisningen. Forhåndsvis igen, før du bekræfter.",
  "rootChange.previewFailed":
    "Forhåndsvisning af denne ændring af rod mislykkedes.",
  "rootChange.previewing": "Læser hele roden.",
  "rootChange.preview": "Forhåndsvis",
  "rootChange.confirm": "Start",
  "rootChange.startFailed": "Denne ændring af rod kunne ikke startes.",
  "rootChange.startedHeading":
    "Ændringen af rod er startet. Følg den under Aktivitet.",
  "rootChange.viewInActivity": "Vis under Aktivitet",
  "rootChange.identityKeepsRoot":
    "Denne rod beholder sin identitet og alle sine {titles} titeltildelinger.",
  "rootChange.identityKeepsDefault": "Den forbliver bibliotekets standardrod.",
  "rootChange.identityLosesDefault":
    "Den er ikke længere bibliotekets standardrod.",
  "rootChange.consolidationStatement":
    "Alle {titles} titler på denne rod flyttes til den rod, du valgte.",
  "rootChange.consolidationRetiresConfiguration":
    "Kilderodens konfiguration udfases, når alt er landet, og al flytning til papirkurven er færdig.",
  "rootChange.defaultTransfers":
    "Målroden bliver bibliotekets standard, så nyt indhold havner dér.",
  "rootChange.defaultStays": "Bibliotekets standardrod ændres ikke.",
  "rootChange.accountingHeading": "Alle titler på denne rod",
  "rootChange.accountingAssigned": "Tildelt",
  "rootChange.accountingRelocating": "Flyttes",
  "rootChange.accountingCatalogOnly": "Kun katalog",
  "rootChange.accountingBlocked": "Blokeret",
  "rootChange.accountingDoesNotClose":
    "Tallene stemmer ikke med totalen. Bekræft ikke denne plan.",
  "rootChange.blockedTitlesHeading":
    "Titler, der ikke kan indgå i denne handling: {count}.",
  "rootChange.blockedTitlesNoExclude":
    "Ret disse, før du starter. En handling for hele roden kan ikke efterlade en titel.",
  "rootChange.groupsHeading": "Hvad denne sammenlægning gør",
  "rootChange.group.movingIntoUnusedFolders": "Ind i ledige mapper",
  "rootChange.group.mergingWithDestinationTitles": "Fletter",
  "rootChange.group.folderNameCollisions": "Mappenavn optaget",
  "rootChange.group.mediaCollisions": "Medienavn optaget",
  "rootChange.group.dedupEligibleFiles": "Kan være identiske",
  "rootChange.group.companionCollisions": "Navn på ledsagefil optaget",
  "rootChange.group.untrackedSourceEntries": "Ikke sporet ved kilden",
  "rootChange.renamedFoldersHeading": "Mapper, der skifter navn",
  "rootChange.renamedFoldersSampled": "Kun de første mapper vises her.",
  "rootChange.contentHeading": "Hvad der ligger på denne rod",
  "rootChange.contentManaged": "Sporede medier",
  "rootChange.contentCompanions": "Ledsagefiler",
  "rootChange.contentUnknown": "Uforklaret",
  "rootChange.contentSampled": "Kun de første poster vises her.",
  "rootChange.unknownContentHelp":
    "{bytes} indhold, som intet sporer. Det flyttes aldrig, slettes aldrig og holder den gamle placering i live.",
  "rootChange.retirementHeading": "Den gamle placering bagefter",
  "rootChange.retirementEmptyDirectoriesOnly":
    "Kun tomme mapper fjernes: {count} i alt.",
  "rootChange.retirementVerificationFirst":
    "Intet ved kilden fjernes, før destinationens kopi er verificeret.",
  "rootChange.retirementRetainedHeading": "Efterlades med deres indhold:",
  "rootChange.retirementBlockedHeading":
    "Den gamle placering bliver, indtil disse er løst:",
  "rootChange.retirementPermitted":
    "Intet forhindrer, at den gamle placering udfases.",
  "rootChange.verificationStatement":
    "Filerne ({files} stk., {bytes}) verificeres fuldt på destinationen, før nogen kilde flyttes til papirkurven.",
  "rootChange.insufficientSpace":
    "Destinationen har ikke de {required}, dette kræver.",
  "rootChange.typedConfirmationPrompt": "Skriv sætningen for at bekræfte",
  "rootChange.reason.root_identity_retained":
    "Roden beholder sin identitet; kun dens sti ændres.",
  "rootChange.reason.catalog_only_root_change":
    "Ingen sporede filer, så dette er en katalogomfordeling.",
  "rootChange.reason.title_blocked_for_root_change":
    "Denne titel kan endnu ikke indgå i ændringen af rod.",
  "rootChange.reason.unknown_root_content":
    "Indhold på roden, som ingen titel står for.",
  "rootChange.reason.source_retirement_blocked":
    "Den gamle placering kan endnu ikke udfases.",
  "rootChange.reason.file_outside_title_folder":
    "En sporet fil, der ligger uden for titlens mappe.",
  "rootChange.reason.hardlinked_source":
    "Kildefilen har andre hårde links, som ikke følger med flytningen.",
  "rootChange.reason.roots_consolidated":
    "Alle titler på denne rod flyttes til målroden.",
  "rootChange.reason.default_root_transferred":
    "Målroden bliver bibliotekets standard.",
  "rootChange.reason.moves_into_unused_folder":
    "Flyttes ind i en mappe, som intet optager.",
  "rootChange.reason.merges_with_destination_title":
    "Flettes med en destinationstitel, den deler identitet med.",
  "rootChange.reason.folder_name_uniqued":
    "Mappenavnet er optaget på destinationen, så denne omdøbes.",
  "rootChange.reason.catalog_only_consolidation":
    "Ingen sporede filer, så dette er en katalogomfordeling.",
  "rootChange.reason.destination_folder_exists":
    "Destinationsmappen findes allerede.",
  "rootChange.retirementBlocker.blocked_titles":
    "Nogle titler kan ikke indgå i handlingen.",
  "rootChange.retirementBlocker.unexplained_source_content":
    "Indhold ved kilden, som intet står for.",
  "rootChange.refusal.root_change_path_not_absolute": "Angiv en absolut sti.",
  "rootChange.refusal.root_change_paths_overlap":
    "Den nye sti ligger inden i den gamle eller omvendt.",
  "rootChange.refusal.root_change_source_root_is_symlink":
    "Denne rod er et symbolsk link. Peg den på den rigtige mappe først.",
  "rootChange.refusal.root_change_source_root_unavailable":
    "Denne rod kan ikke læses lige nu, så dens indhold kan ikke planlægges.",
  "rootChange.refusal.root_change_destination_not_empty":
    "Den nye sti indeholder allerede noget. Vælg en tom eller en ny mappe.",
  "rootChange.refusal.root_change_destination_parent_missing":
    "Den nye stis overordnede mappe findes ikke.",
  "rootChange.refusal.root_change_destination_is_configured_root":
    "Den sti er allerede konfigureret som rod i et andet bibliotek.",
  "rootChange.refusal.root_change_destination_conflicts_with_recycle_bin":
    "Den sti overlapper den brugerdefinerede papirkurv: den må hverken indeholde papirkurven eller ligge inden i den.",
  "rootChange.refusal.root_change_mode_not_supported":
    "En ændring af rod flytter altid filerne; »filerne er der allerede« tilbydes ikke her.",
  "rootChange.refusal.root_consolidation_path_not_absolute":
    "Angiv en absolut sti.",
  "rootChange.refusal.root_consolidation_same_root":
    "En rod kan ikke lægges sammen med sig selv.",
  "rootChange.refusal.root_consolidation_paths_overlap":
    "En af disse rødder ligger inden i den anden.",
  "rootChange.refusal.root_consolidation_source_root_is_symlink":
    "Denne rod er et symbolsk link. Peg den på den rigtige mappe først.",
  "rootChange.refusal.root_consolidation_source_root_unavailable":
    "Denne rod kan ikke læses lige nu, så dens indhold kan ikke planlægges.",
  "rootChange.refusal.root_consolidation_destination_root_unavailable":
    "Målroden kan ikke læses lige nu, så det, den allerede indeholder, kan ikke planlægges imod.",
  "rootChange.refusal.root_consolidation_mode_not_supported":
    "En sammenlægning flytter altid filerne; »filerne er der allerede« tilbydes ikke her.",
  "indexerSearch.queryPlaceholder": "Søg i alle indeksere efter en udgivelse…",
  "indexerSearch.scope.indexers": "Indeksere",
  "indexerSearch.scope.indexersAll": "Alle ({{count}})",
  "indexerSearch.scope.indexersSome": "{{count}} valgt",
  "indexerSearch.scope.indexersAllOption": "Alle indeksere",
  "indexerSearch.scope.categories": "Kategorier",
  "indexerSearch.advanced": "Avanceret",
  "indexerSearch.advanced.minSize": "Min. størrelse",
  "indexerSearch.advanced.maxSize": "Maks. størrelse",
  "indexerSearch.advanced.minSeeders": "Min. seedere",
  "indexerSearch.advanced.maxAge": "Maks. alder",
  "indexerSearch.advanced.limit": "Sidestørrelse hos kilden",
  "indexerSearch.page.next": "Næste side",
  "indexerSearch.page.localSort":
    "Sortering og filtre gælder for denne side. Hver ny side følger serverens rækkefølge med nyeste først.",
  "indexerSearch.page.pending":
    "Nogle indeksere søger stadig. Fortsæt for at se efter flere resultater.",
  "indexerSearch.error.capacity":
    "Søgecachen er fuld. Start en ny søgning, når andre søgninger er færdige.",
  "indexerSearch.error.cursor":
    "En indekser gentog sin sidemarkør og kan ikke fortsætte denne søgning.",
  "indexerSearch.error.offset":
    "Denne fortsættelse af søgningen er ugyldig. Start søgningen igen.",
  "indexerSearch.error.cancelled": "Denne søgning blev annulleret.",
  "indexerSearch.error.expired": "Denne side er udløbet. Start søgningen igen.",
  "indexerSearch.error.limited":
    "Alle valgte indeksere er i pause. Prøv igen senere.",
  "indexerSearch.error.unavailable":
    "Ingen valgt indekser kunne besvare denne søgning.",
  "indexerSearch.unit.gib": "GiB",
  "indexerSearch.unit.days": "dage",
  "indexerSearch.unit.perIndexer": "pr. indekser",
  "indexerSearch.saveSearch": "Gemte",
  "indexerSearch.saveCurrentSearch": "Gem aktuel søgning",
  "indexerSearch.savedSearchesEmpty": "Ingen gemte søgninger endnu.",
  "indexerSearch.health.releases": "{{count}} udgivelser",
  "indexerSearch.health.releases.one": "{{count}} udgivelse",
  "indexerSearch.health.indexers": "{{answered}}/{{total}} indeksere",
  "indexerSearch.health.elapsed": "{{seconds}} s",
  "indexerSearch.health.stillSearching": "{{count}} af {{total}} søger stadig",
  "indexerSearch.health.failed": "mislykkedes",
  "indexerSearch.health.coolingDown": "i pause",
  "indexerSearch.health.partial": "{{count}} · delvis",
  "indexerSearch.health.skipped": "sprunget over",
  "indexerSearch.health.retryFailed": "Prøv mislykkede igen",
  "indexerSearch.skipReason.indexerDisabled": "Indekseren er deaktiveret",
  "indexerSearch.skipReason.temporarilyDisabled": "Midlertidigt deaktiveret",
  "indexerSearch.skipReason.temporarilyDisabledUntil":
    "Midlertidigt deaktiveret indtil {{time}}",
  "indexerSearch.skipReason.backedOff": "Venter efter nylige fejl",
  "indexerSearch.skipReason.backedOffUntil": "Venter indtil {{time}}",
  "indexerSearch.skipReason.noTextSearch": "Understøtter ikke tekstsøgning",
  "indexerSearch.skipReason.queryBudget": "Over sin forespørgselskvote",
  "indexerSearch.skipReason.queryBudgetUntil":
    "Over sin forespørgselskvote indtil {{time}}",
  "indexerSearch.skipReason.queryBudgetRetryAfter":
    "Over sin forespørgselskvote, kan spørges igen om {{seconds}} s",
  "indexerSearch.queryBudget.partlySearched":
    "Delvist søgt: forespørgselskvoten stoppede de resterende anmodninger. Resultater fra de anmodninger, den sendte, beholdes.",
  "indexerSearch.caps.fresh": "Funktioner fra cachelagret øjebliksbillede",
  "indexerSearch.caps.managed": "Funktioner fra administreret indekser",
  "indexerSearch.caps.refreshed": "Funktioner opdateret",
  "indexerSearch.caps.stale": "Bruger tidligere funktioner",
  "indexerSearch.caps.permissive":
    "Funktioner ukendte; forsøger den ønskede søgning",
  "indexerSearch.caps.provider": "Funktioner angivet af udbyderen",
  "indexerSearch.caps.unknown": "Kilde til funktioner ikke tilgængelig",
  "indexerSearch.caps.refreshFailed": "Opdatering af funktioner mislykkedes",
  "indexerSearch.caps.refreshDeferred": "Opdatering af funktioner udskudt",
  "indexerSearch.caps.refreshUnavailable":
    "Opdatering af funktioner ikke tilgængelig",
  "indexerSearch.caps.retryAfter":
    "Udbyderens ventetid før nyt forsøg: {{seconds}} sekunder",
  "indexerSearch.refine.title": "Afgræns",
  "indexerSearch.refine.reset": "Nulstil",
  "indexerSearch.facet.protocol": "Protokol",
  "indexerSearch.facet.resolution": "Opløsning",
  "indexerSearch.facet.source": "Kilde",
  "indexerSearch.facet.videoCodec": "Videocodec",
  "indexerSearch.facet.audioCodec": "Lydcodec",
  "indexerSearch.facet.audioChannels": "Lydkanaler",
  "indexerSearch.facet.audio": "Lyd og HDR",
  "indexerSearch.facet.flags": "Flag",
  "indexerSearch.facet.indexer": "Indekser",
  "indexerSearch.facet.size": "Størrelse",
  "indexerSearch.facet.usenet": "Usenet",
  "indexerSearch.facet.torrent": "Torrent",
  "indexerSearch.facet.atmos": "Atmos",
  "indexerSearch.facet.dolbyVision": "Dolby Vision",
  "indexerSearch.facet.hdr": "HDR",
  "indexerSearch.facet.freeleech": "Freeleech",
  "indexerSearch.facet.uploadFactor": "{{factor}}× upload",
  "indexerSearch.facet.proper": "Proper",
  "indexerSearch.sizeRange": "{{min}} – {{max}} GiB",
  "indexerSearch.results.matched": "{{count}} vist",
  "indexerSearch.sort.label": "Sortér",
  "indexerSearch.column.release": "Udgivelse",
  "indexerSearch.column.indexer": "Indekser",
  "indexerSearch.column.size": "Størrelse",
  "indexerSearch.column.age": "Alder",
  "indexerSearch.column.peers": "Peers/hentninger",
  "indexerSearch.row.select": "Vælg udgivelse",
  "indexerSearch.row.grab": "Hent",
  "indexerSearch.row.download": "Download fil",
  "indexerSearch.download.unavailable":
    "Denne udgivelse er et magnet-link og har ingen fil at downloade",
  "indexerSearch.row.expand": "Vis detaljer",
  "indexerSearch.row.collapse": "Skjul detaljer",
  "indexerSearch.row.grabs": "{{count}} hentninger",
  "indexerSearch.row.grabs.one": "{{count}} hentning",
  "indexerSearch.row.swarm":
    "{{seeders}} seedere · {{leechers}} leechere · {{peers}} peers",
  "indexerSearch.protocol.nzb": "NZB",
  "indexerSearch.protocol.torrent": "Torrent",
  "indexerSearch.protocol.http": "HTTP",
  "indexerSearch.detail.title": "Udgivelsesdetaljer",
  "indexerSearch.detail.publishDate": "Udgivet",
  "indexerSearch.detail.releaseGroup": "Udgivelsesgruppe",
  "indexerSearch.detail.openOnIndexer": "Åbn hos indekseren",
  "indexerSearch.detail.notAvailable": "Ikke oplyst",
  "indexerSearch.detail.leechers": "Leechere",
  "indexerSearch.detail.volumeFactors": "Download-/uploadfaktor",
  "indexerSearch.detail.minimumSeedRatio": "Minimalt seed-forhold",
  "indexerSearch.detail.minimumSeedTime": "Minimal seedtid",
  "indexerSearch.age.hours": "{{count}} t",
  "indexerSearch.age.days": "{{count}} d",
  "indexerSearch.age.months": "{{count}} md.",
  "indexerSearch.age.years": "{{count}} år",
  "indexerSearch.footer.selected": "{{count}} valgt",
  "indexerSearch.footer.grabSelected": "Hent valgte",
  "indexerSearch.footer.downloadSelected": "Download {{count}}",
  "indexerSearch.empty.prompt":
    "Indtast en forespørgsel, og søg i dine indeksere.",
  "indexerSearch.empty.searching": "Søger i indeksere…",
  "indexerSearch.empty.noResults": "Ingen udgivelser matchede.",
  "grabDialog.title.one": "Hent udgivelse",
  "grabDialog.title.many": "Hent {{count}} udgivelser",
  "grabDialog.summary.mix": "BLANDET",
  "grabDialog.summary.mixed": "{{count}} valgte udgivelser",
  "grabDialog.assign.label": "Tildel til titel",
  "grabDialog.assign.placeholder": "Søg i dine bibliotekstitler…",
  "grabDialog.assign.count": "{{shown}} af {{total}} titler",
  "grabDialog.assign.loading": "Søger efter titler…",
  "grabDialog.assign.empty": "Ingen bibliotekstitel matchede.",
  "grabDialog.gap.missing": "{{count}} mangler",
  "grabDialog.gap.complete": "Komplet",
  "grabDialog.gap.wanted": "Ønsket",
  "grabDialog.season": "Sæson",
  "grabDialog.episode": "Afsnit",
  "grabDialog.episodic.help":
    "Lad begge være tomme, så læser Scryer sæson og afsnit fra udgivelsens navn.",
  "grabDialog.episodic.incomplete":
    "Angiv både en sæson og et afsnit, eller lad begge være tomme.",
  "grabDialog.assign.suggested": "Foreslåede titler",
  "grabDialog.routing.loading": "Finder downloadklienter…",
  "grabDialog.routing.single": "1 udgivelse",
  "grabDialog.routing.group": "{{count}} udgivelser",
  "grabDialog.category": "Kategori",
  "grabDialog.category.default": "Klientens standard",
  "grabDialog.footer.partial": "{{count}} indsendt",
  "grabDialog.cta.grab": "Hent",
  "grabDialog.client": "Downloadklient",
  "grabDialog.client.placeholder": "Vælg en downloadklient",
  "grabDialog.client.none": "Ingen downloadklient er aktiveret.",
  "grabDialog.option.replace":
    "Erstat den eksisterende fil med denne udgivelse",
  "grabDialog.option.acknowledge":
    "Jeg forstår, at denne udgivelse er afvist af {{codes}}",
  "grabDialog.conflict": "{{name}} har allerede en download i gang.",
  "grabDialog.status.unlinked": "{{name}} sendt til {{client}}",
  "grabDialog.status.failed": "{{name}}: {{reason}}",
  "grabDialog.error.expired":
    "Den udgivelse er ikke længere i en aktiv søgning. Kør søgningen igen.",
  "grabDialog.error.additionalScope":
    "{{name}} dækker mere end ét afsnit, så den kan ikke sættes i kø som en ekstra fil. Det kan kun en film eller et enkelt afsnit.",
  "settings.titleTags": "Mærker",
  "settings.titleTagsExisting": "Definerede mærker",
  "settings.titleTagsHelp":
    "Mærker, der er defineret her, er de eneste mærker, nogen kan sætte på en titel. Omdøbning af et mærke omskriver alle titler og forsinkelsesprofiler, der har det; sletning af et mærke fjerner det fra alle titler.",
  "settings.titleTagsNone": "Der er endnu ikke defineret nogen mærker.",
  "settings.titleTagsLoadError": "Mærker kunne ikke indlæses.",
  "settings.titleTagLabelLabel": "Navn",
  "settings.titleTagLabelPlaceholder": "keep",
  "settings.titleTagLabelHelp":
    "Gemmes med små bogstaver og uden overflødige mellemrum. Op til 64 tegn.",
  "settings.titleTagDescriptionLabel": "Beskrivelse",
  "settings.titleTagDescriptionPlaceholder":
    "Hvad mærket bruges til (valgfrit)",
  "settings.titleTagTitleCount": "Titler",
  "settings.titleTagCreate": "Definer mærke",
  "settings.titleTagCreateNew": "Definer et nyt mærke",
  "settings.titleTagEdit": "Rediger mærke",
  "settings.titleTagSaved": "Mærke gemt.",
  "settings.titleTagSaveError": "Mærket kunne ikke gemmes.",
  "settings.titleTagDeleteError": "Mærket kunne ikke slettes.",
  "settings.titleTagDeleted": "{{label}} er slettet fra {{count}} titler.",
  "settings.titleTagDeleted.one": "{{label}} er slettet fra {{count}} titel.",
  "settings.titleTagDeleteConfirmTitle": "Slet mærke",
  "settings.titleTagDeleteConfirm":
    "{{label}} er sat på {{count}} titler. Sletning fjerner det fra dem alle og fra alle forsinkelsesprofiler, der filtrerer på det. Regler, der nævner det, holder op med at matche.",
  "settings.titleTagDeleteConfirm.one":
    "{{label}} er sat på {{count}} titel. Sletning fjerner det fra den og fra alle forsinkelsesprofiler, der filtrerer på det. Regler, der nævner det, holder op med at matche.",
  "settings.titleTagLabelRequired": "Angiv et navn til mærket.",
  "settings.titleTagLabelReserved":
    "Navne kan ikke starte med scryer:, som er reserveret til indstillinger, Scryer selv skriver.",
  "settings.titleTagLabelTooLong": "Et navn kan højst være på 64 tegn.",
  "settings.titleTagLabelInvalid": "Et navn kan ikke indeholde kontroltegn.",
  "settings.titleTagRenameSummary":
    "Omdøbt til {{label}}. Omskrevet – titler: {{titles}}, seriefilm: {{seriesMovies}}, forsinkelsesprofiler: {{delayProfiles}}.",
  "settings.titleTagRenameWarning":
    "Regelkilder omskrives aldrig, så {{count}} regelhenvisninger nævner stadig det gamle navn {{label}} og holder op med at matche: {{references}}.",
  "settings.titleTagRenameWarning.one":
    "Regelkilder omskrives aldrig, så {{count}} regelhenvisning nævner stadig det gamle navn {{label}} og holder op med at matche: {{references}}.",
  "settings.titleTagReferenceLifecycleRuleSets":
    "{{count}} sæt af livscyklusregler",
  "settings.titleTagReferenceReleaseRuleSets":
    "{{count}} sæt af udgivelsesregler",
  "settings.titleTagReferenceManagedTagFilters":
    "{{count}} administrerede mærkefiltre",
  "settings.titleTagReferenceManagedTagFilters.one":
    "{{count}} administreret mærkefilter",
  "settings.titleTagReferenceRequestRuleSets":
    "{{count}} sæt af anmodningsregler",
  "title.tagsLabel": "Mærker",
  "title.tagsNone": "Ingen mærker",
  "title.tagsAdd": "Tilføj et mærke…",
  "title.tagsRemove": "Fjern {{label}}",
  "title.tagsEmptyRegistry":
    "Der er endnu ikke defineret nogen mærker. En administrator definerer dem under Indstillinger > Mærker.",
  "title.bulkAddTags": "Tilføj mærker",
  "title.bulkAddedQualityProfiles": "Tilføjede kvalitetsprofiler",
  "title.bulkQualityProfileSkipped":
    "{{count}} titler blev ikke ændret: {{reason}}",
  "title.bulkQualityProfileSkipped.one":
    "{{count}} titel blev ikke ændret: {{reason}}",
  "title.bulkQualityProfileSkippedOther": "Ændringen gælder ikke for dem.",
  "title.bulkRemoveTags": "Fjern mærker",
  "title.catalogFilters.themes": "Temaer",
  "title.catalogFilters.selectThemes": "Vælg temaer…",
  "title.catalogFilters.userTags": "Mærker",
  "title.catalogFilters.selectUserTags": "Vælg mærker…",
  "title.catalogFilters.incompleteFiles": "Mangler eller delvis",
  "title.catalogFilters.onDiskFiles": "Komplet eller kræver opmærksomhed",
  "title.catalogFilters.presenceMissing": "Mangler",
  "title.catalogFilters.presenceMissingHint": "Intet på disken overhovedet.",
  "title.catalogFilters.presencePartial": "Delvis",
  "title.catalogFilters.presencePartialHint":
    "Nogle filer på disken og nogle overvågede afsnit, der er sendt uden en fil. Film har kun én fil, så de er aldrig delvise.",
  "title.catalogFilters.presenceComplete": "Komplet",
  "title.catalogFilters.presenceCompleteHint":
    "Alt overvåget er på disken: alle overvågede afsnit, der er sendt, har en fil, eller filmens egen fil er til stede.",
  "title.catalogFilters.needsAttention": "Kræver opmærksomhed",
  "title.catalogFilters.needsAttentionHint":
    "Har en fil, hvis scanning mislykkedes, eller som kræver gennemgang, så noget skal ses efter, før den kan bruges.",
  "settings.titleTagSeriesMovieCount": "Seriefilm",
  "settings.lifecycleActionAddTags": "Tilføj mærker",
  "settings.lifecycleActionRemoveTags": "Fjern mærker",
  "settings.lifecycleTemplateTaggedForRemovalTitle": "Mærket til fjernelse",
  "settings.lifecycleTemplateTaggedForRemovalDescription":
    "Advarsel: denne skabelon sletter titlen og dens filer. Den matcher alt, der har mærket »remove«, efter en uges henstand, så det at mærke en titel manuelt er hele udløseren, og fjernes mærket inden for ugen, aflyses sletningen. Definer »remove« under Indstillinger > Mærker først.",
  "settings.lifecycleTemplateFlagForReviewTitle": "Markér til gennemgang",
  "settings.lifecycleTemplateFlagForReviewDescription":
    "Tilføjer mærket needs-review til alt, der blev importeret for mere end et år siden, så en person kan beslutte, hvad der skal ske med det. Intet slettes.",
  "mediaFile.allInfo": "Info",
  "mediaFile.noAnalysis":
    "Der er endnu ikke registreret nogen indbygget analyse af denne fil.",
  "mediaInfo.sectionFile": "Fil",
  "mediaInfo.sectionVideo": "Video",
  "mediaInfo.sectionAudio": "Lydspor",
  "mediaInfo.sectionSubtitles": "Undertekstspor",
  "mediaInfo.sectionCaptions": "Tekstningstjenester",
  "mediaInfo.sectionRelease": "Udgivelse",
  "mediaInfo.sectionChapters": "Kapitler",
  "mediaInfo.sectionAttachments": "Vedhæftninger",
  "mediaInfo.path": "Sti",
  "mediaInfo.size": "Størrelse",
  "mediaInfo.container": "Container",
  "mediaInfo.duration": "Varighed",
  "mediaInfo.chapterCount": "Kapitler",
  "mediaInfo.scanStatus": "Scanningsstatus",
  "mediaInfo.role": "Rolle",
  "mediaInfo.added": "Tilføjet",
  "mediaInfo.originalPath": "Oprindelig sti",
  "mediaInfo.releaseHash": "Udgivelseshash",
  "mediaInfo.resolution": "Opløsning",
  "mediaInfo.videoCodec": "Codec",
  "mediaInfo.profile": "Profil",
  "mediaInfo.bitDepth": "Bitdybde",
  "mediaInfo.hdr": "HDR",
  "mediaInfo.threeD": "3D",
  "mediaInfo.frameRate": "Billedhastighed",
  "mediaInfo.videoBitrate": "Videobitrate",
  "mediaInfo.pixelFormat": "Pixelformat",
  "mediaInfo.fieldOrder": "Feltrækkefølge",
  "mediaInfo.aspectRatio": "Billedformat",
  "mediaInfo.rotation": "Rotation",
  "mediaInfo.color": "Farveprimærer / overførsel / matrix",
  "mediaInfo.contentLight": "Indholdslys MaxCLL / MaxFALL",
  "mediaInfo.masteringDisplay": "Luminans for mastering-skærm",
  "mediaInfo.dolbyVision": "Dolby Vision-profil",
  "mediaInfo.sceneName": "Scenenavn",
  "mediaInfo.releaseGroup": "Udgivelsesgruppe",
  "mediaInfo.sourceType": "Kilde",
  "mediaInfo.parsedResolution": "Fortolket opløsning",
  "mediaInfo.parsedVideoCodec": "Fortolket videocodec",
  "mediaInfo.parsedAudioCodec": "Fortolket lydcodec",
  "mediaInfo.edition": "Udgave",
  "mediaInfo.indexer": "Indekser",
  "mediaInfo.grabbedTitle": "Hentet udgivelse",
  "mediaInfo.grabbedAt": "Hentet",
  "mediaInfo.acquisitionScore": "Anskaffelsesscore",
  "mediaInfo.sectionReleaseListing": "Udgivelsesoplysninger",
  "mediaInfo.listingPublishedAt": "Udgivet",
  "mediaInfo.listingAgeAtGrab": "Alder ved hentning",
  "mediaInfo.listingAgeDay": "{{count}} dag",
  "mediaInfo.listingAgeDays": "{{count}} dage",
  "mediaInfo.listingThumbsUp": "Stemmer for",
  "mediaInfo.listingThumbsDown": "Stemmer imod",
  "mediaInfo.listingPasswordProtected": "Adgangskodebeskyttet",
  "mediaInfo.listingIndexerLanguages": "Indekserens sprog",
  "mediaInfo.listingCapturedAt": "Registreret",
  "mediaInfo.colIndex": "#",
  "mediaInfo.colLanguage": "Sprog",
  "mediaInfo.colCodec": "Codec",
  "mediaInfo.colProfile": "Profil",
  "mediaInfo.colChannels": "Kanaler",
  "mediaInfo.colBitrate": "Bitrate",
  "mediaInfo.colSampleRate": "Samplingsfrekvens",
  "mediaInfo.colSampleDepth": "Samplingsdybde",
  "mediaInfo.colRoles": "Roller",
  "mediaInfo.colName": "Navn",
  "mediaInfo.inferredLanguageFootnote":
    "Udledt af sporets navn, fordi sporet ikke har et sprogfelt.",
  "mediaInfo.colForced": "Tvunget",
  "mediaInfo.colDefault": "Standard",
  "mediaInfo.colStart": "Start",
  "mediaInfo.colEnd": "Slut",
  "mediaInfo.colTitle": "Titel",
  "mediaInfo.colType": "Type",
  "mediaInfo.colSize": "Størrelse",
  "mediaInfo.roleDefault": "Standard",
  "mediaInfo.roleForced": "Tvunget",
  "mediaInfo.roleOriginal": "Original",
  "nav.lists": "Lister",
  "lists.commandDescription":
    "Følg offentlige lister og hitlister, og tilføj deres titler automatisk.",
  "lists.tab.public": "Offentlige lister",
  "lists.tab.exclusions": "Undtagelser",
  "lists.exclusions.commandDescription": "Titler, som ingen liste må tilføje.",
  "lists.action.retry": "Prøv igen",
  "lists.action.syncAll": "Synkroniser alle",
  "lists.action.syncNow": "Synkroniser nu",
  "lists.action.unfollow": "Stop med at følge",
  "lists.url.label": "Følg en liste via URL",
  "lists.url.placeholder": "Indsæt en URL til en liste eller hitliste",
  "lists.url.submit": "Kontrollér liste",
  "lists.url.help": "Indsæt adressen på en liste fra en understøttet udbyder.",
  "lists.url.recognized": "{{provider}} · {{list}}",
  "lists.url.unrecognized":
    "Denne adresse er ikke en liste, Scryer kan følge. Se udbyderkataloget nedenfor for understøttede lister.",
  "lists.followed.heading": "Fulgte lister",
  "lists.followed.empty": "Der følges endnu ingen offentlige lister.",
  "lists.followed.emptyManager":
    "Ingen offentlige lister endnu. Indsæt en liste-URL ovenfor, eller vælg en fra kataloget nedenfor.",
  "lists.table.list": "Liste",
  "lists.table.coverage": "Dækning",
  "lists.table.mode": "Tilstand",
  "lists.table.lastSync": "Seneste synkronisering",
  "lists.table.neverSynced": "Ikke synkroniseret endnu",
  "lists.catalog.heading": "Gennemse lister",
  "lists.catalog.providers": "Listeudbydere",
  "lists.catalog.empty": "Der er ikke installeret nogen listeudbydere.",
  "lists.catalog.follow": "Følg",
  "lists.catalog.followed": "Følges",
  "lists.catalog.every": "Synkroniserer hver {{interval}}",
  "lists.catalog.auth.memberAccount": "Medlemskonto",
  "lists.catalog.auth.serverKey": "Server-API-nøgle",
  "lists.interval.minutes": "{{count}} min",
  "lists.interval.hours": "{{count}} t",
  "lists.interval.days": "{{count}} d",
  "lists.kind.movie": "Film",
  "lists.kind.series": "Serier",
  "lists.kind.anime": "Anime",
  "lists.mode.add": "Tilføj",
  "lists.mode.hold": "Tilbagehold til godkendelse",
  "lists.mode.request": "Anmod",
  "lists.mode.discover": "Vis kun i Opdag",
  "lists.modeHelp.add":
    "Tilføjer nye titler med den overvågning, der er valgt for hver slags. Overvågede titler søges efter; ikke-overvågede gør ikke.",
  "lists.modeHelp.hold":
    "Opretter en ventende anmodning for hver ny titel, så nogen kan godkende den.",
  "lists.modeHelp.request": "Anmoder om nye titler for et medlem.",
  "lists.modeHelp.discover":
    "Registrerer listens titler uden at tilføje noget.",
  "lists.mode.discoverUnavailable": "Tilgængelig, når lister vises i Opdag.",
  "lists.onLeave.keep": "Behold titlen",
  "lists.onLeave.log": "Log det",
  "lists.onLeave.unmonitor": "Stop overvågning af titlen",
  "lists.onLeave.tag": "Sæt mærke på titlen",
  "lists.syncState.ok": "Synkroniseret",
  "lists.syncState.new": "Ikke synkroniseret endnu",
  "lists.syncState.waiting": "Venter på synkronisering",
  "lists.syncState.fail": "Synkronisering mislykkedes",
  "lists.syncState.off": "På pause",
  "lists.membershipState.inLibrary": "I biblioteket",
  "lists.membershipState.added": "Tilføjet",
  "lists.membershipState.requested": "Anmodet",
  "lists.membershipState.held": "Tilbageholdt til godkendelse",
  "lists.membershipState.rejected": "Afslået",
  "lists.membershipState.filtered": "Filtreret",
  "lists.membershipState.excluded": "Udeladt",
  "lists.membershipState.unresolved": "Kunne ikke matches",
  "lists.membershipState.blockedPermission": "Ikke tilladt",
  "lists.membershipState.discover": "Kun Opdag",
  "lists.membershipState.pending": "Venter",
  "lists.reason.mediaTypeNotIncluded":
    "Denne liste er ikke sat til at beholde denne slags titler.",
  "lists.reason.noRoute":
    "Der er ikke valgt noget bibliotek til denne slags titler.",
  "lists.reason.duplicateTarget":
    "En anden post på denne liste er den samme titel.",
  "lists.reason.specials": "Specialafsnit beholdes ikke fra denne liste.",
  "lists.reason.filler": "Udeladt af indstillingen for fyldafsnit.",
  "lists.reason.recap": "Udeladt af indstillingen for resuméafsnit.",
  "lists.reason.rating": "Vurderingen er under minimum.",
  "lists.reason.missingRating":
    "Den har ingen vurdering at sammenligne med minimum.",
  "lists.reason.genre":
    "Den har en genre eller et tema, som denne liste udelader.",
  "lists.reason.missingGenre":
    "Dens genrer kendes endnu ikke, så genrefilteret kan ikke lade den passere.",
  "lists.reason.adult": "Det er en voksentitel, som denne liste udelader.",
  "lists.reason.missingAdult":
    "Det vides endnu ikke, om det er en voksentitel, så voksenfilteret kan ikke lade den passere.",
  "lists.reason.releaseYear": "Udgivelsesåret ligger uden for intervallet.",
  "lists.reason.missingReleaseYear": "Udgivelsesåret kendes ikke.",
  "lists.reason.format": "Formatet er ikke et, denne liste beholder.",
  "lists.reason.language": "Originalsproget er ikke et, denne liste beholder.",
  "lists.reason.missingLanguage": "Originalsproget kendes ikke.",
  "lists.reason.streamingService":
    "Den findes på en af dine streamingtjenester.",
  "lists.reason.unreleased": "Den er endnu ikke udgivet.",
  "lists.reason.missingReleaseDate": "Udgivelsesdatoen kendes ikke.",
  "lists.reason.directorCredit": "Det er ikke en instruktørkreditering.",
  "lists.reason.sequelWithoutBase":
    "Det er en efterfølger til en titel, der ikke er i biblioteket.",
  "lists.reason.ambiguousSeriesMovie":
    "Den kan være mere end én film i en serie, så den blev ikke matchet.",
  "lists.reason.notPermitted":
    "Listens ejer har ikke tilladelse til at tilføje eller anmode om den.",
  "lists.reason.refused": "Tilføjelsen blev afvist.",
  "lists.reason.notFound": "Den kunne ikke findes, da den blev tilføjet.",
  "lists.reason.actionFailed":
    "Tilføjelsen mislykkedes. Næste synkronisering prøver igen.",
  "lists.reason.requestRejected": "Anmodningen om den blev afslået.",
  "lists.runOutcome.succeeded": "Lykkedes",
  "lists.runOutcome.failed": "Mislykkedes",
  "lists.runOutcome.skipped": "Sprunget over",
  "lists.counts.inLibrary": "I biblioteket",
  "lists.counts.added": "Tilføjet",
  "lists.counts.requested": "Anmodet",
  "lists.counts.held": "Tilbageholdt",
  "lists.counts.filtered": "Filtreret",
  "lists.counts.excluded": "Udeladt",
  "lists.counts.unresolved": "Kunne ikke matches",
  "lists.counts.empty": "Intet synkroniseret endnu",
  "lists.follow.title": "Følg liste",
  "lists.follow.editTitle": "Rediger liste",
  "lists.follow.submit": "Følg liste",
  "lists.follow.sourceHeading": "Listedetaljer",
  "lists.follow.order": "Listerækkefølge",
  "lists.follow.orderHint": "Titler læses fra listen i denne rækkefølge.",
  "lists.follow.orderUnset": "Standardrækkefølge",
  "lists.follow.order.rank": "Listens egen rangering",
  "lists.follow.order.added": "Tilføjelsesdato",
  "lists.follow.order.released": "Udgivelsesdato",
  "lists.follow.name": "Navn",
  "lists.follow.kinds": "Medtag",
  "lists.follow.modeHeading": "Når en ny titel dukker op",
  "lists.follow.routesHeading": "Hvor titler havner",
  "lists.follow.filtersHeading": "Filtre",
  "lists.follow.syncHeading": "Synkronisering",
  "lists.follow.maxPerSync": "Højst antal titler pr. synkronisering",
  "lists.follow.maxPerSyncPlaceholder": "Ingen grænse",
  "lists.follow.onLeave": "Når en titel forlader listen",
  "lists.follow.problem.name": "Giv listen et navn.",
  "lists.follow.problem.kinds": "Medtag mindst én slags titel.",
  "lists.follow.problem.mode": "Vælg, hvad der sker med nye titler.",
  "lists.follow.problem.route": "Vælg et bibliotek for hver medtaget slags.",
  "lists.follow.problem.maxPerSync": "Grænsen skal være mindst 1.",
  "lists.follow.problem.params": "Udfyld de påkrævede listedetaljer.",
  "lists.route.heading": "{{kind}}",
  "lists.route.noLibrary":
    "Du administrerer ikke et bibliotek til denne slags titler.",
  "lists.filter.rating": "Minimumsvurdering",
  "lists.filter.ratings": "Vurderinger",
  "lists.filter.all": "Alle",
  "lists.filter.any": "Mindst én",
  "lists.filter.match": "Match minimumsvurderinger",
  "lists.filter.canonical": "Udeladte genrer/temaer",
  "lists.filter.searchCanonical": "Søg i genrer og temaer…",
  "lists.filter.vocabularyError":
    "Kanoniske genrer og temaer er ikke tilgængelige.",
  "lists.filter.retry": "Prøv igen",
  "lists.filter.unavailable": "Ikke tilgængelig: {{label}}",
  "lists.filter.unresolved": "Skal rettes: {{label}}",
  "lists.filter.excludeAdult": "Udelad voksentitler",
  "lists.filter.excludeAdultHelp":
    "Udelader titler markeret som voksenindhold. En titel, hvis detaljer endnu ikke kendes, udelades, indtil de kendes.",
  "title.tagsCreateSelect": "Opret »{{label}}«, og vælg det",
  "title.tagsSearch": "Søg efter eller opret et mærke…",
  "lists.filter.ratingScale": "Vurderingskilde",
  "lists.filter.ratingPlaceholder": "Alle",
  "lists.filter.scale.tmdb": "TMDB",
  "lists.filter.scale.imdb": "IMDb",
  "lists.filter.releaseYear": "Udgivelsesår",
  "lists.filter.yearFrom": "Fra",
  "lists.filter.yearTo": "Til",
  "lists.filter.excludeGenres": "Spring genrer over",
  "lists.filter.excludeGenresPlaceholder": "horror, documentary",
  "lists.filter.languages": "Originalsprog",
  "lists.filter.languagesPlaceholder": "en, ja",
  "lists.filter.releasedOnly": "Kun udgivne titler",
  "lists.filter.releasedOnlyHelp":
    "Spring titler over, der endnu ikke er udgivet. De kontrolleres igen ved hver synkronisering.",
  "lists.preview.heading": "Forhåndsvisning",
  "lists.preview.nextSyncHeading": "Næste synkronisering ville tilføje",
  "lists.preview.run": "Forhåndsvis",
  "lists.preview.failed": "Kunne ikke forhåndsvise denne liste.",
  "lists.preview.total": "På listen",
  "lists.preview.inLibrary": "I biblioteket",
  "lists.preview.wouldAdd": "Ville tilføje",
  "lists.preview.filtered": "Filtreret",
  "lists.preview.excluded": "Udeladt",
  "lists.preview.unresolved": "Intet match",
  "lists.preview.unresolvedHelp":
    "{{count}} titler kunne endnu ikke matches. De forsøges igen ved hver synkronisering.",
  "lists.preview.unresolvedHelp.one":
    "{{count}} titel kunne endnu ikke matches. Den forsøges igen ved hver synkronisering.",
  "lists.preview.wouldAddHeading": "Titler, næste synkronisering ville tilføje",
  "lists.preview.nothingToAdd": "Intet nyt at tilføje lige nu.",
  "lists.detail.coverage": "Dækning",
  "lists.detail.settings": "Indstillinger",
  "lists.plexCollection.heading": "Plex-samling",
  "lists.plexCollection.toggle": "Vis denne liste i Plex som en samling",
  "lists.plexCollection.help":
    "Samlingen er opkaldt efter listen. Titler kommer med i den, mens de er på listen, og forlader den, når de falder af. Samlinger, du selv har lavet i Plex, ændres aldrig.",
  "lists.plexCollection.status":
    "Plex-elementer i samlingen: {{pushed}} (fra titler på listen: {{titles}}).",
  "lists.plexCollection.failed":
    "{{count}} elementer kunne ikke opdateres: {{error}}",
  "lists.plexCollection.failed.one":
    "{{count}} element kunne ikke opdateres: {{error}}",
  "lists.plexCollection.syncNow": "Synkroniser Plex-samlinger nu",
  "lists.plexCollection.syncQueued":
    "Synkronisering af Plex-samlinger startet.",
  "lists.plexCollection.saveFailed":
    "Kunne ikke ændre indstillingen for Plex-samlingen.",
  "lists.plexCollection.syncFailed":
    "Kunne ikke starte en synkronisering af Plex-samlinger.",
  "lists.plexCollection.sortTitle": "Sorteres i Plex som {{sortTitle}}",
  "lists.plexCollection.order": "Samlingsrækkefølge",
  "lists.plexCollection.orderTitle": "Rækkefølge for Plex-samlinger",
  "lists.plexCollection.orderHelp":
    "Hver udbyder har en blok af numre fra !1000_ til !9000_, og dens lister sorteres inden for den. Flytning af en liste holder den i udbyderens blok; flytning af en udbyder flytter hele dens blok. Ændringer foretaget i Plex erstattes, næste gang rækkefølgen ændres her.",
  "lists.plexCollection.orderEmpty":
    "Der vises endnu ingen lister i Plex som samlinger.",
  "lists.plexCollection.moveUp": "Flyt op",
  "lists.plexCollection.moveDown": "Flyt ned",
  "lists.plexCollection.moveFailed": "Kunne ikke ændre samlingsrækkefølgen.",
  "settings.collectionPosters.title": "Samlingsplakater",
  "settings.collectionPosters.list": "Liste",
  "settings.collectionPosters.poster": "Plakat",
  "settings.collectionPosters.on": "Til",
  "settings.collectionPosters.off": "Fra",
  "settings.collectionPosters.help":
    "Plakater, som Scryer tegner til de lister, der vises i Plex som samlinger: udbyderens logo på en farve efter eget valg med listens navn eller en kortere tekst. Scryer uploader kun en plakat igen, når du ændrer dens design her; en plakat, der er ændret i Plex, lades i fred indtil da.",
  "settings.collectionPosters.empty":
    "Der vises endnu ingen lister i Plex som samlinger. Slå en til fra dens liste på siden Lister.",
  "settings.collectionPosters.enabled": "Tegn denne samlings plakat",
  "settings.collectionPosters.background": "Baggrund",
  "settings.collectionPosters.label": "Tekst",
  "settings.collectionPosters.labelHelp":
    "Lad være tom for at vise listens navn.",
  "settings.collectionPosters.logoSource": "Logo",
  "settings.collectionPosters.logoSource.provider": "Udbyderens logo",
  "settings.collectionPosters.logoSource.custom": "Mit billede",
  "settings.collectionPosters.logoSource.none": "Intet",
  "settings.collectionPosters.logoUpload": "Upload billede",
  "settings.collectionPosters.logoReplace": "Erstat billede",
  "settings.collectionPosters.logoHelp":
    "PNG, JPEG eller WebP op til 2 MB, skaleret til at passe over teksten. En gennemsigtig baggrund ser bedst ud.",
  "settings.collectionPosters.logoMissing":
    "Der er endnu ikke uploadet noget billede: PNG, JPEG eller WebP op til 2 MB. Indtil da tegnes der intet logo.",
  "settings.collectionPosters.logoTooLarge": "Det billede er over 2 MB.",
  "settings.collectionPosters.logoUploaded":
    "Billede uploadet; gem plakaten for at bruge det.",
  "settings.collectionPosters.logoUploadFailed": "Kunne ikke uploade billedet.",
  "settings.collectionPosters.noLogo":
    "Scryer har intet logo for denne udbyder.",
  "settings.collectionPosters.resetColour": "Udbyderens farve",
  "settings.collectionPosters.save": "Gem plakat",
  "settings.collectionPosters.saved":
    "Plakat gemt; den når Plex ved næste samlingssynkronisering.",
  "settings.collectionPosters.saveFailed": "Kunne ikke gemme plakaten.",
  "settings.collectionPosters.previewAlt":
    "Forhåndsvisning af plakat for {{name}}",
  "lists.detail.interval": "Tidsplan",
  "lists.detail.nextSync": "Næste synkronisering",
  "lists.detail.noCap": "Ingen grænse",
  "lists.detail.openAtProvider": "Åbn hos udbyderen",
  "lists.detail.pausedUntil":
    "Udbyderen bad Scryer om at sætte farten ned. Synkroniseringen genoptages efter {{time}}.",
  "lists.detail.titles": "Titler ({{count}})",
  "lists.detail.title": "Titel",
  "lists.detail.state": "Tilstand",
  "lists.detail.noTitles": "Der er endnu ikke registreret nogen titler.",
  "lists.detail.sourceRank": "Kilderang",
  "lists.detail.pageRange": "Poster {{from}}–{{to}} af {{total}}",
  "lists.detail.previousPage": "Forrige",
  "lists.detail.nextPage": "Næste",
  "lists.detail.history": "Synkroniseringshistorik",
  "lists.detail.noRuns": "Ingen synkroniseringer endnu.",
  "lists.detail.olderRuns": "Vis ældre synkroniseringer",
  "lists.detail.runCounts":
    "{{total}} på listen · {{added}} tilføjet · {{held}} tilbageholdt",
  "lists.unfollow.title": "Stop med at følge {{name}}?",
  "lists.unfollow.description":
    "Scryer holder op med at synkronisere denne liste. Titler bliver i dit bibliotek, og ventende anmodninger bliver under Anmodninger.",
  "lists.status.followed": "Følger {{name}}.",
  "lists.status.updated": "{{name}} gemt.",
  "lists.status.unfollowed": "Følger ikke længere {{name}}.",
  "lists.status.syncQueued": "Synkroniserer {{name}}.",
  "lists.status.syncAllQueued": "Synkroniserer alle lister.",
  "lists.refusal.alreadyFollowed": "Denne liste følges allerede.",
  "lists.refusal.sourceRequired":
    "Vælg en udbyder og en liste, eller indsæt et link.",
  "lists.refusal.linkNotRecognized":
    "Det link er ikke en liste, Scryer kan følge.",
  "lists.refusal.providerNotInstalled": "Den listeudbyder er ikke installeret.",
  "lists.refusal.providerUnavailable":
    "Den listeudbyder er ikke tilgængelig lige nu.",
  "lists.refusal.sourceNotOffered": "Den udbyder tilbyder ikke denne liste.",
  "lists.refusal.chartUnavailable": "Den hitliste er ikke længere tilgængelig.",
  "lists.refusal.memberAccountOnly":
    "Den liste kræver et medlems egen konto og kan ikke følges for alle.",
  "lists.refusal.modeNotAllowed":
    "Den handling er ikke tilgængelig for denne slags liste.",
  "lists.refusal.kindsRequired": "Vælg mindst én slags titel.",
  "lists.refusal.routeLibraryRequired":
    "Vælg et bibliotek for hver slags titel.",
  "lists.refusal.routeLibraryNotFound":
    "Et valgt bibliotek findes ikke længere.",
  "lists.refusal.routeAudioLanguageUnknown":
    "En rutes lydsprog er ikke et, Scryer genkender.",
  "lists.refusal.syncCapInvalid":
    "Højst antal titler pr. synkronisering skal være mindst 1.",
  "lists.refusal.disabled":
    "Denne liste er slået fra. Slå den til for at synkronisere den.",
  "lists.refusal.exclusionIdsRequired": "En undtagelse kræver mindst ét id.",
  "lists.refusal.exclusionTitleRequired": "En undtagelse kræver en titel.",
  "lists.refusal.accountRequired": "Vælg en tilsluttet konto.",
  "lists.refusal.accountReconnectRequired":
    "Tilslut denne konto igen for at blive ved med at bruge den.",
  "lists.refusal.accountProviderMismatch":
    "Den konto tilhører en anden udbyder.",
  "lists.refusal.accountIdentityMissing":
    "Udbyderen oplyste ikke, hvis konto dette er. Tilslut igen.",
  "lists.refusal.accountIdentityUnverified":
    "Kontoen kunne ikke verificeres. Tilslut den igen.",
  "lists.refusal.accountLinkingUnsupported":
    "Denne udbyder understøtter ikke tilslutning af en konto.",
  "lists.refusal.accountLinkOriginInvalid":
    "Kontotilknytning kan ikke starte fra denne adresse.",
  "lists.refusal.accountLinksTooMany":
    "For mange kontotilslutninger venter på at blive gjort færdige. Gør en færdig, eller vent på, at den udløber, og tilslut derefter igen.",
  "lists.refusal.accountLinkResultInvalid":
    "Udbyderens svar kunne ikke bruges. Start tilslutningen igen.",
  "lists.refusal.accountLinkIssuerInvalid":
    "Svaret kom ikke fra udbyderen. Start tilslutningen igen.",
  "lists.refusal.accountKeyUnsupported":
    "Denne udbyders konti tilsluttes ikke med en nøgle.",
  "lists.refusal.accountKeyRequired":
    "Denne udbyder tilsluttes med din egen nøgle, og det installerede udbyderplugin beder ikke om en. En administrator skal opdatere pluginnet.",
  "lists.refusal.accountKeyInvalid":
    "Det ligner ikke en nøgle. Indsæt den som én linje uden mellemrum.",
  "lists.refusal.accountKeyRejected":
    "Udbyderen accepterede ikke den nøgle. Kontrollér, at du har kopieret hele nøglen, og prøv igen.",
  "lists.refusal.accountAuthUnavailable":
    "Kontotilslutninger er ikke tilgængelige på denne server.",
  "lists.refusal.accountAuthAccessDenied":
    "Udbyderen gav ikke adgang. Tilslut igen, og godkend anmodningen.",
  "lists.refusal.accountAuthAuthorizationFailed":
    "Udbyderen accepterede ikke godkendelsen. Start tilslutningen igen.",
  "lists.refusal.accountAuthBusy":
    "Scryer håndterer for mange kontotilslutninger lige nu. Prøv igen om et øjeblik.",
  "lists.refusal.accountAuthInstanceUnrecognized":
    "Scryers login-tjeneste kunne ikke bekræfte denne server. Prøv igen om et par minutter. Hvis det bliver ved, bør en administrator kontrollere, at serverens ur går rigtigt, og at den kan nå internettet.",
  "lists.refusal.accountAuthInvalidProviderApp":
    "Denne servers egen app hos udbyderen har en callback-adresse, der ikke svarer til den adresse, Scryer åbnes på. En administrator skal rette den i udbyderens indstillinger.",
  "lists.refusal.accountAuthInvalidProviderResponse":
    "Udbyderens svar kunne ikke bruges. Start tilslutningen igen.",
  "lists.refusal.accountAuthInvalidRequest":
    "Tilslutningsanmodningen kunne ikke bruges. Start tilslutningen igen.",
  "lists.refusal.accountAuthProviderNotConfigured":
    "Denne udbyder er endnu ikke sat op til kontotilslutninger. En administrator skal gøre opsætningen af udbyderen færdig.",
  "lists.refusal.accountAuthProviderRejected":
    "Udbyderen afviste tilslutningen. Start tilslutningen igen.",
  "lists.refusal.accountAuthProviderUnavailable":
    "Udbyderen svarer ikke lige nu. Prøv igen senere.",
  "lists.refusal.accountAuthRateLimited":
    "Udbyderen bad Scryer om at sætte farten ned. Vent et minut, og prøv igen.",
  "lists.refusal.accountAuthReconnectRequired":
    "Udbyderen accepterer ikke længere dette login. Start tilslutningen igen.",
  "lists.refusal.accountAuthRelayUnavailable":
    "Scryers login-tjeneste svarer ikke lige nu. Prøv igen senere.",
  "lists.refusal.accountAuthTransportUnavailable":
    "Denne server kunne ikke nå udbyderen. Kontrollér dens internetforbindelse, og prøv igen.",
  "lists.refusal.accountAuthUnsupported":
    "Denne udbyders konti kan ikke tilsluttes på denne måde.",
  "lists.refusal.accountAuthUnsupportedProviderApp":
    "Denne udbyder tager ikke imod en app af din egen. En administrator skal fjerne den fra udbyderens indstillinger.",
  "lists.refusal.providerAppUnsupported":
    "Denne udbyder tager ikke imod en app af din egen.",
  "lists.refusal.providerAppRedirectInvalid":
    "Omdirigerings-URI'en er ikke en gyldig URL.",
  "lists.refusal.providerAppIncomplete":
    "En udbyderapp kræver et klient-id, en hemmelighed, hvor udbyderen kræver en, og en gyldig callback-URI til konti.",
  "lists.exclusions.addHeading": "Udelad en titel",
  "lists.exclusions.titleLabel": "Titel",
  "lists.exclusions.titlePlaceholder": "Søg efter en titel",
  "lists.exclusions.yearLabel": "År",
  "lists.exclusions.kindLabel": "Slags",
  "lists.exclusions.idsLabel": "Eksterne id'er",
  "lists.exclusions.idsHelp": "Adskil med kommaer, som kilde:id.",
  "lists.exclusions.scopeLabel": "Gælder for",
  "lists.exclusions.scopeAll": "Alle lister",
  "lists.exclusions.scopeList": "Kun {{name}}",
  "lists.exclusions.add": "Udelad",
  "lists.exclusions.added": "{{name}} er udeladt fra lister.",
  "lists.exclusions.removed": "{{name}} kan tilføjes af lister igen.",
  "lists.exclusions.empty": "Ingen titler er udeladt.",
  "lists.exclusions.created": "Tilføjet",
  "lists.exclusions.remove": "Fjern undtagelsen for {{name}}",
  "lists.exclusions.removeTitle": "Fjern undtagelsen for {{name}}?",
  "lists.exclusions.removeDescription":
    "Lister kan tilføje denne titel igen ved deres næste synkronisering.",
  "lists.exclusions.deleteCheckbox": "Udelad også fra lister",
  "lists.exclusions.deleteNoIds":
    "{{name}} blev fjernet, men har ingen eksterne id'er at udelade fra lister.",
  "lists.exclusions.deleteFailed":
    "{{name}} blev fjernet, men udeladelsen fra lister mislykkedes. Tilføj undtagelsen på siden Lister.",
  "lists.exclusions.bulkDeleteNoIds":
    "{{count}} af de fjernede titler har ingen eksterne id'er at udelade fra lister.",
  "lists.exclusions.bulkDeleteFailed":
    "Udeladelse af {{count}} af de fjernede titler fra lister mislykkedes. Tilføj de undtagelser på siden Lister.",
  "lists.policy.heading": "Listepolitik for medlemmer",
  "lists.policy.help":
    "Styrer, hvordan medlemmers personlige lister bliver til anmodninger.",
  "lists.policy.empty": "Ingen medlemmer at vise.",
  "lists.policy.member": "Medlem",
  "lists.policy.requests30d": "Listeanmodninger (30 dage)",
  "lists.policy.policy": "Politik",
  "lists.policy.policyFor": "Listepolitik for {{name}}",
  "lists.policy.value.auto": "Automatisk godkendelse",
  "lists.policy.value.approval": "Kræver godkendelse",
  "lists.policy.value.none": "Lister ikke tilladt",
  "lists.providerSettings.heading": "Udbyderindstillinger",
  "lists.providerSettings.copy":
    "Deles af alle lister fra denne udbyder på denne server.",
  "lists.providerSettings.required": "Påkrævet",
  "lists.providerSettings.secretStored": "Gemt",
  "lists.providerSettings.secretEmpty": "Ikke angivet",
  "lists.providerSettings.secretPlaceholder":
    "Lad være tom for at beholde den gemte værdi",
  "lists.providerSettings.clearSecret": "Ryd",
  "lists.providerSettings.keepSecret": "Behold",
  "lists.providerSettings.save": "Gem indstillinger",
  "lists.providerSettings.saved": "Udbyderindstillinger gemt.",
  "lists.tab.personal": "Personlige",
  "lists.accounts.heading": "Dine konti",
  "lists.accounts.copy":
    "Tilslut en konto for at følge dine private lister og ønskelister. Kun du kan se dine konti og personlige lister.",
  "lists.accounts.connect": "Tilslut",
  "lists.accounts.installProviders":
    "Installer og aktivér en udbyder af personlige lister nedenfor, og tilslut derefter din konto her.",
  "lists.plugins.heading": "Plugins til listeudbydere",
  "lists.accounts.askForProviders":
    "Bed en administrator om at installere og aktivere et plugin til listeudbydere, så du kan tilslutte din konto og følge private lister eller ønskelister.",
  "profile.listAccounts": "Konti til personlige lister",
  "profile.mediaServerAccounts": "Konti til medieservere",
  "lists.accounts.connected": "Tilsluttet",
  "lists.accounts.reconnect": "Tilslut igen",
  "lists.accounts.connectAnother": "Tilslut en anden konto",
  "lists.accounts.connectAnotherHint":
    "Udbyderen tilslutter den konto, der er logget ind hos den. For at tilføje en anden skal du logge ind på den i udbyderens vindue.",
  "lists.accounts.notConnected": "Ikke tilsluttet",
  "lists.accounts.needsReconnect": "Skal tilsluttes igen",
  "lists.accounts.waiting":
    "Gør godkendelsen færdig i udbyderens vindue. Godkendelsen kontrolleres automatisk.",
  "lists.accounts.key.checking": "Kontrollerer nøglen hos udbyderen…",
  "lists.accounts.key.where": "Hvor du finder den",
  "lists.accounts.key.private":
    "Din nøgle gemmes krypteret på denne server, bruges kun til dine egne lister og vises aldrig igen.",
  "lists.accounts.key.replace":
    "Hvis du gemmer en ny nøgle, erstatter den den nøgle, der er gemt for denne konto.",
  "lists.accounts.key.approval":
    "Når nøglen er accepteret, åbnes et vindue hos udbyderen, hvor du godkender tilslutningen.",
  "lists.accounts.key.missing": "Indtast din nøgle først.",
  "lists.accounts.linkFailed":
    "Kontotilknytningen mislykkedes. Start forfra for at tilslutte igen.",
  "lists.accounts.pollRetrying":
    "Kunne ikke kontrollere godkendelsen lige nu. Prøver fortsat, indtil sessionen udløber.",
  "lists.accounts.originNotAllowed":
    "Kontotilknytning er ikke tilgængelig fra denne adresse. Hvis Scryer nås via en publiceret containerport, en reverse proxy eller et værtsnavn, så bed en administrator om at angive Scryers offentlige URL; ellers skal du åbne Scryer på localhost eller den adresse, den lytter på.",
  "lists.accounts.linkExpired":
    "Denne session til kontotilknytning er udløbet. Start en ny tilslutning fra Lister.",
  "lists.accounts.popupBlocked":
    "Tillad pop op-vinduer for at godkende denne konto, og tilslut derefter igen.",
  "lists.accounts.finishing": "Gør din kontotilslutning færdig…",
  "lists.accounts.linked": "Konto tilsluttet.",
  "lists.accounts.returnToLists": "Tilbage til dine personlige lister",
  "lists.accounts.unlink": "Fjern tilknytning af konto",
  "lists.accounts.confirmUnlink": "Bekræft fjernelse af tilknytning",
  "lists.accounts.unlinkHelp":
    "Når tilknytningen fjernes, fjernes abonnementer, der bruger denne konto. Dine biblioteksfiler bevares.",
  "lists.accounts.unlinked": "Kontoens tilknytning er fjernet.",
  "lists.providerApps.heading": "Egen OAuth",
  "lists.providerApps.copy":
    "Projektets standardapps virker uden registrering. Du kan eventuelt registrere din egen Trakt-, AniList- eller MyAnimeList-app for at tilslutte direkte fra denne instans.",
  "lists.providerApps.simklDefault": "Simkl bruger projektets standardapp.",
  "lists.providerApps.useOwn": "Brug din egen udbyderapp",
  "lists.providerApps.clientId": "Klient-id",
  "lists.providerApps.clientSecret": "Klienthemmelighed",
  "lists.providerApps.traktSecretHint":
    "Valgfri for Trakt. Trakt logger medlemmer ind med PKCE; kun ældre Trakt-apps kræver en hemmelighed.",
  "lists.providerApps.redirectUri": "Omdirigerings-URI",
  "lists.providerApps.redirectHelp":
    "Registrer denne instans' /lists/oauth/callback-URL hos udbyderen. Lad hemmeligheden være tom for at beholde den gemte værdi.",
  "title.listProvenance.added": "Tilføjet af listen {{name}}",
  "title.listProvenance.left": "Forlod listen {{name}}",
  "script.editor.jobNamePlaceholder": "f.eks. Natlig oprydning",
  "script.editor.inline": "Indlejret",
  "script.editor.interpreter": "Fortolker",
  "script.editor.interpreterHelp":
    "Den fortolker, der kører scriptet. Angiv fortolkerstier under Indstillinger > Scripts.",
  "script.editor.format": "Formatér indrykning",
  "script.editor.formatHelp":
    "Indryk scriptet igen efter det valgte sprog (Shift+Alt+F).",
  "script.editor.assistanceHint":
    "Ctrl+Mellemrum: forslag · Tab: indryk · Shift+Alt+F: formatér indrykning",
  "script.editor.injectedVariable": "Scryer-miljøvariabel",
  "script.editor.snippet": "Sprogstykke",
  "script.editor.env.SCRYER_METADATA":
    "JSON-metadata, der beskriver denne import eller det planlagte job. Læs dem fra miljøet, og fortolk dem som JSON.",
  "script.editor.env.SCRYER_EVENT":
    "Hændelsen, der startede scriptet: post_import eller scheduled_job.",
  "script.editor.env.SCRYER_FILE_PATH":
    "Fuld sti til den importerede mediefil.",
  "script.editor.env.SCRYER_FACET":
    "Den importerede titels mediekategori: movie, series eller anime.",
  "script.editor.env.SCRYER_TITLE_NAME": "Navnet på den importerede titel.",
  "script.editor.env.SCRYER_TITLE_ID": "Scryers id for den importerede titel.",
  "script.editor.env.SCRYER_JOB_ID": "Scryers id for det planlagte job.",
  "script.editor.env.SCRYER_JOB_NAME": "Navnet på det planlagte job.",
  "script.editor.env.SCRYER_RUN_ID":
    "Id for denne kørsel af det planlagte job.",
  "script.editor.env.SCRYER_TRIGGER_SOURCE":
    "Hvordan denne kørsel blev startet, f.eks. manual, startup eller schedule.",
  "script.editor.inlineHelp":
    "Scriptet kører med det sprog, der er valgt ovenfor.",
  "script.editor.filePathHelp": "Absolut sti til et script på Scryer-værten.",
  "script.editor.selectFile": "Vælg scriptfil",
  "script.editor.fileRequired": "Vælg en scriptfil, før du gemmer.",
  "script.editor.required": "Et navn og et script er påkrævet.",
  "script.editor.schedule": "Tidsplan",
  "script.language.shell": "Shell",
  "script.language.python": "Python",
  "script.language.powershell": "PowerShell",
  "script.language.batch": "Batch",
  "script.language.go": "Go",
  "script.output.filter": "Outputstrøm",
  "script.output.filter.combined": "Samlet",
  "script.output.filter.stdout": "Stdout",
  "script.output.filter.stderr": "Stderr",
  "script.output.stream.stdout": "stdout",
  "script.output.stream.stderr": "stderr",
  "script.schedule.kind": "Kører",
  "script.schedule.kind.manual": "Manuelt",
  "script.schedule.kind.interval": "Interval",
  "script.schedule.kind.daily": "Dagligt",
  "script.schedule.kind.weekly": "Ugentligt",
  "script.schedule.kind.cron": "Cron",
  "script.schedule.runOnStartup": "Kør også, når Scryer starter",
  "script.schedule.manualHelp": "Jobbet kører kun, når du vælger Kør nu.",
  "script.schedule.every": "Hver",
  "script.schedule.unit": "Enhed",
  "script.schedule.unit.minutes": "Minutter",
  "script.schedule.unit.hours": "Timer",
  "script.schedule.unit.days": "Dage",
  "script.schedule.minimumInterval": "Det korteste interval er ét minut.",
  "script.schedule.time": "Tidspunkt",
  "script.schedule.days": "Dage",
  "script.schedule.day.monday": "man",
  "script.schedule.day.tuesday": "tir",
  "script.schedule.day.wednesday": "ons",
  "script.schedule.day.thursday": "tor",
  "script.schedule.day.friday": "fre",
  "script.schedule.day.saturday": "lør",
  "script.schedule.day.sunday": "søn",
  "script.schedule.cronExpression": "Cron-udtryk",
  "script.schedule.cronHelp":
    "Fem felter: minut, time, dag i måneden, måned, ugedag.",
  "script.schedule.cronUnreadable": "Dette udtryk kan ikke beskrives.",
  "script.schedule.invalid": "Ugyldig tidsplan",
  "script.schedule.nextRuns": "Næste kørsler",
  "script.schedule.describe.everySeconds": "Hvert {{count}}. sekund",
  "script.schedule.describe.everyMinute": "Hvert minut",
  "script.schedule.describe.everyMinutes": "Hvert {{count}}. minut",
  "script.schedule.describe.everyHour": "Hver time",
  "script.schedule.describe.everyHours": "Hver {{count}}. time",
  "script.schedule.describe.everyDay": "Hver dag",
  "script.schedule.describe.everyDays": "Hver {{count}}. dag",
  "script.schedule.describe.daily": "Hver dag kl. {{time}}",
  "script.schedule.describe.weekly": "{{days}} kl. {{time}}",
  "settings.scriptInterpreters.title": "Scriptfortolkere",
  "settings.scriptInterpreters.description":
    "Programmer, Scryer bruger til at køre scripts skrevet på hvert sprog. Lad et felt være tomt for at bruge det program, der findes på PATH.",
  "settings.scriptInterpreters.python": "Python",
  "settings.scriptInterpreters.powershell": "PowerShell",
  "settings.scriptInterpreters.batch": "Batch",
  "settings.scriptInterpreters.go": "Go",
  "settings.scriptInterpreters.containerHelp":
    "Scryers container-image indeholder ingen fortolkere. Installer dem, du har brug for, og peg disse stier på dem.",
  "settings.scriptInterpreters.powershellHelp":
    "PowerShell-scripts kører med pwsh, som er PowerShell 7.",
  "settings.scriptInterpreters.saved": "Fortolkerstier gemt",
  "episodeAssign.action": "Tildel igen",
  "episodeAssign.dialogTitle": "Tildel til afsnit",
  "episodeAssign.dialogDescription":
    "Vælg det afsnit, {{name}} hører til. Scryer omdøber filen til det afsnit og flytter den på plads.",
  "episodeAssign.pendingDescription":
    "Scryer kunne ikke afgøre, hvilket afsnit {{name}} er. Vælg afsnittet, så importerer Scryer den dertil.",
  "episodeAssign.unnamed": "denne fil",
  "episodeAssign.targetLabel": "Afsnit",
  "episodeAssign.loadingEpisodes": "Indlæser afsnit…",
  "episodeAssign.loadFailed": "Afsnittene kunne ikke indlæses.",
  "episodeAssign.unchanged": "Filen er allerede tildelt dette afsnit.",
  "episodeAssign.apply": "Tildel og omdøb",
  "episodeAssign.originalReleaseName": "Oprindeligt udgivelsesnavn",
  "episodeAssign.applying": "Tildeler…",
  "episodeAssign.replaceTitle": "Dette afsnit har allerede en fil",
  "episodeAssign.replaceDescription":
    "Når denne fil tildeles, bliver den afsnittets primære fil. Den nuværende fil bliver på disken som en ekstra fil.",
  "episodeAssign.replaceApply": "Erstat og tildel",
  "episodeAssign.success": "Fil tildelt og omdøbt.",
  "episodeAssign.failed": "Filen kunne ikke tildeles.",
  "episodeAssign.seasonGroup": "Sæson {{season}}",
  "episodeAssign.filterPlaceholder": "Filtrer afsnit…",
  "episodeAssign.filterLabel": "Filtrer afsnit",
  "episodeAssign.listLabel": "Afsnit",
  "episodeAssign.noMatches": "Ingen matchende afsnit.",
  "episodeAssign.selectPlaceholder": "Vælg et afsnit…",
  "episodeAssign.refusal.noEpisodes": "Vælg mindst ét afsnit.",
  "episodeAssign.refusal.outsideTitle": "Det afsnit tilhører en anden titel.",
  "episodeAssign.refusal.primaryConflict":
    "Dette afsnit har allerede en primær fil.",
  "episodeAssign.refusal.notEpisodic":
    "Kun filer fra serier og anime kan tildeles afsnit.",
  "episodeAssign.refusal.unsupportedFile":
    "Denne fil kan ikke flyttes mellem afsnit. Filer fra seriefilm og diskaftryk bliver, hvor de er.",
  "episodeAssign.refusal.destinationOccupied":
    "En anden fil har allerede det navn, dette afsnit giver. Flyt eller fjern den, og prøv igen.",
  "episodeAssign.refusal.renameRefused":
    "Scryer kunne ikke navngive filen til dette afsnit. Kontrollér titlens biblioteksmappe og navneskabelon.",
  "episodeAssign.refusal.renameFailed":
    "Flytningen af filen til dens nye navn mislykkedes. Filen og dens afsnit blev efterladt, som de var.",
  "pendingImports.reason.anime_numbering_ambiguous":
    "Afsnitsnummereringen er tvetydig",
  "pendingImports.reason.library_layout_choice_required":
    "Disse filer kan følge enten de officielle sæsoner eller fællesskabets sæsoner",
  "pendingImports.layoutChoice.official": "Filerne bruger officielle sæsoner",
  "pendingImports.layoutChoice.community":
    "Filerne bruger fællesskabets sæsoner",
  "pendingImports.layoutChoice.failed":
    "Biblioteksnummereringen kunne ikke gemmes.",
  "settings.lifecycleExecutionReason.playbackHold":
    "Tilbageholdt: denne titel afspilles på en medieserver.",
  "settings.lifecycleExecutionReason.playbackUnknown":
    "Tilbageholdt: en medieserver kunne ikke spørges, om noget afspilles.",
  "settings.lifecycleExecutionReason.watchRecheckNewerPlay":
    "Tilbageholdt: medieserveren viser en afspilning, der er nyere end den gemte visningshistorik.",
  "settings.lifecycleExecutionReason.watchRecheckUncreditedPlay":
    "Tilbageholdt: medieserverens historik viser en afspilning fra en konto, som visningshistorikken ikke tæller med.",
  "settings.lifecycleExecutionReason.watchRecheckUnavailable":
    "Tilbageholdt: medieserveren kunne ikke bekræfte visningshistorikken, før der blev handlet.",
  "settings.lifecycleExecutionReason.watchRecheckUnmapped":
    "Tilbageholdt: en tilsluttet medieserver har intet matchende element for dette, så dens visningshistorik kunne ikke kontrolleres, før der blev handlet.",
  "error.reason.LIFECYCLE_RULE_ARMED_WITHOUT_MAX_TITLES_PER_RUN":
    "Denne regel sletter, men har ingen grænse for titler pr. kørsel, så dens handlinger kører ikke. Den evalueres og forhåndsvises stadig; angiv en grænse for at lade den handle.",
  "settings.lifecycleExecutionReason.watchRecheckNewerFavorite":
    "Tilbageholdt: siden favoritter sidst blev læst, har en konto på medieserveren markeret dette element, eller serien eller en sæson for de kontrollerede afsnit, som favorit.",
  "settings.lifecycleExecutionReason.ruleNotEligible":
    "Tilbageholdt: før handlingen kørte, blev reglen deaktiveret, sat til prøvekørsel eller afvæbnet, eller dens sikkerhedsspærre lukkede.",
  "settings.lifecycleExecutionReason.noMatchAtExecution":
    "Ikke udført: ved en ny kontrol lige før handlingen matcher titlen ikke længere reglen.",
  "settings.lifecycleExecutionReason.unknownAtExecution":
    "Tilbageholdt: ved en ny kontrol lige før handlingen kunne reglen ikke afgøre det. Den kontrolleres igen ved næste kørsel.",
  "settings.lifecycleExecutionReason.activeAcquisition":
    "Tilbageholdt: titlen har en hentning, download eller import i gang.",
  "settings.lifecycleExecutionReason.acquisitionUnknown":
    "Tilbageholdt: Scryer kunne ikke afgøre, om titlen har en hentning, download eller import i gang.",
  "settings.lifecycleExecutionReason.storageDeletionInProgress":
    "Tilbageholdt: en oprydning af lagerplads sletter filer. Handlingen venter, til den er færdig.",
  "settings.lifecycleExecutionReason.actionNotFullySupported":
    "Tilbageholdt: denne handling kan ikke køre på dette emne, f.eks. en handling for hele titlen på en sæson eller et afsnit.",
  "settings.lifecycleExecutionReason.titleMissing":
    "Titlen er ikke længere i biblioteket, så intet blev gjort.",
  "settings.lifecycleExecutionReason.locationOperationHold":
    "Tilbageholdt: titlens filer flyttes eller omdøbes. Handlingen kører, når det er færdigt.",
  "settings.lifecycleExecutionReason.passActionStepBudget":
    "Tilbageholdt af en tidligere kørsel, der havde brugt sine handlingstrin op. Kørsler har ikke længere den grænse; handlingen kører ved næste kørsel.",
  "settings.lifecycleExecutionReason.passHighRiskStepBudget":
    "Tilbageholdt: sletninger mislykkedes gentagne gange i denne kørsel, så de resterende sletninger venter til næste kørsel.",
  "settings.lifecycleExecutionReason.actionSucceeded":
    "Handlingen blev gennemført.",
  "settings.lifecycleExecutionReason.alreadySatisfied":
    "Intet at ændre: titlen var allerede, som handlingen ville efterlade den.",
  "settings.lifecycleExecutionReason.retryPending":
    "Handlingen mislykkedes af en grund, der kan gå over. Den prøves igen.",
  "settings.lifecycleExecutionReason.actionFailed":
    "Handlingen mislykkedes og prøves ikke igen. Handlingshistorikken indeholder fejlen.",
  "settings.lifecycleExecutionReason.leaseReclaimed":
    "Handlingen stoppede, før den var færdig, f.eks. da Scryer genstartede. Den blev frigivet til at køre igen.",
  "settings.lifecycleExecutionReason.ambiguousEpisodeFileCoverage":
    "Tilbageholdt: nogle filer kan ikke placeres på afsnittene i denne sæson eller dette afsnit, så det er ikke sikkert at slette dem.",
  "settings.lifecycleExecutionReason.qualityProfileUnresolved":
    "Tilbageholdt: den kvalitetsprofil, denne regel sætter, angiver ikke længere præcis én profil. Den blev omdøbt eller fjernet, eller to profiler har samme navn.",
  "settings.lifecycleExecutionReason.actionsNotRunnable":
    "Tilbageholdt: de handlinger, der er besluttet for dette emne, kan ikke køre sammen, f.eks. at tilføje og fjerne det samme mærke.",
  "settings.lifecycleExecutionReason.actionsChangedAtExecution":
    "Tilbageholdt: ved en ny kontrol lige før handlingen beslutter reglen nu andre handlinger. Den næste evaluering erstatter denne kandidat.",
  "settings.lifecycleExecutionReason.actionNotDeclared":
    "Tilbageholdt: denne kandidat har en handling, som reglens nuværende kilde ikke længere erklærer, så den kører aldrig.",
  "settings.lifecycleRuleMaxTitlesPerRun": "Titler pr. kørsel",
  "settings.lifecycleRuleMaxTitlesPerRunHelp":
    "Det højeste antal titler, denne regel handler på i én kørsel. En regel, der sletter filer eller titler, kræver denne grænse.",
  "settings.lifecycleRuleMaxTitlesPerRunNone": "Ingen grænse",
  "settings.lifecycleRuleLoadRefused":
    "Denne regel kan ikke køre, som den er gemt.",
  "settings.lifecycleSequenceStepMonitor": "Overvåg",
  "settings.lifecycleSequenceStepFetchSubtitles": "Hent undertekster",
  "settings.lifecycleSequenceStepMoveToLibrary": "Flyt til biblioteket",
  "settings.lifecycleSequenceStepMoveToRoot": "Flyt til rodmappe",
  "settings.notificationEvent.lifecycleRuleNotified":
    "Livscyklusregel gav besked",
  "settings.lifecycleExecutionReason.tagNotDefined":
    "Tilbageholdt: et mærke, som denne regel skriver, er ikke længere defineret under Indstillinger › Mærker.",
  "settings.lifecycleExecutionReason.tagPatchConflict":
    "Tilbageholdt: en anden regel ville tilføje et mærke, som denne regel fjerner, eller fjerne et, den tilføjer.",
  "settings.lifecycleExecutionReason.monitoringConflict":
    "Tilbageholdt: en anden regel har for nylig gjort det modsatte med denne titels overvågning.",
  "settings.lifecycleExecutionReason.actionsConflict":
    "Tilbageholdt: reglen besluttede handlinger, der ikke kan køre sammen, så intet blev anvendt.",
  "settings.lifecycleExecutionReason.moveLibraryUnresolved":
    "Tilbageholdt: det bibliotek, denne flytning angiver, matcher ikke længere præcis ét bibliotek.",
  "settings.lifecycleExecutionReason.moveLibraryFacetMismatch":
    "Tilbageholdt: det bibliotek, denne flytning angiver, indeholder en anden slags titler.",
  "settings.lifecycleExecutionReason.moveRootNotInLibrary":
    "Tilbageholdt: den rodmappe, denne flytning angiver, er ikke en rod i titlens bibliotek.",
  "settings.lifecycleExecutionReason.moveRefused":
    "Tilbageholdt: flytningen blev afvist, eller dens plan blev forældet. Filerne bliver, hvor de er, og flytningen prøves igen.",
  "settings.lifecycleExecutionReason.qualityProfileGone":
    "Ikke udført: den kvalitetsprofil, dette blev besluttet for, er ikke længere en af titlens. Den blev fjernet eller slået fra.",
  "settings.lifecycleExecutionCause.qualityProfilePartialDeleteUnsupported":
    "En sæsons eller et afsnits filer kan ikke slettes for en tilføjet kvalitetsprofil. Det kan kun hele titlens filer for den profil.",
  "settings.lifecycleExecutionCause.staleMovePlan":
    "Flytteplanen ændrede sig, før den kunne starte. Den planlægges igen ved næste gennemløb.",
  "settings.lifecycleExecutionCause.blockedItems":
    "Nogle filer kræver en beslutning, før de kan flyttes.",
  "settings.lifecycleExecutionCause.insufficientSpace":
    "Destinationen har ikke plads til disse filer.",
  "error.ruleActionRequired":
    "Definer mindst én handling, f.eks. unmonitor, delete_files eller add_tags, så denne regel kan gøre noget.",
  "error.ruleActionHeadFunction":
    "En handling kan ikke skrives som en funktion. Skriv den som en regel i stedet.",
  "error.ruleMixesReportAndRequestHeads":
    "En regel afgør medieanmodninger eller rapporter om dårlige filer, ikke begge dele. Flyt rapporthovederne (mark_bad, reject_report) til en regel for sig.",
  "error.ruleForeignDataReference":
    "Denne regel læser data uden for sin egen pakke. Brug input i stedet.",
  "error.ruleWithTargetNotAllowed":
    'Denne regel kan ikke erstatte {{path}} med "with". Dens beslutning skal bygge på det, Scryer har observeret.',
  "error.ruleHeadDefinedAsFunction":
    "{{path}} har en betydning for Scryer og kan ikke være en funktion. Skriv den som en regel i stedet.",
  "error.ruleQualityProfileUnknown":
    "Ingen kvalitetsprofil har dette navn, så reglen kan ikke anvende den.",
  "error.ruleQualityProfileAmbiguous":
    "Mere end én kvalitetsprofil har dette navn. Omdøb en af dem, så reglen angiver en enkelt profil.",
  "error.ruleAddedQualityProfileUnknown":
    "Intet bibliotek, denne regel gælder for, tilføjer en kvalitetsprofil med dette navn, så reglen kan ikke slå den fra.",
  "error.ruleAddedQualityProfileAmbiguous":
    "Et bibliotek, denne regel gælder for, tilføjer mere end én kvalitetsprofil med dette navn. Omdøb en af dem, så reglen angiver en enkelt profil.",
  "error.ruleMonitorUnsupported":
    "Intet bibliotek, denne regel gælder for, accepterer denne overvågningstype.",
  "error.ruleAudioLanguageUnknown": "Scryer kender ikke dette lydsprog.",
  "error.lifecycleMaxTitlesPerRunRequiredNamed":
    "Angiv titler pr. kørsel. Disse af reglens handlinger kræver det: {{actions}}.",
  "error.reason.LIFECYCLE_ACTION_HEAD_REQUIRED":
    "Reglen definerer ingen handling, så den kan aldrig gøre noget.",
  "error.reason.LIFECYCLE_MOVE_LIBRARY_FACET_MISMATCH":
    "Det bibliotek, denne flytning angiver, indeholder en anden slags titler end reglens biblioteker.",
  "error.reason.LIFECYCLE_MOVE_LIBRARY_NOT_FOUND":
    "Det bibliotek, denne flytning angiver, findes ikke.",
  "error.reason.LIFECYCLE_MOVE_ROOT_NOT_FOUND":
    "Den rodmappe, denne flytning angiver, er ikke en konfigureret biblioteksrod.",
  "error.reason.LIFECYCLE_PREVIEW_NO_DECISION":
    "Reglen gav hverken en beslutning eller en fejl for dette emne.",
  "error.reason.LIFECYCLE_QUALITY_PROFILE_NOT_FOUND":
    "Den kvalitetsprofil, denne regel sætter, findes ikke.",
  "error.reason.LIFECYCLE_RULE_MAX_TITLES_PER_RUN_INVALID":
    "Titler pr. kørsel skal være mindst 1.",
  "error.reason.LIFECYCLE_RULE_MAX_TITLES_PER_RUN_REQUIRED":
    "Angiv titler pr. kørsel: denne regel kan slette.",
  "error.reason.LIFECYCLE_RULE_REVISION_CONFLICT":
    "En anden gemning ændrede denne regel først. Intet blev gemt; genindlæs reglen, og prøv igen.",
  "error.reason.LIFECYCLE_RULE_ACTIONS_UNREADABLE":
    "Denne regel blev gemt, før regler erklærede deres egne handlinger, så den kører aldrig. Erstat dens kilde for at køre den igen.",
  "settings.refLifecycleFactsWatchedByAnyone":
    "Om nogen med en konto på en tilsluttet medieserver har afspillet emnet, uanset om kontoen er knyttet til Scryer; den navngiver ingen",
  "settings.refLifecycleFactsLastWatchedByAnyoneAt":
    "Hvornår nogen med en konto på en tilsluttet medieserver sidst afspillede emnet",
  "settings.refLifecycleFactsWatchedByAnyoneValue":
    "true, når en konto på en aktiveret medieserver har afspillet det, uanset om kontoen er knyttet til en Scryer-bruger; for sæsoner og serier tæller ethvert sendt afsnit. unknown med årsagen audience_not_read, indtil en synkronisering inden for de sidste 48 timer har læst alle konti på alle aktiverede forbindelser, og med de sædvanlige årsager for visningsfakta, når visningsfakta er ukendte.",
  "settings.refLifecycleFactsLastWatchedByAnyoneAtValue":
    "RFC3339-tidsstempel for den seneste afspilning fra en konto; absent med årsagen never_watched, når ingen har afspillet det, og unknown med årsagen play_time_missing (episode_play_time_missing for sæsoner og serier), når en afspilning ikke har noget registreret tidspunkt, eller audience_not_read, når ikke alle konti er læst",
  "settings.lifecyclePreviewFacts": "Fakta, reglen læste",
  "uiText.tables": "Tabeller",
  "uiText.table": "Tabel",
  "uiText.rows": "Rækker",
  "uiText.restoreWarnings": "Advarsler ved gendannelse",
  "uiText.libraryTitle": "Bibliotekstitel",
  "uiText.sizeGiBOptional": "Størrelse (GiB, valgfri)",
  "uiText.inputsChangedResultIsStale":
    "Input er ændret; resultatet er forældet.",
  "uiText.incompleteScoringPreview": "Ufuldstændig forhåndsvisning af scoring",
  "uiText.thisResultIncludesEvaluationErrorsSoItCannotDetermineDownloadAdmission":
    "Dette resultat indeholder evalueringsfejl, så det kan ikke afgøre, om download tillades.",
  "uiText.profile": "Profil:",
  "uiText.context": "Kontekst:",
  "uiText.tags": "Mærker:",
  "uiText.evaluationErrors": "Evalueringsfejl",
  "uiText.createAnIntegrationAPIKeyInWeaver":
    "Opret en integrations-API-nøgle i Weaver:",
  "uiText.openWeaverSecuritySettings": "åbn Weavers sikkerhedsindstillinger",
  "uiText.finishTheWeaverURLAboveToGenerateTheLink":
    "gør Weaver-URL'en ovenfor færdig for at generere linket.",
  "uiText.discoveringProwlarrIndexers": "Finder Prowlarr-indeksere…",
  "uiText.sponsor": "Sponsor",
  "uiText.social": "Sociale medier",
  "uiText.kbps": "kbps",
  "uiText.forced": "[Tvunget]",
  "uiText.default": "[Standard]",
  "uiText.matchFilesToEpisodesOrSeriesMoviesFor":
    "Match filer med afsnit eller seriefilm for",
  "uiText.openDownloadClientsSettings":
    "Åbn indstillinger for downloadklienter",
  "uiText.thisDownloadContainsArchivesExtractThemBeforeMappingMediaFiles":
    "Denne download indeholder arkiver. Udpak dem, før mediefilerne tilknyttes.",
  "uiText.extractArchivesPreview": "Udpak arkiver og forhåndsvis",
  "uiText.theVideoFilesInThisDownloadDoNotHaveARecognizedExtension":
    "Videofilerne i denne download har ikke en genkendt filtype.",
  "uiText.queueing": "Sætter i kø...",
  "uiText.more": "mere",
  "uiText.noSubs": "Ingen tekster",
  "uiText.mON": "Overv.",
  "uiText.oAuthApplications": "OAuth-applikationer",
  "uiText.jellyfinPluginOAuth": "OAuth til Jellyfin-plugin",
  "uiText.createAStandaloneOAuthClientForTheJellyfinPluginThisDoesNotRequireAJellyfinMediaServerConnectionOrAccountLinking":
    "Opret en selvstændig OAuth-klient til Jellyfin-pluginnet. Det kræver ikke en Jellyfin-medieserverforbindelse eller kontotilknytning.",
  "uiText.oAuthClient": "OAuth-klient:",
  "uiText.automaticAccountLinking": "Automatisk kontotilknytning:",
  "uiText.accountLinkingCannotUseThisPublicURL":
    "Kontotilknytning kan ikke bruge denne offentlige URL:",
  "uiText.thePluginStillSignsInItGrantsLibraryAccessOnlyUntilThisIsFixed":
    "Pluginnet logger stadig ind; det giver kun biblioteksadgang, indtil dette er rettet.",
  "uiText.moreThanOneOAuthClientIsRegisteredAsTheJellyfinPluginDeleteAllButOneBeforeThePluginSignsIn":
    "Mere end én OAuth-klient er registreret som Jellyfin-pluginnet. Slet alle undtagen én, før pluginnet logger ind.",
  "uiText.thisClientHasNoCallbackURLRegisteredEditItToAddThePluginCallback":
    "Denne klient har ingen registreret callback-URL. Rediger den for at tilføje pluginnets callback.",
  "uiText.publicJellyfinBaseURL": "Offentlig Jellyfin-basis-URL",
  "uiText.createJellyfinPluginClient": "Opret Jellyfin-pluginklient",
  "uiText.jellyfinPluginOAuthClientReconciliationPending":
    "Afstemning af Jellyfin-pluginnets OAuth-klient afventer",
  "uiText.retryClientList": "Hent klientlisten igen",
  "uiText.managedApplications": "Administrerede applikationer",
  "uiText.managedByScryer": "Administreret af Scryer",
  "uiText.customApplications": "Egne applikationer",
  "uiText.noCustomOAuthApplicationsAreRegistered":
    "Der er ikke registreret nogen egne OAuth-applikationer.",
  "uiText.displayName": "Visningsnavn",
  "uiText.hTTPSCallbackURLs": "HTTPS-callback-URL'er",
  "uiText.oneExactHTTPSURLPerLine": "Én præcis HTTPS-URL pr. linje.",
  "uiText.multiFactorAuthentication": "Multifaktorgodkendelse",
  "uiText.local": "· lokal",
  "uiText.theSelectedEmbyConnectUserMustBeALocalAdministratorForSetup":
    "Den valgte Emby Connect-bruger skal være lokal administrator for at kunne foretage opsætningen.",
  "uiText.embyConnectUsernameOrEmail": "Emby Connect-brugernavn eller -e-mail",
  "uiText.embyServer": "Emby-server",
  "uiText.remote": "· ekstern",
  "uiText.allowUsersToSignInThroughEmbyConnect":
    "Tillad brugere at logge ind via Emby Connect",
  "uiText.testConnect": "Test Emby Connect",
  "uiText.defaultPermissions": "Standardtilladelser",
  "uiText.allowed": "Tilladt",
  "uiText.denied": "Nægtet",
  "uiText.aPIKeys": "API-nøgler",
  "uiText.copyThisKeyNow": "Kopiér denne nøgle nu",
  "uiText.forYourSecurityScryerWillNotDisplayItAgain":
    "Af sikkerhedshensyn viser Scryer den ikke igen.",
  "uiText.copyKey": "Kopiér nøgle",
  "uiText.aPIKeyCreationIsDisabledByTheCurrentSecurityPolicy":
    "Oprettelse af API-nøgler er deaktiveret af den aktuelle sikkerhedspolitik.",
  "uiText.loadingAPIKeys": "Indlæser API-nøgler…",
  "uiText.noAPIKeysYet": "Ingen API-nøgler endnu.",
  "uiText.expires": "Udløber",
  "uiText.sponsorButton": "Sponsorknap",
  "uiText.showTheSponsorLinkInTheNavigationFooter":
    "Vis sponsorlinket i navigationens sidefod.",
  "uiText.connectedApps": "Tilsluttede apps",
  "uiText.oAuthIntegrationsAuthorizedToAccessScryerAsYou":
    "OAuth-integrationer, der har tilladelse til at tilgå Scryer som dig.",
  "uiText.noConnectedApps": "Ingen tilsluttede apps.",
  "uiText.authorized": "Godkendt:",
  "uiText.lastUsed": "Sidst brugt:",
  "uiText.revoke": "Tilbagekald",
  "uiText.linkEmbyAccount": "Tilknyt Emby-konto",
  "uiText.verifyAccountSecurity": "Bekræft kontosikkerhed",
  "uiText.verifyACurrentFactorBeforeManagingPasskeysTOTPOrRecoveryCodes":
    "Bekræft en nuværende faktor, før du administrerer adgangsnøgler, TOTP eller gendannelseskoder.",
  "uiText.tOTPOrRecoveryCode": "TOTP eller gendannelseskode",
  "uiText.verifyPassword": "Bekræft adgangskode",
  "uiText.verifyWithPasskey": "Bekræft med adgangsnøgle",
  "uiText.verifyCode": "Bekræft kode",
  "uiText.thisAccountHasNoAvailableReauthenticationFactorSignOutAndSignInAgainThenRetryTheAccountSecurityChange":
    "Denne konto har ingen tilgængelig faktor til fornyet godkendelse. Log ud og ind igen, og prøv derefter ændringen af kontosikkerheden igen.",
  "uiText.managedByThePackAuthor": "Administreres af pakkens forfatter.",
  "uiText.toNotifyAMediaServerIeJellyfinFirstCreateA":
    "For at give en medieserver (f.eks. Jellyfin) besked skal du først oprette en",
  "uiText.mediaServerConnection": "medieserverforbindelse",
  "uiText.enterDetailsManually": "Indtast detaljer manuelt",
  "uiText.bundle": "Pakke",
  "uiText.filesystem": "Filsystem",
  "uiText.serviceHealth": "Tjenestens tilstand",
  "uiText.datastore": "Datalager",
  "uiText.migration": "Migrering",
  "uiText.indexerStatsLast24h": "Indekserstatistik (sidste 24 t)",
  "uiText.countsCoverRequestsScryerSendsProwlarrChildCountsDoNotIncludeRequestsProwlarrMakesInternally":
    "Antallene dækker anmodninger, som Scryer sender. Prowlarrs underordnede antal medtager ikke anmodninger, som Prowlarr foretager internt.",
  "uiText.lastQuery": "Seneste forespørgsel:",
  "uiText.observedCallsToday": "Observerede kald i dag:",
  "uiText.since": "(siden",
  "uiText.observedSince": "Observeret siden",
  "uiText.searchRuns": "Søgekørsler:",
  "uiText.failed": "mislykkedes)",
  "uiText.providerAPIUsage": "Udbyderens API-forbrug:",
  "uiText.providerGrabUsage": "Udbyderens hentningsforbrug:",
  "uiText.noIndexerActivityInTheLast24Hours":
    "Ingen indekseraktivitet inden for de sidste 24 timer.",
  "uiText.eventsLoaded": "hændelser indlæst",
  "uiText.movie": "film",
  "uiText.wantedItem": "Ønsket element",
  "uiText.confirmItSYou": "Bekræft, at det er dig",
  "uiText.completeAnEnrolledAuthenticationFactorToFinishSigningIn":
    "Gennemfør en tilmeldt godkendelsesfaktor for at gøre login færdigt.",
  "uiText.useAnAuthenticatorOrRecoveryCodeInstead":
    "Brug en godkendelsesapp eller gendannelseskode i stedet",
  "uiText.canTUseYourPasskeyContactAnAdministratorToRecoverYourAccount":
    "Kan du ikke bruge din adgangsnøgle? Kontakt en administrator for at gendanne din konto.",
  "uiText.backToSignIn": "Tilbage til login",
  "uiText.protectYourAccountWithAPasskeyOrAnAuthenticatorApp":
    "Beskyt din konto med en adgangsnøgle eller en godkendelsesapp.",
  "uiText.createAPasskey": "Opret en adgangsnøgle",
  "uiText.useAnAuthenticatorAppInstead": "Brug en godkendelsesapp i stedet",
  "uiText.keepMeSignedIn": "Hold mig logget ind",
  "uiText.signInWithEmby": "Log ind med Emby",
  "uiText.completingAuthorization": "Fuldfører godkendelse…",
  "uiText.scopes": "Omfang",
  "uiText.libraryAccess": "Biblioteksadgang",
  "uiText.jellyfinAccountLinking": "Jellyfin-kontotilknytning",
  "uiText.accountLinkingNotGrantedNoEligibleJellyfinConnection":
    "Kontotilknytning ikke givet: ingen egnet Jellyfin-forbindelse.",
  "uiText.retryValidation": "Prøv validering igen",
  "uiText.deny": "Afvis",
  "uiText.isReadyToApply": "er klar til at blive anvendt.",
  "uiText.installedRulePacks": "Installerede regelpakker",
  "uiText.pack": "Pakke",
  "uiText.lastUpdated": "Sidst opdateret",
  "uiText.autoUpdate": "Automatisk opdatering",
  "uiText.available": "tilgængelig",
  "uiText.updateFailed": "Opdatering mislykkedes",
  "uiText.check": "Tjek",
  "uiText.removedUpstream": "Fjernet hos kilden",
  "uiText.serviceIsRestarting": "Tjenesten genstarter…",
  "uiText.noArt": "Intet billede",
  "uiText.loadingView": "Indlæser visning…",
  "uiText.loadingLibrary": "Indlæser bibliotek...",
  "uiText.checkingYourTitlesAndLibrarySetup":
    "Kontrollerer dine titler og din biblioteksopsætning.",
  "uiText.currentDownload": "Nuværende download:",
  "uiText.state": "Tilstand:",
  "uiText.pageNotFound": "Siden blev ikke fundet",
  "uiText.thePageYouRequestedDoesNotExist":
    "Den side, du anmodede om, findes ikke.",
  "uiText.goToHome": "Gå til forsiden",
  "uiText.liveServiceOutput": "Live-output fra tjenesten",
  "uiText.buffered": "i buffer",
  "uiText.line": "Linje",
  "uiText.shown": "vist ·",
  "uiText.matching": "matchende",
  "uiText.noLogsAvailableYet": "Ingen logfiler endnu.",
  "uiText.thisLegacyTextLogLineHasNoJSONEventPayload":
    "Denne ældre tekstlogfillinje har ingen JSON-hændelsesdata.",
  "uiText.aPIExplorerIsUnavailable": "API-udforskeren er ikke tilgængelig.",
  "uiText.home": "Hjem",
  "uiText.managedTRaSHGuides": "Administrerede TRaSH Guides",
  "uiText.scoreOnlyLocalePackFor": "sprogpakke kun til scoring for",
  "routeError.notFoundDetail":
    "Den side, du leder efter, findes ikke eller er blevet flyttet.",
  "routeError.requestFailed": "Anmodningen mislykkedes",
  "routeError.serverStatus": "Serveren returnerede en fejl ({{status}}).",
  "routeError.somethingWrong": "Noget gik galt",
  "routeError.unexpected": "Uventet fejl",
  "routeError.unknownDetail":
    "Der opstod en ukendt fejl under indlæsning af denne side.",
  "auth.embyConnectMode": "Emby Connect",
  "rules.previewSavedSafety":
    "Kun forhåndsvisning af scoring. Dette gemmer ikke reglen, tillader ikke en download og opretter ikke historik.",
  "rules.previewDraftSafety":
    "Kun forhåndsvisning af scoring. Dette gemmer ikke kladden, tillader ikke en download og opretter ikke historik.",
  "uiAttr.18_and_over": "18 år og derover",
  "uiAttr.My_Indexer": "Min indekser",
  "uiAttr.Select_provider": "Vælg udbyder",
  "uiAttr.My_Download_Client": "Min downloadklient",
  "uiAttr.Social_links": "Links til sociale medier",
  "uiAttr.Cancel_import": "Annuller import",
  "uiAttr.This_stops_the_queued_or_active_import_Source_files_are_preserved_and_only_temporary_import_output_is_removed":
    "Dette stopper den ventende eller aktive import. Kildefilerne bevares, og kun midlertidigt importoutput fjernes.",
  "uiAttr.Calendar_monitoring_filter": "Overvågningsfilter for kalenderen",
  "uiAttr.Calendar_media_types": "Medietyper i kalenderen",
  "uiAttr.Refresh_requests": "Opdater anmodninger",
  "uiAttr.Request_filters": "Anmodningsfiltre",
  "uiAttr.Level": "Niveau",
  "uiAttr.Filter_log_text": "Filtrer logtekst...",
  "uiAttr.App": "App",
  "uiAttr.Replace_in_progress_download": "Erstat download i gang?",
  "uiAttr.API_explorer": "API-udforsker",
  "uiAttr.Search_movies_shows_and_anime": "Søg i film, serier og anime",
  "uiAttr.Library_title": "Bibliotekstitel",
  "uiAttr.Episode": "Afsnit",
  "uiAttr.Unknown": "Ukendt",
  "uiAttr.New_API_key": "Ny API-nøgle",
  "uiAttr.e_g_Home_automation": "f.eks. Hjemmeautomatisering",
  "uiAttr.Expires": "Udløber",
  "uiAttr.Revoke_API_key": "Tilbagekald API-nøgle?",
  "uiAttr.Copy_Jellyfin_plugin_callback_URL":
    "Kopiér callback-URL til Jellyfin-plugin",
  "uiAttr.Example_integration": "Eksempel på integration",
  "uiAttr.Enabled": "Aktiveret",
  "uiAttr.Disabling_immediately_revokes_all_existing_grants_and_tokens_for_this_application":
    "Deaktivering tilbagekalder straks alle eksisterende tilladelser og tokens for denne applikation.",
  "uiAttr.Delete_OAuth_application": "Slet OAuth-applikation?",
  "uiAttr.Deleting_this_application_immediately_revokes_its_existing_OAuth_grants_and_tokens_This_cannot_be_undone":
    "Sletning af denne applikation tilbagekalder straks dens eksisterende OAuth-tilladelser og tokens. Dette kan ikke fortrydes.",
  "uiAttr.Copy_OAuth_client_ID": "Kopiér OAuth-klient-id",
  "uiAttr.Current_password": "Nuværende adgangskode",
  "uiAttr.TOTP_or_recovery_code": "TOTP eller gendannelseskode",
  "uiAttr.Restrict_API_keys_to_system_settings_users":
    "Begræns API-nøgler til brugere med systemindstillinger",
  "uiAttr.Require_MFA_for_Emby_login": "Kræv MFA for Emby-login",
  "uiAttr.Show_Sponsor_button": "Vis sponsorknap",
  "uiAttr.Permissions": "Tilladelser",
  "uiAttr.Block_releases_over_100_GiB": "Bloker udgivelser over 100 GiB",
  "uiAttr.My_Webhook": "Min webhook",
  "uiAttr.Installed_rule_packs": "Installerede regelpakker",
  "uiAttr.Apply_rule_pack_update": "Anvend opdatering af regelpakke",
  "uiAttr.Uninstall_rule_pack": "Afinstaller regelpakke",
  "uiAttr.Select_a_server": "Vælg en server",
  "uiAttr.Preparing_authorization": "Forbereder godkendelse",
  "uiAttr.Granted_scopes": "Tildelte omfang",
  "uiAttr.Authenticator_or_recovery_code":
    "Godkendelsesapp eller gendannelseskode",
  "uiAttr.Enter_a_code_from_your_authenticator_app_or_a_recovery_code":
    "Angiv en kode fra din godkendelsesapp eller en gendannelseskode.",
  "catalog.summary.movie": "{{formattedCount}} titel",
  "catalog.summary.movies": "{{formattedCount}} titler",
  "catalog.summary.series": "{{formattedCount}} serier",
  "catalog.summary.series.one": "{{formattedCount}} serie",
  "catalog.summary.anime": "{{formattedCount}} anime",
  "requests.queueTitle": "Anmodningskø",
  "requests.type.label": "Anmodningstype",
  "requests.type.all": "Alle typer",
  "requests.type.title": "Titelanmodninger",
  "requests.type.reports": "Rapporter om dårlige medier",
  "requests.type.report": "Rapport om dårlige medier",
  "requests.loadOlderReports": "Indlæs ældre rapporter",
  "requests.noMatchingQueueItems":
    "Ingen elementer i køen matcher disse filtre.",
  "requests.myTitle": "Mine anmodninger",
  "requests.status.dismissed": "Afvist",
  "label.movie": "Film",
  "label.all": "Alle",
  "calendar.locale": "da",
  "calendar.today": "I dag",
  "calendar.month": "Måned",
  "calendar.week": "Uge",
  "calendar.type.anime": "Anime",
  "calendar.type.movie": "Film",
  "calendar.type.series": "Serier",
  "calendar.seasonEpisode": "Sæson {{season}}, afsnit {{episode}}",
  "calendar.episode": "Afsnit {{episode}}",
  "calendar.library": "Bibliotek: {{library}}",
  "calendar.typeLabel": "Type: {{type}}",
  "calendar.notMonitored": "(Ikke overvåget)",
  "calendar.dateAtTime": "{{date}} kl. {{time}}",
  "oauth.ui.OAuth_application_updated": "OAuth-applikation opdateret.",
  "oauth.ui.OAuth_application_created": "OAuth-applikation oprettet.",
  "oauth.ui.Enter_a_valid_public_HTTPS_Jellyfin_base_URL":
    "Angiv en gyldig offentlig HTTPS-basis-URL til Jellyfin.",
  "oauth.ui.Multiple_custom_OAuth_clients_use_this_exact_Jellyfin_callback_Remove_duplicates_before_continuing":
    "Flere egne OAuth-klienter bruger netop denne Jellyfin-callback. Fjern dubletter, før du fortsætter.",
  "oauth.ui.Jellyfin_plugin_OAuth_client_is_already_configured":
    "Jellyfin-pluginnets OAuth-klient er allerede konfigureret.",
  "oauth.ui.The_create_result_is_uncertain_Reloading_OAuth_applications_before_another_create_is_allowed":
    "Resultatet af oprettelsen er usikkert. OAuth-applikationerne genindlæses, før en ny oprettelse tillades.",
  "oauth.ui.Jellyfin_plugin_OAuth_client_created":
    "Jellyfin-pluginnets OAuth-klient er oprettet.",
  "oauth.ui.OAuth_application_deleted_and_its_grants_revoked":
    "OAuth-applikation slettet, og dens tilladelser tilbagekaldt.",
  "oauth.ui.reconciling_the_created_client": "afstemmer den oprettede klient",
  "oauth.ui.ambiguous_multiple_custom_clients_use_this_exact_callback_remove_duplicates_before_continuing":
    "tvetydigt: flere egne klienter bruger netop denne callback; fjern dubletter, før du fortsætter",
  "oauth.ui.not_configured_for_this_callback":
    "ikke konfigureret til denne callback",
  "oauth.ui.ambiguous_more_than_one_eligible_Jellyfin_connection_matches_this_public_URL":
    "tvetydigt: mere end én egnet Jellyfin-forbindelse matcher denne offentlige URL",
  "oauth.ui.connection_status_unavailable":
    "forbindelsesstatus ikke tilgængelig",
  "oauth.ui.enter_a_public_HTTPS_URL_to_check_connection_binding":
    "angiv en offentlig HTTPS-URL for at kontrollere forbindelsens binding",
  "oauth.ui.requires_exactly_one_enabled_Jellyfin_connection_with_linking_an_API_key_and_this_exact_public_URL":
    "kræver præcis én aktiveret Jellyfin-forbindelse med tilknytning, en API-nøgle og netop denne offentlige URL",
  "oauth.ui.Enter_a_public_HTTPS_URL_to_derive_the_exact_callback":
    "Angiv en offentlig HTTPS-URL for at udlede den præcise callback.",
  "oauth.ui.Uses_Scryer_s_built_in_native_callback_policy":
    "Bruger Scryers indbyggede politik for native callbacks.",
  "oauth.ui.Register_an_application": "Registrer en applikation",
  "oauth.ui.Save_application": "Gem applikation",
  "oauth.ui.Create_application": "Opret applikation",
  "oauth.ui.Delete_application": "Slet applikation",
  "rules.template.freeleech-bonus.title": "Fremhæv freeleech-udgivelser",
  "rules.template.freeleech-bonus.description":
    "Giv 500 point til freeleech-udgivelser fra Torznab-indeksere",
  "rules.template.halfleech-bonus.title": "Fremhæv half-leech-udgivelser",
  "rules.template.halfleech-bonus.description":
    "Giv 200 point til half-leech-udgivelser (50 % download)",
  "rules.template.well-seeded-bonus.title":
    "Foretræk torrents med mange seedere",
  "rules.template.well-seeded-bonus.description":
    "Fremhæv udgivelser med 10+ seedere, og straf dem med færre end 3. Antallene er dem, indekseren viste, da udgivelsen blev fundet eller hentet",
  "rules.template.block-exe-torrents.title": "Ingen .exe-torrents",
  "rules.template.block-exe-torrents.description":
    "Straf torrents kraftigt, hvis titel nævner en filtype for en eksekverbar fil",
  "rules.template.prefer-web-dl.title": "Foretræk WEB-DL frem for WEBRip",
  "rules.template.prefer-web-dl.description":
    "Fremhæv udgivelser med kilden WEB-DL med 100 point",
  "rules.template.prefer-hevc.title": "Foretræk HEVC",
  "rules.template.prefer-hevc.description":
    "Fremhæv HEVC-udgivelser med 100 point, og straf x264 i 4K med 200",
  "rules.template.size-limits.title":
    "Foretræk kompakte udgivelser, straf overstørrelse",
  "rules.template.size-limits.description":
    "Fremhæv udgivelser under 5 GiB; giv -10000 over 100 GiB",
  "rules.template.prefer-atmos-audio.title": "Foretræk Atmos-lyd",
  "rules.template.prefer-atmos-audio.description":
    "Giv en lille bonus til Atmos-udgivelser og en let straf, når Atmos mangler",
  "rules.template.release-group-scores.title": "Foretræk udgivelsesgrupper",
  "rules.template.release-group-scores.description":
    "Fremhæv udgivelser fra de grupper, du angiver; brug en negativ score for i stedet at straffe dem",
  "rules.template.block-old-releases.title": "Straf udgivelser ældre end 1 år",
  "rules.template.block-old-releases.description":
    "Straf udgivelser kraftigt, der var mere end 365 dage gamle, da de blev fundet eller hentet. Alderen fastfryses ved hentningen, så en fil bliver aldrig gammel af at ligge i biblioteket. En udgivelse, hvis alder ikke kendes, straffes ikke",
  "rules.template.block-obfuscated-retagged.title":
    "Straf tilslørede eller ommærkede udgivelser",
  "rules.template.block-obfuscated-retagged.description":
    "Straf udgivelser kraftigt med normaliserede tegn på tilsløring eller ommærkning",
  "rules.template.block-hardcoded-subs.title": "Straf indbrændte undertekster",
  "rules.template.block-hardcoded-subs.description":
    "Straf udgivelser kraftigt med fastkodede (indbrændte) undertekster",
  "rules.category.All": "Alle",
  "rules.category.Torrent": "Torrent",
  "rules.category.Quality": "Kvalitet",
  "rules.category.Size": "Størrelse",
  "rules.category.Audio": "Lyd",
  "rules.category.Groups": "Grupper",
  "rules.category.Penalties": "Straffe",
  "jobs.builtin.LibraryScanMovies.name": "Biblioteksscanning: film",
  "jobs.builtin.LibraryScanMovies.description":
    "Scan filmbiblioteket, og importér manglende filmfiler.",
  "jobs.builtin.LibraryScanSeries.name": "Biblioteksscanning: serier",
  "jobs.builtin.LibraryScanSeries.description":
    "Scan seriebiblioteket, og afstem afsnitsfiler.",
  "jobs.builtin.LibraryScanAnime.name": "Biblioteksscanning: anime",
  "jobs.builtin.LibraryScanAnime.description":
    "Scan animebiblioteket, og afstem afsnitsfiler.",
  "jobs.builtin.BackgroundLibraryRefreshMovies.name":
    "Opdatering af bibliotek i baggrunden: film",
  "jobs.builtin.BackgroundLibraryRefreshMovies.description":
    "Let opdatering af filmbiblioteket for nyopdagede mapper eller filer.",
  "jobs.builtin.BackgroundLibraryRefreshSeries.name":
    "Opdatering af bibliotek i baggrunden: serier",
  "jobs.builtin.BackgroundLibraryRefreshSeries.description":
    "Let opdatering af serier, der finder nye mapper og tilføjede filændringer.",
  "jobs.builtin.BackgroundLibraryRefreshAnime.name":
    "Opdatering af bibliotek i baggrunden: anime",
  "jobs.builtin.BackgroundLibraryRefreshAnime.description":
    "Let opdatering af anime, der finder nye mapper og tilføjede filændringer.",
  "jobs.builtin.ProwlarrSync.name": "Prowlarr-synkronisering",
  "jobs.builtin.ProwlarrSync.description":
    "Synkroniser aktiverede, administrerede Prowlarr-forældre, og afstem underordnede indeksere.",
  "jobs.builtin.RssSync.name": "RSS-synkronisering",
  "jobs.builtin.RssSync.description":
    "Hent RSS-feeds fra aktiverede indeksere, og evaluer nye udgivelser.",
  "jobs.builtin.SubtitleSearch.name": "Søgning efter undertekster",
  "jobs.builtin.SubtitleSearch.description":
    "Søg efter manglende undertekster til overvåget medie.",
  "jobs.builtin.PluginRegistryRefresh.name": "Opdatering af plugin-katalog",
  "jobs.builtin.PluginRegistryRefresh.description":
    "Opdater metadata for det installerede plugin-katalog.",
  "jobs.builtin.Housekeeping.name": "Husholdning",
  "jobs.builtin.Housekeeping.description":
    "Ryd forældede poster op, og fjern udløbne artefakter.",
  "jobs.builtin.HealthChecks.name": "Tilstandstjek",
  "jobs.builtin.HealthChecks.description":
    "Kør de konfigurerede tilstandstjek af systemet.",
  "jobs.builtin.AutoBackup.name": "Automatisk sikkerhedskopi",
  "jobs.builtin.AutoBackup.description":
    "Opret et dagligt øjebliksbillede som sikkerhedskopi, og behold de nyeste vellykkede automatiske sikkerhedskopier.",
  "jobs.builtin.PendingReleaseProcessing.name":
    "Behandling af ventende udgivelser",
  "jobs.builtin.PendingReleaseProcessing.description":
    "Kompatibilitetsjob; ventende udgivelser genevalueres under RSS-synkronisering.",
  "jobs.builtin.StagedNzbPrune.name": "Oprydning af mellemlagrede NZB'er",
  "jobs.builtin.StagedNzbPrune.description":
    "Fjern udløbne mellemlagrede NZB-artefakter.",
  "jobs.builtin.FullHashBackfill.name": "Udfyldning af fulde hashes",
  "jobs.builtin.FullHashBackfill.description":
    "Beregn langsomt manglende indholdshashes for hele filer, så registrering af dubletter og verifikation af flytninger har noget at sammenligne.",
  "jobs.builtin.DiscoverySync.name": "Opdag-synkronisering",
  "jobs.builtin.DiscoverySync.description":
    "Evaluer, hvor friske de lokale opdagelsesdata er, og opdater SMG's opdagelsesøjebliksbilleder.",
  "jobs.builtin.ArtworkEncoding.name": "Kodning af billeder",
  "jobs.builtin.ArtworkEncoding.description":
    "Kod ventende billeder om natten; Kør nu tilsidesætter natvinduet.",
  "jobs.builtin.TitleImageCacheRefresh.name":
    "Opdatering af titelbilleders cache",
  "jobs.builtin.TitleImageCacheRefresh.description":
    "Opdater fjerne billed-URL'er fra SMG, og genopbyg lokalt behandlede titelbilleder.",
  "jobs.builtin.TitleDeletion.name": "Sletning af titler",
  "jobs.builtin.TitleDeletion.description": "Slet valgte titler fra kataloget.",
  "jobs.builtin.LibraryDeletion.name": "Sletning af bibliotek",
  "jobs.builtin.LibraryDeletion.description":
    "Slet et bibliotek, og fjern dets titler fra kataloget, mens filerne bliver på disken.",
  "jobs.builtin.TitleRename.name": "Omdøbning af titler",
  "jobs.builtin.TitleRename.description": "Omdøb filer for valgte titler.",
  "jobs.builtin.MediaFileRescore.name": "Opdater filscorer",
  "jobs.builtin.MediaFileRescore.description":
    "Evaluer valgte filer efter de nuværende scoringsregler.",
  "jobs.builtin.MediaFileDeletion.name": "Sletning af mediefil",
  "jobs.builtin.MediaFileDeletion.description":
    "Slet en mediefil fra disken og kataloget.",
  "jobs.builtin.RecycleBinRestore.name": "Gendannelse fra papirkurven",
  "jobs.builtin.RecycleBinRestore.description":
    "Gendan en fil fra papirkurven til dens bibliotek.",
  "jobs.builtin.RecycleBinPurge.name": "Tømning af papirkurven",
  "jobs.builtin.RecycleBinPurge.description":
    "Slet valgte filer i papirkurven permanent.",
  "jobs.builtin.AcquisitionSearch.name": "Anskaffelsessøgning",
  "jobs.builtin.AcquisitionSearch.description":
    "Interaktiv anskaffelsessøgning i de valgte områder for ønsket/opgradering.",
  "jobs.builtin.ReleaseGrab.name": "Hentning af udgivelse",
  "jobs.builtin.ReleaseGrab.description":
    "Overdrag en udgivelse, operatøren har valgt, til en downloadklient i baggrunden.",
  "jobs.builtin.ApplicationUpgrade.name": "Programopgradering",
  "jobs.builtin.ApplicationUpgrade.description":
    "Download, verificer og anvend en signeret programopgradering.",
  "jobs.builtin.LifecycleRuleEvaluation.name": "Evaluering af livscyklusregler",
  "jobs.builtin.LifecycleRuleEvaluation.description":
    "Start og udløb anmodningers lejeaftaler efter tidsplanen. Hver livscyklusregel evalueres efter sin egen tidsplan; kører du dette nu, evalueres alle aktiverede regler, og der udføres aldrig en handling.",
  "jobs.builtin.MediaServerSignalSync.name":
    "Synkronisering af signaler fra medieservere",
  "jobs.builtin.MediaServerSignalSync.description":
    "Læs afspilningsstatus for verificerede, tilknyttede konti på aktiverede medieserverforbindelser, og gem den som normaliserede visningssignaler.",
  "jobs.builtin.ListSync.name": "Listesynkronisering",
  "jobs.builtin.ListSync.description":
    "Læs listeabonnementer, der er forfaldne, og tilføj, anmod om eller registrer derefter deres titler efter hver listes indstillinger.",
  "jobs.builtin.LocationOperation.name": "Placeringshandling",
  "jobs.builtin.LocationOperation.description":
    "Flyt titelindhold og placering i kataloget mellem rødder eller biblioteker.",
  "jobs.builtin.ExternalRuleImport.name": "Import af eksterne regler",
  "jobs.builtin.ExternalRuleImport.description":
    "Importér brugerdefinerede formater fra Sonarr eller Radarr eller regelgrupper fra Maintainerr som deaktiverede regler.",
  "jobs.builtin.DownloadImport.name": "Import af download",
  "jobs.builtin.DownloadImport.description":
    "Importér en færdig download til dens bibliotek.",
  "jobs.builtin.ManualImport.name": "Manuel import",
  "jobs.builtin.ManualImport.description":
    "Importér de filer, der er valgt i Manuel import.",
  "jobs.builtin.WantedWalk.name": "Gennemgang af ønskede",
  "jobs.builtin.WantedWalk.description":
    "Søg i indeksere efter de ønskede elementer, der er forfaldne.",
  "jobs.builtin.PosterOverlayReconcile.name": "Gennemløb af plakat-overlays",
  "jobs.builtin.PosterOverlayReconcile.description":
    "Bring alle plakat-overlays ajour med deres titel og bibliotek.",
  "jobs.builtin.MediaServerPlaybackReconcile.name":
    "Afstemning af afspilning på medieservere",
  "jobs.builtin.MediaServerPlaybackReconcile.description":
    "Match bibliotekstitler og afsnit med deres elementer på hver medieserver.",
  "jobs.builtin.TitleHydration.name": "Opdatering af titelmetadata",
  "jobs.builtin.TitleHydration.description":
    "Hent metadata for de titler, der skal have det.",
  "jobs.builtin.BackupRestore.name": "Gendannelse af sikkerhedskopi",
  "jobs.builtin.BackupRestore.description":
    "Kontrollér en uploadet sikkerhedskopi, eller klargør den til at erstatte denne instans' data ved næste genstart.",
  "jobs.builtin.InteractiveReleaseSearch.name": "Interaktiv søgning",
  "jobs.builtin.InteractiveReleaseSearch.description":
    "Søg i indeksere efter udgivelser af én titel eller efter en indtastet forespørgsel.",
  "jobs.builtin.ExternalImportWarmup.name": "Læsning af importkilde",
  "jobs.builtin.ExternalImportWarmup.description":
    "Læs titler og indstillinger fra Sonarr, Radarr eller Prowlarr forud for en import.",
  "jobs.builtin.Transcode.name": "Transkodning",
  "jobs.builtin.Transcode.description":
    "Genkod én mediefil med en transkodningsprofil.",
  "jobs.builtin.CustomJob.name": "Brugerdefineret job",
  "jobs.builtin.CustomJob.description":
    "Kør et brugerdefineret script efter sin egen tidsplan.",
  "jobs.builtinText.Manual_only": "Kun manuelt",
  "jobs.builtinText.Every_2_hours": "Hver 2. time",
  "jobs.builtinText.Every_6_hours": "Hver 6. time",
  "jobs.builtinText.Every_8_hours": "Hver 8. time",
  "jobs.builtinText.Every_12_hours": "Hver 12. time",
  "jobs.builtinText.Every_24_hours": "Hver 24. time",
  "jobs.builtinText.Every_15_minutes": "Hvert 15. minut",
  "jobs.builtinText.Every_hour": "Hver time",
  "jobs.builtinText.Daily_at_configured_local_time":
    "Dagligt på det konfigurerede lokale tidspunkt",
  "jobs.builtinText.Dynamic_discovery_evaluator_with_daily_backstop":
    "Dynamisk evaluering af opdagelse med daglig sikring",
  "jobs.builtinText.Every_30_minutes_02_00_06_00_host_local_time":
    "Hvert 30. minut, 02:00–06:00 i værtens lokale tid",
  "jobs.builtinText.Re_evaluated_during_RSS_sync":
    "Genevalueres under RSS-synkronisering",
  "jobs.builtinText.Scheduler_paced_per_indexer_15_minute_target":
    "Tempo styret af planlæggeren pr. indekser (mål: 15 minutter)",
  "jobs.builtinText.Based_on_subtitle_settings_interval":
    "Baseret på intervallet i indstillingerne for undertekster",
  "jobs.builtinText.Encode_pending_artwork_Run_now_overrides_the_nightly_window_Waiting_for_pending_artwork":
    "Kod ventende billeder. Kør nu tilsidesætter natvinduet. Venter på ventende billeder.",
  "providerConfig.Known_provider": "Kendt udbyder",
  "providerConfig.Base_URL": "Basis-URL",
  "providerConfig.API_Key": "API-nøgle",
  "providerConfig.API_key": "API-nøgle",
  "providerConfig.API_Path": "API-sti",
  "providerConfig.API_path": "API-sti",
  "providerConfig.Host": "Vært",
  "providerConfig.Hostname": "Værtsnavn",
  "providerConfig.Port": "Port",
  "providerConfig.Username": "Brugernavn",
  "providerConfig.Password": "Adgangskode",
  "providerConfig.Category": "Kategori",
  "providerConfig.Categories": "Kategorier",
  "providerConfig.Tags": "Mærker",
  "providerConfig.Priority": "Prioritet",
  "providerConfig.Default": "Standard",
  "providerConfig.Custom": "Brugerdefineret",
  "providerConfig.None": "Ingen",
  "providerConfig.Timeout": "Timeout",
  "providerConfig.Request_timeout": "Timeout for anmodning",
  "providerConfig.Use_SSL": "Brug SSL",
  "providerConfig.Verify_SSL": "Verificer SSL",
  "providerConfig.Verify_SSL_certificate": "Verificer SSL-certifikat",
  "providerConfig.URL_Base": "URL-basis",
  "providerConfig.URL_base": "URL-basis",
  "providerConfig.URL_Path": "URL-sti",
  "providerConfig.Download_directory": "Downloadmappe",
  "providerConfig.Completed_directory": "Mappe til færdige",
  "providerConfig.Polling_interval": "Pollinginterval",
  "providerConfig.Rate_limit": "Hastighedsgrænse",
  "providerConfig.Search_limit": "Søgegrænse",
  "providerConfig.Page_size": "Sidestørrelse",
  "providerConfig.Proxy": "Proxy",
  "providerConfig.Enable_RSS": "Aktivér RSS",
  "providerConfig.Enable_search": "Aktivér søgning",
  "providerConfig.Seed_ratio": "Seed-forhold",
  "providerConfig.Seed_time": "Seedtid",
  "providerConfig.Minimum_seeders": "Minimum antal seedere",
  "providerConfig.about": "Om {{label}}",
  "providerConfig.browse": "Gennemse {{label}}",
  "providerConfig.select": "Vælg {{label}}",
  "jobs.artworkWindow":
    "Dagligt {{start}}–{{end}} i værtens lokale tid; værten viser nu {{clock}}",
  "uiAttr.Replace_download": "Erstat download",
  "uiAttr.Keep_current": "Behold nuværende",
  "uiAttr.Revoke_key": "Tilbagekald nøgle",
  "uiAttr.Cancel": "Annuller",
  "uiAttr.All": "Alle",
  "uiAttr.Global": "Global",
  "uiAttr.Apply_update": "Anvend opdatering",
  "uiAttr.Uninstall": "Afinstaller",
  "uiAttr.Back": "Tilbage",
  "permissions.MANAGE_USERS": "Administrer brugere",
  "permissions.MANAGE_PERMISSIONS": "Administrer tilladelser",
  "permissions.MANAGE_SYSTEM_SETTINGS": "Administrer systemindstillinger",
  "permissions.MANAGE_CATALOG_SETTINGS": "Administrer katalogindstillinger",
  "permissions.MANAGE_LISTS": "Administrer lister",
  "permissions.VIEW": "Vis",
  "permissions.MANAGE_TITLES": "Administrer titler",
  "permissions.RESOLVE_IMPORTS": "Løs importer",
  "permissions.MANAGE_LIBRARY": "Administrer bibliotek",
  "permissions.REQUEST": "Anmod",
  "permissions.AUTO_APPROVE_REQUESTS": "Godkend anmodninger automatisk",
  "permissions.MANAGE_SUBTITLES": "Administrer undertekster",
  "permissions.selectAll": "Vælg alle",
  "permissions.unselectAll": "Fravælg alle",
  "permissions.facet.MOVIE": "Film",
  "permissions.facet.SERIES": "Serier",
  "permissions.facet.ANIME": "Anime",
  "apiKeys.ui.Revoked": "Tilbagekaldt",
  "apiKeys.ui.Expired": "Udløbet",
  "apiKeys.ui.Policy_disabled": "Deaktiveret af politik",
  "apiKeys.ui.Active": "Aktiv",
  "apiKeys.ui.Enter_a_name_for_this_API_key":
    "Angiv et navn til denne API-nøgle.",
  "apiKeys.ui.API_key_copied": "API-nøgle kopieret",
  "apiKeys.ui.Copy_API_key": "Kopiér API-nøgle",
  "apiKeys.ui.30_days": "30 dage",
  "apiKeys.ui.90_days": "90 dage",
  "apiKeys.ui.1_year": "1 år",
  "apiKeys.ui.Never": "Aldrig",
  "apiKeys.ui.Creating": "Opretter…",
  "apiKeys.ui.Create_API_key": "Opret API-nøgle",
  "apiKeys.ui.Revoking": "Tilbagekalder…",
  "apiKeys.ui.Revoke": "Tilbagekald",
  "jobs.artworkWait.nightly":
    "Kod ventende billeder. Kør nu tilsidesætter natvinduet. Venter på natvinduet.",
  "jobs.artworkWait.scan":
    "Kod ventende billeder. Kør nu tilsidesætter natvinduet. Venter på biblioteksscanninger.",
  "auth.mfaVerify": "Bekræft",
  "auth.mfaVerifying": "Bekræfter",
  "oauth.authorizeClient": "Godkend {{name}}",
  "oauth.authorizeIntegration": "Godkend integration",
  "oauth.ui.ready": "klar",
  "oauth.ui.exactCallback": "Præcis callback: {{url}}",
  "oauth.ui.editApplication": "Rediger {{name}}",
  "apiKeys.ui.Action": "Handling",
  "apiKeys.ui.Managed": "Administreret",
  "apiKeys.ui.Actor": "Aktør",
  "apiKeys.ui.Created": "Oprettet",
  "apiKeys.ui.Last_used": "Sidst brugt",
  "apiKeys.ui.revokeDescription":
    "»{{label}}« holder straks op med at virke. Dette kan ikke fortrydes.",
  "routeError.serverStatusText":
    "Serveren returnerede en fejl ({{status}} {{statusText}}).",
  "routeError.technicalDetails": "Tekniske detaljer",
  "routeError.retry": "Prøv igen",
  "mediaFile.bitDepthValue": "{{depth}}-bit",
  "qualityProfile.decisionOrder": "Beslutningsrækkefølge",
  "qualityProfile.decisionOrderInfo":
    "Når to udgivelser begge består denne profil, kontrollerer Scryer disse trin fra toppen. Det første trin, der skelner mellem dem, afgør det. Score afgør altid til sidst.",
  "qualityProfile.decisionGateQualityTier": "Kvalitetsniveau",
  "qualityProfile.decisionGateQualityTierDescription":
    "Udgivelsen i det niveau, der er rangeret højest i denne profils kvalitetspræference, vinder.",
  "qualityProfile.decisionGateRevision": "PROPER/REPACK",
  "qualityProfile.decisionGateRevisionDescription":
    "Inden for samme niveau og udgivelsesgruppe vinder en nyere PROPER eller REPACK.",
  "qualityProfile.decisionGatePreferredLanguage": "Foretrukket sprog",
  "qualityProfile.decisionGatePreferredLanguageDescription":
    "Den udgivelse, hvis lyd rangerer højest i bibliotekets foretrukne lydsprog, vinder.",
  "qualityProfile.decisionGateOptionalLanguages": "Valgfrie sprog",
  "qualityProfile.decisionGateOptionalLanguagesDescription":
    "Den udgivelse, der har flest af bibliotekets valgfrie lydsprog, vinder.",
  "qualityProfile.decisionGateUnknown": "Ukendt trin ({{value}})",
  "qualityProfile.decisionGateUnknownDescription":
    "Denne version af webappen genkender ikke dette trin. Det bliver, hvor det er.",
  "qualityProfile.decisionGateScore": "Score",
  "qualityProfile.decisionGateScoreDescription":
    "Den højeste score vinder. Score er altid det sidste trin.",
  "qualityProfile.decisionScoreLocked": "Altid sidst",
  "qualityProfile.decisionStepRemove":
    "Fjern {{value}} fra beslutningsrækkefølgen",
  "qualityProfile.decisionStepAdd": "Føj {{value}} til beslutningsrækkefølgen",
  "qualityProfile.decisionAvailableSteps": "Trin, der ikke er i brug",
  "qualityProfile.decisionAllStepsInUse": "Alle trin er i brug.",
  "qualityProfile.decisionWarningTierAbsent":
    "Uden trinnet kvalitetsniveau kan en udgivelse i et lavere niveau erstatte en fil i et højere niveau, og grænseniveauet gælder ikke. Kun grænsescoren stopper søgningen efter opgraderinger; uden en grænsescore er profilen opfyldt, så snart den har en fil.",
  "qualityProfile.decisionNoteTierBelowLanguage":
    "Et sprogtrin kommer før kvalitetsniveau, så en udgivelse i et lavere niveau på et foretrukket sprog kan erstatte en fil i et højere niveau.",
  "qualityProfile.decisionNoteRevisionAbsent":
    "Uden trinnet PROPER/REPACK får PROPER- og REPACK-udgivelser ingen automatisk fortrinsret. Scoringsregler kan stadig belønne dem.",
  "qualityProfile.decisionNoteLanguageGates":
    "Sprogtrin har kun virkning, når biblioteket har foretrukne eller valgfrie lydsprog angivet.",
  "qualityProfile.cutoffTierNotApplicable":
    "Gælder ikke uden trinnet kvalitetsniveau i beslutningsrækkefølgen.",
  "error.reason.INTERFACE_QUALITY_PROFILE_DECISION_PIPELINE_DUPLICATE_GATE":
    "Hvert trin kan kun forekomme én gang i en kvalitetsprofils beslutningsrækkefølge.",
  "qualityProfile.decidedBy": "Afgjort af: {{step}}",
  "qualityProfile.cutoffScore": "Grænsescore",
  "qualityProfile.cutoffScoreInfo":
    "Når filen på disken når denne score, holder profilen op med at lede efter opgraderinger. Lad være tom for ingen grænsescore.",
  "qualityProfile.cutoffScorePlaceholder": "Ingen grænsescore",
  "qualityProfile.decisionStepDrag": "Træk for at omarrangere {{value}}",
  "qualityProfile.decisionStepMoveUp": "Flyt {{value}} op",
  "qualityProfile.decisionStepMoveDown": "Flyt {{value}} ned",
  "ruleOutput.lifecycle.add_tags": "Tilføj mærker",
  "ruleOutput.lifecycle.remove_tags": "Fjern mærker",
  "ruleOutput.lifecycle.set_quality_profile": "Skift kvalitetsprofil",
  "ruleOutput.lifecycle.monitor": "Overvåg",
  "ruleOutput.lifecycle.search": "Søg",
  "ruleOutput.lifecycle.fetch_subtitles": "Hent undertekster",
  "ruleOutput.lifecycle.move_to_library": "Flyt til biblioteket",
  "ruleOutput.lifecycle.move_to_root": "Flyt til rodmappe",
  "ruleOutput.lifecycle.unmonitor": "Stop overvågning",
  "ruleOutput.lifecycle.delete_files": "Slet filer",
  "ruleOutput.lifecycle.delete_title": "Slet titel og filer",
  "ruleOutput.lifecycle.notify": "Giv besked",
  "ruleOutput.lifecycle.monitor_season": "Overvåg sæson",
  "ruleOutput.lifecycle.fetch_season_subtitles": "Hent undertekster til sæson",
  "ruleOutput.lifecycle.unmonitor_season": "Stop overvågning af sæson",
  "ruleOutput.lifecycle.delete_season_files": "Slet sæsonens filer",
  "ruleOutput.lifecycle.notify_season": "Giv besked om sæson",
  "ruleOutput.lifecycle.monitor_episode": "Overvåg afsnit",
  "ruleOutput.lifecycle.fetch_episode_subtitles":
    "Hent undertekster til afsnit",
  "ruleOutput.lifecycle.unmonitor_episode": "Stop overvågning af afsnit",
  "ruleOutput.lifecycle.delete_episode_files": "Slet afsnittets filer",
  "ruleOutput.lifecycle.notify_episode": "Giv besked om afsnit",
  "ruleOutput.lifecycle.transcode": "Transkod",
  "ruleOutput.lifecycle.transcode.keep": "Behold originalen",
  "ruleOutput.lifecycle.transcode.replace": "Erstat originalen",
  "ruleOutput.lifecycle.transcode_keep": "Transkod, behold originalen",
  "ruleOutput.lifecycle.transcode_replace": "Transkod, erstat originalen",
  "ruleOutput.lifecycle.transcode_season_keep":
    "Transkod sæson, behold originalen",
  "ruleOutput.lifecycle.transcode_season_replace":
    "Transkod sæson, erstat originalen",
  "ruleOutput.lifecycle.transcode_episode_keep":
    "Transkod afsnit, behold originalen",
  "ruleOutput.lifecycle.transcode_episode_replace":
    "Transkod afsnit, erstat originalen",
  "ruleSubject.lifecycle.title": "Titel",
  "ruleSubject.lifecycle.season": "Sæson",
  "ruleSubject.lifecycle.episode": "Afsnit",
  "ruleOutput.lifecycle.notify.placeholder": "Beskedtekst",
  "ruleOutput.request.approve": "Godkend",
  "ruleOutput.request.deny": "Afvis",
  "ruleOutput.request.manual": "Tilbagehold til gennemgang",
  "ruleOutput.request.set_quality_profile": "Kvalitetsprofil",
  "ruleOutput.request.set_lease_days": "Lejeaftale",
  "ruleOutput.request.set_lease_days.placeholder":
    "Dage, eller 0 for at beholde for altid",
  "ruleOutput.request.set_monitor": "Overvågning",
  "ruleOutput.request.set_monitor_seasons": "Overvågede sæsoner",
  "ruleOutput.request.set_monitor_seasons.placeholder":
    "Sæsonnumre adskilt af kommaer",
  "ruleOutput.request.set_required_audio_languages": "Påkrævede lydsprog",
  "ruleOutput.request.set_preferred_audio_languages": "Foretrukne lydsprog",
  "ruleOutput.request.disable_quality_profiles": "Slå kvalitetsprofiler fra",
  "ruleOutput.request.add_tags": "Tilføj mærker",
  "ruleOutput.request.notify": "Giv besked",
  "ruleOutput.request.mark_bad": "Markér fil som dårlig",
  "ruleOutput.request.reject_report": "Afvis rapport",
  "ruleOutput.request.notify.placeholder": "Beskedtekst",
  "ruleOutput.request.reasons": "Årsagskoder",
  "ruleOutput.request.reasons.placeholder": "Én årsagskode pr. linje",
  "settings.proxyReachThrough": "Nå via",
  "settings.proxyReachThroughHelp":
    "Scryer sender sine anmodninger til denne løser via den valgte transportproxy eller tunnel. Direkte når løseren fra Scryers eget netværk.",
  "error.reason.INTEGRATION_PROXY_REACH_THROUGH_IS_SOLVER":
    "En udfordringsløser kan ikke nås via en anden udfordringsløser.",
  "error.reason.INTEGRATION_PROXY_REACH_THROUGH_SELF":
    "En udfordringsløser kan ikke nås via sig selv.",
  "error.reason.INTEGRATION_PROXY_REACH_THROUGH_NOT_FOUND":
    "Den proxy eller tunnel, løseren skal nås via, blev ikke fundet.",
  "error.reason.INTEGRATION_PROXY_REACH_THROUGH_DISABLED":
    "Den proxy eller tunnel, løseren skal nås via, er deaktiveret.",
  "error.reason.INTEGRATION_PROXY_REACH_THROUGH_REQUIRES_SOLVER":
    "Kun en udfordringsløser kan nås via en anden proxy.",
  "error.reason.INTEGRATION_PROXY_CONFIG_REACHED_THROUGH_BY_SOLVERS":
    "En eller flere udfordringsløsere nås via denne proxy. Ændr dem først.",
  "tours.onboarding.welcome.title": "Velkommen til Scryer",
  "tours.onboarding.welcome.body":
    "Scryer finder, downloader og organiserer dine film, serier og anime. Her er en hurtig rundvisning; du kan springe den over når som helst.",
  "tours.onboarding.search.title": "Søg i alt",
  "tours.onboarding.search.body":
    "Find en titel, en indstilling eller en handling hvor som helst fra. Tryk på ⌘K eller Ctrl+K for at åbne søgningen fra tastaturet.",
  "tours.onboarding.libraries.title": "Dine biblioteker",
  "tours.onboarding.libraries.body":
    "Film, serier og anime har hver deres bibliotek: hvad du har, hvad der mangler, og hvad der er på vej.",
  "tours.onboarding.discover.title": "Opdag og anmod",
  "tours.onboarding.discover.body":
    "Gennemse forslag baseret på dine biblioteker, anmod om en titel, og følg hver anmodning under Anmodninger.",
  "tours.onboarding.lists.title": "Lister",
  "tours.onboarding.lists.body":
    "Følg lister fra udbydere som Trakt eller din Plex-ønskeliste. Scryer holder dem synkroniseret og tilføjer eller anmoder om deres titler for dig.",
  "tours.onboarding.activity.title": "Aktivitet",
  "tours.onboarding.activity.body":
    "Downloads og importer, mens de sker, og alt, der kræver en beslutning fra dig.",
  "tours.onboarding.indexers.title": "Indeksere og downloadklienter",
  "tours.onboarding.indexers.body":
    "Scryer skal bruge mindst én indekser til at finde udgivelser og en downloadklient til at hente dem. Downloadklienter findes lige nedenfor.",
  "tours.onboarding.indexers.action": "Tilføj en indekser",
  "tours.onboarding.qualityProfiles.title": "Kvalitetsprofiler",
  "tours.onboarding.qualityProfiles.body":
    "En kvalitetsprofil bestemmer, hvilke kvaliteter en titel må have, og hvornår Scryer bliver ved med at lede efter en bedre udgivelse.",
  "tours.onboarding.rules.title": "Regler",
  "tours.onboarding.rules.body":
    "Regler giver udgivelser point, så Scryer foretrækker dem, du vil have, og springer dem over, du ikke vil have.",
  "tours.onboarding.mediaServers.title": "Medieservere",
  "tours.onboarding.mediaServers.body":
    "Tilslut Jellyfin / Silo, Plex eller Emby, så Scryer ved, hvad du har set. For at din server opdateres, når Scryer importerer noget, skal du også installere serverens plugin under Plugins.",
  "tours.onboarding.notifications.title": "Notifikationer",
  "tours.onboarding.notifications.body":
    "Hør om hentninger, importer og alt, der kræver opmærksomhed, hvor du vil. Tilføj tjenester fra denne Plugins-bakke. Jellyfin / Silo, Plex og Emby findes her også: din server opdateres først efter en import, når dens plugin er installeret fra denne bakke, selv hvis den allerede er tilsluttet under Medieservere.",
  "tours.onboarding.plugins.title": "Plugins",
  "tours.onboarding.plugins.body":
    "Plugins tilføjer indeksere, downloadklienter og notifikationstjenester. Installer og opdater dem her.",
  "tours.stepOf": "Trin {{current}} af {{total}}",
  "tours.skip": "Spring rundvisningen over",
  "tours.back": "Tilbage",
  "tours.next": "Næste",
  "tours.done": "Færdig",
  "tours.saveFailed":
    "Dine fremskridt i rundvisningen kunne ikke gemmes, så denne rundvisning kan blive vist igen.",
  "deletePreview.linkedFilm.heading": "Denne filmfil deles med {{names}}.",
  "deletePreview.linkedFilm.anotherTitle": "en anden titel",
  "deletePreview.linkedFilm.thisNameOnly": "Fjern kun dette navn",
  "deletePreview.linkedFilm.thisNameOnlyHint":
    "{{names}} beholder sit navn, og filen bliver på disken.",
  "deletePreview.linkedFilm.bothNames": "Fjern begge navne",
  "deletePreview.linkedFilm.bothNamesTitleHint":
    "Fjerner også filmfilen for {{names}}, som bliver i biblioteket. Filen fjernes fra disken.",
  "deletePreview.linkedFilm.bothNamesFileHint":
    "Sletter også filmfilen for {{names}}. Begge titler bliver.",
  "deletePreview.linkedFilm.otherTitleSummary":
    "{{name}} · {{size}} · filer: {{count}}",
  "deletePreview.linkedFilm.otherHidden":
    "Du kan ikke fjerne den anden titels navn, så kun denne titels navn kan fjernes.",
  "deletePreview.linkedFilm.outsideSelection":
    "{{count}} titler uden for denne markering",
  "deletePreview.linkedFilm.outsideSelection.one":
    "{{count}} titel uden for denne markering",
  "title.filmLink.linked": "Begge titler deler én fil på disken.",
  "title.filmLink.broken": "Disse titler deler ikke længere én fil på disken.",
  "title.filmLink.none": "Hver titel har sin egen fil på disken.",
  "title.filmLink.link": "Del én fil",
  "title.filmLink.unlink": "Stop deling",
  "title.filmLink.linkedStatus": "De to titler deler nu én fil.",
  "title.filmLink.unlinkedStatus":
    "De to titler deler ikke længere en fil. Begge navne bliver.",
  "title.filmLink.addRefused":
    "Filmen blev tilføjet, men dens fil blev ikke delt: {{reason}}",
  "title.filmLink.addHeading": "Del en fil, der allerede er på disken",
  "title.filmLink.addNone": "Del ikke en fil",
  "title.filmLink.addShareWith": "Del den fil, {{name}} allerede har",
  "title.filmLink.addShareHint": "Én fil på disken betjener begge titler.",
  "error.reason.FILM_LINK_NOT_SAME_FILM":
    "Denne film er ikke den film, seriefilmen angiver.",
  "error.reason.FILM_LINK_ALREADY_PAIRED":
    "En af disse titler er allerede parret med en anden post for denne film.",
  "error.reason.FILM_LINK_BOTH_SIDES_HAVE_FILES":
    "Begge titler har allerede deres egen fil.",
  "error.reason.FILM_LINK_AMBIGUOUS_FILES":
    "En titel har mere end én fil for denne film, så det er ikke klart, hvilken der skal deles.",
  "error.reason.FILM_LINK_CROSS_VOLUME":
    "De to titler ligger på forskellige drev, hvor én fil ikke kan deles.",
  "error.reason.FILM_LINK_NOT_SUPPORTED":
    "Disken, der indeholder disse titler, kan ikke dele én fil mellem to navne.",
  "error.reason.FILM_LINK_UNVERIFIABLE":
    "Den delte fil kunne ikke bekræftes, så den blev fjernet igen.",
  "error.reason.FILM_LINK_DESTINATION_OCCUPIED":
    "En anden fil har allerede det navn, den delte fil ville få.",
  "error.reason.FILM_LINK_PLACEMENT_FAILED": "Filen kunne ikke deles.",
  "error.reason.FILM_LINK_RECORD_FAILED":
    "Filen blev delt på disken, men dens registrering kunne ikke gemmes. Det nye navn blev efterladt på plads.",
  "error.reason.FILM_LINK_OTHER_SIDE_DECLINED":
    "Den anden titels kvalitetsprofil accepterede ikke denne fil, så den beholdt sin egen.",
  "error.reason.FILM_LINK_FACET_DISABLED":
    "Den anden titels facet er slået fra, så dens fil blev efterladt, som den var.",
  "error.reason.FILM_LINK_MOVED_ACROSS_VOLUMES":
    "En titel blev flyttet til et andet drev, så de to deler ikke længere en fil.",
  "error.reason.FILM_LINK_NOT_SHARED":
    "De to navne indeholder ikke længere den samme fil.",
  "error.reason.FILM_LINK_DELETE_CHOICE_REQUIRED":
    "Vælg, om kun dette navn eller begge navne skal fjernes.",
  "error.reason.FILM_LINK_DELETE_OTHER_PERMISSION_DENIED":
    "Fjernelse af begge navne kræver også tilladelse til at administrere den anden titel.",
  "error.reason.FILM_LINK_SECOND_DELETE_FAILED":
    "Det første navn blev fjernet, men den anden titels fil blev beholdt.",
  "error.reason.FILM_LINK_OTHER_TITLE_BUSY":
    "Den anden titel er optaget af en anden ændring. Prøv igen, når den er færdig.",
  "error.reason.FILM_LINK_SHARING_UNKNOWN":
    "Kunne ikke afgøre, om de to navne indeholder én fil, så intet blev ændret.",
  "error.reason.FILM_LINK_PERMISSION_DENIED":
    "Du har ikke tilladelse til at ændre den anden titel.",
  "error.reason.FILM_LINK_NOT_FOUND":
    "Den anden titel eller dens fil findes ikke længere.",
  "error.reason.FILM_LINK_UNEXPECTED_FAILURE":
    "Den delte filmfil kunne ikke håndteres på grund af en uventet fejl.",
  "settings.overlays.showDeletionDates": "Vis livscyklussens sletningsdatoer",
  "settings.overlays.showDeletionDatesHelp":
    "Titler, sæsoner og afsnit, som en livscyklusregel snart sletter, viser mærkatet »forsvinder om N dage« på medieservere med plakatoverførsel slået til og i Scryer. Det kræver ikke, at et biblioteks overlays er slået til.",
  "filterBuilder.matchAria": "Hvordan vurderingsbetingelser kombineres",
  "filterBuilder.matchAll": "Alle",
  "filterBuilder.matchAny": "Enhver",
  "filterBuilder.exclude": "Udelad",
  "filterBuilder.not": "Ikke",
  "filterBuilder.search": "Søg...",
  "filterBuilder.any": "Enhver",
  "filterBuilder.excludeAria": "Udelad {{label}}",
  "filterBuilder.nothingExcluded": "Intet udeladt",
  "filterBuilder.chipInclude": "Klik for at medtage",
  "filterBuilder.chipIncluded": "Medtaget; klik for at udelade",
  "filterBuilder.chipExcluded": "Udeladt; klik for at rydde",
  "filterBuilder.legendInclude": "Medtag",
  "filterBuilder.legendExclude": "Udelad",
  "filterBuilder.legendCycle": "Klik på en etiket igen for at skifte",
  "filterBuilder.removeCondition": "Fjern betingelse",
  "filterBuilder.atLeast": "mindst",
  "filterBuilder.atMost": "højst",
  "filterBuilder.exactly": "præcis",
  "filterBuilder.between": "mellem",
  "filterBuilder.inNext": "inden for de næste",
  "filterBuilder.inLast": "inden for de sidste",
  "filterBuilder.notInNext": "ikke inden for de næste",
  "filterBuilder.notInLast": "ikke inden for de sidste",
  "filterBuilder.before": "før",
  "filterBuilder.after": "efter",
  "filterBuilder.contains": "indeholder",
  "filterBuilder.doesNotContain": "indeholder ikke",
  "filterBuilder.startsWith": "starter med",
  "filterBuilder.doesNotStartWith": "starter ikke med",
  "filterBuilder.endsWith": "slutter med",
  "filterBuilder.doesNotEndWith": "slutter ikke med",
  "filterBuilder.is": "er",
  "filterBuilder.isNot": "er ikke",
  "filterBuilder.operatorAria": "Sammenligning",
  "filterBuilder.fieldAria": "Felt",
  "filterBuilder.value": "Værdi",
  "filterBuilder.maximum": "Øvre grænse",
  "filterBuilder.to": "til",
  "filterBuilder.and": "og",
  "filterBuilder.days": "dage",
  "filterBuilder.dayCount": "Antal dage",
  "filterBuilder.date": "Dato",
  "filterBuilder.endDate": "Slutdato",
  "filterBuilder.minimumVotes": "Tilføj minimum af stemmer",
  "filterBuilder.minimumVotesAria": "Minimum af stemmer",
  "filterBuilder.votesSuffix": "stemmer eller flere",
  "filterBuilder.removeMinimumVotes": "Fjern minimum af stemmer",
  "filterBuilder.unitMinutes": "min",
  "filterBuilder.yes": "Ja",
  "filterBuilder.no": "Nej",
  "title.catalogFilters.sectionRatings": "Vurderinger",
  "title.catalogFilters.ratingSource": "Vurderingskilde",
  "title.catalogFilters.addRating": "Tilføj vurdering",
  "title.catalogFilters.hideUnrated": "Skjul titler uden disse vurderinger",
  "title.catalogFilters.legacyMinimumRating": "Minimumsvurdering {{value}}",
  "title.catalogFilters.sectionAbout": "Om",
  "title.catalogFilters.originalLanguage": "Originalsprog",
  "title.catalogFilters.country": "Land",
  "title.catalogFilters.studio": "Studie",
  "title.catalogFilters.network": "TV-kanal",
  "title.catalogFilters.ageRating": "Aldersgrænse",
  "title.catalogFilters.sectionDates": "Datoer",
  "title.catalogFilters.addDate": "Tilføj dato",
  "title.catalogFilters.dateRelease": "Udgivelse",
  "title.catalogFilters.dateDigitalRelease": "Digital udgivelse",
  "title.catalogFilters.dateFirstAired": "Først sendt",
  "title.catalogFilters.dateEpisodeAired": "Afsnit sendt",
  "title.catalogFilters.dateAdded": "Tilføjet",
  "title.catalogFilters.sectionFiles": "Filer",
  "title.catalogFilters.resolution": "Opløsning",
  "title.catalogFilters.hdrFormat": "HDR-format",
  "title.catalogFilters.audioCodec": "Lydcodec",
  "title.catalogFilters.sectionLibrary": "I mit bibliotek",
  "title.catalogFilters.qualityProfile": "Kvalitetsprofil",
  "title.catalogFilters.minimumAvailability": "Minimumstilgængelighed",
  "title.catalogFilters.seasonsMonitored": "Overvågede sæsoner",
  "title.catalogFilters.episodesMonitored": "Overvågede afsnit",
  "title.catalogFilters.monitoredAll": "Alle",
  "title.catalogFilters.monitoredSome": "Nogle",
  "title.catalogFilters.monitoredNone": "Ingen",
  "title.catalogFilters.hasMissingSeason": "Mangler en sæson",
  "title.catalogFilters.releaseGroup": "Udgivelsesgruppe",
  "title.catalogFilters.sectionNumbers": "Størrelser og antal",
  "title.catalogFilters.addNumber": "Tilføj størrelse eller antal",
  "title.catalogFilters.sizeOnDisk": "Størrelse på disken",
  "title.catalogFilters.averageEpisodeSize": "Gennemsnitlig afsnitsstørrelse",
  "title.catalogFilters.seasonCount": "Antal sæsoner",
  "title.catalogFilters.episodeProgress": "Afsnit på disken",
  "title.catalogFilters.runtime": "Spilletid",
  "title.catalogFilters.sectionText": "Tekst",
  "title.catalogFilters.addText": "Tilføj tekst",
  "title.catalogFilters.textTitle": "Titel",
  "title.catalogFilters.textPath": "Sti",
  "title.catalogFilters.textFileName": "Filnavn",
  "savedFilters.mine": "Mine gemte filtre",
  "savedFilters.manage": "Administrer",
  "savedFilters.loadFailed": "Gemte filtre kunne ikke indlæses.",
  "savedFilters.none": "Intet gemt filter",
  "savedFilters.defaultMarker": "Standard",
  "savedFilters.save": "Gem filter",
  "savedFilters.saveTitle": "Gem disse filtre",
  "savedFilters.saveHint":
    "Kun du kan se dine gemte filtre, på alle enheder, du logger ind fra.",
  "savedFilters.namePlaceholder": "Filternavn",
  "savedFilters.openWithThis": "Åbn dette katalog med disse filtre",
  "savedFilters.keepView": "Behold den nuværende visning og sortering",
  "savedFilters.unsaved": "Disse filtre har ændringer, der ikke er gemt.",
  "savedFilters.update": "Opdater",
  "savedFilters.saveAsNew": "Gem som nyt",
  "savedFilters.revert": "Fortryd",
  "savedFilters.saveFailed": "Filteret kunne ikke gemmes.",
  "savedFilters.title": "Gemte filtre",
  "savedFilters.description":
    "Filtre, du har gemt på en hvilken som helst side. Hvert filter virker på alle sider, der kan bruge dets betingelser. Kun du kan se dem.",
  "savedFilters.restoreLast":
    "Når et katalog ikke har noget standardfilter, åbn det igen med de filtre og den sortering, jeg brugte sidst",
  "savedFilters.restoreFailed": "Indstillingen kunne ikke gemmes.",
  "savedFilters.conditionCount": "Betingelser: {{count}}",
  "savedFilters.noConditions": "Ingen betingelser",
  "savedFilters.keepsView": "Beholder visning og sortering",
  "savedFilters.rename": "Omdøb",
  "savedFilters.renameAria": "Navn på gemt filter",
  "savedFilters.confirmDelete": "Slet filter",
  "savedFilters.defaultFailed": "Standardfilteret kunne ikke ændres.",
  "savedFilters.deleteFailed": "Filteret kunne ikke slettes.",
  "savedFilters.empty":
    "Du har endnu ingen gemte filtre. Gem et fra filterpanelet på en hvilken som helst side.",
  "error.reason.INTERFACE_FILTER_CONDITIONS_TOO_MANY":
    "Dette filter har flere betingelser eller værdier, end ét filter tillader.",
  "error.reason.INTERFACE_FILTER_CONDITION_VALUE_TOO_LONG":
    "En filterværdi er for lang.",
  "error.reason.INTERFACE_FILTER_RATING_SOURCE_UNKNOWN":
    "Vælg en vurderingskilde fra listen.",
  "error.reason.INTERFACE_FILTER_CONDITION_RANGE_INVALID":
    "Kontrollér tallene i dette filter: hvert skal have en værdi, ingen må være negative, og et interval skal gå fra lavt til højt.",
  "error.reason.INTERFACE_FILTER_DATE_INVALID":
    "Kontrollér datoerne i dette filter: hver skal have en gyldig dato eller et antal dage, og et interval skal gå fra tidligere til senere.",
  "error.reason.SETTINGS_SAVED_FILTER_NAME_REQUIRED":
    "Angiv et navn til det gemte filter.",
  "error.reason.SETTINGS_SAVED_FILTER_NAME_TOO_LONG":
    "Navnet på det gemte filter er for langt.",
  "error.reason.SETTINGS_SAVED_FILTER_NAME_TAKEN":
    "Du har allerede et gemt filter med dette navn her.",
  "error.reason.SETTINGS_SAVED_FILTER_LIMIT_REACHED":
    "Du har nået det højeste antal gemte filtre, der er tilladt her. Slet et for at gemme et andet.",
  "error.reason.SETTINGS_SAVED_FILTER_NOT_FOUND":
    "Det gemte filter findes ikke længere.",
  "error.reason.SETTINGS_SAVED_FILTER_TOO_LARGE":
    "Dette filter er for stort til at blive gemt.",
  "error.reason.SETTINGS_SAVED_FILTER_INVALID":
    "Dette filter kunne ikke gemmes, fordi indholdet ikke er gyldigt.",
  "filterBuilder.listIncomplete":
    "Denne liste er ufuldstændig: kun de første 2.000 værdier vises.",
  "title.catalogFilters.unknownProfile": "Ukendt profil",
  "savedFilters.unreadable":
    "Gemt af en nyere version af Scryer; det kan ikke anvendes her.",
  "discovery.originalTitle": "Originaltitel",
  "savedFilters.openDiscoverWithThis": "Åbn Opdag med disse filtre",
  "pageFilters.button": "Filtre",
  "pageFilters.clearAll": "Ryd alle",
  "pageFilters.sectionItem": "Element",
  "pageFilters.itemType": "Elementtype",
  "pageFilters.itemMovie": "Film",
  "pageFilters.itemEpisode": "Afsnit",
  "pageFilters.itemSpecial": "Specialafsnit",
  "pageFilters.sectionEntry": "Post",
  "pageFilters.entryKind": "Posttype",
  "pageFilters.kindSeriesPremiere": "Seriepremiere",
  "pageFilters.kindSeasonPremiere": "Sæsonpremiere",
  "pageFilters.kindSeasonFinale": "Sæsonafslutning",
  "pageFilters.kindSpecial": "Specialafsnit",
  "pageFilters.episodeTitle": "Afsnitstitel",
  "pageFilters.sectionEvent": "Hændelse",
  "pageFilters.startedBy": "Startet af",
  "pageFilters.actorUser": "Bruger",
  "pageFilters.actorAnonymous": "Anonym",
  "pageFilters.actorSystem": "System",
  "pageFilters.eventTime": "Tidspunkt for hændelse",
  "pageFilters.addEventTime": "Tilføj tidspunkt for hændelse",
  "savedFilters.openPageWithThis": "Åbn denne side med disse filtre",
  "savedFilters.notApplicable":
    "Dette filter dækker kun medietyper, du ikke kan se her.",
  "error.reason.INTERFACE_FILTER_BLANK": "Filterposter kan ikke være tomme.",
  "title.catalogFilters.minimumAge": "Minimumsalder",
  "title.catalogFilters.certificationLevel": "Aldersgrænseniveau",
  "unit.years": "år",
  "filterBuilder.choose": "Vælg",
  "savedFilters.skippedHere": "Betingelser, der ikke gælder her: {{count}}",
  "savedFilters.savedOn": "Gemt på {{page}}",
  "savedFilters.defaultFor": "Standard på:",
  "error.reason.IMPORT_QUALITY_PROFILE_NOT_ON_TITLE":
    "Denne titel har ikke den kvalitetsprofil, eller den er slået fra for denne titel.",
  "error.reason.IMPORT_DESTINATION_OTHER_QUALITY_PROFILE":
    "Filens destination bruges allerede til en anden af titlens kvalitetsprofiler, så denne download venter på manuel import.",
  "error.reason.IMPORT_INCUMBENT_OTHER_QUALITY_PROFILE":
    "Den biblioteksfil, dette ville erstatte, bruges til en anden af titlens kvalitetsprofiler, så den blev efterladt på plads.",
  "error.reason.PROFILE_SLOTS_KEY_MISMATCH":
    "Det tilhører en anden af titlens kvalitetsprofiler. Genindlæs siden, og prøv igen.",
  "error.reason.ACQUISITION_WANTED_ITEM_OTHER_TITLE":
    "Det ønskede element tilhører en anden titel. Genindlæs siden, og prøv igen.",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_ADDED_PROFILE_REFERENCES":
    "Kan ikke fjerne denne kvalitetsprofil, fordi et bibliotek tilføjer den ved siden af sin hovedkvalitetsprofil, eller en titel har filer under den.",
  "error.reason.INTERFACE_RELEASE_SEARCH_QUALITY_PROFILE_UNSUPPORTED":
    "Denne søgning kan ikke vælge en kvalitetsprofil. Brug interaktiv søgning i stedet.",
  "error.reason.LIBRARY_TEMPLATE_QUALITY_PROFILE_TOKEN_AFTER_DOT":
    "Omdøbningsskabelonen placerer {quality_profile}, eller den valgfrie gruppe, der indeholder den, lige efter et punktum. Sæt et mellemrum eller en bindestreg foran i stedet.",
  "error.reason.LIBRARY_TEMPLATE_QUALITY_PROFILE_TOKEN_REQUIRED":
    "Dette bibliotek tilføjer kvalitetsprofiler, så dets omdøbningsskabelon skal indeholde {quality_profile}. Føj tokenet til skabelonen, og gem igen.",
  "error.reason.LOCATION_CONFLICT_SPANS_QUALITY_PROFILES":
    "Disse filer hører til forskellige af titlens kvalitetsprofiler, så der kan ikke vælges én primær fil blandt dem.",
  "error.reason.LOCATION_MERGE_QUALITY_PROFILE_NOT_ON_DESTINATION":
    "Fletningen ville medbringe filer til en kvalitetsprofil, som destinationstitlens bibliotek ikke tilføjer. Føj først den kvalitetsprofil til destinationsbiblioteket.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_DESTINATION_OCCUPIED":
    "En anden fil på disken har allerede det navn, denne fil ville få under den kvalitetsprofil.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_FILE_CHANGED":
    "Filen ændrede sig, mens den blev flyttet, så intet blev flyttet. Prøv igen.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_PROFILE_NOT_ON_TITLE":
    "Denne titel har ikke den kvalitetsprofil, eller den er slået fra for denne titel.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_RENAME_FAILED":
    "Omdøbningen af filen mislykkedes. Filen blev efterladt, som den var.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_RENAME_REFUSED":
    "Der kunne ikke planlægges noget navn til filen under den kvalitetsprofil. Kontrollér bibliotekets omdøbningsskabelon.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_SAME_PROFILE":
    "Filen hører allerede til den kvalitetsprofil.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_SECOND_ROOT_UNSUPPORTED":
    "Den kvalitetsprofil har sine filer i en anden rodmappe, og flytning af filer dertil understøttes endnu ikke.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_SHARED_FILM_FILE":
    "Denne fil deles med en tilknyttet film under en anden titel, så den kan ikke flyttes til en anden kvalitetsprofil.",
  "error.reason.PROFILE_SLOTS_DUPLICATE_PROFILE":
    "Dette bibliotek tilføjer allerede den kvalitetsprofil.",
  "error.reason.PROFILE_SLOTS_INVALID_KEY":
    "Den kvalitetsprofil blev ikke fundet. Genindlæs siden, og prøv igen.",
  "error.reason.PROFILE_SLOTS_LIBRARY_NOT_FOUND":
    "Biblioteket blev ikke fundet.",
  "error.reason.PROFILE_SLOTS_MAIN_KEY_NOT_ADDED":
    "Hovedkvalitetsprofilen kan ikke ændres her.",
  "error.reason.PROFILE_SLOTS_REPLACEMENT_OTHER_PROFILE":
    "Erstatningsfilen hører til en anden kvalitetsprofil end den fil, den ville erstatte.",
  "error.reason.PROFILE_SLOTS_SAME_AS_MAIN_PROFILE":
    "Det er allerede bibliotekets hovedkvalitetsprofil. Vælg en anden.",
  "error.reason.PROFILE_SLOTS_SAME_FOLDER_TEMPLATE_LACKS_QUALITY_PROFILE":
    "Filerne for hver kvalitetsprofil ligger i titlens mappe, så omdøbningsskabelonen skal indeholde {quality_profile} for at give dem deres egne navne. Føj tokenet til skabelonen, og prøv igen.",
  "error.reason.PROFILE_SLOTS_SECOND_ROOT_UNAVAILABLE":
    "Det er endnu ikke muligt at have en kvalitetsprofils filer under en anden rodmappe.",
  "error.reason.PROFILE_SLOTS_TITLE_NOT_FOUND": "Titlen blev ikke fundet.",
  "error.reason.PROFILE_SLOTS_NOT_ADDED_BY_LIBRARY":
    "Titlens bibliotek tilføjer ikke denne kvalitetsprofil.",
  "error.reason.PROFILE_SLOTS_TITLE_CHOSE_OTHER_PROFILE":
    "Titlen bruger en anden kvalitetsprofil i stedet for denne.",
  "error.reason.PROFILE_SLOTS_BULK_TOO_MANY_TITLES":
    "Der er valgt for mange titler til at ændre på én gang. Vælg færre titler, og prøv igen.",
  "error.reason.PROFILE_SLOTS_UNKNOWN_KEY":
    "Den kvalitetsprofil er ikke tilføjet til denne titels bibliotek. Genindlæs siden, og prøv igen.",
  "error.reason.PROFILE_SLOTS_UNKNOWN_PROFILE":
    "Den kvalitetsprofil findes ikke længere.",
  "qualityProfiles.addedFallback": "Ekstra kvalitetsprofil",
  "qualityProfiles.mainFallback": "Hovedkvalitetsprofil",
  "qualityProfiles.wanted": "Ønsket",
  "qualityProfiles.noFileYet": "Ingen fil endnu.",
  "qualityProfiles.moveAction": "Flyt til en anden kvalitetsprofil",
  "qualityProfiles.import.asDownloaded": "Som downloadet",
  "qualityProfiles.import.fileLabel": "Kvalitetsprofil for {{file}}",
  "qualityProfiles.library.addLabel": "Tilføj en kvalitetsprofil",
  "qualityProfiles.library.empty":
    "Ingen ekstra kvalitetsprofiler. Titler har kun filer til hovedkvalitetsprofilen.",
  "qualityProfiles.library.heading": "Ekstra kvalitetsprofiler",
  "qualityProfiles.library.help":
    "Titler i dette bibliotek har også en fil for hver kvalitetsprofil, der tilføjes her, ved siden af hovedprofilens fil i titlens mappe. Omdøbningsskabelonen skal indeholde {quality_profile}.",
  "qualityProfiles.library.loadFailed":
    "Kunne ikke indlæse de ekstra kvalitetsprofiler.",
  "qualityProfiles.library.profileLabel": "Kvalitetsprofil",
  "qualityProfiles.library.remove": "Fjern {{name}}",
  "qualityProfiles.library.removeDescription":
    "Titler holder op med at søge efter {{name}}. Dens ønskede elementer og ventende udgivelser annulleres, og en download, der stadig er i gang for den, venter på manuel import. Filer, der allerede er gemt til den, bliver på disken; intet slettes. Hvis du tilføjer den igen senere, tildeles disse filer den ikke igen.",
  "qualityProfiles.library.removeTitle": "Fjern denne kvalitetsprofil?",
  "qualityProfiles.library.saveFailed":
    "Kunne ikke gemme de ekstra kvalitetsprofiler.",
  "qualityProfiles.merge.blockedHeading":
    "Disse filer hører til en kvalitetsprofil, som destinationstitlens bibliotek ikke tilføjer:",
  "qualityProfiles.merge.planItemBlocked":
    "Hører til en kvalitetsprofil, som destinationstitlens bibliotek ikke tilføjer.",
  "qualityProfiles.merge.unnamedFile": "Unavngivet fil",
  "qualityProfiles.move.arrivedAsAdditional":
    "Den kvalitetsprofil havde allerede en primær fil, så denne beholdes som ekstra.",
  "qualityProfiles.move.confirm": "Flyt",
  "qualityProfiles.move.description":
    "Vælg, hvilken kvalitetsprofil {{file}} hører til. Filen omdøbes, så den passer.",
  "qualityProfiles.move.destination": "Kvalitetsprofil",
  "qualityProfiles.move.done": "{{file}} hører nu til {{name}}.",
  "qualityProfiles.move.failed": "Kunne ikke flytte filen.",
  "qualityProfiles.move.leftPrimary": "{{name}} har ingen primær fil nu.",
  "qualityProfiles.move.nothingDeleted":
    "Intet slettes. Kun denne fils kvalitetsprofil og navn ændres.",
  "qualityProfiles.move.title": "Flyt til en anden kvalitetsprofil",
  "qualityProfiles.refusal.importNotOnTitleNamed":
    "Denne titel har ikke kvalitetsprofilen {{name}}, eller den er slået fra for denne titel.",
  "qualityProfiles.refusal.moveNotOnTitleNamed":
    "Denne titel har ikke kvalitetsprofilen {{name}}, eller den er slået fra for denne titel.",
  "qualityProfiles.search.label": "Kvalitetsprofil, der skal søges efter",
  "qualityProfiles.title.heading": "Kvalitetsprofiler",
  "qualityProfiles.title.help":
    "Vælg, hvilke tilføjede kvalitetsprofiler denne titel har filer til. Hovedkvalitetsprofilen gælder altid.",
  "qualityProfiles.title.keepFiles": "Behold filer til {{name}}",
  "qualityProfiles.title.offConfirm": "Hold op med at beholde filer",
  "qualityProfiles.title.offDescription":
    "Denne titel holder op med at søge efter {{name}}. Titlens ønskede elementer og ventende udgivelser for den annulleres, og en download, der stadig er i gang for den, venter på manuel import. Filer, der allerede er gemt til den, bliver på disken; intet slettes.",
  "qualityProfiles.title.offTitle":
    "Hold op med at beholde filer til {{name}}?",
  "qualityProfiles.title.ownChoice": "Angivet for denne titel",
  "qualityProfiles.title.saveFailed":
    "Kunne ikke gemme valget af kvalitetsprofil.",
  "qualityProfiles.title.useLibrary": "Brug bibliotekets indstilling",
  "rename.blocked.qualityProfileNamesUnavailable":
    "Navnene på denne titels kvalitetsprofiler kunne ikke læses, så dens filer beholder deres nuværende navne.",
  "settings.renameFunctionQualityProfileTitle": "Kvalitetsprofil",
  "settings.renameQualityProfileGroupDescription":
    "{quality_profile} er navnet på den tilføjede kvalitetsprofil, en fil hører til, og tom for hovedprofilen, så gruppen udelades fra hovedfilernes navne. Biblioteker med ekstra kvalitetsprofiler kræver dette token.",
  "settings.renameTokenQualityProfile": "Kvalitetsprofil (kun ekstra profiler)",
  "wanted.decision.heldForOtherProfile":
    "Tilbageholdt til en anden kvalitetsprofil",
  "notifications.title": "Notifikationer",
  "notifications.titleWithCount": "Notifikationer ({{count}})",
  "notifications.empty": "Intet her endnu",
  "notifications.emptyHint":
    "Afviste beskeder og opgaver, der er sendt i baggrunden, vises her.",
  "notifications.background": "Kører i baggrunden",
  "notifications.recent": "Seneste",
  "notifications.clearAll": "Ryd alle",
  "transcoding.title": "Transkodning",
  "transcoding.unavailable":
    "Transkodning er tilgængelig, når eksperimentelle funktioner er slået til.",
  "transcoding.previewNotice":
    "Transkodning er i prøveversion. Disse indstillinger gemmes, men intet konverterer eller sletter filer endnu.",
  "transcoding.tab.settings": "Indstillinger",
  "transcoding.tab.profiles": "Profiler",
  "transcoding.managedFfmpeg.title": "Scryers ffmpeg",
  "transcoding.managedFfmpeg.help":
    "Scryer kan downloade sin egen ffmpeg-build til at køre transkodninger på denne maskine. Kun Scryers signerede ffmpeg-udgivelser installeres, og hver enkelt verificeres, før den bruges.",
  "transcoding.managedFfmpeg.unavailable":
    "Der laves ingen build af Scryers ffmpeg til denne platform.",
  "transcoding.managedFfmpeg.notInstalled": "Ikke installeret.",
  "transcoding.managedFfmpeg.installed": "Installeret: {{version}}",
  "transcoding.managedFfmpeg.updateAvailable":
    "Version {{version}} er tilgængelig.",
  "transcoding.managedFfmpeg.upToDate": "Opdateret.",
  "transcoding.managedFfmpeg.lastChecked": "Sidst kontrolleret {{time}}.",
  "transcoding.managedFfmpeg.check": "Søg efter opdateringer",
  "transcoding.managedFfmpeg.install": "Installer ffmpeg {{version}}",
  "transcoding.managedFfmpeg.update": "Opdater til {{version}}",
  "transcoding.managedFfmpeg.installStarted":
    "Installerer Scryers ffmpeg i baggrunden.",
  "transcoding.managedFfmpeg.updateStarted":
    "Opdaterer Scryers ffmpeg i baggrunden.",
  "transcoding.managedFfmpeg.phase.verifying":
    "Verificerer udgivelse {{version}}…",
  "transcoding.managedFfmpeg.phase.downloading":
    "Downloader {{version}}: {{downloaded}} af {{total}}",
  "transcoding.managedFfmpeg.phase.unpacking": "Pakker {{version}} ud…",
  "transcoding.managedFfmpeg.lastFailure":
    "Det seneste forsøg mislykkedes ({{time}}): {{reason}}",
  "transcoding.managedFfmpeg.autoUpdate": "Opdater automatisk",
  "transcoding.managedFfmpeg.autoUpdateHelp":
    "Installer nyere udgivelser af Scryers ffmpeg, når de udgives. Den installerede build forbliver i brug, indtil den nye er verificeret.",
  "transcoding.refusal.managedFfmpegHostTooSmall":
    "Denne maskine er en lille vært, så den transkoder kun på eksterne workers og SSH-værter.",
  "transcoding.refusal.managedFfmpegNotInstalled":
    "Scryers ffmpeg er ikke installeret.",
  "transcoding.refusal.managedFfmpegPlatformUnsupported":
    "Der laves ingen build af Scryers ffmpeg til denne platform.",
  "transcoding.refusal.managedFfmpegInstallInProgress":
    "En installation eller opdatering af Scryers ffmpeg kører allerede.",
  "transcoding.refusal.managedFfmpegAlreadyInstalled":
    "Scryers ffmpeg er allerede installeret. Brug en opdatering for at ændre den.",
  "transcoding.refusal.managedFfmpegNoUpdate":
    "Der kendes ingen nyere udgivelse af Scryers ffmpeg.",
  "transcoding.refusal.managedFfmpegReleaseUnreachable":
    "ffmpeg-udgivelsen kunne ikke downloades. Prøv igen senere.",
  "transcoding.refusal.managedFfmpegSignatureInvalid":
    "ffmpeg-udgivelsens signatur kunne ikke verificeres, så intet blev installeret.",
  "transcoding.refusal.managedFfmpegManifestInvalid":
    "ffmpeg-udgivelsens manifest kan ikke læses af Scryer, så intet blev installeret.",
  "transcoding.refusal.managedFfmpegArchiveMismatch":
    "Det downloadede ffmpeg-arkiv svarer ikke til sin udgivelse, så intet blev installeret.",
  "transcoding.refusal.managedFfmpegArchiveUnsafe":
    "ffmpeg-arkivet indeholder en usikker post, så intet blev installeret.",
  "transcoding.refusal.managedFfmpegBinaryMismatch":
    "ffmpeg i arkivet svarer ikke til sin udgivelse, så intet blev installeret.",
  "transcoding.refusal.managedFfmpegWriteFailed":
    "Scryers ffmpeg kunne ikke gemmes på denne maskine.",
  "transcoding.refusal.managedFfmpegVerificationNotCompiled":
    "Denne build af Scryer kan ikke verificere ffmpeg-udgivelser, så den installerer ingen.",
  "transcoding.managedFfmpeg.binaryMissing":
    "Den eksekverbare fil til denne udgivelse mangler. Geninstaller den for at bruge Scryers ffmpeg igen.",
  "transcoding.managedFfmpeg.reinstall": "Geninstaller {{version}}",
  "transcoding.refusal.managedFfmpegGlibcTooOld":
    "Denne build af Scryers ffmpeg kræver glibc {{required}} eller nyere, og denne maskine har glibc {{host}}, så intet blev installeret.",
  "transcoding.refusal.managedFfmpegInstallFailed":
    "Scryers ffmpeg kunne ikke installeres. Serverloggen indeholder detaljerne.",
  "transcoding.settings.addWindow": "Tilføj tidsrum",
  "transcoding.settings.allowedAlways": "Transkodning må køre nu.",
  "transcoding.settings.allowedUntil":
    "Transkodning må køre nu, indtil {{time}}.",
  "transcoding.settings.blockedOutsideWindow":
    "Transkodning er uden for sin tidsplan nu.",
  "transcoding.settings.blockedPaused": "Transkodning er sat på pause.",
  "transcoding.settings.blockedUntil":
    "Transkodning er uden for sin tidsplan indtil {{time}}.",
  "transcoding.settings.noWindows":
    "Ingen tidsrum: transkodning må køre når som helst.",
  "transcoding.settings.paused": "Sæt transkodning på pause",
  "transcoding.settings.pausedHelp":
    "Igangværende kodninger sættes på pause, og ventende venter, indtil du slår dette fra.",
  "transcoding.settings.removeWindow": "Fjern tidsrum",
  "transcoding.settings.saved": "Indstillinger for transkodning gemt.",
  "transcoding.settings.schedule": "Tidsplan",
  "transcoding.settings.scheduleHelp":
    "Transkodning kører kun inden for disse tidsrum, i denne instans' lokale tid.",
  "transcoding.settings.windowEnd": "Slut",
  "transcoding.settings.windowHelp":
    "Et tidsrum, hvis slutning ikke ligger efter starten, løber hen over midnat; samme start og slut betyder hele døgnet.",
  "transcoding.settings.windowStart": "Start",
  "transcoding.profile.audio": "Lyd",
  "transcoding.profile.audioCopied": "Lyden kopieres uændret.",
  "transcoding.profile.deleteHelp":
    "Transkodningsprofilen slettes. Dette kan ikke fortrydes.",
  "transcoding.profile.deleteTitle": "Slet {{name}}?",
  "transcoding.profile.edit": "Rediger",
  "transcoding.profile.empty": "Ingen transkodningsprofiler endnu.",
  "transcoding.profile.intro":
    "En transkodningsprofil angiver, hvordan en fil konverteres. Vælg en i en kvalitetsprofil for at bruge den.",
  "transcoding.profile.mkvNote": "Kodninger skrives som MKV-filer.",
  "transcoding.profile.new": "Ny profil",
  "transcoding.profile.notWholeNumber": "{{field}} skal være et heltal.",
  "transcoding.profile.saved": "Transkodningsprofil gemt.",
  "transcoding.profile.video": "Video",
  "transcoding.profile.videoCopied": "Videoen kopieres uændret.",
  "transcoding.qualityProfile.help":
    "Konvertér de filer, denne kvalitetsprofil henter ind, med en transkodningsprofil.",
  "transcoding.qualityProfile.noProfiles":
    "Ingen transkodningsprofiler endnu. Opret en under Automatisering, Transkodning.",
  "transcoding.qualityProfile.noTranscode": "Transkod ikke",
  "transcoding.qualityProfile.original": "Originalfil",
  "transcoding.original.placeholder": "Vælg behold eller slet",
  "transcoding.qualityProfile.profile": "Transkodningsprofil",
  "transcoding.qualityProfile.saved": "Valg af transkodning gemt.",
  "transcoding.original.KEEP": "Behold originalen",
  "transcoding.original.DELETE": "Slet originalen",
  "transcoding.originalHelp.KEEP":
    "Originalfilen beholdes, når dens kodning er i biblioteket.",
  "transcoding.originalHelp.DELETE":
    "Når dens kodning er verificeret og i biblioteket, fjernes originalfilen – til papirkurven, når den er slået til.",
  "transcoding.mediaInfo.sectionSource": "Kodet fra",
  "transcoding.mediaInfo.kind": "Lavet af",
  "transcoding.mediaInfo.kind.TRANSCODE": "Scryer-transkodning",
  "transcoding.mediaInfo.kind.EXTERNAL_ENCODE": "Kodning lavet uden for Scryer",
  "transcoding.mediaInfo.sourceFile": "Kildefil",
  "transcoding.mediaInfo.quality": "Kvalitet",
  "transcoding.record.button": "Transkodningsinfo",
  "transcoding.record.title": "Transkodningsinfo",
  "transcoding.record.description": "Hvad Scryer lavede denne fil med.",
  "transcoding.record.none":
    "Der gemmes ingen transkodningspost for denne fil.",
  "transcoding.record.sectionProfile": "Profilindstillinger",
  "transcoding.record.sectionChoices": "Automatiske valg",
  "transcoding.record.sectionInput": "Encoderens input",
  "transcoding.record.sectionTool": "Transkoder",
  "transcoding.record.profile": "Profil",
  "transcoding.record.runsOn": "Kører på",
  "transcoding.record.revision": "Revision",
  "transcoding.record.videoEncoder": "Videoencoder",
  "transcoding.record.rate": "Bitratestyring",
  "transcoding.record.rate.CRF": "CRF {{value}}",
  "transcoding.record.rate.CQ": "CQ {{value}}",
  "transcoding.record.rate.BITRATE": "{{value}} kbps",
  "transcoding.record.preset": "Hastighedsforvalg",
  "transcoding.record.presetSource.PROFILE": "{{preset}}, angivet af profilen",
  "transcoding.record.presetSource.EFFORT_DEFAULT":
    "{{preset}}, encoderens standard for indsatsen",
  "transcoding.record.hdr.SDR": "Ikke HDR",
  "transcoding.record.hdr.KEPT": "HDR bevaret",
  "transcoding.record.hdr.KEPT_WITHOUT_METADATA":
    "HDR bevaret, uden mastering-metadata",
  "transcoding.record.bitDepth.SOURCE": "Samme som kilden",
  "transcoding.record.sourceBitDepth": "Kildens bitdybde",
  "transcoding.record.bits": "{{count}} bit",
  "transcoding.record.bits.one": "{{count}} bit",
  "transcoding.record.notices": "Ikke overført",
  "transcoding.record.contentType": "Indholdstype",
  "transcoding.record.contentType.ANIME": "Anime",
  "transcoding.record.contentType.ANIMATION": "Animation",
  "transcoding.record.contentType.ACTION": "Action",
  "transcoding.record.contentType.STANDARD": "Standard",
  "transcoding.record.contentEvidence.TRANSCODE_CONTENT_FACET_ANIME":
    "I facetten Anime",
  "transcoding.record.contentEvidence.TRANSCODE_CONTENT_ANIME_EXTERNAL_ID":
    "Har et id fra et animekatalog",
  "transcoding.record.contentEvidence.TRANSCODE_CONTENT_ANIME_TAG":
    "Mærket som anime",
  "transcoding.record.contentEvidence.TRANSCODE_CONTENT_GENRE_ANIME":
    "Genre: anime",
  "transcoding.record.contentEvidence.TRANSCODE_CONTENT_GENRE_ANIMATION":
    "Genre: animation",
  "transcoding.record.contentEvidence.TRANSCODE_CONTENT_GENRE_ACTION":
    "Genre: action",
  "transcoding.record.contentEvidence.TRANSCODE_CONTENT_NO_SIGNAL":
    "Intet peger på en anden type",
  "transcoding.record.tuning": "Indstillinger for indholdstypen",
  "transcoding.record.tuningChange":
    "{{setting}} sat til {{after}} (tabel {{version}})",
  "transcoding.record.tuningNone.TRANSCODE_TUNING_EXPERT_PROFILE":
    "Ingen: en Ekspert-profils indstillinger bruges, som de er",
  "transcoding.record.tuningNone.TRANSCODE_TUNING_NONE_FOR_ENCODER":
    "Ingen: der vælges ingen indstilling efter indholdstype for denne encoder",
  "transcoding.record.tuningNone.TRANSCODE_TUNING_NONE_FOR_CONTENT":
    "Indholdstype registreret; ingen indstilling ændret for den",
  "transcoding.record.tuningNone.TRANSCODE_TUNING_BY_CONTENT_OFF":
    "Ingen: profilen vælger ikke indstillinger efter indholdstype",
  "transcoding.record.tuningNone.TRANSCODE_TUNING_NO_VIDEO_ENCODE":
    "Ingen: videoen kopieres",
  "transcoding.record.tuningNone.TRANSCODE_TUNING_CONTENT_UNKNOWN":
    "Ingen: titlens indholdstype kendes ikke",
  "transcoding.record.tuningSkipped": "{{setting}} udeladt: {{reason}}",
  "transcoding.record.tuningSkipReason.TRANSCODE_TUNING_NOT_SCRYER_FFMPEG":
    "udførerens ffmpeg er ikke Scryers build",
  "transcoding.record.tuningSkipReason.TRANSCODE_TUNING_FIELD_NOT_READ":
    "udføreren læser ikke denne indstilling",
  "transcoding.record.tuningSetting.x265Tune": "x265 tune",
  "transcoding.record.tuningSetting.svtAv1VarianceBoostStrength":
    "SVT-AV1 variance boost strength",
  "transcoding.record.argumentsCutByWorker":
    "Workeren forkortede denne kommando, så den passer til rapportens grænse.",
  "transcoding.record.argumentsCutByScryer":
    "Scryer kørte hele kommandoen; denne post gemmer den forkortet, så den passer til sin grænse.",
  "transcoding.record.origin.RUN_BY_SCRYER": "Som Scryer kørte dem",
  "transcoding.record.origin.AWAITING_REPORT":
    "Workeren har endnu ikke rapporteret de argumenter, den kørte",
  "transcoding.record.notReportedYet": "Ikke rapporteret endnu",
  "transcoding.record.origin.NOT_REPORTED":
    "Workeren rapporterede ingen argumenter for denne kørsel",
  "transcoding.record.notReported": "Ikke rapporteret",
  "transcoding.record.origin.REPORTED_BY_WORKER": "Som workeren kørte dem",
  "transcoding.record.commandLine": "Kommandolinje",
  "transcoding.record.noArguments": "Ingen argumenter registreret endnu.",
  "transcoding.record.refused":
    "Scryer kunne ikke opbygge argumenterne ({{code}}).",
  "transcoding.record.executor": "Kørte på",
  "transcoding.record.executor.SCRYER_FFMPEG": "Scryers ffmpeg",
  "transcoding.record.executor.SSH_HOST": "SSH-vært",
  "transcoding.record.executor.REMOTE_WORKER": "Ekstern worker",
  "transcoding.record.encoderLibrary": "Encoderbibliotek",
  "transcoding.record.ffmpegVersion": "ffmpeg-version",
  "transcoding.record.ffmpegRelease": "ffmpeg-udgivelse",
  "transcoding.record.distribution": "ffmpeg-build",
  "transcoding.record.distribution.SCRYER_MANAGED":
    "scryer-ffmpeg, administreret af Scryer",
  "transcoding.record.distribution.SCRYER_FORK": "scryer-ffmpeg",
  "transcoding.record.forkReleaseTag": "scryer-ffmpeg-udgivelse",
  "transcoding.record.forkLevel": "Fork-niveau",
  "transcoding.field.audioAction": "Lydspor",
  "transcoding.field.bitDepth": "Bitdybde",
  "transcoding.field.bitratePerChannel": "Bitrate pr. kanal",
  "transcoding.field.channels": "Kanaler",
  "transcoding.field.effort": "Indsats",
  "transcoding.field.encoder": "Encoder",
  "transcoding.field.ffmpegAudio": "ffmpeg-lydindstillinger",
  "transcoding.field.ffmpegVideo": "ffmpeg-videoindstillinger",
  "transcoding.field.format": "Format",
  "transcoding.field.hardware": "Hardware",
  "transcoding.field.byContent": "Vælg encoderindstillinger efter indholdstype",
  "transcoding.field.hdr": "HDR",
  "transcoding.field.languages": "Sprog",
  "transcoding.field.level": "Niveau",
  "transcoding.field.lossless": "Tabsfri lyd",
  "transcoding.field.quality": "Kvalitet",
  "transcoding.field.qualityScale": "Kvalitet (1 til 10)",
  "transcoding.field.rav1e": "rav1e-indstillinger",
  "transcoding.field.resolution": "Opløsning",
  "transcoding.help.effort":
    "Mere indsats giver en mindre fil med samme kvalitet og tager længere tid.",
  "transcoding.help.byContent":
    "Scryer skelner anime og animation fra live action og tilføjer encoderens egen tuning for den slags billeder. Kvalitet, bitrate og hastighed forbliver som angivet.",
  "transcoding.help.expertBlank":
    "Lad et felt være tomt for at bruge encoderens standard.",
  "transcoding.help.qualityScale":
    "10 er den højeste kvalitet og den største fil.",
  "transcoding.help.resolution":
    "Samme som kilden beholder den oprindelige billedstørrelse.",
  "transcoding.help.simpleVideo":
    "Med Enkel håndteres HDR automatisk, og Scryer vælger bitdybde, indsats og hardware.",
  "transcoding.encoder.REMOTE_WORKER": "Ekstern worker",
  "transcoding.encoder.IN_SCRYER": "I Scryer",
  "transcoding.encoderHelp.REMOTE_WORKER":
    "En worker, du kører på en anden maskine, koder med ffmpeg og bruger hardware-encodere, hvor den har dem.",
  "transcoding.encoderHelp.IN_SCRYER":
    "Scryer koder selv AV1 på den maskine, den kører på.",
  "transcoding.level.SIMPLE": "Enkel",
  "transcoding.level.INTERMEDIATE": "Mellem",
  "transcoding.level.EXPERT": "Ekspert",
  "transcoding.levelHelp.SIMPLE":
    "Vælg et kvalitetsforvalg; Scryer vælger resten.",
  "transcoding.levelHelp.INTERMEDIATE":
    "Angiv kvaliteten fra 1 til 10, og vælg HDR, bitdybde, indsats og hardware.",
  "transcoding.levelHelp.EXPERT":
    "Alt i Mellem plus encoderens egne indstillinger.",
  "transcoding.videoFormat.AV_1": "AV1",
  "transcoding.videoFormat.HEVC": "HEVC (H.265)",
  "transcoding.resolution.SAME_AS_SOURCE": "Samme som kilden",
  "transcoding.resolution.P2160": "2160p (4K)",
  "transcoding.resolution.P1080": "1080p",
  "transcoding.resolution.P720": "720p",
  "transcoding.resolution.P480": "480p",
  "transcoding.qualityPreset.HIGH": "Høj kvalitet",
  "transcoding.qualityPreset.BALANCED": "Balanceret",
  "transcoding.qualityPreset.SMALL_FILE": "Mindre fil",
  "transcoding.hdr.AUTOMATIC": "Automatisk",
  "transcoding.hdr.TO_SDR": "Konvertér til SDR",
  "transcoding.hdr.KEEP": "Behold HDR",
  "transcoding.hdr.KEEP_DROP_DOLBY_VISION": "Behold HDR, drop Dolby Vision",
  "transcoding.bitDepth.TEN": "10-bit",
  "transcoding.bitDepth.EIGHT": "8-bit",
  "transcoding.bitDepth.SAME_AS_SOURCE": "Samme som kilden",
  "transcoding.effort.SLOW": "Langsom (mindre fil)",
  "transcoding.effort.NORMAL": "Normal",
  "transcoding.effort.FAST": "Hurtig (større fil)",
  "transcoding.hardware.PREFER_GPU": "Foretræk GPU",
  "transcoding.hardware.GPU_ONLY": "Kun GPU",
  "transcoding.hardware.CPU_ONLY": "Kun CPU",
  "transcoding.audioAction.CONVERT_EVERY_TRACK": "Konvertér alle spor",
  "transcoding.audioAction.ADD_STEREO_TRACK": "Tilføj et stereospor",
  "transcoding.audioFormat.OPUS": "Opus",
  "transcoding.audioFormat.AAC": "AAC",
  "transcoding.audioChannels.STEREO": "Stereo",
  "transcoding.audioChannels.SAME_AS_SOURCE": "Samme som kilden",
  "transcoding.audioChannels.SURROUND_51": "5.1 surround",
  "transcoding.lossless.KEEP": "Behold tabsfri spor",
  "transcoding.lossless.CONVERT": "Konvertér tabsfri spor",
  "transcoding.audioLanguages.ALL": "Alle sprog",
  "transcoding.audioLanguages.ORIGINAL_AND_USER":
    "Originalsprog og foretrukne sprog",
  "transcoding.rav1eTune.PSNR": "PSNR",
  "transcoding.rav1eTune.PSYCHOVISUAL": "Psykovisuel",
  "transcoding.expert.encoder": "Encoder",
  "transcoding.expert.crf": "CRF (konstant kvalitet)",
  "transcoding.expert.preset": "Forvalg",
  "transcoding.expert.filmGrain": "Filmkorn",
  "transcoding.expert.tune": "Tuning",
  "transcoding.expert.keyframeInterval": "Keyframe-interval",
  "transcoding.expert.pixelFormat": "Pixelformat",
  "transcoding.expert.toneMap": "Tone mapping",
  "transcoding.expert.scaler": "Skalering",
  "transcoding.expert.encoderParams": "Encoderparametre",
  "transcoding.expert.extraArgs": "Ekstra ffmpeg-argumenter",
  "transcoding.expert.maxBitrateKbps": "Maksimal bitrate (kbps)",
  "transcoding.expert.bufferKbits": "Bitratebuffer (kbit)",
  "transcoding.expert.deinterlace": "Deinterlace",
  "transcoding.expert.bitrateKbps": "Bitrate (kbps)",
  "transcoding.expert.vbr": "VBR-tilstand",
  "transcoding.expert.frameDuration": "Billedvarighed",
  "transcoding.expert.application": "Anvendelse",
  "transcoding.expert.downmix": "Nedmiksning",
  "transcoding.expert.loudness": "Lydstyrke",
  "transcoding.expert.trackRule": "Sporregel",
  "transcoding.expert.speed": "Hastighed",
  "transcoding.expert.quantizer": "Kvantisering",
  "transcoding.expert.tiles": "Tiles",
  "transcoding.expert.minKeyframeInterval": "Minimalt keyframe-interval",
  "transcoding.expert.maxKeyframeInterval": "Maksimalt keyframe-interval",
  "transcoding.expert.lowLatency": "Lav forsinkelse",
  "transcoding.expert.encoderDefault": "Encoderens standard",
  "transcoding.refusal.audioBitrateNotOffered": "Den lydbitrate tilbydes ikke.",
  "transcoding.refusal.expertSettingsForOtherEncoder":
    "Disse ekspertindstillinger hører til den anden encoder.",
  "transcoding.refusal.expertValueInvalid":
    "{{field}} har en værdi, der ikke er tilladt.",
  "transcoding.refusal.formatNotOffered":
    "Det format tilbydes ikke for denne encoder.",
  "transcoding.refusal.hardwareNotOffered":
    "Det hardwarevalg tilbydes ikke for denne encoder.",
  "transcoding.refusal.nameRequired": "Angiv et navn.",
  "transcoding.refusal.nameTooLong": "Navnet er for langt.",
  "transcoding.refusal.nothingToConvert":
    "Slå video eller lyd til: en profil skal konvertere noget.",
  "transcoding.refusal.profileInUse":
    "En kvalitetsprofil bruger denne transkodningsprofil. Ryd det valg først.",
  "transcoding.refusal.profileNameTaken":
    "Der findes allerede en transkodningsprofil med dette navn.",
  "transcoding.refusal.profileNotFound":
    "Denne transkodningsprofil findes ikke længere.",
  "transcoding.refusal.qualityOutOfRange": "Kvaliteten skal være fra 1 til 10.",
  "transcoding.refusal.qualityProfileNotFound":
    "Denne kvalitetsprofil findes ikke længere.",
  "transcoding.refusal.qualityProfileNotSaved":
    "Gem denne kvalitetsprofil, før du vælger en transkodningsprofil til den.",
  "transcoding.refusal.bufferWithoutRateCap":
    "En bitratebuffer kræver en maksimal bitrate.",
  "transcoding.refusal.rateCapNotHonoured":
    "Encoderen kan ikke overholde denne maksimale bitrate. x265, libaom-av1 og NVENC overholder en med en buffer; SVT-AV1 overholder en kun uden buffer.",
  "transcoding.refusal.encoderNotAvailableOnHost":
    "Denne maskine er for lille til at transkode på. Vælg en encoder, der kører på en anden maskine.",
  "transcoding.refusal.originalNotChosen":
    "Vælg, om originalfilen skal beholdes eller slettes.",
  "transcoding.refusal.settingNotAtLevel":
    "{{field}} er ikke tilgængelig på dette niveau.",
  "transcoding.refusal.settingRequired": "{{field}} er påkrævet.",
  "transcoding.refusal.tooManyWindows":
    "En tidsplan kan højst indeholde {{max}} tidsrum.",
  "transcoding.refusal.unnamedSetting": "En indstilling",
  "transcoding.refusal.windowTimeInvalid":
    "Tidsrum {{window}} har et start- eller sluttidspunkt, der ikke er gyldigt.",
  "transcoding.refusal.windowWithoutDays":
    "Tidsrum {{window}} har ingen valgte dage.",
  "transcoding.refusal.workerAlreadyRevoked":
    "Denne worker er allerede tilbagekaldt.",
  "transcoding.refusal.workerLimitReached":
    "Du kan højst registrere {{max}} workers.",
  "transcoding.refusal.workerNameTaken":
    "Der findes allerede en worker med dette navn.",
  "transcoding.refusal.workerNotFound": "Denne worker findes ikke længere.",
  "transcoding.health.scratchNotWritable":
    "Arbejdsmappen bestod ikke sin skrivetest.",
  "transcoding.health.scratchBelowFloor":
    "Arbejdsmappen har mindre ledig plads, end workeren har brug for.",
  "transcoding.health.ffmpegMissing": "ffmpeg blev ikke fundet.",
  "transcoding.health.noUsableEncoder":
    "Workerens ffmpeg tilbyder ingen encoder, Scryer kan bruge.",
  "transcoding.health.hardwareOnlyWithoutHardwareEncoder":
    "Workeren er sat til kun at bruge hardware, men ingen hardware-encoder bestod sin test.",
  "transcoding.health.clockSkew":
    "Workerens ur afviger fra Scryers med mere, end forbindelsen tillader.",
  "transcoding.health.sourceGuardUnavailable":
    "Workeren kunne ikke sikre, hvordan ffmpeg læser kildefiler, så den tager ingen jobs.",
  "transcoding.health.ffmpegTooOld":
    "Workerens ffmpeg {{release}} er ældre end {{minimum}}, den ældste udgivelse Scryer bruger, så den får ingen jobs.",
  "transcoding.health.ffmpegReleaseUnknown":
    "Workerens ffmpeg oplyser intet udgivelsesnummer. Scryer kræver ffmpeg {{minimum}} eller nyere, så den får ingen jobs.",
  "transcoding.workers.title": "Workers",
  "transcoding.workers.help":
    "En worker er en maskine, der kører ffmpeg-kodninger for Scryer. Registrer en her, og giv den derefter dens token.",
  "transcoding.workers.empty": "Ingen workers registreret.",
  "transcoding.workers.register": "Registrer worker",
  "transcoding.workers.registerHelp":
    "Navngiv workeren. Scryer viser derefter én gang et token til at tilslutte den.",
  "transcoding.workers.tokenTitle": "Token til {{name}}",
  "transcoding.workers.tokenHelp":
    "Giv dette token til workeren for at tilslutte den. Det vises kun nu, virker én gang og udløber, hvis det ikke bruges.",
  "transcoding.workers.enrolmentHelp":
    "Giv denne tilmeldingsstreng til workeren for at tilslutte den. Den indeholder Scryers forbindelsesadresse, fingeraftrykket af dens nøgle og et token. Den vises kun nu, virker én gang og udløber, hvis den ikke bruges.",
  "transcoding.workers.linkNotListening":
    "Worker-forbindelsen lytter ikke, så kun tokenet vises. Angiv SCRYER_TRANSCODE_LINK_BIND og SCRYER_TRANSCODE_LINK_ADDRESS, og genstart Scryer for at udstede tilmeldingsstrenge.",
  "transcoding.workers.connected": "Tilsluttet",
  "transcoding.workers.disconnected": "Ikke tilsluttet",
  "transcoding.workers.tokenExpires": "Tokenet udløber {{time}}",
  "transcoding.workers.lastSeen": "Sidst set {{time}}",
  "transcoding.workers.busy": "Koder",
  "transcoding.workers.idle": "Ledig",
  "transcoding.workers.takesNoJobs": "Får ingen jobs",
  "transcoding.workers.rename": "Omdøb",
  "transcoding.workers.revoke": "Tilbagekald",
  "transcoding.workers.revokeTitle": "Tilbagekald {{name}}?",
  "transcoding.workers.revokeHelp":
    "Workeren kan ikke længere oprette forbindelse. Den bliver på denne liste, indtil du fjerner den.",
  "transcoding.workers.removeTitle": "Fjern {{name}}?",
  "transcoding.workers.removeHelp":
    "Workeren fjernes fra denne liste og kan ikke længere oprette forbindelse.",
  "transcoding.workers.runtime": "Kører som",
  "transcoding.workers.runtime.CONTAINER": "Container",
  "transcoding.workers.runtime.NATIVE": "Native",
  "transcoding.workers.runtime.UNKNOWN": "Ukendt",
  "transcoding.workers.status.REVOKED": "Tilbagekaldt",
  "transcoding.workers.status.AWAITING_ENROLMENT": "Venter på tilslutning",
  "transcoding.workers.status.ENROLMENT_EXPIRED": "Tokenet er udløbet",
  "transcoding.workers.status.NEVER_CONNECTED":
    "Tilsluttet, ikke meldt ind endnu",
  "transcoding.workers.status.SEEN": "Meldt ind",
  "transcoding.workers.system": "System",
  "transcoding.workers.cpu": "CPU",
  "transcoding.workers.cpuWithThreads": "{{model}} ({{threads}} tråde)",
  "transcoding.workers.memory": "Hukommelse",
  "transcoding.workers.scratch": "Arbejdsplads",
  "transcoding.workers.scratchFreeOfTotal": "{{free}} ledig af {{total}}",
  "transcoding.workers.ffmpeg": "ffmpeg",
  "transcoding.workers.ffmpegFound": "Fundet",
  "transcoding.workers.ffmpegNotFound": "Ikke fundet",
  "transcoding.workers.ffmpegNoRelease": "Intet udgivelsesnummer",
  "transcoding.workers.ffmpegSource.BUNDLED": "Medfølger workeren",
  "transcoding.workers.ffmpegSource.OPERATOR":
    "Valgt i workerens indstillinger",
  "transcoding.workers.ffmpegSource.PATH": "Fundet på systemstien",
  "transcoding.workers.ffmpegSource.JELLYFIN": "Jellyfin-build",
  "transcoding.workers.ffmpegSource.UNKNOWN": "Ukendt kilde",
  "transcoding.workers.encoders": "Encodere",
  "transcoding.workers.hardwareEncoders": "Hardware-encodere",
  "transcoding.workers.standing.current": "Opdateret",
  "transcoding.workers.standing.behind": "Opdatering tilgængelig: {{version}}",
  "transcoding.workers.standing.behindUnknown": "Opdatering tilgængelig",
  "transcoding.workers.standing.refused":
    "For gammel til at oprette forbindelse; opdater den",
  "transcoding.workers.standing.tooNew":
    "For ny til denne Scryer; opdater Scryer",
  "transcoding.workers.standing.latestUnknown": "Seneste version ukendt",
  "transcoding.refusal.tooManyParkedJobs":
    "Får ingen jobs: denne worker har for mange parkerede jobs. Frigiv dem, så den kan tage jobs igen.",
  "transcoding.refusal.parkedAfterFailedPasses":
    "Får ingen jobs: denne worker fejlede flere gennemløb i træk på forskellige jobs. Den får jobs igen efter sin næste indmelding.",
  "transcoding.refusal.subtitleUnsupported":
    "Denne fil har et undertekstspor, som en transkodning ikke kan overføre: TTML, tekst-tv eller et format, Scryer ikke kender.",
  "transcoding.notice.losesHdr10Plus":
    "Kodningen udelader kildens dynamiske HDR10+-metadata og beholder kun HDR10.",
  "transcoding.notice.losesEmbeddedCaptions":
    "Kodningen udelader de undertekster for hørehæmmede, der ligger i kildens video ({{standards}}).",
  "transcoding.notice.coverNotCarried":
    "Kildens forsidebilleder overføres ikke til outputtet.",
  "transcoding.notice.interlacedSource":
    "Kildevideoen er interlaced ({{fieldOrder}}); kodningen deinterlaces ikke.",
  "transcoding.notice.hdrColourIncomplete":
    "HDR-kilden udelader en del af sin farvebeskrivelse ({{missing}}); kodningen skriver kun det, kilden angiver.",
  "transcoding.notice.hdrMasteringNotWritten":
    "Encoderen {{encoder}} får ingen HDR-mastering- eller lysniveau-metadata for denne kilde.",
  "transcoding.refusal.parkedJobNotFound":
    "Workeren har ikke længere dette parkerede job.",
  "transcoding.workers.parkedBadge": "Parkerede jobs: {{count}}",
  "transcoding.workers.parkedJobs": "Parkerede jobs",
  "transcoding.workers.parkedTitle": "Parkerede jobs på {{name}}",
  "transcoding.workers.parkedHelp":
    "Workeren har lagt disse jobs til side efter at have fejlet på dem på samme måde igen og igen. Frigiv et job, så det kan tages igen.",
  "transcoding.workers.parkedEmpty": "Denne worker har ingen parkerede jobs.",
  "transcoding.workers.parkedJob": "Job",
  "transcoding.workers.parkedJobGone": "Et job, der ikke længere findes",
  "transcoding.workers.parkedRun": "Kørsel",
  "transcoding.workers.parkedReason": "Årsag",
  "transcoding.workers.parkedStrikes": "Fejl i træk",
  "transcoding.workers.parkedAt": "Parkeret",
  "transcoding.workers.parkedRelease": "Frigiv",
  "transcoding.workers.parkedReleaseTitle": "Frigiv dette job?",
  "transcoding.workers.parkedReleaseHelp":
    "Jobbet tæller ikke længere imod {{name}}, og workeren kan tage det igen.",
  "transcoding.workers.parkedReason.panicLoop":
    "Workeren løb ind i en panic på den igen og igen.",
  "transcoding.workers.parkedReason.crashLoop":
    "Workeren gik ned på den igen og igen.",
  "transcoding.workers.parkedReason.unknown":
    "En årsag, som denne Scryer ikke kender.",
  "transcoding.workers.capabilities": "Funktioner",
  "transcoding.capabilities.title": "Funktioner for {{name}}",
  "transcoding.capabilities.help":
    "Hvad denne workers ffmpeg og hardware rapporterede ved sidste indmelding.",
  "transcoding.capabilities.none":
    "Denne worker har endnu ikke rapporteret sine funktioner.",
  "transcoding.capabilities.unavailable":
    "Workeren kunne ikke læse disse ffmpeg-oversigter: {{listings}}",
  "transcoding.capabilities.build": "ffmpeg-build",
  "transcoding.capabilities.licence": "Licens",
  "transcoding.capabilities.compiler": "Compiler",
  "transcoding.capabilities.libraries": "Biblioteker",
  "transcoding.capabilities.libraryBuiltLinked":
    "bygget {{built}}, kører {{linked}}",
  "transcoding.capabilities.configuration": "Configure-flag ({{count}})",
  "transcoding.capabilities.videoEncoders": "Videoencodere",
  "transcoding.capabilities.videoEncodersEmpty":
    "Denne ffmpeg har ingen af de videoencodere, Scryer bruger.",
  "transcoding.capabilities.hardware": "Hardware",
  "transcoding.capabilities.software": "Software",
  "transcoding.capabilities.bitDepths": "Bitdybder",
  "transcoding.capabilities.pixelFormats": "Pixelformater",
  "transcoding.capabilities.profiles": "Profiler",
  "transcoding.capabilities.hardwareDevices": "Enhedstyper",
  "transcoding.capabilities.gpus": "GPU'er",
  "transcoding.capabilities.gpusEmpty": "Ingen GPU fundet.",
  "transcoding.capabilities.driver": "Driver",
  "transcoding.capabilities.families": "Familier",
  "transcoding.capabilities.encodersPassed": "Encodere, der bestod",
  "transcoding.capabilities.decodersPassed": "Decodere, der bestod",
  "transcoding.capabilities.probes": "Hardwaretest",
  "transcoding.capabilities.probesEmpty":
    "Der blev ikke kørt nogen hardwaretest.",
  "transcoding.capabilities.probePassed": "Bestået",
  "transcoding.capabilities.probeFailed": "Mislykkedes",
  "transcoding.capabilities.probeKind.ENCODE": "Kodning",
  "transcoding.capabilities.probeKind.DECODE": "Afkodning",
  "transcoding.capabilities.probeFailure.DEVICE_MISSING": "Ingen enhed fundet",
  "transcoding.capabilities.probeFailure.SPAWN_FAILED":
    "ffmpeg kunne ikke starte",
  "transcoding.capabilities.probeFailure.EXITED_NON_ZERO":
    "ffmpeg afsluttede med en fejl",
  "transcoding.capabilities.probeFailure.TIMEOUT":
    "Tidsgrænsen blev overskredet",
  "transcoding.capabilities.probeFailure.NO_OUTPUT": "ffmpeg producerede intet",
  "transcoding.capabilities.probeFailure.UNKNOWN": "Ukendt årsag",
  "transcoding.capabilities.hwaccels": "Metoder til hardwareafkodning",
  "transcoding.capabilities.listings": "ffmpeg-oversigter",
  "transcoding.capabilities.decoders": "Decodere ({{count}})",
  "transcoding.capabilities.encoders": "Encodere ({{count}})",
  "transcoding.capabilities.demuxers": "Demuxere ({{count}})",
  "transcoding.capabilities.muxers": "Muxere ({{count}})",
  "transcoding.capabilities.filters": "Filtre ({{count}})",
  "transcoding.capabilities.bitstreamFilters": "Bitstream-filtre ({{count}})",
  "transcoding.capabilities.inputProtocols": "Inputprotokoller ({{count}})",
  "transcoding.capabilities.outputProtocols": "Outputprotokoller ({{count}})",
  "transcoding.capabilities.licence.LGPL21_OR_LATER": "LGPL 2.1 eller nyere",
  "transcoding.capabilities.licence.LGPL3_OR_LATER": "LGPL 3 eller nyere",
  "transcoding.capabilities.licence.GPL2_OR_LATER": "GPL 2 eller nyere",
  "transcoding.capabilities.licence.GPL3_OR_LATER": "GPL 3 eller nyere",
  "transcoding.capabilities.licence.NONFREE":
    "Ikke-fri: må ikke videredistribueres",
  "transcoding.capabilities.listing.DECODERS": "Decodere",
  "transcoding.capabilities.listing.ENCODERS": "Encodere",
  "transcoding.capabilities.listing.ENCODER_HELP": "Encoderdetaljer",
  "transcoding.capabilities.listing.HWACCELS": "Metoder til hardwareafkodning",
  "transcoding.capabilities.listing.DEMUXERS": "Demuxere",
  "transcoding.capabilities.listing.MUXERS": "Muxere",
  "transcoding.capabilities.listing.FILTERS": "Filtre",
  "transcoding.capabilities.listing.BITSTREAM_FILTERS": "Bitstream-filtre",
  "transcoding.capabilities.listing.PROTOCOLS": "Protokoller",
  "transcoding.capabilities.listing.BUILD_CONF": "Build-konfiguration",
  "transcoding.capabilities.listing.UNKNOWN": "Ukendt oversigt",
  "transcoding.capabilities.vendor.virtio": "Virtuel GPU",
  "error.reason.INTEGRATION_PROXY_CONFIG_USED_BY_TRANSCODE_SSH_HOSTS":
    "SSH-transkodningsværter nås via denne proxy.",
  "error.reason.INTEGRATION_PROXY_CONFIG_USED_BY_ENABLED_TRANSCODE_SSH_HOSTS":
    "Aktiverede SSH-transkodningsværter nås via denne proxy.",
  "error.proxyUsedByTranscodeSshHostsNamed":
    "SSH-transkodningsværten {{name}} nås via denne proxy. Vælg en anden proxy til den, eller fjern den først.",
  "error.proxyUsedByEnabledTranscodeSshHostsNamed":
    "Den aktiverede SSH-transkodningsvært {{name}} nås via denne proxy. Slå den fra, eller vælg en anden proxy til den først.",
  "transcoding.refusal.mappingTooMany":
    "En worker eller SSH-vært kan højst have {{max}} lagertilknytninger.",
  "transcoding.refusal.mappingPathRequired":
    "Tilknytning {{row}}, {{side}}: angiv en sti.",
  "transcoding.refusal.mappingPathTooLong":
    "Tilknytning {{row}}, {{side}}: stien er længere end {{max}} tegn.",
  "transcoding.refusal.mappingPathNotAbsolute":
    "Tilknytning {{row}}, {{side}}: angiv en fuld sti, der starter fra roden af et drev eller en deling.",
  "transcoding.refusal.mappingPathInvalid":
    "Tilknytning {{row}}, {{side}}: dette er ikke en sti, der kan tilknyttes.",
  "transcoding.refusal.mappingDuplicate":
    "Tilknytning {{row}} tilknytter en Scryer-sti, som en anden tilknytning allerede tilknytter.",
  "transcoding.refusal.sshHostNameTaken":
    "Der findes allerede en SSH-vært med dette navn.",
  "transcoding.refusal.sshHostNotFound": "Denne SSH-vært findes ikke længere.",
  "transcoding.refusal.sshHostLimitReached":
    "Du kan højst tilføje {{max}} SSH-værter.",
  "transcoding.refusal.sshHostProxyRequired":
    "Vælg den SSH-tunnelproxy, denne vært skal nås via.",
  "transcoding.refusal.sshHostProxyNotFound": "Den proxy findes ikke længere.",
  "transcoding.refusal.sshHostProxyNotSshTunnel":
    "En SSH-vært nås via en SSH-tunnelproxy. Vælg en.",
  "transcoding.refusal.sshHostProxyDisabled":
    "Slå proxyen til, før du slår denne vært til.",
  "transcoding.refusal.sshHostFfmpegPathInvalid":
    "Angiv et programnavn, f.eks. ffmpeg, eller en fuld sti på højst {{max}} tegn.",
  "transcoding.refusal.sshHostScratchDirRequired":
    "Angiv en mappe på værten til kodningsoutput.",
  "transcoding.refusal.sshHostScratchDirInvalid":
    "Arbejdsmappen skal være en fuld sti på værten, højst {{max}} tegn.",
  "transcoding.refusal.sshHostProxyUnusable":
    "Denne værts proxy mangler en indstilling, Scryer skal bruge for at oprette forbindelse. Kontrollér proxyen.",
  "transcoding.refusal.sshHostKeyMismatch":
    "Værtens SSH-nøgle svarer ikke til den nøgle, der er fastlåst på dens proxy.",
  "transcoding.refusal.sshHostConnectFailed":
    "Scryer kunne ikke oprette forbindelse til værten.",
  "transcoding.refusal.sshHostAuthFailed":
    "Værten accepterede ikke proxyens bruger og nøgle.",
  "transcoding.refusal.sshHostExecRefused":
    "Værten nægtede at køre kommandoen.",
  "transcoding.refusal.sshHostForwardRefused":
    "Værten nægtede at videresende en port.",
  "transcoding.refusal.sshHostForwardTimedOut":
    "Portvideresendelsen åbnede ikke i tide.",
  "transcoding.refusal.sshHostChannelClosed":
    "Værten lukkede kommandoen, før den var færdig.",
  "transcoding.refusal.sshHostConnectionLost":
    "Forbindelsen til værten blev afbrudt.",
  "transcoding.refusal.sshHostFfmpegNotFound":
    "ffmpeg blev ikke fundet på den konfigurerede sti.",
  "transcoding.refusal.sshHostFfmpegNotExecutable":
    "ffmpeg-stien findes, men kan ikke køres.",
  "transcoding.refusal.sshHostFfmpegExited":
    "ffmpeg sluttede med afslutningsstatus {{status}}.",
  "transcoding.refusal.sshHostFfmpegSignalled":
    "ffmpeg blev stoppet af signalet {{signal}}.",
  "transcoding.refusal.sshHostFfmpegNoVersion": "ffmpeg oplyste ingen version.",
  "transcoding.refusal.sshHostProbeOutputTooLarge":
    "En testkommando udskrev mere end {{max}} byte.",
  "transcoding.refusal.sshHostProbeTimedOut":
    "Testen blev ikke færdig inden for {{seconds}} sekunder.",
  "transcoding.refusal.sshHostScratchDirMissing":
    "Arbejdsmappen findes ikke på værten.",
  "transcoding.refusal.sshHostScratchDirNotWritable":
    "Scryer kan ikke skrive til arbejdsmappen på værten.",
  "transcoding.refusal.sshHostScratchDirUnsafe":
    "Arbejdsmappen må ikke indeholde % eller kontroltegn.",
  "transcoding.refusal.sshHostScratchDirUnverified":
    "Scryer kunne ikke bekræfte, at den kan oprette filer i arbejdsmappen på værten.",
  "transcoding.refusal.sshHostFfmpegTooOld":
    "Værtens ffmpeg er for gammel til transkodning, eller dens udgivelse kan ikke læses.",
  "transcoding.refusal.sshHostShellUnsupported":
    "Værtens login-shell kørte ikke en testkommando rent. Det skal være en POSIX-shell, hvis opstartsfiler ikke udskriver noget.",
  "transcoding.refusal.sshHostOsUnsupported":
    "SSH-transkodning understøtter kun Linux og andre POSIX-værter. Windows-værter understøttes endnu ikke.",
  "transcoding.refusal.sshHostRunSideWriteFailed":
    "Scryer kunne ikke skrive det output, værtens ffmpeg sendte tilbage, så kørslen blev stoppet.",
  "transcoding.refusal.sshHostRunDirUnusable":
    "Jobbets kørselsmappe på værten kunne ikke åbnes.",
  "transcoding.refusal.sshHostRunPidFileUnwritable":
    "Scryer kunne ikke registrere kørslens ffmpeg i værtens arbejdsmappe, så kørslen blev stoppet, før den begyndte.",
  "transcoding.refusal.sshHostRunTimedOut":
    "En kommando på værten blev ikke færdig i tide.",
  "transcoding.refusal.sshHostAnswerUnreadable":
    "En kommando på værten gav et svar, Scryer ikke kunne læse.",
  "transcoding.refusal.sshHostPriorRunUnverified":
    "En proces kører stadig under det id, en tidligere kørsel registrerede, og Scryer kan ikke bekræfte, at det er den kørsels ffmpeg. Den blev ladt i fred, og ingen kørsel starter på værten, før den slutter.",
  "transcoding.refusal.sshHostPriorRunStuck":
    "En tidligere kørsels ffmpeg kører stadig på værten og stoppede ikke, da den blev bedt om det.",
  "transcoding.refusal.sshHostScratchLow":
    "Værtens arbejdsmappe har mindre ledig plads, end en kørsel kræver. Jobbet venter, indtil der er frigjort plads.",
  "transcoding.refusal.sshHostRunScratchFull":
    "Værtens arbejdsmappe løb tør for plads under kørslen, så kørslen blev stoppet.",
  "transcoding.refusal.sshHostRunStalled":
    "Værtens ffmpeg gjorde ingen fremskridt for længe, så kørslen blev stoppet.",
  "transcoding.refusal.sshHostForwardUnavailable":
    "Værten kunne ikke læse kilden via SSH-forbindelsen.",
  "transcoding.refusal.sshHostMappedSourceDiffers":
    "Den tilknyttede kilde på værten er ikke den samme fil, som Scryer har, så kilden blev i stedet læst via SSH-forbindelsen.",
  "transcoding.refusal.sshHostMappedSourceUnreadable":
    "Den tilknyttede kilde kunne ikke læses på værten, så kilden blev i stedet læst via SSH-forbindelsen.",
  "transcoding.refusal.sshHostReadinessNotChecked":
    "Dette resultat blev gemt, før parathedstjekkene fandtes. Test værten igen.",
  "transcoding.mappings.open": "Lagertilknytninger",
  "transcoding.mappings.title": "Lagertilknytninger for {{name}}",
  "transcoding.mappings.help":
    "Når denne maskine har Scryers medielager monteret, så tilknyt hver mappe, som Scryer ser den, til den samme mappe, som denne maskine ser den. Kodninger læser så filen der i stedet for at sende den over forbindelsen.",
  "transcoding.mappings.checkHelp":
    "Før en tilknyttet fil bruges, kontrollerer maskinen, at det er den samme fil, som Scryer har. Hvis den afviger eller ikke kan læses, sendes filen over forbindelsen i stedet.",
  "transcoding.mappings.empty":
    "Ingen lagertilknytninger. Filer sendes over forbindelsen.",
  "transcoding.mappings.add": "Tilføj tilknytning",
  "transcoding.mappings.removeRow": "Fjern tilknytning {{row}}",
  "transcoding.mappings.scryerPath": "Sti i Scryer",
  "transcoding.mappings.hostPath": "Sti på denne maskine",
  "transcoding.mappings.path": "Sti",
  "transcoding.threads.open": "CPU-tråde",
  "transcoding.threads.openCount": "CPU-tråde: {{count}}",
  "transcoding.threads.title": "CPU-tråde for {{name}}",
  "transcoding.threads.help":
    "Hvor mange CPU-tråde denne maskine giver en kodning til afkodning, filtre og softwarekodning. SVT-AV1 angiver sin parallelitet i niveauer i stedet for tråde, så med den er antallet omtrentligt.",
  "transcoding.threads.olderWorker":
    "En worker, der er for gammel til at læse denne indstilling, kører sine kodninger uden den.",
  "transcoding.threads.automatic":
    "Automatisk: hver del af kodningen vælger for denne maskine",
  "transcoding.threads.count": "Angiv et antal tråde",
  "transcoding.threads.countLabel": "Tråde",
  "transcoding.refusal.threadsOutOfBounds":
    "Angiv et antal tråde fra 1 til {{max}}.",
  "transcoding.refusal.threadsCountMismatch":
    "Vælg automatisk, eller angiv et helt antal tråde.",
  "transcoding.sshHosts.title": "SSH-værter",
  "transcoding.sshHosts.help":
    "En maskine, Scryer når via en SSH-tunnelproxy for at køre ffmpeg. Hver vært kører én kodning ad gangen, ligesom en worker.",
  "transcoding.sshHosts.add": "Tilføj SSH-vært",
  "transcoding.sshHosts.edit": "Rediger SSH-vært",
  "transcoding.sshHosts.empty": "Der er ikke tilføjet nogen SSH-værter.",
  "transcoding.sshHosts.noProxies":
    "En SSH-vært nås via en SSH-tunnelproxy, og der er endnu ikke sat nogen op.",
  "transcoding.sshHosts.openProxies": "Opsæt proxyer",
  "transcoding.sshHosts.enabledFor": "{{name}} aktiveret",
  "transcoding.sshHosts.through": "Via {{proxy}}",
  "transcoding.sshHosts.proxyMissing": "en proxy, der ikke længere findes",
  "transcoding.sshHosts.proxyMissingHelp":
    "Den proxy, denne vært brugte, findes ikke længere. Rediger værten, og vælg en anden.",
  "transcoding.sshHosts.proxyOffHelp":
    "Denne værts proxy er slået fra, så værten bruges ikke.",
  "transcoding.sshHosts.dialogHelp":
    "Scryer opretter forbindelse med proxyens egen bruger, nøgle og fastlåste værtsnøgle.",
  "transcoding.sshHosts.proxy": "SSH-tunnelproxy",
  "transcoding.sshHosts.proxyPlaceholder": "Vælg en proxy",
  "transcoding.sshHosts.proxyOffOption": "{{name}} (fra)",
  "transcoding.sshHosts.proxyHelp": "Kun SSH-tunnelproxyer vises.",
  "transcoding.sshHosts.ffmpegPath": "ffmpeg-sti",
  "transcoding.sshHosts.ffmpegPathHelp":
    "Et programnavn på værtens PATH eller en fuld sti. Lad være tom for ffmpeg.",
  "transcoding.sshHosts.scratchDir": "Arbejdsmappe",
  "transcoding.sshHosts.scratchDirHelp":
    "En mappe på værten, hvor kodninger skriver deres output.",
  "transcoding.sshHosts.removeTitle": "Fjern {{name}}?",
  "transcoding.sshHosts.removeHelp":
    "Værten og dens lagertilknytninger fjernes fra denne liste. Intet på værten ændres.",
  "transcoding.sshHosts.test": "Test",
  "transcoding.sshHosts.capabilitiesHelp":
    "Hvad denne værts ffmpeg rapporterede, da den sidst blev testet: dens build, oversigter og encoderindstillinger. Hardware undersøges ikke på SSH-værter.",
  "transcoding.sshHosts.neverTested": "Ikke testet endnu.",
  "transcoding.sshHosts.forwardUnavailable":
    "Kan ikke åbne en videresendelse på dens loopback-adresse ({{address}}), så den kører kun jobs, hvis kilde er tilknyttet på den. {{cause}}",
  "transcoding.sshHosts.forwardRefusedCause":
    "Dens SSH-server afviste videresendelsen: kontrollér, at AllowTcpForwarding tillader fjernvideresendelse for denne bruger.",
  "transcoding.sshHosts.lastTestPassed":
    "Seneste test bestået {{time}}: {{version}}",
  "transcoding.sshHosts.lastTestFailed":
    "Seneste test mislykkedes {{time}}: {{problem}}",
  "transcoding.sshHosts.scratchNotChecked":
    "Arbejdsmappen kunne ikke kontrolleres.",
  "transcoding.sshHosts.readiness.title": "Parathedstjek",
  "transcoding.sshHosts.readiness.notChecked": "Ikke kontrolleret",
  "transcoding.sshHosts.readiness.connection": "Forbindelse",
  "transcoding.sshHosts.readiness.connected": "Tilsluttet",
  "transcoding.sshHosts.readiness.notConnected": "Ikke tilsluttet",
  "transcoding.sshHosts.readiness.ffmpeg": "ffmpeg",
  "transcoding.sshHosts.readiness.ffmpegNotFound": "Ikke fundet",
  "transcoding.sshHosts.readiness.encodersListed":
    "Videoencodere i oversigten: {{encoders}}",
  "transcoding.sshHosts.readiness.noEncodersListed":
    "Ingen videoencodere i oversigten.",
  "transcoding.sshHosts.readiness.listingsUnread":
    "Oversigter, der ikke er læst: {{listings}}",
  "transcoding.sshHosts.readiness.scratchSpace": "Ledig plads i arbejdsmappen",
  "transcoding.sshHosts.readiness.scratchSpaceOk":
    "{{free}} ledig, minimum {{floor}}",
  "transcoding.sshHosts.readiness.scratchSpaceLow":
    "{{free}} ledig, under minimummet på {{floor}}",
  "transcoding.sshHosts.readiness.scratchSpaceUnread": "Kunne ikke læses",
};

export default da;

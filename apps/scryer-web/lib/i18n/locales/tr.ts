import type { LocaleDictionary } from "../types";

const tr: LocaleDictionary = {
  "settings.defaultMonitorType": "Yeni yapımlar için varsayılan takip",
  "settings.defaultMonitorTypeHelp":
    "Bir yapım eklenirken veya istenirken ilk seçim. Mevcut yapımlar ve liste abonelikleri değişmez.",
  "settings.libraryDefaultTitleTags": "Yeni yapımlar için etiketler",
  "settings.libraryDefaultTitleTagsHelp":
    "Bu kitaplığa elle, bir listeden veya bir isteğin onaylanmasıyla eklenen her yapıma eklenir. Kitaplık taramasıyla bulunan yapımlar ve zaten burada olanlar değişmez.",
  "settings.oauthJellyfinCallbackCopied":
    "Jellyfin geri çağırma URL'si kopyalandı.",
  "settings.oauthClientIdCopied": "OAuth istemci kimliği kopyalandı.",
  "status.copyFailedSelected":
    "Kopyalanamadı. Metin seçili; Ctrl+C veya ⌘C tuşlarına basın.",
  "status.copyFailed": "Kopyalanamadı: tarayıcı pano erişimini reddetti.",
  "pendingImports.conflict.returnToConflicts": "Klasör çakışmalarına dön",
  "error.reason.LIBRARY_RENAME_ADDITIONAL_FOLDER_MOVE_BLOCKED":
    "Bu klasör yeniden adlandırması ek bir film dosyasını yapım klasörünün dışında bırakır. Klasör adını koruyun ya da yeniden adlandırmadan önce yapımı ek dosyalarıyla birlikte taşıyın.",
  "pendingImports.conflict.taskMissing":
    "Bu çözüm görevi artık yok. Konum işlemleri için Etkinlik'e bakın ya da bu ilerleme panelini kapatın.",
  "pendingImports.conflict.hideProgress": "İlerlemeyi gizle",
  "pendingImports.conflict.showFiles": "Dosyaları göster",
  "pendingImports.conflict.sampledFiles":
    "Yolların yalnızca bir örneği gösteriliyor; sayılar tüm dosyaları içerir.",
  "pendingImports.conflict.ownershipHelp":
    "Bu yapım şu klasörün zaten sahibi: {{folder}}. Klasörlerini düzenlemek için Tümünü sahiplen veya Birini tut seçeneğini önizleyin ya da bu klasör başka bir yapıma aitse Eşleşmeyi düzelt'i kullanın.",
  "error.reason.LOCATION_CONFLICT_SELECTION_INVALID":
    "Çözülecek bekleyen klasör çakışmalarını seçin.",
  "error.reason.LOCATION_CONFLICT_NOT_FOUND":
    "Seçilen bir çakışma artık yok. Sayfayı yenileyin.",
  "error.reason.LOCATION_CONFLICT_UNSUPPORTED":
    "Bu çakışma bu iş akışıyla çözülemez.",
  "error.reason.LOCATION_CONFLICT_PATH_MISSING":
    "Bir çakışma dosyası veya klasörü artık yok. Erişimi geri yükleyin ya da kitaplığı yeniden tarayın.",
  "error.reason.LOCATION_CONFLICT_PATH_NOT_DIRECTORY":
    "Bir çakışma klasörü yolu dizin yerine bir dosyayı gösteriyor.",
  "error.reason.LOCATION_CONFLICT_PATH_PERMISSION_DENIED":
    "Scryer'ın bir çakışma dosyasını veya klasörünü okuma izni yok.",
  "error.reason.LOCATION_CONFLICT_PATH_IO_FAILED":
    "Bir çakışma dosyası veya klasörü okunamadı. Depolama erişimini denetleyin ve önizlemeyi yenileyin.",
  "error.reason.LOCATION_CONFLICT_PLAN_FAILED":
    "Çakışma önizlemesi hazırlanamadı. Önizlemeyi yenileyin ve hâlâ başarısız olursa sunucu günlüklerini denetleyin.",
  "pendingImports.conflict.actionableCount":
    "{{failed}} tanesi çözülemez ve atlanacak.",
  "error.reason.LOCATION_CONFLICT_FOLDER_UNSAFE":
    "Bir klasör izin verilen köklerin dışında ya da güvenle erişilemiyor.",
  "error.reason.LOCATION_CONFLICT_OWNERSHIP_CHANGED":
    "Klasör sahipliği değişti. Önizlemeyi yenileyin.",
  "error.reason.LOCATION_CONFLICT_MEDIA_MISSING":
    "Bu çakışmayı çözmek için gereken medya eksik.",
  "error.reason.LOCATION_CONFLICT_PLAN_CHANGED":
    "Dosyalar veya klasör sahipliği değişti. Uygulamadan önce önizlemeyi yenileyin.",
  "error.reason.LOCATION_CONFLICT_PERMANENT_CONFIRMATION_REQUIRED":
    "Devam etmeden önce listelenen kalıcı silmeleri onaylayın.",
  "error.reason.LOCATION_CONFLICT_FILE_CHANGED":
    "Önizlemeden sonra bir dosya değişti. Önizlemeyi yenileyin.",
  "error.reason.LOCATION_CONFLICT_RECYCLE_UNAVAILABLE":
    "Geri dönüşüm hedefi kullanılamıyor. Erişimi geri yükleyip yeniden deneyin.",
  "error.reason.LOCATION_CONFLICT_FOLDER_HOLDS_OTHER_WORKS":
    "Bir çakışma klasöründe başka bir yapımı belirten bir film var. Her filmi kendi klasörüne taşıyın, sonra önizlemeyi yenileyin.",
  "error.reason.LOCATION_CONFLICT_MULTI_PART_MEDIA":
    "Bu yapım parçalara bölünmüş, bu yüzden tek bir dosyayı tutmak diğerlerini kaldırır. Bunun yerine Tümünü sahiplen'i kullanın.",
  "pendingImports.conflict.select": "Çakışmayı seç",
  "pendingImports.conflict.adoptAll": "Tümünü sahiplen",
  "pendingImports.conflict.keepOne": "Birini tut",
  "pendingImports.conflict.title": "Klasör çakışmalarını çöz",
  "pendingImports.conflict.policy": "Medya ilkesi",
  "pendingImports.conflict.leftovers": "Kalan dosyalar",
  "pendingImports.conflict.preserveAll": "Tüm dosyaları koru",
  "pendingImports.conflict.mediaOnly": "Yalnızca medya dosyalarını koru",
  "pendingImports.conflict.preview": "Önizlemeyi yenile",
  "pendingImports.conflict.sampled":
    "Bu bir örnektir. Sayılar seçimin tamamını içerir.",
  "pendingImports.conflict.titleColumn": "Yapım",
  "pendingImports.conflict.primary": "Ana dosya",
  "pendingImports.conflict.moveBytes": "Taşınacak",
  "pendingImports.conflict.recycleBytes": "Geri dönüşüme gidecek",
  "pendingImports.conflict.leftoverFiles": "Kalan dosyalar",
  "pendingImports.conflict.renamedFiles": "{{count}} yeniden adlandırıldı",
  "pendingImports.conflict.filesBytes": "{{count}} dosya · {{bytes}}",
  "pendingImports.conflict.apply": "Çözümü uygula",
  "pendingImports.conflict.permanentTitle":
    "Dosyalar kalıcı olarak silinsin mi?",
  "pendingImports.conflict.permanentDescription":
    "Geri dönüşüm kutusu yapılandırılmamış. Önizlenen {{count}} dosya ({{bytes}}) kalıcı olarak silinecek. Bu geri alınamaz.",
  "pendingImports.conflict.permanentConfirm": "Kalıcı olarak sil",
  "pendingImports.conflict.previewFailed":
    "Bu çakışmalar önizlenemedi. Yeniden deneyin.",
  "pendingImports.conflict.applyFailed":
    "Çakışma çözümü başlatılamadı. Önizlemeyi yenileyip yeniden deneyin.",
  "pendingImports.conflict.progress":
    "{{total}} çakışmanın {{settled}} tanesi çözüldü; {{failed}} tanesi başarısız oldu.",
  "pendingImports.conflict.completed":
    "Çözüm bitti: {{total}} çakışmanın {{settled}} tanesi çözüldü; {{failed}} tanesi başarısız oldu.",
  "pendingImports.conflict.progressUnavailable":
    "İlerleme geçici olarak kullanılamıyor. Arka plan görevi devam edebilir; Etkinlik'e bakın.",
  "pendingImports.conflict.operation": "İşlemi görüntüle: {{id}}",
  "pendingImports.conflict.selectPage": "Bu sayfadaki çakışmaları seç",
  "pendingImports.conflict.selected": "{{count}} seçili",
  "pendingImports.conflict.selectedConflicts":
    "{{count}} tanesi klasör çakışması",
  "pendingImports.conflict.resolveSelected": "Seçilenleri çöz",
  "move.operationType.FOLDER_CONSOLIDATION": "Klasör birleştirme",
  "move.operationType.FOLDER_KEEP_ONE": "Tek klasörü tut",
  "settings.copyVerificationTitle": "Kopyalama doğrulaması",
  "settings.copyVerificationScope":
    "İndirme istemcisinden içe aktarmalara ve kitaplık ile kök taşımalarına uygulanır. Varsayılan Hızlı'dır. Silmeyi planladığınız bir diskten taşırken Tam'ı seçin.",
  "error.reason.MEDIA_UNVERIFIED_REPLACEMENT":
    "Medya doğrulanamadı, bu yüzden mevcut bir kitaplık dosyasının yerini alamaz.",
  "error.reason.MEDIA_REFERENCES_REQUIRE_REVIEW":
    "Bu oynatma listesi veya eşlik eden dosya başka dosyalara bağlı olabileceğinden incelenmesi gerekiyor.",
  "error.reason.MEDIA_PROBE_IO_FAILED":
    "Medya okunamadı. Kaynağa erişimi denetleyip yeniden deneyin.",
  "error.reason.MEDIA_PROBE_MALFORMED":
    "Medya yapısı bozuk. İçe aktarmadan önce kaynak dosyayı inceleyin.",
  "error.reason.MEDIA_PROBE_ENCRYPTED": "Medya şifreli ve doğrulanamadı.",
  "error.reason.MEDIA_PROBE_CONTAINER_TRUNCATED":
    "Dosya, kapsayıcısının bildirdiğinden kısa, bu yüzden bir kısmı eksik. İçe aktarma inceleme bekliyor.",
  "error.reason.MEDIA_PROBE_CONTAINER_TRUNCATED_DETAIL":
    "Kapsayıcı ({{structure}}) bitişi {{declaredEnd}} olarak bildiriyor, ancak dosya {{fileLength}}; eksik olan: {{missingBytes}}. İçe aktarma inceleme bekliyor.",
  "media.extentStructure.matroskaSegment": "Matroska segmenti",
  "media.extentStructure.matroskaSeekEntry": "Matroska seek girdisi",
  "media.extentStructure.mp4TopLevelBox": "MP4 üst düzey kutusu",
  "media.extentStructure.mp4SampleTable": "MP4 örnek tablosu",
  "media.extentStructure.riffSize": "RIFF başlık boyutu",
  "media.extentStructure.aviMovi": "AVI movi listesi",
  "media.extentStructure.aviIndex": "AVI dizini",
  "media.extentStructure.unknown": "bilinmeyen yapı",
  "error.reason.MEDIA_IMPORT_MATCHES_BAD_FILE":
    "Bu dosya yapım için kötü olarak işaretlenmiş, bu yüzden içe aktarılmadı.",
  "error.reason.MEDIA_BAD_FILE_LOOKUP_FAILED":
    "Yapımın kötü dosyaları denetlenemedi, bu yüzden içe aktarma inceleme bekliyor.",
  "error.reason.MEDIA_UPGRADE_REPLACES_BAD_FILE":
    "Bu, yapım için kötü olarak işaretlenmiş bir dosyanın yerini alır, bu yüzden inceleme bekliyor.",
  "error.reason.MEDIA_REMEDIATION_NOT_AVAILABLE":
    "Bu rapor seçilen işlem için uygun değil.",
  "error.reason.MEDIA_RECYCLE_FAILED": "Dosya silinemedi.",
  "error.reason.MEDIA_DETAILS_TOO_LONG":
    "Ayrıntılar çok uzun. En fazla 4096 karakter kullanın.",
  "error.reason.MEDIA_REASON_REQUIRES_DETAILS":
    "Neden Başka bir şey olduğunda sorunu açıklayın.",
  "error.reason.MEDIA_REASON_UNKNOWN": "Bu rapor nedeni tanınmıyor.",
  "error.reason.MEDIA_RECYCLE_HARDLINKED_FILE":
    "Bu dosyanın başka sabit bağlantıları var, bu yüzden silmek yer açmaz. Bunun yerine kötü olarak işaretleyin.",
  "error.reason.MEDIA_RECYCLE_HARDLINKED_DOWNLOAD_COPY":
    "Bu dosya indirme kopyasına sabit bağlantılı. İki adı da silin ya da iptal edin.",
  "error.reason.MEDIA_RECYCLE_UNSUPPORTED_PLATFORM":
    "Raporlanan bir dosyayı silmek bu platformda desteklenmiyor. Bunun yerine kötü olarak işaretleyin.",
  "error.reason.MEDIA_RESTORE_MATCHES_BAD_FILE":
    "Bu öğe, yapımı için kötü olarak işaretlenmiş bir dosya. Geri yükleyip işareti kaldırmak için onaylayın.",
  "error.reason.METADATA_GATEWAY_CLOCK_SKEW":
    "Sistem saatiniz 5 dakikadan fazla saptığı için Scryer üst veri ağ geçidine bağlanamıyor. Sistem saatinizi eşitleyin ve Scryer'ı yeniden başlatın.",
  "initialAuth.title": "Scryer erişimini ayarlayın",
  "initialAuth.description":
    "Devam etmeden önce bu kurulumun oturum açma gerektirip gerektirmeyeceğini seçin.",
  "initialAuth.choose": "Kullanıcılar Scryer'a nasıl erişmeli?",
  "initialAuth.passwordMode": "Yönetici parolası iste",
  "initialAuth.noAuthMode": "Kimlik doğrulama olmadan devam et",
  "initialAuth.environment":
    "Başlangıç ortamınız kullanılabilir kimlik doğrulama modunu kısıtlıyor.",
  "initialAuth.admin":
    "admin için parolayı ayarlayın. En az {{minLength}} karakter kullanın.",
  "initialAuth.password": "Yeni parola",
  "initialAuth.confirm": "Parolayı onayla",
  "initialAuth.mismatch": "Parolalar eşleşmiyor.",
  "initialAuth.acknowledge":
    "Kimlik doğrulamasız bu kuruluma ulaşabilen herkesin yönetici olarak işlem yapabileceğini anlıyorum. Mevcut ağ kısıtlamaları yine de geçerlidir.",
  "initialAuth.networkHeading": "Scryer'a kim ulaşabilir?",
  "initialAuth.networkLocal": "Yalnızca bu bilgisayar",
  "initialAuth.networkLocalBody": "localhost üzerinden ulaşılabilir.",
  "initialAuth.networkOther": "Diğer bilgisayarlar Scryer ile konuşabilir",
  "initialAuth.networkOtherBody":
    "Ağınızdaki diğer aygıtlar Scryer'a ulaşabilir. Yeniden başlatmadan sonra geçerli olur.",
  "initialAuth.networkContainer":
    "Ağ erişimini konteynerinizin yayımladığı bağlantı noktaları belirler.",
  "initialAuth.networkEnvironment":
    "Bu kurulum Scryer'ın adresini SCRYER_BIND ile sabitliyor.",
  "initialAuth.noAuthNetworkWarning":
    "Kimlik doğrulama olmadan, ağınızda Scryer'a ulaşabilen herkes tam yönetici erişimi alır ve diğer bilgisayarlardan kimlik doğrulamasız erişim kullanımdan kaldırılmaktadır. Diğer bilgisayarlar Scryer'ı kullanacaksa bunun yerine “Yönetici parolası iste” seçeneğini seçin.",
  "initialAuth.restartTitle": "Scryer'ı yeniden başlat",
  "initialAuth.restartBody":
    "Kurulum kaydedildi. Diğer bilgisayarlar Scryer yeniden başladıktan sonra ona ulaşabilir.",
  "initialAuth.restartNow": "Şimdi yeniden başlat",
  "initialAuth.restartLater": "Daha sonra yeniden başlat",
  "initialAuth.restarting": "Scryer yeniden başlatılıyor…",
  "initialAuth.restartUnreachable":
    "Scryer 45 saniyedir yanıt vermiyor. Sunucu çıktısını denetleyin, sonra bu sayfayı yeniden yükleyin.",
  "initialAuth.code": "Kurulum kodu",
  "initialAuth.codeHelp":
    "Tek kullanımlık kodu sunucu konsolunda veya konteyner/hizmet çıktısında bulun. Masaüstünde Scryer'ın veri klasöründeki logs/console.log dosyasını açın. Scryer'ı yeniden başlatmak kodu değiştirir.",
  "initialAuth.continue": "Parolayı kaydet ve devam et",
  "initialAuth.continueWithout": "Kimlik doğrulamasızlığı onayla ve devam et",
  "initialAuth.saving": "Kaydediliyor…",
  "initialAuth.loadFailed":
    "Kimlik doğrulama kurulum durumu yüklenemedi. Devam etmek için yeniden deneyin.",
  "initialAuth.retry": "Yeniden dene",
  "initialAuth.saveFailed": "Kimlik doğrulama kurulumu kaydedilemedi.",
  "initialAuth.required":
    "Devam etmeden önce kimlik doğrulama kurulumunu tamamlayın.",
  "initialAuth.alreadyCompleted":
    "Kimlik doğrulama kurulumu zaten tamamlandı. Devam etmek için yenileyin.",
  "initialAuth.replaceRequired":
    "Geçici yönetici parolasıyla oturum açın ve onu değiştirin.",
  "initialAuth.invalidCode":
    "Sunucu konsolundaki ya da masaüstünde Scryer'ın veri klasöründeki logs/console.log dosyasındaki kurulum kodunu girin.",
  "initialAuth.rateLimited":
    "Çok fazla yanlış kurulum kodu. Bir dakika bekleyip yeniden deneyin.",
  "initialAuth.modeConflict":
    "Bu seçim başlangıç ortamıyla veya verilen parolayla çakışıyor.",
  "initialAuth.acknowledgeRequired":
    "Kimlik doğrulama olmadan devam etmek istediğinizi onaylayın.",
  "initialAuth.sessionExpired":
    "Bu geçici oturumun süresi doldu. Devam etmek için yeniden oturum açın.",
  "initialAuth.replacementTitle": "Yeni bir parola seçin",
  "initialAuth.replacementDescription":
    "Oturum açma geçici bir yönetici parolası kullandı. Onu yalnızca sizin bildiğiniz farklı bir parolayla değiştirin.",
  "initialAuth.showPasswords": "Parolaları göster",
  "initialAuth.signOut": "Oturumu kapat",
  "error.reason.EXTERNAL_ACCOUNT_LINK_FAILED": "Dış hesap bağlanamadı.",
  "error.reason.CATALOG_TAG_INVALID": "Yapım etiketi geçersiz.",
  "error.reason.NETWORK_BIND_HOST_INVALID":
    "127.0.0.1 veya 192.168.1.20 gibi, bağlantı noktası olmadan bir IP adresi girin.",
  "error.reason.NETWORK_BIND_ENV_PINNED":
    "Bu kurulumda Scryer'ın adresini SCRYER_BIND ayarlıyor, bu yüzden burada değiştirilemez.",
  "error.reason.NETWORK_BIND_SAVE_AND_RESET":
    "Bir adres ya da varsayılanı seçin, ikisini birden değil.",
  "error.reason.NETWORK_RESTART_NOT_REQUIRED":
    "Scryer bu ağ ayarını zaten kullanıyor, bu yüzden yeniden başlatma gerekmiyor.",
  "error.reason.NETWORK_RESTART_UNAVAILABLE":
    "Scryer burada kendini yeniden başlatamıyor. Başlattığınız şekilde yeniden başlatın.",
  "error.reason.SETTINGS_DELAY_PROFILE_CATALOG_INVALID":
    "Gecikme profili kataloğu geçersiz.",
  "error.reason.SETTINGS_TRUSTED_PROXY_POLICY_INVALID":
    "Güvenilir proksi ilkesi geçersiz.",
  "error.reason.INTEGRATION_SEEDING_PROFILE_INVALID":
    "Gönderim profili geçersiz.",
  "error.reason.INTEGRATION_DOWNLOAD_FILES_DELETE_UNSUPPORTED":
    "Bu indirme istemcisi bir indirmenin dosyalarını silemez.",
  "error.reason.INTEGRATION_DOWNLOAD_FILES_IN_USE":
    "Bir içe aktarma bu indirmenin dosyalarını hâlâ kullanıyor. Dosyalar olmadan kaldırın ya da daha sonra yeniden deneyin.",
  "error.reason.INTEGRATION_DOWNLOAD_FILES_MAY_BE_LIBRARY_FILES":
    "Bu indirmenin dosyaları kitaplık dosyası olabilir veya öyledir, bu yüzden indirmeyle birlikte silinemez.",
  "error.reason.PLUGIN_DESCRIPTOR_SDK_INCOMPATIBLE":
    "Eklenti tanımlayıcısı bu SDK ile uyumsuz.",
  "error.reason.PLUGIN_DESCRIPTOR_HOST_PERMISSIONS_INVALID":
    "Eklenti tanımlayıcısı geçersiz ana makine izinleri istiyor.",
  "error.reason.HTTP_WEBSOCKET_API_KEY_UNSUPPORTED":
    "WebSocket bağlantıları için API anahtarları desteklenmiyor.",
  "error.reason.HTTP_WEBSOCKET_CLIENT_PROOF_REQUIRED":
    "Kimlik doğrulamasız WebSocket erişimi için Scryer web istemcisi kanıtı gerekir.",
  "error.reason.SETTINGS_LOCAL_TRUST_HOST_INVALID":
    "İzin verilen bir ana makine adı geçersiz. Şema, bağlantı noktası veya yol olmadan en fazla 64 ana makine adı girin.",
  "error.reason.SETTINGS_LOCAL_TRUST_HOSTS_WOULD_LOCK_OUT":
    "Bu liste bu sayfanın kullandığı ana makine adını içermiyor, bu yüzden kaydetmek bu sayfayı dışarıda bırakır. Önce o adı ekleyin.",
  "error.reason.SETTINGS_LOCAL_TRUST_PROXY_LIST_EMPTY":
    "Yönlendirilen adreslere yalnızca güvenilir proksilerden güvenmeden önce bir güvenilir proksi ekleyin.",
  "error.reason.HTTP_LOCAL_TRUST_HOST_NOT_ALLOWED":
    "Scryer'a izin verilen ana makine adları listesinde olmayan bir ana makine adıyla ulaşıldı.",
  "error.reason.PLUGIN_ARTIFACT_DESTINATION_FORBIDDEN":
    "Paket URL'si özel veya başka şekilde yasak bir hedefe çözümleniyor.",
  "error.reason.PLUGIN_ARTIFACT_HOST_UNAVAILABLE":
    "Paket ana makinesi çözümlenemedi.",
  "error.reason.INDEXER_CATEGORY_MISMATCH":
    "İndeksleyici kategorisi sürümün konusuyla eşleşmiyor.",
  "importHistory.skipReason.SCENE_SUBTITLE_PENDING":
    "Scene altyazıları hâlâ hazırlanıyor",
  "importHistory.skipReason.ALREADY_IMPORTED": "Zaten içe aktarıldı",
  "importHistory.skipReason.DUPLICATE_FILE": "Yinelenen dosya",
  "importHistory.skipReason.POST_DOWNLOAD_RULE_BLOCKED":
    "İndirme sonrası kuralı tarafından engellendi",
  "importHistory.skipReason.POLICY_MISMATCH":
    "İçe aktarma ilkesiyle eşleşmiyor",
  "importHistory.skipReason.UNRESOLVED_IDENTITY":
    "Yapımın kimliği çözümlenemedi",
  "importHistory.skipReason.UNPARSEABLE_EPISODE": "Bölüm belirlenemedi",
  "importHistory.skipReason.NO_VIDEO_FILES": "Video dosyası bulunamadı",
  "importHistory.skipReason.UNWANTED_EXECUTABLES":
    "İndirme istenmeyen çalıştırılabilir dosyalar içeriyor",
  "importHistory.skipReason.DOWNLOAD_IN_PROGRESS": "İndirme hâlâ sürüyor",
  "importHistory.skipReason.SOURCE_CHANGED": "Kaynak incelemeden sonra değişti",
  "importHistory.skipReason.SOURCE_UNAVAILABLE":
    "Kaynak geçici olarak kullanılamıyor",
  "importHistory.skipReason.DISK_FULL": "Yetersiz disk alanı",
  "importHistory.skipReason.PERMISSION_DENIED": "İzin reddedildi",
  "importHistory.skipReason.PASSWORD_REQUIRED": "Arşiv parolası gerekli",
  "importHistory.skipReason.ARCHIVE_EXTRACTION_PLUGIN_REQUIRED":
    "Arşiv çıkarıcı gerekli",
  "importHistory.skipReason.ARCHIVE_EXTRACTION_TIMED_OUT":
    "Arşiv çıkarma zaman aşımına uğradı",
  "importHistory.skipReason.ARCHIVE_EXTRACTION_BLOCKED":
    "Arşiv çıkarma, yeniden deneyene kadar engellendi",
  "importHistory.skipReason.TITLE_FOLDER_CONFLICT":
    "Yapım klasörü ilgi gerektiriyor",
  "error.reason.LIST_SOURCE_RATE_LIMITED":
    "Liste sağlayıcısı daha az istek istedi.",
  "error.reason.LIST_SOURCE_UNAVAILABLE": "Liste sağlayıcısına ulaşılamadı.",
  "error.reason.LIST_SOURCE_FAILED":
    "Sağlayıcı okunabilir bir liste döndürmedi.",
  "error.fallback.accountSecurityVerificationFailed":
    "Hesap güvenliği doğrulaması başarısız oldu.",
  "error.fallback.connectedAppCouldNotBeRevoked":
    "Bağlı uygulama iptal edilemedi.",
  "error.fallback.connectedAppsCouldNotBeLoaded":
    "Bağlı uygulamalar yüklenemedi.",
  "error.fallback.connectionFailed": "Bağlantı başarısız oldu",
  "error.fallback.connectionSucceededButProwlarrDiscoveryCouldNotStart":
    "Bağlantı başarılı, ancak Prowlarr keşfi başlatılamadı",
  "error.fallback.connectionTestFailed": "Bağlantı testi başarısız oldu",
  "error.fallback.embyConnectTestFailed": "Emby Connect testi başarısız oldu",
  "error.fallback.failedToCompleteSetup": "Kurulum tamamlanamadı",
  "error.fallback.failedToCreateLibrary": "Kitaplık oluşturulamadı",
  "error.fallback.failedToFinalizeImport": "İçe aktarma sonlandırılamadı",
  "error.fallback.failedToLoadImportActivity":
    "İçe aktarma etkinliği yüklenemedi.",
  "error.fallback.failedToLoadImportProgress":
    "İçe aktarma ilerlemesi yüklenemedi",
  "error.fallback.failedToLoadPreview": "Önizleme yüklenemedi",
  "error.fallback.failedToLoadProwlarrDiscoveryStatus":
    "Prowlarr keşif durumu yüklenemedi",
  "error.fallback.failedToLoadQueue": "Kuyruk yüklenemedi.",
  "error.fallback.failedToLoadWarmupProgress": "Isınma ilerlemesi yüklenemedi",
  "error.fallback.failedToRestartProwlarrDiscovery":
    "Prowlarr keşfi yeniden başlatılamadı",
  "error.fallback.failedToSave": "Kaydedilemedi",
  "error.fallback.failedToUpdateFacetVisibility":
    "Gösterilen medya türleri güncellenemedi.",
  "error.fallback.failedToUpdateSponsorPreference":
    "Destekçi tercihi güncellenemedi.",
  "error.fallback.importFailed": "İçe aktarma başarısız oldu",
  "error.fallback.theCreateResultIsUncertainReloadOAuthApplicationsBeforeTryingAgain":
    "Oluşturma sonucu belirsiz. Yeniden denemeden önce OAuth uygulamalarını yeniden yükleyin.",
  "error.fallback.thisOAuthRequestHasAnInvalidClientOrRedirectURI":
    "Bu OAuth isteğinin istemcisi veya yönlendirme URI'si geçersiz.",
  "error.fallback.unableToAuthorizeThisIntegration":
    "Bu entegrasyon yetkilendirilemedi.",
  "error.fallback.unableToCancelImport": "İçe aktarma iptal edilemedi.",
  "error.fallback.unableToCreateAPIKey": "API anahtarı oluşturulamadı.",
  "error.fallback.unableToDeleteOAuthApplication":
    "OAuth uygulaması silinemedi.",
  "error.fallback.unableToLoadAPIKeys": "API anahtarları yüklenemedi.",
  "error.fallback.unableToLoadOAuthApplications":
    "OAuth uygulamaları yüklenemedi.",
  "error.fallback.unableToRevokeAPIKey": "API anahtarı iptal edilemedi.",
  "error.fallback.unableToSaveOAuthApplication":
    "OAuth uygulaması kaydedilemedi.",
  "error.reason.ACQUISITION_ANOTHER_SEARCH_RUNNING":
    "Başka bir arama çalışıyor. Bu aramayı başlatmadan önce bitmesini bekleyin ya da iptal edin.",
  "error.reason.ACQUISITION_ARTIFACT_REDIRECT_BUDGET_EXHAUSTED":
    "İndirme dosyası yönlendirme döngüsü tükendi.",
  "error.reason.ACQUISITION_ARTIFACT_REDIRECT_LIMIT_EXCEEDED":
    "İndirme dosyası yönlendirme sınırını aştı.",
  "error.reason.ACQUISITION_ARTIFACT_REDIRECT_LOOP":
    "İndirme dosyası yönlendirmesi döngüye girdi.",
  "error.reason.ACQUISITION_ARTIFACT_REDIRECT_SCHEME_UNSUPPORTED":
    "İndirme dosyası yönlendirmeleri HTTP(S) veya magnet URL'leri kullanmalıdır.",
  "error.reason.ACQUISITION_ARTIFACT_RESOLVER_UNAVAILABLE":
    "İndirme dosyası indirme desteklenmiyor: bağlı bir indeksleyici dosya çözümleyicisi yok.",
  "error.reason.ACQUISITION_AUTOMATIC_SEARCH_REQUIRES_TITLE":
    "Otomatik arama bir yapım gerektirir.",
  "error.reason.ACQUISITION_AUTOMATIC_SEARCH_REQUIRES_TITLE_CANNOT_SELECT_WANTED_ITEM":
    "Otomatik arama bir yapım gerektirir ve bir Aranan öğesi seçemez.",
  "error.reason.ACQUISITION_BANDWIDTH_LIMIT_NEGATIVE":
    "Bant genişliği sınırı sıfır veya daha büyük olmalı.",
  "error.reason.ACQUISITION_CANONICAL_DOWNLOAD_SUBMISSION_REQUIRES_DOWNLOAD_ID":
    "Standart indirme gönderimi bir indirme kimliği gerektirir.",
  "error.reason.ACQUISITION_CLIENT_ID_REQUIRED": "İstemci kimliği gerekli.",
  "error.reason.ACQUISITION_CONNECTION_TEST_UNSUPPORTED":
    "Bu indirme istemcisi türü için bağlantı testi desteklenmiyor.",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_REDIRECT_LOCATION_INVALID":
    "İndirme dosyası yönlendirme konumu geçersizdi.",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_REDIRECT_MISSING_LOCATION":
    "İndirme dosyası yönlendirmesinde konum yoktu.",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_REQUIRED":
    "Sürümün alınacak indirme dosyası yok.",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_TYPE_UNSUPPORTED":
    "İndirme URL'si çözümlendi, ancak sonuç bir NZB, magnet URI veya torrent dosyası değildi.",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_URL_INVALID":
    "İndirme dosyası URL'si geçersiz.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_BASE_URL_INVALID":
    "İndirme istemcisinin geçerli bir temel URL'si yok.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_CONFIG_INVALID":
    "Geçersiz indirme istemcisi yapılandırma JSON'u.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_CONFIG_NOT_FOUND":
    "İndirme istemcisi yapılandırması bulunamadı.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_CREDENTIALS_REQUIRED":
    "SABnzbd bir API anahtarı ya da kullanıcı adı ve parola gerektirir.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_DISABLED":
    "İndirme istemcisi devre dışı.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_HOST_REQUIRED":
    "Yapılandırmadan temel URL hesaplanamıyor - ana makine gerekli.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_ITEM_NOT_FOUND":
    "İndirme istemcisi öğesi bulunamadı.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_NOT_FOUND":
    "İndirme istemcisi bulunamadı.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_TYPE_NOT_FOUND":
    "Bu tür için yapılandırılmış indirme istemcisi yok.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_TYPE_UNSUPPORTED":
    "Bu indirme istemcisi türü desteklenmiyor.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_UNAVAILABLE":
    "İndirme istemcisi eksik veya devre dışı.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_UPDATE_EMPTY":
    "En az bir indirme istemcisi yapılandırma alanı verilmelidir.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_URL_CREDENTIALS_FORBIDDEN":
    "URL gömülü kimlik bilgileri içermemelidir.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_URL_HOST_REQUIRED":
    "URL bir ana makine içermelidir.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_URL_INVALID": "Geçersiz URL.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_URL_SCHEME_UNSUPPORTED":
    "URL http veya https kullanmalıdır.",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_NOT_ABSOLUTE":
    "HTTP indirici mutlak bir indirme dizini yolu gerektirir.",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_NOT_DIRECTORY":
    "İndirme dizini bir dizin değil.",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_NOT_WRITABLE":
    "İndirme dizini yazılabilir değil.",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_REQUIRED":
    "HTTP indirici bir indirme dizini gerektirir.",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_UNREACHABLE":
    "İndirme dizinine ulaşılamıyor.",
  "error.reason.ACQUISITION_DOWNLOAD_NOT_PAUSABLE":
    "Bir indirme duraklatılamıyor.",
  "error.reason.ACQUISITION_DOWNLOAD_NOT_RESUMABLE":
    "Bir indirme sürdürülemiyor.",
  "error.reason.ACQUISITION_DOWNLOAD_ORIGIN_MISMATCH":
    "Proksi üzerinden indirme URL'si atanan indeksleyici kaynağıyla eşleşmiyor.",
  "error.reason.ACQUISITION_DOWNLOAD_PROXY_DISABLED":
    "Atanan indirme istemcisi proksisi devre dışı.",
  "error.reason.ACQUISITION_DOWNLOAD_PROXY_NOT_FOUND":
    "İndirme proksisi bulunamadı.",
  "error.reason.ACQUISITION_DOWNLOAD_ROUTING_STALE":
    "Seçilen indirme istemcisi artık uygun değil. Yönlendirmeyi yenileyip yeniden deneyin.",
  "error.reason.ACQUISITION_DOWNLOAD_SOURCE_NOT_NZB_URL":
    "İndirme kaynağı bir NZB URL'si olmalıdır.",
  "error.reason.ACQUISITION_DOWNLOAD_SOURCE_REQUIRED":
    "Bir indirmeyi kuyruğa almak için kaynak ipucu gerekir.",
  "error.reason.ACQUISITION_DOWNLOAD_SUBMISSION_NOT_FOUND":
    "İndirme gönderimi bulunamadı.",
  "error.reason.ACQUISITION_EPISODE_VALUE_INVALID": "Geçersiz bölüm değeri.",
  "error.reason.ACQUISITION_HTTP_ARTIFACT_REDIRECT_SCHEME_UNSUPPORTED":
    "İndirme dosyası yönlendirmeleri HTTP(S) URL'leri kullanmalıdır.",
  "error.reason.ACQUISITION_HTTP_DOWNLOAD_ALREADY_SUBMITTED":
    "Bu indirme HTTP indiriciye zaten gönderildi.",
  "error.reason.ACQUISITION_HTTP_DOWNLOAD_NOT_FOUND":
    "HTTP indirmesi bulunamadı.",
  "error.reason.ACQUISITION_HTTP_QUEUE_NOT_WRITABLE":
    "HTTP indirici kuyruğu yazılabilir değil.",
  "error.reason.ACQUISITION_HTTP_QUEUE_UNREADABLE":
    "HTTP indirici kuyruğu incelenemiyor.",
  "error.reason.ACQUISITION_HTTP_SETTING_OUT_OF_RANGE":
    "Bir HTTP indirici ayarı izin verilen aralığın dışında.",
  "error.reason.ACQUISITION_ID_SEARCH_FACET_UNSUPPORTED":
    "Desteklenmeyen kimlik araması türü.",
  "error.reason.ACQUISITION_INDEXER_ARTIFACT_SOURCE_REQUIRED":
    "Bir indeksleyici dosya kaynağı gerekli.",
  "error.reason.ACQUISITION_INDEXER_CAPS_BASE_URL_INVALID":
    "İndeksleyici temel URL'si geçerli değil.",
  "error.reason.ACQUISITION_INDEXER_CAPS_BASE_URL_REQUIRED":
    "İndeksleyicinin yeteneklerini yenilemek için temel URL'si gerekir.",
  "error.reason.ACQUISITION_INDEXER_CAPS_PROXY_REQUIRED":
    "İndeksleyici yetenek yenilemesine atanan proksi verilmedi; doğrudan gönderme reddediliyor.",
  "error.reason.ACQUISITION_INDEXER_CONFIG_JSON_INVALID":
    "İndeksleyici ayarları geçerli değil.",
  "error.reason.ACQUISITION_INDEXER_CONFIG_NOT_FOUND":
    "İndeksleyici yapılandırması bulunamadı.",
  "error.reason.ACQUISITION_INDEXER_ERROR_CURSOR_INVALID":
    "Geçersiz indeksleyici hata imleci.",
  "error.reason.ACQUISITION_INDEXER_MAPPING_CHANGED":
    "İndeksleyici eşlemesi değişti; yönlendirmeyi yenileyip yeniden deneyin.",
  "error.reason.ACQUISITION_INDEXER_NOT_FOUND": "İndeksleyici bulunamadı.",
  "error.reason.ACQUISITION_INDEXER_PROVIDER_UNSUPPORTED":
    "Bu indeksleyici sağlayıcısı desteklenmiyor.",
  "error.reason.ACQUISITION_INDEXER_PROXY_DISABLED":
    "Bu indeksleyici için proksi devre dışı.",
  "error.reason.ACQUISITION_INDEXER_PROXY_NOT_FOUND":
    "İndeksleyici proksisi bulunamadı.",
  "error.reason.ACQUISITION_INDEXER_RESOLVED_DIFFERENT_ITEM":
    "İndeksleyici farklı bir öğe çözümledi; gönderme reddediliyor.",
  "error.reason.ACQUISITION_INDEXER_RESOLVED_DIFFERENT_PAGE":
    "İndeksleyici farklı bir sayfa çözümledi; gönderme reddediliyor.",
  "error.reason.ACQUISITION_INDEXER_ROUTING_UNAVAILABLE":
    "İndeksleyici yönlendirmesi kullanılamıyor.",
  "error.reason.ACQUISITION_INDEXER_SETTINGS_STALE":
    "İndeksleyici ayarları doğrulama sırasında değişti; yeniden yükleyip tekrar deneyin.",
  "error.reason.ACQUISITION_INDEXER_UPDATE_EMPTY":
    "En az bir indeksleyici yapılandırma alanı verilmelidir.",
  "error.reason.ACQUISITION_MAGNET_REQUIRES_TORRENT_PROTOCOL":
    "Magnet, torrent protokolünü gerektirir.",
  "error.reason.ACQUISITION_LIFECYCLE_SEARCH_DISPATCH_REQUIRES_ACCEPTED_RECEIPT_INTENT":
    "Yaşam döngüsü araması gönderimi kabul edilmiş bir makbuz niyeti gerektirir.",
  "error.reason.ACQUISITION_LIFECYCLE_SEARCH_DISPATCH_REQUIRES_PREALLOCATED_JOB_RUN_ID":
    "Yaşam döngüsü araması gönderimi önceden ayrılmış bir iş çalıştırma kimliği gerektirir.",
  "error.reason.ACQUISITION_MATCHED_TITLE_NO_LONGER_EXISTS_NOT_FOUND":
    "Eşleşen yapım bulunamadı.",
  "error.reason.ACQUISITION_MATCHING_EPISODES_PAUSED_ALREADY_DOWNLOADING":
    "Eşleşen bölümler duraklatılmış veya zaten iniyor. Duraklatılan edinimi sürdürün ya da indirmenin bitmesini bekleyin.",
  "error.reason.ACQUISITION_NO_ROUTABLE_DOWNLOAD_CLIENT":
    "Yönlendirme, etkin ve uyumlu hiçbir indirme istemcisine izin vermiyor.",
  "error.reason.ACQUISITION_NZBGET_JOB_ID_INVALID":
    "NZBGet iş kimliği geçerli değil.",
  "error.reason.ACQUISITION_NZBGET_KEEP_HISTORY_DISABLED":
    "NZBGet'in KeepHistory ayarı 0, bu yüzden biten indirmeler Scryer içe aktaramadan kaldırılıyor. NZBGet'te KeepHistory değerini en az 1 yapın.",
  "error.reason.ACQUISITION_NZBGET_METHOD_UNAVAILABLE":
    "NZBGet bu istek imzasını desteklemiyor.",
  "error.reason.ACQUISITION_NZBGET_QUEUE_ID_INVALID":
    "NZBGet kuyruk kimliği geçerli değil.",
  "error.reason.ACQUISITION_NZBGET_VERSION_UNSUPPORTED":
    "Bu NZBGet sürümü çok eski. Scryer, NZBGet 12.0 veya daha yenisini gerektirir.",
  "error.reason.ACQUISITION_NZB_ARTIFACT_TOO_LARGE":
    "Çözümlenen NZB dosyası boyut sınırını aşıyor.",
  "error.reason.ACQUISITION_NZB_COMPRESSION_UNSUPPORTED":
    "NZB indirme içeriği bir dosya; yalnızca düz, gzip, zlib veya zstd NZB'ler hazırlanabilir.",
  "error.reason.ACQUISITION_NZB_DECOMPRESSION_FAILED":
    "Sıkıştırılmış NZB içeriği açılamadı.",
  "error.reason.ACQUISITION_NZB_PAYLOAD_NOT_XML":
    "NZB indirme içeriği xml gibi görünmüyordu.",
  "error.reason.ACQUISITION_NZB_ROOT_INVALID":
    "NZB indirme içeriğinin kök öğesi <nzb> olmalıdır.",
  "error.reason.ACQUISITION_NZB_TEXT_DECODE_FAILED":
    "NZB XML metni çözülemedi.",
  "error.reason.ACQUISITION_NZB_TRAILING_CONTENT":
    "NZB indirme içeriği kök öğesinin dışında içerik barındırıyor.",
  "error.reason.ACQUISITION_NZB_XML_INVALID":
    "NZB indirme içeriği geçerli xml değildi: beklenmeyen dosya sonu.",
  "error.reason.ACQUISITION_OUTPUT_FILENAME_INVALID":
    "Çıktı adı düz bir dosya adı değil.",
  "error.reason.ACQUISITION_PASSWORD_RETRY_INPUT_REQUIRED":
    "İş kimliği ve yeni parola gerekli.",
  "error.reason.ACQUISITION_PAUSED_CONTENT_COVERED_RELEASE":
    "Bu sürümün kapsadığı içerik için edinim duraklatıldı. Aramadan önce sürdürün.",
  "error.reason.ACQUISITION_PAUSED_WHILE_SEARCH_WAITING":
    "Bu arama beklerken edinim duraklatıldı. Aramadan önce sürdürün.",
  "error.reason.ACQUISITION_PROWLARR_AUTH_FAILED":
    "Prowlarr yapılandırılan kimlik bilgilerini reddetti.",
  "error.reason.ACQUISITION_PROWLARR_CONFIG_INVALID":
    "Prowlarr yapılandırması geçersiz.",
  "error.reason.ACQUISITION_PROWLARR_PARENT_SEARCH_UNSUPPORTED":
    "Prowlarr üst yapılandırmaları yalnızca yönetim içindir; eşitlenmiş alt indeksleyiciler üzerinden arayın.",
  "error.reason.ACQUISITION_PROWLARR_VERSION_UNSUPPORTED":
    "Bu Prowlarr sürümü desteklenmiyor. Prowlarr'ı 2.0 veya daha yeni bir sürüme yükseltin.",
  "error.reason.ACQUISITION_PROXY_CONFIG_NOT_FOUND":
    "Proksi yapılandırması bulunamadı.",
  "error.reason.ACQUISITION_PROXY_REPOSITORY_UNAVAILABLE":
    "İndirme istemcisine bir proksi atanmış ancak proksi deposu bağlı değil.",
  "error.reason.ACQUISITION_RECOVERY_SEARCH_JOB_NOT_FOUND":
    "Kurtarma araması işi bulunamadı.",
  "error.reason.ACQUISITION_RELEASE_DOWNLOAD_URL_INVALID":
    "Sürüm indirme URL'si geçersiz.",
  "error.reason.ACQUISITION_RELEASE_FLAG_UNSUPPORTED":
    "Desteklenmeyen sürüm bayrağı.",
  "error.reason.ACQUISITION_RELEASE_NAME_SOURCE_REQUIRED_INVALID":
    "Sürüm adı ve kaynağı gereklidir ve sınırlı olmalıdır.",
  "error.reason.ACQUISITION_RELEASE_PROTOCOL_REQUIRED":
    "Seçilen bir istemci bir sürüm protokolü gerektirir.",
  "error.reason.ACQUISITION_RELEASE_SIZE_OUT_OF_RANGE":
    "Sürüm boyutu negatif olmamalıdır.",
  "error.reason.ACQUISITION_RELEASE_URL_FLAG_LIST_EXCEEDS_INPUT_LIMIT":
    "Sürüm URL'si veya bayrak listesi girdi sınırını aşıyor.",
  "error.reason.ACQUISITION_RELEASE_URL_INVALID":
    "Sürüm URL'si HTTP, HTTPS veya geçerli bir magnet kullanmalıdır.",
  "error.reason.ACQUISITION_REPLACEMENT_PASSWORD_REQUIRED":
    "Yeni parola gerekli.",
  "error.reason.ACQUISITION_RESOLVED_NZB_INVALID":
    "Geçersiz NZB baytları çözümlendi.",
  "error.reason.ACQUISITION_ROUTED_DOWNLOAD_CLIENT_NOT_FOUND":
    "Yönlendirilen indirme istemcisi bulunamadı.",
  "error.reason.ACQUISITION_SABNZBD_CREDENTIALS_REQUIRED":
    "SABnzbd bir API anahtarı veya kullanıcı adı/parola gerektirir.",
  "error.reason.ACQUISITION_SCOPE_NOT_FOUND":
    "Bu aranan öğe bulunamadı. Sayfayı yenileyin.",
  "error.reason.ACQUISITION_SEARCH_ACTOR_DISABLED": "Arama aktörü devre dışı.",
  "error.reason.ACQUISITION_SEARCH_ACTOR_NO_LONGER_EXISTS":
    "Arama aktörü artık yok.",
  "error.reason.ACQUISITION_SEARCH_ACTOR_UNAVAILABLE":
    "Arama aktörü kullanılamıyor.",
  "error.reason.ACQUISITION_SEARCH_FACET_INVALID":
    "Geçersiz kayıtlı arama türü.",
  "error.reason.ACQUISITION_SEARCH_FACET_REQUIRED": "Arama türü gerekli.",
  "error.reason.ACQUISITION_SEARCH_FACET_UNSUPPORTED":
    "Desteklenmeyen arama türü.",
  "error.reason.ACQUISITION_SEARCH_RUNNING":
    "Bir edinim araması zaten çalışıyor.",
  "error.reason.ACQUISITION_SEARCH_VERSION_UNSUPPORTED":
    "Desteklenmeyen kayıtlı arama sürümü.",
  "error.reason.ACQUISITION_SEASON_EPISODE_INVALID":
    "Sezon ve bölüm sayısal değerler içermelidir.",
  "error.reason.ACQUISITION_SEASON_EPISODE_REQUIRED": "Sezon ve bölüm gerekli.",
  "error.reason.ACQUISITION_SEASON_INVALID": "Sezon bir tam sayı olmalıdır.",
  "error.reason.ACQUISITION_SEASON_PACK_SEARCH_SUBJECT_NO_SEARCHABLE_TITLE_EXTERNAL_IDS":
    "Sezon paketi arama konusunun aranabilir başlığı veya dış kimlikleri yok.",
  "error.reason.ACQUISITION_SEASON_VALUE_INVALID": "Geçersiz sezon değeri.",
  "error.reason.ACQUISITION_SEEDING_PROFILE_NAME_CONFLICT":
    "Bu adla bir gönderim profili zaten var.",
  "error.reason.ACQUISITION_SEEDING_PROFILE_NOT_FOUND":
    "Gönderim profili bulunamadı.",
  "error.reason.ACQUISITION_SELECTED_LIBRARY_UNAVAILABLE_INCOMPATIBLE_ENDPOINT":
    "Seçilen kitaplık kullanılamıyor veya bu uç noktayla uyumsuz.",
  "error.reason.ACQUISITION_SELECTED_SEASON_NO_LONGER_MATCHES_TITLE":
    "Seçilen sezon artık bu yapımla eşleşmiyor. Yapımı yenileyip yeniden deneyin.",
  "error.reason.ACQUISITION_SERIES_MOVIE_SEARCH_SUBJECT_NO_SEARCHABLE_TITLE":
    "Dizi filmi arama konusunun aranabilir başlığı yok.",
  "error.reason.ACQUISITION_STAGED_PAYLOAD_TOO_LARGE":
    "İçerik hazırlık boyutu sınırını aşıyor.",
  "error.reason.ACQUISITION_TITLE_BEING_MOVED_SEARCH_UNAVAILABLE":
    "Bu yapım taşınıyor. Taşıma bitince arama kullanılabilir.",
  "error.reason.ACQUISITION_TITLE_NOT_FOUND": "Yapım bulunamadı.",
  "error.reason.ACQUISITION_TITLE_NO_LONGER_EXISTS_NOT_FOUND":
    "Seçilen yapım bulunamadı.",
  "error.reason.ACQUISITION_TITLE_NO_NAME_EXTERNAL_IDS":
    "Yapımın adı veya dış kimlikleri yok.",
  "error.reason.ACQUISITION_TRANSPORT_PROXY_INVALID":
    "Atanan aktarım proksisi yapılandırması geçersiz.",
  "error.reason.ACQUISITION_WANTED_ITEM_NOT_FOUND": "Aranan öğe bulunamadı.",
  "error.reason.ACQUISITION_WANTED_KIND_INVALID":
    "Geçersiz kayıtlı aranan türü.",
  "error.reason.ACQUISITION_WEAVER_JOB_IDENTITY_INVALID":
    "Geçersiz Weaver iş kimliği.",
  "error.reason.ACQUISITION_WEAVER_JOB_ID_INVALID":
    "Geçersiz Weaver iş numarası.",
  "error.reason.ACQUISITION_WEAVER_VERSION_UNSUPPORTED":
    "Bu Weaver torrentler için çok eski. Torrentlerde kullanmak için Weaver'ı güncelleyin.",
  "error.reason.API_KEY_API_KEYS_RESTRICTED_USERS_WHO_MANAGE_SYSTEM_SETTINGS":
    "API anahtarları sistem ayarlarını yöneten kullanıcılarla sınırlıdır.",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_DECLARATIONS_INVALID":
    "Geliştirme API anahtarı bildirimlerinin arama kimlikleri benzersiz olmalıdır.",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_DECLARATION_INVALID":
    "Geçersiz geliştirme API anahtarı bildirimi.",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_LOOKUP_ID_COLLIDES_USER_MANAGED_KEY":
    "Geliştirme API anahtarı arama kimliği kullanıcının yönettiği bir anahtarla çakışıyor.",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_LOOKUP_ID_DIFFERENT_SECRET":
    "Geliştirme API anahtarı arama kimliğinin gizli değeri farklı.",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_OWNER_DOES_NOT_EXIST":
    "Geliştirme API anahtarının sahibi yok.",
  "error.reason.API_KEY_ENVIRONMENT_SEEDED_API_KEYS_MANAGED_SCRYER_DEV_API_KEYS":
    "Ortamdan gelen API anahtarlarını SCRYER_DEV_API_KEYS yönetir.",
  "error.reason.API_KEY_EXPIRED_REVOKED":
    "API anahtarının süresi dolmuş veya iptal edilmiş.",
  "error.reason.API_KEY_LABEL_CONTROL_CHARACTER":
    "API anahtarı etiketi denetim karakterleri içermemelidir.",
  "error.reason.API_KEY_LABEL_REQUIRED": "API anahtarı etiketi gerekli.",
  "error.reason.API_KEY_LABEL_TOO_LONG":
    "API anahtarı etiketi 120 karakteri aşmamalıdır.",
  "error.reason.API_KEY_OWNER_DISABLED": "API anahtarının sahibi devre dışı.",
  "error.reason.API_KEY_OWNER_NO_LONGER_EXISTS":
    "API anahtarının sahibi artık yok.",
  "error.reason.API_KEY_VALUE_INVALID": "Geçersiz API anahtarı.",
  "error.reason.APPLICATION_UPGRADE_APPLICATION_UPDATE_NOTICE_UNAVAILABLE":
    "Uygulama güncelleme bildirimi kullanılamıyor.",
  "error.reason.APPLICATION_UPGRADE_BACKUP_ALREADY_EXISTS":
    "Mevcut bir uygulama yedeğinin üzerine yazma reddediliyor.",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDTAG_DOES_NOT_MATCH_CURRENT_APPLICATION_UPDATE_NOTICE":
    "ExpectedTag geçerli uygulama güncelleme bildirimiyle eşleşmiyor.",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDTAG_REQUIRED":
    "ExpectedTag boş olmamalıdır.",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDVERSION_DOES_NOT_MATCH_CURRENT_APPLICATION_UPDATE_NOTICE":
    "ExpectedVersion geçerli uygulama güncelleme bildirimiyle eşleşmiyor.",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDVERSION_INVALID":
    "ExpectedVersion çalışan sürümden kesinlikle daha yeni olmalıdır.",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDVERSION_REQUIRED":
    "ExpectedVersion boş olmamalıdır.",
  "error.reason.APPLICATION_UPGRADE_INSTALLATION_UNAVAILABLE":
    "Uygulama yükseltme kurulumu uygun değil.",
  "error.reason.APPLICATION_UPGRADE_INSTALLER_DIGEST_INVALID":
    "Geçersiz yükleyici özeti.",
  "error.reason.APPLICATION_UPGRADE_INSUFFICIENT_FREE_SPACE_APPLICATION_UPGRADE":
    "Uygulama yükseltmesi için yeterli boş alan yok.",
  "error.reason.APPLICATION_UPGRADE_JOB_ALREADY_RUNNING":
    "Bir uygulama yükseltme işi zaten çalışıyor.",
  "error.reason.APPLICATION_UPGRADE_JOURNAL_PHASE_UNSUPPORTED":
    "Uygulama yükseltme günlüğü desteklenmeyen bir aşama kaydediyor.",
  "error.reason.APPLICATION_UPGRADE_JOURNAL_SCHEMA_UNSUPPORTED":
    "Uygulama yükseltme günlüğü desteklenmeyen bir şema kullanıyor.",
  "error.reason.APPLICATION_UPGRADE_NO_APPLICATION_UPDATE_NOTICE_UNAVAILABLE":
    "Kullanılabilir uygulama güncelleme bildirimi yok.",
  "error.reason.APPLICATION_UPGRADE_RUNNING_EXECUTABLE_NO_PARENT_DIRECTORY":
    "Çalışan yürütülebilir dosyanın üst dizini yok.",
  "error.reason.APPLICATION_UPGRADE_RUN_NOT_FOUND":
    "Uygulama yükseltme çalıştırması bulunamadı.",
  "error.reason.APPLICATION_UPGRADE_UPGRADE_MANIFEST_TAG_DOES_NOT_MATCH_EXPECTEDTAG":
    "Yükseltme bildirim dosyası etiketi expectedTag ile eşleşmiyor.",
  "error.reason.APPLICATION_UPGRADE_UPGRADE_MANIFEST_VERSION_DOES_NOT_MATCH_EXPECTEDVERSION":
    "Yükseltme bildirim dosyası sürümü expectedVersion ile eşleşmiyor.",
  "error.reason.AUTHORIZATION_ACTION_PERMISSION_DENIED":
    "Bu işlemi yapma izniniz yok.",
  "error.reason.AUTHORIZATION_LIBRARY_ACCESS_DENIED":
    "Bu kitaplığa erişiminiz yok.",
  "error.reason.CATALOG_ADDITIONAL_FILE_QUEUEING_CANNOT_REPLACE_EXISTING_MEDIA":
    "Ek dosya kuyruğa alma mevcut medyanın yerini alamaz.",
  "error.reason.CATALOG_ADDITIONAL_FILE_QUEUEING_DOES_NOT_SUPPORT_COLLECTION_SCOPES_YET":
    "Ek dosya kuyruğa alma henüz koleksiyon kapsamlarını desteklemiyor.",
  "error.reason.CATALOG_ADDITIONAL_FILE_QUEUEING_REQUIRES_TITLE_EPISODE_SCOPE":
    "Ek dosya kuyruğa alma bir yapım veya bölüm kapsamı gerektirir.",
  "error.reason.CATALOG_ADDITIONAL_FILE_QUEUEING_SUPPORTS_ONLY_TITLE_SINGLE_EPISODE_SCOPES":
    "Ek dosya kuyruğa alma yalnızca yapım ve tek bölüm kapsamlarını destekler.",
  "error.reason.CATALOG_ADDITIONAL_FILE_TITLE_QUEUEING_SUPPORTS_ONLY_MOVIE_TITLES":
    "Ek dosya yapım kuyruğa alma yalnızca film yapımlarını destekler.",
  "error.reason.CATALOG_BEST_RELEASE_SEARCH_UNSUPPORTED":
    "En iyi sürüm araması koleksiyon kapsamları için desteklenmiyor.",
  "error.reason.CATALOG_BLOCKLIST_ENTRY_NOT_FOUND":
    "Engellenenler listesi girdisi bulunamadı.",
  "error.reason.CATALOG_CHANGING_TITLE_FACET_UNSUPPORTED":
    "Yapımlar kitaplıklar arasında taşınamadığı için yapım türünü değiştirmek desteklenmiyor.",
  "error.reason.CATALOG_COLLECTION_FIELD_REQUIRED":
    "En az bir koleksiyon alanı verilmelidir.",
  "error.reason.CATALOG_COLLECTION_INDEX_REQUIRED":
    "Koleksiyon sırası gerekli.",
  "error.reason.CATALOG_COLLECTION_NOT_FOUND": "Koleksiyon bulunamadı.",
  "error.reason.CATALOG_COLLECTION_TYPE_REQUIRED": "Koleksiyon türü gerekli.",
  "error.reason.CATALOG_COLLECTION_TYPE_UNKNOWN": "Bilinmeyen koleksiyon türü.",
  "error.reason.CATALOG_CONFIGURED_QUALITY_PROFILE_MISSING_CATALOG":
    "Yapılandırılmış bir kalite profili katalogda yok.",
  "error.reason.CATALOG_DELETE_PREVIEW_CONFIRMATION_REQUIRED_BEFORE_DELETING_FILES_DISK":
    "Diskteki dosyaları silmeden önce silme önizlemesi onayı gerekir.",
  "error.reason.CATALOG_DOWNLOAD_ALREADY_QUEUED_TITLE":
    "Bu yapım için zaten kuyrukta bir indirme var.",
  "error.reason.CATALOG_DOWNLOAD_CLIENT_DISABLED":
    "Seçilen indirme istemcisi devre dışı.",
  "error.reason.CATALOG_DOWNLOAD_CLIENT_DOES_NOT_EXIST":
    "Seçilen indirme istemcisi yok.",
  "error.reason.CATALOG_DOWNLOAD_CLIENT_UNAVAILABLE":
    "Seçilen indirme istemcisi uygun değil.",
  "error.reason.CATALOG_EPISODE_FIELD_REQUIRED":
    "En az bir bölüm alanı verilmelidir.",
  "error.reason.CATALOG_EPISODE_MISSING_EPISODE_NUMBER":
    "Bölümün bölüm numarası eksik.",
  "error.reason.CATALOG_EPISODE_MISSING_SEASON_NUMBER":
    "Bölümün sezon numarası eksik.",
  "error.reason.CATALOG_EPISODE_NOT_FOUND": "Bölüm bulunamadı.",
  "error.reason.CATALOG_EPISODE_SEARCHES_REQUIRE_SEASON":
    "Bölüm aramaları bir sezon gerektirir.",
  "error.reason.CATALOG_EPISODE_TYPE_REQUIRED": "Bölüm türü gerekli.",
  "error.reason.CATALOG_EPISODE_TYPE_UNKNOWN": "Bilinmeyen bölüm türü.",
  "error.reason.CATALOG_EXISTING_DOWNLOAD_NO_LONGER_SAFE_REPLACE":
    "Mevcut indirmeyi değiştirmek artık güvenli değil.",
  "error.reason.CATALOG_ID_ALREADY_ASSIGNED_TITLE":
    "Bu dış kimlik zaten başka bir yapıma atanmış.",
  "error.reason.CATALOG_INDEXER_UNKNOWN":
    "Seçilen indeksleyicilerden biri bilinmiyor.",
  "error.reason.CATALOG_INTERACTIVE_RELEASE_SEARCH_NOT_FOUND":
    "Etkileşimli sürüm araması bulunamadı.",
  "error.reason.CATALOG_LIBRARY_NOT_FOUND": "Kitaplık bulunamadı.",
  "error.reason.CATALOG_LISTED_BOTH_ADD_REMOVE":
    "Bir etiket hem eklenecek hem kaldırılacak olarak listelenmiş; birini seçin.",
  "error.reason.CATALOG_MAGNET_LINK_NO_FILE_DOWNLOAD":
    "Bu sürüm bir magnet bağlantısı ve indirilecek dosyası yok.",
  "error.reason.CATALOG_MEDIA_FILE_DELETION_ALREADY_RUNNING":
    "Bu medya dosyası için zaten bir silme çalışıyor.",
  "error.reason.CATALOG_MEDIA_FILE_NOT_FOUND": "Medya dosyası bulunamadı.",
  "error.reason.CATALOG_METADATA_LANGUAGE_INVALID":
    "Üst veri dili şunlardan biri olmalıdır: eng, spa, fra, deu, ita, por, kor, zho, jpn, nld, ces veya rus.",
  "error.reason.CATALOG_MINIMUM_AVAILABILITY_INVALID":
    "En düşük kullanılabilirlik şunlardan biri olmalıdır: announced, in_cinemas veya released.",
  "error.reason.CATALOG_MINIMUM_AVAILABILITY_ONLY_VALID_MOVIE_TITLES":
    "En düşük kullanılabilirlik yalnızca film yapımları için geçerlidir.",
  "error.reason.CATALOG_MOST_RELEASES_DOWNLOADED_ONCE":
    "Aynı anda en fazla 50 sürüm indirilebilir.",
  "error.reason.CATALOG_MOVIE_ENTITY_NOT_FOUND": "Film varlığı bulunamadı.",
  "error.reason.CATALOG_MOVIE_METADATA_RESPONSE_MISSING_TITLE_NOT_FOUND":
    "SMG bu film için üst veri döndürmedi.",
  "error.reason.CATALOG_MOVIE_SEARCHES_CANNOT_INCLUDE_SEASON_EPISODE":
    "Film aramaları sezon veya bölüm içeremez.",
  "error.reason.CATALOG_MOVIE_TITLE_DOES_NOT_CANONICAL_FOLDER_PATH":
    "Film yapımının standart bir klasör yolu yok.",
  "error.reason.CATALOG_NOT_DEFINED_TAG":
    "Bu tanımlı bir etiket değil; uygulanabilmesi için bir yöneticinin önce Ayarlar'dan eklemesi gerekir.",
  "error.reason.CATALOG_NO_QUALITY_PROFILE_NOT_CONFIGURED":
    "Yapılandırılmış kalite profili yok; genel, kategori, kitaplık veya yapım profili seçin.",
  "error.reason.CATALOG_NO_USABLE_DOWNLOAD_SOURCE":
    "Bu sürümün kullanılabilir indirme kaynağı yok.",
  "error.reason.CATALOG_PENDING_RENAME_REFERS_MISSING_TITLE_TAG":
    "Bekleyen bir yeniden adlandırma artık var olmayan bir yapım etiketine başvuruyor.",
  "error.reason.CATALOG_PRIMARY_MOVIE_FILE_ONLY_SET_MOVIE_TITLES_SERIES_MOVIE_FILES_EPISODE_FILES":
    "Ana film dosyası yalnızca film yapımları, dizi filmi dosyaları veya bölüm dosyaları için ayarlanabilir.",
  "error.reason.CATALOG_PROVIDE_EXACTLY_ONE_TITLE_ID_QUERY":
    "Yapım kimliği veya sorgudan tam olarak birini verin.",
  "error.reason.CATALOG_RELEASE_DOWNLOAD_REQUIRED":
    "İndirmek için en az bir sürüm seçin.",
  "error.reason.CATALOG_RELEASE_NO_LONGER_SEARCH_NOT_FOUND":
    "Bu sürüm artık arama sonuçlarında yok. Aramayı yeniden çalıştırın.",
  "error.reason.CATALOG_RELEASE_NO_PROTOCOL": "Sürümün protokolü yok.",
  "error.reason.CATALOG_RELEASE_NO_USABLE_DOWNLOAD_SOURCE":
    "Sürümün kullanılabilir indirme kaynağı yok.",
  "error.reason.CATALOG_RELEASE_SIZE_DOES_NOT_MATCH_SIGNED_CANDIDATE":
    "Sürüm boyutu imzalı adayla eşleşmiyor.",
  "error.reason.CATALOG_ROOTFOLDERID_MUST_REFERENCE_ROOT_TITLE_LIBRARY":
    "RootFolderId, yapımın kitaplığındaki bir köke başvurmalıdır.",
  "error.reason.CATALOG_ROOT_REQUIRED":
    "Yapım kitaplığında en az bir kök klasör olmalıdır.",
  "error.reason.CATALOG_SEARCH_QUERY_REQUIRED": "Arama sorgusu gerekli.",
  "error.reason.CATALOG_SELECTED_FILE_OUTSIDE_TITLE_S_CANONICAL_MOVIE_FOLDER":
    "Seçilen dosya yapımın standart film klasörünün dışında.",
  "error.reason.CATALOG_SELECTED_RELEASE_FILES_EXCEED_64_MIB_DOWNLOAD_BUNDLE_LIMIT":
    "Seçilen sürüm dosyaları 64 MiB indirme paketi sınırını aşıyor.",
  "error.reason.CATALOG_SERIES_MOVIE_DOES_NOT_BELONG_TITLE":
    "Dizi filmi bu yapıma ait değil.",
  "error.reason.CATALOG_SERIES_MOVIE_LINK_NOT_FOUND":
    "Dizi filmi bağlantısı bulunamadı.",
  "error.reason.CATALOG_SERIES_MOVIE_NOT_FOUND": "Dizi filmi bulunamadı.",
  "error.reason.CATALOG_SERIES_MOVIE_REQUIRED":
    "En az bir dizi filmi verilmelidir.",
  "error.reason.CATALOG_SERIES_MOVIE_SEARCHES_CANNOT_INCLUDE_SEASON_EPISODE":
    "Dizi filmi aramaları sezon veya bölüm içeremez.",
  "error.reason.CATALOG_SMG_ID_OUT_OF_RANGE":
    "SMG kimliği pozitif bir sayı olmalıdır.",
  "error.reason.CATALOG_SMG_NO_SERIES_NOT_FOUND":
    "SMG'de bu yapım için dizi yok.",
  "error.reason.CATALOG_SNAPSHOT_JSON_COLUMN_INVALID":
    "Geçersiz anlık görüntü JSON'u.",
  "error.reason.CATALOG_SNAPSHOT_TITLE_MISSING_AMBIGUOUS":
    "Anlık görüntü yapımı eksik veya belirsiz.",
  "error.reason.CATALOG_SNAPSHOT_TITLE_NO_LONGER_EXISTS":
    "Anlık görüntü yapımı artık yok.",
  "error.reason.CATALOG_TAG_ADD_REMOVE_REQUIRED":
    "Eklenecek veya kaldırılacak en az bir etiket verilmelidir.",
  "error.reason.CATALOG_TITLES_NO_SERIES_METADATA":
    "Bu türdeki yapımların dizi üst verisi yok.",
  "error.reason.CATALOG_TITLE_CARRY_MOST_TAGS":
    "Bir yapım en fazla 50 etiket taşıyabilir; bu değişiklik daha fazlasını bırakır.",
  "error.reason.CATALOG_TITLE_FACET_UNSUPPORTED": "Desteklenmeyen yapım türü.",
  "error.reason.CATALOG_TITLE_FIELD_REQUIRED":
    "En az bir yapım alanı verilmelidir.",
  "error.reason.CATALOG_TITLE_IDENTITY_REQUIRED": "Bir yapım kimliği gerekli.",
  "error.reason.CATALOG_TITLE_NAME_REQUIRED": "Yapım adı gerekli.",
  "error.reason.CATALOG_TITLE_REQUIRED": "En az bir yapım verilmelidir.",
  "error.reason.CATALOG_TITLE_TAG_CHANGED_WHILE_RENAME_PENDING":
    "Yeniden adlandırması beklerken bir yapım etiketi değişti.",
  "error.reason.CATALOG_TOO_MANY_CONCURRENT_INTERACTIVE_SEARCHES":
    "Çok fazla eşzamanlı etkileşimli arama.",
  "error.reason.CATALOG_TVDB_ID_INVALID": "TVDB kimliği bir sayı olmalıdır.",
  "error.reason.CONFIGURATION_CANDIDATE_EXPECTED_STATES_REQUIRED":
    "Bir aday geçişi beklediği durumları belirtmelidir.",
  "error.reason.CONFIGURATION_LIFECYCLE_ATTEMPT_RESULT_REQUIRED":
    "Bir yaşam döngüsü eylem adımının bitişi bir deneme sonucu taşımalıdır.",
  "error.reason.CONFIGURATION_LIFECYCLE_CANDIDATE_ALREADY_ACTIVE":
    "Yaşam döngüsü kuralının bu yapım için zaten etkin bir adayı var.",
  "error.reason.CONFIGURATION_LIFECYCLE_CANDIDATE_PAGE_TOO_LARGE":
    "Yaşam döngüsü dizisi ilerlemesi sayfa başına en fazla 100 aday kabul eder.",
  "error.reason.CONFIGURATION_LIFECYCLE_DISPATCH_STATE_INVALID":
    "Genel bir yaşam döngüsü işi gönderimi gönderiliyor durumunda başlamalıdır.",
  "error.reason.CONFIGURATION_LIFECYCLE_FAILED_STEP_ID_REQUIRED":
    "Başarısız yaşam döngüsü dizisi işaretçisinde başarısız adım kimliği yok.",
  "error.reason.CONFIGURATION_LIFECYCLE_JOB_RUN_ID_REQUIRED":
    "Kabul edilen yaşam döngüsü işi makbuzları gerçek bir iş çalıştırma kimliği gerektirir.",
  "error.reason.CONFIGURATION_LIFECYCLE_MEMBERSHIP_TERMINAL":
    "Yaşam döngüsü dizisi üyeliği, onaylanmış bir eşleşmeme olana kadar son durumdadır.",
  "error.reason.CONFIGURATION_LIFECYCLE_RECEIPT_EXPECTED_STATES_REQUIRED":
    "Bir yaşam döngüsü işi makbuzu geçişi beklenen durumları belirtmelidir.",
  "error.reason.CONFIGURATION_LIFECYCLE_RECEIPT_PAGE_TOO_LARGE":
    "Yaşam döngüsü dizisi makbuz görünümü en fazla 700 adım kabul eder.",
  "error.reason.CONFIGURATION_LIFECYCLE_RETRY_ATTEMPT_NOT_ADVANCED":
    "Yeniden denenen bir yaşam döngüsü eylem adımı denemesini ilerletmelidir.",
  "error.reason.CONFIGURATION_LIFECYCLE_RULE_HAS_HISTORY":
    "Bu yaşam döngüsü kuralının canlı adayları veya eylem geçmişi var; bunun yerine devre dışı bırakın.",
  "error.reason.CONFIGURATION_LIFECYCLE_SEQUENCE_IDENTITY_MISMATCH":
    "Yaşam döngüsü eylem adımı kayıtlı dizi kimliğiyle eşleşmiyor.",
  "error.reason.CONFIGURATION_LIFECYCLE_STEP_ATTEMPT_INVALID":
    "Bir yaşam döngüsü eylem adımı talebi negatif olmayan, çalışan bir deneme başlatmalıdır.",
  "error.reason.CONFIGURATION_LIFECYCLE_STEP_PREFIX_MISMATCH":
    "Başarısız yaşam döngüsü dizisi işaretçisi adım önekini korumuyor.",
  "error.reason.CONFIGURATION_LIFECYCLE_STEP_TARGET_INVALID":
    "Bir yaşam döngüsü eylem adımı talebinin hedef kimliği geçersiz.",
  "error.reason.CONFIGURATION_LIFECYCLE_SUCCESS_EVIDENCE_INCOMPLETE":
    "Başarılı yaşam döngüsü dizisi işaretçisinde eksiksiz adım kanıtı yok.",
  "error.reason.CONFIGURATION_LIFECYCLE_TERMINAL_EVIDENCE_MISMATCH":
    "Yaşam döngüsü son işaretçisi kayıtlı adım kanıtıyla eşleşmiyor.",
  "error.reason.CONFIGURATION_LIFECYCLE_TERMINAL_STATE_MISMATCH":
    "Yaşam döngüsü dizisi son işaretçisi ile adayın son durumu uyuşmuyor.",
  "error.reason.CONFIGURATION_LIFECYCLE_TERMINAL_STEP_IDS_INVALID":
    "Yaşam döngüsü dizisi son işaretçisinin beklenen adım kimlikleri geçersiz.",
  "error.reason.CONFIGURATION_PLUGIN_NOT_INSTALLED":
    "Eklenti artık yüklü değil.",
  "error.reason.CONFIGURATION_PLUGIN_SETTINGS_PLUGIN_REQUIRED":
    "Eklenti ayarları yüklü bir eklenti gerektirir.",
  "error.reason.CONFIGURATION_QUALITY_PROFILE_REPLACEMENT_SCOPE_REQUIRED":
    "Kalite profillerini değiştirmek için kapsam gerekli.",
  "error.reason.CONFIGURATION_QUALITY_PROFILE_SCOPE_REQUIRED":
    "Kalite profillerini listelemek için kapsam gerekli.",
  "error.reason.CONFIGURATION_RULE_COPY_SOURCE_NOT_USER_RULE":
    "Kopyalanan kural kümeleri sıradan kullanıcı kuralları olmalıdır.",
  "error.reason.CONFIGURATION_RULE_PACK_OWNERSHIP_MISMATCH":
    "Kural kümesi istenen pakete ait değil.",
  "error.reason.CONFIGURATION_SETTING_DELETE_IDENTITY_REQUIRED":
    "Bir ayar geçersiz kılmasını silmek için ayar kapsamı ve anahtarı gerekir.",
  "error.reason.CONFIGURATION_SETTING_KEY_AMBIGUOUS":
    "Bu ayar anahtarı birden fazla kategoride var.",
  "error.reason.CONFIGURATION_SETTING_READ_IDENTITY_REQUIRED":
    "Bir ayarı okumak için ayar kapsamı ve anahtarı gerekir.",
  "error.reason.CONFIGURATION_SETTING_UPDATE_IDENTITY_REQUIRED":
    "Bir ayarı güncellemek için ayar kapsamı ve anahtarı gerekir.",
  "error.reason.CONFIGURATION_SETTING_VALUE_EMPTY": "Ayar değeri boş olamaz.",
  "error.reason.CONFIGURATION_SUBTITLE_PROVIDER_CONFIG_NOT_FOUND":
    "Altyazı sağlayıcısı yapılandırması bulunamadı.",
  "error.reason.CONFIGURATION_SUBTITLE_PROVIDER_UPDATE_EMPTY":
    "En az bir altyazı sağlayıcısı yapılandırma alanı verilmelidir.",
  "error.reason.CONFIGURATION_UNKNOWN_SETTING_KEY": "Bilinmeyen ayar anahtarı.",
  "error.reason.DATASTORE_BACKUP_BLOB_BASE64_INVALID":
    "Yedek blob içeriği geçersiz base64.",
  "error.reason.DATASTORE_BACKUP_BLOB_BYTES_MISSING":
    "Yedek blob içeriğinde base64 baytları eksik.",
  "error.reason.DATASTORE_BACKUP_BYTEA_UNSUPPORTED":
    "Yedek satırı desteklenmeyen bir PostgreSQL bytea değeri içeriyor.",
  "error.reason.DATASTORE_BACKUP_FOREIGN_KEY_INVALID":
    "Geri yüklenen veritabanı yabancı anahtar doğrulamasından geçemedi.",
  "error.reason.DATASTORE_BACKUP_INTEGER_OUT_OF_RANGE":
    "Yedek satırı SQLite i64 aralığı dışında bir tam sayı içeriyor.",
  "error.reason.DATASTORE_BACKUP_NUMBER_UNSUPPORTED":
    "Yedek satırı desteklenmeyen bir sayısal değer içeriyor.",
  "error.reason.DATASTORE_BACKUP_REQUIRED_COLUMN_MISSING":
    "Yedek satırında gerekli bir sütun eksik.",
  "error.reason.DATASTORE_BACKUP_REQUIRED_COLUMN_NULL":
    "Yedek satırı gerekli bir sütunda null içeriyor.",
  "error.reason.DATASTORE_BACKUP_ROW_IMPORT_FAILED":
    "Yedek satırı içe aktarılamadı.",
  "error.reason.DATASTORE_BACKUP_ROW_INVALID": "Geçersiz yedek satırı.",
  "error.reason.DATASTORE_BACKUP_ROW_NOT_OBJECT":
    "Yedek satırı bir nesne olmalıdır.",
  "error.reason.DATASTORE_BACKUP_ROW_UNREADABLE": "Yedek satırı okunamadı.",
  "error.reason.DATASTORE_BACKUP_TABLE_MISSING": "Yedek tablosu içeriği eksik.",
  "error.reason.DATASTORE_BACKUP_TABLE_SET_MISMATCH":
    "Yedek tablo kümesi geçerli geri yükleme kataloğuyla eşleşmiyor.",
  "error.reason.DATASTORE_BACKUP_TIMESTAMP_BLANK":
    "Yedek satırı gerekli bir zaman damgasını boş içeriyor.",
  "error.reason.DATASTORE_DATABASE_MIGRATION_CHECK_FAILED":
    "Veritabanı geçiş denetimi başarısız oldu; bekleyen geçişler var.",
  "error.reason.DATASTORE_DIRECTORY_RESTORE_ENGINE_UNSUPPORTED":
    "Hazırlanmış yedek dizininden geri yükleme yalnızca PostgreSQL için desteklenir.",
  "error.reason.DATASTORE_PASSWORD_FILE_EMPTY":
    "SCRYER_DB_PASSWORD_FILE bir parola içermiyordu.",
  "error.reason.DATASTORE_PASSWORD_FILE_UNREADABLE":
    "SCRYER_DB_PASSWORD_FILE okunamadı.",
  "error.reason.DATASTORE_POSTGRES_DATABASE_REQUIRED":
    "PostgreSQL veri deposu URL'si bir veritabanı adı içermelidir.",
  "error.reason.DATASTORE_POSTGRES_HOST_REQUIRED":
    "PostgreSQL veri deposu URL'si bir ana makine içermelidir.",
  "error.reason.DATASTORE_POSTGRES_PASSWORD_INVALID":
    "PostgreSQL parolası veri deposu URL'sine ayarlanamadı.",
  "error.reason.DATASTORE_POSTGRES_PASSWORD_REQUIRED":
    "PostgreSQL veri deposu SCRYER_DB_PASSWORD, SCRYER_DB_PASSWORD_FILE veya URL'de bir parola gerektirir.",
  "error.reason.DATASTORE_POSTGRES_SSLMODE_REQUIRED":
    "PostgreSQL veri deposu URL'si açık bir sslmode içermelidir.",
  "error.reason.DATASTORE_POSTGRES_SSLMODE_UNSUPPORTED":
    "PostgreSQL SSL modu desteklenmiyor.",
  "error.reason.DATASTORE_POSTGRES_USERNAME_INVALID":
    "PostgreSQL kullanıcı adı veri deposu URL'sine ayarlanamadı.",
  "error.reason.DATASTORE_POSTGRES_USERNAME_REQUIRED":
    "PostgreSQL veri deposu SCRYER_DB_USER veya URL'de bir kullanıcı adı gerektirir.",
  "error.reason.DATASTORE_RESTORED_EVENT_INVALID":
    "Geri yüklenen alan olayı içeriği kodlanamadı.",
  "error.reason.DATASTORE_RESTORED_EXPLANATION_COMPACTION_FAILED":
    "Geri yüklenen sürüm açıklaması sıkıştırılamadı.",
  "error.reason.DATASTORE_RESTORED_EXPLANATION_INVALID":
    "Geri yüklenen sürüm açıklaması kodlanamadı.",
  "error.reason.DATASTORE_RESTORED_EXPLANATION_NULL":
    "Var olan geri yüklenmiş sürüm açıklaması null olarak kodlandı.",
  "error.reason.DATASTORE_RESTORED_JSON_INVALID":
    "Geri yüklenen değer geçersiz JSON içeriyor.",
  "error.reason.DATASTORE_RESTORED_REQUIRED_VALUE_NULL":
    "Gerekli bir geri yüklenmiş değer null.",
  "error.reason.DATASTORE_RESTORED_TABLE_ROW_COUNT_MISMATCH":
    "Geri yüklenen tablonun satır sayısı yedekle eşleşmiyor.",
  "error.reason.DATASTORE_URL_INVALID": "Geçersiz SCRYER_DB_URL.",
  "error.reason.DATASTORE_URL_SCHEME_UNSUPPORTED":
    "Veri deposu URL'si SQLite veya PostgreSQL kullanmalıdır.",
  "error.reason.DISCOVERY_CONTEXT_CHANGE_TYPE_UNSUPPORTED":
    "Bir keşif bağlamı değişikliği türü desteklenmiyor.",
  "error.reason.DISCOVERY_HOME_HERO_NOT_FOUND":
    "Keşif ana sayfası öne çıkanı bulunamadı.",
  "error.reason.DISCOVERY_INCREMENTAL_RELOAD_RESOLVES_CHANGED_SUBJECTS_ABOVE_SMG_LIMIT":
    "Keşif artımlı yeniden yüklemesi 250'den fazla değişmiş konuya çözümleniyor; bu SMG sınırının üzerinde.",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_CHANGE_INVALID_PREVIOUS_SUBJECT_JSON":
    "Bekleyen bir keşif değişikliğinin önceki konu JSON'u geçersiz.",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_CHANGE_INVALID_RAW_SUBJECT_JSON":
    "Bekleyen bir keşif değişikliğinin ham konu JSON'u geçersiz.",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_CHANGE_MISSING_RAW_SUBJECT_JSON":
    "Bekleyen bir keşif değişikliğinde ham konu JSON'u eksik.",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_CHANGE_MISSING_SUBJECT_KEY":
    "Bekleyen bir keşif değişikliğinde konu anahtarı eksik.",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_REMATCH_MISSING_PREVIOUS_SUBJECT_KEY":
    "Bekleyen bir keşif yeniden eşleştirmesinde önceki konu anahtarı eksik.",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_REMOVAL_MISSING_SUBJECT_KEY":
    "Bekleyen bir keşif kaldırmasında konu anahtarı eksik.",
  "error.reason.DOWNLOAD_CLIENT_CONFIG_JSON_INVALID":
    "Geçersiz indirme istemcisi yapılandırma JSON'u.",
  "error.reason.DOWNLOAD_PATH_MAPPING_DOWNLOAD_CLIENT_CONFIG_JSON_INVALID":
    "Geçersiz indirme istemcisi yapılandırma JSON'u.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_INVALID":
    "Kayıtlı uzak yol eşlemeleri geçerli değil.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_DUPLICATES_EXISTING_REMOTE_PATH_ROOT":
    "Bir uzak yol eşleme satırı zaten eşlenmiş bir uzak yolu yineliyor.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_INVALID":
    "Her uzak yol eşleme satırı UZAK => YEREL biçimini kullanmalıdır.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_LOCAL_PATH_INVALID":
    "Bir uzak yol eşlemesinin yerel yolu mutlak olmalıdır.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_REMOTE_PATH_CANNOT_END_WHITESPACE":
    "Bir uzak yol eşlemesinin uzak yolu boşlukla bitemez.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_REMOTE_PATH_CANNOT_START_WHITESPACE":
    "Bir uzak yol eşlemesinin uzak yolu boşlukla başlayamaz.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_REQUIRES_LOCAL_PATH":
    "Bir uzak yol eşleme satırında yerel yol eksik.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_REQUIRES_REMOTE_PATH":
    "Bir uzak yol eşleme satırında uzak yol eksik.",
  "error.reason.EVENTS_ACTIVE_PLUGIN_INSTALL_PROGRESS_NOT_FOUND":
    "Bu eklentinin sürmekte olan bir kurulumu yok.",
  "error.reason.EVENTS_EPISODE_NOT_FOUND": "Bölüm bulunamadı.",
  "error.reason.EVENTS_LIBRARY_ACCESS_DENIED": "Bu kitaplığa erişiminiz yok.",
  "error.reason.EXTERNAL_ACCOUNT_IDENTITY_MISMATCH":
    "Dış hesap zaten farklı bir sağlayıcı kimliğine bağlı.",
  "error.reason.EXTERNAL_ACCOUNT_LINKED_ELSEWHERE":
    "Bu hesap zaten başka bir kullanıcıya bağlı.",
  "error.reason.EXTERNAL_IMPORT_API_VERSION_EXPECTED_ONE_UNSUPPORTED":
    "Dış uygulamanın API sürümü desteklenmiyor.",
  "error.reason.EXTERNAL_IMPORT_COULD_NOT_DETERMINE_VERSION":
    "Dış uygulamanın sürümü belirlenemedi.",
  "error.reason.EXTERNAL_IMPORT_DID_NOT_REPORT_API_VERSION":
    "Dış uygulama bir API sürümü bildirmedi.",
  "error.reason.EXTERNAL_IMPORT_INVALID_HOST":
    "Kaynak URL'sinin ana makinesi geçersiz.",
  "error.reason.EXTERNAL_IMPORT_SESSION_GONE":
    "İçe aktarma oturumu artık yok. Yeniden bağlanın.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_APPLICATION_MISMATCH":
    "Kaynak URL'si farklı bir uygulamaya ait.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_URL_INVALID": "Kaynak URL'si geçersiz.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_URL_QUERY_OR_FRAGMENT":
    "Kaynak URL'si sorgu dizesi veya parça içermemelidir.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_UNREACHABLE":
    "Kaynak uygulamaya ulaşılamadı. URL'yi ve uygulamanın çalıştığını denetleyin.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_UNAUTHORIZED":
    "Kaynak uygulama API anahtarını reddetti.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_RATE_LIMITED":
    "Kaynak uygulamaya çok fazla istek gönderildi. Biraz sonra yeniden deneyin.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_ENDPOINT_MISSING":
    "Kaynak uygulama beklenen API'yi sunmuyor. URL'yi ve temel yolunu denetleyin.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_UNEXPECTED_RESPONSE":
    "Kaynak uygulama Scryer'ın okuyamadığı bir yanıt döndürdü.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_RESPONSE_TOO_LARGE":
    "Kaynak uygulama Scryer'ın kabul ettiğinden fazla veri döndürdü.",
  "error.reason.RULE_IMPORT_INVALID_REQUEST":
    "Bu kural içe aktarma isteği geçerli değil.",
  "error.reason.RULE_IMPORT_REQUEST_CHANGED":
    "Bu içe aktarma zaten farklı bir kaynakla başlatıldı. Yeni bir içe aktarma başlatın.",
  "error.reason.RULE_IMPORT_NOT_OWNED":
    "Bu kural içe aktarması yok ya da başka bir kullanıcıya ait.",
  "error.reason.RULE_IMPORT_QUEUE_FULL":
    "Çok fazla kural içe aktarması çalışıyor. Birinin bitmesini bekleyin.",
  "error.reason.RULE_IMPORT_API_KEY_REQUIRED":
    "Bu kaynak için bir API anahtarı gerekli.",
  "error.reason.RULE_IMPORT_TRANSLATOR_UNAVAILABLE":
    "Scryer bu kaynaktaki kuralları henüz dönüştüremiyor.",
  "error.reason.RULE_IMPORT_FETCH_FAILED":
    "Kurallar kaynak uygulamadan okunamadı.",
  "error.reason.RULE_IMPORT_TOO_MANY_ITEMS":
    "Kaynakta bir içe aktarmanın kabul ettiğinden fazla kural var.",
  "error.reason.RULE_IMPORT_INTERRUPTED":
    "Kural içe aktarması bitmeden kesildi.",
  "error.reason.RULE_IMPORT_ALREADY_EXISTS":
    "Bu adla bir kural zaten var, bu yüzden atlandı.",
  "error.reason.RULE_IMPORT_ITEM_FAILED": "Bu kural içe aktarılamadı.",
  "error.reason.RULE_IMPORT_PROFILES_UNAVAILABLE":
    "Bazı kalite profilleri kaynaktan okunamadı.",
  "error.reason.RULE_IMPORT_TOO_MANY_PROFILE_SOURCES":
    "Kaynak, bir içe aktarmanın okuduğundan fazla bağlı uygulamaya başvuruyor.",
  "error.reason.RULE_IMPORT_FORMAT_UNTRANSLATABLE":
    "Bu özel format Scryer'ın dönüştüremediği koşullar kullanıyor, bu yüzden kural kaydedilmedi.",
  "error.reason.RULE_IMPORT_FORMAT_UNREADABLE":
    "Bu özel format okunamadı, bu yüzden kural kaydedilmedi.",
  "error.reason.RULE_IMPORT_PROFILE_SCORES_UNMATCHED":
    "Kalite profilleri bu formatı farklı puanlıyor ve Scryer bunların bazılarını tek bir Scryer kalite profiliyle eşleştiremiyor. Siz inceleyene kadar kuralın puanı 0'dır.",
  "error.reason.RULE_IMPORT_PLAN_FAILED":
    "Scryer içe aktarmayı kendi ayarlarından hazırlayamadı. Hiçbir kural kaydedilmedi.",
  "error.reason.RULE_IMPORT_PROFILE_SCORES_APPLIED":
    "Puan, aynı adlı Scryer kalite profilini izler.",
  "error.reason.RULE_IMPORT_FORMAT_UNSCORED":
    "Her kalite profili bu formata 0 puan veriyor, bu yüzden kuralın puanı 0.",
  "error.reason.RULE_IMPORT_GROUP_UNTRANSLATABLE":
    "Bu kural grubu dönüştürülemedi, bu yüzden elle tamamlanacak bir başlangıç kuralı olarak kaydedildi.",
  "error.reason.MAINTAINERR_IMPORT_JSON_TOO_LARGE":
    "Maintainerr bir içe aktarmanın okuduğundan fazla veri döndürdü.",
  "error.reason.MAINTAINERR_IMPORT_GROUPS_JSON_INVALID":
    "Maintainerr'ın kural grupları okunamadı.",
  "error.reason.MAINTAINERR_IMPORT_CONSTANTS_JSON_INVALID":
    "Maintainerr'ın kural kataloğu okunamadı.",
  "error.reason.MAINTAINERR_IMPORT_GROUPS_TOO_MANY":
    "Maintainerr'da bir içe aktarmanın kabul ettiğinden fazla kural grubu var.",
  "error.reason.MAINTAINERR_IMPORT_PROFILES_JSON_INVALID":
    "Maintainerr'ın döndürdüğü Sonarr veya Radarr kalite profilleri okunamadı.",
  "error.reason.EXTERNAL_IMPORT_VERSION_EXPECTED_MAJOR_NEWER_UNSUPPORTED":
    "Dış uygulamanın bu sürümü desteklenmiyor; daha yeni bir ana sürüm gerekli.",
  "error.reason.FOLDER_OWNERSHIP_CANNOT_CLAIM_LIBRARY_ROOT_TITLE_FOLDER":
    "Bir kitaplık kökü yapım klasörü olarak sahiplenilemez.",
  "error.reason.FOLDER_OWNERSHIP_CANNOT_COMPARE_FOLDER_FOLDER_OWNED_TITLE":
    "Klasör başka bir yapıma ait bir klasörle karşılaştırılamıyor.",
  "error.reason.FOLDER_OWNERSHIP_CANNOT_INSPECT_FOLDER_OWNED_ANOTHER_TITLE":
    "Başka bir yapıma ait bir klasör incelenemez.",
  "error.reason.FOLDER_OWNERSHIP_CANNOT_INSPECT_TITLE_FOLDER":
    "Yapım klasörü incelenemiyor.",
  "error.reason.FOLDER_OWNERSHIP_CANNOT_RESOLVE_TITLE_FOLDER":
    "Yapım klasörü çözümlenemiyor.",
  "error.reason.FOLDER_OWNERSHIP_FOLDER_ALREADY_OWNED_TITLE":
    "Klasör zaten başka bir yapıma ait.",
  "error.reason.FOLDER_OWNERSHIP_FOLDER_NOT_TITLE_BOUNDARY":
    "Yapımın kayıtlı klasörü bir yapım klasörü değil, bir kitaplık kökü; önce yapımın klasörünü düzeltin.",
  "error.reason.FOLDER_OWNERSHIP_FOLDER_OVERLAPS_FOLDER_OWNED_TITLE":
    "Klasör başka bir yapıma ait bir klasörle çakışıyor.",
  "error.reason.FOLDER_OWNERSHIP_PATH_OUTSIDE_LIBRARY_ROOT":
    "Kitaplık köklerinin dışındaki bir yapım klasörü sahiplenilemez.",
  "error.reason.FOLDER_OWNERSHIP_RECYCLE_RESTORE_DESTINATION_OVERLAPS_ANOTHER_TITLE_S_OWNED_FOLDER":
    "Geri dönüşümden geri yükleme hedefi başka bir yapımın klasörüyle çakışıyor; geri dönüşümdeki dosyalar korundu.",
  "error.reason.FOLDER_OWNERSHIP_RECYCLE_RESTORE_PATH_OUTSIDE_TITLE_S_CURRENT_OWNED_FOLDER":
    "Geri dönüşümden geri yükleme yolu yapımın geçerli klasörünün dışında; geri yüklemeden önce klasör değişikliğini çözün.",
  "error.reason.FOLDER_OWNERSHIP_TITLE_ALREADY_OWNS_ANOTHER_FOLDER":
    "Bu yapım zaten başka bir klasörün sahibi.",
  "error.reason.FOLDER_OWNERSHIP_TITLE_FOLDER_CHANGED":
    "Bu kaydedilirken yapımın klasörü değişti. Yeniden yükleyip tekrar deneyin.",
  "error.reason.FOLDER_OWNERSHIP_TITLE_FOLDER_INVALID":
    "Yapım klasörü, üst dizine çıkış içermeyen mutlak bir yol olmalıdır.",
  "error.reason.FOLDER_OWNERSHIP_TITLE_FOLDER_NO_EXISTING_ANCESTOR":
    "Yapım klasörünün sürücüsü veya birimi eksik.",
  "error.missingDriveNamed":
    "Yapım klasörüne ulaşılamıyor: {{titleFolder}}. Eksik sürücü veya birim: {{missingDrive}}.",
  "error.weaverVersionUnsupportedNamed":
    "Torrentler Weaver {{requiredVersion}} veya daha yenisini gerektirir; bu Weaver'ın bildirdiği sürüm: {{reportedVersion}}.",
  "error.unprovenLinkLeftBehindNamed":
    "Hedefte oluşturulan bir bağlantının kaynak olduğu kanıtlanamadı ve kaldırılamadı, bu yüzden hâlâ şurada: {{leftBehindPath}}. Kaynak korundu; yeniden denemeden önce o yolu denetleyin.",
  "error.reason.FOLDER_OWNERSHIP_TITLE_FOLDER_PATH_REQUIRED":
    "Yapım klasörü yolu gerekli.",
  "error.reason.FS_SAFETY_CONFIGURED_MEDIA_ROOT_EMPTY":
    "Yapılandırılmış bir medya kökü boş.",
  "error.reason.FS_SAFETY_CONFIGURED_MEDIA_ROOT_NOT_DIRECTORY":
    "Yapılandırılmış bir medya kökü bir dizin değil.",
  "error.reason.FS_SAFETY_CONFIGURED_MEDIA_ROOT_SYMLINK":
    "Yapılandırılmış bir medya kökü bir sembolik bağlantı.",
  "error.reason.FS_SAFETY_CONFIGURED_MEDIA_ROOT_UNAVAILABLE":
    "Yapılandırılmış bir medya kökü kullanılamıyor.",
  "error.reason.FS_SAFETY_CONFIGURED_MEDIA_ROOT_UNREADABLE":
    "Yapılandırılmış bir medya kökü okunamıyor.",
  "error.reason.HTTP_API_EXPLORER_DISABLED": "API gezgini devre dışı.",
  "error.reason.HTTP_API_EXPLORER_MODE_DUPLICATE":
    "Yinelenen API gezgini erişim modu.",
  "error.reason.HTTP_API_EXPLORER_MODE_INVALID":
    "Geçersiz API gezgini erişim modu.",
  "error.reason.HTTP_API_EXPLORER_SESSION_CHANGED":
    "API gezgini oturumu değişti.",
  "error.reason.HTTP_API_EXPLORER_WEB_SESSION_REQUIRED":
    "API gezgini bir web oturumu gerektirir.",
  "error.reason.HTTP_AUTHORIZATION_HEADER_INVALID":
    "Geçersiz yetkilendirme başlığı.",
  "error.reason.HTTP_BACKUP_BUNDLE_NOT_FOUND": "Yedek paketi bulunamadı.",
  "error.reason.HTTP_BACKUP_DOWNLOAD_AUTHORIZATION_INVALID":
    "Yedek indirme yetkilendirmesi geçersiz.",
  "error.reason.HTTP_BACKUP_DOWNLOAD_AUTHORIZATION_REQUIRED":
    "Yedek indirme yetkilendirmesi gerekli.",
  "error.reason.HTTP_BACKUP_FILENAME_INVALID": "Geçersiz yedek dosya adı.",
  "error.reason.HTTP_BACKUP_METADATA_NOT_FOUND": "Yedek üst verisi bulunamadı.",
  "error.reason.HTTP_BACKUP_TICKET_QUERY_FORBIDDEN":
    "Sorgudaki yedek indirme bileti kabul edilmiyor.",
  "error.reason.HTTP_RELEASE_DOWNLOAD_REQUEST_INVALID":
    "Geçersiz sürüm indirme isteği.",
  "error.reason.IDENTITY_ADMINISTRATOR_BOOTSTRAP_SEED_STALE":
    "Varsayılan yönetici tohumu ilk kurulum sırasında değişti.",
  "error.reason.IDENTITY_API_KEY_NOT_ENVIRONMENT_MANAGED":
    "Bu arama kimliğine sahip API anahtarı ortam tarafından yönetilmiyor.",
  "error.reason.IDENTITY_AUTHENTICATION_SESSION_INVALIDATED":
    "Kimlik doğrulama oturumu geçersiz kılındı.",
  "error.reason.IDENTITY_EMBY_ACCOUNT_DISABLED": "Emby hesabı devre dışı.",
  "error.reason.IDENTITY_EMBY_API_KEY_LIST_ACCESS_DENIED":
    "Emby yöneticisi API anahtarlarını listeleyemiyor.",
  "error.reason.IDENTITY_EMBY_AVATAR_ID_INVALID":
    "Geçersiz Emby avatar tanımlayıcısı.",
  "error.reason.IDENTITY_EMBY_BASE_URL_INVALID": "Emby temel URL'si geçersiz.",
  "error.reason.IDENTITY_EMBY_BASE_URL_PATH_FORBIDDEN":
    "Emby temel URL'si yol bölümleri içeremez.",
  "error.reason.IDENTITY_EMBY_BASE_URL_UNSAFE":
    "Emby temel URL'si kimlik bilgisi, sorgu veya parça içermeyen mutlak bir HTTP(S) URL'si olmalıdır.",
  "error.reason.IDENTITY_EMBY_CONNECT_CREDENTIALS_INVALID":
    "Geçersiz Emby Connect kimlik bilgileri.",
  "error.reason.IDENTITY_EMBY_CONNECT_SERVER_ACCESS_DENIED":
    "Emby Connect hesabı yapılandırılan sunucuya erişemiyor.",
  "error.reason.IDENTITY_EMBY_CONNECT_SIGN_IN_FAILED":
    "Emby Connect oturum açma başarısız oldu.",
  "error.reason.IDENTITY_EMBY_CREDENTIALS_INVALID":
    "Geçersiz Emby kimlik bilgileri.",
  "error.reason.IDENTITY_EMBY_CREDENTIAL_INVALID":
    "Emby kimlik bilgisi geçersiz.",
  "error.reason.IDENTITY_EMBY_ENDPOINT_URL_INVALID":
    "Emby uç nokta URL'si geçersiz.",
  "error.reason.IDENTITY_EMBY_LOCAL_ADMINISTRATOR_REQUIRED":
    "Emby hesabı yerel bir yönetici olmalıdır.",
  "error.reason.IDENTITY_EMBY_SERVER_IDENTITY_MISMATCH":
    "Emby sunucu kimliği kayıtlı bağlantıyla eşleşmiyor.",
  "error.reason.IDENTITY_EMBY_SERVER_NOT_RECOGNIZED":
    "Verilen URL bir Emby sunucusu değil.",
  "error.reason.IDENTITY_EMBY_USER_LIST_ACCESS_DENIED":
    "Emby API anahtarı geçersiz veya kullanıcıları listeleyemiyor.",
  "error.reason.IDENTITY_EMBY_USER_VERIFICATION_FAILED":
    "Emby kullanıcı doğrulaması başarısız oldu.",
  "error.reason.IDENTITY_EXTERNAL_ACCOUNT_IDENTITY_REQUIRED":
    "Sahiplenirken dış hesap kimliği bulunmalıdır.",
  "error.reason.IDENTITY_EXTERNAL_ACCOUNT_NOT_FOUND": "Dış hesap bulunamadı.",
  "error.reason.IDENTITY_JELLYFIN_ADMINISTRATOR_REQUIRED":
    "Scryer API anahtarı oluşturmak için Jellyfin hesabı yönetici olmalıdır.",
  "error.reason.IDENTITY_JELLYFIN_ADMIN_CREDENTIALS_INVALID":
    "Geçersiz Jellyfin yönetici kimlik bilgileri.",
  "error.reason.IDENTITY_JELLYFIN_API_KEY_LIST_ACCESS_DENIED":
    "Jellyfin yönetici belirteci API anahtarlarını listeleyemiyor.",
  "error.reason.IDENTITY_JELLYFIN_API_KEY_UNAVAILABLE":
    "Jellyfin API anahtarı kullanılamıyor.",
  "error.reason.IDENTITY_JELLYFIN_API_KEY_URL_INVALID":
    "Jellyfin API anahtarı URL'si geçersiz.",
  "error.reason.IDENTITY_JELLYFIN_API_KEY_USER_LIST_ACCESS_DENIED":
    "Jellyfin API anahtarı geçersiz veya kullanıcı listesi erişimi yok.",
  "error.reason.IDENTITY_JELLYFIN_AUTHENTICATION_URL_INVALID":
    "Jellyfin kimlik doğrulama URL'si geçersiz.",
  "error.reason.IDENTITY_JELLYFIN_BASE_URL_INVALID":
    "Jellyfin temel URL'si geçersiz.",
  "error.reason.IDENTITY_JELLYFIN_BASE_URL_QUERY_FRAGMENT_FORBIDDEN":
    "Jellyfin bağlantısı temel URL'si sorgu veya parça içermemelidir.",
  "error.reason.IDENTITY_JELLYFIN_CREDENTIALS_INVALID":
    "Geçersiz Jellyfin kimlik bilgileri.",
  "error.reason.IDENTITY_JELLYFIN_SERVER_NOT_RECOGNIZED":
    "Verilen URL kendini bir Jellyfin sunucusu olarak tanıtmadı.",
  "error.reason.IDENTITY_JELLYFIN_SYSTEM_INFO_URL_INVALID":
    "Jellyfin sistem bilgisi URL'si geçersiz.",
  "error.reason.IDENTITY_JELLYFIN_USERS_URL_INVALID":
    "Jellyfin kullanıcılar URL'si geçersiz.",
  "error.reason.IDENTITY_JELLYFIN_USER_ID_INVALID":
    "Jellyfin kullanıcı kimliği geçersiz.",
  "error.reason.IDENTITY_JELLYFIN_USER_LIST_ACCESS_DENIED":
    "Jellyfin API anahtarı geçersiz veya kullanıcıları listeleyemiyor.",
  "error.reason.IDENTITY_JELLYFIN_USER_URL_INVALID":
    "Jellyfin kullanıcı URL'si geçersiz.",
  "error.reason.IDENTITY_JELLYFIN_USER_VERIFICATION_FAILED":
    "Jellyfin kullanıcı doğrulaması başarısız oldu.",
  "error.reason.IDENTITY_LAST_SIGN_IN_METHOD_REQUIRED":
    "Kullanılabilir son oturum açma yöntemi kaldırılamaz.",
  "error.reason.IDENTITY_LOGIN_VERIFICATION_CHALLENGE_NOT_FOUND":
    "Oturum açma doğrulama sınaması bulunamadı.",
  "error.reason.IDENTITY_MEDIA_SERVER_BASE_URL_INVALID":
    "Medya sunucusu temel URL'si geçersiz.",
  "error.reason.IDENTITY_MEDIA_SERVER_REFRESH_API_KEY_REQUIRED":
    "Medya sunucusu yenilemesi bir API anahtarı gerektirir.",
  "error.reason.IDENTITY_MEDIA_SERVER_SCAN_API_KEY_REQUIRED":
    "Medya sunucusu katalog taraması bir API anahtarı gerektirir.",
  "error.reason.IDENTITY_MEDIA_SERVER_SIGNAL_USER_ID_REQUIRED":
    "Medya sunucusu sinyal okuması bir sağlayıcı kullanıcı kimliği gerektirir.",
  "error.reason.IDENTITY_OAUTH_CLIENT_DISABLED_UNAVAILABLE":
    "OAuth istemcisi devre dışı veya kullanılamıyor.",
  "error.reason.IDENTITY_OAUTH_GRANT_NOT_FOUND": "OAuth izni bulunamadı.",
  "error.reason.IDENTITY_PASSKEY_DELETION_SESSION_STALE":
    "Geçiş anahtarı silme oturumu artık geçerli değil.",
  "error.reason.IDENTITY_PASSKEY_ENROLLMENT_SESSION_STALE":
    "Geçiş anahtarı kayıt oturumu artık geçerli değil.",
  "error.reason.IDENTITY_PASSWORD_CHANGE_NOT_REQUIRED":
    "Parola değişikliği artık gerekli değil.",
  "error.reason.IDENTITY_PLEX_AUTH_TOKEN_INVALID":
    "Geçersiz Plex kimlik doğrulama belirteci.",
  "error.reason.IDENTITY_PLEX_AUTH_TOKEN_REQUIRED":
    "Plex kimlik doğrulama belirteci gerekli.",
  "error.reason.IDENTITY_PLEX_REFRESH_SERVER_REQUIRED":
    "Plex yenilemesi seçili bir sunucu gerektirir.",
  "error.reason.IDENTITY_PLEX_SCAN_SERVER_REQUIRED":
    "Plex katalog taraması seçili bir sunucu gerektirir.",
  "error.reason.IDENTITY_PLEX_SERVER_ACCESS_DENIED":
    "Plex hesabının yapılandırılan sunucuya erişimi yok.",
  "error.reason.IDENTITY_PLEX_USER_LIST_ACCESS_DENIED":
    "Plex belirteci geçersiz veya kullanıcıları listeleyemiyor.",
  "error.reason.IDENTITY_RECOVERY_CODE_SESSION_STALE":
    "Kurtarma kodu yenileme oturumu artık geçerli değil.",
  "error.reason.IDENTITY_TOTP_CHALLENGE_NOT_FOUND": "TOTP sınaması bulunamadı.",
  "error.reason.IDENTITY_TOTP_CREDENTIAL_NOT_FOUND":
    "TOTP kimlik bilgisi bulunamadı.",
  "error.reason.IDENTITY_TOTP_DISABLEMENT_SESSION_STALE":
    "TOTP devre dışı bırakma oturumu artık geçerli değil.",
  "error.reason.IDENTITY_TOTP_ENROLLMENT_SESSION_STALE":
    "TOTP kayıt oturumu artık geçerli değil.",
  "error.reason.IDENTITY_USER_NOT_FOUND": "Kullanıcı bulunamadı.",
  "error.reason.IDENTITY_USER_UI_SETTINGS_NOT_FOUND":
    "Kullanıcı arayüzü ayarları bulunamadı.",
  "error.reason.IDENTITY_WEBAUTHN_CHALLENGE_NOT_FOUND":
    "WebAuthn sınaması bulunamadı.",
  "error.reason.IDENTITY_WEBAUTHN_CREDENTIAL_NOT_FOUND":
    "WebAuthn kimlik bilgisi bulunamadı.",
  "error.reason.IMPORT_ACTIVE_IMPORT_STREAM_NOT_FOUND":
    "Etkin içe aktarma akışı bulunamadı.",
  "error.reason.IMPORT_ARCHIVE_DISCOVERY_DIRECTORY_DEPTH_LIMIT_EXCEEDED":
    "Arşiv keşfi dizin veya derinlik sınırı aşıldı.",
  "error.reason.IMPORT_ARCHIVE_DISCOVERY_ENTRY_LIMIT_EXCEEDED":
    "Arşiv keşfi girdi sınırı aşıldı.",
  "error.reason.IMPORT_ARCHIVE_ENTRY_ESCAPES_EXTRACTION_DIRECTORY":
    "Arşiv girdisi çıkarma dizininin dışına çıkıyor.",
  "error.reason.ARCHIVE_EXTRACTION_IN_PROGRESS":
    "İndirmenin arşivleri çıkarılıyor; içe aktarma onları bekliyor.",
  "error.reason.ARCHIVE_EXTRACTION_WORKSPACE_OCCUPIED":
    "İndirmenin çıkarma klasöründe Scryer'ın onun için oluşturmadığı bir şey var; yerinde bırakıldı. Klasörü boşaltın, sonra içe aktarmayı yeniden deneyin.",
  "error.reason.ARCHIVE_EXTRACTION_WAITING":
    "İndirmenin arşivlerinin önceki bir çıkarılması başarısız oldu; sonraki denemenin zamanı henüz gelmedi.",
  "error.reason.ARCHIVE_EXTRACTION_FAILED":
    "İndirmenin arşivleri çıkarılamadı; içe aktarma daha sonra yeniden dener.",
  "error.reason.ARCHIVE_EXTRACTION_TIMED_OUT":
    "İndirmenin arşivlerini çıkarmak çok uzun sürdü; içe aktarma daha sonra yeniden dener.",
  "error.reason.ARCHIVE_EXTRACTION_BLOCKED":
    "İndirmenin arşivleri her denemede çıkarılamadı; yeniden denemek için içe aktarmayı yeniden deneyin.",
  "error.reason.ARCHIVE_EXTRACTION_HELD":
    "İndirmenin arşiv çıkarması daha önce engellendi; yeniden denemek için içe aktarmayı yeniden deneyin.",
  "error.reason.BLOCKLIST_IMPORT_NOT_AN_UPGRADE":
    "İndirildi, ancak dosya kitaplıktakinden daha iyi değildi. Yeniden indirilmemesi için her indeksleyicide engellendi.",
  "error.reason.IMPORT_ARCHIVE_EXTRACTION_REQUIRES_RESOLVED_IMPORT_DESTINATION_BEFORE_STAGING_OUTPUT":
    "Arşiv çıkarma, çıktıyı hazırlamadan önce çözümlenmiş bir içe aktarma hedefi gerektirir.",
  "error.reason.IMPORT_ARCHIVE_HOLDS_ARCHIVES_NESTED_MORE_LEVELS_DEEP":
    "Arşiv 2 düzeyden daha derin iç içe arşivler içeriyor.",
  "error.reason.IMPORT_ARCHIVE_HOLDS_MORE_NESTED_ARCHIVES":
    "Arşiv 16'dan fazla iç içe arşiv içeriyor.",
  "error.reason.IMPORT_ARCHIVE_MATCHED_TITLE_BUT_EXTRACTED_WORKSPACE_COULD_NOT_MOVED_WITHOUT_COPYING":
    "Arşiv bir yapımla eşleşti, ancak çıkarılan dosyaları kopyalanmadan yapımın hedefine taşınamadı.",
  "error.reason.IMPORT_ARCHIVE_OUTPUT_DIRECTORY_NOT_INSIDE_STAGING_WORKSPACE":
    "Arşiv çıktı dizini hazırlık çalışma alanının içinde değil.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_DOES_NOT_SUPPORT_EXTRACTION":
    "Arşiv eklentisi bu arşiv biçimini çıkarmayı desteklemiyor.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_MANIFEST_OUTPUT_NOT_REGULAR_FILE":
    "Arşiv eklentisi bildirim çıktısı normal bir dosya değil.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_MANIFEST_SIZE_MISMATCH":
    "Arşiv eklentisinin bildirimi çıkarılan bir dosya için farklı bir boyut listeliyor.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_CONTAINS_SYMLINK":
    "Arşiv eklentisi çıktısı bir sembolik bağlantı içeriyor.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_CONTAINS_TOO_MANY_DIRECTORIES":
    "Arşiv eklentisi çıktısı çok fazla dizin içeriyor.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_CONTAINS_TOO_MANY_ENTRIES":
    "Arşiv eklentisi çıktısı çok fazla girdi içeriyor.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_CONTAINS_TOO_MANY_FILES":
    "Arşiv eklentisi çıktısı çok fazla dosya içeriyor.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_EXCEEDS_BYTES":
    "Arşiv eklentisinin çıktısı 2 TiB sınırını aşıyor.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_NOT_REGULAR_FILE":
    "Arşiv eklentisi çıktısı normal bir dosya değil.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_TOO_LARGE":
    "Arşiv eklentisi çıktısı çok büyük.",
  "error.reason.IMPORT_ARCHIVE_REEXTRACTION_FAILED":
    "Arşiv bir yapımla eşleşti ancak yapımın hedefi altında yeniden çıkarılamadı.",
  "error.reason.IMPORT_ARCHIVE_SOURCE_LIES_INSIDE_OWN_EXTRACTION_OUTPUT":
    "Arşiv kaynağı kendi çıkarma çıktısının içinde.",
  "error.reason.IMPORT_ARCHIVE_SOURCE_METADATA_ESCAPES_SOURCE_DIRECTORY":
    "Arşiv kaynağı üst verisi kaynak dizininin dışına çıkıyor.",
  "error.reason.IMPORT_ARCHIVE_SOURCE_METADATA_EXCEEDS_ENTRY_LIMIT":
    "Arşiv kaynağı üst verisi girdi sınırını aşıyor.",
  "error.reason.IMPORT_ARCHIVE_SOURCE_METADATA_MUST_IDENTIFY_REGULAR_FILE":
    "Arşiv kaynağı üst verisi normal bir dosyayı belirtmelidir.",
  "error.reason.IMPORT_ARCHIVE_SOURCE_NOT_REGULAR_DIRECTORY":
    "Arşiv kaynağı normal bir dizin değil.",
  "error.reason.IMPORT_ARCHIVE_SOURCE_SYMLINK_FORBIDDEN":
    "Arşiv kaynağı sembolik bağlantı olmamalıdır.",
  "error.reason.IMPORT_ARCHIVE_STAGING_OUTPUT_DIRECTORY_NOT_EMPTY":
    "Arşiv hazırlık çıktı dizini boş değil.",
  "error.reason.IMPORT_ARR_SOURCE_WARMUP_RESULT_NOT_FOUND":
    "Sonarr veya Radarr içe aktarma denetimi sonuçları artık yok. Denetimi yeniden başlatın.",
  "error.reason.IMPORT_CHANGED_WHILE_RETRY_REQUESTED":
    "Yeniden deneme istenirken içe aktarma değişti; geçmişini yenileyin.",
  "error.reason.IMPORT_CLEANUP_ATTRIBUTION_MISSING":
    "Kaydedilen temizliğin geçerli bir yönlendirme ilişkilendirmesi yok.",
  "error.reason.IMPORT_CLEANUP_LOCATOR_REUSED_IDENTITY_AMBIGUOUS":
    "Temizlik konum belirleyicisi yeniden kullanılmış veya kimliği belirsiz.",
  "error.reason.IMPORT_CLEANUP_STATE_INVALID":
    "Kaydedilen temizlik durumu geçersiz.",
  "error.reason.IMPORT_CLEANUP_TARGET_IS_OUTPUT_ROOT":
    "İndirme istemcisinin çıktı kökünü silme reddediliyor.",
  "error.reason.IMPORT_CLEANUP_TARGET_OVERLAPS_LIBRARY_ROOT":
    "İndirme istemcisi içeriği yapılandırılmış bir kitaplık köküyle çakıştığı için silinmesi reddediliyor.",
  "error.reason.IMPORT_CLIENT_DOES_NOT_REPORT_COMPLETED_DOWNLOAD":
    "İstemci tamamlanmış bir indirme bildirmiyor; içe aktarmayı yeniden denemek başarısız veya etkin bir indirmeyi yeniden başlatamaz.",
  "error.reason.IMPORT_CLIENT_JOB_ID_NOW_BELONGS_DIFFERENT_DOWNLOAD":
    "İstemci iş kimliği artık farklı bir indirmeye ait; tutulan dosyalar için elle içe aktarmayı kullanın.",
  "error.reason.IMPORT_CLIENT_REPORTED_SUBTITLE_NOT_REGULAR_FILE":
    "İstemcinin bildirdiği altyazı normal bir dosya değil.",
  "error.reason.IMPORT_CLIENT_REPORTED_SUBTITLE_REPARSE_POINT":
    "İstemcinin bildirdiği altyazı bir yeniden ayrıştırma noktası.",
  "error.reason.IMPORT_CLIENT_RETURNED_DIFFERENT_DOWNLOAD_IDENTITY":
    "İstemci farklı bir indirme kimliği döndürdü; yenileyip yeniden deneyin.",
  "error.reason.IMPORT_COMPLETED_DOWNLOAD_NOT_OBSERVED_YET":
    "Tamamlanan indirme henüz görülmedi; görüldüğünde yeniden serbest bırakın.",
  "error.reason.IMPORT_COMPLETED_SOURCE_NO_TRUSTWORTHY_DOWNLOAD_IDENTITY":
    "Tamamlanan kaynağın güvenilir bir indirme kimliği yok; elle içe aktarmayı kullanın.",
  "error.reason.IMPORT_COPY_KEPT_SOURCE_GONE":
    "Kaynakta dosya artık olmadığı için kopya hedefinde tutuldu.",
  "error.reason.IMPORT_DESTINATION_ALIAS_UNKNOWN":
    "Mevcut hedefin kaynak dosyanın kendisi olup olmadığı anlaşılamadı. Hiçbir şey kaldırılmadı. Tutulan bir yol gösteriliyorsa kaynak kendi adında değil, oradadır.",
  "error.reason.IMPORT_DESTINATION_CONTENT_DIFFERS":
    "Bu içe aktarmanın yerleştirmediği bir dosya hedef adı zaten taşıyor ve içeriği kaynağınkinden farklı. Her iki dosya da korundu.",
  "error.reason.IMPORT_DESTINATION_IS_SOURCE":
    "Mevcut hedef kaynak dosyanın kendisi, bu yüzden kaynağı kaldırmak tek kopyayı kaldırır. Hiçbir şey kaldırılmadı.",
  "error.reason.IMPORT_DESTINATION_OCCUPIED":
    "Hedefte bu içe aktarmanın koymadığı bir dosya zaten var. Oradaki hiçbir şeyin yerine geçilmedi.",
  "error.reason.IMPORT_DISC_IMPORT_TARGETS_INVALID":
    "Disk içe aktarma hedefleri açık bölüm eşlemeleriyle tam olarak eşleşmelidir.",
  "error.reason.IMPORT_DISC_SELECTION_CANNOT_INCLUDE_SEPARATE_EPISODE_SERIES_MOVIE_TARGET":
    "Disk seçimi ayrı bir bölüm veya dizi filmi hedefi içeremez.",
  "error.reason.IMPORT_DISC_SELECTION_MAPPING_LIMIT_EXCEEDED_INVALID":
    "Geçersiz disk seçimi veya eşleme sınırı aşıldı.",
  "error.reason.IMPORT_DISC_TITLES_REQUIRE_DISTINCT_EXPLICIT_SINGLE_EPISODE_MAPPINGS":
    "Disk başlıkları birbirinden farklı, açık, tek bölümlük eşlemeler gerektirir.",
  "error.reason.IMPORT_DISK_FULL":
    "Dosyayı içe aktarmak için yeterli disk alanı yok.",
  "error.reason.IMPORT_DOWNLOAD_ALREADY_BEING_IMPORTED":
    "Bu indirme zaten içe aktarılıyor.",
  "error.reason.IMPORT_DOWNLOAD_ALREADY_SETTLED":
    "İndirme zaten sonuçlandı; geçmişini yenileyin.",
  "error.reason.IMPORT_DOWNLOAD_AWAITING_IMPORT_RETRY_RECONCILIATION":
    "Bu indirme içe aktarma yeniden denemesinin uzlaştırılmasını bekliyor.",
  "error.reason.IMPORT_DOWNLOAD_BUSY_IMPORT_CHANGED":
    "İndirme meşgul veya içe aktarma değişti; yenileyip yeniden deneyin.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_COMPLETED_DOWNLOAD_NOT_FOUND":
    "İndirme istemcisinin tamamlanan indirmesi içerik temizliği için kullanılamıyor.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_CONFIGURATION_NO_LONGER_MATCHES_SOURCE":
    "İndirme istemcisi yapılandırması artık bu kaynakla eşleşmiyor; elle içe aktarmayı kullanın.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_NOT_FOUND":
    "İndirme istemcisi bulunamadı.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PATH_MAPPING_UNUSABLE_LOCAL_ROOT":
    "İndirme istemcisi yol eşlemesinin yerel kökü kullanılamaz.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_CLEANUP_CHECKPOINT_NOT_DIRECTORY":
    "İndirme istemcisi içerik temizliği denetim noktası bir dizin değil.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_CLEANUP_REQUIRES_CONFIGURED_CLIENT_ID":
    "İndirme istemcisi içerik temizliği yapılandırılmış bir istemci kimliği gerektirir.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_PATH_INVALID":
    "İndirme istemcisi içerik yolu mutlak olmalıdır.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_PATH_NOT_FILE_DIRECTORY_SYMLINK":
    "İndirme istemcisi içerik yolu bir dosya, dizin veya sembolik bağlantı değil.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_PATH_OUTSIDE_OUTPUT_ROOT":
    "İndirme istemcisi içerik yolu istemcinin çıktı kökünün dışında.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_PATH_TRAVERSES_SYMLINK":
    "İndirme istemcisi içerik yolu bir sembolik bağlantıdan geçiyor.",
  "error.reason.IMPORT_DOWNLOAD_FAILED":
    "İndirme başarısız oldu; içe aktarmadan önce indirmeyi yeniden deneyin.",
  "error.reason.IMPORT_DOWNLOAD_HOLDS_MORE_ARCHIVE_SETS":
    "İndirme 256'dan fazla arşiv kümesi içeriyor.",
  "error.reason.IMPORT_DOWNLOAD_NO_STABLE_IDENTITY_YET":
    "Bu indirmenin henüz sabit bir kimliği yok; kaynakları tutulmaya devam ediyor.",
  "error.reason.IMPORT_DOWNLOAD_NO_TITLE_AUTHORIZE_RELEASE_AGAINST":
    "Bu indirmenin bir içe aktarmasının, serbest bırakılmasını yetkilendirecek bir yapımı yok.",
  "error.reason.IMPORT_DOWNLOAD_PAYLOAD_DIRECTORY_NO_LONGER_REAL_DIRECTORY":
    "İndirme içerik dizini artık gerçek bir dizin değil.",
  "error.reason.IMPORT_DOWNLOAD_PAYLOAD_DIRECTORY_TOO_MANY_ENTRIES_INVENTORY_SAFELY":
    "İndirme içerik dizininde güvenle envanteri çıkarılamayacak kadar çok girdi var.",
  "error.reason.IMPORT_DOWNLOAD_PAYLOAD_INVENTORY_ENTRY_NOT_SAFE_RELATIVE_PATH":
    "Bir indirme içerik envanteri girdisi güvenli bir göreli yol değil.",
  "error.reason.IMPORT_DOWNLOAD_STATE_UNAVAILABLE":
    "İstemcinin geçerli indirme durumu belirlenemedi; geçmişi kullanılabilir olduğunda yeniden deneyin.",
  "error.reason.IMPORT_DOWNLOAD_STILL_BEING_IMPORTED":
    "Bu indirme hâlâ içe aktarılıyor; bu bittiğinde kaynaklarını serbest bırakın.",
  "error.reason.IMPORT_DO_NOT_ACCESS_ANY_LIBRARIES":
    "Hiçbir kitaplığa erişiminiz yok.",
  "error.reason.IMPORT_EPISODE_LOOKUP_FAILED": "Bölüm yüklenemedi.",
  "error.reason.IMPORT_EPISODE_NOT_FOUND": "Bölüm bulunamadı.",
  "error.reason.IMPORT_EPISODIC_DISCS_REQUIRE_PLAYBACK_TITLE_MAPPINGS":
    "Bölümlü diskler oynatma başlığı eşlemeleri gerektirir; film diskleri bölüm eşleyemez.",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_DEDUPKEY_DUPLICATED":
    "Dış içe aktarma kurulumu aynı girdiyi birden fazla kez listeliyor.",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_INSTANCEID_DUPLICATED":
    "Yinelenen dış içe aktarma kurulumu instanceId değeri.",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_CANNOT_EMPTY":
    "Dış içe aktarma kurulumu gizli değer taslağı boş olamaz; bunun yerine taslağı temizleyin.",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_OUT_OF_RANGE":
    "Bir dış içe aktarma kurulumu gizli değeri çok uzun.",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_REQUIRED":
    "Bir dış içe aktarma kurulumu gizli değeri boş olamaz.",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_SUPPORTS_MOST":
    "Dış içe aktarma kurulumu her türden en fazla 500 geçersiz kılmayı destekler.",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_SUPPORTS_MOST_INSTANCE_API_KEYS":
    "Dış içe aktarma kurulumu en fazla 25 kurulum API anahtarını destekler.",
  "error.reason.IMPORT_EXTRACTED_ARCHIVE_WORKSPACE_UNAVAILABLE":
    "Çıkarılan arşiv çalışma alanına erişilemiyor.",
  "error.reason.IMPORT_FILE_NOT_FOUND": "Kaynak dosya bulunamadı.",
  "error.reason.IMPORT_FILE_PAYLOAD_CHANGED_SINCE_IMPORT":
    "Dosya içeriği içe aktarmadan sonra değişti; kaynak ve istemci girdisi tutuluyor.",
  "error.reason.IMPORT_FILE_PAYLOAD_CLEANUP_REQUIRES_DURABLE_JOB_OWNERSHIP":
    "Dosya içeriği temizliği kalıcı iş sahipliği gerektirir.",
  "error.reason.IMPORT_FILE_PAYLOAD_OWNERSHIP_UNVERIFIED":
    "Dosya içeriği sahipliği doğrulanmadı; kaynak ve istemci girdisi tutuluyor.",
  "error.reason.IMPORT_GRAB_DOWNLOAD_CAME_COULD_NOT_RESOLVED":
    "Bu indirmenin geldiği alma işlemi çözümlenemedi; çözümlenebildiğinde yeniden serbest bırakın.",
  "error.reason.IMPORT_IMPORTED_VIDEO_NO_FILENAME_STEM":
    "İçe aktarılan videonun dosya adı kökü yok.",
  "error.reason.IMPORT_IMPORTED_VIDEO_NO_PARENT_DIRECTORY":
    "İçe aktarılan videonun üst dizini yok.",
  "error.reason.IMPORT_INSUFFICIENT_DISK_ALLOWANCE_SCENE_SUBTITLES":
    "Scene altyazıları için disk payı yetersiz; çalışma alanı korundu.",
  "error.reason.IMPORT_IO_FAILED": "Dosya sistemi işlemi başarısız oldu.",
  "error.reason.IMPORT_LIBRARY_ACCESS_DENIED": "Bu kitaplığa erişiminiz yok.",
  "error.reason.IMPORT_MANUAL_IMPORT_CANDIDATE_IDS_INVALID":
    "Elle içe aktarma aday kimlikleri benzersiz olmalıdır.",
  "error.reason.IMPORT_MANUAL_IMPORT_CANDIDATE_ID_REQUIRED":
    "Elle içe aktarma aday kimliği gerekli.",
  "error.reason.IMPORT_MANUAL_IMPORT_CANDIDATE_REQUIRED":
    "En az bir elle içe aktarma adayı gerekli.",
  "error.reason.IMPORT_MANUAL_IMPORT_EPISODE_TARGET_DOES_NOT_BELONG_TITLE":
    "Bir elle içe aktarma bölüm hedefi bu yapıma ait değil.",
  "error.reason.IMPORT_MANUAL_IMPORT_EPISODE_TARGET_UNAVAILABLE":
    "Elle içe aktarma bölüm hedefi kullanılamıyor.",
  "error.reason.IMPORT_MANUAL_IMPORT_FILE_INVALID":
    "Elle içe aktarma dosyasının bir dosya adı olmalıdır.",
  "error.reason.IMPORT_MANUAL_IMPORT_FILE_OUTSIDE_TRUSTED_SOURCE_ROOT":
    "Elle içe aktarma dosyası güvenilir kaynak kökünün dışında.",
  "error.reason.IMPORT_MANUAL_IMPORT_FILE_PATH_OUTSIDE_TRUSTED_SOURCE_ROOT":
    "Elle içe aktarma dosya yolu güvenilir kaynak kökünün dışında.",
  "error.reason.IMPORT_MANUAL_IMPORT_FILE_UNAVAILABLE":
    "Elle içe aktarma dosyasına erişilemiyor.",
  "error.reason.IMPORT_MANUAL_IMPORT_MAPPING_CANNOT_INCLUDE_BOTH_EPISODE_ID_SERIES_MOVIE_LINK_ID":
    "Bir elle içe aktarma eşlemesi bir bölümü veya bağlı bir filmi hedefleyebilir, ikisini birden değil.",
  "error.reason.IMPORT_MANUAL_IMPORT_MAPPING_REQUIRES_EPISODE_ID_SERIES_MOVIE_LINK_ID":
    "Bir elle içe aktarma eşlemesi bir bölümü veya bağlı bir filmi hedeflemelidir.",
  "error.reason.IMPORT_MANUAL_IMPORT_PATH_UNAVAILABLE":
    "Elle içe aktarma yoluna erişilemiyor.",
  "error.reason.IMPORT_MANUAL_IMPORT_REQUEST_ACTOR_NO_LONGER_EXISTS":
    "Elle içe aktarma isteğinin aktörü artık yok.",
  "error.reason.IMPORT_MANUAL_IMPORT_REQUEST_MISSING_ACTOR":
    "Elle içe aktarma isteğinde aktör eksik.",
  "error.reason.IMPORT_MANUAL_IMPORT_SERIES_MOVIE_TARGET_DOES_NOT_BELONG_TITLE":
    "Bir elle içe aktarma dizi filmi hedefi bu yapıma ait değil.",
  "error.reason.IMPORT_MANUAL_IMPORT_SERIES_MOVIE_TARGET_UNAVAILABLE":
    "Elle içe aktarma dizi filmi hedefi kullanılamıyor.",
  "error.reason.IMPORT_MANUAL_IMPORT_SOURCE_CONFLICTING_CANONICAL_DOWNLOAD_IDENTITY":
    "Elle içe aktarma kaynağının standart indirme kimliği çakışıyor.",
  "error.reason.IMPORT_MANUAL_IMPORT_SOURCE_NOT_FILE":
    "Elle içe aktarma kaynağı bir dosya değil.",
  "error.reason.IMPORT_MANUAL_IMPORT_SOURCE_ROOT_NOT_FILE_DIRECTORY":
    "Elle içe aktarma kaynak kökü bir dosya veya dizin değil.",
  "error.reason.IMPORT_MANUAL_IMPORT_SOURCE_ROOT_REQUIRED":
    "Elle içe aktarma kaynak kökü gerekli.",
  "error.reason.IMPORT_MANUAL_IMPORT_SOURCE_ROOT_UNAVAILABLE":
    "Elle içe aktarma kaynak köküne erişilemiyor.",
  "error.reason.IMPORT_MANUAL_IMPORT_TITLE_DOES_NOT_MATCH_SCRYER_SUBMISSION_GRABBED_DOWNLOAD":
    "Elle içe aktarma yapımı bu indirmeyi alan Scryer gönderimiyle eşleşmiyor.",
  "error.reason.IMPORT_MANUAL_TITLE_OUTSIDE_DURABLE_SCRYER_SUBMISSION_TITLE":
    "Elle seçilen yapım, bu indirmenin gönderildiği yapım değil.",
  "error.reason.IMPORT_MAPPED_DISC_EPISODE_NO_LONGER_BELONGS_IMPORT_TITLE":
    "Eşlenen bir disk bölümü artık içe aktarma yapımına ait değil.",
  "error.reason.IMPORT_MEDIA_FILE_CHANGED_BEFORE_IMPORT_METADATA_PUBLISHED":
    "İçe aktarma üst verisi yayımlanmadan önce medya dosyası değişti.",
  "error.reason.IMPORT_MEDIA_FILE_NOT_FOUND": "Medya dosyası bulunamadı.",
  "error.reason.IMPORT_MEDIA_ROOT_REQUIRED":
    "Yapılandırılmış hiçbir medya kökü çözümlenemediği için bu dosya güvenle yükseltilemiyor.",
  "error.reason.IMPORT_MULTIPLE_SCENE_SUBTITLES_MAP_SAME_DESTINATION":
    "Birden fazla scene altyazısı aynı hedefe eşleniyor; kaynaklar korundu.",
  "error.reason.IMPORT_NEWER_IMPORT_ATTEMPT_OWNS_DOWNLOAD":
    "Bu indirme daha yeni bir içe aktarma denemesine ait; geçmişini yenileyin.",
  "error.reason.IMPORT_NOT_HOLDING_SOURCES":
    "Bu içe aktarma kaynaklarını tutmuyor.",
  "error.reason.IMPORT_NO_COMPLETED_IMPORT_ATTEMPT_UNAVAILABLE":
    "Yeniden denenecek tamamlanmış bir içe aktarma denemesi yok; elle içe aktarmayı kullanın.",
  "error.reason.IMPORT_NZBGET_CLEANUP_IDENTITY_CHANGED":
    "NZBGet temizlik kimliği değişti.",
  "error.reason.IMPORT_NZBGET_HISTORY_REMOVAL_WOULD_DELETE_RETAINED_UNVERIFIED_DATA":
    "NZBGet geçmişinden kaldırmak tutulan veya doğrulanmamış verileri siler.",
  "error.reason.IMPORT_NZBGET_NATIVE_DELETION_PARENT_UNAVAILABLE":
    "NZBGet yerel silme üst dizini kullanılamıyor.",
  "error.reason.IMPORT_NZBGET_NATIVE_DELETION_PATH_UNVERIFIED":
    "NZBGet yerel silme yolu doğrulanmadı.",
  "error.reason.IMPORT_NZBGET_TERMINAL_CLEANUP_METADATA_NOT_FOUND":
    "Bu indirmenin NZBGet temizlik ayrıntıları artık yok.",
  "error.reason.IMPORT_PATH_OUTSIDE_LIBRARY_ROOT":
    "Eski dosya geçerli medya köklerinin dışında olduğu için yükseltme reddediliyor; mevcut dosyalar taşınana, değiştirilene veya silinene kadar eski kökü yapılandırılmış tutun.",
  "error.reason.IMPORT_PAYLOAD_DIRECTORY_OWNERSHIP_UNVERIFIED":
    "İçerik dizini sahipliği doğrulanmadı; paylaşılan dizinin silinmesi reddediliyor.",
  "error.reason.IMPORT_PAYLOAD_OVERLAPS_RECYCLE_ROOT":
    "İçerik bir geri dönüşüm köküyle çakışıyor.",
  "error.reason.IMPORT_PAYLOAD_PATH_UNSAFE":
    "İndirme istemcisi içerik yolu bir dosya sistemi kökü olmamalı ve üst dizine çıkış içermemelidir.",
  "error.reason.IMPORT_PERMISSION_DENIED":
    "Dosya sistemi içe aktarmaya erişimi reddetti.",
  "error.reason.IMPORT_PROWLARR_WARMUP_RESULT_NOT_FOUND":
    "Prowlarr içe aktarma denetimi sonuçları artık yok. Denetimi yeniden başlatın.",
  "error.reason.IMPORT_RECORD_CONFLICTS_COMPLETED_SOURCE_IDENTITY":
    "İçe aktarma kaydı tamamlanmış kaynak kimliğiyle çakışıyor; elle içe aktarmayı kullanın.",
  "error.reason.IMPORT_RECYCLE_BIN_CONFIG_REQUIRED":
    "Eski dosyanın kökü için geri dönüşüm kutusu ayarları çözümlenemediği için yükseltme reddediliyor.",
  "error.reason.IMPORT_REGULAR_FILE_REQUIRED":
    "Eski dosya normal bir dosya olmadığı için yükseltme sırasında yerine yenisini koyma reddediliyor.",
  "error.reason.IMPORT_RELEASING_THESE_SOURCES_ALSO_RELEASES_IMPORT_TITLE_MAY_NOT_RESOLVE_IMPORTS":
    "Bu kaynakları serbest bırakmak, içe aktarmalarını çözme izniniz olmayan bir yapıma ait bir içe aktarmayı da serbest bırakır.",
  "error.reason.IMPORT_RESOURCE_NOT_FOUND": "İçe aktarma bulunamadı.",
  "error.reason.IMPORT_RETRY_ALREADY_RUNNING_AWAITING_RECONCILIATION":
    "Bu içe aktarma yeniden denemesi zaten çalışıyor veya uzlaştırma bekliyor.",
  "error.reason.IMPORT_RETRY_IMPORT_RECORD_NOT_FOUND":
    "Yeniden deneme içe aktarma kaydı bulunamadı.",
  "error.reason.IMPORT_RETRY_LIMIT_REACHED":
    "Otomatik içe aktarma yeniden denemeleri durdu: tekrarlanan denemeler ilerleme sağlamadı. Neden giderildiğinde içe aktarmayı yeniden deneyin.",
  "error.reason.IMPORT_DISC_REMUX_ENDED":
    "Disk bir film dosyasına dönüştürülmedi: kopyalama bitmeden sona erdi. Yeniden kopyalamak ya da başka bir başlık seçmek için elle içe aktarmada inceleyin.",
  "error.reason.IMPORT_SAVED_DISC_SELECTION_CHANGED_BEFORE_IMPORT_METADATA_PUBLISHED":
    "Kayıtlı disk seçimi içe aktarma üst verisi yayımlanmadan önce değişti.",
  "error.reason.IMPORT_SCENE_SUBTITLE_AGGREGATE_SIZE_LIMIT_EXCEEDED":
    "Scene altyazısı toplam boyut sınırı aşıldı; çalışma alanı korundu.",
  "error.reason.IMPORT_SCENE_SUBTITLE_DELIVERY_CONTEXT_UNAVAILABLE":
    "Scene altyazısı teslim bağlamı kullanılamıyor.",
  "error.reason.IMPORT_SCENE_SUBTITLE_DESTINATION_ALREADY_EXISTS_DIFFERENT_CONTENTS":
    "Scene altyazısı hedefi farklı içerikle zaten var; kaynak korundu.",
  "error.reason.IMPORT_SCENE_SUBTITLE_DIRECTORY_ENTRY_LIMIT_EXCEEDED":
    "Scene altyazısı dizin girdi sınırı aşıldı.",
  "error.reason.IMPORT_SCENE_SUBTITLE_DIRECTORY_NESTING_LIMIT_EXCEEDED":
    "Scene altyazısı dizin iç içelik sınırı aşıldı.",
  "error.reason.IMPORT_SCENE_SUBTITLE_FILE_COUNT_LIMIT_EXCEEDED":
    "Scene altyazısı dosya sayısı sınırı aşıldı; çalışma alanı korundu.",
  "error.reason.IMPORT_SCENE_SUBTITLE_HANDLE_LIES_OUTSIDE_OWNED_WORKSPACE_REPARSE_POINT":
    "Scene altyazısı tanıtıcısı kendi çalışma alanının dışında veya bir yeniden ayrıştırma noktası.",
  "error.reason.IMPORT_SCENE_SUBTITLE_HANDLE_PATH_INVALID_UTF_16":
    "Scene altyazısı tanıtıcı yolu geçersiz UTF-16.",
  "error.reason.IMPORT_SCENE_SUBTITLE_LIES_OUTSIDE_OWNED_WORKSPACE":
    "Scene altyazısı kendi çalışma alanının dışında.",
  "error.reason.IMPORT_SCENE_SUBTITLE_NOT_BOUNDED_REGULAR_FILE":
    "Scene altyazısı sınırlı boyutta normal bir dosya değil.",
  "error.reason.IMPORT_SCENE_SUBTITLE_NOT_REGULAR_FILE":
    "Scene altyazısı normal bir dosya değil.",
  "error.reason.IMPORT_SCENE_SUBTITLE_PATH_COMPONENT_INVALID":
    "Geçersiz scene altyazısı yol bileşeni.",
  "error.reason.IMPORT_SCENE_SUBTITLE_PATH_CONTAINS_SYMLINK":
    "Scene altyazısı yolu bir sembolik bağlantı içeriyor.",
  "error.reason.IMPORT_SCENE_SUBTITLE_PATH_INVALID":
    "Geçersiz scene altyazısı yolu.",
  "error.reason.IMPORT_SCENE_SUBTITLE_PATH_NO_FILENAME":
    "Scene altyazısı yolunda dosya adı yok.",
  "error.reason.IMPORT_SCENE_SUBTITLE_SIZE_LIMIT_EXCEEDED":
    "Scene altyazısı boyut sınırı aşıldı.",
  "error.reason.IMPORT_SCENE_SUBTITLE_STAGING_REQUIRES_OWNED_ARCHIVE_WORKSPACE":
    "Scene altyazısı hazırlığı sahip olunan bir arşiv çalışma alanı gerektirir.",
  "error.reason.IMPORT_SCENE_SUBTITLE_STAGING_WORKSPACE_UNAVAILABLE":
    "Scene altyazısı hazırlık çalışma alanı kullanılamıyor.",
  "error.reason.IMPORT_SCENE_SUBTITLE_WORKSPACE_IDENTITY_CHANGED":
    "Scene altyazısı çalışma alanı kimliği değişti.",
  "error.reason.IMPORT_SCHEDULED_SCRIPTS_REQUIRE_SCHEDULE":
    "Zamanlanmış betikler bir zamanlama gerektirir.",
  "error.reason.IMPORT_SCRIPT_NOT_FOUND": "Betik bulunamadı.",
  "error.reason.IMPORT_SCRIPT_S_TRIGGER_CANNOT_CHANGED_AFTER_CREATED":
    "Bir betiğin tetikleyicisi oluşturulduktan sonra değiştirilemez.",
  "error.reason.IMPORT_SOURCE_JOB_FAILED": "Kaynak indirme başarısız oldu.",
  "error.reason.IMPORT_SOURCE_UNAVAILABLE":
    "Elle içe aktarma kaynağı kullanılamıyor.",
  "error.reason.IMPORT_STATUS_ONLY_FAILED_SKIPPED_IMPORTS_RETRIED":
    "Yalnızca başarısız veya atlanan içe aktarmalar yeniden denenebilir.",
  "error.reason.IMPORT_SYMLINK_REFUSED":
    "Eski dosya bir sembolik bağlantı olduğu için yükseltme sırasında yerine yenisini koyma reddediliyor.",
  "error.reason.IMPORT_UNAVAILABLE": "İçe aktarma artık iptal edilemez.",
  "error.reason.IMPORT_UNSAFE_ARCHIVE_ENTRY_PATH":
    "Güvenli olmayan arşiv girdisi yolu.",
  "error.reason.IMPORT_UPGRADE_PREPARATION_FAILED":
    "Yerine geçecek dosya hazırlanamadığı için mevcut dosya tutuldu.",
  "error.reason.IMPORT_UPGRADE_RECYCLE_BIN_PATH_UNSAFE":
    "Geri dönüşüm kutusu yolu güvenli olmadığı için yükseltme reddediliyor.",
  "error.reason.INTEGRATION_ACTION_PERMISSION_DENIED":
    "Bu işlemi yapma izniniz yok.",
  "error.reason.INTEGRATION_API_KEY_APPEARS_MASKED_PLACEHOLDER_ENTER_REAL_KEY":
    "API anahtarı maskelenmiş bir yer tutucu gibi görünüyor — gerçek anahtarı girin.",
  "error.reason.INTEGRATION_ASSIGN_INDEXER_TEST_HTTP_3_CONNECT_THROUGH_DESTINATION":
    "HTTP/3 CONNECT'i hedefi üzerinden test etmek için bir indeksleyici atayın.",
  "error.reason.INTEGRATION_BASE_URL_CREDENTIALS_FORBIDDEN":
    "Temel URL gömülü kimlik bilgileri içermemelidir.",
  "error.reason.INTEGRATION_BASE_URL_HOST_REQUIRED":
    "Temel URL bir ana makine içermelidir.",
  "error.reason.INTEGRATION_BASE_URL_INVALID":
    "Temel URL http veya https kullanmalıdır.",
  "error.reason.INTEGRATION_CHALLENGE_SOLVER_PROXIES_DO_NOT_ACCEPT_USERNAME_PASSWORD":
    "Sınama çözücü proksiler kullanıcı adı veya parola kabul etmez.",
  "error.reason.INTEGRATION_CLIENT_ID_REQUIRED": "İstemci kimliği gerekli.",
  "error.reason.INTEGRATION_CLIENT_NAME_REQUIRED": "İstemci adı boş olamaz.",
  "error.reason.INTEGRATION_CLIENT_TYPE_REQUIRED": "İstemci türü gerekli.",
  "error.reason.INTEGRATION_DOWNLOAD_ALREADY_BEING_PROCESSED":
    "Bu indirme zaten işleniyor.",
  "error.reason.INTEGRATION_DOWNLOAD_ALREADY_RESOLVED":
    "İndirme zaten çözüldü; yok sayılacak bir şey yok.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_CONFIG_INVALID":
    "İndirme istemcisi yapılandırması geçersiz.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_CONFIG_NOT_FOUND":
    "İndirme istemcisi yapılandırması bulunamadı.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_DOES_NOT_SUPPORT_ALL_PROTOCOL_FAMILIES_REQUIRED_INDEXER":
    "İndirme istemcisi indeksleyicinin gerektirdiği her protokol ailesini desteklemiyor.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_DOES_NOT_SUPPORT_PASSWORD_RETRIES":
    "Bu indirme istemcisi parolayla yeniden denemeyi desteklemiyor.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_FIELD_REQUIRED":
    "En az bir indirme istemcisi alanı verilmelidir.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_ITEM_ID_REQUIRED":
    "İndirme istemcisi öğe kimliği gerekli.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_NAME_REQUIRED":
    "İndirme istemcisi adı gerekli.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_TYPE_UNSUPPORTED":
    "Bu indirme istemcisi türü desteklenmiyor.",
  "error.reason.INTEGRATION_DOWNLOAD_NOT_STATE_IMPORTED_HAND_RIGHT_NOW":
    "Bu indirme şu anda elle içe aktarılabilecek bir durumda değil.",
  "error.reason.INTEGRATION_DOWNLOAD_SUBMISSION_NOT_FOUND":
    "İndirme gönderimi bulunamadı.",
  "error.reason.INTEGRATION_DOWNLOAD_UNAVAILABLE":
    "İndirme artık elle içe aktarma için kullanılamıyor.",
  "error.reason.INTEGRATION_ENABLE_PROXY_BEFORE_TESTING_OUTBOUND_ROUTE":
    "Giden rotasını test etmeden önce bu proksiyi etkinleştirin.",
  "error.reason.INTEGRATION_FIELD_REQUIRED": "Gerekli bir alan boş.",
  "error.reason.INTEGRATION_HELD_SOURCES_COULD_NOT_SETTLED":
    "Tutulan kaynaklar sonuçlandırılamadı.",
  "error.reason.INTEGRATION_HTTP_3_CONNECT_ENDPOINT_INVALID":
    "HTTP/3 CONNECT uç noktası yol, sorgu veya parça içermeyen https://host[:port] biçiminde olmalıdır.",
  "error.reason.INTEGRATION_HTTP_3_CONNECT_REQUIRES_HTTPS_ENDPOINT":
    "HTTP/3 CONNECT bir https uç noktası gerektirir.",
  "error.reason.INTEGRATION_HTTP_PROXY_BASE_URL_INVALID":
    "HTTP proksi temel URL'si http veya https kullanmalıdır.",
  "error.reason.INTEGRATION_INDEXER_CONFIG_ID_REQUIRED":
    "İndeksleyici yapılandırma kimliği gerekli.",
  "error.reason.INTEGRATION_INDEXER_CONFIG_INVALID":
    "İndeksleyici yapılandırması geçersiz.",
  "error.reason.INTEGRATION_INDEXER_CONFIG_JSON_INVALID":
    "İndeksleyici ayarları bir JSON nesnesi olmalıdır.",
  "error.reason.INTEGRATION_INDEXER_CONFIG_NOT_FOUND":
    "İndeksleyici yapılandırması bulunamadı.",
  "error.reason.INTEGRATION_INDEXER_CONNECTION_TEST_DID_NOT_RETURN_VALID_NEWZNAB_CAPS_DOCUMENT":
    "İndeksleyici bağlantı testi geçerli bir Newznab caps belgesi döndürmedi.",
  "error.reason.INTEGRATION_INDEXER_CONNECTION_TEST_FAILED":
    "İndeksleyici bağlantı testi başarısız oldu.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_CONNECTION_TEST_FAILED":
    "İndirme istemcisi bağlantı testi başarısız oldu.",
  "error.reason.INTEGRATION_INDEXER_CONNECTION_UNREACHABLE":
    "İndeksleyiciye ulaşılamadı.",
  "error.reason.INTEGRATION_INDEXER_CONNECTION_URL_REQUIRED":
    "İndeksleyici bağlantı URL'si gerekli.",
  "error.reason.INTEGRATION_INDEXER_DOES_NOT_SUPPORT_TORRENTS_SO_SEEDING_PROFILE_CANNOT_ASSIGNED":
    "Bu indeksleyici torrentleri desteklemiyor, bu yüzden ona gönderim profili atanamaz.",
  "error.reason.INTEGRATION_INDEXER_FIELD_REQUIRED":
    "En az bir indeksleyici alanı verilmelidir.",
  "error.reason.INTEGRATION_INDEXER_ID_REQUIRED":
    "İndeksleyici kimliği gerekli.",
  "error.reason.INTEGRATION_INDEXER_NAME_REQUIRED":
    "İndeksleyici adı boş olamaz.",
  "error.reason.INTEGRATION_INDEXER_PROVIDER_DECLARES_MULTIPLE_CONNECTION_URL_CONFIG_FIELDS":
    "İndeksleyici eklentisi birden fazla bağlantı URL'si alanı bildiriyor.",
  "error.reason.INTEGRATION_INDEXER_PROVIDER_DOES_NOT_DECLARE_SUPPORTED_PROTOCOL_FAMILY":
    "İndeksleyici sağlayıcısı desteklenen bir protokol ailesi bildirmiyor.",
  "error.reason.INTEGRATION_INDEXER_PROVIDER_TYPE_UNSUPPORTED":
    "Bu indeksleyici sağlayıcı türü desteklenmiyor.",
  "error.reason.INTEGRATION_INDEXER_PROVIDER_UNAVAILABLE":
    "İndeksleyici sağlayıcısı kullanılamıyor.",
  "error.reason.INTEGRATION_INDEXER_REQUEST_REJECTED":
    "İndeksleyici isteği reddetti.",
  "error.reason.INTEGRATION_INDEXER_SETTINGS_CHANGED_DURING_VALIDATION":
    "İndeksleyici ayarları doğrulama sırasında değişti; yeniden yükleyip tekrar test edin.",
  "error.reason.INTEGRATION_LIBRARY_ACCESS_DENIED":
    "Bu kitaplığa erişiminiz yok.",
  "error.reason.INTEGRATION_MANAGED_CHILD_INDEXERS_CANNOT_SYNCED_DIRECTLY":
    "Yönetilen alt indeksleyiciler doğrudan eşitlenemez.",
  "error.reason.INTEGRATION_MANAGED_CHILD_INDEXERS_CONTROLLED_THEIR_PARENT_SYNC":
    "Yönetilen alt indeksleyicileri üst eşitlemeleri denetler.",
  "error.reason.INTEGRATION_MANAGED_CHILD_INDEXERS_CONTROLLED_THEIR_PARENT_SYNC_CANNOT_EDITED_DIRECTLY":
    "Yönetilen alt indeksleyicileri üst eşitlemeleri denetler ve doğrudan düzenlenemezler.",
  "error.reason.INTEGRATION_MANAGED_CHILD_INDEXER_REQUIRES_CHILD_KEY":
    "Yönetilen alt indeksleyici bir alt anahtar gerektirir.",
  "error.reason.INTEGRATION_MANAGED_CHILD_INDEXER_REQUIRES_PARENT":
    "Yönetilen alt indeksleyici bir üst öğe gerektirir.",
  "error.reason.INTEGRATION_MANAGED_CHILD_PLAN_CONTAINS_DUPLICATE_CHILD_KEY":
    "Yönetilen alt plan aynı alt anahtarı birden fazla kez listeliyor.",
  "error.reason.INTEGRATION_MANAGED_CHILD_PLAN_ENTRIES_REQUIRE_CHILD_KEY":
    "Her yönetilen alt indeksleyici girdisinin bir alt anahtarı olmalıdır.",
  "error.reason.INTEGRATION_MANAGED_CHILD_REQUIRES_NAME":
    "Yönetilen bir alt öğe bir ad gerektirir.",
  "error.reason.INTEGRATION_MANAGED_CHILD_REQUIRES_PROVIDER_TYPE":
    "Yönetilen bir alt öğe bir sağlayıcı türü gerektirir.",
  "error.reason.INTEGRATION_MANAGED_CHILD_ROUTING_CONTAINS_DUPLICATE_SCOPE":
    "Yönetilen alt yönlendirme aynı kapsamı birden fazla kez listeliyor.",
  "error.reason.INTEGRATION_MANAGED_CHILD_ROUTING_SCOPE_UNSUPPORTED":
    "Bir yönetilen alt yönlendirme kapsamı desteklenmiyor.",
  "error.reason.INTEGRATION_MANAGED_INDEXERS_CANNOT_USE_PROXY":
    "Yönetilen indeksleyiciler proksi kullanamaz; sınama çözme işini yöneten uygulama üstlenir.",
  "error.reason.INTEGRATION_MANUAL_IMPORT_CANDIDATE_UNAVAILABLE":
    "Elle içe aktarma adayı kullanılamıyor.",
  "error.reason.INTEGRATION_MANUAL_IMPORT_FILES_UNAVAILABLE":
    "Elle içe aktarma dosyaları artık yok.",
  "error.reason.INTEGRATION_MANUAL_IMPORT_OTHER_PICK_QUEUED":
    "Bu indirmenin farklı seçimlerle başka bir elle içe aktarması zaten kuyrukta veya çalışıyor. Bu seçim kullanılmadı: onun bitmesini bekleyin, ardından yeniden içe aktarın.",
  "error.reason.INTEGRATION_MANUAL_IMPORT_SELECTION_CHANGED":
    "Elle içe aktarma seçimi değişti; içe aktarma iletişim kutusunu yeniden açın.",
  "error.reason.INTEGRATION_MANUAL_IMPORT_SELECTION_TITLE_UNAVAILABLE":
    "Elle içe aktarma seçiminin yapımı kullanılamıyor.",
  "error.reason.INTEGRATION_MANUAL_IMPORT_SELECTION_UNAVAILABLE":
    "Elle içe aktarma seçimi kullanılamıyor; içe aktarma iletişim kutusunu yeniden açın.",
  "error.reason.INTEGRATION_MANUAL_IMPORT_TITLE_DOES_NOT_MATCH_SCRYER_SUBMISSION_GRABBED_DOWNLOAD":
    "Elle içe aktarma yapımı bu indirmeyi alan Scryer gönderimiyle eşleşmiyor.",
  "error.reason.INTEGRATION_MAPPED_DOWNLOAD_CLIENT_NO_LONGER_EXISTS":
    "Eşlenen bir indirme istemcisi artık yok.",
  "error.reason.INTEGRATION_MAX_QUERIES_PER_MINUTE_OUT_OF_RANGE":
    "Dakika başına en fazla sorgu en az 1 olmalı ya da sınırsız için boş bırakılmalıdır.",
  "error.reason.INTEGRATION_MAX_QUERIES_PER_MINUTE_SET_EACH_MANAGED_INDEXER_NOT_INDEXER_SYNCS_THEM":
    "Dakika başına en fazla sorgu, onları eşitleyen indeksleyicide değil, her yönetilen indeksleyicide ayarlanır.",
  "error.reason.INDEXER_MONTHLY_QUOTA_REQUEST_LIMIT_REACHED":
    "Bu indeksleyicinin yerel olarak yapılandırılan aylık istek sınırına ulaşıldı.",
  "error.reason.INDEXER_MONTHLY_QUOTA_GRAB_LIMIT_REACHED":
    "Bu indeksleyicinin yerel olarak yapılandırılan aylık alma sınırına ulaşıldı.",
  "error.reason.INDEXER_MONTHLY_QUOTA_ACCOUNTING_UNAVAILABLE":
    "Aylık indeksleyici kullanımı kalıcı olarak denetlenemedi; istek reddedildi.",
  "error.reason.INDEXER_MONTHLY_QUOTA_CONFIGURATION_INVALID":
    "Aylık istek ve alma sınırları pozitif tam sayı olmalı ya da sınırsız için boş bırakılmalıdır.",
  "error.reason.INTEGRATION_MINIMUM_SEEDERS_FLOOR_CANNOT_NEGATIVE":
    "En az gönderen alt sınırı negatif olamaz.",
  "error.reason.INTEGRATION_NOT_DNS_SERVER_ADDRESS":
    "Bir DNS girdisi DNS sunucusu adresi değil; `DNS` satırı IP adresleri alır.",
  "error.reason.INTEGRATION_NO_INDEXER_MANAGEMENT_CLIENT_AVAILABLE_PROVIDER_TYPE":
    "Bu sağlayıcı türü için kullanılabilir indeksleyici yönetim istemcisi yok.",
  "error.reason.INTEGRATION_NO_INDEXER_PROVIDER_AVAILABLE_PROVIDER_TYPE":
    "Bu sağlayıcı türü için kullanılabilir indeksleyici sağlayıcısı yok.",
  "error.reason.INTEGRATION_ONLY_SSH_TUNNELS_TAKE_PRIVATE_KEY_PASSPHRASE":
    "Yalnızca SSH tünelleri özel anahtar parolası alır.",
  "error.reason.INTEGRATION_ONLY_SSH_TUNNEL_PROXIES_PIN_HOST_KEY":
    "Yalnızca SSH tüneli proksileri bir ana makine anahtarını sabitler.",
  "error.reason.INTEGRATION_ONLY_TUNNELS_TAKE_PRIVATE_KEY":
    "Yalnızca tüneller özel anahtar alır.",
  "error.reason.INTEGRATION_PASSWORD_RETRY_REQUIRES_EXACT_DOWNLOAD_CLIENT":
    "Parolayla yeniden deneme belirli bir indirme istemcisi gerektirir.",
  "error.reason.INTEGRATION_PLUGIN_RETURNED_INVALID_CONFIG_FIELDS":
    "Eklenti geçersiz yapılandırma alanları döndürdü.",
  "error.reason.INTEGRATION_PRIVATE_KEY_INVALID":
    "Özel anahtar, -----BEGIN ile başlayıp ----- ile biten bir PEM bloğu olmalıdır.",
  "error.reason.INTEGRATION_PROVIDER_TYPE_DOES_NOT_SUPPORT_MANAGED_CHILD_SYNC":
    "Bu sağlayıcı türü yönetilen alt eşitlemeyi desteklemiyor.",
  "error.reason.INTEGRATION_PROVIDER_TYPE_REQUIRED":
    "Sağlayıcı türü boş olamaz.",
  "error.reason.INTEGRATION_PROWLARR_INDEXERS_CANNOT_USE_CHALLENGE_SOLVERS":
    "Prowlarr indeksleyicileri sınama çözücü kullanamaz; sınamaları Prowlarr yönetir.",
  "error.reason.INTEGRATION_PROWLARR_MANAGEMENT_PARENTS_CANNOT_ASSIGNED_SEEDING_PROFILE":
    "Prowlarr yönetim üst öğelerine gönderim profili atanamaz.",
  "error.reason.INTEGRATION_PROWLARR_MANAGEMENT_PARENTS_CANNOT_MAPPED_DOWNLOAD_CLIENT":
    "Prowlarr yönetim üst öğeleri bir indirme istemcisine eşlenemez.",
  "error.reason.INTEGRATION_PROXIES_DO_NOT_USE_CHALLENGE_SOLVER_PROTOCOL":
    "Bu türdeki proksiler sınama çözücü protokolü kullanmaz.",
  "error.reason.INTEGRATION_PROXY_BASE_URL_HOST_REQUIRED":
    "Proksi temel URL'si bir ana makine içermelidir.",
  "error.reason.INTEGRATION_PROXY_BASE_URL_INVALID":
    "Proksi temel URL'si geçerli değil. Desteklenen bir şema, ana makine ve bağlantı noktası içeren tam bir URL girin.",
  "error.reason.INTEGRATION_PROXY_BASE_URL_REQUIRED":
    "Proksi temel URL'si gerekli.",
  "error.reason.INTEGRATION_PROXY_CONFIGURATION_NOT_FOUND":
    "Proksi yapılandırması bulunamadı.",
  "error.reason.INTEGRATION_PROXY_CONFIG_ASSIGNED_ENABLED_DOWNLOAD_CLIENT_S":
    "Proksi etkin indirme istemcilerine atanmış.",
  "error.reason.INTEGRATION_PROXY_CONFIG_ASSIGNED_ENABLED_INDEXER_S":
    "Proksi etkin indeksleyicilere atanmış.",
  "error.reason.INTEGRATION_PROXY_CONFIG_ASSIGNED_ONE_MORE_DOWNLOAD_CLIENTS":
    "Proksi yapılandırması bir veya daha fazla indirme istemcisine atanmış.",
  "error.reason.INTEGRATION_PROXY_CONFIG_ASSIGNED_ONE_MORE_INDEXERS":
    "Proksi yapılandırması bir veya daha fazla indeksleyiciye atanmış.",
  "error.reason.INTEGRATION_PROXY_CONFIG_ID_REQUIRED":
    "Proksi yapılandırma kimliği gerekli.",
  "error.reason.INTEGRATION_PROXY_CONFIG_NOT_FOUND":
    "Proksi yapılandırması bulunamadı.",
  "error.reason.INTEGRATION_PROXY_CREDENTIALS_INVALID":
    "Proksi kimlik bilgileri geçersiz.",
  "error.reason.INTEGRATION_PROXY_DISABLED_DOWNLOAD_CLIENT":
    "Bu indirme istemcisi için proksi devre dışı.",
  "error.reason.INTEGRATION_PROXY_DISABLED_INDEXER":
    "Bu indeksleyici için proksi devre dışı.",
  "error.reason.INTEGRATION_PROXY_FIELD_REQUIRED":
    "En az bir proksi alanı verilmelidir.",
  "error.reason.INTEGRATION_PROXY_NAME_REQUIRED": "Proksi adı gerekli.",
  "error.reason.INTEGRATION_PROXY_PASSWORD_REQUIRES_USERNAME":
    "Proksi parolası bir kullanıcı adı gerektirir.",
  "error.reason.INTEGRATION_PROXY_TIMEOUT_OUT_OF_RANGE":
    "Proksi zaman aşımı 1 ile 120 saniye arasında olmalıdır.",
  "error.reason.INTEGRATION_PROXY_URL_CREDENTIALS_FORBIDDEN":
    "Proksi temel URL'si kimlik bilgisi içermemelidir; kullanıcı adı ve parola alanlarını kullanın.",
  "error.reason.INTEGRATION_REMOTE_DNS_APPLIES_ONLY_SOCKS_PROXIES":
    "Uzak DNS yalnızca SOCKS proksilerine uygulanır.",
  "error.reason.INTEGRATION_SEEDING_PROFILE_FIELD_REQUIRED":
    "En az bir gönderim profili alanı verilmelidir.",
  "error.reason.INTEGRATION_SEEDING_PROFILE_ID_REQUIRED":
    "Gönderim profili kimliği gerekli.",
  "error.reason.INTEGRATION_SEEDING_PROFILE_NOT_FOUND":
    "Gönderim profili bulunamadı.",
  "error.reason.INTEGRATION_SEEDING_PROFILE_STILL_ASSIGNED":
    "Gönderim profili hâlâ bir indeksleyiciye veya indirme istemcisine atanmış.",
  "error.reason.INTEGRATION_SOCKS4_PROXIES_DO_NOT_CARRY_CREDENTIALS":
    "SOCKS4 proksileri kimlik bilgisi taşımaz; kimlik doğrulamalı bir proksi için SOCKS5 kullanın.",
  "error.reason.INTEGRATION_SOCKS4_PROXY_BASE_URL_INVALID":
    "SOCKS4 proksi temel URL'si socks4 veya socks4a kullanmalıdır.",
  "error.reason.INTEGRATION_SOCKS5H_SOCKS4A_RESOLVE_NAMES_PROXY":
    "socks5h:// ve socks4a:// şemaları adları proksi üzerinde çözümler. Yerel olarak çözümlemek için socks5:// veya socks4:// kullanın.",
  "error.reason.INTEGRATION_SOCKS5_PROXY_BASE_URL_INVALID":
    "SOCKS5 proksi temel URL'si socks5 veya socks5h kullanmalıdır.",
  "error.reason.INTEGRATION_SSH_PRIVATE_KEY_INVALID":
    "SSH özel anahtarı okunamadı.",
  "error.reason.INTEGRATION_SSH_TUNNELS_DO_NOT_ACCEPT_PASSWORDS":
    "SSH tünelleri parola kabul etmez; Ed25519 veya ML-DSA özel anahtarı kullanın.",
  "error.reason.INTEGRATION_SSH_TUNNELS_REQUIRE_ED25519_PRIVATE_KEY":
    "SSH tünelleri Ed25519 veya ML-DSA özel anahtarı gerektirir.",
  "error.reason.INTEGRATION_SSH_TUNNELS_REQUIRE_USERNAME":
    "SSH tünelleri bir kullanıcı adı gerektirir.",
  "error.reason.INTEGRATION_SSH_TUNNEL_BASE_URL_INVALID":
    "SSH tüneli temel URL'si ssh kullanmalıdır.",
  "error.reason.INTEGRATION_STORED_PROXY_PROTOCOL_DOES_NOT_MATCH_PROVIDER":
    "Kayıtlı proksi protokolü sağlayıcısıyla eşleşmiyor.",
  "error.reason.INTEGRATION_TEST_URL_INVALID":
    "Test URL'si HTTP veya HTTPS kullanmalı ve kimlik bilgisi içermemelidir.",
  "error.reason.INTEGRATION_TRACKED_DOWNLOAD_BUSY_PROCESSING":
    "Bu izlenen indirme işlenmekle meşgul.",
  "error.reason.INTEGRATION_TRACKED_DOWNLOAD_NOT_FOUND":
    "İzlenen indirme bulunamadı.",
  "error.reason.INTEGRATION_TRACKED_DOWNLOAD_NOT_IGNORABLE":
    "Yalnızca içe aktarması engellenmiş veya başarısız olmuş bir indirme yok sayılabilir.",
  "error.reason.INTEGRATION_TRACKED_DOWNLOAD_NOT_WAITING_FOR_IMPORT_RETRY":
    "Şimdi yalnızca yeniden denemeyi bekleyen bir içe aktarma yeniden denenebilir.",
  "error.reason.INTEGRATION_TUNNEL_MTU_OUT_OF_RANGE":
    "Tünel MTU'su izin verilen aralığın dışında.",
  "error.reason.INTEGRATION_WIREGUARD_ADDRESS_INVALID":
    "WireGuard arayüz adresi geçersiz.",
  "error.reason.INTEGRATION_WIREGUARD_ADDRESS_REQUIRED":
    "WireGuard tünelleri en az bir arayüz adresi gerektirir; WireGuard yapılandırmasındaki `Address` satırını kopyalayın (örneğin `10.6.0.2/32`).",
  "error.reason.INTEGRATION_WIREGUARD_BASE_URL_INVALID":
    "WireGuard temel URL'si wireguard kullanmalıdır.",
  "error.reason.INTEGRATION_WIREGUARD_FIELDS_WRONG_TUNNEL_KIND":
    "Eşin ortak anahtarı, önceden paylaşılan anahtar, tünel adresleri, DNS sunucuları, MTU veya keepalive yalnızca WireGuard tünellerinde kullanılır.",
  "error.reason.INTEGRATION_WIREGUARD_KEYS_INVALID":
    "WireGuard anahtarları geçersiz.",
  "error.reason.INTEGRATION_WIREGUARD_TUNNELS_AUTHENTICATE_KEYS_NOT_USERNAME_PASSWORD":
    "WireGuard tünelleri kullanıcı adı veya parolayla değil, anahtarlarla kimlik doğrular.",
  "error.reason.INTEGRATION_WIREGUARD_TUNNELS_NO_HOST_KEY_RESET":
    "WireGuard tünellerinde sıfırlanacak ana makine anahtarı yok.",
  "error.reason.INTEGRATION_WIREGUARD_TUNNELS_REQUIRE_PEER_S_PUBLIC_KEY_PEER_SECTION":
    "WireGuard tünelleri `[Peer]` bölümündeki eşin ortak anahtarını gerektirir.",
  "error.reason.INTEGRATION_WIREGUARD_TUNNELS_REQUIRE_PRIVATE_KEY":
    "WireGuard tünelleri bir özel anahtar gerektirir; WireGuard anahtarları, `wg genkey` çıktısındaki gibi 32 baytlık base64 değerleridir (`=` ile biten 44 karakter).",
  "error.reason.JOB_RELEASE_GRAB_JOBS_INVALID":
    "Sürüm alma işleri alma mutasyonundan başlatılmalıdır.",
  "error.reason.JOB_TASK_FAILED": "İstenen arka plan görevi başarısız oldu.",
  "error.reason.JOB_ACQUISITION_SEARCH_JOBS_INVALID":
    "Edinim arama işleri edinim arama mutasyonundan başlatılmalıdır.",
  "error.reason.JOB_ACTION_PERMISSION_DENIED": "Bu işlemi yapma izniniz yok.",
  "error.reason.JOB_ALREADY_RUNNING": "Bu iş zaten çalışıyor.",
  "error.reason.JOB_APPLICATION_UPGRADE_JOBS_INVALID":
    "Uygulama yükseltme işleri uygulama yükseltme mutasyonundan başlatılmalıdır.",
  "error.reason.JOB_ARTWORK_ENCODING_SHUTTING_DOWN":
    "Görsel kodlama kapanıyor.",
  "error.reason.JOB_BACKGROUND_LIBRARY_REFRESH_TEMPORARILY_DISABLED":
    "Arka planda kitaplık yenileme geçici olarak devre dışı.",
  "error.reason.JOB_CUSTOM_JOB_RUN_DOES_NOT_NAME_SCRIPT":
    "Özel iş çalıştırması bir betik belirtmiyor.",
  "error.reason.JOB_CUSTOM_JOB_RUN_NEEDS_ID_SCHEDULED_SCRIPT_RUN":
    "Özel bir iş çalıştırması, çalıştırılacak zamanlanmış betiğin kimliğini gerektirir.",
  "error.reason.JOB_DISCOVERY_INCREMENTAL_REQUIRES_ACTIVE_GENERATION":
    "Artımlı keşif etkin bir nesil gerektirir.",
  "error.reason.JOB_DISCOVERY_INCREMENTAL_REQUIRES_PREVIOUS_FINGERPRINT":
    "Artımlı keşif önceki bir parmak izi gerektirir.",
  "error.reason.JOB_EMPTYING_RECYCLE_BIN_ALREADY_RUNNING":
    "Geri dönüşüm kutusunu boşaltma zaten çalışıyor.",
  "error.reason.JOB_FULL_HASH_BACKFILL_SHUTTING_DOWN":
    "Tam sağlama doldurma işlemi kapanıyor.",
  "error.reason.JOB_LIBRARY_ACCESS_DENIED": "Bu kitaplığa erişiminiz yok.",
  "error.reason.JOB_LIBRARY_DELETION_JOBS_INVALID":
    "Kitaplık silme işleri kitaplık silinerek başlatılmalıdır.",
  "error.reason.JOB_LOCATION_OPERATIONS_INVALID":
    "Konum işlemleri konum işlemi mutasyonundan başlatılmalıdır.",
  "error.reason.JOB_IMPORT_JOBS_INVALID":
    "İçe aktarmalar bir indirme tamamlandığında veya bir elle içe aktarma kuyruğa alındığında başlar.",
  "error.reason.JOB_SERVICE_PASS_JOBS_INVALID":
    "Bu geçiş, arka plan hizmeti onu çalıştırdığında başlar.",
  "error.reason.JOB_OWN_FLOW_JOBS_INVALID":
    "Bu iş iş listesinden değil, kendi ekranından başlar.",
  "error.reason.JOB_MEDIA_FILE_DELETION_JOBS_INVALID":
    "Medya dosyası silme işleri medya dosyası silme mutasyonundan başlatılmalıdır.",
  "error.reason.JOB_NO_LIBRARIES": "Bu işin üzerinde çalışacağı kitaplık yok.",
  "error.reason.JOB_ONLY_RUN_CONFIGURED_SCHEDULE":
    "Bu iş yalnızca yapılandırılmış zamanlamasında çalışabilir.",
  "error.reason.JOB_PATH_OUTSIDE_LIBRARY_ROOT":
    "Özgün yolu kitaplık köklerinin dışında olduğu için bu geri dönüşüm kutusu girdisini geri yükleme reddediliyor.",
  "error.reason.JOB_RECYCLE_BIN_BATCHES_CANNOT_INCLUDE_SAME_ITEM_MORE_ONCE":
    "Geri dönüşüm kutusu toplu işlemleri aynı öğeyi birden fazla kez içeremez.",
  "error.reason.JOB_RECYCLE_BIN_BATCHES_LIMITED_ITEMS":
    "Geri dönüşüm kutusu toplu işlemleri 250 öğeyle sınırlıdır.",
  "error.reason.JOB_RECYCLE_BIN_ITEM_REQUIRED":
    "En az bir geri dönüşüm kutusu öğesi seçin.",
  "error.reason.JOB_RECYCLE_ENTRY_NOT_FOUND":
    "Geri dönüşüm girdisi bulunamadı.",
  "error.reason.JOB_RECYCLE_OPERATION_ALREADY_RUNNING":
    "Bu geri dönüşüm kutusu girdisi için zaten bir işlem çalışıyor.",
  "error.reason.JOB_RECYCLE_PURGE_JOBS_INVALID":
    "Geri dönüşüm temizleme işleri geri dönüşüm kutusu mutasyonundan başlatılmalıdır.",
  "error.reason.JOB_RECYCLE_RESTORE_ALREADY_RUNNING":
    "Bu geri dönüşüm kutusu girdisi için zaten bir geri yükleme çalışıyor.",
  "error.reason.JOB_RECYCLE_RESTORE_ALREADY_RUNNING_ONE_SELECTED_DESTINATIONS":
    "Seçilen hedeflerden biri için zaten bir geri dönüşümden geri yükleme çalışıyor.",
  "error.reason.JOB_RECYCLE_RESTORE_JOBS_INVALID":
    "Geri dönüşümden geri yükleme işleri geri dönüşümden geri yükleme mutasyonundan başlatılmalıdır.",
  "error.reason.JOB_RECYCLE_RESTORE_PREVIEW_STALE":
    "Geri dönüşümden geri yükleme önizlemesi eskidi; çakışma seçimini yeniden gözden geçirin.",
  "error.reason.JOB_REGULAR_FILE_REQUIRED":
    "Geri yükleme hedefi normal bir dosya olmadığı için yerine yenisini koyma reddediliyor.",
  "error.reason.JOB_REPLACE_RECYCLE_BIN_UNAVAILABLE":
    "Geri dönüşüm kutusu kullanılamadığı için dosyanın yerine yenisini koyma reddediliyor.",
  "error.reason.JOB_RESTORE_DESTINATION_CHANGED_AFTER_CONFIRMATION":
    "Geri yükleme hedefi onaydan sonra değişti; bu öğeyi önizleyip yeniden deneyin.",
  "error.reason.JOB_SCHEDULED_SCRIPT_ALREADY_RUNNING":
    "Bu zamanlanmış betik zaten çalışıyor.",
  "error.reason.JOB_SCHEDULED_SCRIPT_DISABLED":
    "Bu zamanlanmış betik devre dışı.",
  "error.reason.JOB_SCHEDULED_SCRIPT_NO_LONGER_EXISTS":
    "Bu zamanlanmış betik artık yok.",
  "error.reason.JOB_SCRIPT_NOT_FOUND": "Betik bulunamadı.",
  "error.reason.JOB_SCRIPT_NOT_SCHEDULED_SCRIPT":
    "Bu betik zamanlanmış bir betik değil.",
  "error.reason.JOB_SELECTED_RECYCLE_ENTRIES_CANNOT_SHARE_SAME_RESTORE_DESTINATION":
    "Seçilen geri dönüşüm girdileri aynı geri yükleme hedefini paylaşamaz.",
  "error.reason.JOB_SELECT_FILES_SEASONS_TITLES_REFRESH_SCORES":
    "Puanları yenilemek için dosya, sezon veya yapım seçin.",
  "error.reason.JOB_SYMLINK_REFUSED":
    "Geri yükleme hedefi bir sembolik bağlantı olduğu için yerine yenisini koyma reddediliyor.",
  "error.reason.JOB_TITLE_DELETION_JOBS_INVALID":
    "Yapım silme işleri yapım silme mutasyonundan başlatılmalıdır.",
  "error.reason.JOB_TITLE_RENAME_JOBS_INVALID":
    "Yapım yeniden adlandırma işleri yeniden adlandırma mutasyonundan başlatılmalıdır.",
  "error.reason.JOB_VIEW_RECYCLE_BIN_PERMISSION_DENIED":
    "Geri dönüşüm kutusunu görüntüleme izniniz yok.",
  "error.reason.LIBRARY_AUTOMATIC_TITLE_DISCOVERY_DEPTH_LIMIT_REACHED":
    "Otomatik yapım keşfi derinlik sınırına ulaşıldı.",
  "error.reason.LIBRARY_BATCH_SIZE_OUT_OF_RANGE":
    "Toplu işlem boyutu pozitif olmalıdır.",
  "error.reason.LIBRARY_COLLECTION_DOES_NOT_BELONG_TITLE":
    "Koleksiyon bu yapıma ait değil.",
  "error.reason.LIBRARY_CONFIGURED_ROOT_FOLDER_INVALID":
    "Yapılandırılmış bir kök klasör geçersiz.",
  "error.reason.LIBRARY_DEFAULT_LIBRARIES_CANNOT_DELETED":
    "Varsayılan kitaplıklar silinemez.",
  "error.reason.LIBRARY_DEFAULT_LIBRARY_NOT_FOUND":
    "Bu medya türünün varsayılan kitaplığı yok.",
  "error.reason.LIBRARY_DEFAULT_MONITOR_TYPE_INVALID":
    "Bu kitaplığın desteklediği bir varsayılan takip seçin.",
  "error.reason.LIBRARY_DELETE_TARGET_NOT_FILE":
    "Tek dosya silmede bir dizini silme reddediliyor.",
  "error.reason.LIBRARY_DELETE_TARGET_OUTSIDE_ROOTS":
    "Yapılandırılmış kök klasörlerin dışında olduğu için bu yolu silme reddediliyor.",
  "error.reason.LIBRARY_DELETE_TARGET_PARENT_REQUIRED":
    "Üst dizini olmadığı için bu yolu silme reddediliyor.",
  "error.reason.LIBRARY_DELETION_ALREADY_RUNNING":
    "Bu kitaplık zaten siliniyor.",
  "error.reason.LIBRARY_DESTINATION_FOLDER_CONTAINS_INDEPENDENT_UNRESOLVED_TITLE_BOUNDARY":
    "Hedef klasör bağımsız veya çözümlenmemiş bir yapım sınırı içeriyor.",
  "error.reason.LIBRARY_DESTINATION_OCCUPIED":
    "Hedefi dolu olduğu için geri dönüşümdeki bu dosyayı geri yükleme reddediliyor.",
  "error.reason.LIBRARY_EPISODE_FOLDER_OPTIONAL_GROUP_INVALID":
    "Geçersiz bölüm klasörü isteğe bağlı grubu.",
  "error.reason.LIBRARY_EPISODE_FOLDER_PATTERN_INVALID":
    "Geçersiz bölüm klasörü kalıbı.",
  "error.reason.LIBRARY_EPISODE_ID_REQUIRED":
    "En az bir bölüm kimliği gerekli.",
  "error.reason.LIBRARY_EPISODE_SELECTION_REQUIRED":
    "En az bir bölüm seçilmelidir.",
  "error.reason.LIBRARY_EXTERNAL_SUBTITLE_NOT_FOUND":
    "Harici altyazı bulunamadı.",
  "error.reason.LIBRARY_FAILED_ATTACH_PENDING_IMPORT_FILE_SELECTED_MOVIE":
    "Bekleyen içe aktarma dosyası seçilen filme eklenemedi.",
  "error.reason.LIBRARY_FAILED_BIND_PENDING_IMPORT_FILE_SELECTED_EPISODES":
    "Bekleyen içe aktarma dosyası seçilen bölümlere bağlanamadı.",
  "error.reason.LIBRARY_FOLDER_NOT_TITLE_BOUNDARY":
    "Hedef klasör zaten başka yapım klasörleri içeriyor; bu bir yapım klasörü değil, bir düzenleme klasörü.",
  "error.reason.LIBRARY_FOLDER_OWNERSHIP_CONFLICT":
    "Klasör sahipliği çakışmaları bağlanamaz veya sahiplenilemez.",
  "error.reason.LIBRARY_LINKED_FOLDER_REQUIRES_EXPLICIT_OWNERSHIP_RESOLUTION_BEFORE_SCANNING":
    "Bağlı klasör taranmadan önce açıkça sahiplik çözümü gerektirir.",
  "error.reason.LIBRARY_LINKED_FOLDER_TARGET_IN_LIBRARY":
    "Bağlı klasör bir kitaplık klasörünün içine işaret ediyor, bu yüzden dönüştürülmedi.",
  "error.reason.LIBRARY_LINKED_FOLDER_TARGET_IN_TITLE_FOLDER":
    "Bağlı klasör başka bir başlığın klasörünün içine işaret ediyor, bu yüzden dönüştürülmedi.",
  "error.reason.LIBRARY_LINKED_FOLDER_TARGET_UNAVAILABLE":
    "Bağlı klasörün hedefi okunamıyor, bu yüzden dönüştürülmedi.",
  "error.reason.LIBRARY_LINKED_FOLDER_LINKS_NOT_SUPPORTED":
    "Bu kitaplığın depolama alanı bağlantıları tutamıyor, bu yüzden bağlı klasör dönüştürülmedi.",
  "error.reason.LIBRARY_LINKED_FOLDER_CONVERSION_FAILED":
    "Bağlı klasör, bağlantılardan oluşan bir klasöre dönüştürülemedi.",
  "error.reason.LIBRARY_LIFECYCLE_DELETION_FILE_CHANGED":
    "Yaşam döngüsü silme dosyası değişti; yeniden değerlendirme gerekli.",
  "error.reason.LIBRARY_LIFECYCLE_DELETION_FINGERPRINT_CHANGED":
    "Yaşam döngüsü silme parmak izi değişti.",
  "error.reason.LIBRARY_LIFECYCLE_DELETION_TARGETS_CHANGED":
    "Yaşam döngüsü silme hedefleri değişti; yeniden değerlendirme gerekli.",
  "error.reason.LIBRARY_MEDIA_FILE_NOT_FOUND": "Medya dosyası bulunamadı.",
  "error.reason.LIBRARY_MEDIA_IDENTITY_CONFLICTS_PROPOSED_TITLE_FOLDER":
    "Medya kimliği önerilen yapım klasörüyle çakışıyor.",
  "error.reason.LIBRARY_MEDIA_ROOT_REQUIRED":
    "Yapılandırılmış medya kökü olmadığı için bu dosyayı silme veya geri yükleme reddediliyor.",
  "error.reason.LIBRARY_NAME_REQUIRED": "Kitaplık adı gerekli.",
  "error.reason.LIBRARY_NO_ROOT_FOLDERS_UNAVAILABLE":
    "Güvenli silme için kullanılabilir yapılandırılmış kök klasör yok.",
  "error.reason.LIBRARY_NUMBERING_CHANGE_REQUIRES_RENAME":
    "Bu yapımın dosyaları var, bu yüzden kitaplık numaralandırması yalnızca dosyaları taşıyan yeniden adlandırmayla birlikte değişir.",
  "error.reason.LIBRARY_NUMBERING_CHOICE_NOT_PENDING":
    "Bu bekleyen içe aktarma bir kitaplık numaralandırması seçimi beklemiyor.",
  "error.reason.LIBRARY_NUMBERING_SWITCH_PLAN_BLOCKED":
    "Bazı dosyalar yeni numaralandırmaya taşınamıyor, bu yüzden numaralandırma değiştirilmedi.",
  "error.reason.LIBRARY_LAYOUT_NOT_WRITTEN":
    "Bu numaralandırmanın bölüm düzeni kaydedilemedi, bu yüzden numaralandırma ve dosyalar olduğu gibi bırakıldı.",
  "error.reason.LIBRARY_NUMBERING_RESTORE_FAILED":
    "Numaralandırma değiştirildi, ancak bölüm düzeni kaydedilemedi ve önceki numaralandırma geri getirilemedi. Hiçbir dosya taşınmadı.",
  "error.reason.LIBRARY_ONE_MORE_SELECTED_EPISODES_DO_NOT_BELONG_TARGET_TITLE":
    "Seçilen bölümlerden bir veya daha fazlası hedef yapıma ait değil.",
  "error.reason.LIBRARY_ONLY_PROVIDER_BACKED_DOWNLOADED_SUBTITLES_BLOCKLISTED":
    "Yalnızca bir sağlayıcıdan indirilen altyazılar engellenenler listesine eklenebilir.",
  "error.reason.LIBRARY_OWNED_FOLDER_UNAVAILABLE":
    "Sahip olunan klasör kullanılamıyor.",
  "error.reason.LIBRARY_PATH_CANNOT_ESCAPE_ROOT": "Yol kökünün dışına çıkamaz.",
  "error.reason.LIBRARY_PATH_COMPONENT_INVALID":
    "Yol veya adlandırma şablonu geçersiz bir yol bileşeni içeriyor; yalnızca . ve .. dışında, göreli ve boş olmayan bileşenler kullanın.",
  "error.reason.LIBRARY_PATH_INVALID": "Yol mutlak olmalıdır.",
  "error.reason.LIBRARY_PATH_NOT_DIRECTORY": "Kitaplık yolu bir dizin değil.",
  "error.reason.LIBRARY_PATH_OUTSIDE_LIBRARY_ROOT":
    "Yapılandırılmış medya köklerinin dışında olduğu için bu yolu silme veya geri yükleme reddediliyor.",
  "error.reason.LIBRARY_PENDING_IMPORT_ALREADY_BEING_RESOLVED":
    "Bu bekleyen içe aktarma zaten çözülüyor.",
  "error.reason.LIBRARY_PENDING_IMPORT_DIRECTORY_CONTAINS_NO_FILES_ATTACH":
    "Bekleyen içe aktarma dizini eklenecek dosya içermiyor.",
  "error.reason.LIBRARY_PENDING_IMPORT_DOES_NOT_KNOWN_TITLE":
    "Bekleyen içe aktarmanın bilinen bir yapımı yok.",
  "error.reason.LIBRARY_PENDING_IMPORT_FILE_UNAVAILABLE":
    "Bekleyen içe aktarma dosyası kullanılamıyor.",
  "error.reason.LIBRARY_PENDING_IMPORT_ID_REQUIRED":
    "Bekleyen içe aktarma kimliği gerekli.",
  "error.reason.LIBRARY_PENDING_IMPORT_IGNORE_BATCH_TOO_LARGE":
    "Aynı anda yok sayılacak bekleyen içe aktarma sayısı çok fazla.",
  "error.reason.LIBRARY_PENDING_IMPORT_NOT_FOUND":
    "Bekleyen içe aktarma bulunamadı.",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_FOLDER_NOT_FILE_SO_CANNOT_BOUND_EPISODES":
    "Bekleyen içe aktarma yolu bir dosya değil, bir klasör, bu yüzden bölümlere bağlanamaz; eski yapım bağlantısı temizlendi, bekleyen içe aktarmaları yeniden yükleyin ve klasörü yeniden bir yapıma ekleyin.",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_INVALID":
    "Bekleyen içe aktarma yolu eksik veya geçersiz.",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_NOT_FILE":
    "Bekleyen içe aktarma yolu bir dosya değil.",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_NOT_FILE_DIRECTORY":
    "Bekleyen içe aktarma yolu bir dosya veya dizin değil.",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_NO_PARENT_FOLDER":
    "Bekleyen içe aktarma yolunun üst klasörü yok.",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_UNAVAILABLE":
    "Bekleyen içe aktarma yolu kullanılamıyor.",
  "error.reason.LIBRARY_PENDING_IMPORT_REQUIRES_EXPLICIT_EPISODE_BINDING":
    "Bekleyen içe aktarma açık bir bölüm bağlaması gerektirir.",
  "error.reason.LIBRARY_RECORDED_MEDIA_PATH_NO_FOLDER":
    "Kayıtlı medya yolunun klasörü yok.",
  "error.reason.LIBRARY_RECORDED_MEDIA_PATH_OUTSIDE_TITLE_S_OWNED_FOLDER":
    "Kayıtlı medya yolu yapımının klasörünün dışında.",
  "error.reason.LIBRARY_RECORDED_SUBTITLE_PATH_OUTSIDE_TITLE_S_OWNED_FOLDER":
    "Kayıtlı altyazı yolu yapımının klasörünün dışında.",
  "error.reason.LIBRARY_RECYCLE_BIN_PATH_UNSAFE":
    "Geri dönüşüm kutusu yolu güvenli olmadığı için bu dosyayı geri dönüşüme gönderme reddediliyor.",
  "error.reason.LIBRARY_RECYCLE_ENTRY_ID_NOT_VALID_OPAQUE_ID":
    "Geri dönüşüm girdisi kimliği geçerli bir opak kimlik değil.",
  "error.reason.LIBRARY_REGULAR_FILE_REQUIRED":
    "Normal bir dosya olmadığı için bu dosyayı silme veya geri yükleme reddediliyor.",
  "error.reason.LIBRARY_RENAMER_DISABLED":
    "Bu medya türü için yeniden adlandırma kapalı.",
  "error.reason.LIBRARY_RENAME_ALREADY_RUNNING":
    "Bu yapım için zaten bir yeniden adlandırma çalışıyor.",
  "error.reason.LIBRARY_RENAME_FOLDERS_OVERLAP":
    "Seçilen yapım klasörleri çakışıyor.",
  "error.reason.LIBRARY_RENAME_PATH_OUTSIDE_ROOT":
    "Önerilen yeniden adlandırma yolu kitaplık kökünün dışında.",
  "error.reason.LIBRARY_RENAME_STALE_PLAN":
    "Bu yeniden adlandırma önizlendikten sonra dosyalar değişti. Yeniden adlandırmayı yeniden önizleyin.",
  "error.reason.LIBRARY_REQUESTED_FACET_DOES_NOT_MATCH_TITLE_FACET":
    "İstenen medya türü yapımın medya türüyle eşleşmiyor.",
  "error.reason.LIBRARY_RESOURCE_NOT_FOUND": "Kitaplık bulunamadı.",
  "error.reason.LIBRARY_ROOTS_NOT_CONFIGURED":
    "Bu medya türü için yapılandırılmış kitaplık kökü yok.",
  "error.reason.LIBRARY_ROOT_ALREADY_ASSIGNED":
    "Bu kitaplık kökü zaten başka bir kitaplık tarafından kullanılıyor.",
  "error.reason.LIBRARY_ROOT_CANNOT_USED": "Bu kitaplık kökü kullanılamaz.",
  "error.reason.LIBRARY_ROOT_DUPLICATED":
    "Kitaplık kökleri bir kitaplık içinde benzersiz olmalıdır.",
  "error.reason.LIBRARY_ROOT_ID_DUPLICATED":
    "Aynı kök iki kez listelenmiş. Her kök için bir girdi tutun.",
  "error.reason.LIBRARY_ROOT_REMOVAL_MISMATCH":
    "Kaldırma için onaylanan kökler artık kaydedilenle eşleşmiyor. Kitaplığı yeniden yükleyip tekrar deneyin.",
  "error.reason.LIBRARY_ROOT_REMOVAL_NOT_ACKNOWLEDGED":
    "Bu kayıt onaylanmamış kökleri kaldırır. Kaydetmeden önce kitaplığı yeniden yükleyip kökleri gözden geçirin.",
  "error.reason.LIBRARY_ROOT_ID_REQUIRED":
    "O klasör zaten bu kitaplığın bir kökü. Yeniden eklemek yerine mevcut kökü tutun.",
  "error.reason.LIBRARY_ROOT_REQUIRED":
    "Kitaplıklar en az bir kök klasör gerektirir.",
  "error.reason.LIBRARY_ROOT_TITLES_BUSY":
    "Kaldırılan bir kökün altındaki bir yapım taşıma veya silmeyle meşgul. Bitince yeniden deneyin.",
  "error.reason.LIBRARY_SCAN_ALREADY_RUNNING":
    "Bir kitaplık taraması zaten çalışıyor.",
  "error.reason.LIBRARY_SCAN_CANCEL_UNAVAILABLE":
    "Kitaplık tarama oturumu iptal edilemez.",
  "error.reason.LIBRARY_SCAN_FOLDER_BOUNDARY_INVALID":
    "Klasör tarama için geçerli bir yapım sınırı değil.",
  "error.reason.LIBRARY_SCAN_SESSION_NOT_FOUND":
    "Kitaplık tarama oturumu bulunamadı.",
  "error.reason.LIBRARY_SCAN_UNSUPPORTED":
    "Bu medya türü için kitaplık taraması desteklenmiyor.",
  "error.reason.LIBRARY_SCOPED_POLICY_DELETION_CANNOT_REMOVE_DIRECTORIES":
    "Kapsamlı ilke silmesi dizinleri kaldıramaz.",
  "error.reason.LIBRARY_SELECTED_FOLDER_ORGANIZING_FOLDER_MIXED_TITLE_LAYOUT":
    "Seçilen klasör bir düzenleme klasörü veya karışık yapım düzeni; medyasını içeren yapım klasörünü seçin.",
  "error.reason.LIBRARY_SYMLINK_REFUSED":
    "Sembolik bağlantı olduğu için bu dosyayı silme veya geri yükleme reddediliyor.",
  "error.reason.LIBRARY_TEMPLATE_BRACES_UNBALANCED":
    "Adlandırma şablonu eşleşmemiş bir küme ayracı içeriyor.",
  "error.reason.LIBRARY_TEMPLATE_IDENTITY_TOKEN_REQUIRED":
    "Adlandırma şablonu bir kimlik belirteci içermelidir.",
  "error.reason.LIBRARY_TEMPLATE_OPTIONAL_GROUP_INVALID":
    "Şablonun isteğe bağlı grubu geçersiz.",
  "error.reason.LIBRARY_TEMPLATE_REQUIRED":
    "Yeniden adlandırma şablonu gerekli.",
  "error.reason.LIBRARY_TEMPLATE_TOKEN_UNSUPPORTED":
    "Adlandırma şablonu desteklenmeyen bir belirteç kullanıyor.",
  "error.reason.LIBRARY_TITLE_ALREADY_EXISTS_LIBRARY":
    "Yapım bu kitaplıkta zaten var.",
  "error.reason.LIBRARY_TITLE_DIRECTORY_NOT_DIRECTORY":
    "Yapım dizini bir dizin değil.",
  "error.reason.LIBRARY_TITLE_FOLDER_OVERLAPS_ANOTHER_TITLE":
    "Yapım klasörü başka bir yapımla çakışıyor; medya silme reddediliyor.",
  "error.reason.LIBRARY_TITLE_IDENTITY_REQUIRED": "Bir yapım kimliği gerekli.",
  "error.reason.LIBRARY_TITLE_ID_RENAME_REQUEST_DUPLICATED":
    "Yeniden adlandırma isteğinde yinelenen yapım kimliği.",
  "error.reason.LIBRARY_TITLE_LIBRARY_SCAN_ONLY_SUPPORTED_EPISODIC_TITLES":
    "Yapım kitaplığı taraması yalnızca bölümlü yapımlar için desteklenir.",
  "error.reason.LIBRARY_TITLE_NO_OWNED_FOLDER":
    "Yapımın sahip olduğu bir klasör yok.",
  "error.reason.LIBRARY_TITLE_NO_RECORDED_MEDIA":
    "Yapımın kayıtlı medyası yok.",
  "error.reason.LIBRARY_TITLE_REQUIRED":
    "Yeniden adlandırma için en az bir yapım gerekli.",
  "error.reason.LIBRARY_UNCLOSED_EPISODE_FOLDER_TOKEN":
    "Kapatılmamış bölüm klasörü belirteci.",
  "error.reason.LIST_ACCOUNT_DISABLED": "Hesap devre dışı.",
  "error.reason.LIST_ACCOUNT_LINK_NOT_FOUND":
    "Liste hesabı bağlantısı bulunamadı.",
  "error.reason.LIST_ACCOUNT_NOT_FOUND": "Liste hesabı bulunamadı.",
  "error.reason.LIST_ADD_SEARCH_NEED_TITLE_MANAGEMENT_PERMISSION":
    "Ekleme ve arama, yapım yönetimi izni gerektirir.",
  "error.reason.LIST_COULD_NOT_START_ACCOUNT_LINK":
    "Hesap bağlama başlatılamadı.",
  "error.reason.LIST_DEPARTURE_CHANGES_NEED_TITLE_MANAGEMENT_PERMISSION":
    "Listeden çıkma değişiklikleri yapım yönetimi izni gerektirir.",
  "error.reason.LIST_EXCLUSION_NOT_FOUND": "Liste hariç tutması bulunamadı.",
  "error.reason.LIST_OWNER_DISABLED": "Liste sahibi devre dışı.",
  "error.reason.LIST_OWNER_NOT_FOUND": "Liste sahibi bulunamadı.",
  "error.reason.LIST_PERSONAL_LISTS_NOT_ALLOWED_MEMBER":
    "Bu üye için kişisel listelere izin verilmiyor.",
  "error.reason.LIST_PROVIDER_NOT_FOUND": "Liste sağlayıcısı bulunamadı.",
  "error.reason.LIST_SUBSCRIPTION_CHANGED_NOT_FOUND":
    "İstek çalışırken bu listenin hesabı değişti. Sayfayı yenileyip yeniden deneyin.",
  "error.reason.LIST_SUBSCRIPTION_NOT_FOUND": "Liste aboneliği bulunamadı.",
  "error.reason.LIST_TITLE_NOT_FOUND": "Yapım bulunamadı.",
  "error.reason.LIST_USER_NOT_FOUND": "Kullanıcı bulunamadı.",
  "error.reason.LOCATION_CATALOG_CANNOT_MAP_FILE_OUTSIDE_RECORDED_FOLDER":
    "Katalog, yapımın kayıtlı klasörü dışındaki bir dosyayı eşleyemez. Önce klasör eşlemesini düzeltin.",
  "error.reason.LOCATION_CATALOG_PATH_AMBIGUOUS":
    "Bu yapımın katalog yolu belirsiz. Taşımadan önce klasör eşlemesini düzeltin.",
  "error.reason.LOCATION_CONFIRMED_PLAN_NO_INSTRUCTIONS_TITLE":
    "Onaylanan planda bu yapım için talimat yok.",
  "error.reason.LOCATION_COULD_NOT_COMPARE":
    "Dosyalar karşılaştırılamadı. Okunabilir olduklarını denetleyip yeniden deneyin; kaynak korundu.",
  "error.reason.LOCATION_DESTINATION_CHANGED_DURING_COMPARISON":
    "Karşılaştırma sırasında hedef değişti. Kaynak korundu; dosyalar artık değişmediğinde yeniden deneyin.",
  "error.reason.LOCATION_DESTINATION_COPY_NO_LONGER_HOLDS_CONTENT_MOVE_PROVED_IDENTICAL_SOURCE":
    "Hedef kopya artık bu taşımanın kaynakla aynı olduğunu kanıtladığı içeriği tutmuyor. Kaynak korundu; dosyaları yeniden karşılaştırmak için yeniden deneyin.",
  "error.reason.LOCATION_DESTINATION_NO_SPACE":
    "Hedefte bu dosya için yeterli boş alan yok. Kaynak korundu; orada yer açıp yeniden deneyin.",
  "error.reason.LOCATION_DESTINATION_OCCUPIED":
    "Hedef hazırlık yolunu bu taşımanın yazmadığı bir dosya kaplıyor. İki dosya da korundu; o dosyayı taşıyın veya kaldırın ve yeniden deneyin.",
  "error.reason.LOCATION_DESTINATION_PERMISSION_DENIED":
    "Scryer'ın bu dosyayı hedefe yazma izni yok. Kaynak korundu; klasörün izinlerini denetleyip yeniden deneyin.",
  "error.reason.LOCATION_DESTINATION_REQUIRED":
    "Bir hedef kitaplık veya kök seçin.",
  "error.reason.LOCATION_DESTINATION_TITLE_NOT_FOUND":
    "Hedef yapım bulunamadı.",
  "error.reason.LOCATION_EXISTING_PATH_NOT_REGULAR_FILE":
    "Mevcut bir yol normal bir dosya değil. Çakışan yolu çözüp yeniden deneyin; kaynak korundu.",
  "error.reason.LOCATION_FILE_CHANGED_BEFORE_SOURCE_CLEANUP":
    "Kaynak temizliğinden önce bir dosya değişti. Kaynak korundu; yeniden karşılaştırmak için yeniden deneyin.",
  "error.reason.LOCATION_FILE_CHANGED_WHILE_BEING_COMPARED":
    "Bir dosya karşılaştırılırken değişti. Kaynak korundu; dosyalar artık değişmediğinde yeniden deneyin.",
  "error.reason.LOCATION_FILE_CHANGED_WHILE_HASHING":
    "Sağlama hesaplanırken dosya değişti.",
  "error.reason.LOCATION_FOLDER_ALREADY_OWNED_TITLE":
    "Klasör zaten başka bir yapıma ait; takas etmeyi veya devralmayı seçin.",
  "error.reason.LOCATION_FOLDER_NOT_INSIDE_ROOT_LIBRARY":
    "Klasör bu kitaplığın bir kökünün içinde değil.",
  "error.reason.LOCATION_FOLDER_NOT_OWNED_ANOTHER_TITLE":
    "Klasör başka bir yapıma ait değil, bu yüzden bu çözüm geçerli değil.",
  "error.reason.LOCATION_FOLDER_NOT_TITLE_BOUNDARY":
    "Klasör bir yapım klasörü değil, bir kitaplık kökü.",
  "error.reason.LOCATION_FOLDER_PATH_REQUIRED": "Klasör yolu gerekli.",
  "error.reason.LOCATION_FULL_HASH_BACKFILL_ALREADY_RUNNING":
    "Tam sağlama doldurma işlemi zaten çalışıyor.",
  "error.reason.LOCATION_FULL_HASH_BACKFILL_CANCELLED":
    "Tam sağlama doldurma işlemi iptal edildi.",
  "error.reason.LOCATION_LIBRARY_NOT_FOUND": "Kitaplık bulunamadı.",
  "error.reason.LOCATION_LIBRARY_ROOT_NOT_FOUND": "Kitaplık kökü bulunamadı.",
  "error.reason.LOCATION_MERGE_TITLE_INTO_BLOCKED":
    "Bu yapımları birleştirme engellendi.",
  "error.reason.LOCATION_MERGE_UNAVAILABLE":
    "Birleştirmenin geçerli bir kimlik eşlemesi yok.",
  "error.reason.LOCATION_MORE_ONE_CATALOG_RECORD_WOULD_POINT":
    "Birden fazla katalog kaydı aynı yolu gösterecek. Elle taşımayı onaylamadan önce bu katalog çakışmasını çözün.",
  "error.reason.LOCATION_OPERATION_NOT_FOUND": "Konum işlemi bulunamadı.",
  "error.reason.LOCATION_OPERATION_SOURCE_LIBRARIES_UNAVAILABLE":
    "Konum işleminin kaynak kitaplıkları kullanılamıyor.",
  "error.reason.LOCATION_OPERATION_STILL_RUNNING":
    "Bu konum işlemi hâlâ çalışıyor; önce iptal edin veya durmasını bekleyin.",
  "error.reason.LOCATION_OWNERSHIP_BUSY":
    "Bu öğeler şu anda bir konum işlemine ait.",
  "error.reason.LOCATION_PATH_COMPONENT_INVALID":
    "Klasör . veya .. bileşenleri içermemelidir.",
  "error.reason.LOCATION_PATH_NOT_FOUND": "Yol bulunamadı.",
  "error.reason.LOCATION_PATH_OUTSIDE_LIBRARY_ROOT":
    "Seçilen klasör kitaplık kökünün dışına çözümleniyor.",
  "error.reason.LOCATION_RECORDED_FOLDER_LIBRARY_ROOT_NOT_FOLDER_SWAP":
    "Yapımın kayıtlı klasörü takas edilecek bir klasör değil, bir kitaplık kökü; bunun yerine klasörü devralın.",
  "error.reason.LOCATION_RECOVERY_ALREADY_RUNNING": "Kurtarma zaten çalışıyor.",
  "error.reason.LOCATION_RECOVERY_COMMIT_RECEIPT_REQUIRED":
    "Kurtarma zaten işlendi; eksik bir makbuz başka bir kopyaya yetki veremez.",
  "error.reason.LOCATION_RECOVERY_CONTENT_DISCOVERY_LIMIT_REACHED":
    "İçerik keşfi sınırına ulaşıldı.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_ANCESTOR_NOT_FOUND":
    "Kurtarma hedefinin üst klasörlerinin hiçbiri yok.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_BOUNDARY_INVALID":
    "Kurtarma hedefi geçerli bir yapım klasörü değil.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_CHANGED":
    "İçerik keşfi sırasında hedef değişti.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_CLAIM_FAILED":
    "Hedef sahiplenilemedi; özgün ve hazırlanan dosyalar korundu.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_CONTENT_MISMATCH":
    "Hedef içeriği eşleşmiyor; iki dosya da korundu.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_HASH_AMBIGUOUS":
    "Birden fazla hedef dosya eksik kaynağın sağlamasıyla eşleşiyor.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_HASH_NOT_FOUND":
    "Hiçbir hedef dosya eksik kaynağın tam içerik sağlamasıyla eşleşmiyor.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_NAME_SIZE_AMBIGUOUS":
    "Birden fazla hedef dosya eksik kaynağın adına ve boyutuna sahip.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_NAME_SIZE_NOT_FOUND":
    "Hiçbir hedef dosya eksik kaynağın adına ve boyutuna sahip değil.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_INVENTORY_LIMIT_REACHED":
    "Oluşturulan hedef envanteri sınırı aşıldı.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_NOT_FOUND":
    "Kurtarma planının hedefi yok.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_OUTSIDE_LIBRARY":
    "Hedef yapımın kitaplığının dışında.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_OWNERSHIP_CONFLICT":
    "Çakışan bir hedef klasör başka bir yapıma ait.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_PARENT_NOT_DIRECTORY":
    "Kurtarma hedefinin üst öğesi bir dizin değil.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_PARENT_REQUIRED":
    "Hedefin üst öğesi yok.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_PATH_INVALID":
    "Kurtarma dosyası hedefleri çakışıyor veya yapım klasörünün dışına çıkıyor.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_RECORD_CONFLICT":
    "Bir hedef zaten başka bir medya kaydıyla ilişkili.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_ROOT_UNPROVEN":
    "Kanıtlanmış hedef kökü yok.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_UNPROVEN":
    "Kanıtlanmış hedef yok.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_UNRELATED_CONTENT":
    "Oluşturulan hedef ilgisiz içerik barındırıyor; sahiplik çözümsüz kalıyor.",
  "error.reason.LOCATION_RECOVERY_DOT_SEGMENT_PATH_FORBIDDEN":
    "Kurtarma nokta bölümlü yolları izlemez.",
  "error.reason.LOCATION_RECOVERY_FILE_IDENTITY_UNAVAILABLE":
    "Dosya sistemi kimliği kullanılamıyor.",
  "error.reason.LOCATION_RECOVERY_FILE_IDENTITY_UNSUPPORTED":
    "Dosya sistemi kimliği desteklenmiyor.",
  "error.reason.LOCATION_RECOVERY_FILE_NOT_IN_PLAN":
    "Kurtarma dosyası kayıtlı planda yok.",
  "error.reason.LOCATION_RECOVERY_FILE_OWNERSHIP_CONFLICT":
    "Bir kaynak veya hedef dosyayı başka bir yapım izliyor.",
  "error.reason.LOCATION_RECOVERY_FOLDER_DISCOVERY_LIMIT_REACHED":
    "Klasör keşfi sınırına ulaşıldı; otomatik onarım yok.",
  "error.reason.LOCATION_RECOVERY_FOLDER_IDENTITY_AMBIGUOUS":
    "Bu yapımı birden fazla klasör tanımlıyor.",
  "error.reason.LOCATION_RECOVERY_FOLDER_IDENTITY_CHANGED":
    "Tam klasör kimliği değişti; sahiplik çözümsüz kalıyor.",
  "error.reason.LOCATION_RECOVERY_FOLDER_OWNERSHIP_UNPROVEN":
    "Sahipliği kuran bir medya veya tam kimlikli klasör yok.",
  "error.reason.LOCATION_RECOVERY_FOLDER_TITLE_IDENTITY_MISMATCH":
    "İzlenen klasör kimliği yapımla çelişiyor.",
  "error.reason.LOCATION_RECOVERY_FULL_HASH_REQUIRED": "Tam sağlama eksik.",
  "error.reason.LOCATION_RECOVERY_GENERATED_DESTINATION_IDENTITY_MISMATCH":
    "Oluşturulan hedef bu kurtarmanın kayıtlı klasörü değil.",
  "error.reason.LOCATION_RECOVERY_GENERATED_DESTINATION_NOT_DIRECTORY":
    "Oluşturulan hedef bir dizin değil.",
  "error.reason.LOCATION_RECOVERY_GENERATED_DESTINATION_UNCLAIMED":
    "Oluşturulan hedef sahiplik kanıtı olmadan zaten var.",
  "error.reason.LOCATION_RECOVERY_IDENTITY_EVIDENCE_CONFLICT":
    "Klasör kimliği kanıtları çelişiyor.",
  "error.reason.LOCATION_RECOVERY_IDENTITY_SIDECAR_INVALID":
    "Kimlik eşlik dosyası desteklenmiyor veya çok büyük.",
  "error.reason.LOCATION_RECOVERY_INDEPENDENT_COPY_REQUIRED":
    "Kurtarma sabit bağlantı değil, bağımsız bir hedef kopya gerektirir.",
  "error.reason.LOCATION_RECOVERY_MEDIA_NOT_LOOSE_AT_ANCESTOR":
    "Medya bozuk üst klasörde açıkta değil.",
  "error.reason.LOCATION_RECOVERY_MEDIA_PARENT_REQUIRED":
    "Medyanın üst klasörü yok.",
  "error.reason.LOCATION_RECOVERY_NATIVE_ABSOLUTE_PATH_REQUIRED":
    "Kurtarma mutlak, yerel bir dosya sistemi yolu gerektirir.",
  "error.reason.LOCATION_RECOVERY_OWNERSHIP_CHANGED":
    "Yapım sahipliği değişti; özgün dosyalar korundu.",
  "error.reason.LOCATION_RECOVERY_PATH_UNAVAILABLE":
    "Kurtarma yolu kullanılamıyor.",
  "error.reason.LOCATION_RECOVERY_PLAN_NOT_FOUND": "Kurtarma planı bulunamadı.",
  "error.reason.LOCATION_RECOVERY_PLAN_UNSUPPORTED":
    "Desteklenmeyen kurtarma planı.",
  "error.reason.LOCATION_RECOVERY_RECYCLE_STORAGE_OVERLAP":
    "Kurtarma hedefi yapılandırılmış geri dönüşüm deposuyla çakışıyor.",
  "error.reason.LOCATION_RECOVERY_REGULAR_FILE_REQUIRED":
    "Kurtarma normal bir dosya gerektirir.",
  "error.reason.LOCATION_RECOVERY_REPARSE_POINT_FORBIDDEN":
    "Kurtarma yeniden ayrıştırma noktalarını izlemez.",
  "error.reason.LOCATION_RECOVERY_ROOTS_CHANGED":
    "Kitaplık kökleri değişti; kurtarmanın yeni bir plana ihtiyacı var.",
  "error.reason.LOCATION_RECOVERY_ROOTS_REQUIRED":
    "Yapımın kitaplığında yapılandırılmış kök yok.",
  "error.reason.LOCATION_RECOVERY_ROOT_CORRUPTION_REQUIRED":
    "Yapım sahipliği bir kök bozulması durumu değil.",
  "error.reason.LOCATION_RECOVERY_ROOT_NOT_FOUND":
    "Bu kurtarmanın kitaplık kökü artık yapılandırılmış değil.",
  "error.reason.LOCATION_RECOVERY_SELECTED_ROOT_NOT_FOUND":
    "Seçilen kök bulunamadı.",
  "error.reason.LOCATION_RECOVERY_SELECTED_ROOT_OUTSIDE_ANCESTOR":
    "Seçilen kök bozuk üst klasörün altında değil.",
  "error.reason.LOCATION_RECOVERY_SOURCE_AND_DESTINATION_NOT_FOUND":
    "Hem kaynak hem hedef eksik.",
  "error.reason.LOCATION_RECOVERY_SOURCE_CHANGED":
    "Doğrulama sırasında kaynak değişti.",
  "error.reason.LOCATION_RECOVERY_SOURCE_CONTENT_PROOF_REQUIRED":
    "Eksik kaynağın tam içerik kanıtı yok.",
  "error.reason.LOCATION_RECOVERY_SOURCE_FILENAME_REQUIRED":
    "Kaynak dosya adı kullanılamıyor.",
  "error.reason.LOCATION_RECOVERY_SOURCE_FULL_HASH_REQUIRED":
    "Eksik kaynağın doğrulanmış tam sağlaması yok.",
  "error.reason.LOCATION_RECOVERY_SOURCE_LOCATION_UNPROVEN":
    "İzlenen kaynak ne kanıtlanmış klasörde ne de bozuk üst klasörde açıkta.",
  "error.reason.LOCATION_RECOVERY_SOURCE_PARENT_UNAVAILABLE":
    "Kaynağın üst öğesi kullanılamıyor.",
  "error.reason.LOCATION_RECOVERY_SYMLINK_FORBIDDEN":
    "Kurtarma sembolik bağlantıları izlemez.",
  "error.reason.LOCATION_RECOVERY_TITLE_CHANGED":
    "Kurtarma sırasında yapım değişti; özgün eşlemeler korundu.",
  "error.reason.LOCATION_RECOVERY_TITLE_NOT_FOUND": "Yapım bulunamadı.",
  "error.reason.LOCATION_RECOVERY_TRACKED_MEDIA_CHANGED":
    "İzlenen medya değişti; özgün dosyalar korundu.",
  "error.reason.LOCATION_RELATED_MEDIA_FILE_COULD_NOT_TRANSFERRED":
    "İlgili medya dosyası aktarılamadı. Eşlik eden dosyaları korundu.",
  "error.reason.LOCATION_RELATED_MEDIA_TRANSFER_INTERRUPTED":
    "İlgili medya aktarımı kesildi. Kaynak korundu.",
  "error.reason.LOCATION_ROOT_MOVE_SPANS_ONE_LIBRARY":
    "Bir kök taşıması tek bir kitaplığı kapsar; birden fazla kitaplığı kapsayan bir seçim için hedef kitaplık seçin.",
  "error.reason.LOCATION_ROOT_NEW_PATH_REQUIRED":
    "Bu kök için yeni bir yol seçin.",
  "error.reason.LOCATION_ROOT_NOT_FOUND":
    "Bu kök klasör kitaplığın yapılandırılmış bir kökü değil.",
  "error.reason.LOCATION_SELECTED_FOLDER_OVERLAPS_ANOTHER_TITLE_S_FOLDER":
    "Seçilen klasör başka bir yapımın klasörüyle çakışıyor; hiçbir sahiplik değiştirilmedi.",
  "error.reason.LOCATION_SELECTION_NOTHING_MOVE":
    "Bu seçimde taşınacak bir şey yok.",
  "error.reason.LOCATION_SET_ASIDE_SOURCE_NOT_PUT_BACK":
    "Bir temizlik, kaynağı kopyasından ayırt etmek için kenara ayırdı ve kaynak kendi adına geri konamadı. Ayrıldığı yerde tutuluyor ve hiçbir şey kaldırılmadı.",
  "error.setAsideSourceKeptNamed":
    "Bir temizlik, kaynağı kopyasından ayırt etmek için kenara ayırdı ve kaynak kendi adına geri konamadı. Şurada tutuluyor: {{leftBehindPath}}. Hiçbir şey kaldırılmadı.",
  "error.reason.LOCATION_SOURCE_CHANGED_BEFORE_CLEANUP":
    "Kaynak temizlikten önce değişti; korundu.",
  "error.reason.LOCATION_SOURCE_CHANGED_DURING_FILE_PLACEMENT":
    "Dosya yerleştirme sırasında kaynak değişti.",
  "error.reason.LOCATION_SOURCE_CHANGED_DURING_TRANSFER":
    "Aktarım sırasında kaynak değişti. Korundu; dosya artık değişmediğinde yeniden deneyin.",
  "error.reason.LOCATION_SOURCE_DESTINATION_CHANGED_BEFORE_CLEANUP":
    "Kaynak veya hedef temizlikten önce değişti.",
  "error.reason.LOCATION_SOURCE_DESTINATION_SAME_PATH":
    "Kaynak ve hedef aynı yol.",
  "error.reason.LOCATION_STALE_PLAN": "Plan değişti. Yeniden önizleyin.",
  "error.reason.LOCATION_TITLE_OWNS_NO_FOLDER_SWAP":
    "Bu yapımın takas edilecek bir klasörü yok; bunun yerine klasörü devralın.",
  "error.reason.LOCATION_TITLE_SELECTION_REQUIRED":
    "Taşımak için en az bir yapım seçin.",
  "error.reason.LOCATION_TRANSFERRED_FILE_NEEDS_VERIFIED_AGAIN_BEFORE_CATALOG_ENTRY_UPDATED":
    "Aktarılan dosyanın katalog girdisi güncellenmeden önce yeniden doğrulanması gerekiyor.",
  "error.reason.LOCATION_TRANSFERRED_FILE_NOT_FINISHED_VERIFICATION":
    "Aktarılan dosyanın doğrulaması bitmedi. Katalog girdisi değiştirilmedi.",
  "error.reason.LOCATION_UNPROVEN_LINK_NOT_REMOVED":
    "Hedefte oluşturulan bir bağlantının kaynak olduğu kanıtlanamadı ve kaldırılamadı, bu yüzden hâlâ orada. Kaynak korundu; yeniden denemeden önce o yolu denetleyin.",
  "error.reason.LOCATION_VERIFICATION_FAILED":
    "Aktarılan dosyanın doğrulaması başarısız oldu.",
  "error.reason.LOCATION_VERIFICATION_MISMATCH": "Hedef doğrulamadan geçemedi.",
  "error.reason.LIFECYCLE_RULE_DELETE_HAS_ACTION_HISTORY":
    "Bu kural kitaplığınızda zaten eylemler çalıştırdı ve silmek ne yaptığının kaydını yok eder. Bunun yerine Devre dışı olarak ayarlayın: kural hemen durur ve geçmişi korunur.",
  "error.reason.LIFECYCLE_FILE_COVERAGE_AMBIGUOUS":
    "Belirsiz yaşam döngüsü dosya kapsamı.",
  "error.reason.LIFECYCLE_ARM_COUNT_MISMATCH":
    "Aday sayısı değişti. Etkinleştirmeden önce güncel sayıyı gözden geçirin.",
  "error.reason.LIFECYCLE_CHILD_DELETION_SUBJECT_REQUIRED":
    "Alt öğe silme bir bölüm veya sezon gerektirir.",
  "error.reason.LIFECYCLE_RULE_DELETE_HAS_ACTIVE_CANDIDATES":
    "Bu kural şu anda yapımları izliyor ve silmek onları iz bırakmadan düşürür. Bunun yerine Devre dışı olarak ayarlayın ya da önce adayları temizleyin.",
  "error.reason.LIFECYCLE_DELETE_FILES_UNMONITOR_STEP_MISMATCH":
    "DeleteFiles adımının Unmonitor ön koşulu uyumsuz.",
  "error.reason.LIFECYCLE_DELETE_FILES_UNMONITOR_STEP_MISSING":
    "DeleteFiles adımı daha önce bir Unmonitor adımı gerektirir.",
  "error.reason.LIFECYCLE_EXCLUSION_NOT_FOUND":
    "Yaşam döngüsü hariç tutması bulunamadı.",
  "error.reason.LIFECYCLE_FIELD_REQUIRED": "Gerekli bir alan boş.",
  "error.reason.LIFECYCLE_FILE_OWNERSHIP_CHANGED":
    "Yaşam döngüsü dosya sahipliği değişti.",
  "error.reason.LIFECYCLE_FILE_TARGETS_CHANGED":
    "Yaşam döngüsü dosya hedefleri değişti; yeni bir değerlendirme gerekli.",
  "error.reason.LIFECYCLE_GRACE_PERIOD_INVALID":
    "Bekleme süresi sıfır veya daha fazla gün olmalıdır.",
  "error.reason.LIFECYCLE_GRACE_PERIOD_OUT_OF_RANGE":
    "Bekleme süresi en fazla 3650 gün (on yıl) olmalıdır.",
  "error.reason.LIFECYCLE_MOVIE_HAS_NO_EPISODES":
    "Film yapımlarının bölüm envanteri yoktur.",
  "error.reason.LIFECYCLE_PERSON_TARGETING_PERMISSION_REQUIRED":
    "Bu kural belirli kişilerle ilgili bilgileri okuyor, bu yüzden kaydetmek izinleri yönetme izni gerektirir. Bir yöneticiden kaydetmesini isteyin ya da kuralı bu bilgiler olmadan yeniden yazın.",
  "error.reason.LIFECYCLE_PREVIEW_TITLE_LIMIT_EXCEEDED":
    "Önizleme en fazla 50 yapım kabul eder.",
  "error.reason.LIFECYCLE_PREVIEW_SUBJECT_COUNT_OUT_OF_RANGE":
    "Önizleme bir ile elli arasında öğe gerektirir.",
  "error.reason.LIFECYCLE_PREVIEW_SUBJECT_OUTSIDE_LIBRARIES":
    "Önizleme öğesi eksik, kural kitaplıklarının dışında ya da seçilen yapımlara ve kapsama ait değil.",
  "error.reason.LIFECYCLE_RULE_CHANGED_WHILE_CONFIRMING":
    "Onaylanırken kural değişti; silmeyi etkinleştirmeden önce yeniden gözden geçirin.",
  "error.reason.LIFECYCLE_ARM_CONFIRMATION_STALE":
    "Silmeyi etkinleştirmeden önce kural yapılandırması yeniden gözden geçirilmeli; onayı yeniden açın.",
  "error.reason.LIFECYCLE_RULE_EVALUATION_FAILED":
    "Kural değerlendirmesi başarısız oldu.",
  "error.reason.LIFECYCLE_RULE_COMPILE_FAILED":
    "Yaşam döngüsü kuralı derlenemedi.",
  "error.reason.LIFECYCLE_RULE_SET_NOT_FOUND":
    "Yaşam döngüsü kural kümesi bulunamadı.",
  "error.reason.LIFECYCLE_SYSTEM_RULE_READ_ONLY":
    "Bu kural Scryer ile birlikte gelir ve düzenlenemez. Görüntülenebilir ve durumu değiştirilebilir.",
  "error.reason.LIFECYCLE_SYSTEM_RULE_DELETE_REFUSED":
    "Bu kural Scryer ile birlikte gelir ve silinemez. Bunun yerine Devre dışı olarak ayarlayın.",
  "error.reason.LIFECYCLE_SYSTEM_RULE_RENAME_REFUSED":
    "Bu kural Scryer ile birlikte gelir ve yeniden adlandırılamaz.",
  "error.reason.LIFECYCLE_RULE_SOURCE_INVALID":
    "Yaşam döngüsü kuralı kaynağı geçersiz.",
  "error.reason.LIFECYCLE_RULE_HAS_NO_EFFECT":
    "Bu kuralın eylemi hiçbir şeyi değiştirmez, bu yüzden yalnızca deneme çalıştırması olarak çalışabilir.",
  "error.reason.LIFECYCLE_RULE_VALIDATION_FAILED":
    "Kural doğrulaması başarısız oldu.",
  "error.reason.LIFECYCLE_SEQUENCE_STEP_PARAMETERS_INVALID":
    "Yaşam döngüsü dizisi adım parametreleri geçersiz.",
  "error.reason.LIFECYCLE_SUBJECT_ID_REQUIRED":
    "Yaşam döngüsü öğe kimliği gerekli.",
  "error.reason.LIFECYCLE_SUBJECT_KIND_INVALID":
    "Geçersiz yaşam döngüsü öğe türü.",
  "error.reason.LIFECYCLE_SUBJECT_NOT_FOUND":
    "Yaşam döngüsü öğesi bulunamadı ya da artık bu yapıma ait değil.",
  "error.reason.LIFECYCLE_CANDIDATE_TITLE_MISMATCH":
    "Yaşam döngüsü takip bırakma adayının kimliği yapımıyla eşleşmiyor.",
  "error.reason.MEDIA_ANALYSIS_INVALID": "Medya analizi sonucu geçersiz.",
  "error.reason.MEDIA_ARTWORK_WORKER_COUNT_INVALID":
    "Görsel çalışan sayısı iki veya dört olmalıdır.",
  "error.reason.MEDIA_CACHED_AVIF_INVALID":
    "Önbellekteki JPEG kodlayıcısı geçersiz AVIF döndürdü.",
  "error.reason.MEDIA_CACHED_WEBP_INVALID":
    "Önbellekteki JPEG kodlayıcısı geçersiz WebP döndürdü.",
  "error.reason.MEDIA_CACHED_IMAGE_NOT_JPEG":
    "Önbellekteki görüntü bir JPEG değil.",
  "error.reason.MEDIA_CACHED_JPEG_DECODE_FAILED":
    "Önbellekteki JPEG çözülemedi.",
  "error.reason.MEDIA_CACHED_JPEG_DIMENSIONS_INVALID":
    "Geçersiz önbellek JPEG boyutu veya hedef genişlik.",
  "error.reason.MEDIA_CACHED_JPEG_KIND_UNSUPPORTED":
    "Desteklenmeyen önbellek JPEG türü.",
  "error.reason.MEDIA_CACHED_JPEG_TOO_LARGE":
    "Önbellekteki JPEG kaynak boyutu sınırını aşıyor.",
  "error.reason.MEDIA_CLAIM_EXTENSION_NOT_FUTURE":
    "Hak uzatması gelecekte olmalıdır.",
  "error.reason.MEDIA_CLAIM_EXTENSION_NOT_LONGER":
    "Hak uzatması süresi dolmamış sınırlı bir kirayı uzatmalıdır.",
  "error.reason.MEDIA_COLLECTION_NOT_FOUND": "Koleksiyon bulunamadı.",
  "error.reason.MEDIA_COLLECTION_UPDATE_EMPTY":
    "En az bir koleksiyon alanı verilmelidir.",
  "error.reason.MEDIA_DESTINATION_LIBRARY_NOT_FOUND":
    "Hedef kitaplık bulunamadı.",
  "error.reason.MEDIA_DISC_ANALYSIS_REQUIRES_REVIEW_BEFORE_EPISODES_MADE_AVAILABLE":
    "Bölümler kullanılabilir hale getirilmeden önce disk analizinin incelenmesi gerekir.",
  "error.reason.MEDIA_DISC_EPISODE_MAPPINGS_REQUIRE_ISO_IMAGE":
    "Disk bölüm eşlemeleri bir ISO görüntüsü gerektirir.",
  "error.reason.MEDIA_DISC_EPISODE_MAPPING_DUPLICATE":
    "Yinelenen disk bölüm eşlemesi.",
  "error.reason.MEDIA_DISC_EPISODE_MAPPING_INVALID":
    "Geçersiz veya eksik disk bölüm eşlemesi.",
  "error.reason.MEDIA_DISC_EPISODE_MAPPING_LIMIT_EXCEEDED":
    "Disk bölüm eşlemesi sınırı aşıldı.",
  "error.reason.MEDIA_DISC_EPISODE_TITLE_MISMATCH":
    "Disk bölümü farklı bir yapıma ait ya da artık yok.",
  "error.reason.MEDIA_DISC_SELECTION_REQUIRES_DISC":
    "Disk başlığı yalnızca bir ISO kalıbı veya Blu-ray klasörü için seçilebilir.",
  "error.reason.MEDIA_DISC_SELECTION_REQUIRES_ISO_IMAGE":
    "Disk seçimi bir ISO görüntüsü gerektirir.",
  "error.reason.MEDIA_DISC_TITLE_RUNTIME_SECONDS_IMPLAUSIBLE_EPISODE":
    "Bir disk başlığının süresi eşlendiği bölüm için akla yatkın değil.",
  "error.reason.MEDIA_EACH_EPISODE_DISTINCT_PLAYBACK_TITLE_OCCUR_ONLY_ONE_MAPPING":
    "Her bölüm ve ayrı oynatma başlığı yalnızca tek bir eşlemede yer alabilir.",
  "error.reason.MEDIA_EPISODE_MAPPINGS_REQUIRE_SERIES_TITLE":
    "Bölüm eşlemeleri bir dizi yapımı gerektirir.",
  "error.reason.MEDIA_EPISODE_NOT_FOUND": "Bölüm bulunamadı.",
  "error.reason.MEDIA_EPISODE_UPDATE_EMPTY":
    "En az bir bölüm alanı verilmelidir.",
  "error.reason.MEDIA_EXTERNAL_ID_AMBIGUOUS":
    "Dış kimlikler zaten birden fazla yapımla eşleniyor.",
  "error.reason.MEDIA_FACET_LIBRARY_NOT_FOUND":
    "Medya türü kitaplığı bulunamadı.",
  "error.reason.MEDIA_FILE_NOT_FOUND": "Medya dosyası bulunamadı.",
  "error.reason.MEDIA_FILE_OWNERSHIP_CHANGED":
    "Medya dosyası sahipliği değişti.",
  "error.reason.MEDIA_IMAGE_DECODE_FAILED": "Görüntü çözülemedi.",
  "error.reason.MEDIA_IMAGE_DIMENSIONS_EMPTY":
    "Görüntü boyutları sıfırdan farklı olmalıdır.",
  "error.reason.MEDIA_IMAGE_DIMENSIONS_TOO_LARGE":
    "Bu görüntüde bir görselin sahip olabileceğinden fazla piksel var.",
  "error.reason.MEDIA_IMAGE_FORMAT_DETECTION_FAILED":
    "Görüntü biçimi algılanamadı.",
  "error.reason.MEDIA_IMAGE_FORMAT_UNSUPPORTED":
    "Desteklenmeyen görüntü biçimi.",
  "error.reason.MEDIA_IMAGE_JPEG_SAMPLING_UNSUPPORTED":
    "Bu aşamalı JPEG, Scryer'ın çözemediği bir renk alt örnekleme düzeni kullanıyor.",
  "error.reason.MEDIA_IMAGE_NO_RECOGNIZED_DISC_TITLES":
    "Görüntüde tanınan disk başlığı yok.",
  "error.reason.MEDIA_IMAGE_PROXY_CONTENT_TYPE_MISMATCH":
    "Görüntü proksisi yanıt baytları görüntü içerik türüyle eşleşmiyor.",
  "error.reason.MEDIA_IMAGE_PROXY_CONTENT_TYPE_UNSUPPORTED":
    "Desteklenmeyen görüntü proksisi içerik türü.",
  "error.reason.MEDIA_IMAGE_PROXY_RESPONSE_TOO_LARGE":
    "Görüntü proksisi yanıtı çok büyük.",
  "error.reason.MEDIA_IMAGE_PROXY_SOURCE_UNAPPROVED":
    "Onaylanmamış görüntü proksisi kaynağı.",
  "error.reason.MEDIA_IMAGE_SOURCE_REJECTED":
    "Görüntü kaynağı genel HTTP URL doğrulamasından geçemedi.",
  "error.reason.MEDIA_IMAGE_TRUNCATED":
    "Görüntü dosyası eksik: verisi son pikselden önce bitiyor.",
  "error.reason.MEDIA_LIBRARY_NOT_FOUND": "Kitaplık bulunamadı.",
  "error.reason.MEDIA_LIBRARY_PATH_NOT_DIRECTORY":
    "Kitaplık yolu bir dizin olmalıdır.",
  "error.reason.MEDIA_LIBRARY_PATH_UNAVAILABLE": "Kitaplık yolu hatası.",
  "error.reason.MEDIA_LIBRARY_ROOT_ALREADY_CONFIGURED":
    "Bu kitaplık kökü zaten yapılandırılmış.",
  "error.reason.MEDIA_LIBRARY_ROOT_NOT_FOUND": "Kitaplık kökü bulunamadı.",
  "error.reason.MEDIA_LIBRARY_ROOT_ID_REQUIRED":
    "O klasör zaten bu kitaplığın bir kökü. Yeniden eklemek yerine mevcut kökü tutun.",
  "error.reason.MEDIA_LIBRARY_ROOT_PATH_EMPTY":
    "Kitaplık kökü yolu boş olamaz.",
  "error.reason.MEDIA_LIBRARY_ROOT_REFERENCED":
    "Yapımlar başvururken kitaplık kökü kaldırılamaz.",
  "error.reason.MEDIA_LIFECYCLE_CLAIM_NOT_LIVE":
    "Yaşam döngüsü hakkı artık geçerli değil.",
  "error.reason.MEDIA_LIST_ACCOUNT_NOT_FOUND": "Liste hesabı bulunamadı.",
  "error.reason.MEDIA_LIST_EXCLUSION_NOT_FOUND":
    "Liste hariç tutması bulunamadı.",
  "error.reason.MEDIA_LIST_MOVIE_SELECTION_MISSING": "Liste film seçimi eksik.",
  "error.reason.MEDIA_LIST_SUBSCRIPTION_NOT_FOUND":
    "Liste aboneliği bulunamadı.",
  "error.reason.MEDIA_LOCATION_OPERATION_NOT_FOUND": "Konum işlemi bulunamadı.",
  "error.reason.MEDIA_MAPPED_DISC_TITLE_INCOMPLETE_UNSUPPORTED_ANALYSIS":
    "Eşlenen bir disk başlığının analizi eksik veya desteklenmiyor.",
  "error.reason.MEDIA_MAPPED_DISC_TITLE_NO_ESTABLISHED_RUNTIME":
    "Eşlenen bir disk başlığının belirlenmiş süresi yok.",
  "error.reason.MEDIA_MAPPED_DISC_TITLE_NO_LONGER_EXISTS":
    "Eşlenen bir disk başlığı artık yok; eşlemeyi gözden geçirin.",
  "error.reason.MEDIA_MAPPED_EPISODE_DOES_NOT_BELONG_TITLE":
    "Eşlenen bölüm bu yapıma ait değil.",
  "error.reason.MEDIA_MAP_EACH_COMPLETE_DISC_TITLE_ONE_EPISODE":
    "Her tam disk başlığını bir bölüme eşleyin; birleşik bölümler ayrı hazırlanmış oynatma başlıkları gerektirir.",
  "error.reason.MEDIA_MOST_SEARCH_LANGUAGES_ALLOWED":
    "En fazla 16 arama diline izin verilir.",
  "error.reason.MEDIA_MOVIE_IDENTITY_UNSUPPORTED":
    "Seçilen filmin desteklenen bir kimliği yok.",
  "error.reason.MEDIA_NATIVE_DIAGNOSTICS_NOT_COMPILED_INTO_TARGET":
    "Yerel tanılama bu hedefe derlenmemiş.",
  "error.reason.MEDIA_NUMERIC_DISC_TITLE_IDENTITY_INVALID":
    "Geçersiz sayısal disk başlığı kimliği.",
  "error.reason.MEDIA_PENDING_IMPORT_UNRESOLVED":
    "Bekleyen içe aktarma yapım için çözümlenemedi.",
  "error.reason.MEDIA_PLAYBACK_CONNECTION_MISMATCH":
    "Oynatma eşlemesi bağlantı kimliği kayıt hedefiyle eşleşmiyor.",
  "error.reason.MEDIA_RECOVERY_CANCELED_BEFORE_COMMIT":
    "Kurtarma katalog işlemesinden önce iptal edildi; özgün eşlemeler korundu.",
  "error.reason.MEDIA_RECOVERY_CATALOG_EVIDENCE_LIMIT_EXCEEDED":
    "Kurtarma katalog kanıtı sınırı aşıldı; değişiklik yapılmadı.",
  "error.reason.MEDIA_RECOVERY_IDENTITY_CHANGED": "Kurtarma kimliği değişti.",
  "error.reason.MEDIA_RECOVERY_MEDIA_CHANGED":
    "Kurtarma sırasında medya değişti.",
  "error.reason.MEDIA_RECOVERY_NOT_REPLANNABLE":
    "Kurtarma mevcut durumunda yeniden planlanamaz.",
  "error.reason.MEDIA_RECOVERY_OPERATION_INVALID": "Geçersiz kurtarma işlemi.",
  "error.reason.MEDIA_RECOVERY_OPERATION_NOT_FOUND":
    "Kurtarma işlemi bulunamadı.",
  "error.reason.MEDIA_RECOVERY_PLAN_UNRESOLVED":
    "Kurtarma planı değişti veya çözümsüz kalıyor.",
  "error.reason.MEDIA_RECOVERY_ROOT_MISSING": "Kurtarma kökü eksik.",
  "error.reason.MEDIA_RECOVERY_STAGING_EVIDENCE_LIMIT_EXCEEDED":
    "Kurtarma hazırlık kanıtı sınırı aşıldı.",
  "error.reason.MEDIA_RECOVERY_TITLE_NOT_FOUND": "Kurtarma yapımı bulunamadı.",
  "error.reason.MEDIA_RECOVERY_VERIFICATION_MISMATCH":
    "Kurtarma eşleşen tam doğrulama makbuzları gerektirir.",
  "error.reason.MEDIA_RECOVERY_VERIFICATION_RECEIPT_REQUIRED":
    "Kurtarma dosyasının kalıcı doğrulama makbuzu yok.",
  "error.reason.MEDIA_REGISTERED_MEDIA_PATH_CHANGED_BEFORE_INSPECTION":
    "Kayıtlı medya yolu incelemeden önce değişti.",
  "error.reason.MEDIA_RENAME_TARGET_PATH_REQUIRED":
    "Taşıma eylemleri için yeniden adlandırma hedef yolu gerekli.",
  "error.reason.MEDIA_REQUESTED_DISC_TITLE_COULD_NOT_ESTABLISHED":
    "İstenen disk başlığı belirlenemedi; inceleme durumunu gözden geçirin.",
  "error.reason.MEDIA_REQUESTED_DISC_TITLE_DOES_NOT_EXIST":
    "İstenen disk başlığı yok.",
  "error.reason.MEDIA_REQUEST_ADVANCED_MONITORING_ONLY_VALID_SERIES_ANIME_TITLES":
    "Gelişmiş takip yalnızca dizi ve anime yapımları için geçerlidir.",
  "error.reason.MEDIA_REQUEST_APPROVAL_TITLE_CHANGED":
    "Onay sırasında istek yapımı değişti; yeniden deneyin.",
  "error.reason.MEDIA_REQUEST_APPROVED_QUALITY_PROFILE_NAME_REQUIRED":
    "Onaylanan kalite profili adı gerekli.",
  "error.reason.MEDIA_REQUEST_APPROVED_QUALITY_PROFILE_REQUIRED":
    "Onaylanan kalite profili gerekli.",
  "error.reason.MEDIA_REQUEST_CLAIM_EXTENSION_MUST_LENGTHEN_FINITE_LEASE_INTO_FUTURE":
    "Hak uzatması sınırlı bir kirayı geleceğe doğru uzatmalıdır.",
  "error.reason.MEDIA_REQUEST_DO_NOT_OWN_MEDIA_REQUEST":
    "Bu medya isteğinin sahibi siz değilsiniz.",
  "error.reason.MEDIA_REQUEST_EXTERNAL_IDS_MAP_MULTIPLE_TITLES":
    "Dış kimlikler birden fazla yapımla eşleniyor.",
  "error.reason.MEDIA_REQUEST_ID_REQUIRED": "Medya isteği kimliği gerekli.",
  "error.reason.MEDIA_REQUEST_LIBRARY_FACET_DOES_NOT_MATCH_REQUESTED_MEDIA_FACET":
    "Kitaplığın medya türü istenen medya türüyle eşleşmiyor.",
  "error.reason.MEDIA_REQUEST_LIBRARY_NOT_FOUND": "Kitaplık bulunamadı.",
  "error.reason.MEDIA_REQUEST_LIFECYCLE_CLAIM_NOT_FOUND":
    "Yaşam döngüsü hakkı bulunamadı.",
  "error.reason.MEDIA_REQUEST_LIST_MOVIE_APPROVAL_MUST_RETAIN_SELECTED_MOVIE":
    "Bir liste filmi onayı seçili filmini korumalıdır.",
  "error.reason.MEDIA_REQUEST_LIST_MOVIE_REQUEST_MUST_RETAIN_SELECTED_MOVIE":
    "Bir liste filmi isteği seçili filmini korumalıdır.",
  "error.reason.MEDIA_REQUEST_MEDIA_REQUESTS_INVALID":
    "Medya istekleri aranabilir bir SMG tanımlayıcısı içermelidir.",
  "error.reason.MEDIA_REQUEST_MONITORING_TARGET_REQUIRED":
    "Gelişmiş takip en az bir sezon veya dizi filmi gerektirir.",
  "error.reason.MEDIA_REQUEST_MOVIE_METADATA_RESPONSE_MISSING_TITLE_NOT_FOUND":
    "SMG bu film için üst veri döndürmedi.",
  "error.reason.MEDIA_REQUEST_NOT_DISMISSED":
    "Yalnızca reddedilmiş bir medya isteği yeniden açılabilir.",
  "error.reason.MEDIA_REQUEST_NOT_FOUND": "İstek bulunamadı.",
  "error.reason.MEDIA_REQUEST_NOT_PENDING": "İstek artık beklemede değil.",
  "error.reason.MEDIA_REQUEST_NO_LONGER_PENDING":
    "Medya isteği artık beklemede değil.",
  "error.reason.MEDIA_REQUEST_ONLY_DISMISSED_MEDIA_REQUEST_REOPENED":
    "Yalnızca reddedilmiş bir medya isteği yeniden açılabilir.",
  "error.reason.MEDIA_REQUEST_QUALITY_PROFILE_ID_REQUIRED":
    "Kalite profili kimliği gerekli.",
  "error.reason.MEDIA_REQUEST_QUALITY_PROFILE_UNKNOWN":
    "Seçilen kalite profili bilinmiyor.",
  "error.reason.MEDIA_REQUEST_RELEASE_REASON_REQUIRED":
    "Serbest bırakma nedeni gerekli.",
  "error.reason.MEDIA_REQUEST_REQUESTED_QUALITY_PROFILE_NOT_ALLOWED_LIBRARY":
    "İstenen kalite profiline bu kitaplık için izin verilmiyor.",
  "error.reason.MEDIA_REQUEST_REQUEST_MONITOR_TYPE_UNSUPPORTED":
    "İstek takip türü desteklenmiyor.",
  "error.reason.MEDIA_REQUEST_REQUEST_TITLE_REQUIRED": "İstek yapımı gerekli.",
  "error.reason.MEDIA_REQUEST_RESOURCE_NOT_FOUND": "Medya isteği bulunamadı.",
  "error.reason.MEDIA_REQUEST_STATE_NOT_PENDING":
    "Medya isteği artık beklemede değil.",
  "error.reason.MEDIA_REQUEST_TITLE_ALREADY_EXISTS_TARGET_LIBRARY":
    "Yapım hedef kitaplıkta zaten var.",
  "error.reason.MEDIA_REQUEST_TITLE_BEING_MODIFIED":
    "Yapım değiştiriliyor; onayı yeniden deneyin.",
  "error.reason.MEDIA_REQUEST_TITLE_CHANGED_DURING_APPROVAL":
    "Onay sırasında yapım değişti; yeniden deneyin.",
  "error.reason.MEDIA_REQUEST_TITLE_NOT_FOUND": "Yapım bulunamadı.",
  "error.reason.MEDIA_SCAN_BATCH_SIZE_INVALID":
    "Toplu işlem boyutu 0'dan büyük olmalıdır.",
  "error.reason.MEDIA_SEARCH_LANGUAGE_CHOOSE_LANGUAGE_OFFERED_SEARCH_LANGUAGE_PICKER_UNKNOWN":
    "Bir arama dili bilinmiyor; arama dili seçicisinin sunduğu bir dili seçin.",
  "error.reason.MEDIA_SELECTED_ROOT_CHANGED": "Seçilen kök değişti.",
  "error.reason.MEDIA_SERIES_MOVIE_LINK_NOT_FOUND":
    "Dizi filmi bağlantısı bulunamadı.",
  "error.reason.MEDIA_SERVER_ACCOUNT_LISTING_REQUIRES_JELLYFIN_OR_EMBY_CONNECTION":
    "Hesaplar yalnızca bir Jellyfin veya Emby sunucusundan seçilebilir; Plex hesapları Plex ile oturum açılarak bağlanır.",
  "error.reason.MEDIA_SERVER_BASE_URL_INVALID":
    "Medya sunucusu temel URL'si bir HTTP veya HTTPS URL'si olmalıdır.",
  "error.reason.MEDIA_SERVER_BASE_URL_QUERY_OR_FRAGMENT":
    "Medya sunucusu temel URL'si sorgu veya parça içermemelidir.",
  "error.reason.MEDIA_SERVER_BASE_URL_REQUIRED":
    "Medya sunucusu temel URL'si gerekli.",
  "error.reason.MEDIA_SERVER_BOTH_EMBY_ADMINISTRATOR_USERNAME_PASSWORD_REQUIRED":
    "Emby yönetici kullanıcı adı ve parolasının ikisi de gerekli.",
  "error.reason.MEDIA_SERVER_BOTH_JELLYFIN_ADMIN_USERNAME_PASSWORD_REQUIRED":
    "Jellyfin yönetici kullanıcı adı ve parolasının ikisi de gerekli.",
  "error.reason.MEDIA_SERVER_CANNOT_CHANGE_PROVIDER_CONNECTION_LINKED_ACCOUNTS":
    "Bağlı hesapları olan bir bağlantının sağlayıcısı değiştirilemez.",
  "error.reason.MEDIA_SERVER_CHANGING_EMBY_SERVER_URL_REQUIRES_STORED_API_KEY":
    "Emby sunucu URL'sini değiştirmek kayıtlı bir API anahtarı gerektirir.",
  "error.reason.MEDIA_SERVER_CHOOSE_EITHER_EMBY_API_KEY_LOCAL_ADMINISTRATOR_CREDENTIALS_NOT_BOTH":
    "Bir Emby API anahtarı veya yerel yönetici kimlik bilgilerinden birini seçin, ikisini birden değil.",
  "error.reason.MEDIA_SERVER_CHOOSE_EITHER_JELLYFIN_API_KEY_JELLYFIN_ADMIN_LOGIN_CREDENTIALS_NOT_BOTH":
    "Bir Jellyfin API anahtarı veya Jellyfin yönetici oturum açma bilgilerinden birini seçin, ikisini birden değil.",
  "error.reason.MEDIA_SERVER_CONNECTION_ID_REQUIRED":
    "Medya sunucusu bağlantı kimliği gerekli.",
  "error.reason.MEDIA_SERVER_CONNECTION_NOT_FOUND":
    "Sunucu bağlantısı bulunamadı.",
  "error.reason.MEDIA_SERVER_CONNECTION_REFERENCED_LINKED_ACCOUNTS":
    "Medya sunucusu bağlantısına bağlı hesaplar başvuruyor; bunun yerine devre dışı bırakın.",
  "error.reason.MEDIA_SERVER_CONNECTION_REFERENCED_NOTIFICATION_CHANNELS":
    "Medya sunucusu bağlantısına bildirim kanalları başvuruyor; bunun yerine devre dışı bırakın.",
  "error.reason.MEDIA_SERVER_DISCOVER_SELECT_PLEX_SERVER_BEFORE_ENABLING_LOGIN_LINKING_AUTO_ADD":
    "Oturum açmayı, bağlamayı veya otomatik eklemeyi etkinleştirmeden önce bir Plex sunucusu bulup seçin.",
  "error.reason.MEDIA_SERVER_EMBY_API_KEY_REQUIRED":
    "Emby API anahtarı gerekli.",
  "error.reason.MEDIA_SERVER_EMBY_AVATAR_NOT_FOUND": "Emby avatarı bulunamadı.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECTION_NO_VERIFIED_SERVER_IDENTITY":
    "Emby bağlantısının doğrulanmış sunucu kimliği yok.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECTION_REQUIRES_VERIFIED_INTEGRATION_API_KEY":
    "Emby bağlantısı doğrulanmış bir entegrasyon API anahtarı gerektirir.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECTION_TEST_REQUIRES_SAVED_INTEGRATION_API_KEY":
    "Emby bağlantı testi kayıtlı bir entegrasyon API anahtarı gerektirir.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_LOCAL_CREDENTIALS_FORBIDDEN":
    "Emby Connect kurulumu yapıştırılmış bir API anahtarı veya yerel yönetici kimlik bilgilerini kabul etmez.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_LOGIN_REQUIRES_VERIFIED_SERVER_IDENTITY":
    "Emby Connect ile oturum açma doğrulanmış bir sunucu kimliği gerektirir.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_PASSWORD_REQUIRED":
    "Emby Connect parolası gerekli.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_SIGN_DISABLED_CONNECTION":
    "Bu bağlantı için Emby Connect ile oturum açma devre dışı.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_TEST_REQUIRES_EMBY_CONNECTION":
    "Emby Connect testi bir Emby bağlantısı gerektirir.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_USERNAME_EMAIL_REQUIRED":
    "Emby Connect kullanıcı adı veya e-postası gerekli.",
  "error.reason.MEDIA_SERVER_EMBY_SERVER_IDENTITY_DOES_NOT_MATCH_SAVED_CONNECTION":
    "Emby sunucu kimliği kayıtlı bağlantıyla eşleşmiyor.",
  "error.reason.MEDIA_SERVER_EMBY_USER_LISTING_REQUIRES_EMBY_CONNECTION":
    "Emby kullanıcılarını listelemek bir Emby bağlantısı gerektirir.",
  "error.reason.MEDIA_SERVER_EMBY_USER_LISTING_REQUIRES_SAVED_INTEGRATION_API_KEY":
    "Emby kullanıcılarını listelemek kayıtlı bir entegrasyon API anahtarı gerektirir.",
  "error.reason.MEDIA_SERVER_ENABLED_EMBY_CONNECTION_MUST_RETAIN_VERIFIED_API_KEY":
    "Etkin bir Emby bağlantısı doğrulanmış bir API anahtarını korumalıdır.",
  "error.reason.MEDIA_SERVER_EPISODE_NOT_FOUND": "Bölüm bulunamadı.",
  "error.reason.MEDIA_SERVER_EXTERNAL_URL_CREDENTIALS_FORBIDDEN":
    "Medya sunucusu dış URL'si kimlik bilgisi içermemelidir.",
  "error.reason.MEDIA_SERVER_EXTERNAL_URL_INVALID":
    "Medya sunucusu dış URL'si bir HTTP veya HTTPS URL'si olmalıdır.",
  "error.reason.MEDIA_SERVER_EXTERNAL_URL_QUERY_OR_FRAGMENT":
    "Medya sunucusu dış URL'si sorgu veya parça içermemelidir.",
  "error.reason.MEDIA_SERVER_JELLYFIN_USER_LISTING_REQUIRES_JELLYFIN_CONNECTION":
    "Jellyfin kullanıcılarını listelemek bir Jellyfin bağlantısı gerektirir.",
  "error.reason.MEDIA_SERVER_JELLYFIN_USER_LISTING_REQUIRES_SAVED_API_KEY":
    "Jellyfin kullanıcılarını listelemek kayıtlı bir API anahtarı gerektirir; Jellyfin kullanıcılarını yüklemek için bir API anahtarı kaydedin.",
  "error.reason.MEDIA_SERVER_LOCAL_EMBY_SETUP_DOES_NOT_ACCEPT_EMBY_CONNECT_CREDENTIALS":
    "Yerel Emby kurulumu Emby Connect kimlik bilgilerini kabul etmez.",
  "error.reason.MEDIA_SERVER_PATH_MAPPINGS_INVALID":
    "Medya sunucusu yol eşlemelerinin kaynak yolları benzersiz olmalıdır.",
  "error.reason.MEDIA_SERVER_PLEX_ACCOUNT_DOES_NOT_ACCESS_SELECTED_SERVER":
    "Plex hesabının seçilen sunucuya erişimi yok.",
  "error.reason.MEDIA_SERVER_PLEX_DID_NOT_RETURN_ANY_ACCESSIBLE_SERVERS_ACCOUNT":
    "Plex bu hesap için erişilebilir bir sunucu döndürmedi.",
  "error.reason.MEDIA_SERVER_SELECTED_EMBY_CONNECT_SERVER_IDENTITY_DOES_NOT_MATCH_REACHABLE_SERVER":
    "Seçilen Emby Connect sunucu kimliği erişilebilen sunucuyla eşleşmiyor.",
  "error.reason.MEDIA_SERVER_SELECTED_PLEX_SERVER_NOT_RETURNED_PLEX_DISCOVERY":
    "Seçilen Plex sunucusu Plex keşfi tarafından döndürülmedi.",
  "error.reason.MEDIA_SERVER_SELECT_EMBY_CONNECT_SERVER":
    "Bir Emby Connect sunucusu seçin.",
  "error.reason.MEDIA_SERVER_SELECT_PLEX_SERVER_BEFORE_SAVING_CONNECTION":
    "Bu bağlantıyı kaydetmeden önce bir Plex sunucusu seçin.",
  "error.reason.MEDIA_SERVER_SIGN_PLEX_BEFORE_SELECTING_PLEX_SERVER":
    "Bir Plex sunucusu seçmeden önce Plex ile oturum açın.",
  "error.reason.MEDIA_SERVER_SIGN_PLEX_TEST_CONNECTION":
    "Bu bağlantıyı test etmek için Plex ile oturum açın.",
  "error.reason.MEDIA_SERVER_SILO_API_URL_INVALID":
    "Silo API adresi kimlik bilgisi, sorgu veya parça içermeyen bir HTTP veya HTTPS URL'si olmalıdır.",
  "error.reason.MEDIA_SERVER_SILO_NOT_DETECTED":
    "Silo API adresi Silo olarak yanıt vermedi.",
  "error.reason.MEDIA_SOURCE_CHANGED_DURING_INSPECTION":
    "İnceleme sırasında medya kaynağı değişti.",
  "error.reason.MEDIA_SOURCE_SELECTION_CHANGED_DURING_INSPECTION":
    "İnceleme sırasında medya kaynağı veya seçim değişti; yenileyip yeniden deneyin.",
  "error.reason.MEDIA_SOURCE_SELECTION_CHANGED_DURING_MAPPING":
    "Eşleme sırasında medya kaynağı veya seçim değişti; yenileyip yeniden deneyin.",
  "error.reason.MEDIA_TITLE_FACET_CHANGE_UNSUPPORTED":
    "Yapımlar kitaplıklar arasında taşınamadığı için yapım türünü değiştirmek desteklenmiyor.",
  "error.reason.MEDIA_TITLE_IMAGE_CONTENT_TYPE_UNSUPPORTED":
    "Desteklenmeyen yapım görüntüsü içerik türü.",
  "error.reason.MEDIA_TITLE_IMAGE_HOST_UNAPPROVED":
    "Yapım görüntüsünün ana makinesi onaylı bir görsel sağlayıcısı değil.",
  "error.reason.MEDIA_TITLE_IMAGE_REDIRECT_FORBIDDEN":
    "Yapım görüntüsü yönlendirmelerine izin verilmiyor.",
  "error.reason.MEDIA_TITLE_IMAGE_TOO_LARGE":
    "Yapım görüntüsü izin verilen en büyük boyuttan büyük.",
  "error.reason.MEDIA_TITLE_IMAGE_URL_CREDENTIALS_FORBIDDEN":
    "Yapım görüntüsü URL'si kimlik bilgisi içermemelidir.",
  "error.reason.MEDIA_TITLE_IMAGE_URL_EMPTY":
    "Yapım görüntüsü URL'si boş olmamalıdır.",
  "error.reason.MEDIA_TITLE_IMAGE_URL_HOST_REQUIRED":
    "Yapım görüntüsü URL'si bir ana makine içermelidir.",
  "error.reason.MEDIA_TITLE_IMAGE_URL_INVALID":
    "Geçersiz yapım görüntüsü URL'si.",
  "error.reason.MEDIA_TITLE_IMAGE_URL_SCHEME_UNSUPPORTED":
    "Yapım görüntüsü URL'si http veya https kullanmalıdır.",
  "error.reason.MEDIA_TITLE_MERGE_BLOCKED": "Seçilen yapımlar birleştirilemez.",
  "error.reason.MEDIA_TITLE_NAME_EMPTY": "Yapım adı boş olamaz.",
  "error.reason.MEDIA_TITLE_SLUG_AMBIGUOUS":
    "Yapımın kısa adı birden fazla yapımla eşleniyor.",
  "error.reason.MEDIA_TITLE_TAG_LIMIT_EXCEEDED":
    "Yapım etiket sınırına ulaştı.",
  "error.reason.MEDIA_TITLE_TAG_NOT_FOUND": "Yapım etiketi bulunamadı.",
  "error.reason.MEDIA_TITLE_UPDATE_EMPTY":
    "En az bir yapım alanı verilmelidir.",
  "error.reason.MEDIA_TRANSFER_DESTINATION_REQUIRED":
    "Bir aktarım hem hedef kitaplık hem de hedef kök gerektirir.",
  "error.reason.MEDIA_VIDEO_NOT_FOUND":
    "Seçilen medyada video akışı bulunamadı.",
  "error.reason.NOTIFICATION_CHANNELS_CANNOT_REFERENCE_MEDIA_SERVER_CONNECTIONS":
    "Bildirim kanalları medya sunucusu bağlantılarına başvuramaz.",
  "error.reason.NOTIFICATION_CHANNEL_DISABLED": "Bildirim kanalı devre dışı.",
  "error.reason.NOTIFICATION_CHANNEL_MEDIA_SERVER_CONNECTION_PROVIDER_DOES_NOT_MATCH_CHANNEL_TYPE":
    "Bildirim kanalının medya sunucusu bağlantı sağlayıcısı kanal türüyle eşleşmiyor.",
  "error.reason.NOTIFICATION_CHANNEL_NAME_REQUIRED":
    "Kanal adı boş olmamalıdır.",
  "error.reason.NOTIFICATION_CHANNEL_NOT_FOUND": "Kanal bulunamadı.",
  "error.reason.NOTIFICATION_CHANNEL_TYPE_INVALID": "Geçersiz kanal türü.",
  "error.reason.NOTIFICATION_CONFIGURATION_INVALID":
    "Bildirim yapılandırması bir JSON nesnesi olmalıdır.",
  "error.reason.NOTIFICATION_EVENT_TYPE_NOT_SUBSCRIBABLE":
    "Bu bildirim olay türüne abone olunamaz.",
  "error.reason.NOTIFICATION_EVENT_TYPE_UNKNOWN":
    "Bilinmeyen bildirim olay türü.",
  "error.reason.NOTIFICATION_MEDIA_SERVER_CONNECTION_DISABLED":
    "Medya sunucusu bağlantısı devre dışı.",
  "error.reason.NOTIFICATION_MEDIA_SERVER_CONNECTION_NOT_FOUND":
    "Medya sunucusu bağlantısı bulunamadı.",
  "error.reason.NOTIFICATION_MEDIA_SERVER_NOTIFICATION_PROVIDERS_INVALID":
    "Medya sunucusu bildirim sağlayıcıları medya sunucusu bağlantıları üzerinden hedeflenmelidir.",
  "error.reason.NOTIFICATION_MEDIA_SERVER_NOTIFICATION_TARGETS_INVALID":
    "Medya sunucusu bildirim hedefleri Medya Sunucuları bölümünde yönetilmelidir.",
  "error.reason.NOTIFICATION_MEDIA_SERVER_PROVIDER_INVALID":
    "Medya sunucusu sağlayıcısı geçersiz.",
  "error.reason.NOTIFICATION_PLEX_MEDIA_SERVER_BASE_URL_INVALID":
    "Plex medya sunucusu temel URL'si geçersiz.",
  "error.reason.NOTIFICATION_PLUGIN_CHANNEL_TYPE_NOT_FOUND":
    "Bu kanal türünü işleyen kurulu bir bildirim eklentisi yok.",
  "error.reason.NOTIFICATION_PROVIDER_DOES_NOT_SUPPORT_EVENT":
    "Bu bildirim sağlayıcısı seçilen olaylardan birini desteklemiyor.",
  "error.reason.NOTIFICATION_PROVIDER_DOES_NOT_SUPPORT_TEST_NOTIFICATIONS":
    "Bu bildirim sağlayıcısı test bildirimlerini desteklemiyor.",
  "error.reason.NOTIFICATION_PROVIDER_REQUIRES":
    "Bu bildirim sağlayıcısında gerekli bir ayar eksik.",
  "error.reason.NOTIFICATION_PROVIDER_UNAVAILABLE":
    "Bu bildirim sağlayıcısı kullanılamıyor.",
  "error.reason.NOTIFICATION_SUBSCRIPTION_NOT_FOUND": "Abonelik bulunamadı.",
  "error.reason.NOTIFICATION_SUBSCRIPTION_TARGET_REQUIRED":
    "Bildirim aboneliği hedefi gerekli.",
  "error.reason.NOTIFICATION_TARGET_ID_REQUIRED_TARGET_KIND":
    "Bu hedef türü için bir bildirim hedefi kimliği gerekli.",
  "error.reason.NOTIFICATION_TARGET_KIND_INVALID":
    "Geçersiz bildirim hedefi türü.",
  "error.reason.NOTIFICATION_TARGET_KIND_REQUIRED_WHEN_TARGET_ID_PROVIDED":
    "Hedef kimliği verildiğinde bildirim hedefi türü gerekli.",
  "error.reason.OAUTH_AUTHLESS_AUTHORIZATION_CODE_NO_LONGER_ALLOWED":
    "Kimlik doğrulamasız yetkilendirme koduna artık izin verilmiyor.",
  "error.reason.OAUTH_AUTHLESS_REFRESH_GRANT_NO_LONGER_ALLOWED":
    "Kimlik doğrulamasız yenileme iznine artık izin verilmiyor.",
  "error.reason.OAUTH_AUTHORIZATION_CODE_BINDING_MISMATCH":
    "Yetkilendirme kodu bağlaması uyuşmuyor.",
  "error.reason.OAUTH_AUTHORIZATION_CODE_EXPIRED_ALREADY_USED":
    "Yetkilendirme kodunun süresi dolmuş veya kod zaten kullanılmış.",
  "error.reason.OAUTH_AUTHORIZATION_CODE_INVALID":
    "Yetkilendirme kodu geçersiz.",
  "error.reason.OAUTH_AUTHORIZATION_CODE_SESSION_UNAVAILABLE":
    "Yetkilendirme kodu oturumu artık geçerli değil.",
  "error.reason.OAUTH_AUTHORIZATION_CODE_UNAVAILABLE":
    "Yetkilendirme kodu artık geçerli değil.",
  "error.reason.OAUTH_CLIENT_DISABLED_UNAVAILABLE":
    "OAuth istemcisi devre dışı veya kullanılamıyor.",
  "error.reason.OAUTH_CLIENT_DISPLAY_NAME_REQUIRED":
    "OAuth istemcisi görünen adı gerekli.",
  "error.reason.OAUTH_CLIENT_DISPLAY_NAME_TOO_LONG":
    "OAuth istemcisi görünen adı 120 karakteri aşmamalıdır.",
  "error.reason.OAUTH_CLIENT_NOT_FOUND": "OAuth istemcisi bulunamadı.",
  "error.reason.OAUTH_CLIENT_UNKNOWN": "Bilinmeyen OAuth istemcisi.",
  "error.reason.OAUTH_CODE_CHALLENGE_INVALID":
    "code_challenge geçerli bir S256 base64url değeri olmalıdır.",
  "error.reason.OAUTH_CODE_CHALLENGE_METHOD_INVALID":
    "code_challenge_method S256 olmalıdır.",
  "error.reason.OAUTH_CODE_VERIFIER_INVALID":
    "code_verifier 43 ile 128 arasında RFC 7636 ayrılmamış karakterden oluşmalıdır.",
  "error.reason.OAUTH_CUSTOM_OAUTH_REDIRECT_URIS_INVALID":
    "Özel OAuth yönlendirme URI'leri kimlik bilgisi içermeyen mutlak HTTPS URL'leri olmalıdır.",
  "error.reason.OAUTH_GRANT_REVOKED_UNAVAILABLE":
    "OAuth izni iptal edilmiş veya kullanılamıyor.",
  "error.reason.OAUTH_INVALID_SCOPE":
    "İstenen yetkilendirme kapsamı desteklenmiyor.",
  "error.reason.OAUTH_JELLYFIN_CONNECTION_AMBIGUOUS":
    "Birden fazla Jellyfin bağlantısı eşleşiyor. Bir bağlantı seçin.",
  "error.reason.OAUTH_PKCE_VERIFICATION_FAILED":
    "PKCE doğrulaması başarısız oldu.",
  "error.reason.OAUTH_REDIRECT_URIS_INVALID":
    "OAuth yönlendirme URI'leri benzersiz olmalıdır.",
  "error.reason.OAUTH_REDIRECT_URI_FRAGMENT_FORBIDDEN":
    "redirect_uri bir parça içermemelidir.",
  "error.reason.OAUTH_REDIRECT_URI_INVALID":
    "Geçersiz OAuth yönlendirme URI'si.",
  "error.reason.OAUTH_REDIRECT_URI_NOT_ALLOWED_OAUTH_CLIENT":
    "Bu OAuth istemcisi için redirect_uri değerine izin verilmiyor.",
  "error.reason.OAUTH_REDIRECT_URI_REQUIRED":
    "En az bir OAuth yönlendirme URI'si gerekli.",
  "error.reason.OAUTH_REFRESH_TOKEN_CLIENT_MISMATCH":
    "Yenileme belirteci istemcisi uyuşmuyor.",
  "error.reason.OAUTH_REFRESH_TOKEN_INVALID": "Yenileme belirteci geçersiz.",
  "error.reason.OAUTH_REFRESH_TOKEN_REUSED":
    "Yenileme belirteci yeniden kullanıldı.",
  "error.reason.OAUTH_REFRESH_TOKEN_REVOKED":
    "Yenileme belirteci iptal edildi.",
  "error.reason.OAUTH_REFRESH_TOKEN_SESSION_UNAVAILABLE":
    "Yenileme belirteci oturumu artık geçerli değil.",
  "error.reason.OAUTH_TOKEN_MALFORMED":
    "OAuth belirteci hatalı biçimlendirilmiş.",
  "error.reason.OAUTH_USER_NO_LONGER_EXISTS": "OAuth kullanıcısı artık yok.",
  "error.reason.PLUGIN_ALREADY_INSTALLED": "Bu eklenti zaten kurulu.",
  "error.reason.PLUGIN_ALREADY_VERSION_SELECTED_RELEASE":
    "Eklenti zaten seçilen sürümün sürüm numarasında.",
  "error.reason.PLUGIN_ARCHIVE_EXTRACTOR_CONFLICT":
    "Bu biçimi birden fazla etkin arşiv çıkarma eklentisi destekliyor. Ayarlar → Eklentiler bölümünden birini devre dışı bırakın.",
  "error.reason.PLUGIN_ARCHIVE_PATH_OUTSIDE_ROOT":
    "Arşiv eklentisi yolu izin verilen kökün dışında.",
  "error.reason.PLUGIN_ARCHIVE_PATH_UNSAFE":
    "Arşiv eklentisi yolu güvenli bir göreli yol değil.",
  "error.reason.PLUGIN_ARTIFACT_DIGEST_REQUIRED":
    "Eklenti paketi en az bir özet içermelidir.",
  "error.reason.PLUGIN_ARTIFACT_REDIRECTS_NOT_ALLOWED":
    "Bu eklenti paketi için yönlendirmelere izin verilmiyor.",
  "error.reason.PLUGIN_ARTIFACT_REDIRECT_DID_NOT_INCLUDE_LOCATION_HEADER":
    "Bir eklenti paketi yönlendirmesi Location başlığı içermiyordu.",
  "error.reason.PLUGIN_ARTIFACT_REDIRECT_INCLUDED_INVALID_LOCATION_HEADER":
    "Bir eklenti paketi yönlendirmesi geçersiz bir Location başlığı içeriyordu.",
  "error.reason.PLUGIN_ARTIFACT_REDIRECT_INCLUDED_INVALID_LOCATION_URL":
    "Bir eklenti paketi yönlendirmesi geçersiz bir Location URL'si içeriyordu.",
  "error.reason.PLUGIN_ARTIFACT_REDIRECT_LIMIT_EXCEEDED":
    "Eklenti paketi indirmesi çok fazla kez yönlendirildi.",
  "error.reason.PLUGIN_ARTIFACT_UNTRUSTED": "Eklenti paketine güvenilemedi.",
  "error.reason.PLUGIN_BLOCKED_VERSION_SCRYER_SO_CANNOT_TESTED":
    "Bu eklenti Scryer'ın bu sürümünde engellendiği için test edilemez.",
  "error.reason.PLUGIN_BROTLI_DECOMPRESSION_NOT_COMPILED_INTO_TARGET":
    "Eklenti brotli açma desteği bu hedefe derlenmemiş.",
  "error.reason.PLUGIN_BUNDLED_PLUGIN":
    "Bu, birlikte gelen bir eklenti; yerel bir derlemeyi yüklemeden önce indirilmiş geçersiz kılmaları kaldırın.",
  "error.reason.PLUGIN_CANNOT_REVERT_BUILT_PLUGIN_NO_BUNDLED_DEFINITION_UNAVAILABLE":
    "Birlikte gelen bir tanım olmadığı için bu yerleşik eklenti geri döndürülemez.",
  "error.reason.PLUGIN_CANNOT_UNINSTALL_BUILT_PLUGINS":
    "Yerleşik eklentiler kaldırılamaz; bunun yerine devre dışı bırakın.",
  "error.reason.PLUGIN_CATALOG_ARTIFACTS_MISSING":
    "Eklenti kataloğu yönlendirmesi hiç paket içermiyordu.",
  "error.reason.PLUGIN_CATALOG_REDIRECT_CATALOG_VERSION_OUT_OF_RANGE":
    "Bir eklenti kataloğu yönlendirmesinin catalog_version değeri sıfırdan büyük olmalıdır.",
  "error.reason.PLUGIN_CATALOG_REDIRECT_DID_NOT_YIELD_USABLE_CATALOG":
    "Eklenti kataloğu yönlendirmesi kullanılabilir bir katalog vermedi.",
  "error.reason.PLUGIN_CATALOG_REDIRECT_JSON_INVALID":
    "Geçersiz eklenti kataloğu yönlendirme JSON'u.",
  "error.reason.PLUGIN_CATALOG_REDIRECT_OUT_OF_RANGE":
    "Eklenti kataloğu yönlendirmesi en az bir paket içermelidir.",
  "error.reason.PLUGIN_CATALOG_REDIRECT_SCHEMA_UNSUPPORTED":
    "Eklenti kataloğu yönlendirmesi desteklenmeyen bir şema kullanıyor.",
  "error.reason.PLUGIN_CATALOG_SCHEMA_UNSUPPORTED":
    "Eklenti kataloğu desteklenmeyen bir şema kullanıyor.",
  "error.reason.PLUGIN_CATALOG_V3_JSON_INVALID":
    "Geçersiz eklenti kataloğu v3 JSON'u.",
  "error.reason.PLUGIN_CATALOG_VERSION_INVALID": "Katalog sürümü geçersiz.",
  "error.reason.PLUGIN_CATALOG_VERSION_OUT_OF_RANGE":
    "Eklenti kataloğu sürümü sıfırdan büyük olmalıdır.",
  "error.reason.PLUGIN_CHANGED_WHILE_RUNTIME_BEING_PREPARED":
    "Çalışma ortamı hazırlanırken eklenti değişti.",
  "error.reason.PLUGIN_CLIENT_CONFIG_JSON_INVALID":
    "İndirme istemcisi ayarları geçerli değil.",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_APPROVED_TIER_INVALID":
    "Bir topluluk kataloğu kaynağının onaylı katmanı verified_community olmalıdır.",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_MUST_PUBLISH_EXACTLY_ONE_PLUGIN":
    "Bir topluluk kataloğu kaynağı tam olarak bir eklenti yayımlamalıdır.",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_PUBLISHED_PLUGIN":
    "Topluluk kataloğu kaynağı, onaylandığı eklentiden başka bir eklenti yayımladı.",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_SIGNER_REPO_DOES_NOT_MATCH_APPROVED_REPO":
    "Topluluk kataloğu kaynağının imzalayan deposu onaylı deposuyla eşleşmiyor.",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_SOURCE_REPO_DOES_NOT_MATCH_APPROVED_REPO":
    "Topluluk kataloğu kaynağının kaynak deposu onaylı deposuyla eşleşmiyor.",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_SUPPORT_TIER_DOES_NOT_MATCH_APPROVED_TIER":
    "Topluluk kataloğu kaynağının destek katmanı onaylı katmanıyla eşleşmiyor.",
  "error.reason.PLUGIN_COMMUNITY_RULE_PACK_PUBLISH_FORBIDDEN":
    "Bir topluluk kataloğu kaynağı kural paketi yayımlamamalıdır.",
  "error.reason.PLUGIN_COMMUNITY_SOURCE_ID_PLUGIN_CATALOG_DUPLICATED":
    "Eklenti kataloğu aynı topluluk kaynağı kimliğini birden fazla kez listeliyor.",
  "error.reason.PLUGIN_COMMUNITY_SOURCE_NESTING_FORBIDDEN":
    "Bir topluluk kataloğu kaynağı iç içe topluluk kaynakları yayımlamamalıdır.",
  "error.reason.PLUGIN_COMMUNITY_SOURCE_SUPPORT_TIER_INVALID":
    "Bir topluluk kaynağının destek katmanı verified_community olmalıdır.",
  "error.reason.PLUGIN_COMPONENT_DESCRIPTOR_DIFFERS_PERSISTED_METADATA":
    "Bileşen tanımlayıcısı kayıtlı üst verisinden farklı.",
  "error.reason.PLUGIN_COMPONENT_DESCRIPTOR_MISMATCH":
    "Başlatılan bileşen tanımlayıcısı gömülü üst veriden farklı.",
  "error.reason.PLUGIN_COMPONENT_REPLACEMENT_CHANGED_PLUGIN_IDENTITY":
    "Bileşen değişimi eklenti kimliğini değiştirdi.",
  "error.reason.PLUGIN_COMPONENT_UPGRADE_BLOCKED":
    "Eklenti yükseltmesi kurulu bileşenler tarafından engelleniyor.",
  "error.reason.PLUGIN_DECOMPRESSED_PAYLOAD_EXCEEDS_MAXIMUM_SIZE_BYTES":
    "Açılmış içerik en büyük boyutunu aşıyor.",
  "error.reason.PLUGIN_DECOMPRESSED_SIZE_LIMIT_EXCEEDS_PLATFORM_S_MAXIMUM_BUFFER_SIZE":
    "Açılmış boyut sınırı bu platformun en büyük arabellek boyutunu aşıyor.",
  "error.reason.PLUGIN_DESCRIPTOR_ID_MISMATCH":
    "İndirilen eklentinin tanımlayıcı kimliği kayıt defteri kimliğiyle eşleşmiyor.",
  "error.reason.PLUGIN_DIGEST_ALGORITHM_REQUIRED": "Özet algoritması eksik.",
  "error.reason.PLUGIN_DIGEST_MISMATCH":
    "Eklenti paketinin blake3 özeti eşleşmiyor.",
  "error.reason.PLUGIN_DIGEST_STRING_INVALID": "Özet dizesi geçersiz.",
  "error.reason.PLUGIN_DIGEST_VALUE_INVALID":
    "Özet değeri onaltılık olmalıdır.",
  "error.reason.PLUGIN_DIGEST_VALUE_REQUIRED": "Özet değeri eksik.",
  "error.reason.PLUGIN_DOES_NOT_INCLUDE_BLAKE3_DIGEST":
    "Eklenti paketi bir blake3 özeti içermiyor.",
  "error.reason.PLUGIN_DOWNLOADED_PLUGIN_PLUGIN_TYPE_BUT_REGISTRY_EXPECTS":
    "İndirilen eklentinin eklenti türü kayıt defterinin beklediğiyle eşleşmiyor.",
  "error.reason.PLUGIN_DOWNLOADED_PLUGIN_PROVIDER_TYPE_BUT_REGISTRY_EXPECTS":
    "İndirilen eklentinin sağlayıcı türü kayıt defterinin beklediğiyle eşleşmiyor.",
  "error.reason.PLUGIN_DOWNLOADED_PLUGIN_SDK_VERSION_BUT_SELECTED_RELEASE":
    "İndirilen eklentinin SDK sürümü seçilen sürümle eşleşmiyor.",
  "error.reason.PLUGIN_DOWNLOADED_PLUGIN_VERSION_BUT_SELECTED_RELEASE":
    "İndirilen eklentinin sürüm numarası seçilen sürümle eşleşmiyor.",
  "error.reason.PLUGIN_FIELD_REQUIRED": "Gerekli bir alan boş.",
  "error.reason.PLUGIN_GITHUB_OWNER_REQUIRED": "GitHub sahibi eksik.",
  "error.reason.PLUGIN_GITHUB_REPOSITORY_INVALID":
    "GitHub deposu sahip ve depo adını içermelidir.",
  "error.reason.PLUGIN_GITHUB_REPOSITORY_URL_INVALID":
    "Geçersiz GitHub deposu URL'si.",
  "error.reason.PLUGIN_GITHUB_REPO_NAME_REQUIRED": "GitHub depo adı eksik.",
  "error.reason.PLUGIN_ID_PLUGIN_CATALOG_DUPLICATED":
    "Eklenti kataloğu aynı eklenti kimliğini birden fazla kez listeliyor.",
  "error.reason.PLUGIN_INDEXER_HOST_FORBIDDEN":
    "İndeksleyici ana makinesine bu kurulum için izin verilmiyor.",
  "error.reason.PLUGIN_INSTALLED_PACK_VERSION_INVALID":
    "Geçersiz kurulu paket sürümü.",
  "error.reason.PLUGIN_INSTALLED_PLUGIN_SETTINGS_DESCRIPTOR_UNAVAILABLE":
    "Kurulu eklenti ayarları tanımlayıcısı kullanılamıyor.",
  "error.reason.PLUGIN_INSTALLED_VERSION_INVALID": "Kurulu sürüm geçersiz.",
  "error.reason.PLUGIN_INVALID_PERSISTED_DESCRIPTOR_JSON":
    "Eklentinin kayıtlı tanımlayıcısı geçersiz.",
  "error.reason.PLUGIN_LIST_LINKED_ACCOUNT_REQUIRED":
    "Liste sağlayıcısı yalnızca bir üyenin kendi listelerini okur ve o üyenin bağlı hesabını gerektirir.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_CATALOG_NOT_UTF_8":
    "Elle eklenti kataloğu UTF-8 değil.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_CATALOG_SOURCE_MISSING_GITHUB_REPO":
    "Elle eklenti kataloğu kaynağının GitHub deposu eksik.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_MISSING_SOURCE_REPO":
    "Elle eklenen eklentinin kaynak deposu eksik.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_REPOSITORIES_INVALID":
    "Elle eklenti depoları github.com üzerinde barındırılmalıdır.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_REPO_MUST_PUBLISH_EXACTLY_ONE_PLUGIN_ENTRY":
    "Bir elle eklenti deposu tam olarak bir eklenti girdisi yayımlamalıdır.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_REPO_NO_SDK_COMPATIBLE_RELEASE":
    "Elle eklenti deposunun SDK ile uyumlu bir sürümü yok.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_REPO_PUBLISHED_PLUGIN_SOURCE_REPO":
    "Elle eklenti deposu farklı bir kaynak deposundan bir eklenti yayımladı.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_UPLOAD_FILE_NAME_REQUIRED":
    "Elle eklenti yüklemesi için dosya adı gerekli.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_UPLOAD_INVALID":
    "Elle eklenti yüklemesi bir .wasm veya .wasm.zst dosyası olmalıdır.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_UPLOAD_PAYLOAD_INVALID":
    "Elle eklenti yüklemesinin içeriği geçerli base64 değil.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_UPLOAD_REQUIRES_EXPLICIT_RISK_ACKNOWLEDGEMENT":
    "Elle eklenti yüklemesi riskin açıkça kabul edilmesini gerektirir.",
  "error.reason.PLUGIN_MISSING_PERSISTED_DESCRIPTOR_JSON":
    "Eklentinin kayıtlı tanımlayıcısı eksik.",
  "error.reason.PLUGIN_MISSING_PERSISTED_WASM_DIGEST_ALGORITHM":
    "Eklentinin kayıtlı WASM özet algoritması eksik.",
  "error.reason.PLUGIN_MISSING_PERSISTED_WASM_DIGEST_VALUE":
    "Eklentinin kayıtlı WASM özet değeri eksik.",
  "error.reason.PLUGIN_MISSING_PERSISTED_WASM_PAYLOAD":
    "Eklentinin kayıtlı WASM içeriği eksik.",
  "error.reason.PLUGIN_MISSING_USABLE_BLAKE3_DIGEST":
    "Eklenti paketinde kullanılabilir bir blake3 özeti yok.",
  "error.reason.PLUGIN_MUST_USE_SUPPORTED_ALGORITHM_HEX_DIGEST":
    "Bir özet desteklenen <algorithm>:<hex> biçimini kullanmalıdır.",
  "error.reason.PLUGIN_NETWORK_ENDPOINT_RESOLUTION_FAILED":
    "İndeksleyicinin yapılandırılmış uç noktaları çözümlenemedi.",
  "error.reason.PLUGIN_NEWZNAB_PROFILE_INVALID":
    "Seçilen Newznab sağlayıcı profili geçersiz.",
  "error.reason.PLUGIN_NOT_AVAILABLE_PLUGIN_CATALOG_NOT_FOUND":
    "Bu eklenti eklenti kataloğunda bulunmuyor.",
  "error.reason.PLUGIN_NO_LONGER_HOST_COMPATIBLE_RELEASE_SCRYER_VERSION":
    "Eklentinin artık bu Scryer sürümüyle uyumlu bir sürümü yok.",
  "error.reason.PLUGIN_NO_LONGER_INSTALLED_NOT_FOUND":
    "Bu eklenti artık kurulu değil.",
  "error.reason.PLUGIN_OFFICIAL_NZBGEEK_PLUGIN_NOT_AVAILABLE_BUILTIN_MIGRATION_NOT_FOUND":
    "Yerleşik indeksleyiciden geçiş için resmi NZBgeek eklentisi kullanılamıyor.",
  "error.reason.PLUGIN_PAYLOAD_EXCEEDS_MAXIMUM_SIZE_BYTES":
    "İçerik en büyük boyutunu aşıyor.",
  "error.reason.PLUGIN_PAYLOAD_TOO_LARGE_VALIDATE_DECOMPRESSED_SIZE":
    "İçerik, açılmış boyutunu doğrulamak için çok büyük.",
  "error.reason.PLUGIN_PROVIDER_TYPE_RESERVED_FIRST_PARTY_CODE":
    "Bu sağlayıcı türü birinci taraf kod için ayrılmıştır.",
  "error.reason.PLUGIN_PROXY_CONFIGURATION_NOT_FOUND":
    "Proksi yapılandırması bulunamadı.",
  "error.reason.PLUGIN_PROXY_DISABLED_DOWNLOAD_CLIENT":
    "Bu indirme istemcisi için proksi devre dışı.",
  "error.reason.PLUGIN_RELEASE_ARTIFACT_BYTES_OUT_OF_RANGE":
    "Bir eklenti sürüm paketinin boyutu sıfırdan büyük olmalıdır.",
  "error.reason.PLUGIN_RELEASE_ARTIFACT_INVALID":
    "Bir eklenti sürüm paketi wasm_digests içermelidir.",
  "error.reason.PLUGIN_RELEASE_DUPLICATE_ARTIFACT_VARIANT_ENCODING_ROWS":
    "Bir eklenti sürümünde yinelenen paket türevi ve kodlama satırları var.",
  "error.reason.PLUGIN_RELEASE_INVALID_MAX_SCRYER_VERSION":
    "Bir eklenti sürümünün max_scryer_version değeri geçersiz.",
  "error.reason.PLUGIN_RELEASE_INVALID_MIN_SCRYER_VERSION":
    "Bir eklenti sürümünün min_scryer_version değeri geçersiz.",
  "error.reason.PLUGIN_RELEASE_MIN_SCRYER_VERSION_GREATER_MAX_SCRYER_VERSION":
    "Bir eklenti sürümünün min_scryer_version değeri max_scryer_version değerinden büyük.",
  "error.reason.PLUGIN_RELEASE_OUT_OF_RANGE":
    "Bir sürüm en az bir paket içermelidir.",
  "error.reason.PLUGIN_RELEASE_VERSION_INVALID":
    "Eklenti sürüm numarası geçersiz.",
  "error.reason.PLUGIN_RELEASE_VERSION_PLUGIN_DUPLICATED":
    "Bir eklenti aynı sürüm numarasını birden fazla kez listeliyor.",
  "error.reason.PLUGIN_REQUESTS_HOST_PROCESS_CAPABILITY_WHICH_RESERVED_OFFICIAL_PLUGINS":
    "Eklenti, resmi eklentilere ayrılmış olan host-process yeteneğini istiyor.",
  "error.reason.PLUGIN_REQUIRED_PLUGIN_SETTING_REQUIRED":
    "Gerekli eklenti ayarı eksik.",
  "error.reason.PLUGIN_RESOURCE_NOT_FOUND": "Bu eklenti kurulu değil.",
  "error.reason.PLUGIN_RULE_PACK_CATALOG_CHANGED_DURING_DOWNLOAD":
    "İndirme sırasında kural paketi kataloğu değişti.",
  "error.reason.PLUGIN_RULE_PACK_CONTAINS_DUPLICATE_RULE_ID":
    "Kural paketi yinelenen bir kural kimliği içeriyor.",
  "error.reason.PLUGIN_RULE_PACK_CONTAINS_NO_RULES":
    "Kural paketi hiç kural içermiyor.",
  "error.reason.PLUGIN_RULE_PACK_CONTAINS_RULE_REQUIRED_FIELDS_MISSING":
    "Kural paketi gerekli alanları eksik bir kural içeriyor.",
  "error.reason.PLUGIN_RULE_PACK_DOES_NOT_MATCH_CATALOG_ID_VERSION":
    "Kural paketi katalog kimliği ve sürümüyle eşleşmiyor.",
  "error.reason.PLUGIN_RULE_PACK_EMPTY":
    "Kural paketinde gerekli bir alan boş.",
  "error.reason.PLUGIN_RULE_PACK_ID_PLUGIN_CATALOG_DUPLICATED":
    "Eklenti kataloğu aynı kural paketi kimliğini birden fazla kez listeliyor.",
  "error.reason.PLUGIN_RULE_PACK_INVALID_MIN_SCRYER_VERSION":
    "Bir kural paketinin min_scryer_version değeri geçersiz.",
  "error.reason.PLUGIN_RULE_PACK_NOT_FOUND": "Kural paketi bulunamadı.",
  "error.reason.PLUGIN_RULE_PACK_NO_COMPATIBLE_ARTIFACT":
    "Kural paketinin uyumlu bir dosyası yok.",
  "error.reason.PLUGIN_RULE_PACK_RELEASE_INVALID":
    "Bir kural paketi sürümü rule_pack_digests içermelidir.",
  "error.reason.PLUGIN_RULE_PACK_RELEASE_VERSION_DUPLICATED":
    "Bir kural paketi aynı sürüm numarasını birden fazla kez listeliyor.",
  "error.reason.PLUGIN_RULE_PACK_SELECTED_ARTIFACT_UNSUPPORTED_ENCODING":
    "Kural paketinin seçilen dosyası desteklenmeyen bir kodlama kullanıyor.",
  "error.reason.PLUGIN_RULE_PACK_USES_UNSUPPORTED_SCHEMA_VERSION":
    "Kural paketi desteklenmeyen bir şema sürümü kullanıyor.",
  "error.reason.PLUGIN_SDK_CONSTRAINT_PLUGIN_INVALID":
    "Bir eklentinin sdk_constraint değeri geçersiz.",
  "error.reason.PLUGIN_SELECTED_ARTIFACT_BYTES_MISMATCH":
    "Eklentinin seçilen paketi katalogda listelenen boyutta değil.",
  "error.reason.PLUGIN_SELECTED_ARTIFACT_TOO_LARGE_VALIDATE_BYTES":
    "Eklentinin seçilen paketi doğrulanamayacak kadar büyük.",
  "error.reason.PLUGIN_SELECTED_ARTIFACT_UNSUPPORTED_ENCODING":
    "Eklentinin seçilen paketi desteklenmeyen bir kodlama kullanıyor.",
  "error.reason.PLUGIN_SETTING_UNKNOWN": "Bilinmeyen eklenti ayarı.",
  "error.reason.PLUGIN_SETTING_VALUE_INVALID": "Geçersiz eklenti ayarı değeri.",
  "error.reason.PLUGIN_SIGNATURE_VERIFICATION_NOT_COMPILED_INTO_TARGET":
    "Eklenti imza doğrulaması bu hedefe derlenmemiş.",
  "error.reason.PLUGIN_SIGNER_REPO_DOES_NOT_MATCH_SOURCE_REPO":
    "Eklentinin imzalayan deposu kaynak deposuyla eşleşmiyor.",
  "error.reason.PLUGIN_SUBTITLE_CONFIG_NOT_OBJECT":
    "Altyazı sağlayıcısı ayarları bir JSON nesnesi olmalıdır.",
  "error.reason.PLUGIN_SUBTITLE_HOST_BINDING_REQUIRED":
    "Altyazı sağlayıcısında gerekli bir ana makine bağlaması eksik.",
  "error.reason.PLUGIN_SUBTITLE_INPUT_FILENAME_REQUIRED":
    "Altyazı giriş yolu bir dosyayı göstermelidir.",
  "error.reason.PLUGIN_SUBTITLE_INPUT_TOO_LARGE":
    "Altyazı girişi boyut sınırını aşıyor.",
  "error.reason.PLUGIN_SUBTITLE_INPUT_TOO_LONG":
    "Altyazı girişi süre sınırını aşıyor.",
  "error.reason.PLUGIN_SUBTITLE_SYNC_FILENAME_REQUIRED":
    "Altyazı eşitleme yolu bir dosyayı göstermelidir.",
  "error.reason.PLUGIN_SUBTITLE_SYNC_OUTPUT_NOT_FILE":
    "Altyazı eşitleme eklentisinin çıktısı normal bir dosya değil.",
  "error.reason.PLUGIN_SUBTITLE_SYNC_OUTPUT_OUTSIDE_DIRECTORY":
    "Altyazı eşitleme eklentisinin çıktısı çıktı dizininin dışına çıkıyor.",
  "error.reason.PLUGIN_SUBTITLE_SYNC_OUTPUT_PATH_MISMATCH":
    "Altyazı eşitleme eklentisi beklenmeyen bir çıktı yolu döndürdü.",
  "error.reason.PLUGIN_SUBTITLE_SYNC_OUTPUT_TOO_LARGE":
    "Altyazı eşitleme çıktısı boyut sınırını aşıyor.",
  "error.reason.PLUGIN_TEST_CONNECTION_UNSUPPORTED":
    "Bu istemci türü için bağlantı testi desteklenmiyor.",
  "error.reason.PLUGIN_TYPE_BUILT_PREPARATION_UNSUPPORTED":
    "Bu eklenti türü yerleşik hazırlık için desteklenmiyor.",
  "error.reason.PLUGIN_TYPE_BUILT_RESTORE_UNSUPPORTED":
    "Bu eklenti türü yerleşik geri yükleme için desteklenmiyor.",
  "error.reason.PLUGIN_TYPE_RUNTIME_REMOVAL_UNSUPPORTED":
    "Bu eklenti türü çalışma anında kaldırma için desteklenmiyor.",
  "error.reason.PLUGIN_TYPE_RUNTIME_UPSERT_UNSUPPORTED":
    "Bu eklenti türü çalışma anında kurma veya güncelleme için desteklenmiyor.",
  "error.reason.PLUGIN_URL_INVALID":
    "URL geçersiz; http veya https kullanmalıdır.",
  "error.reason.PLUGIN_USES_UNSUPPORTED_DIGEST_ALGORITHM":
    "Özet desteklenmeyen bir algoritma kullanıyor.",
  "error.reason.PLUGIN_WASM_ARTIFACT_TOO_LARGE":
    "Eklentinin WASM paketi 128 MiB sınırından büyük.",
  "error.reason.PLUGIN_ZSTD_COMPRESSION_NOT_COMPILED_INTO_TARGET":
    "Eklenti zstd sıkıştırma desteği bu hedefe derlenmemiş.",
  "error.reason.PLUGIN_ZSTD_DECOMPRESSION_NOT_COMPILED_INTO_TARGET":
    "Eklenti zstd açma desteği bu hedefe derlenmemiş.",
  "error.reason.PORTS_ARTIFACT_DOWNLOAD_UNSUPPORTED":
    "Bu istemci dosya indirmeyi desteklemiyor.",
  "error.reason.PORTS_CACHED_JPEG_ENCODING_UNAVAILABLE":
    "Önbellek JPEG kodlaması kullanılamıyor.",
  "error.reason.PORTS_CATEGORY_OUT_OF_RANGE":
    "Kategori denetim karakteri içermeden en fazla 255 bayt olmalıdır.",
  "error.reason.PORTS_CLIENT_ROUTING_DISCOVERY_UNSUPPORTED":
    "İstemci yönlendirme keşfi desteklenmiyor.",
  "error.reason.PORTS_DISC_TITLE_SELECTION_UNSUPPORTED_ANALYZER":
    "Bu çözümleyici disk başlığı seçimini desteklemiyor.",
  "error.reason.PORTS_INDEXER_CONFIGURATION_NOT_FOUND":
    "İndeksleyici yapılandırması bulunamadı.",
  "error.reason.PORTS_INDEXER_SETTINGS_CHANGED_DURING_VALIDATION":
    "Doğrulama sırasında indeksleyici ayarları değişti; yeniden yükleyip tekrar deneyin.",
  "error.reason.PORTS_MULTIPLE_TITLES_FOUND_SLUG_LOOKUP":
    "Kısa ad araması için birden fazla yapım bulundu.",
  "error.reason.PORTS_SELECT_DOWNLOAD_CLIENT": "Bir indirme istemcisi seçin.",
  "error.reason.PORTS_STRUCTURAL_DIAGNOSTICS_UNSUPPORTED_ANALYZER":
    "Bu çözümleyici yapısal tanılamayı desteklemiyor.",
  "error.reason.QUALITY_FILE_NOT_FOUND": "Seçilen dosya bulunamadı.",
  "error.reason.QUALITY_FILE_SCORE_EVALUATION_FAILED":
    "Dosya puanı değerlendirmesi başarısız oldu; önceki değerlendirme korundu.",
  "error.reason.QUALITY_FILE_SCORING_INPUTS_CHANGED":
    "Dosya puanlama girdileri değişti; yeniden yenileyin.",
  "error.reason.QUALITY_MEDIA_FILE_NOT_FOUND": "Medya dosyası bulunamadı.",
  "error.reason.QUALITY_MEDIA_TITLE_NOT_FOUND": "Medya yapımı bulunamadı.",
  "error.reason.QUALITY_SCORE_REFRESH_BELONGS_ANOTHER_USER":
    "Puan yenilemesi başka bir kullanıcıya ait.",
  "error.reason.QUALITY_SCORE_REFRESH_QUEUE_FULL":
    "Puan yenileme kuyruğu dolu.",
  "error.reason.QUALITY_SCORE_REFRESH_USER_NO_LONGER_EXISTS":
    "Puan yenilemesinin kullanıcısı artık yok.",
  "error.reason.QUALITY_SEASON_NOT_FOUND": "Seçilen sezon bulunamadı.",
  "error.reason.QUALITY_SELECT_BETWEEN_1_1000_FILES_SEASONS_TITLES":
    "1 ile 1000 arasında dosya, sezon veya yapım seçin.",
  "error.reason.QUALITY_TITLE_NOT_FOUND": "Seçilen yapım bulunamadı.",
  "error.reason.RELEASE_TOKEN_EXPIRED":
    "Arama sonuçlarının süresi doldu. Yeniden arayın.",
  "error.reason.RELEASE_TOKEN_INVALID":
    "Sürüm seçimi doğrulanamadı. Yeniden arayın.",
  "error.reason.REQUEST_RULE_ENGINE_BUILD_FAILED":
    "İstek kuralları motoru oluşturulamadı.",
  "error.reason.REQUEST_RULE_FIELD_REQUIRED": "Gerekli bir alan boş.",
  "error.reason.REQUEST_RULE_LEASE_OUT_OF_RANGE":
    "Bir kira süresi 1 ile 3650 gün (on yıl) arasında ya da süresiz olmalıdır.",
  "error.reason.REQUEST_RULE_LIBRARY_FACET_MISMATCH":
    "Kitaplığın medya türü istenen medya türüyle eşleşmiyor.",
  "error.reason.REQUEST_RULE_LIBRARY_NOT_FOUND": "Kitaplık bulunamadı.",
  "error.reason.REQUEST_RULE_DECISION_READ_FORBIDDEN":
    "Bu isteğin kararını okuyamazsınız.",
  "error.reason.REQUEST_RULE_MEDIA_REQUESTS_INVALID":
    "Medya istekleri SMG dış tanımlayıcıları içermelidir.",
  "error.reason.REQUEST_RULE_MEDIA_REQUEST_ID_REQUIRED":
    "Medya isteği kimliği gerekli.",
  "error.reason.REQUEST_RULE_MEDIA_REQUEST_NOT_FOUND":
    "Medya isteği bulunamadı.",
  "error.reason.REQUEST_RULE_PERSON_TARGETING_PERMISSION_REQUIRED":
    "Bu kural belirli kişilerle ilgili bilgileri okuyor, bu yüzden kaydetmek izinleri yönetme izni gerektirir. Bir yöneticiden kaydetmesini isteyin ya da kuralı bu bilgiler olmadan yeniden yazın.",
  "error.reason.REQUEST_RULE_TAG_LIMIT_EXCEEDED":
    "Bir istek en fazla 16 etiket taşıyabilir.",
  "error.reason.REQUEST_RULE_RULE_EVALUATION_FAILED":
    "Kural değerlendirmesi başarısız oldu.",
  "error.reason.REQUEST_RULE_COMPILE_FAILED": "Kural derlenemedi.",
  "error.reason.REQUEST_RULE_RULE_VALIDATION_FAILED":
    "Kural doğrulaması başarısız oldu.",
  "error.reason.REQUEST_RULE_SAMPLE_LIBRARY_NOT_FOUND":
    "Örnek kitaplık bulunamadı.",
  "error.reason.REQUEST_RULE_SAMPLE_REQUESTER_NOT_FOUND":
    "Örnek istekte bulunan bulunamadı.",
  "error.reason.REQUEST_RULE_SET_NOT_FOUND": "İstek kural kümesi bulunamadı.",
  "error.reason.REQUEST_RULE_TAG_TOO_LONG":
    "Bir etiket en fazla 64 karakter uzunluğunda olabilir.",
  "error.reason.REQUEST_RULE_TAG_CONTAINS_UNSUPPORTED_CHARACTER":
    "Bir etiket desteklenmeyen bir karakter içeriyor; harf, rakam, '.', '_', '-' veya boşluk kullanın.",
  "error.reason.REQUEST_RULE_TAG_REQUIRED": "Etiket boş olmamalıdır.",
  "error.reason.REQUEST_RULE_TAG_USES_RESERVED_PREFIX":
    "Bir etiket ayrılmış 'scryer:' önekiyle başlayamaz.",
  "error.reason.RULE_AUTOMATIC_RULE_PACK_UPDATES_REQUIRE_STABLE_PATCH_INSTALLED_MAJOR_MINOR":
    "Otomatik kural paketi güncellemeleri, kurulu ana/ara sürümde kararlı bir yama gerektirir.",
  "error.reason.RULE_BUNDLED_RULE_PACK_INSTALLATION_CONFLICTED_ANOTHER_CHANGE":
    "Birlikte gelen kural paketinin kurulumu başka bir değişiklikle çakıştı.",
  "error.reason.RULE_BUNDLED_TRASH_PACK_CONTAINS_NO_TEMPLATES":
    "Birlikte gelen TRaSH paketi hiç şablon içermiyor.",
  "error.reason.RULE_BUNDLED_TRASH_PACK_INVALID":
    "Geçersiz birlikte gelen TRaSH paketi.",
  "error.reason.RULE_BUNDLED_TRASH_PACK_UNSUPPORTED_IDENTITY_SCHEMA":
    "Birlikte gelen TRaSH paketinin kimliği veya şeması desteklenmiyor.",
  "error.reason.RULE_CANNOT_ADOPT_DUPLICATE_LEGACY_LOCALE_RULES":
    "Bu şablon için yinelenen eski yerel ayar kuralları sahiplenilemez.",
  "error.reason.RULE_COPYING_TRACKED_RULE_REQUIRES_DISABLING_SOURCE":
    "İzlenen bir kuralı kopyalamak kaynağının devre dışı bırakılmasını gerektirir.",
  "error.reason.RULE_COPY_DISABLES_SOURCE_REQUIRES_COPY_SOURCE_RULE_SET":
    "Özgün kuralı kapatmak için kopyalanacak bir kural gerekir.",
  "error.reason.RULE_ENABLED_TEMPLATES_INVALID":
    "Etkin şablonlar seçilen paketin benzersiz üyeleri olmalıdır.",
  "error.reason.RULE_EPISODE_CANNOT_SELECTED_WHEN_TESTING_MOVIE_RULE":
    "Bir film kuralı test edilirken bölüm seçilemez.",
  "error.reason.RULE_EPISODE_DOES_NOT_BELONG_TITLE":
    "Bölüm bu yapıma ait değil.",
  "error.reason.RULE_EPISODE_NOT_FOUND": "Bölüm bulunamadı.",
  "error.reason.RULE_EPISODE_REQUIRED_WHEN_TESTING_SERIES_ANIME_RULE":
    "Bir dizi veya anime kuralı test edilirken bölüm gerekli.",
  "error.reason.RULE_FAILED_BUILD_RULES_ENGINE": "Kural motoru oluşturulamadı.",
  "error.reason.RULE_INDEXER_LANGUAGES_TOO_LARGE_SCORING_PREVIEW":
    "İndeksleyici dilleri bir puanlama önizlemesi için çok büyük.",
  "error.reason.RULE_INPUT_RETIRED":
    "Kural kullanımdan kaldırılmış bir giriş alanı kullanıyor.",
  "error.reason.RULE_MANAGED_CONVENIENCE_SETTING":
    "Bu kural bir kolaylık ayarı tarafından yönetiliyor. Kuralı doğrudan düzenlemek yerine ayarı değiştirin.",
  "error.reason.RULE_MANAGED_LOCALE_FILTER_FORBIDDEN":
    "Yönetilen TRaSH Guides yerel ayar paketleri önceden tanımlı yerel ayar ilkelerini kullanır ve filtrelenemez.",
  "error.reason.RULE_MANAGED_TRACKED_RULES_INVALID":
    "Yönetilen veya izlenen kurallar düzenlenmeden önce kopyalanmalıdır.",
  "error.reason.RULE_MEDIA_FILE_DOES_NOT_COVER_EPISODE":
    "Medya dosyası bu bölümü kapsamıyor.",
  "error.reason.RULE_MEDIA_FILE_NOT_FOUND":
    "Bu medya dosyası yapımda bulunamadı.",
  "error.reason.RULE_ONLY_ONE_ENABLED_RULE_MAY_USE_EXCLUSIVE_GROUP":
    "Özel bir grubu yalnızca bir etkin kural kullanabilir.",
  "error.reason.RULE_PACK_ALREADY_INSTALLED": "Bu kural paketi zaten kurulu.",
  "error.reason.RULE_PACK_FACET_INVALID":
    "Kural paketinin medya türü geçersiz.",
  "error.reason.RULE_PACK_INSTALLATION_CONFLICTED_ANOTHER_CHANGE":
    "Kural paketi kurulumu başka bir değişiklikle çakıştı.",
  "error.reason.RULE_PACK_PRIORITY_TEMPLATE_ID_DUPLICATED":
    "Yinelenen kural paketi öncelik şablonu kimliği.",
  "error.reason.RULE_PACK_SETTINGS_REFERENCE_UNKNOWN_REMOVED_TEMPLATE":
    "Kural paketi ayarları bilinmeyen veya kaldırılmış bir şablona başvuruyor.",
  "error.reason.RULE_PACK_TEMPLATE_ID_DUPLICATED":
    "Yinelenen kural paketi şablon kimliği.",
  "error.reason.RULE_PACK_UPDATE_INVALID":
    "Kural paketi güncellemesi daha yeni bir sürüm olmalıdır.",
  "error.reason.RULE_PACK_UP_TO_DATE": "Kural paketi zaten güncel.",
  "error.reason.RULE_PACK_VERSION_DIGEST_DID_NOT_MATCH_VERIFIED_CATALOG_RELEASE":
    "Kural paketi sürümü veya özeti doğrulanmış katalog sürümüyle eşleşmedi.",
  "error.reason.RULE_PREVIEW_CANNOT_EDIT_COPY_RULE_SAME_TIME":
    "Bir önizleme bir kuralı aynı anda hem düzenleyip hem kopyalayamaz.",
  "error.reason.RULE_PREVIEW_REQUIRES_EITHER_DRAFT_SAVED_RULE_SET":
    "Bir önizleme bir taslak ya da kayıtlı bir kural kümesi gerektirir.",
  "error.reason.RULE_PUBLISHED_INVALID":
    "Yayımlanma zamanı bir RFC 2822 veya RFC 3339 zaman damgası olmalıdır.",
  "error.reason.RULE_RELEASE_NAME_TOO_LARGE_SCORING_PREVIEW":
    "Sürüm adı bir puanlama önizlemesi için çok büyük.",
  "error.reason.RULE_RULES_PACK_CANNOT_COPIED":
    "Bu paketteki kurallar kopyalanamaz.",
  "error.reason.RULE_SET_FIELD_REQUIRED":
    "En az bir kural kümesi alanı verilmelidir.",
  "error.reason.RULE_SET_NOT_FOUND": "Kural kümesi bulunamadı.",
  "error.reason.RULE_SET_NOT_TRACKED_RULE_PACK":
    "Kural kümesi bir kural paketi tarafından izlenmiyor.",
  "error.reason.RULE_SIZE_BYTES_CANNOT_NEGATIVE":
    "Bayt cinsinden boyut negatif olamaz.",
  "error.reason.RULE_SOURCE_INVALID": "Kural kaynağı geçersiz.",
  "error.reason.RULE_SOURCE_USES_RETIRED_FIELDS":
    "Kural kaynağı kullanımdan kaldırılmış alanlar kullanıyor.",
  "error.reason.RULE_STORED_MEDIA_FILE_SCORED_OWN_SIZE_LISTING_FACTS":
    "Kayıtlı bir medya dosyası kendi boyutu ve listeleme bilgilerine göre puanlanır; boyut ve listeleme girdileri yalnızca bir sürüm adına uygulanır.",
  "error.reason.RULE_TAG_FILTER_ONLY_APPLIES_MANAGED_RULE_SETS":
    "Etiket filtresi yalnızca yönetilen kural kümelerine uygulanır.",
  "error.reason.RULE_TARGETS_PERSON":
    "İstek kuralları bir kişiyi hedefleyemez.",
  "error.reason.RULE_TESTING_SAVED_RULE_CANNOT_INCLUDE_DRAFT_EDIT_COPY_CONTEXT":
    "Kayıtlı bir kuralı test etmek taslak, düzenleme veya kopyalama bağlamı içeremez.",
  "error.reason.RULE_TEST_EITHER_RELEASE_NAME_STORED_MEDIA_FILE_NOT_BOTH":
    "Ya bir sürüm adını ya da kayıtlı bir medya dosyasını test edin, ikisini birden değil.",
  "error.reason.RULE_TITLE_EITHER_RELEASE_NAME_STORED_MEDIA_FILE_REQUIRED":
    "Yapım ve bir sürüm adı ya da kayıtlı bir medya dosyası gerekli.",
  "error.reason.RULE_TITLE_REQUIRED": "Bir yapım gerekli.",
  "error.reason.RULE_TRACKED_COMMUNITY_PACK":
    "Bu kural bir topluluk paketi tarafından izleniyor. Üyelik değişikliklerinin bütün kalması için ayarlarını izlenen paket üzerinden değiştirin ya da içeriğini özelleştirmek için kopyalayın.",
  "error.reason.RULE_TRACKED_RULE_PACK_AUTOMATIC_UPDATES_DISABLED":
    "İzlenen kural paketinin otomatik güncellemeleri devre dışı.",
  "error.reason.RULE_TRACKED_RULE_PACK_CHANGED":
    "İzlenen kural paketi değişti; yeniden yükleyip tekrar deneyin.",
  "error.reason.RULE_TRACKED_RULE_PACK_NOT_FOUND":
    "İzlenen kural paketi bulunamadı.",
  "error.reason.RULE_TRACKED_RULE_REQUIRED": "İzlenen bir kural eksik.",
  "error.reason.RULE_VALIDATION_ERROR": "Kural doğrulama hatası.",
  "error.reason.RULE_VALIDATION_FAILED": "Kural doğrulaması başarısız oldu.",
  "error.reason.RULE_VERSION_INVALID":
    "Sürüm geçerli bir anlamsal sürüm değil.",
  "error.reason.RULE_VOTES_CANNOT_NEGATIVE": "Oy sayısı negatif olamaz.",
  "error.reason.SCRIPTS_SCHEDULE_INVALID": "Betik zamanlaması geçersiz.",
  "error.reason.STANDBY_NOT_FOUND": "Bu kayıtlı aday artık yok.",
  "error.reason.STANDBY_NOT_AVAILABLE":
    "Bu kayıtlı aday artık kullanılamıyor. Listeyi yenileyip yeniden deneyin.",
  "error.reason.STANDBY_NOT_QUEUEABLE":
    "Kayıtlı sürüm kuyruğa eklenemedi. Yeniden denemek için kullanılabilir durumda kalıyor.",
  "error.reason.STANDBY_RELEASE_BLOCKLISTED":
    "Bu sürüm yapımın engellenenler listesinde. Kuyruğa eklemek için engellenenler listesinden kaldırın.",
  "error.reason.STANDBY_ALREADY_ACTIVE": "Bu sürüm zaten indirme kuyruğunda.",
  "error.reason.STANDBY_TITLE_BUSY":
    "Bu yapımda başka bir arama veya kuyruk işlemi çalışıyor. Bittiğinde yeniden deneyin.",
  "error.reason.SECURITY_ACCOUNT_NO_PASSWORD_SET":
    "Hesabın ayarlanmış bir parolası yok.",
  "error.reason.SECURITY_ACTOR_CAPABILITY_CLAIM_UNKNOWN":
    "Bilinmeyen aktör yetenek beyanı.",
  "error.reason.SECURITY_ADMIN_DISABLED_SCRYER_DISABLE_DEFAULT_ADMIN":
    "admin, SCRYER_DISABLE_DEFAULT_ADMIN ile devre dışı bırakılmış; varsayılan yöneticiyi kullanmadan önce bu ayarı kaldırıp yeniden başlatın.",
  "error.reason.SECURITY_ADMIN_PASSWORD_REQUIRED": "Yönetici parolası gerekli.",
  "error.reason.SECURITY_ADMIN_RESET_PASSWORD_REQUIRED":
    "SCRYER_ADMIN_PASSWORD_RESET, SCRYER_ADMIN_PASSWORD veya SCRYER_ADMIN_PASSWORD_FILE gerektirir.",
  "error.reason.SECURITY_ADMIN_USERNAME_REQUIRED":
    "Yönetici kullanıcı adı gerekli.",
  "error.reason.SECURITY_ALTERNATIVE_LOCAL_ADMIN_REQUIRED":
    "SCRYER_DISABLE_DEFAULT_ADMIN, kullanılabilir parolası olan başka bir etkin yerel tam yönetici gerektirir.",
  "error.reason.SECURITY_ANONYMOUS_RESERVED_AUTHLESS_AUDIT_ATTRIBUTION":
    "Anonim, kimlik doğrulamasız denetim kaydı atfı için ayrılmıştır.",
  "error.reason.SECURITY_AUTHENTICATION_SESSION_INVALIDATED":
    "Kimlik doğrulama oturumu geçersiz kılındı.",
  "error.reason.SECURITY_BACKUP_BUNDLE_ENCRYPTED_REQUIRES_PASSWORD":
    "Bu yedek paketi şifreli ve bir parola gerektiriyor.",
  "error.reason.SECURITY_BACKUP_BUNDLE_ENTRY_TYPE_UNSUPPORTED":
    "Bu yedek dosya ve klasör dışında bir şey içerdiği için geri yüklenemez.",
  "error.reason.SECURITY_BACKUP_BUNDLE_INVALID": "Yedek paketi geçersiz.",
  "error.reason.SECURITY_BACKUP_BUNDLE_NOT_FOUND": "Yedek paketi bulunamadı.",
  "error.reason.SECURITY_BACKUP_BUNDLE_SCRATCH_SPACE_LOW":
    "Bu yedeği geri yükleme için açmaya yetecek boş disk alanı yok.",
  "error.reason.SECURITY_BACKUP_BUNDLE_STILL_BEING_CREATED":
    "Yedek paketi hâlâ oluşturuluyor.",
  "error.reason.SECURITY_BACKUP_BUNDLE_TABLE_SET_DOES_NOT_MATCH_CURRENT_RESTORE_CATALOG":
    "Yedeğin tabloları Scryer'ın bu sürümünün geri yükleyebildikleriyle eşleşmiyor.",
  "error.reason.SECURITY_BACKUP_BUNDLE_TOO_MANY_ENTRIES":
    "Bu yedek bir Scryer yedeğinde olandan fazla girdi içerdiği için geri yüklenemez.",
  "error.reason.SECURITY_BACKUP_CHECKSUM_MANIFEST_INCOMPLETE":
    "Yedek sağlama toplamı bildirimi eksik.",
  "error.reason.SECURITY_BACKUP_CHECKSUM_MISMATCH":
    "Bir yedek sağlama toplamı eşleşmiyor.",
  "error.reason.SECURITY_BACKUP_CREATION_FAILED": "Yedek oluşturulamadı.",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_SUBJECT_UNKNOWN":
    "Bilinmeyen yedek indirme öznesi.",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_TOKEN_FILENAME_DOES_NOT_MATCH_REQUEST":
    "Yedek indirme belirtecinin dosya adı istekle eşleşmiyor.",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_TOKEN_INVALID":
    "Geçersiz yedek indirme belirteci.",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_TOKEN_KIND_INVALID":
    "Geçersiz yedek indirme belirteci türü.",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_TOKEN_SUBJECT_DOES_NOT_MATCH_ACTOR":
    "Yedek indirme belirtecinin öznesi aktörle eşleşmiyor.",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_TOKEN_SUBJECT_EMPTY":
    "Yedek indirme belirtecinin öznesi boş.",
  "error.reason.SECURITY_BACKUP_ENCRYPTION_METADATA_INVALID":
    "Yedek şifreleme üst verisi geçersiz.",
  "error.reason.SECURITY_BACKUP_EXPORT_REQUIRES_CONFIGURED_ENCRYPTION_MASTER_KEY":
    "Yedeği dışa aktarmak yapılandırılmış bir şifreleme ana anahtarı gerektirir.",
  "error.reason.SECURITY_BACKUP_EXPORT_REQUIRES_NON_EMPTY_PASSWORD":
    "Yedeği dışa aktarmak boş olmayan bir parola gerektirir.",
  "error.reason.SECURITY_BACKUP_FILENAME_INVALID": "Geçersiz yedek dosya adı.",
  "error.reason.SECURITY_BACKUP_FORMAT_VERSION_UNSUPPORTED":
    "Bu yedek biçimi sürümü desteklenmiyor.",
  "error.reason.SECURITY_BACKUP_MANIFEST_INVALID": "Yedek bildirimi geçersiz.",
  "error.reason.SECURITY_BACKUP_MANIFEST_MISSING": "Yedek bildirimi eksik.",
  "error.reason.SECURITY_BACKUP_METADATA_NOT_FOUND":
    "Yedek üst verisi bulunamadı.",
  "error.reason.SECURITY_BACKUP_PART_PATH_ESCAPES_BUNDLE_ROOT":
    "Yedek parçası yolu paket kökünün dışına çıkıyor.",
  "error.reason.SECURITY_BACKUP_PART_PATH_INVALID":
    "Yedek parçası yolu normal bir dosya olmalıdır.",
  "error.reason.SECURITY_BACKUP_PART_PATH_UNREADABLE":
    "Yedek parçası yolu okunamıyor.",
  "error.reason.SECURITY_BACKUP_PASSWORD_REQUIRED_FULL_BACKUPS":
    "Tam yedekler için yedek parolası gerekli.",
  "error.reason.SECURITY_BACKUP_SECRETS_PAYLOAD_INVALID":
    "Yedekteki gizli bilgiler içeriği geçersiz.",
  "error.reason.SECURITY_BACKUP_SECRETS_PAYLOAD_MISSING":
    "Yedekteki gizli bilgiler içeriği eksik.",
  "error.reason.SECURITY_BOOTSTRAP_ADMINISTRATOR_NO_USABLE_CREDENTIALS":
    "Başlangıç yöneticisinin kullanılabilir kimlik bilgisi yok.",
  "error.reason.SECURITY_BOOTSTRAP_ADMIN_PASSWORD_REQUIRED":
    "Yeni başlangıç yöneticisi SCRYER_ADMIN_PASSWORD veya SCRYER_ADMIN_PASSWORD_FILE gerektirir.",
  "error.reason.SECURITY_CANNOT_CHANGE_LOGIN_STATUS_CURRENT_USER":
    "Geçerli kullanıcının oturum açma durumu değiştirilemez.",
  "error.reason.SECURITY_CANNOT_CREATE_ADMIN_WHILE_SCRYER_DISABLE_DEFAULT_ADMIN_TRUE":
    "SCRYER_DISABLE_DEFAULT_ADMIN true iken admin oluşturulamaz.",
  "error.reason.SECURITY_CANNOT_DELETE_CURRENT_USER":
    "Geçerli kullanıcı silinemez.",
  "error.reason.SECURITY_CANNOT_DELETE_DEFAULT_ADMIN":
    "Varsayılan yönetici silinemez; bunun yerine oturum açmasını devre dışı bırakın.",
  "error.reason.SECURITY_CANNOT_DELETE_LAST_FULL_ADMINISTRATOR":
    "Son tam yönetici silinemez.",
  "error.reason.SECURITY_CANNOT_DEMOTE_LAST_FULL_ADMINISTRATOR":
    "Son tam yöneticinin yetkisi düşürülemez.",
  "error.reason.SECURITY_CANNOT_DISABLE_ADMIN_WITHOUT_ANOTHER_USABLE_ADMINISTRATOR":
    "Kullanılabilir başka bir yönetici olmadan admin devre dışı bırakılamaz.",
  "error.reason.SECURITY_CANNOT_DISABLE_LAST_USABLE_FULL_ADMINISTRATOR":
    "Son kullanılabilir tam yönetici devre dışı bırakılamaz.",
  "error.reason.SECURITY_CANNOT_PROVISION_SELECT_ADMIN_WHILE_SCRYER_DISABLE_DEFAULT_ADMIN_TRUE":
    "SCRYER_DISABLE_DEFAULT_ADMIN true iken admin hazırlanamaz veya seçilemez.",
  "error.reason.SECURITY_CANNOT_REMOVE_OWN_USER_MANAGEMENT_PERMISSION_MANAGEMENT_ACCESS":
    "Kendi kullanıcı yönetimi veya izin yönetimi erişiminizi kaldıramazsınız.",
  "error.reason.SECURITY_CANNOT_RESET_OWN_AUTHENTICATION_FACTORS":
    "Kendi kimlik doğrulama faktörlerinizi sıfırlayamazsınız.",
  "error.reason.SECURITY_CANNOT_RESOLVE_BACKUP_DOWNLOAD_SIGNING_KEY_ACTOR":
    "Bu kullanıcı için yedek indirme imzalama anahtarı çözümlenemiyor.",
  "error.reason.SECURITY_CANNOT_RESOLVE_RELEASE_CANDIDATE_SIGNING_KEY_ACTOR":
    "Bu kullanıcı için sürüm adayı imzalama anahtarı çözümlenemiyor.",
  "error.reason.SECURITY_CONNECTION_DISABLED":
    "Bu oturum açma bağlantısı devre dışı.",
  "error.reason.SECURITY_CONNECTION_NOT_CONFIGURED":
    "Bu oturum açma bağlantısı dış oturum açma için yapılandırılmamış.",
  "error.reason.SECURITY_COULD_NOT_ALLOCATE_SCRYER_USERNAME_EXTERNAL_ACCOUNT":
    "Dış hesap için bir Scryer kullanıcı adı ayrılamadı.",
  "error.reason.SECURITY_CREDENTIALS_INVALID": "Geçersiz kimlik bilgileri.",
  "error.reason.SECURITY_CREDENTIALS_UNAVAILABLE":
    "Kimlik bilgileri kullanılamıyor.",
  "error.reason.SECURITY_CURRENT_PASSWORD_INCORRECT": "Geçerli parola yanlış.",
  "error.reason.SECURITY_CURRENT_PASSWORD_INVALID": "Geçersiz mevcut parola.",
  "error.reason.SECURITY_CURRENT_PASSWORD_REQUIRED": "Geçerli parola gerekli.",
  "error.reason.SECURITY_CURRENT_PASSWORD_REQUIRED_REAUTHENTICATION":
    "Yeniden kimlik doğrulama için geçerli parola gerekli.",
  "error.reason.SECURITY_DISCOVERABLE_PASSKEY_CREDENTIAL_CHANGED_DURING_AUTHENTICATION":
    "Kimlik doğrulama sırasında keşfedilebilir geçiş anahtarı kimlik bilgisi değişti.",
  "error.reason.SECURITY_DISCOVERABLE_PASSKEY_CREDENTIAL_DOES_NOT_BELONG_RESOLVED_USER":
    "Keşfedilebilir geçiş anahtarı kimlik bilgisi çözümlenen kullanıcıya ait değil.",
  "error.reason.SECURITY_DISCOVERABLE_PASSKEY_CREDENTIAL_NOT_FOUND":
    "Keşfedilebilir geçiş anahtarı kimlik bilgisi bulunamadı.",
  "error.reason.SECURITY_EMBY_ACCOUNT_ALREADY_LINKED_INVITED":
    "Emby hesabı zaten bağlı veya davet edilmiş.",
  "error.reason.SECURITY_EMBY_CONNECTION_NO_VERIFIED_SERVER_IDENTITY":
    "Emby bağlantısının doğrulanmış sunucu kimliği yok.",
  "error.reason.SECURITY_EMBY_CONNECT_SIGN_DISABLED_CONNECTION":
    "Bu bağlantı için Emby Connect ile oturum açma devre dışı.",
  "error.reason.SECURITY_EMBY_INVITES_REQUIRE_SAVED_INTEGRATION_API_KEY":
    "Emby davetleri kayıtlı bir entegrasyon API anahtarı gerektirir.",
  "error.reason.SECURITY_EMBY_INVITES_REQUIRE_SELECTING_EMBY_USER_PICKER":
    "Emby davetleri seçiciden bir Emby kullanıcısı seçilmesini gerektirir.",
  "error.reason.SECURITY_EMBY_SIGN_FAILED":
    "Emby ile oturum açma başarısız oldu.",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_HEADER_TRUNCATED":
    "Şifreli yedek başlığı kesik.",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_METADATA_HEADER_TRUNCATED":
    "Şifreli yedek üst veri başlığı kesik.",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_METADATA_TRUNCATED":
    "Şifreli yedek üst verisi kesik.",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_PAYLOAD_LENGTH_INVALID":
    "Şifreli yedek içeriğinin uzunluğu geçersiz.",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_PAYLOAD_LENGTH_TRUNCATED":
    "Şifreli yedek içeriğinin uzunluk alanı kesik.",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_PAYLOAD_TRUNCATED_INVALID":
    "Şifreli yedek içeriği kesik veya geçersiz.",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_VERSION_UNSUPPORTED":
    "Bu şifreli yedek sürümü desteklenmiyor.",
  "error.reason.SECURITY_EXTERNALLY_MANAGED_USERS_CANNOT_SET_SCRYER_PASSWORD":
    "Dışarıdan yönetilen kullanıcılar Scryer parolası ayarlayamaz.",
  "error.reason.SECURITY_EXTERNAL_ACCOUNT_DISABLED": "Dış hesap devre dışı.",
  "error.reason.SECURITY_EXTERNAL_ACCOUNT_DISABLED_INVALID":
    "Dış hesap devre dışı ve bir yönetici tarafından onarılmalı.",
  "error.reason.SECURITY_EXTERNAL_ACCOUNT_NOT_FOUND": "Dış hesap bulunamadı.",
  "error.reason.SECURITY_EXTERNAL_ACCOUNT_NOT_INVITED":
    "Dış hesap davet edilmemiş.",
  "error.reason.SECURITY_FAILED_COMPUTE_NEXT_BACKUP_DAY":
    "Sonraki yedekleme günü hesaplanamadı.",
  "error.reason.SECURITY_FAILED_DECRYPT_BACKUP_BUNDLE":
    "Yedek paketinin şifresi çözülemedi: yanlış parola veya bozuk veri.",
  "error.reason.SECURITY_FAILED_DERIVE_BACKUP_ENCRYPTION_KEY_PASSWORD":
    "Paroladan yedek şifreleme anahtarı türetilemedi.",
  "error.reason.SECURITY_FAILED_FINISH_DISCOVERABLE_PASSKEY_AUTHENTICATION":
    "Keşfedilebilir geçiş anahtarıyla kimlik doğrulama tamamlanamadı.",
  "error.reason.SECURITY_FAILED_FINISH_PASSKEY_AUTHENTICATION":
    "Geçiş anahtarıyla kimlik doğrulama tamamlanamadı.",
  "error.reason.SECURITY_FAILED_FINISH_PASSKEY_REGISTRATION":
    "Geçiş anahtarı kaydı tamamlanamadı.",
  "error.reason.SECURITY_FAILED_IDENTIFY_DISCOVERABLE_PASSKEY_AUTHENTICATION":
    "Keşfedilebilir geçiş anahtarıyla kimlik doğrulama tanımlanamadı.",
  "error.reason.SECURITY_FAILED_RESOLVE_CONFIGURED_LOCAL_BACKUP_TIME":
    "Yapılandırılmış yerel yedekleme saati çözümlenemedi.",
  "error.reason.SECURITY_FAILED_START_DISCOVERABLE_PASSKEY_AUTHENTICATION":
    "Keşfedilebilir geçiş anahtarıyla kimlik doğrulama başlatılamadı.",
  "error.reason.SECURITY_FAILED_START_PASSKEY_AUTHENTICATION":
    "Geçiş anahtarıyla kimlik doğrulama başlatılamadı.",
  "error.reason.SECURITY_FAILED_START_PASSKEY_REGISTRATION":
    "Geçiş anahtarı kaydı başlatılamadı.",
  "error.reason.SECURITY_JELLYFIN_ACCOUNT_ALREADY_LINKED_INVITED":
    "Jellyfin hesabı zaten bağlı veya davet edilmiş.",
  "error.reason.SECURITY_JELLYFIN_CONNECTION_AUTHORIZATION_CHANGED":
    "Jellyfin bağlantı yetkisi değişti.",
  "error.reason.SECURITY_JELLYFIN_CONNECTION_UNAVAILABLE":
    "Jellyfin bağlantısı kullanılamıyor.",
  "error.reason.SECURITY_JELLYFIN_CREDENTIALS_INVALID":
    "Geçersiz Jellyfin kimlik bilgileri.",
  "error.reason.SECURITY_JELLYFIN_INVITES_REQUIRE_SELECTING_JELLYFIN_USER_PICKER":
    "Jellyfin davetleri seçiciden bir Jellyfin kullanıcısı seçilmesini gerektirir.",
  "error.reason.SECURITY_JELLYFIN_INVITE_API_KEY_REQUIRED":
    "Scryer'ın değişmez kullanıcı kimliğini çözümleyebilmesi için Jellyfin davetleri kayıtlı bir Jellyfin API anahtarı gerektirir.",
  "error.reason.SECURITY_JELLYFIN_LINK_AUTHORIZATION_CHANGED":
    "Jellyfin bağlantı yetkisi değişti.",
  "error.reason.SECURITY_JELLYFIN_USER_ID_INVALID":
    "Jellyfin kullanıcı kimliği geçersiz.",
  "error.reason.SECURITY_JELLYFIN_USER_VERIFICATION_FAILED":
    "Jellyfin kullanıcı doğrulaması başarısız oldu.",
  "error.reason.SECURITY_LAST_EXTERNAL_LOGIN_REMOVAL_FORBIDDEN":
    "Yerel bir parola veya geçiş anahtarı olmadan son dış oturum açma bağlantısı kaldırılamaz.",
  "error.reason.SECURITY_LOGIN_VERIFICATION_CHALLENGE_ALREADY_USED":
    "Oturum açma doğrulama sınaması zaten kullanıldı.",
  "error.reason.SECURITY_LOGIN_VERIFICATION_CHALLENGE_EXPIRED":
    "Oturum açma doğrulama sınamasının süresi doldu.",
  "error.reason.SECURITY_LOGIN_VERIFICATION_CHALLENGE_INVALIDATED":
    "Oturum açma doğrulama sınaması geçersiz kılındı.",
  "error.reason.SECURITY_LOGIN_VERIFICATION_CHALLENGE_UNAVAILABLE":
    "Oturum açma doğrulama sınaması kullanılamıyor.",
  "error.reason.SECURITY_LOGIN_VERIFICATION_USER_UNAVAILABLE":
    "Oturum açma doğrulaması kullanıcısı kullanılamıyor.",
  "error.reason.SECURITY_MALFORMED_BACKUP_DOWNLOAD_TOKEN":
    "Hatalı biçimlendirilmiş yedek indirme belirteci.",
  "error.reason.SECURITY_MALFORMED_TOKEN": "Hatalı biçimlendirilmiş belirteç.",
  "error.reason.SECURITY_MANUAL_BACKUP_ALREADY_RUNNING":
    "Elle bir yedekleme zaten çalışıyor.",
  "error.reason.SECURITY_NEW_PASSWORD_MUST_DIFFER_TEMPORARY_PASSWORD":
    "Yeni parola geçici paroladan farklı olmalıdır.",
  "error.reason.SECURITY_NOT_ENABLED":
    "Bu oturum açma sağlayıcısı bu kullanım için etkin değil.",
  "error.reason.SECURITY_OAUTH_CLIENT_UNAVAILABLE":
    "OAuth istemcisi kullanılamıyor.",
  "error.reason.SECURITY_OAUTH_GRANT_UNAVAILABLE":
    "OAuth izni Jellyfin bağlama için uygun değil.",
  "error.reason.SECURITY_OAUTH_TOKENS_CANNOT_CARRY_ACTOR_CAPABILITIES":
    "OAuth belirteçleri aktör yetenekleri taşıyamaz.",
  "error.reason.SECURITY_OAUTH_TOKENS_CANNOT_CARRY_APP_PERMISSIONS":
    "OAuth belirteçleri uygulama izinleri taşıyamaz.",
  "error.reason.SECURITY_OAUTH_TOKEN_CLAIMS_INVALID":
    "Geçersiz OAuth belirteci beyanları.",
  "error.reason.SECURITY_PASSKEY_AUTHENTICATION_NOT_CONFIGURED":
    "Geçiş anahtarıyla kimlik doğrulama yapılandırılmamış.",
  "error.reason.SECURITY_PASSKEY_AUTHENTICATION_RESPONSE_PAYLOAD_INVALID":
    "Geçersiz geçiş anahtarı kimlik doğrulama yanıtı içeriği.",
  "error.reason.SECURITY_PASSKEY_AUTHENTICATION_UNAVAILABLE_WHILE_FORM_LOGIN_DISABLED":
    "Form ile oturum açma devre dışıyken geçiş anahtarıyla kimlik doğrulama kullanılamaz.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_DOES_NOT_BELONG_CURRENT_USER":
    "Geçiş anahtarı sınaması geçerli kullanıcıya ait değil.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_DOES_NOT_BELONG_LOGIN_VERIFICATION":
    "Geçiş anahtarı sınaması bu oturum açma doğrulamasına ait değil.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_EXPIRED":
    "Geçiş anahtarı sınamasının süresi doldu.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_NOT_ACTOR_BOUND":
    "Geçiş anahtarı sınaması bir aktöre bağlı değil.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_NOT_AUTHENTICATION_CEREMONY":
    "Geçiş anahtarı sınaması bir kimlik doğrulama işlemi değil.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_NOT_FOUND":
    "Geçiş anahtarı sınaması bulunamadı.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_NOT_REGISTRATION_CEREMONY":
    "Geçiş anahtarı sınaması bir kayıt işlemi değil.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_SESSION_INVALIDATED":
    "Geçiş anahtarı sınaması oturumu geçersiz kılındı.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_STORED_AUTHENTICATION_CEREMONY":
    "Geçiş anahtarı sınaması bir kimlik doğrulama işlemi kaydetti.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_STORED_REGISTRATION_CEREMONY":
    "Geçiş anahtarı sınaması bir kayıt işlemi kaydetti.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_UNEXPECTED_AUTHENTICATION_PURPOSE":
    "Geçiş anahtarı sınamasının kimlik doğrulama amacı beklenmedik.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_UNEXPECTED_REGISTRATION_PURPOSE":
    "Geçiş anahtarı sınamasının kayıt amacı beklenmedik.",
  "error.reason.SECURITY_PASSKEY_CREDENTIAL_CHANGED_DURING_AUTHENTICATION":
    "Kimlik doğrulama sırasında geçiş anahtarı kimlik bilgisi değişti.",
  "error.reason.SECURITY_PASSKEY_CREDENTIAL_DOES_NOT_BELONG_CHALLENGE_USER":
    "Geçiş anahtarı kimlik bilgisi sınamanın kullanıcısına ait değil.",
  "error.reason.SECURITY_PASSKEY_CREDENTIAL_DOES_NOT_BELONG_LOGIN_VERIFICATION":
    "Geçiş anahtarı kimlik bilgisi bu oturum açma doğrulamasına ait değil.",
  "error.reason.SECURITY_PASSKEY_CREDENTIAL_ID_ALREADY_REGISTERED":
    "Bu kimlik bilgisi kimliğine sahip bir geçiş anahtarı zaten kayıtlı.",
  "error.reason.SECURITY_PASSKEY_CREDENTIAL_NOT_FOUND":
    "Geçiş anahtarı kimlik bilgisi bulunamadı.",
  "error.reason.SECURITY_PASSKEY_FACTOR_UNAVAILABLE":
    "Geçiş anahtarı faktörü artık kullanılamıyor.",
  "error.reason.SECURITY_PASSKEY_REAUTHENTICATION_CHALLENGE_BELONGS_ANOTHER_USER":
    "Geçiş anahtarıyla yeniden kimlik doğrulama sınaması başka bir kullanıcıya ait.",
  "error.reason.SECURITY_PASSKEY_REAUTHENTICATION_UNAVAILABLE_ACCOUNT":
    "Bu hesap için geçiş anahtarıyla yeniden kimlik doğrulama kullanılamıyor.",
  "error.reason.SECURITY_PASSKEY_REGISTRATION_RESPONSE_PAYLOAD_INVALID":
    "Geçersiz geçiş anahtarı kayıt yanıtı içeriği.",
  "error.reason.SECURITY_PASSWORD_CHANGE_ENROLLMENT_TOKEN_CLAIMS_INVALID":
    "Geçersiz parola değiştirme kayıt belirteci beyanları.",
  "error.reason.SECURITY_PASSWORD_HASH_VERSION_UNSUPPORTED":
    "Desteklenmeyen parola karması sürümü.",
  "error.reason.SECURITY_PASSWORD_OUT_OF_RANGE":
    "Parola en az {{minLength}} karakter olmalıdır.",
  "error.passwordLengthRequirement":
    "Parola yapılandırılmış uzunluk gereksinimini karşılamıyor.",
  "error.reason.SECURITY_PASSWORD_REAUTHENTICATION_UNAVAILABLE_ACCOUNT":
    "Bu hesap için parolayla yeniden kimlik doğrulama kullanılamıyor.",
  "error.reason.SECURITY_PASSWORD_REQUIRED": "Parola gerekli.",
  "error.reason.SECURITY_PLEX_ACCOUNT_ALREADY_LINKED_INVITED":
    "Plex hesabı zaten bağlı veya davet edilmiş.",
  "error.reason.SECURITY_PLEX_INVITES_REQUIRE_SELECTING_PLEX_USER_PICKER":
    "Plex davetleri seçiciden bir Plex kullanıcısı seçilmesini gerektirir.",
  "error.reason.SECURITY_PLEX_INVITE_TOKEN_REQUIRED":
    "Scryer'ın değişmez kullanıcı kimliğini çözümleyebilmesi için Plex davetleri kayıtlı bir Plex belirteci gerektirir.",
  "error.reason.SECURITY_PLEX_SERVER_DISCOVERY_REQUIRED_BEFORE_USING_PLEX_AUTH":
    "Plex'i kimlik doğrulama için kullanmadan önce Plex sunucu keşfi gerekli.",
  "error.reason.SECURITY_PREPARED_BACKUP_DIRECTORY_CONTAINS_UNSUPPORTED_ENTRY":
    "Hazırlanan yedek dizini desteklenmeyen bir girdi içeriyor.",
  "error.reason.SECURITY_RECOVERY_ADMIN_LOGIN_MANAGED_ENVIRONMENT":
    "recovery-admin oturum açması ortam tarafından yönetiliyor.",
  "error.reason.SECURITY_RECOVERY_ADMIN_USER_EXTERNALLY_MANAGED_CANNOT_REPAIRED_LOCAL_LOGIN":
    "Kurtarma yöneticisi kullanıcısı dışarıdan yönetiliyor ve yerel oturum açma için onarılamaz.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_EXPIRED":
    "Sürüm adayının süresi doldu; yeniden arayın.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_EMPTY_EPISODE_SET_SCOPE":
    "Sürüm adayı belirtecinin bölüm kümesi kapsamı boş.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_KIND_INVALID":
    "Geçersiz sürüm adayı belirteci türü.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_MISSING_COLLECTION_SCOPE_ID":
    "Sürüm adayı belirtecinde koleksiyon kapsamı kimliği eksik.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_MISSING_EPISODE_SCOPE_ID":
    "Sürüm adayı belirtecinde bölüm kapsamı kimliği eksik.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_MISSING_EPISODE_SET_SCOPE_ID":
    "Sürüm adayı belirtecinde bölüm kümesi kapsamı kimliği eksik.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_MISSING_SERIES_MOVIE_SCOPE_ID":
    "Sürüm adayı belirtecinde dizi filmi kapsamı kimliği eksik.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_REQUIRES_SOURCE_HINT":
    "Sürüm adayı belirteci bir kaynak ipucu gerektirir.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_REQUIRES_SOURCE_TITLE":
    "Sürüm adayı belirteci bir kaynak başlığı gerektirir.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_SCOPE_DOES_NOT_MATCH_REQUEST":
    "Sürüm adayı belirtecinin kapsamı istekle eşleşmiyor.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_SUBJECT_DOES_NOT_MATCH_ACTOR":
    "Sürüm adayı belirtecinin öznesi aktörle eşleşmiyor.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_TITLE_DOES_NOT_MATCH_REQUEST":
    "Sürüm adayı belirtecinin yapımı istekle eşleşmiyor.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_UNKNOWN_SCOPE":
    "Sürüm adayı belirtecinin kapsamı bilinmiyor.",
  "error.reason.SECURITY_RELEASE_REPORTS_SEEDERS_BELOW_MINIMUM_INDEXER":
    "Sürümün bildirdiği gönderen sayısı bu indeksleyicinin en düşük değerinin altında.",
  "error.reason.SECURITY_REQUESTED_LOGIN_VERIFICATION_FACTOR_UNAVAILABLE":
    "İstenen oturum açma doğrulama faktörü kullanılamıyor.",
  "error.reason.SECURITY_RESERVED_INSTANCE_RECOVERY":
    "recovery-admin kullanıcı adı kurulum kurtarması için ayrılmıştır.",
  "error.reason.SECURITY_RESTRICTED_AUTHENTICATION_TOKENS_CANNOT_CARRY_ACTOR_CAPABILITIES":
    "Kısıtlı kimlik doğrulama belirteçleri aktör yetenekleri taşıyamaz.",
  "error.reason.SECURITY_SCRYER_ADMIN_USERNAME_CONFLICTS_EXISTING_USERNAME":
    "SCRYER_ADMIN_USERNAME mevcut bir kullanıcı adıyla çakışıyor; kayıtlı yazılışını aynen kullanın.",
  "error.reason.SECURITY_SCRYER_ADMIN_USERNAME_MUST_NAME_NON_RESERVED_LOCAL_ADMINISTRATOR":
    "SCRYER_ADMIN_USERNAME ayrılmamış bir yerel yöneticiyi göstermelidir.",
  "error.reason.SECURITY_SELECTED_BOOTSTRAP_ACCOUNT_MUST_ALREADY_ENABLED_LOCAL_FULL_ADMINISTRATOR":
    "Seçilen başlangıç hesabı zaten etkin bir yerel tam yönetici olmalıdır; kilitlenmeler için kurtarmayı kullanın.",
  "error.reason.SECURITY_SELECTED_EMBY_USER_NOT_FOUND_CONFIGURED_SERVER":
    "Seçilen Emby kullanıcısı yapılandırılmış sunucuda bulunamadı.",
  "error.reason.SECURITY_SELECTED_JELLYFIN_USER_NOT_FOUND_CONFIGURED_SERVER":
    "Seçilen Jellyfin kullanıcısı yapılandırılmış sunucuda bulunamadı.",
  "error.reason.SECURITY_SELECTED_PLEX_USER_NOT_FOUND_CONFIGURED_ACCOUNT":
    "Seçilen Plex kullanıcısı yapılandırılmış hesapta bulunamadı.",
  "error.reason.SECURITY_SESSION_DURATION_OUT_OF_RANGE":
    "Oturum süresi 1 ile 365 gün arasında olmalıdır.",
  "error.reason.SECURITY_TOKEN_INVALID": "Geçersiz belirteç.",
  "error.reason.SECURITY_TOKEN_SUBJECT_NO_LONGER_EXISTS":
    "Belirtecin öznesi artık yok.",
  "error.reason.SECURITY_TOKEN_SUBJECT_UNKNOWN": "Bilinmeyen belirteç öznesi.",
  "error.reason.SECURITY_TOTP_ALREADY_ENABLED": "TOTP zaten etkin.",
  "error.reason.SECURITY_TOTP_CHALLENGE_NOT_FOUND":
    "TOTP sınamasının süresi doldu veya sınama yok. Yeniden oturum açın.",
  "error.reason.SECURITY_TOTP_ENROLLMENT_CHALLENGE_EXPIRED":
    "TOTP kayıt sınamasının süresi doldu.",
  "error.reason.SECURITY_USERNAME_REQUIRED": "Kullanıcı adı gerekli.",
  "error.reason.SECURITY_USER_ALREADY_EXISTS": "Bu kullanıcı zaten var.",
  "error.reason.SECURITY_USER_NOT_FOUND": "Kullanıcı bulunamadı.",
  "error.reason.SECURITY_USE_CHANGE_OWN_PASSWORD_UPDATE_OWN_PASSWORD":
    "Kendi parolanızı kullanıcı yönetiminden değil, profilinizden değiştirin.",
  "error.reason.SECURITY_V2_PASSWORD_HASH_INVALID":
    "Geçersiz v2 parola karması.",
  "error.reason.SECURITY_VERIFIED_EXTERNAL_IDENTITY_CONNECTION_DID_NOT_MATCH_REQUESTED_CONNECTION":
    "Doğrulanmış dış kimlik bağlantısı istenen bağlantıyla eşleşmedi.",
  "error.reason.SECURITY_VERIFIED_EXTERNAL_IDENTITY_PROVIDER_DID_NOT_MATCH_REQUESTED_PROVIDER":
    "Doğrulanmış dış kimlik sağlayıcısı istenen sağlayıcıyla eşleşmedi.",
  "error.reason.SERVICES_ACTION_PERMISSION_DENIED":
    "Bu eylemi gerçekleştirme izniniz yok.",
  "error.reason.SERVICES_COMPLETED_DOWNLOAD_NOT_FOUND":
    "Tamamlanan indirme bulunamadı.",
  "error.reason.SERVICES_DOWNLOAD_CLIENT_ASSIGNED_PROXY_WHICH_DISABLED":
    "İndirme istemcisine devre dışı bir proksi atanmış.",
  "error.reason.SERVICES_DOWNLOAD_CLIENT_ITEM_ID_REQUIRED":
    "İndirme istemcisi öğe kimliği gerekli.",
  "error.reason.SERVICES_DOWNLOAD_CLIENT_REFERENCES_PROXY_CONFIGURATION_WHICH_NOT_FOUND":
    "Bu indirme istemcisi artık var olmayan bir proksi kullanıyor. Bunun için başka bir proksi seçin.",
  "error.reason.SERVICES_LIBRARY_ACCESS_DENIED": "Bu kitaplığa erişiminiz yok.",
  "error.reason.SERVICES_MAINTENANCE_OPERATION_PROGRESS":
    "Bakım işlemi sürüyor.",
  "error.reason.SERVICES_MOVIE_METADATA_RESPONSE_MISSING_TITLE_NOT_FOUND":
    "SMG bu film için üst veri döndürmedi.",
  "error.reason.SERVICES_TITLE_IDENTITY_REQUIRED": "Bir yapım kimliği gerekli.",
  "error.reason.SERVICES_TITLE_IDS_OUT_OF_RANGE":
    "Yapım kimlikleri pozitif olmalıdır.",
  "error.reason.SETTINGS_ACQUISITION_POLL_INTERVAL_OUT_OF_RANGE":
    "Edinim yoklama aralığı en az 1 saniye olmalıdır.",
  "error.reason.SETTINGS_ACQUISITION_THRESHOLDS_CANNOT_NEGATIVE":
    "Edinim eşikleri negatif olamaz.",
  "error.reason.SETTINGS_ACQUISITION_WALK_INTERVAL_OUT_OF_RANGE":
    "Edinim tarama aralığı en az 1 saniye olmalıdır.",
  "error.reason.SETTINGS_ANIME_SPECIFIC_SETTINGS_REQUIRE_ANIME_LIBRARY":
    "Animeye özgü ayarlar bir anime kitaplığı gerektirir.",
  "error.reason.SETTINGS_ANIME_SPECIFIC_SETTINGS_REQUIRE_SCOPE_ANIME":
    "Animeye özgü ayarlar anime kapsamı gerektirir.",
  "error.reason.SETTINGS_AUDIO_LANGUAGE_UNKNOWN":
    "Bu ses dili Scryer'ın tanıdığı bir dil değil.",
  "error.reason.SETTINGS_AUTOMATIC_BACKUPS_REQUIRE_BACKUP_KEY":
    "Otomatik yedekler bir yedek anahtarı gerektirir.",
  "error.reason.SETTINGS_AUTOMATIC_BACKUP_KEY_CANNOT_CLEARED_WHILE_AUTOMATIC_BACKUPS_DISABLED":
    "Otomatik yedekler açıkken otomatik yedek anahtarı temizlenemez. Önce otomatik yedekleri kapatın.",
  "error.reason.SETTINGS_AUTOMATIC_BACKUP_KEY_CANNOT_REPLACED_CLEARED_SAME_REQUEST":
    "Otomatik yedek anahtarı aynı istekte hem değiştirilip hem temizlenemez.",
  "error.reason.SETTINGS_AUTOMATIC_BACKUP_KEY_OUT_OF_RANGE":
    "Otomatik yedek anahtarı boşluk dışında en az 8 karakter olmalıdır.",
  "error.reason.SETTINGS_BACKUP_PATH_INVALID":
    "Yedek yolu bir dizin olmalıdır.",
  "error.reason.SETTINGS_BACKUP_PATH_NOT_WRITABLE": "Yedek yoluna yazılamıyor.",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_GLOBAL_DEFAULT":
    "Genel varsayılan olduğu için bu kalite profili kaldırılamaz.",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_LIBRARY_ALLOWS_REQUESTS":
    "Bir kitaplık istekler için buna izin verdiğinden bu kalite profili kaldırılamaz.",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_LIBRARY_REFERENCES":
    "Bir kitaplık kullandığı için bu kalite profili kaldırılamaz.",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_NOT_CONFIGURED":
    "Bir medya türü için yapılandırılmış profil olduğundan bu kalite profili kaldırılamaz.",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_PENDING_MEDIA_REQUEST_S_REFERENCE":
    "Bekleyen medya istekleri kullandığı için bu kalite profili kaldırılamaz.",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_TITLE_S_REFERENCE":
    "Yapımlar kullandığı için bu kalite profili kaldırılamaz.",
  "error.reason.SETTINGS_CANNOT_SAVE_RESET_TRUSTED_PROXIES_TOGETHER":
    "Güvenilen proksiler aynı anda hem kaydedilip hem sıfırlanamaz.",
  "error.reason.SETTINGS_CATALOG_VIEW_COLUMNS_INVALID":
    "Katalog görünümü sütunları kayıtlı cihaz sınıfı ve medya türüyle eşleşmelidir.",
  "error.reason.SETTINGS_CERTIFICATE_BUNDLE_EMPTY":
    "Güvenilen sertifika paketi okunabilir bir X.509 sertifikası içermiyordu.",
  "error.reason.SETTINGS_CHANGE_DEFAULT_ADMIN_PASSWORD_BEFORE_ENABLING_FORM_LOGIN":
    "Form ile oturum açmayı etkinleştirmeden önce varsayılan yönetici parolasını değiştirin.",
  "error.reason.SETTINGS_CONFIGURE_ENABLED_FULL_ADMINISTRATOR_LOGIN_BEFORE_ENABLING_FORM_LOGIN":
    "Form ile oturum açmayı etkinleştirmeden önce etkin bir tam yönetici oturum açma hesabı yapılandırın.",
  "error.reason.SETTINGS_CONVERGENCE_PER_CYCLE_SCOPE_CEILING_OUT_OF_RANGE":
    "Yakınsama döngü başına kapsam tavanı en az 1 olmalıdır.",
  "error.reason.SETTINGS_DEFAULT_LIBRARY_NOT_FOUND":
    "Bu medya türünün varsayılan kitaplığı yok.",
  "error.reason.SETTINGS_DEFAULT_MOVIE_AVAILABILITY_INVALID":
    "Varsayılan film kullanılabilirliği announced, in_cinemas veya released değerlerinden biri olmalıdır.",
  "error.reason.SETTINGS_DELAY_PROFILE_ID_REQUIRED":
    "Gecikme profili kimliği gerekli.",
  "error.reason.SETTINGS_DELAY_PROFILE_NAMES_UNKNOWN_LIBRARY":
    "Bir gecikme profili bilinmeyen bir kitaplığı belirtiyor.",
  "error.reason.SETTINGS_DELAY_PROFILE_NOT_FOUND":
    "Gecikme profili bulunamadı.",
  "error.reason.SETTINGS_DOWNLOAD_CLIENT_ROUTING_ENTRY_REQUIRES_CLIENT_ID":
    "Her indirme istemcisi yönlendirme girdisi bir indirme istemcisini belirtmelidir.",
  "error.reason.SETTINGS_EACH_TRUSTED_CERTIFICATE_ENTRY_INVALID":
    "Her güvenilen sertifika girdisi tam olarak bir X.509 sertifikası içermelidir.",
  "error.reason.SETTINGS_FAILED_CREATE_BACKUP_DIRECTORY":
    "Yedek dizini oluşturulamadı.",
  "error.reason.SETTINGS_FAILED_PARSE_TRAILING_PEM_CONTENT_TRUSTED_CERTIFICATE":
    "Güvenilen sertifikanın sondaki PEM içeriği ayrıştırılamadı.",
  "error.reason.SETTINGS_FAILED_PARSE_TRUSTED_CERTIFICATE_PEM_BLOCK":
    "Güvenilen sertifika PEM bloğu ayrıştırılamadı.",
  "error.reason.SETTINGS_FAILED_REMOVE_BACKUP_PATH_PROBE":
    "Yedek yolu deneme dosyası kaldırılamadı.",
  "error.reason.SETTINGS_FORM_LOGIN_REQUIRED_DEFAULT_ADMIN_DISABLED":
    "Oturum açmadan çalışmak varsayılan admin hesabını kullandığı için SCRYER_DISABLE_DEFAULT_ADMIN true iken form ile oturum açma kapatılamaz; önce bu ayarı kaldırıp yeniden başlatın.",
  "error.reason.SETTINGS_HISTORY_RETENTION_DAYS_OUT_OF_RANGE":
    "Geçmiş saklama süresi en az 1 gün olmalıdır.",
  "error.reason.SETTINGS_IMAGE_CACHE_MAXIMUM_SIZE_OUT_OF_RANGE":
    "Görüntü önbelleğinin en büyük boyutu en az 1 MiB olmalıdır.",
  "error.reason.SETTINGS_INDEXER_ROUTING_ENTRY_REQUIRES_INDEXER_ID":
    "Her indeksleyici yönlendirme girdisi bir indeksleyiciyi belirtmelidir.",
  "error.reason.SETTINGS_LANGUAGE_OUT_OF_RANGE":
    "Dil, en fazla 16 harf, rakam veya kısa çizgiden oluşan bir dil kodu olmalıdır.",
  "error.reason.SETTINGS_LIBRARY_ACCESS_DENIED": "Bu kitaplığa erişiminiz yok.",
  "error.reason.SETTINGS_LIBRARY_NOT_FOUND": "Kitaplık bulunamadı.",
  "error.reason.SETTINGS_LIMIT_REQUIRED_OUT_OF_RANGE":
    "Sınır gerekli ve sıfırdan büyük olmalıdır.",
  "error.reason.SETTINGS_MEDIA_SETTING_CHANGE_REQUIRED":
    "En az bir medya ayarı değişikliği gerekli.",
  "error.reason.SETTINGS_METADATA_LANGUAGE_INVALID":
    "Üst veri dili eng, spa, fra, deu, ita, por, kor, zho, jpn, nld, ces veya rus değerlerinden biri olmalıdır.",
  "error.reason.SETTINGS_MONITOR_SPECIALS_ONLY_VALID_ANIME_LIBRARIES":
    "Özel bölümleri ve OVA'ları takip et seçeneği yalnızca anime kitaplıklarında kullanılabilir.",
  "error.reason.SETTINGS_MOVIES_TABLE_SETTINGS_CANNOT_INCLUDE_EPISODES_COLUMN":
    "Film tablosu ayarları bölümler sütununu içeremez.",
  "error.reason.SETTINGS_MOVIE_AVAILABILITY_SETTINGS_REQUIRE_MOVIE_LIBRARY":
    "Film kullanılabilirliği ayarları bir film kitaplığı gerektirir.",
  "error.reason.SETTINGS_MOVIE_AVAILABILITY_SETTINGS_REQUIRE_SCOPE_MOVIE":
    "Film kullanılabilirliği ayarları film kapsamı gerektirir.",
  "error.reason.SETTINGS_MOVIE_RELEASE_MARKET_INVALID":
    "Film yayın pazarı iki harfli bir ISO-3166 ülke kodu olmalıdır.",
  "error.reason.SETTINGS_MUST_ABSOLUTE_PATH_COMMAND_NAME_WITHOUT_PATH_SEPARATORS":
    "Yorumlayıcı mutlak bir yol ya da yol ayırıcı içermeyen bir komut adı olmalıdır.",
  "error.reason.SETTINGS_MUST_RRGGBB_HEX_COLOR":
    "Renk #RRGGBB biçiminde onaltılık bir renk olmalıdır.",
  "error.reason.SETTINGS_PASSWORD_MINIMUM_LENGTH_OUT_OF_RANGE":
    "En kısa parola uzunluğu en az 8 olmalıdır.",
  "error.reason.SETTINGS_PERMISSIONS_CHOWN_GROUP_SETTING_VALUE_INVALID":
    "İzin grubu geçersiz: sayısal grup kimliği aralık dışında.",
  "error.reason.SETTINGS_PERSONA_REQUIRED_WHEN_INHERIT_GLOBAL_FALSE":
    "Bu ayar genel ayardan devralmadığında bir persona seçin.",
  "error.reason.SETTINGS_PLEXMATCH_WRITE_IMPORT_ONLY_VALID_SERIES_ANIME":
    "İçe aktarmada .plexmatch yaz seçeneği yalnızca dizi ve anime için kullanılabilir.",
  "error.reason.SETTINGS_PLEXMATCH_WRITE_IMPORT_ONLY_VALID_SERIES_ANIME_LIBRARIES":
    "İçe aktarmada .plexmatch yaz seçeneği yalnızca dizi ve anime kitaplıklarında kullanılabilir.",
  "error.reason.SETTINGS_PROFILE_ID_REQUIRED": "Bir kalite profili gerekli.",
  "error.reason.SETTINGS_PROFILE_ID_REQUIRED_WHEN_INHERIT_GLOBAL_FALSE":
    "Bu ayar genel ayardan devralmadığında bir kalite profili seçin.",
  "error.reason.SETTINGS_QUALITY_PROFILE_IDS_DIFFER_ONLY_ASCII_CASE":
    "İki kalite profili kimliği yalnızca harf büyüklüğüyle farklılaşıyor.",
  "error.reason.SETTINGS_QUALITY_PROFILE_ID_AMBIGUOUS_PROFILE_IDS_DIFFER_ONLY_ASCII_CASE":
    "Profil kimlikleri yalnızca harf büyüklüğüyle farklılaştığı için bu kalite profili kimliği belirsiz.",
  "error.reason.SETTINGS_QUALITY_PROFILE_ID_REQUIRED":
    "Kalite profili kimliği gerekli.",
  "error.reason.SETTINGS_QUALITY_PROFILE_NOT_FOUND":
    "Kalite profili bulunamadı.",
  "error.reason.SETTINGS_QUALITY_PROFILE_UNKNOWN": "Kalite profili bilinmiyor.",
  "error.reason.SETTINGS_RECYCLE_BIN_PATH_UNSAFE":
    "Geri dönüşüm kutusu yolu güvenli değil veya yönetilen medyayla çakışıyor.",
  "error.reason.SETTINGS_RECYCLE_BIN_RETENTION_OUT_OF_RANGE":
    "Geri dönüşüm kutusu saklama süresi 1 ile 3650 gün arasında olmalıdır.",
  "error.reason.SETTINGS_REQUEST_QUALITY_PROFILE_UNKNOWN":
    "Bir istek kalite profili bilinmiyor.",
  "error.reason.SETTINGS_RE_CONVERGE_BACKSTOP_CANNOT_NEGATIVE":
    "Yeniden yakınsama güvencesi negatif olamaz.",
  "error.reason.SETTINGS_ROOT_FOLDER_PATH_REQUIRED": "Kök klasör yolu gerekli.",
  "error.reason.SETTINGS_ROOT_REQUIRED": "En az bir kök klasör gerekli.",
  "error.reason.SETTINGS_SEASON_FOLDERS_ONLY_VALID_SERIES_ANIME_LIBRARIES":
    "Sezon klasörleri yalnızca dizi ve anime kitaplıkları için geçerlidir.",
  "error.reason.SETTINGS_SEASON_FOLDER_TEMPLATES_ONLY_SUPPORTED_SERIES_ANIME":
    "Sezon klasörü şablonları yalnızca dizi ve anime için desteklenir.",
  "error.reason.SETTINGS_SESSION_DURATION_OUT_OF_RANGE":
    "Oturum süresi 1 ile 365 gün arasında olmalıdır.",
  "error.reason.SETTINGS_SETTING_VALUE_INVALID":
    "Bu ayar değeri geçersiz. İzin maskesi 3 veya 4 basamaklı sekizlik bir sayı alır.",
  "error.reason.SETTINGS_SOURCE_REQUIRED": "Kaynak gerekli.",
  "error.reason.SETTINGS_SUBTITLE_MINIMUM_SCORE_PERCENTAGES_OUT_OF_RANGE":
    "Altyazı en düşük puan yüzdeleri 0 ile 100 arasında olmalıdır.",
  "error.reason.SETTINGS_SUBTITLE_SEARCH_INTERVAL_OUT_OF_RANGE":
    "Altyazı arama aralığı en az 1 saat olmalıdır.",
  "error.reason.SETTINGS_SUBTITLE_SYNC_MAX_OFFSET_CANNOT_NEGATIVE":
    "Altyazı eşitleme en büyük kayması negatif olamaz.",
  "error.reason.SETTINGS_SUBTITLE_SYNC_THRESHOLD_PERCENTAGES_OUT_OF_RANGE":
    "Altyazı eşitleme eşik yüzdeleri 0 ile 100 arasında olmalıdır.",
  "error.reason.SETTINGS_TABLE_COLUMN_ORDER_OUT_OF_RANGE":
    "Tablo sütun sırası 0 veya daha büyük olmalıdır.",
  "error.reason.SETTINGS_TABLE_COLUMN_UNSUPPORTED":
    "Bir tablo sütunu desteklenmiyor.",
  "error.reason.SETTINGS_TITLE_IMAGE_CACHE_REFRESH_ALREADY_RUNNING":
    "Yapım görüntüsü önbelleği yenilemesi zaten çalışıyor.",
  "error.reason.SETTINGS_TRUSTED_CERTIFICATE_BUNDLE_INVALID":
    "Güvenilen sertifika paketi PEM ile kodlanmış X.509 sertifikaları içermelidir.",
  "error.reason.SETTINGS_TRUSTED_CERTIFICATE_BUNDLE_MAY_ONLY_CONTAIN_X_509_CERTIFICATE_PEM_BLOCKS":
    "Güvenilen sertifika paketi yalnızca X.509 sertifika PEM blokları içerebilir.",
  "error.reason.SETTINGS_UI_ALL_FACETS_HIDDEN":
    "En az bir medya türü görünür kalmalıdır.",
  "error.reason.SETTINGS_ALL_FACETS_DISABLED":
    "En az bir medya türü açık kalmalıdır.",
  "error.reason.SETTINGS_FACET_DISABLED": "Bu medya türü bu kurulumda kapalı.",
  "error.reason.SETTINGS_UI_TABLE_COLUMN_SETTING_COLUMN_DUPLICATED":
    "Bir tablonun sütun ayarları aynı sütunu birden fazla kez listeliyor.",
  "error.reason.SETTINGS_VIEW_QUALITY_PROFILES_PERMISSION_DENIED":
    "Kalite profillerini görüntüleme izniniz yok.",
  "error.reason.SETTINGS_VIEW_RECYCLE_BIN_SETTINGS_PERMISSION_DENIED":
    "Geri dönüşüm kutusu ayarlarını görüntüleme izniniz yok.",
  "error.reason.SETTINGS_VIEW_VERIFICATION_SETTINGS_PERMISSION_DENIED":
    "Doğrulama ayarlarını görüntüleme izniniz yok.",
  "error.reason.SUBTITLES_ARCHIVE_PLUGIN_DOES_NOT_SUPPORT_SUBTITLE_ARCHIVE_FORMAT":
    "Arşiv eklentisi bu altyazı arşivi biçimini desteklemiyor.",
  "error.reason.SUBTITLES_ARCHIVE_PLUGIN_OUTPUT_ESCAPED_OUTPUT_ROOT":
    "Arşiv eklentisinin çıktısı çıktı kökünün dışına çıktı.",
  "error.reason.SUBTITLES_ARCHIVE_SUBTITLE_NOT_FOUND":
    "Altyazı arşivi desteklenen bir altyazı dosyası içermiyordu.",
  "error.reason.SUBTITLES_FILE_TOO_SMALL_SUBTITLE_FILE_HASH":
    "Dosya, altyazı dosyası sağlaması için çok küçük.",
  "error.reason.SUBTITLES_MEDIA_FILE_NOT_FOUND": "Medya dosyası bulunamadı.",
  "error.reason.SUBTITLES_NO_ENABLED_SUBTITLE_PROVIDERS_NOT_CONFIGURED":
    "Yapılandırılmış etkin altyazı sağlayıcısı yok.",
  "error.reason.SUBTITLES_SIDECAR_SYMLINK_FORBIDDEN":
    "Altyazı eşlik dosyası sembolik bağlantı olmamalıdır.",
  "error.reason.SUBTITLES_SUBTITLE_ARCHIVE_CONTAINS_TOO_MANY_FILES":
    "Altyazı arşivi çok fazla dosya içeriyor.",
  "error.reason.SUBTITLES_SUBTITLE_ARCHIVE_MULTIPLE_EQUALLY_RANKED_SUBTITLE_FILES":
    "Altyazı arşivinde eşit sıralı birden fazla altyazı dosyası var.",
  "error.reason.SUBTITLES_SUBTITLE_ARTIFACTS_CONTAIN_TOO_MANY_FILES":
    "Altyazı dosyaları çok fazla dosya içeriyor.",
  "error.reason.SUBTITLES_SUBTITLE_ARTIFACT_EXCEEDS_NESTING_INPUT_LIMITS":
    "Altyazı dosyası iç içe geçme veya giriş sınırlarını aşıyor.",
  "error.reason.SUBTITLES_SUBTITLE_ARTIFACT_EXPANDS_BEYOND_BYTE_LIMIT":
    "Altyazı dosyası açıldığında 128 MiB sınırını aşıyor.",
  "error.reason.SUBTITLES_SUBTITLE_ARTIFACT_FORMAT_UNSUPPORTED":
    "Desteklenmeyen altyazı dosyası biçimi.",
  "error.reason.SUBTITLES_SUBTITLE_FORMAT_UNSUPPORTED":
    "Desteklenmeyen altyazı biçimi.",
  "error.reason.SUBTITLES_SUBTITLE_LANGUAGE_CODE_INVALID":
    "Geçersiz altyazı dili kodu.",
  "error.reason.SUBTITLES_SUBTITLE_PLUGIN_PROVIDER_TYPE_NOT_FOUND":
    "Bu sağlayıcı türünü işleyen kurulu bir altyazı eklentisi yok.",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_CONFIG_FIELD_REQUIRED":
    "En az bir altyazı sağlayıcısı yapılandırma alanı verilmelidir.",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_CONFIG_JSON_INVALID":
    "Altyazı sağlayıcısı ayarları geçerli bir JSON nesnesi olmalıdır.",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_CONFIG_NAME_REQUIRED":
    "Altyazı sağlayıcısı yapılandırma adı boş olmamalıdır.",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_CONFIG_NOT_FOUND":
    "Altyazı sağlayıcısı yapılandırması bulunamadı.",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_NOT_NOT_FOUND":
    "Bu altyazı sağlayıcısı yapılandırılmamış.",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_TYPE_REQUIRED":
    "Altyazı sağlayıcısı türü boş olmamalıdır.",
  "error.reason.SUBTITLES_SUBTITLE_SIDECAR_CHANGED_DURING_CONTENT_PROBE":
    "İçerik yoklaması sırasında altyazı eşlik dosyası değişti.",
  "error.reason.SUBTITLES_SUBTITLE_SIDECAR_EXCEEDS_CONTENT_PROBE_SIZE_LIMIT":
    "Altyazı eşlik dosyası içerik yoklaması boyut sınırını aşıyor.",
  "error.reason.SUBTITLES_SUBTITLE_SIDECAR_INVALID":
    "Altyazı eşlik dosyası normal bir dosya olmalıdır.",
  "error.reason.SUBTITLES_TITLE_NOT_FOUND": "Yapım bulunamadı.",
  "error.reason.TITLE_NOT_FOUND": "Yapım bulunamadı.",
  "error.reason.WORKFLOW_ACQUISITION_RECEIPT_REQUIRED":
    "Yaşam döngüsü araması, edinim işi çalıştırması için kabul edilmiş bir makbuz gerektirir.",
  "error.reason.WORKFLOW_CLEANUP_IDENTITY_REQUIRED":
    "Elle temizlik yapım ve medya türü gerektirir.",
  "error.reason.WORKFLOW_DOWNLOAD_AWAITING_RETRY_RECONCILIATION":
    "İndirme yeniden deneme uzlaştırmasını bekliyor.",
  "error.reason.WORKFLOW_DOWNLOAD_BINDING_CHANGED_DURING_RETRY":
    "Yeniden deneme sırasında indirme bağlaması değişti; uzlaştırma gerekli.",
  "error.reason.WORKFLOW_DOWNLOAD_IDENTITY_UNRESOLVED":
    "Bu indirmenin henüz kalıcı bir kimliği yok; kaynakları tutulmaya devam ediyor.",
  "error.reason.WORKFLOW_DOWNLOAD_RETRY_OWNERSHIP_LOST":
    "İndirme yeniden denemesi artık bu işin sahibi değil.",
  "error.reason.WORKFLOW_DOWNLOAD_SUBMISSION_NOT_FOUND":
    "İndirme gönderimi bulunamadı.",
  "error.reason.WORKFLOW_IMPORT_NOT_FOUND": "İçe aktarma bulunamadı.",
  "error.reason.WORKFLOW_IMPORT_RELEASE_STALE":
    "Kaynaklarının serbest bırakılması istenirken içe aktarma değişti; kuyruğu yenileyin.",
  "error.reason.WORKFLOW_IMPORT_RETRY_DOWNLOAD_NOT_FOUND":
    "İçe aktarma yeniden denemesinin indirmesi bulunamadı.",
  "error.reason.WORKFLOW_IMPORT_RUNNING":
    "Bu indirme hâlâ içe aktarılıyor; bu bittiğinde kaynaklarını serbest bırakın.",
  "error.reason.WORKFLOW_IMPORT_SOURCES_HELD":
    "Bu indirmenin başka bir içe aktarması kaynaklarını tutuyor; kuyruğu yenileyin.",
  "error.reason.WORKFLOW_OPERATION_NOT_FOUND": "İşlem bulunamadı.",
  "error.reason.WORKFLOW_PASSWORD_RETRY_AWAITING_RECONCILIATION":
    "Parola yeniden denemesi uzlaştırmayı bekliyor; bağlama korundu.",
  "error.reason.WORKFLOW_RETRY_DOWNLOAD_MISMATCH":
    "Yeniden deneme yanıtı başka bir indirmeye ait; uzlaştırma gerekli.",
  "error.reason.WORKFLOW_RETRY_PROGRESS_CONFLICT":
    "Yeniden deneme yanıtı gözlenen ilerlemeyle çelişiyor; uzlaştırma gerekli.",
  "error.reason.WORKFLOW_SOURCE_CLEANUP_ALREADY_CLAIMED":
    "Bu indirmenin sahibi zaten kaynak temizliği.",
  "error.ruleUnknownInputPath":
    "Bilinmeyen kural giriş yolu: {{path}}. Belgelenmiş bir alan seçin.",
  "error.ruleDynamicInputPath":
    "Bu kural giriş yolu statik olarak çözümlenemiyor: {{path}}. Alanı doğrudan adlandırın.",
  "error.rulePackageRequired": "Kural atandığı paketi bildirmelidir.",
  "error.ruleInputImportUnsupported":
    "Kural girdisini başka bir adla içe aktarmak yerine doğrudan ona başvurun.",
  "error.ruleActionValueNotLiteral":
    "Bu başlığa düz bir sabit değer atayın: tırnak içinde bir dize, set_lease_days için bir tam sayı ya da etiket ve ses dili başlıkları için tırnak içindeki dizelerden oluşan bir liste.",
  "error.ruleActionValueInvalid":
    "Bu başlığın değeri geçerli değil: ad boş olamaz, etiketler geçerli etiket adları olmalıdır, kira süresi 0 ile 3650 gün arasındadır, takip ve dil değerleri de Scryer'ın sunduklarından olmalıdır.",
  "error.ruleActionUnknownQualityProfile":
    "Bu ada sahip bir kalite profili yok, bu yüzden kural onu uygulayamaz.",
  "error.ruleActionUndefinedTag":
    "Bu etiket Ayarlar › Etiketler bölümünde tanımlı değil, bu yüzden kural uygulandığında düşürülür.",
  "settings.regoSnippet.shapeRequest":
    "Bir koşul sağlandığında onayın yazacağı kira süresini ayarlayın.",
  "settings.regoSnippet.tagRequest":
    "Bir koşul sağlandığında istenen yapımı etiketleyin.",
  "error.ruleHostHelperRedefined":
    "days_since Scryer tarafından sağlanır ve yeniden tanımlanamaz. Kendi yardımcınıza başka bir ad verin.",
  "error.ruleUnreferencedRule":
    "Bu kural bir eylem değil ve kaynaktaki başka hiçbir şey onu kullanmıyor. Bir eylem olması amaçlandıysa yazılışını denetleyin.",
  "error.ruleMatchRequired":
    "Bu yaşam döngüsü eşleştiricisi için boolean bir match kuralı tanımlayın.",
  "error.ruleVoteRequired":
    "Bu istek kuralı için bir oy (approve, deny veya manual), onayı biçimlendiren bir değer ya da add_tags tanımlayın.",
  "error.reason.INTERFACE_ACTION_DEFINITION_CONFLICT":
    "Bir eylem ya da bir eylem dizisi seçin, ikisini birden değil.",
  "error.reason.INTERFACE_ACTION_DEFINITION_REQUIRED":
    "Bir eylem veya eylem dizisi seçin.",
  "error.reason.INTERFACE_ACTION_SEQUENCE_INPUT_REQUIRED":
    "Bir dizi oluşturmak için eylem dizisi girdisi kullanın.",
  "error.reason.INTERFACE_ACTION_SCHEMA_VERSION_INVALID":
    "Eylem dizisi şema sürümü negatif olamaz.",
  "error.reason.INTERFACE_ACTION_UNMONITOR_PARAMETERS_INVALID":
    "Takibi bırakma adımı yalnızca alt öğeler seçeneğini kabul eder.",
  "error.reason.INTERFACE_ACTION_UNMONITOR_DESCENDANTS_REQUIRED":
    "Takibi bırakma adımının alt öğeleri kapsayıp kapsamayacağını seçin.",
  "error.reason.INTERFACE_ACTION_QUALITY_PARAMETERS_INVALID":
    "Kalite profili adımı yalnızca bir hedef profil kabul eder.",
  "error.reason.INTERFACE_ACTION_QUALITY_PROFILE_REQUIRED":
    "Adım için bir hedef kalite profili seçin.",
  "error.reason.INTERFACE_ACTION_SEARCH_PARAMETERS_INVALID":
    "Arama adımı yalnızca bir arama koşulu kabul eder.",
  "error.reason.INTERFACE_ACTION_SEARCH_CONDITION_REQUIRED":
    "Adım için bir arama koşulu seçin.",
  "error.reason.INTERFACE_ACTION_TAG_PARAMETERS_INVALID":
    "Etiket adımı yalnızca etiket kabul eder.",
  "error.reason.INTERFACE_ACTION_TAGS_REQUIRED": "Adım için etiketleri seçin.",
  "error.reason.INTERFACE_ACTION_PARAMETERS_UNEXPECTED":
    "Bu eylem adımı parametre kabul etmez.",
  "error.reason.INTERFACE_REQUEST_SAMPLE_LEASE_CONFLICT":
    "Bir önizleme kira süresi ya da sınırsız kira seçin, ikisini birden değil.",
  "error.reason.INTERFACE_MINIMUM_AVAILABILITY_INVALID":
    "Duyuruldu, sinemada veya yayınlandı kullanılabilirliklerinden birini seçin.",
  "error.reason.INTERFACE_MINIMUM_AVAILABILITY_FACET_UNSUPPORTED":
    "En düşük kullanılabilirlik yalnızca bir film için ayarlanabilir.",
  "error.reason.INTERFACE_SEASON_FOLDERS_FACET_UNSUPPORTED":
    "Sezon klasörleri yalnızca dizi veya anime için ayarlanabilir.",
  "error.reason.INTERFACE_RELEASE_NUMBERING_FACET_UNSUPPORTED":
    "Sürüm numaralandırması yalnızca dizi veya anime için ayarlanabilir.",
  "error.reason.INTERFACE_LIBRARY_NUMBERING_FACET_UNSUPPORTED":
    "Kitaplık numaralandırması yalnızca dizi veya anime için ayarlanabilir.",
  "error.reason.INTERFACE_MONITOR_SELECTION_FACET_UNSUPPORTED":
    "Gelişmiş takip yalnızca dizi veya anime için ayarlanabilir.",
  "error.reason.INTERFACE_MONITOR_SELECTION_REQUIRED":
    "Gelişmiş takip için en az bir sezon veya dizi filmi seçin.",
  "error.reason.INTERFACE_MONITOR_SELECTION_MODE_INVALID":
    "Sezon veya dizi filmi seçmek için gelişmiş takibi kullanın.",
  "error.reason.INTERFACE_METADATA_LANGUAGE_UNSUPPORTED":
    "Desteklenen bir üst veri dili seçin.",
  "error.reason.INTERFACE_SEARCH_OPTIONS_LIMIT_EXCEEDED":
    "En fazla 32 arama seçeneği seçin.",
  "error.reason.INTERFACE_SEARCH_ALIAS_INVALID":
    "Arama takma adları denetim karakteri içermeden 1 ile 200 karakter arasında olmalıdır.",
  "error.reason.INTERFACE_ROOT_FOLDER_NOT_FOUND":
    "Yapılandırılmış bir kitaplık kökü seçin.",
  "error.reason.INTERFACE_ROOT_FOLDER_LIBRARY_MISMATCH":
    "Yapımın kitaplığındaki bir kökü seçin.",
  "error.reason.INTERFACE_TITLE_LIBRARY_UNAVAILABLE":
    "Yapımın kitaplığı kullanılamıyor.",
  "error.reason.INTERFACE_SEARCH_LANGUAGE_UNSUPPORTED":
    "Desteklenen bir arama dili seçin.",
  "error.reason.INTERFACE_CONFIG_JSON_INVALID":
    "Yapılandırma geçerli JSON olmalıdır.",
  "error.reason.INTERFACE_NOTIFICATION_JSON_INVALID":
    "Bildirim yapılandırması geçerli JSON olmalıdır.",
  "error.reason.INTERFACE_LOGIN_FORM_REQUIRED":
    "Medya sunucusuyla oturum açmayı etkinleştirmeden önce form ile oturum açmayı etkinleştirin.",
  "error.reason.INTERFACE_OAUTH_SESSION_REQUIRED":
    "Bu işlem için bir OAuth oturumu kullanın.",
  "error.reason.INTERFACE_BROWSE_DIRECTORY_MISSING": "Dizin yok.",
  "error.reason.INTERFACE_BROWSE_DIRECTORY_UNREADABLE": "Dizin okunamıyor.",
  "error.reason.INTERFACE_BROWSE_DIRECTORY_UNAVAILABLE": "Dizin açılamıyor.",
  "error.reason.INTERFACE_RULE_ACTION_INVALID":
    "Yaşam döngüsü eylem tanımı geçersiz.",
  "error.reason.INTERFACE_REQUEST_RULE_SAMPLE_INVALID":
    "İstek kuralı örneği geçersiz.",
  "error.reason.INTERFACE_ACQUISITION_SCOPE_INVALID":
    "Otomatik arama, Aranan filtreleri olmadan bir yapım ve isteğe bağlı bir sezon gerektirir.",
  "error.reason.INTERFACE_BROWSE_PATH_NOT_ABSOLUTE":
    "Mutlak bir dizin yolu seçin.",
  "error.reason.INTERFACE_BROWSE_PATH_NOT_DIRECTORY": "Bir dizin seçin.",
  "error.reason.FOLDER_CREATE_NAME_REQUIRED": "Bir klasör adı girin.",
  "error.reason.FOLDER_CREATE_NAME_RESERVED":
    "Bu ad ayrılmış ve bir klasör için kullanılamaz.",
  "error.reason.FOLDER_CREATE_NAME_INVALID_CHARACTERS":
    'Klasör adları / \\ : * ? " < > | veya denetim karakterleri içeremez.',
  "error.reason.FOLDER_CREATE_NAME_TRAILING_DOT":
    "Klasör adları nokta ile bitemez.",
  "error.reason.FOLDER_CREATE_NAME_HIDDEN":
    "Klasör gizli olacağı için klasör adları nokta ile başlayamaz.",
  "error.reason.FOLDER_CREATE_NAME_TOO_LONG": "Bu ad bu sürücü için çok uzun.",
  "error.reason.FOLDER_CREATE_NAME_NOT_ALLOWED":
    "Bu sürücü bu adı kabul etmiyor. Daha basit bir ad deneyin.",
  "error.reason.FOLDER_CREATE_PARENT_NOT_ABSOLUTE":
    "Mutlak bir klasör yolu seçin.",
  "error.reason.FOLDER_CREATE_PARENT_MISSING":
    "Bulunduğunuz klasör artık yok veya ona ulaşılamıyor.",
  "error.reason.FOLDER_CREATE_PARENT_NOT_DIRECTORY":
    "Bulunduğunuz yol bir klasör değil, bir dosya.",
  "error.reason.FOLDER_CREATE_ALREADY_EXISTS":
    "Burada bu ada sahip bir dosya veya klasör zaten var. Bazı sürücüler büyük ve küçük harfli adları aynı sayar.",
  "error.reason.FOLDER_CREATE_PERMISSION_DENIED":
    "Scryer'ın burada klasör oluşturma izni yok. Klasörün izinlerini Scryer'ın çalıştığı kullanıcı için denetleyin (Docker'da PUID ve PGID).",
  "error.reason.FOLDER_CREATE_READ_ONLY":
    "Bu sürücü salt okunur. Scryer Docker'da çalışıyorsa birimin salt okunur (:ro) bağlanmadığını denetleyin.",
  "error.reason.FOLDER_CREATE_DISK_FULL":
    "Sürücü dolu ya da depolama kotası tükenmiş.",
  "error.reason.FOLDER_CREATE_FOLDER_FULL":
    "Bu klasör, sürücüsünün izin verdiği kadar alt klasör içeriyor.",
  "error.reason.FOLDER_CREATE_NOT_SUPPORTED":
    "Bu konum klasör oluşturmayı desteklemiyor.",
  "error.reason.FOLDER_CREATE_DRIVE_UNAVAILABLE":
    "Sürücü veya ağ paylaşımı yanıt vermiyor. Bağlı ve takılı olduğunu denetleyin.",
  "error.reason.FOLDER_CREATE_FAILED":
    "Scryer klasörü oluşturamadı. Ayrıntılar sunucu günlüğünde.",
  "error.reason.INTERFACE_CATALOG_FILTER_BLANK":
    "Katalog filtresi girdileri boş olamaz.",
  "error.reason.INTERFACE_CATALOG_RATING_INVALID":
    "0 ile 10 arasında bir en düşük değerlendirme seçin.",
  "error.reason.INTERFACE_CATALOG_TAG_FILTER_INVALID":
    "Geçerli katalog etiketleri seçin.",
  "error.reason.INTERFACE_CATALOG_YEARS_INVALID":
    "En küçük yıl en büyük yılı aşamaz.",
  "error.reason.INTERFACE_CONFIG_KEY_REQUIRED":
    "Bir yapılandırma anahtarı girin.",
  "error.reason.INTERFACE_CONFIG_NUMBER_INVALID":
    "Geçerli, sonlu bir sayı girin.",
  "error.reason.INTERFACE_CONFIG_VALUE_AMBIGUOUS":
    "Tam olarak bir yapılandırma değeri verin.",
  "error.reason.INTERFACE_CONFIG_VALUE_OUT_OF_RANGE":
    "Yapılandırma değeri izin verilen aralığın dışında.",
  "error.reason.INTERFACE_CUSTOM_JOB_ID_REQUIRED":
    "Çalıştırılacak özel işi seçin.",
  "error.reason.INTERFACE_CUSTOM_JOB_ID_UNEXPECTED":
    "Özel iş tanımlayıcısı yalnızca özel bir işle kullanılabilir.",
  "error.reason.INTERFACE_DISCOVERY_FACET_UNSUPPORTED":
    "Desteklenen bir medya türü seçin.",
  "error.reason.INTERFACE_DISCOVERY_FILTER_BLANK":
    "Keşif filtresi girdileri boş olamaz.",
  "error.reason.INTERFACE_DISCOVERY_LIMIT_INVALID":
    "Bölüm başına geçerli bir sonuç sayısı seçin.",
  "error.reason.INTERFACE_DISCOVERY_SECTION_BLANK":
    "Açılacak bir keşif bölümü seçin.",
  "error.reason.INTERFACE_DISCOVERY_RATING_INVALID":
    "0 ile 10 arasında bir en düşük değerlendirme seçin.",
  "error.reason.INTERFACE_DISCOVERY_SURFACE_UNSUPPORTED":
    "Desteklenen bir keşif yüzeyi seçin.",
  "error.reason.INTERFACE_DISCOVERY_YEARS_INVALID":
    "En küçük yıl en büyük yılı aşamaz.",
  "error.reason.INTERFACE_DOWNLOAD_CLIENT_NOT_FOUND":
    "İndirme istemcisi bulunamadı.",
  "error.reason.INTERFACE_DOWNLOAD_CLIENT_PROVIDER_MISMATCH":
    "Seçilen indirme istemcisi farklı bir sağlayıcı türü kullanıyor.",
  "error.reason.INTERFACE_DOWNLOAD_ID_INVALID":
    "İndirme tanımlayıcısı geçersiz.",
  "error.reason.INTERFACE_HISTORY_EVENT_TYPE_INVALID":
    "Desteklenen bir yapım geçmişi olay türü seçin.",
  "error.reason.INTERFACE_IDEMPOTENCY_KEY_DUPLICATE":
    "Her isteğin benzersiz bir eş güçlülük anahtarı olmalıdır.",
  "error.reason.INTERFACE_IDEMPOTENCY_KEY_REQUIRED":
    "Bir eş güçlülük anahtarı gerekli.",
  "error.reason.INTERFACE_IMPORT_LIBRARY_FACET_MISMATCH":
    "Seçilen kitaplığın medya türü farklı.",
  "error.reason.INTERFACE_IMPORT_MAPPING_DUPLICATE":
    "Her kaynak kök yalnızca bir kez eşlenebilir.",
  "error.reason.INTERFACE_IMPORT_MAPPING_FACET_MISMATCH":
    "Eşlemenin medya türü uyumsuz.",
  "error.reason.INTERFACE_IMPORT_MAPPING_INCOMPLETE":
    "Devam etmeden önce her kaynak kökü eşleyin.",
  "error.reason.INTERFACE_IMPORT_MAPPING_REQUIRED":
    "Bir kaynak bağlayın veya bir eşleme ekleyin.",
  "error.reason.INTERFACE_IMPORT_MAPPING_ROOT_UNKNOWN":
    "Kaynak kökü eşlemeden önce onu keşfetmek için yeniden bağlanın.",
  "error.reason.INTERFACE_IMPORT_MAPPING_SOURCE_INCOMPLETE":
    "Kaynak eşlemesi bir kaynak anahtarı ve türü gerektirir.",
  "error.reason.INTERFACE_IMPORT_MAPPING_SOURCE_MISMATCH":
    "Eşleme bağlı kaynakla uyuşmuyor.",
  "error.reason.INTERFACE_IMPORT_MAPPING_SOURCE_UNSELECTED":
    "Eşleme seçilmemiş bir kaynağa başvuruyor.",
  "error.reason.INTERFACE_IMPORT_PROWLARR_SOURCE_CONFLICT":
    "Tek bir Prowlarr kaynağı seçin.",
  "error.reason.INTERFACE_IMPORT_ROOT_LIBRARY_MISMATCH":
    "Seçilen kitaplığa ait bir kök seçin.",
  "error.reason.INTERFACE_IMPORT_SOURCE_NOT_READY":
    "Devam etmeden önce kaynak keşfinin bitmesini bekleyin.",
  "error.reason.INTERFACE_IMPORT_SOURCE_REQUIRED":
    "En az bir Arr veya Prowlarr kaynağı bağlayın.",
  "error.reason.INTERFACE_IMPORT_URL_REQUIRED":
    "Arr kurulumunun temel URL'sini girin.",
  "error.reason.INTERFACE_INDEXER_ERROR_LIMIT_INVALID":
    "1 ile 100 arasında indeksleyici hatası seçin.",
  "error.reason.INTERFACE_INTERACTIVE_SESSION_REQUIRED":
    "Devam etmek için etkileşimli bir oturumla oturum açın.",
  "error.reason.INTERFACE_LIST_EPISODE_POLICY_INVALID":
    "Bir dizi veya anime listesi için tek bir bölüm ilkesi seçin.",
  "error.reason.INTERFACE_LIST_EXCLUSIONS_INVALID":
    "Geçerli standart hariç tutmalar seçin.",
  "error.reason.INTERFACE_LIST_EXCLUSION_TARGET_REQUIRED":
    "Hariç tutulacak listeyi seçin.",
  "error.reason.INTERFACE_LIST_FACET_REQUIRED":
    "Bu liste filtresi için bir medya türü seçin.",
  "error.reason.INTERFACE_LIST_LANGUAGE_UNSUPPORTED":
    "Desteklenen bir özgün dil seçin.",
  "error.reason.INTERFACE_LIST_NOT_PUBLIC":
    "Burada yalnızca herkese açık listeler takip edilebilir.",
  "error.reason.INTERFACE_LIST_RATING_LIMIT_EXCEEDED":
    "En düşük değerlendirme filtrelerinin sayısını azaltın.",
  "error.reason.INTERFACE_LIST_RATING_OUT_OF_RANGE":
    "Kaynağın ölçeği içinde bir en düşük değerlendirme seçin.",
  "error.reason.INTERFACE_LIST_RATING_SCALE_REQUIRED":
    "Değerlendirme filtresi için bir ölçek seçin.",
  "error.reason.INTERFACE_LIST_RATING_SOURCE_UNSUPPORTED":
    "Desteklenen bir değerlendirme kaynağı seçin.",
  "error.reason.INTERFACE_LIST_RATING_VALUE_REQUIRED":
    "Değerlendirme filtresi için bir değer girin.",
  "error.reason.INTERFACE_LOCATION_DESTINATION_INVALID":
    "Bir hedef yol ya da kök seçin, ikisini birden değil.",
  "error.reason.INTERFACE_LOCATION_TARGET_INVALID":
    "Ya yapımları ya da bir kitaplık kökünü seçin.",
  "error.reason.INTERFACE_LOGIN_MFA_CONFLICT":
    "Bu oturum açma yöntemi için tutarlı MFA gereksinimleri seçin.",
  "error.reason.INTERFACE_LOGIN_MFA_REQUIRED":
    "Jellyfin ile oturum açma için bir MFA gereksinimi seçin.",
  "error.reason.INTERFACE_LIFECYCLE_RULE_NOT_FOUND":
    "Yaşam döngüsü kuralı bulunamadı.",
  "error.reason.INTERFACE_METADATA_DATE_INVALID":
    "Geçerli bir üst veri tarihi girin.",
  "error.reason.INTERFACE_METADATA_ID_INVALID":
    "Geçerli bir üst veri tanımlayıcısı girin.",
  "error.reason.INTERFACE_NOTIFICATION_CHANNEL_NOT_FOUND":
    "Bildirim kanalı bulunamadı.",
  "error.reason.INTERFACE_PROXY_PROTOCOL_UNSUPPORTED":
    "Desteklenen bir proksi protokolü seçin.",
  "error.reason.INTERFACE_PROXY_PROVIDER_UNSUPPORTED":
    "Desteklenen bir proksi sağlayıcısı seçin.",
  "error.reason.INTERFACE_PROXY_TIMEOUT_INVALID":
    "İstek zaman aşımı pozitif olmalıdır.",
  "error.reason.INTERFACE_QUALITY_PROFILE_ID_REQUIRED":
    "Bir kalite profili tanımlayıcısı girin.",
  "error.reason.INTERFACE_QUALITY_PROFILE_NAME_REQUIRED":
    "Bir kalite profili adı girin.",
  "error.reason.INTERFACE_QUALITY_PROFILE_PACK_MIN_MISSING_EPISODES_INVALID":
    "Bir paket için en az eksik bölüm sayısına en az 1 girin.",
  "error.reason.INTERFACE_QUALITY_PROFILE_SERIES_PACK_MIN_MISSING_PERCENT_INVALID":
    "Çok sezonlu paketler için 0 ile 100 arasında bir yüzde girin.",
  "error.reason.INTERFACE_QUALITY_PROFILE_TIERS_REQUIRED":
    "En az bir kalite düzeyi ekleyin.",
  "error.reason.INTERFACE_QUALITY_PROFILE_VALUE_INVALID":
    "Geçerli bir kalite profili değeri girin.",
  "error.reason.INTERFACE_RELEASE_EXTRA_INVALID":
    "Sürümün ek verileri bir JSON nesnesi olmalıdır.",
  "error.reason.INTERFACE_RELEASE_SEARCH_EPISODE_INCOMPLETE":
    "Hem sezon hem bölüm seçin.",
  "error.reason.INTERFACE_RELEASE_SEARCH_MOVIE_SCOPE_INVALID":
    "Bir dizi filmi araması sezon veya bölüm içeremez.",
  "error.reason.INTERFACE_RELEASE_SEARCH_QUERY_UNSUPPORTED":
    "Bu arama serbest metin değil, bir yapım alır. Serbest metin aramasını bunun yerine etkileşimli arama olarak çalıştırın.",
  "error.reason.INTERFACE_RELEASE_SEARCH_TITLE_REQUIRED":
    "Sürüm aramak için bir yapım seçin.",
  "error.reason.INTERFACE_REQUEST_LEASE_CONFLICT":
    "Bir kira süresi ya da sınırsız kira seçin, ikisini birden değil.",
  "error.reason.INTERFACE_RESERVED_TAG":
    "Ayrılmış etiketleri değiştirmek için yapım seçeneklerini kullanın.",
  "error.reason.INTERFACE_RESTORE_SETUP_REQUIRED":
    "Geri yükleme yalnızca kurulum tamamlanmadan önce kullanılabilir.",
  "error.reason.INTERFACE_RESTORE_UNAVAILABLE":
    "Geri yükleme bu kurulumda kullanılamıyor.",
  "error.reason.INTERFACE_RESTORE_UPLOAD_ID_INVALID":
    "Devam etmeden önce geri yükleme paketini yeniden inceleyin.",
  "error.reason.INTERFACE_RESTORE_UPLOAD_INVALID":
    "Yüklenen geri yükleme paketi geçersiz.",
  "error.reason.INTERFACE_RESTORE_UPLOAD_NOT_FOUND":
    "Geri yükleme yüklemesi bulunamadı. Paketi yeniden inceleyin.",
  "error.reason.INTERFACE_ROOT_FOLDER_REQUIRED": "Bir kök klasör seçin.",
  "error.reason.INTERFACE_RULE_EXCLUSION_SUBJECT_REQUIRED":
    "Bölüm veya sezon hariç tutmaları için bir öğe seçin.",
  "error.reason.INTERFACE_RULE_PREVIEW_TARGET_CONFLICT":
    "Kayıtlı bir kural ya da kaydedilmemiş bir eşleştirici seçin, ikisini birden değil.",
  "error.reason.INTERFACE_RULE_PREVIEW_TARGET_REQUIRED":
    "Kayıtlı bir kural seçin ya da eylemiyle birlikte bir taslak verin.",
  "error.reason.INTERFACE_RULE_SCOPE_CONFLICT":
    "Yapımları ya da bir kitaplığı seçin, ikisini birden değil.",
  "error.reason.INTERFACE_RULE_SCOPE_REQUIRED":
    "Önizlemek için yapımları veya bir kitaplığı seçin.",
  "error.reason.INTERFACE_RULE_SOURCE_REQUIRED":
    "Bu eşleştiriciyi önizlemek için kural kaynağını girin.",
  "error.reason.INTERFACE_RULE_SUBJECT_SELECTION_INVALID":
    "Öğeleri seçerken kitaplık seçmeden yapımları seçin.",
  "error.reason.INTERFACE_SCRIPT_ACKNOWLEDGEMENT_REQUIRED":
    "Satır içi kabuk betiğinin çalıştırılacağını onaylayın.",
  "error.reason.INTERFACE_SCRIPT_NOT_FOUND": "Betik bulunamadı.",
  "error.reason.INTERFACE_SCRIPT_PATH_NOT_ABSOLUTE":
    "Betik yolu mutlak olmalıdır.",
  "error.reason.INTERFACE_SCRIPT_PATH_REQUIRED":
    "Bir betik dosyası yolu girin.",
  "error.reason.INTERFACE_SCRIPT_SCHEDULE_INCOMPLETE":
    "Bu zamanlama için gerekli alanları doldurun.",
  "error.reason.INTERFACE_SCRIPT_TRIGGER_IMMUTABLE":
    "Farklı bir tetikleyici kullanmak için yeni bir betik oluşturun.",
  "error.reason.INTERFACE_SCRIPT_TYPE_INVALID":
    "Desteklenen bir son işlem betiği türü seçin.",
  "error.reason.INTERFACE_SUBTITLE_DELETE_CONFIRMATION_REQUIRED":
    "Altyazı dosyalarını silmeden önce önizleyip onaylayın.",
  "error.reason.INTERFACE_TAG_NOT_FOUND": "Yapım etiketi bulunamadı.",
  "error.reason.INTERFACE_TIMESTAMP_INVALID":
    "Geçerli bir zaman damgası girin.",
  "error.reason.INTERFACE_UPGRADE_INELIGIBLE":
    "Bu kurulum istenen yükseltme için uygun değil.",
  "error.libraryScanAlreadyRunning": "Bir kitaplık taraması zaten çalışıyor.",
  "error.externalImportSessionGone":
    "Bu içe aktarma oturumunun süresi doldu. Devam etmek için yeniden bağlanın.",
  "error.tagAlreadyExists": "Bu ada sahip bir etiket zaten var.",
  "error.ruleTargetsPerson":
    "Bir kuralda istekte bulunan alanlarını kullanmak için izin yönetimi gerekir.",
  "error.rulePackUpToDate": "Bu kural paketi zaten güncel.",
  "error.lifecycleArmCountMismatch":
    "Aday sayısı değişti. Güncel sayıyı yeniden gözden geçirip onaylayın.",
  "error.mfaStepUpRequired":
    "Ayarlar doğrulamasının süresi doldu. Devam etmek için bir kimlik doğrulayıcı kodu girin.",
  "error.reauthenticationRequired": "Devam etmek için kimliğinizi doğrulayın.",
  "error.rateLimited": "Çok fazla istek. Biraz sonra yeniden deneyin.",
  "error.authenticationRequired": "Devam etmek için oturum açın.",
  "error.internal": "İç sunucu hatası",
  "error.internalReference": "İç sunucu hatası. Başvuru kimliği: {{id}}",
  "error.disconnected": "Bağlantı kesildi",
  "httpRelease.refusal.detailsUnavailable":
    "Bu sürümün ayrıntıları artık kullanılamıyor. Almak için yeniden arayın.",
  "httpRelease.refusal.live": "Bu sürüm canlı bir yayın ve indirilemez.",
  "httpRelease.refusal.upcoming": "Bu sürüm henüz yayımlanmadı.",
  "httpRelease.refusal.removed": "Bu sürüm sağlayıcısı tarafından kaldırıldı.",
  "httpRelease.refusal.unsupportedTransport":
    "Bu sürüm HTTP indiricisinin alabileceği bir biçimde sunulmuyor.",
  "httpRelease.refusal.separateTracks":
    "Bu sürüm yalnızca birleştirilemeyen ayrı ses ve video parçaları olarak sunuluyor.",
  "httpRelease.refusal.noMediaResource":
    "Bu sürümün indirilecek medya dosyası yok.",
  "httpRelease.refusal.noSubtitleResource":
    "Bu sürüm için istenen dillerde altyazı sunulmuyor.",
  "httpRelease.refusal.noAudioResource":
    "Gerekli ses dillerini karşılayan bir medya kaynağı yok.",
  "httpRelease.refusal.unsupportedAuth":
    "Bu kaynak, HTTP indiricisinin sağlayamadığı bir sağlayıcı oturumu gerektiriyor.",
  "httpRelease.refusal.unknownContainer":
    "İndirilen içerik desteklenen bir video kapsayıcısı olarak tanımlanamadı. Kısmi dosya korundu.",
  "httpRelease.refusal.destinationExists":
    "Hedef zaten var. Mevcut dosyalara dokunulmadı.",
  "httpRelease.refusal.publicationFailed":
    "İndirme bu dosya sisteminde güvenle yayımlanamadı. Kısmi dosya korundu.",
  "httpRelease.refusal.recoveryUnverified":
    "Mevcut çıktı bu indirmeye karşı doğrulanamadı. İnceleme için korundu.",
  "palette.title": "Renk paleti",
  "palette.description":
    "Hesabınız için her cihazda geçerli bir görünüm seçin.",
  "palette.scryerDefault": "Scryer Varsayılanı",
  "palette.slate": "Arduvaz",
  "palette.ocean": "Okyanus",
  "palette.forest": "Orman",
  "palette.plum": "Erik",
  "palette.ember": "Kor",
  "palette.graphite": "Grafit",
  "palette.papyrus": "Papirüs",
  "palette.terminal": "Terminal",
  "palette.choose": "Renk paleti seçin",
  "palette.saveFailed":
    "Görünümünüz kaydedilemedi. Önceki seçiminiz geri yüklendi.",
  "titleDelete.refusal.selection": "Yinelenen olmadan yapımları seçin.",
  "titleDelete.refusal.busy": "Bir silme işlemi zaten çalışıyor.",
  "titleDelete.refusal.preview": "Silme önizlemesini yenileyip onaylayın.",
  "titleDelete.refusal.confirmation": "Silmeyi onaylamak için DELETE yazın.",
  "titleDelete.refusal.boundary":
    "Yapım klasörü kökün kendisi değil, bir kitaplık kökünün içinde olmalıdır.",
  "titleDelete.refusal.ownership":
    "Klasör sahipliği doğrulanamadı. Dosyalar korundu.",
  "titleDelete.refusal.layout":
    "Klasörü veya içeriğini tek bir yapım olarak silmek güvenli değil.",
  "titleDelete.refusal.unavailable":
    "Bir kitaplık kökü kullanılamıyor. Erişimi geri getirip yeniden önizleyin.",
  "titleDelete.refusal.outsideRoots":
    "Dosya yolu yapılandırılmış tüm kitaplık köklerinin dışında. Kitaplık köklerini veya yapım klasörünü düzeltip yeniden önizleyin.",
  "queue.attention.downloadPasswordRetry":
    "Bir indirme parolası yeniden denemesi uzlaştırmayı bekliyor. İstemcide iş artık yoksa bu indirmeyi kaldırın.",
  "titleDelete.refusal.recycle":
    "Yapım silindi, ancak bazı geri dönüşüm girdileri temizlenemedi.",
  "titleDelete.refusal.retry":
    "Katalog temizliği başarısız oldu. Yeniden denemeden önce yeni bir önizleme alın.",
  "settings.downloadClientHttpDownloadDir": "İndirme klasörü",
  "settings.downloadClientHttpDownloadDirHelp":
    "Biten dosyaların ve kısmi dosyalarının yazıldığı yer, Scryer'ın gördüğü biçimiyle. Scryer bu indiricinin kuyruğunu bunun içindeki bir .scryer-http klasöründe tutar.",
  "settings.downloadClientHttpMaxConcurrentDownloads": "Eş zamanlı indirmeler",
  "settings.downloadClientHttpMaxConcurrentDownloadsHelp":
    "Aynı anda kaç sürümün indirileceği (1 ile 8 arası).",
  "settings.downloadClientHttpMaxConnectionsPerHost":
    "Ana makine başına bağlantı",
  "settings.downloadClientHttpMaxConnectionsPerHostHelp":
    "Aynı sunucudan aynı anda kaç indirmenin veri alabileceği (1 ile 8 arası).",
  "settings.downloadClientHttpBandwidthLimit": "Bant genişliği sınırı (KiB/s)",
  "settings.downloadClientHttpBandwidthLimitHelp":
    "Bu makineye indirmeyi sınırlar; bu istemcinin tüm indirmeleri tarafından paylaşılır. Boş veya 0 sınırsız demektir.",
  "settings.downloadClientTorboxApiKey": "API belirteci",
  "settings.downloadClientTorboxApiKeyHelp": "TorBox hesabının API belirteci.",
  "settings.downloadClientTorboxCachedOnly": "Yalnızca önbellektekiler",
  "settings.downloadClientTorboxCachedOnlyHelp":
    "TorBox'ın önbelleğinde henüz olmayan indirmeleri reddet.",
  "httpRelease.refusal.filePathInvalid":
    "Bu indirmedeki bir dosyanın yolu indirme klasörünün içine kaydedilemiyor.",
  "httpRelease.refusal.tooManyFiles":
    "Bu indirmede bir indirmenin tutabileceğinden fazla dosya var.",
  "httpRelease.refusal.linkKeyInvalid":
    "Bu indirmedeki bir dosyanın kullanılabilir bir bağlantı başvurusu yok.",
  "httpRelease.refusal.linkSourceUnavailable":
    "Bu indirmedeki bir dosya, bu indiricinin alamayacağı bir bağlantı gerektiriyor.",
  "httpRelease.refusal.linkRefused":
    "Sunucu bir dosyanın indirme bağlantılarını reddetmeyi sürdürdü.",
  "httpRelease.refusal.linkUnavailable":
    "Bir dosya için hiçbir indirme bağlantısı kullanılabilir hale gelmedi.",
  "httpRelease.refusal.diskFull": "Bir dosya indirilirken diskte yer kalmadı.",
  "error.reason.TORBOX_TOKEN_REJECTED": "TorBox API belirtecini reddetti.",
  "error.reason.TORBOX_PLAN_RESTRICTED": "TorBox planı bu özelliği içermiyor.",
  "error.reason.TORBOX_ACTIVE_LIMIT":
    "TorBox hesabı etkin indirme sınırına ulaştı.",
  "error.reason.TORBOX_COOLDOWN_LIMIT":
    "TorBox hesabı bekleme süresinde ve henüz yeni indirme kabul etmiyor.",
  "error.reason.TORBOX_MONTHLY_LIMIT":
    "TorBox hesabı aylık indirme sınırına ulaştı.",
  "error.reason.TORBOX_HOURLY_LIMIT":
    "Yeni TorBox indirmeleri için saatlik sınıra ulaşıldı.",
  "error.reason.TORBOX_DOWNLOAD_TOO_LARGE":
    "Bu indirme TorBox planının izin verdiğinden büyük.",
  "error.reason.TORBOX_NOT_CACHED":
    "Bu indirme TorBox'ın önbelleğinde yok ve bu istemci yalnızca önbellekteki indirmeleri kabul ediyor.",
  "error.reason.TORBOX_INVALID_TORRENT": "TorBox torrenti okuyamadı.",
  "error.reason.TORBOX_INVALID_NZB": "NZB okunamadı.",
  "error.reason.TORBOX_DUPLICATE_ITEM": "Bu indirme zaten TorBox hesabında.",
  "error.reason.TORBOX_ITEM_NOT_FOUND": "Bu öğe TorBox'ta yok.",
  "error.reason.TORBOX_LINK_OFFLINE": "TorBox indirme bağlantısı çevrim dışı.",
  "error.reason.TORBOX_RATE_LIMITED":
    "TorBox istekleri kabul etme sıklığını sınırlıyor.",
  "error.reason.TORBOX_UNAVAILABLE": "TorBox kullanılamıyor.",
  "error.reason.TORBOX_FILE_INFECTED":
    "TorBox bu indirmedeki bir dosyayı virüslü olarak işaretledi.",
  "error.reason.TORBOX_FILE_ZIPPED":
    "TorBox bu indirmedeki bir dosyayı yalnızca zip arşivi olarak sunuyor.",
  "error.reason.TORBOX_NO_VIDEO_FILE":
    "Bu TorBox indirmesinde video dosyası yok.",
  "error.reason.TORBOX_REMOTE_FAILED":
    "TorBox bu indirmenin başarısız olduğunu bildiriyor.",
  "error.reason.TORBOX_ITEM_MISSING": "Bu indirme artık TorBox'ta yok.",
  "error.reason.TORBOX_STALLED": "Bu indirme TorBox'ta takıldı.",
  "error.reason.TORBOX_FILE_PATHS_UNUSABLE":
    "Bu TorBox indirmesindeki dosya adları bu sisteme kaydedilemiyor.",
  "error.reason.TORBOX_SOURCE_MISSING":
    "Bu sürümün TorBox'a gönderilecek magnet bağlantısı, torrent dosyası veya NZB'si yok.",
  "error.reason.TORBOX_ACTION_UNSUPPORTED":
    "TorBox bu indirme için bu eylemi desteklemiyor.",
  "error.reason.TORBOX_JOB_NOT_FOUND":
    "Bu TorBox istemcisinde böyle bir indirme yok.",
  "error.reason.TORBOX_TOKEN_REQUIRED":
    "TorBox istemcisinin API belirteci yok.",
  "error.reason.TORBOX_ACCOUNT_TOO_LARGE":
    "TorBox hesabı, Scryer'ın yeni bir indirmeyi karşılaştırdığından fazla öğe içeriyor. TorBox'ta bazı öğeleri kaldırın.",
  "settings.publicUrlTitle": "Genel URL",
  "settings.publicUrlHelp":
    "İnsanların ve hizmetlerin Scryer'a ulaşmak için kullandığı adres, örneğin https://scryer.example.com. Hesap bağlama ve OAuth bir değişikliği hemen kullanır; geçiş anahtarları ise Scryer yeniden başladıktan sonra kullanır.",
  "settings.publicUrlLabel": "Genel URL",
  "settings.publicUrlEnvironmentLocked":
    "SCRYER_PUBLIC_URL tarafından ayarlanmış. Düzenlemek için ortam değişkenini değiştirin.",
  "settings.publicUrlInvalid":
    "Yapılandırılmış genel URL geçersiz ve kullanılmıyor: {{error}}",
  "settings.publicUrlError.invalid_url":
    "https://scryer.example.com gibi mutlak bir http veya https URL'si girin.",
  "settings.publicUrlError.wildcard_host":
    "Genel URL bir joker karakter değil, tek bir ana makine belirtmelidir.",
  "settings.publicUrlError.credentials":
    "Genel URL kullanıcı adı veya parola içermemelidir.",
  "settings.publicUrlError.query_or_fragment":
    "Genel URL sorgu dizesi veya parça içermemelidir.",
  "settings.publicUrlError.path_not_allowed":
    "Scryer kökte sunulduğu için genel URL bir yol içermemelidir.",
  "settings.publicUrlError.path_mismatch":
    "Genel URL yolu boş olmalı ya da Scryer'ın sunulduğu temel yolla eşleşmelidir.",
  "settings.publicUrlError.environment_locked":
    "Genel URL SCRYER_PUBLIC_URL tarafından ayarlanmış ve burada değiştirilemez.",
  "settings.publicUrlError.save_and_reset":
    "Bir genel URL kaydedin ya da temizleyin, ikisini birden değil.",
  "settings.publicUrlError.passkey_acknowledgement_required":
    "Bu değişiklik kayıtlı geçiş anahtarlarının çalışmasını durdurur. Kaydetmek için onaylayın.",
  "settings.publicUrlPasskeyRestart":
    "Geçiş anahtarları genel URL değişikliğini Scryer yeniden başladıktan sonra alır.",
  "settings.publicUrlClear": "Genel URL'yi temizle",
  "settings.publicUrlSaved": "Genel URL kaydedildi.",
  "settings.publicUrlLoadError": "Genel URL yüklenemedi.",
  "settings.publicUrlSaveError": "Genel URL kaydedilemedi.",
  "settings.publicUrlEffectiveValues": "Geçerli değerler",
  "settings.publicUrlColumnSetting": "Ayar",
  "settings.publicUrlColumnValue": "Değer",
  "settings.publicUrlColumnSource": "Kaynak",
  "settings.publicUrlEffective": "Genel URL",
  "settings.publicUrlBasePath": "Temel yol",
  "settings.publicUrlBindAddress": "Dinleme adresi",
  "settings.publicUrlBindPending": "Yeniden başlatmadan sonraki dinleme adresi",
  "settings.networkGroupTitle": "Ağ",
  "settings.networkTitle": "Scryer'a kimler ulaşabilir",
  "settings.networkHelp":
    "Scryer'ı yalnızca bu bilgisayarın mı yoksa ağınızdaki diğer bilgisayarların da mı açabileceğini seçin. Değişiklikler Scryer yeniden başladıktan sonra geçerli olur.",
  "settings.networkAdvanced": "Gelişmiş",
  "settings.networkCustom": "Bu bilgisayardaki belirli bir adres",
  "settings.networkCustomLabel": "IP adresi",
  "settings.networkCustomHelp":
    "Bu bilgisayara ait bir IP adresi girin, örneğin ağınızdaki adresi. Scryer mevcut bağlantı noktasını korur.",
  "settings.networkPinnedEnvironment":
    "Scryer'ın başlatma yapılandırmasındaki SCRYER_BIND bu ayarı geçersiz kıldığı için bu denetimler devre dışı. cargo xtask serve ile başlatılan geliştirme çalıştırmaları bunu otomatik olarak ayarlar. Adresi başlatma yapılandırmanızda değiştirip Scryer'ı yeniden başlatın ya da burada yönetmek için geçersiz kılmayı kaldırın.",
  "settings.networkPinnedContainer":
    "Ağ erişimi kapsayıcınızın yayımladığı bağlantı noktalarına göre belirlenir, bu yüzden burada değiştirilemez.",
  "settings.networkClear": "Varsayılanı kullan",
  "settings.networkSaved": "Ağ erişimi kaydedildi.",
  "settings.networkLoadError": "Ağ erişimi yüklenemedi.",
  "settings.networkSaveError": "Ağ erişimi kaydedilemedi.",
  "settings.networkPendingSource": "Yeniden başlatmadan sonra",
  "settings.networkRestartPending":
    "Scryer yeniden başladıktan sonra şu adreste dinleyecek: {{address}}.",
  "settings.networkRestartNow": "Şimdi yeniden başlat",
  "settings.networkRestarting": "Scryer yeniden başlatılıyor…",
  "settings.networkRestartUnreachable":
    "Scryer 45 saniyedir yanıt vermedi. Ona kimlerin ulaşabileceğini değiştirdiyseniz yeni adresinden açın ({{address}}) ya da sunucu çıktısını denetleyin.",
  "settings.networkRestartFailed": "Scryer yeniden başlatılamadı.",
  "settings.networkFallbackTitle":
    "Scryer yapılandırılmış adres yerine şu adreste dinliyor: {{address}}.",
  "settings.networkFallback.unbindable":
    "Scryer şu adresi kullanamadı: {{address}}. Bu yüzden yalnızca bu bilgisayardan erişilebilir kaldı. Adresin bu bilgisayara ait olduğunu denetleyip yeniden seçin.",
  "settings.networkFallback.storedInvalid":
    "Kayıtlı ağ adresi geçerli değil, bu yüzden Scryer varsayılanını kullandı. Değiştirmek için yeniden seçin.",
  "settings.networkFallback.storedUnreadable":
    "Kayıtlı ağ adresi okunamadı, bu yüzden Scryer varsayılanını kullandı. Değiştirmek için yeniden seçin.",
  "settings.publicUrlTrustedProxies": "Güvenilen proksiler",
  "settings.publicUrlPasskeyRpId": "Geçiş anahtarı bağlı taraf kimliği",
  "settings.publicUrlPasskeyRpOrigin": "Geçiş anahtarı kaynağı",
  "settings.publicUrlNotSet": "Ayarlanmadı",
  "settings.publicUrlSourceEnvironment": "Ortam",
  "settings.publicUrlSourceSettings": "Kayıtlı ayarlar",
  "settings.publicUrlSourceDefault": "Varsayılan",
  "settings.publicUrlSourcePublicUrl": "Genel URL",
  "settings.publicUrlPasskeyWarningTitle":
    "Mevcut geçiş anahtarları çalışmayı durduracak",
  "settings.publicUrlPasskeyWarningChanged":
    "Geçiş anahtarları şu alan için kayıtlı: {{rpId}}. Bir sonraki yeniden başlatmadan sonra geçiş anahtarları şu alana taşınır: {{nextRpId}}. Mevcut her geçiş anahtarıyla oturum açma durur.",
  "settings.publicUrlPasskeyWarningDisabled":
    "Geçiş anahtarları şu alan için kayıtlı: {{rpId}}. Bu genel URL geçiş anahtarı taşıyamaz (bir https alan adı ya da localhost gerekir), bu yüzden bir sonraki yeniden başlatmadan sonra geçiş anahtarları kapanır ve mevcut her geçiş anahtarıyla oturum açma durur.",
  "settings.publicUrlPasskeyWarningCounts":
    "Geçiş anahtarı olan kullanıcılar: {{users}}. İkinci faktör olarak kimlik doğrulayıcı uygulaması olmayanlar: {{passkeyOnly}}. Bu kullanıcılar kilitlenecek: faktörleri sıfırlanana kadar hiç oturum açamazlar.",
  "settings.publicUrlPasskeyWarningCountsUnknown":
    "Scryer kayıtlı geçiş anahtarlarını sayamadı; bazı kullanıcıların kilitleneceğini varsayın.",
  "settings.publicUrlPasskeyWarningRecovery":
    "Erişimi geri getirmek için hâlâ oturum açabilen bir yönetici “{{users}}” sayfasını açıp kilitlenen her kullanıcı için “{{reset}}” seçeneğini kullanabilir; ya da genel URL'yi geri alıp Scryer'ı yeniden başlatın; ya da kurtarma yöneticisi olarak oturum açmak için Scryer'ı SCRYER_RECOVERY_ADMIN_PASSWORD ile başlatın.",
  "settings.publicUrlPasskeyWarningConfirm": "Yine de kaydet",
  "settings.pluginSettings": "Eklenti ayarları",
  "settings.pluginSettingsLoadFailed": "Eklenti ayarları yüklenemedi.",
  "settings.pluginSettingsLoading": "Eklenti ayarları yükleniyor…",
  "settings.additionalArchivePasswords": "Ek parolalar",
  "settings.additionalArchivePasswordsHelp":
    "Her satıra bir parola. Yalnızca bir arşiv parola istediğinde denenir.",
  "settings.pluginSecretSaved":
    "Bir değer kayıtlı. Yerine yenisini girin veya temizleyin.",
  "settings.showEnteredPasswords": "Girilen parolaları göster",
  "settings.hideEnteredPasswords": "Girilen parolaları gizle",
  "settings.pluginSettingsSaveFailed": "Eklenti ayarları kaydedilemedi.",
  "settings.regoValidationUnavailable":
    "Doğrulama kullanılamıyor. Bağlantınızı denetleyip yeniden kaydetmeyi deneyin.",
  "settings.regoValidationFailed":
    "Kural doğrulaması başarısız oldu. Hataları gösterin.",
  "settings.regoFileAvailability":
    "Yalnızca medya bilgisi olan içe aktarılmış bir dosya puanlanırken kullanılabilir. Sürüm aramalarında input.file null olur; alanlarını okumadan önce bunu denetleyin.",
  "settings.regoExtraAvailability":
    "İndeksleyicinin sağladığı öznitelikler. Anahtarlar indeksleyiciye göre değişir ve önerilmez.",
  "settings.regoSnippetLabel": "Kod parçası",
  "settings.regoHelper.blockScore":
    "Standart engelleme cezasını (-10000) döndürür. Diğer puanlama girdileri bu cezayı yine de dengeleyebilir.",
  "settings.regoHelper.sizeGib": "Bayt sayısını gibibayta (GiB) çevirir.",
  "settings.regoHelper.langMatches":
    "Bir dil kodunu başka bir kodla veya desteklenen bir dil takma adıyla karşılaştırır.",
  "settings.regoHelper.normalizeSource":
    "Bir kaynak etiketini normalleştirir, örneğin webdl'yi WEB-DL'ye.",
  "settings.regoHelper.normalizeCodec":
    "Bir kodek etiketini normalleştirir, örneğin x265'i H.265'e.",
  "settings.regoHelper.lower": "Bir dizeyi küçük harfe çevirir.",
  "settings.regoHelper.upper": "Bir dizeyi büyük harfe çevirir.",
  "settings.regoHelper.count":
    "Bir dizi, küme veya nesnedeki öğeleri ya da bir dizedeki karakterleri sayar.",
  "settings.regoHelper.objectGet":
    "Bir nesne anahtarını okur, yoksa varsayılanı döndürür. İstek ve yaşam döngüsü kurallarında adlandırılmış bir giriş bilgisi kullanın.",
  "settings.regoHelper.startsWith":
    "Bir dizenin bir önekle başlayıp başlamadığını döndürür.",
  "settings.regoSnippet.scoreEntry":
    "Bir sürüm koşulu eşleştiğinde adlandırılmış bir puan ayarlaması ekleyin.",
  "settings.regoSnippet.tagScore":
    "Bir yapım etiketi için puan ayarlaması ekleyin. Etiket ve puan yer tutucularını değiştirin.",
  "settings.regoSnippet.nullableField":
    "Küçük harfli adını karşılaştırmadan önce bir sürüm grubu olup olmadığını denetleyin.",
  "settings.regoSnippet.denyRequest":
    "Yetişkin içerik bilgisi doğru olduğunda bir isteği reddedin.",
  "settings.regoSnippet.manualRequest":
    "Son onay sayısı bir eşiğe ulaştığında elle inceleme isteyin.",
  "settings.regoHelper.daysSince":
    "Bir RFC3339 zaman damgası ile değerlendirme zamanı arasındaki tam gün sayısı. Yalnızca yaşam döngüsü kuralları.",
  "settings.regoSnippet.unmonitorTagged":
    "Bir etiket taşıyan bir öğenin takibini bırakın.",
  "settings.regoSnippet.tagAfterDays":
    "Belirli bir gün sayısından önce eklenmiş bir öğeyi etiketleyin.",
  "settings.regoSnippet.setProfile":
    "Büyük yapımları adlandırılmış bir kalite profiline taşıyın.",
  "settings.trustedProxiesTitle": "Hız sınırlaması için güvenilen proksiler",
  "settings.trustedProxiesHelp":
    "Hız sınırlaması için istemcileri tanımlarken X-Forwarded-For başlığına yalnızca bu proksi adreslerinden güvenin. Bu, oturum açma kurallarını, yerel erişimi veya hız sınırı muafiyetlerini değiştirmez. Değişiklikler hemen uygulanır.",
  "settings.trustedProxiesAddresses":
    "IPv4, IPv6 veya CIDR adresleri (her satıra bir tane ya da virgülle ayrılmış)",
  "settings.trustedProxiesEmptyHelp":
    "Boş bir listeyi kaydetmek hiçbir proksiye güvenmemek demektir. Kayıtlı ayarlar SCRYER_RATE_LIMIT_TRUSTED_PROXY_IPS değerini geçersiz kılar.",
  "settings.trustedProxiesSavedSource": "Kaynak: kayıtlı ayarlar",
  "settings.trustedProxiesEnvironmentSource":
    "Kaynak: ortam (varsayılan olarak güvenilen proksi yok)",
  "settings.trustedProxiesReset": "Ortamı/varsayılanı kullan",
  "settings.trustedProxiesSaved": "Güvenilen proksi ilkesi uygulandı.",
  "settings.trustedProxiesLoadError": "Güvenilen proksi ayarları yüklenemedi.",
  "settings.trustedProxiesSaveError":
    "Güvenilen proksi ayarları kaydedilemedi.",
  "mediaInfo.discIntactImport":
    "Disk görüntüsü tek bir dosya olarak içe aktarılır. Bölümler için hazırlanmış her başlığı açıkça eşleyin.",
  "mediaInfo.discReviewRequired": "Disk analizinin incelenmesi gerekiyor",
  "mediaInfo.discImportMovie": "Filmi içe aktar",
  "mediaInfo.discSkip": "Atla (atanmamış)",
  "mediaInfo.discAutomaticChoice": "Otomatik en uzun başlık",
  "mediaInfo.discFolderImport":
    "Bu Blu-ray klasörünün hangi başlığının film olduğunu seçin. Yalnızca o başlık içe aktarılır.",
  "mediaInfo.discFolderTranscodingOff":
    "Bu sunucuda dönüştürme kullanılamıyor, bu yüzden burada disk başlığı seçilemez.",
  "mediaInfo.discFolderHeld":
    "Otomatik içe aktarma bu diski bekletiyor: {{reason}}",
  "mediaInfo.discFolderAutomatic": "Otomatik seçim",
  "mediaInfo.discFolderMoreTitles":
    "Diskin {{count}} başlığından {{shown}} tanesi film olacak kadar uzun; geri kalanlar listelenmiyor.",
  "mediaInfo.discFolderTitleFacts":
    "Bölümler {{chapters}} · Klipler {{clips}} · Açılar {{angles}}",
  "mediaInfo.discFolderAudio": "Ses: {{tracks}}",
  "mediaInfo.discFolderSubtitles": "Altyazılar: {{languages}}",
  "mediaInfo.discFolderDolbyVision": "Dolby Vision",
  "mediaInfo.discFolderSameClips": "{{titles}} ile aynı klipleri oynatır",
  "mediaInfo.discFolderFullestStreams":
    "Otomatik içe aktarmanın kopyaladığı en eksiksiz akış listesi",
  "mediaInfo.discAudioOtherCodec": "Diğer kodek",
  "mediaInfo.discAudioLayout.MONO": "Mono",
  "mediaInfo.discAudioLayout.STEREO": "Stereo",
  "mediaInfo.discAudioLayout.MULTI_CHANNEL": "Çok kanallı",
  "mediaInfo.discAudioLayout.STEREO_AND_MULTI_CHANNEL": "Stereo + çok kanallı",
  "mediaInfo.discNoTitles":
    "Desteklenen disk başlığı bulunamadı. Kaynak yerinde kalacak.",
  "scoring.mandatoryRejection": "Zorunlu gereksinim karşılanmadı",
  "scoring.finalScoreRejection": "Son puan reddedildi",
  "label.ready": "Hazır",
  "label.moreInfo": "Daha fazla bilgi",
  "label.search": "Ara",
  "label.autoSearch": "Otomatik arama",
  "label.interactiveSearch": "Etkileşimli arama",
  "label.interactive": "Etkileşimli",
  "label.searching": "Aranıyor",
  "help.autoSearchTooltip":
    "Bu öğe için otomatik ara ve eşleşen en son sürümü kuyruğa ekle.",
  "help.interactiveSearchTooltip":
    "Bu öğe için şimdi ara ve kuyruğa ekleneceği seçmek için sürüm seçiciyi aç.",
  "series.searchSeason": "Sezon paketi ara",
  "help.seasonSearchTooltip":
    "İndeksleyicilerde bu sezon için bir sezon paketi sürümü arayın.",
  "series.interactiveSearchSeason": "Sezonu ara",
  "help.seasonInteractiveSearchTooltip":
    "Bu sezonun tamamını şimdi arayın ve kuyruğa eklenecek sürümü seçin.",
  "label.refresh": "Yenile",
  "label.loadMore": "Daha fazla yükle",
  "label.refreshing": "Yenileniyor…",
  "label.retry": "Yeniden dene",
  "label.save": "Kaydet",
  "label.saving": "Kaydediliyor…",
  "label.loading": "Yükleniyor…",
  "label.moveUp": "Yukarı taşı",
  "label.moveDown": "Aşağı taşı",
  "label.update": "Güncelle",
  "label.name": "Ad",
  "label.load": "Yükle",
  "label.edit": "Düzenle",
  "label.delete": "Sil",
  "label.account": "Hesap",
  "label.actions": "Eylemler",
  "label.advanced": "Gelişmiş",
  "label.custom": "Özel",
  "label.create": "Oluştur",
  "label.cancel": "İptal",
  "folderBrowser.selectPath": "Yol seç",
  "folderBrowser.go": "Git",
  "folderBrowser.descriptionFileOrFolder":
    "Scryer ana makinesindeki yollara göz atın ve bir dosya veya klasör seçin.",
  "folderBrowser.descriptionFile":
    "Scryer ana makinesindeki yollara göz atın ve bir dosya seçin.",
  "folderBrowser.descriptionFolder":
    "Scryer ana makinesindeki yollara göz atın ve bir klasör seçin.",
  "folderBrowser.loading": "Klasörler yükleniyor",
  "folderBrowser.emptyFilesAndFolders": "Dosya veya alt dizin yok",
  "folderBrowser.emptyFolders": "Alt dizin yok",
  "folderBrowser.error": "Yola göz atılamadı.",
  "folderBrowser.browseRoot": "/ dizinine göz at",
  "folderBrowser.selectFolder": "Klasör seç",
  "folderBrowser.newFolder": "Yeni klasör",
  "folderBrowser.newFolderName": "Klasör adı",
  "folderBrowser.create": "Oluştur",
  "folderBrowser.newFolderFailed": "Klasör oluşturulamadı.",
  "label.discard": "Değişiklikleri at",
  "label.clear": "Temizle",
  "label.add": "Ekle",
  "label.remove": "Kaldır",
  "label.yes": "Evet",
  "label.no": "Hayır",
  "label.filter": "Filtre",
  "label.filterOptions": "Filtre seçenekleri",
  "label.noMatchingOptions": "Eşleşen seçenek yok",
  "label.filters": "Filtreler",
  "label.enabled": "Etkin",
  "label.disabled": "Devre dışı",
  "label.createEnabled": "Etkin oluştur",
  "label.createDisabled": "Devre dışı oluştur",
  "unit.seconds": "saniye",
  "label.enable": "Etkinleştir",
  "label.disable": "Devre dışı bırak",
  "label.version": "Sürüm",
  "label.type": "Tür",
  "label.title": "Başlık",
  "label.status": "Durum",
  "label.duration": "Süre",
  "label.output": "Çıktı",
  "label.testConnection": "Bağlantıyı test et",
  "external.openOn": "{{site}} üzerinde aç",
  "label.unknown": "Bilinmiyor",
  "label.multiEpisodePack": "Çok bölümlü paket",
  "label.multiEpisodePackHint":
    "Bu sürüm aradığınız bölümden fazlasını kapsıyor.",
  "label.unchanged": "Değişmedi",
  "label.deleting": "Siliniyor…",
  "label.default": "varsayılan",
  "label.language": "Dil",
  "label.movies": "Filmler",
  "label.series": "Diziler",
  "label.anime": "Anime",
  "label.unknownType": "bilinmeyen tür",
  "label.yearUnknown": "yıl bilinmiyor",
  "label.noArt": "görsel yok",
  "label.none": "Hiçbiri",
  "nav.dashboard": "Pano",
  "nav.movies": "Filmler",
  "nav.series": "Diziler",
  "nav.anime": "Anime",
  "nav.discovery": "Keşfet",
  "nav.activity": "Etkinlik",
  "nav.calendar": "Takvim",
  "nav.settings": "Ayarlar",
  "nav.library": "Kitaplık",
  "nav.catalog": "Katalog",
  "nav.import": "İçe aktar",
  "nav.logs": "Günlükler",
  "nav.serviceLogs": "Hizmet günlükleri",
  "nav.auditLogs": "Denetim günlükleri",
  "nav.users": "Kullanıcılar",
  "nav.securityAccess": "Güvenlik ve erişim",
  "nav.mobileTitle": "Scryer gezinmesi",
  "nav.mobileDescription": "Ana Scryer gezinmesi",
  "nav.mobileTrigger": "Gezinmeyi aç",
  "nav.group.overview": "Genel bakış",
  "nav.group.catalogs": "Kataloglar",
  "nav.group.discover": "Keşfet",
  "nav.group.requests": "İstekler",
  "nav.group.automation": "Otomasyon",
  "nav.group.integrations": "Entegrasyonlar",
  "nav.group.system": "Sistem",
  "nav.group.more": "Diğer",
  "dashboard.commandDescription": "İşlemlere genel bakış",
  "dashboard.greetingMorning": "Günaydın, {{name}}",
  "dashboard.greetingAfternoon": "İyi günler, {{name}}",
  "dashboard.greetingEvening": "İyi akşamlar, {{name}}",
  "dashboard.attentionCount": "{{count}} öğe ilgi bekliyor",
  "dashboard.attentionCountOne": "1 öğe ilgi bekliyor",
  "dashboard.allClear": "Her şey sorunsuz çalışıyor.",
  "dashboard.sourceRequests": "istekler",
  "dashboard.sourceImports": "içe aktarmalar",
  "dashboard.sourcePlugins": "eklentiler",
  "dashboard.sourceIndexers": "indeksleyiciler",
  "dashboard.pluginUpdateCount": "{{count}} eklenti güncellemesi",
  "dashboard.pluginUpdateCountOne": "1 eklenti güncellemesi",
  "dashboard.pluginBreaking": "Uyumsuz değişiklik",
  "dashboard.pluginUpdateAll": "Tümünü güncelle",
  "dashboard.pluginManage": "Yönet",
  "dashboard.statLibrary": "Kitaplık",
  "dashboard.statWindow": "24 sa",
  "dashboard.metricMovies": "film",
  "dashboard.metricSeries": "dizi",
  "dashboard.metricAnime": "anime",
  "dashboard.metricQueued": "kuyrukta",
  "dashboard.metricUpgrades": "yükseltme",
  "dashboard.metricImported": "içe aktarıldı",
  "dashboard.metricFailed": "başarısız",
  "dashboard.deltaHint": "Önceki 24 saate göre değişim",
  "dashboard.manualImports": "Elle içe aktarmalar",
  "dashboard.recentlyImported": "Son içe aktarılanlar",
  "dashboard.storage": "Depolama",
  "dashboard.activeQueue": "Etkin kuyruk",
  "dashboard.viewAll": "Tümü",
  "dashboard.approveRequest": "Onayla: {{name}}",
  "dashboard.dismissRequest": "Reddet: {{name}}",
  "dashboard.upgradeBadge": "Yükseltme",
  "dashboard.newImportBadge": "Yeni içe aktarma",
  "dashboard.emptyRequests": "Bekleyen istek yok.",
  "dashboard.emptyImports": "İlgi bekleyen içe aktarma yok.",
  "dashboard.emptyImported": "Henüz hiçbir şey içe aktarılmadı.",
  "dashboard.emptyIndexers": "Yapılandırılmış indeksleyici yok.",
  "dashboard.emptyClients": "Yapılandırılmış indirme istemcisi yok.",
  "dashboard.emptyStorage": "Yapılandırılmış kök klasör yok.",
  "dashboard.emptyQueue": "İndirilen bir şey yok.",
  "dashboard.columnIndexer": "İndeksleyici",
  "dashboard.columnSearch": "Arama",
  "dashboard.columnGrab": "Alma",
  "dashboard.columnFail": "Hata",
  "dashboard.columnQuota": "Kota",
  "dashboard.columnStatus": "Durum",
  "dashboard.columnClient": "İstemci",
  "dashboard.columnActive": "Etkin",
  "dashboard.columnQueue": "Kuyruk",
  "dashboard.healthCount": "{{healthy}}/{{total}} sağlıklı",
  "dashboard.erroringCount": "{{count}} hata veriyor",
  "dashboard.erroringCountOne": "1 hata veriyor",
  "dashboard.downCount": "{{count}} çalışmıyor",
  "dashboard.downCountOne": "1 çalışmıyor",
  "dashboard.unmetered": "Sınırsız",
  "dashboard.statusOk": "Tamam",
  "dashboard.statusError": "Hata",
  "dashboard.rootCount": "{{count}} kök",
  "dashboard.rootCountOne": "1 kök",
  "dashboard.storageFree": "{{size}} boş",
  "dashboard.storageCaveatDockerDesktop":
    "Docker Desktop bu klasör için Mac'in ana diskini bildiriyor. Gerçek boş alan farklı olabilir.",
  "dashboard.storageUnavailable": "Kullanım bilgisi yok",
  "dashboard.storageUsage": "{{used}}/{{total}} TiB",
  "dashboard.storageLibrarySize": "Bu kitaplıkta {{size}}",
  "dashboard.storageRootSize": "Burada {{size}}",
  "dashboard.storageRingHint":
    "Bu klasör diskin %{{folder}} kadarını tutuyor. Disk %{{disk}} dolu.",
  "dashboard.tagLow": "DÜŞÜK",
  "dashboard.tagCrit": "KRİTİK",
  "dashboard.queueCount": "{{count}} etkin",
  "dashboard.queueCountOne": "1 etkin",
  "dashboard.columnType": "Tür",
  "dashboard.requestedBy": "İsteyenler: {{names}}",
  "dashboard.panel.stats": "Bir bakışta",
  "dashboard.panel.statsDescription":
    "Kitaplık boyutu ve son 24 saatteki almalar ile içe aktarmalar.",
  "dashboard.panel.requestsDescription":
    "Onay bekleyen istekler, en eskisi önce.",
  "dashboard.panel.manualImportsDescription":
    "Kendiliğinden içe aktarılamayan indirmeler.",
  "dashboard.panel.recentlyImportedDescription":
    "Kitaplığa eklenen en son yapımlar ve bölümler.",
  "dashboard.panel.indexersDescription":
    "İndeksleyici sağlığı, aramalar, almalar ve API kotası.",
  "dashboard.panel.downloadClientsDescription":
    "İndirme istemcisi sağlığı ve canlı etkinlik.",
  "dashboard.panel.storageDescription": "Her kök klasörde kullanılan alan.",
  "dashboard.panel.activeQueueDescription":
    "Şu anda ne indiriliyor ve ne kadar kaldı.",
  "dashboard.recycleBin": "Silinmeyi bekleyenler",
  "dashboard.panel.recycleBinDescription":
    "Önümüzdeki 72 saat içinde kalıcı olarak silinecek geri dönüşüm kutusu dosyaları, süresi geçmiş öğeler dahil.",
  "dashboard.recycleBinEmpty":
    "Önümüzdeki 72 saat içinde silinecek geri dönüşüm kutusu öğesi yok.",
  "dashboard.recycleBinWindow": "Önümüzdeki 72 saat",
  "dashboard.recycleBinDueNow": "Şimdi",
  "dashboard.recycleBinDueIn": "{{hours}} sa içinde",
  "dashboard.lifecycleUpcoming": "Yaklaşan yaşam döngüsü eylemleri",
  "dashboard.panel.lifecycleUpcomingDescription":
    "Etkin yaşam döngüsü kurallarının yakında yapacağı eylemler, en yakını önce. Farklı eylemleri izlemek için bunu birden fazla kez ekleyin.",
  "dashboard.lifecycleUpcomingEmpty":
    "Hiçbir etkin yaşam döngüsü kuralının yaklaşan bir eylemi yok.",
  "dashboard.lifecycleUpcomingEmptyFiltered":
    "Hiçbir etkin yaşam döngüsü kuralının bu eylemlerden yaklaşan biri yok.",
  "dashboard.lifecycleUpcomingOff":
    "Yaşam döngüsü kuralları bu kurulumda kapalı, bu yüzden yaklaşan eylem yok.",
  "dashboard.lifecycleUpcomingPaused": "Eylemler duraklatıldı",
  "dashboard.lifecycleUpcomingSettingsDescription":
    "Bu panelin hangi eylemleri izleyeceğini ve adını seçin.",
  "dashboard.lifecycleUpcomingName": "Panel adı",
  "dashboard.lifecycleUpcomingAllActions": "Tüm eylemler",
  "dashboard.layout.edit": "Panoyu düzenle",
  "dashboard.layout.editing": "Pano düzenleniyor",
  "dashboard.layout.editHint":
    "Panelleri taşımak için sürükleyin, yeniden boyutlandırmak için bir kenarı veya köşeyi sürükleyin.",
  "dashboard.layout.editHintStacked":
    "Panelleri yeniden sıralamak için sürükleyin.",
  "dashboard.layout.panels": "Paneller",
  "dashboard.layout.reset": "Varsayılana sıfırla",
  "dashboard.layout.resetConfirmTitle": "Pano sıfırlansın mı?",
  "dashboard.layout.resetConfirmDescription":
    "Her ekran boyutu varsayılan düzene döner. Kayıtlı düzeniniz kaldırılır.",
  "dashboard.layout.unsavedTitle": "Kaydedilmemiş pano değişiklikleri",
  "dashboard.layout.unsavedDescription":
    "Panoyu kaydetmeden yeniden düzenlediniz. Çıkıp bu değişiklikler atılsın mı?",
  "dashboard.layout.trayTitle": "Pano panelleri",
  "dashboard.layout.trayDescription":
    "Bir paneli panoya sürükleyin ya da sona ekleyin.",
  "dashboard.layout.placed": "Panoda",
  "dashboard.layout.addPanel": "Ekle: {{name}}",
  "dashboard.layout.dragPanel": "Panoya sürükle: {{name}}",
  "dashboard.layout.movePanel": "Taşı: {{name}}",
  "dashboard.layout.removePanel": "Kaldır: {{name}}",
  "dashboard.layout.configurePanel": "Yapılandır: {{name}}",
  "dashboard.layout.applyPanelSettings": "Uygula",
  "dashboard.layout.empty": "Panoda panel yok. Eklemek için Paneller'i açın.",
  "dashboard.layout.saved": "Pano düzeni kaydedildi.",
  "dashboard.layout.saveFailed": "Pano düzeni kaydedilemedi.",
  "dashboard.layout.resetDone": "Pano varsayılan düzene sıfırlandı.",
  "dashboard.layout.resetFailed": "Pano düzeni sıfırlanamadı.",
  "dashboard.layout.refusal.columnsOutOfRange":
    "Bu düzen sunucunun kabul etmediği bir sütun sayısı kullanıyor.",
  "dashboard.layout.refusal.tooManyPanels":
    "Bu düzende sunucunun izin verdiğinden fazla panel var.",
  "dashboard.layout.refusal.panelIdInvalid":
    "Bu düzen sunucunun tanımadığı bir paneli belirtiyor.",
  "dashboard.layout.refusal.panelIdDuplicate":
    "Bu düzen aynı paneli iki kez yerleştiriyor.",
  "dashboard.layout.refusal.outsideGrid":
    "Bu düzendeki bir panel ızgaranın dışında.",
  "dashboard.layout.refusal.sizeInvalid":
    "Bu düzendeki bir panelin genişliği veya yüksekliği yok.",
  "dashboard.layout.refusal.panelSettingsInvalid":
    "Bu düzendeki bir panelin ayarları sunucunun saklayamayacağı türden.",
  "discovery.failedToLoad": "Keşif yüklenemedi",
  "discovery.featured": "Öne çıkanlar",
  "discovery.add": "Ekle",
  "discovery.request": "İste",
  "discovery.requested": "İstendi",
  "discovery.openFilters": "Filtreleri aç",
  "discovery.closeFilters": "Filtreleri kapat",
  "discovery.filters": "Filtreler",
  "discovery.contentType": "İçerik türü",
  "discovery.type.movies": "Filmler",
  "discovery.type.series": "Diziler",
  "discovery.type.anime": "Anime",
  "discovery.genres": "Türler",
  "discovery.selectGenres": "Tür seçin...",
  "discovery.tags": "Etiketler",
  "discovery.selectTags": "Etiket seçin...",
  "discovery.emptyTitle": "Henüz keşif öğesi yok",
  "discovery.emptyDescription":
    "Eşitleme veri aldığında keşif akışları burada görünecek.",
  "discovery.clearAll": "Tümünü temizle",
  "discovery.releaseYear": "Çıkış yılı",
  "discovery.studio": "Stüdyo",
  "discovery.section.newOnStreaming": "Yayın platformlarında yeni",
  "discovery.section.newOnPhysical": "Blu-ray'de yeni",
  "discovery.section.allTimeFavorites": "Tüm zamanların favorileri",
  "discovery.section.rightNow": "Şu anda",
  "discovery.section.fromYourTaste": "Zevkinize göre",
  "discovery.section.fromYourWatchlist": "İzleme listenizden",
  "discovery.section.almostComplete": "Neredeyse tamam",
  "discovery.section.nextAnimeSeason": "Sonraki anime sezonu",
  "discovery.section.popularInAnime": "Animede popüler",
  "discovery.section.thisSeasonInAnime": "Bu sezon animede",
  "discovery.section.comingSoonMovies": "Yakında: Filmler",
  "discovery.section.comingSoonSeries": "Yakında: Diziler",
  "discovery.section.topRatedForYou": "Sizin için en yüksek puanlılar",
  "discovery.section.topRated": "En yüksek puanlılar",
  "discovery.section.recommended": "Önerilenler",
  "discovery.notInterested": "İlgilenmiyorum",
  "discovery.hiddenTitles": "Gizlenen yapımlar",
  "discovery.showHidden": "Gizlenenleri göster",
  "discovery.updatePending": "Güncelleme bekliyor",
  "discovery.updatePendingHint":
    "Yeni kitaplık değişiklikleri sonraki eşitlemeden sonra görünecek.",
  "settings.profile": "Profil",
  "settings.general": "Genel",
  "settings.backups": "Yedekler",
  "settings.enableFormLogin": "Oturum açmayı etkinleştir",
  "settings.securityLoginSettings": "Oturum açma ayarları",
  "settings.securityPasswordMinLength": "En kısa parola uzunluğu",
  "settings.securitySessionDuration": "Oturumun geçerlilik süresi",
  "settings.securitySessionDurationInvalid":
    "Oturum süresi 1 ile 365 gün arasında bir tam sayı olmalıdır.",
  "settings.securityPasswordMinLengthInvalid":
    "En kısa parola uzunluğu en az {{min}} olmalıdır.",
  "settings.openMediaServers": "Medya sunucularını aç",
  "settings.securitySkipLocalIps": "Yerel IP'ler için atla",
  "settings.securitySkipLocalIpsHelp":
    "Etkinleştirildiğinde 10.0.0.0/8, 172.16.0.0/12 veya 192.168.0.0/16 adreslerinden gelenler oturum açmadan Scryer'a erişebilir.",
  "settings.securityMcpEnabled": "MCP sunucusuna izin ver",
  "settings.securityMcpEnabledHelp":
    "Kodlama ajanlarının Scryer'ın becerilerini bir API anahtarıyla /mcp adresinde MCP üzerinden kullanmasına izin verir. Kapalıyken her MCP isteği reddedilir; API anahtarları GraphQL API'siyle çalışmaya devam eder.",
  "settings.securityMcpEnvOverride":
    "SCRYER_MCP_ENABLED ayarlanmış ve MCP sunucusunun yanıt verip vermeyeceğine o karar veriyor. Kayıtlı seçim, değişken kaldırıldıktan sonra uygulanır.",
  "settings.securityLocalTrust": "Yerel ağ güveni",
  "settings.securityLocalTrustHelp":
    "Açık yönetici modu ve Yerel IP'ler için atla, bir isteğe geldiği adres nedeniyle güvenir. Bu ayarlar o güveni daraltır.",
  "settings.securityLocalTrustProxyWarning":
    "İstemci adreslerini iletmeyen bir ters proksinin arkasında güvenli değildir. O durumda her istek proksinin yerel adresinden gelir ve oturum açmayı atlar.",
  "settings.securityAuthlessProxyWarning":
    "Oturum açma olmadan Scryer yerel bir adresten gelen herkesi kabul eder. İstemci adreslerini iletmeyen bir ters proksinin arkasında her ziyaretçi proksinin yerel adresinden gelir ve tam erişim elde eder.",
  "settings.securityRestrictLocalTrustToProxies":
    "İletilen adreslere yalnızca güvenilen proksilerden güven",
  "settings.securityRestrictLocalTrustToProxiesHelp":
    "Açıkken listelenen bir güvenilen proksi yalnızca yerel bir istemci adresi ilettiğinde yerel sayılır ve başka herhangi bir arayandan gelen iletme başlıklarına güvenilmez. Doğrudan bağlanan yerel arayanlar yine yerel sayılır. En az bir güvenilen proksi gerektirir.",
  "settings.securityLocalTrustAllowedHosts": "İzin verilen ana makine adları",
  "settings.securityLocalTrustAllowedHostsHelp":
    "Adresleri nedeniyle güvenilen istekler bir IP adresi, localhost, genel URL'nin ana makinesi ya da bu ana makine adlarından birini belirtmelidir. Bu, DNS yeniden bağlamayı engeller. Her satıra bir ad; denetimi kapatmak için boş bırakın.",
  "settings.securityMfaConfigStepUp":
    "Yapılandırma değişiklikleri için ek MFA doğrulaması iste",
  "settings.securityMfaConfigStepUpHelp":
    "Etkinleştirildiğinde sistem ve medya türü yapılandırma değişiklikleri yakın zamanda yapılmış bir MFA doğrulaması gerektirir.",
  "settings.securityMfaPasswordLogin": "Parolayla oturum açmada MFA iste",
  "settings.securityMfaPasswordLoginHelp":
    "Etkinleştirildiğinde Scryer kullanıcı adı ve parolasıyla oturum açma tek kullanımlık bir kod gerektirir. Geçiş anahtarları değişmez.",
  "settings.securityTotpJellyfinLogin": "Jellyfin ile oturum açmada MFA iste",
  "settings.securityTotpJellyfinLoginHelp":
    "Etkinleştirildiğinde Jellyfin parolasının aktarıldığı oturum açma, kullanıcının kayıtlı Scryer geçiş anahtarını veya kimlik doğrulayıcı faktörünü gerektirir.",
  "settings.securitySavedPreference": "Kayıtlı tercih",
  "settings.securityEffectiveMode": "Geçerli çalışma modu",
  "settings.securityOverrideTitle": "Dağıtım geçersiz kılması etkin",
  "settings.securityOverrideDescription":
    "Ortam yapılandırması şu anda kayıtlı tercihi geçersiz kılıyor. Farklı bir çalışma modu için dağıtım yapılandırmasını değiştirip Scryer'ı yeniden başlatın.",
  "settings.securityOverrideReason": "Geçersiz kılma kaynağı: {{override}}",
  "settings.securityModeEnabled": "Form ile oturum açma etkin",
  "settings.securityModeDisabled": "Açık yönetici modu",
  "settings.securityConfirmTitle": "Form ile oturum açma etkinleştirilsin mi?",
  "settings.securityConfirmDescription":
    "Scryer oturum açmayı zorunlu tutmaya başlamadan önce parolanızı girin.",
  "settings.securityConfirmPassword": "Parola",
  "settings.securityConfirmAction": "Etkinleştir",
  "settings.securitySetAdminPasswordTitle": "Yönetici parolasını ayarla",
  "settings.securitySetAdminPasswordDescription":
    "Hesabınızın henüz parolası yok. Şimdi bir parola seçin, Scryer oturum açmayı onunla etkinleştirecek.",
  "settings.securitySetAdminPasswordAction": "Parolayı ayarla ve etkinleştir",
  "settings.securitySetAdminPasswordMinLength": "En az {{count}} karakter.",
  "settings.securityPasswordTooShort":
    "Parola en az {{count}} karakter olmalıdır.",
  "settings.securityDisableConfirmTitle":
    "Form ile oturum açma devre dışı bırakılsın mı?",
  "settings.securityDisableConfirmDescription":
    "Scryer yeniden yüklendikten sonra açık yönetici moduna dönecek.",
  "settings.securityDisableConfirmAction": "Devre dışı bırak",
  "settings.securityCredentialsInvalid": "Geçersiz parola.",
  "settings.securityCredentialsInsufficient": "Bu hesap ayarları yönetemez.",
  "settings.mfaStepUpTitle": "Ayarları açmak için doğrulayın",
  "settings.securityAccessControl": "Erişim denetimi",
  "profile.apiKeyMfaTitle": "API anahtarı oluşturmak için doğrulayın",
  "profile.apiKeyMfaDescription":
    "API anahtarınızı oluşturmaya devam etmek için bir kimlik doğrulayıcı veya kurtarma kodu girin.",
  "profile.apiKeyMfaCode": "Kimlik doğrulayıcı veya kurtarma kodu",
  "settings.mfaStepUpDescription":
    "Yapılandırma ayarlarını görüntülemeden veya değiştirmeden önce bir kimlik doğrulayıcı kodu girin.",
  "settings.mfaStepUpSubmit": "Devam et",
  "settings.mfaStepUpVerifying": "Doğrulanıyor...",
  "settings.mfaStepUpVerified": "Ayarlara erişim doğrulandı.",
  "settings.mfaStepUpFailed": "Bu kod doğrulanamadı. Yeniden deneyin.",
  "settings.mfaStepUpRequiredAgain":
    "Ayarlar doğrulamanızın süresi doldu. Devam etmek için yeni bir kimlik doğrulayıcı kodu girin.",
  "settings.mfaStepUpPolicyLoadFailed": "Ayarlar doğrulama durumu yüklenemedi",
  "settings.mfaStepUpPolicyLoadFailedDescription":
    "Yapılandırma ayarlarını görüntülemeden veya değiştirmeden önce yeniden deneyin.",
  "settings.mfaStepUpPolicyRetry": "Yeniden dene",
  "settings.securityEnabledSuccess": "Form ile oturum açma etkinleştirildi.",
  "settings.securityDisabledSuccess":
    "Form ile oturum açma devre dışı bırakıldı. Açık yönetici moduna yeniden yükleniyor…",
  "settings.securityPreferenceSaved": "Güvenlik tercihi kaydedildi.",
  "settings.securityLoadFailed": "Güvenlik ayarları yüklenemedi.",
  "settings.securitySaveFailed": "Güvenlik ayarları kaydedilemedi.",
  "settings.externalAuthLoginEnabled": "Oturum açma etkin",
  "settings.mediaServerLoginRequiresFormLogin":
    "Medya sunucusuyla oturum açmayı etkinleştirmeden önce form ile oturum açmayı etkinleştirin.",
  "settings.openSecuritySettings": "Güvenlik ayarlarını aç",
  "settings.externalAuthLinkingEnabled": "Bağlama etkin",
  "settings.externalAccountInvites": "Dış hesap davetleri",
  "settings.externalAccountInviteRequired":
    "Bir kullanıcı ve medya sunucusu hesabı seçin.",
  "settings.externalAccountInviteCreated": "Dış hesap daveti oluşturuldu.",
  "settings.externalAccountInviteFailed": "Dış hesap daveti oluşturulamadı.",
  "settings.mediaServerUser": "Medya sunucusu kullanıcısı",
  "settings.mediaServerUserSearchPlaceholder":
    "Medya sunucusu kullanıcılarını ara",
  "settings.mediaServerUserSearchFailed":
    "Medya sunucusu kullanıcı araması başarısız oldu.",
  "settings.mediaServerUserPickerEmpty":
    "Medya sunucusu kullanıcısı bulunamadı.",
  "settings.mediaServerUserPickerServerEmpty":
    "Bu sunucuda kullanıcı bulunamadı.",
  "settings.previousExternalAccountInvites": "Önceki davetler",
  "settings.noExternalAccountInvites": "Henüz dış hesap daveti yok.",
  "settings.externalAccountInviteStatusDisabled": "Devre dışı",
  "settings.externalAccountInviteStatusLoggedIn": "Oturum açtı",
  "settings.externalAccountInviteStatusPending": "Bekliyor",
  "settings.externalAccountInviteStatusActive": "Etkin",
  "settings.externalAccountInviteProviderUser": "Sağlayıcı kullanıcısı",
  "settings.externalAccountInviteCreatedAt": "Oluşturulma",
  "settings.externalAccountInviteLastLogin": "Son oturum açma",
  "settings.provider": "Sağlayıcı",
  "settings.createInvite": "Davet oluştur",
  "settings.users": "Kullanıcılar",
  "settings.indexers": "İndeksleyiciler",
  "settings.indexerSearch": "İndeksleyici araması",
  "settings.indexerClients": "İstemci yönetimi",
  "indexerClients.endpoints": "Uç noktalar",
  "indexerClients.existing": "İndeksleyici istemcileri",
  "indexerClients.none": "Henüz indeksleyici istemcisi yok.",
  "indexerClients.key": "Anahtar",
  "indexerClients.protocol.newznab": "Newznab",
  "indexerClients.protocol.torznab": "Torznab",
  "indexerClients.rotateConfirmTitle": "“{{name}}” için anahtar yenilensin mi?",
  "indexerClients.revokeConfirmTitle":
    "“{{name}}” için anahtar iptal edilsin mi?",
  "indexerClients.mfaTitle":
    "İndeksleyici istemcilerini değiştirmek için doğrulayın",
  "indexerClients.mfaDescription":
    "İndeksleyici istemcilerini değiştirmeye devam etmek için bir kimlik doğrulayıcı veya kurtarma kodu girin.",
  "indexerClients.secretOnce":
    "Bu anahtarı şimdi kaydedin. Yeniden gösterilmeyecek.",
  "indexerClients.apiKey": "API anahtarı",
  "indexerClients.keyActive": "Anahtar etkin",
  "indexerClients.keyRevoked": "Anahtar iptal edildi",
  "indexerClients.lastUsed": "Son kullanım",
  "indexerClients.never": "Hiç",
  "indexerClients.outcome.caps": "Yetenekler yanıtı hazırlandı",
  "indexerClients.outcome.search": "Arama yanıtı hazırlandı",
  "indexerClients.outcome.partial": "Kısmi arama yanıtı hazırlandı",
  "indexerClients.outcome.artifact": "İndirme alındı",
  "indexerClients.outcome.refused": "İstek reddedildi",
  "indexerClients.outcome.unavailable": "İstek geçici olarak kullanılamıyor",
  "indexerClients.outcome.failed": "İstek başarısız oldu",
  "indexerClients.outcome.unknown": "Sonuç bilinmiyor",
  "indexerClients.edit": "İstemciyi düzenle",
  "indexerClients.rotate": "Anahtarı yenile",
  "indexerClients.revoke": "Anahtarı iptal et",
  "indexerClients.create": "İstemci oluştur",
  "indexerClients.name": "İstemci adı",
  "indexerClients.protocols": "İzin verilen protokoller",
  "indexerClients.grants": "İzin verilen indeksleyiciler",
  "indexerClients.allCategories": "Bu indeksleyicide tüm kategorilere izin ver",
  "indexerClients.grantAll": "Her indeksleyiciye izin ver",
  "indexerClients.grantIndexer": "İndeksleyici",
  "indexerClients.granted": "İzin verildi",
  "indexerClients.grantAllCategories": "Tüm kategoriler",
  "indexerClients.enableRequiresKey":
    "Bu istemciyi etkinleştirmeden önce anahtarı yenileyin.",
  "indexerClients.error.enableRequiresKey":
    "Bu istemcinin anahtarı iptal edildi. Etkinleştirmeden önce anahtarı yenileyin.",
  "indexerClients.categories": "İzin verilen kategoriler",
  "indexerClients.noCategories":
    "Kategori seçilmedi: bu indeksleyici istemciye hiç sonuç döndürmeyecek.",
  "indexerClients.save": "İstemciyi kaydet",
  "indexerClients.keyChangeWarning":
    "Mevcut anahtar ve alma bağlantıları hemen çalışmayı durduracak. Erişimi geri getirmek için aracı yeni anahtarla güncelleyin.",
  "indexerClients.error.session":
    "İndeksleyici istemcilerini yönetmek için hesabınızla oturum açın. Yerel IP'ler için oturum açmayı atlamak istemci anahtarlarını kapsamaz.",
  "indexerClients.error.permissions":
    "İndeksleyici istemcilerini yönetmek için uygulamanın tüm izinleri gerekir.",
  "indexerClients.error.key":
    "İstemci anahtarı geçersiz, iptal edilmiş ya da devre dışı.",
  "indexerClients.error.unavailable":
    "İndeksleyici istemcisi yönetimi kullanılamıyor.",
  "indexerClients.error.missing":
    "Bu istemci artık yok. İstemci listesini yenileyin.",
  "indexerClients.error.changed":
    "Bu istemci değişti. Kaydetmeden önce istemci listesini yenileyip istemciyi yeniden açın.",
  "indexerClients.error.name":
    "Denetim karakteri içermeyen, 1 ile 120 bayt arasında bir istemci adı girin.",
  "indexerClients.error.grant":
    "Mevcut indeksleyicileri tek tek ve birer kez, geçerli kategori kısıtlamalarıyla seçin.",
  "indexerClients.error.revision": "Bu istemcinin revizyon kapasitesi tükendi.",
  "settings.proxies": "Proksiler",
  "settings.proxyUsername": "Kullanıcı adı",
  "settings.proxyPassword": "Parola",
  "settings.proxyCredentialsStored": "Kimlik bilgileri ayarlandı",
  "settings.proxyCredentialUnchanged": "Değişmedi",
  "settings.proxyClearCredentials": "Kayıtlı kimlik bilgilerini temizle",
  "settings.proxyCredentialsHelp":
    "Kimlik bilgileri şifrelenmiş olarak saklanır ve bir daha gösterilmez. Proksi kimlik bilgisi gerektirmiyorsa ikisini de boş bırakın.",
  "settings.proxyCredentialsStoredHelp":
    "Bu proksi için kimlik bilgileri kayıtlı. Korumak için alanları boş bırakın ya da değiştirmek için yeni değerler yazın.",
  "settings.proxyRemoteDns": "DNS'i proksi üzerinde çözümle",
  "settings.proxyRemoteDnsHelp":
    "DNS'i proksi üzerinde çözümlemek socks5h davranışıdır: hedef ana makine adlarını bu makine yerine proksi arar.",
  "settings.proxiesHelp":
    "Proksiler, atandıkları indeksleyicilerin ve indirme istemcilerinin trafiğini taşır. Çözücü tarayıcı sınamalarını yanıtlar, standart proksi bir HTTP veya SOCKS atlamasıdır, tünel ise kendi aktarımını kurar.",
  "settings.proxyFamilySolver": "Çözücü",
  "settings.proxyFamilyStandard": "Standart",
  "settings.proxyFamilyTunnel": "Tünel",
  "settings.proxyFamilyOther": "Diğer",
  "settings.proxyHealth": "Sağlık",
  "settings.proxyLastError": "Son hata",
  "settings.proxyHealthHealthy": "Sağlıklı",
  "settings.proxyHealthUnhealthy": "Sağlıksız",
  "settings.proxyEmpty": "Yapılandırılmış proksi yok.",
  "settings.proxyTest": "Test et",
  "settings.proxyTestTitle": "Test et: {{name}}",
  "settings.proxyTestUrl": "Test URL'si",
  "settings.proxyTestDescription":
    "Bu URL'yi kayıtlı proksi üzerinden alın ve uç noktanın bildirdiği genel IP'yi gösterin.",
  "settings.proxyTestSolverDescription":
    "Çözücüden bu URL'yi almasını isteyin ve giden IP'sini gösterin. Bu, almayı denetler ama sınama çözmeyi veya diğer Scryer trafiğinin kullandığı yolu doğrulamaz.",
  "settings.proxyTestRunning": "Giden bağlantı test ediliyor…",
  "settings.proxyTestExitIp": "Proksi çıkış IP'si",
  "settings.proxyTestSolverIp": "Çözücü çıkış IP'si",
  "settings.proxyTestNoIp": "Yanıt tanınabilir bir IP içermiyordu.",
  "settings.proxyTimeout": "Zaman aşımı",
  "settings.proxyCreateNew": "Proksi bağla",
  "settings.proxyCreate": "Proksi oluştur",
  "settings.proxyUpdate": "Proksiyi güncelle",
  "settings.proxyDeleteConfirmDescription": "Proksi silinsin mi: {{name}}?",
  "settings.proxyValidation": "Bir ad ve temel URL gerekli.",
  "settings.proxyEndpoint": "Uç nokta",
  "settings.proxyEndpointHelp":
    "ssh://host:port. Boş bırakırsanız 22 numaralı bağlantı noktası kullanılır.",
  "settings.proxyAssignment": "Proksi",
  "settings.proxyDirect": "Doğrudan (proksi yok)",
  "settings.proxyMissing": "Eksik proksi",
  "settings.proxyMissingHelp": "Atanan proksi bulunamadı.",
  "settings.proxyDisabledHelp": "Atanan proksi devre dışı.",
  "settings.proxyDisabledSuffix": "(devre dışı)",
  "settings.proxyClearPassword": "Kayıtlı parolayı temizle",
  "settings.proxyTunnelAuthHelp":
    "SSH bir kullanıcı adı ve bir Ed25519 veya ML-DSA özel anahtarı gerektirir. Parolayla kimlik doğrulama desteklenmez.",
  "settings.proxyPrivateKey": "Özel anahtar",
  "settings.proxyPrivateKeyHelp":
    "Ed25519 ve ML-DSA (ssh-mldsa44-ed25519) özel anahtarları desteklenir; `ssh-keygen -t mldsa44-ed25519` (OpenSSH 10.6 veya daha yeni) ya da `ssh-keygen -t ed25519` ile bir anahtar oluşturup OpenSSH özel anahtarını yapıştırın",
  "settings.proxyPrivateKeyStored": "Özel anahtar ayarlandı",
  "settings.proxyPrivateKeyUnchanged":
    "Bir özel anahtar kayıtlı. Değiştirmek için yenisini yapıştırın.",
  "settings.proxyClearPrivateKey": "Kayıtlı özel anahtarı temizle",
  "settings.proxyPrivateKeyPassphrase": "Anahtar parolası",
  "settings.proxyPrivateKeyPassphraseHelp":
    "Yalnızca özel anahtar parolayla korunuyorsa gerekir.",
  "settings.proxyHostKey": "Ana makine anahtarı",
  "settings.proxyHostKeyPinnedAt": "Sabitlenme: {{time}}.",
  "settings.proxyHostKeyUnpinned":
    "Henüz sabitlenmedi. İlk başarılı bağlantı sunucunun ana makine anahtarını sabitler.",
  "settings.proxyHostKeyReset": "Ana makine anahtarını sıfırla",
  "settings.proxyHostKeyResetDescription":
    "Sabitlenmiş ana makine anahtarını unutun. Sonraki bağlantı sunucunun sunduğu anahtara güvenip onu sabitler, bu yüzden bunu yalnızca sunucunun anahtarının gerçekten değiştiğini biliyorsanız yapın.",
  "settings.proxyValidationTunnelUsername":
    "Tünel için bir kullanıcı adı gerekir.",
  "settings.proxyValidationTunnelAuth":
    "SSH tüneli için bir Ed25519 veya ML-DSA özel anahtarı gerekir.",
  "settings.downloadClientProxyHelp":
    "Her tür proksi atanabilir. Sınama çözücünün, istekleri bir eklenti misafiri tarafından yapılmayan yerel bir istemci üzerinde etkisi yoktur.",
  "status.proxyCreated": "Proksi oluşturuldu.",
  "status.proxyUpdated": "Proksi güncellendi.",
  "status.proxyDeleted": "Proksi silindi: {{name}}.",
  "status.proxyTestPassed": "Proksi testi başarılı.",
  "status.proxyTestFailed": "Proksi testi başarısız oldu.",
  "status.editingProxy": "Proksi düzenleniyor: {{name}}.",
  "status.proxyHostKeyReset":
    "Ana makine anahtarı sıfırlandı: {{name}}. Sonraki bağlantı sunucuyu yeniden sabitler.",
  "settings.proxyEndpointHelpWireguard":
    "wireguard://host:port. Boş bırakırsanız 51820 numaralı bağlantı noktası kullanılır.",
  "settings.proxyPrivateKeyHelpWireguard":
    "WireGuard anahtarları, `wg genkey` çıktısındaki gibi 32 baytlık base64 değerleridir (`=` ile biten 44 karakter)",
  "settings.proxyPeerPublicKey": "Eşin ortak anahtarı",
  "settings.proxyPeerPublicKeyHelp":
    "Sunucunun `[Peer]` bölümündeki `PublicKey` satırı. Ortak anahtar gizli olmadığından tamamı gösterilir.",
  "settings.proxyPresharedKey": "Önceden paylaşılan anahtar",
  "settings.proxyPresharedKeyHelp":
    "İsteğe bağlı. Sunucu kullanıyorsa `PresharedKey` satırı.",
  "settings.proxyPresharedKeyStored": "Önceden paylaşılan anahtar ayarlandı",
  "settings.proxyPresharedKeyUnchanged":
    "Önceden paylaşılan bir anahtar kayıtlı. Değiştirmek için yenisini yapıştırın.",
  "settings.proxyClearPresharedKey":
    "Kayıtlı önceden paylaşılan anahtarı temizle",
  "settings.proxyTunnelAddresses": "Adresler",
  "settings.proxyTunnelAddressesHelp":
    "`[Interface]` bölümündeki `Address` satırı, örneğin 10.6.0.2/32. Her satıra bir tane ya da virgülle ayrılmış.",
  "settings.proxyTunnelDnsServers": "DNS sunucuları",
  "settings.proxyTunnelDnsServersHelp":
    "Tünel üzerinden ulaşılan isteğe bağlı çözümleyiciler, her satıra bir tane ya da virgülle ayrılmış. Hiç yoksa hedeflere IP ile ulaşılmalıdır.",
  "settings.proxyTunnelMtu": "MTU",
  "settings.proxyTunnelMtuHelp":
    "İsteğe bağlı, {{min}} ile {{max}} arasında. Varsayılan değer ({{default}}) için boş bırakın.",
  "settings.proxyTunnelKeepalive": "Canlı tutma",
  "settings.proxyTunnelKeepaliveHelp":
    "İsteğe bağlı, saniye cinsinden. Varsayılan değer ({{default}}) için boş bırakın ya da canlı tutmayı kapatmak için 0 girin.",
  "settings.proxyTunnelPublicKey": "Bu tünelin ortak anahtarı",
  "settings.proxyTunnelPublicKeyHelp":
    "Bunu sunucunun `[Peer]` bölümüne `PublicKey` satırı olarak yapıştırın.",
  "settings.proxyTunnelPublicKeyPending":
    "Özel anahtar kaydedildikten sonra saklanır.",
  "settings.proxyTunnelPublicKeyCopy": "Kopyala",
  "settings.proxyImportConfig": "WireGuard yapılandırmasını içe aktar",
  "settings.proxyImportConfigHelp":
    "VPN sağlayıcınızın verdiği yapılandırmanın tamamını yapıştırın ya da .conf dosyasını seçin; aşağıdaki alanlar ondan doldurulur. Her alan kendi başına yapıştırılan tek bir satırı da kabul eder.",
  "settings.proxyImportConfigApply": "Formu doldur",
  "settings.proxyImportConfigFile": "Dosya seç",
  "status.proxyImportConfigFilled":
    "Form WireGuard yapılandırmasından dolduruldu.",
  "status.proxyImportConfigUnreadable":
    "Bu bir WireGuard yapılandırmasına benzemiyor.",
  "status.proxyImportConfigFirstPeer":
    "Yapılandırmada {{count}} eş var; yalnızca ilki içe aktarıldı.",
  "status.proxyImportConfigIgnored":
    "Tünel proksisinin kullanmadığı alanlar yok sayıldı: {{keys}}.",
  "settings.proxyValidationWireguardPrivateKey":
    "WireGuard için bir özel anahtar gerekir.",
  "settings.proxyValidationWireguardPeerPublicKey":
    "WireGuard için eşin ortak anahtarı gerekir.",
  "settings.proxyValidationWireguardAddresses":
    "WireGuard için en az bir arayüz adresi gerekir, örneğin 10.6.0.2/32.",
  "settings.proxyValidationWireguardKeyShape":
    "Şu alan bir WireGuard anahtarına benzemiyor: {{field}}. Anahtarlar, `wg genkey` çıktısındaki gibi 32 baytlık base64 değerleridir (`=` ile biten 44 karakter).",
  "settings.proxyValidationWireguardMtu":
    "Tünel MTU'su {{min}} ile {{max}} arasında olmalıdır.",
  "settings.proxyValidationWireguardKeepalive":
    "Canlı tutma saniye cinsinden bir tam sayıdır; 0 onu kapatır.",
  "status.proxyTunnelPublicKeyCopied": "Ortak anahtar kopyalandı.",
  "settings.qualityProfiles": "Kalite profilleri",
  "settings.downloadClients": "İndirme istemcileri",
  "settings.mediaServers": "Medya sunucuları",
  "settings.downloadClientRouting": "İndirme istemcisi yönlendirmesi",
  "settings.moviesSettings": "Film ayarları",
  "settings.seriesSettings": "Dizi ayarları",
  "settings.animeSettings": "Anime ayarları",
  "facetSettings.general": "Genel",
  "facetSettings.quality": "Kalite",
  "facetSettings.renaming": "Yeniden adlandırma",
  "facetSettings.routing": "Yönlendirme",
  "facetSettings.scoringPersona": "Puanlama kişiliği",
  "facetSettings.scoringPersonaOverrideLabel": "Kişilik geçersiz kılma",
  "facetSettings.scoringPersonaUseDefault": "Profil varsayılanını kullan",
  "facetSettings.scoringBehavior": "Puanlama davranışı",
  "facetSettings.scoringBehaviorHint":
    "Arama sırasında sürümlerin nasıl puanlandığı. Kişiliğe göre belirlenir. Ayrıntılı denetim için kalite profilini düzenleyin.",
  "persona.trait.balanced.source":
    "Kaynak: standart tercihler (BluRay > WEB-DL > WeRip)",
  "persona.trait.balanced.audio": "Ses: dengeli kodek ağırlığı",
  "persona.trait.balanced.x265": "x265: 4K altında cezalandırılır",
  "persona.trait.balanced.size":
    "Dosya boyutu: aşırı büyük dosyalar cezalandırılır",
  "persona.trait.balanced.remux": "Remux: varsayılan olarak öncelik verilmez",
  "persona.trait.balanced.hdr": "HDR: Dolby Vision ve HDR10 ödüllendirilir",
  "persona.trait.audiophile.source":
    "Kaynak: BluRay güçlü biçimde tercih edilir",
  "persona.trait.audiophile.audio":
    "Ses: kayıpsız kodeklere yüksek ağırlık (TrueHD, DTS-X, FLAC)",
  "persona.trait.audiophile.x265":
    "x265: 4K altında güçlü biçimde cezalandırılır",
  "persona.trait.audiophile.size": "Dosya boyutu: büyük dosyalar tercih edilir",
  "persona.trait.audiophile.remux": "Remux: çok yüksek bonus",
  "persona.trait.audiophile.hdr": "HDR: Dolby Vision yüksek ödüllendirilir",
  "persona.trait.efficient.source": "Kaynak: WEB-DL ve WEB-Rip tercih edilir",
  "persona.trait.efficient.audio":
    "Ses: kayıplı kodekler kabul edilir (DDP tercih edilir)",
  "persona.trait.efficient.x265": "x265: tüm çözünürlüklerde ödüllendirilir",
  "persona.trait.efficient.size":
    "Dosya boyutu: sıkı kodlamalar tercih edilir, aşırı büyük dosyalar güçlü biçimde cezalandırılır",
  "persona.trait.efficient.remux": "Remux: öncelik verilmez",
  "persona.trait.efficient.hdr": "HDR: standart",
  "persona.trait.compatible.source": "Kaynak: WEB-DL tercih edilir",
  "persona.trait.compatible.audio":
    "Ses: geniş cihaz desteği için DDP ve AAC'ye öncelik verilir",
  "persona.trait.compatible.x265": "x265: H.264, H.265'e tercih edilir",
  "persona.trait.compatible.size":
    "Dosya boyutu: aşırı büyük dosyalar cezalandırılır",
  "persona.trait.compatible.remux": "Remux: öncelik verilmez",
  "persona.trait.compatible.hdr":
    "HDR: Dolby Vision cezalandırılır (uyumluluk riski)",
  "settings.moviesLibrarySettings": "Film medya ayarları",
  "settings.seriesLibrarySettings": "Dizi medya ayarları",
  "libraryFilter.all": "Tüm kitaplıklar",
  "libraryFilter.selectedCount": "{{count}} kitaplık",
  "settings.librariesLabel": "Kitaplıklar",
  "settings.libraryNameLabel": "Kitaplık adı",
  "settings.libraryNamePlaceholder": "Çocuklar",
  "settings.libraryNewButton": "Yeni kitaplık",
  "settings.librarySaveAndScanButton": "Kaydet ve tara",
  "settings.librarySaveOnlyButton": "Yalnızca kaydet",
  "settings.libraryDeleteButton": "Kitaplığı sil",
  "settings.libraryDeleteConfirm":
    "Silinsin mi: {{name}}? Diskteki medya dosyaları kaldırılmayacak.",
  "settings.libraryRemoveRootsTitle": "Kök klasörleri kaldır",
  "settings.libraryRemoveRootsConfirm":
    "Kaldırılacak yol: {{paths}}. Bu işlem altındaki her yapımı da katalogdan kaldırır. Diskteki medya dosyaları kaldırılmayacak.",
  "settings.libraryRemoveRootsEntry": "{{path}} ({{count}} yapım)",
  "settings.libraryRemoveRootsEntry.one": "{{path}} ({{count}} yapım)",
  "settings.libraryRootsRemovedTitles":
    "Kitaplık kaydedildi. Katalogdan kaldırılan yapımlar: {{count}}.",
  "settings.libraryEmpty": "Kullanılabilir kitaplık yok.",
  "settings.libraryCreated": "Kitaplık oluşturuldu.",
  "settings.librarySaved": "Kitaplık kaydedildi.",
  "settings.libraryDeleted": "Kitaplık silindi.",
  "settings.librarySaveFailed": "Kitaplık kaydedilemedi.",
  "settings.libraryDeleteFailed": "Kitaplık silinemedi.",
  "settings.libraryDeleteQueued":
    "Kitaplık siliniyor. Yapımları kaldırılana kadar listede kalır.",
  "settings.libraryDeleteProgressClearing":
    "Yapım kayıtları temizleniyor: {{processed}} / {{total}}",
  "settings.libraryDeleteProgressDeleting":
    "Yapımlar kaldırılıyor: {{processed}} / {{total}}",
  "settings.librarySettingsLoadFailed": "Kitaplık ayarları yüklenemedi.",
  "settings.libraryRequiredAudioLabel": "Gerekli ses",
  "settings.libraryEffectiveAudio": "Geçerli: {{value}}",
  "settings.libraryEffectiveValue": "Geçerli: {{value}}",
  "settings.searchLanguages": "Sürüm arama dilleri",
  "settings.searchLanguagesHelp":
    "Ayrıca aranacak sürüm adları, sırayla. Otomatik aramalar sırayla bunlara başvurur; etkileşimli aramalar hepsini dener.",
  "settings.searchAliases": "Özel sürüm adları",
  "settings.searchAliasesHelp": "Adları noktalı virgülle ayırın",
  "settings.libraryMetadataLanguageLabel": "Üst veri dili",
  "settings.libraryEffectiveMetadataLanguage": "Geçerli: {{value}}",
  "settings.librarySeasonFoldersLabel": "Sezon klasörleri",
  "settings.libraryEffectiveSeasonFolders": "Geçerli: {{value}}",
  "settings.libraryInheritGlobal": "Genel varsayılanı devral",
  "settings.useSeasonFoldersLabel": "Sezon klasörleri kullan",
  "settings.useSeasonFoldersHelp":
    "Bölüm dosyalarını sezon veya özel bölümler klasörüne yerleştirin.",
  "settings.libraryQualityProfileLabel": "Kalite profili",
  "settings.libraryRequestQualityProfilesLabel": "İstek profilleri",
  "settings.libraryRequestQualityProfilesHelp":
    "İsteklerin kitaplığın kalite profilini kullanması için boş bırakın.",
  "settings.libraryInheritFacet": "Katalog varsayılanını devral",
  "settings.libraryCustomRouting": "Özel kitaplık yönlendirmesi",
  "settings.libraryEffectiveProfile": "Geçerli: {{value}}",
  "settings.libraryScoringPersonaLabel": "Puanlama kişiliği",
  "settings.libraryEffectivePersona": "Geçerli: {{value}}",
  "settings.rootFoldersLabel": "Kök klasörler",
  "settings.rootFoldersEmpty":
    "Yapılandırılmış kök klasör yok. En az bir yol ekleyin.",
  "settings.rootFoldersHelp":
    "Kök klasörler medyanın saklandığı üst düzey dizinlerdir. Yeni yapımlar için varsayılan klasör kullanılır.",
  "settings.rootFolderAdd": "Kök klasör ekle",
  "settings.rootFolderEdit": "Kök klasörü düzenle",
  "settings.rootFolderConflict":
    "Bu kök klasör zaten kullanılıyor: {{libraries}}.",
  "settings.rootFolderSetDefault": "Varsayılan yap",
  "settings.rootFolderInvalid": "Geçersiz",
  "settings.rootFolderInvalidTooltip":
    "Scryer bu kök klasöre ana makineden göz atamadı.",
  "settings.rootFolderValidationUnavailable":
    "Kök klasör doğrulaması geçici olarak kullanılamıyor. Kayıtlı yollar geçersiz olarak işaretlenmedi.",
  "settings.unsavedLibraryChangesTitle":
    "Kaydedilmemiş kitaplık değişiklikleri",
  "settings.unsavedLibraryChangesConfirm":
    "Kaydedilmemiş kitaplık değişiklikleriniz atılıp bu sayfadan çıkılsın mı?",
  "settings.libraryScanTitle": "Kitaplık taraması",
  "settings.libraryScanButton": "Kitaplığı tara",
  "settings.libraryScanRunning": "Kitaplık taranıyor…",
  "settings.libraryScanSummary":
    "{{imported}} içe aktarıldı, {{skipped}} atlandı, {{unmatched}} eşleşmedi.",
  "settings.libraryScanFailed": "Kitaplık taraması başarısız oldu.",
  "settings.libraryScanCancel": "İptal",
  "settings.libraryScanRunInBackground": "Arka planda çalıştır",
  "settings.libraryScanCancelFailed": "Kitaplık taraması iptal edilemedi.",
  "settings.libraryScanCanceledSummary":
    "Kitaplık taraması iptal edildi. {{imported}} içe aktarıldı, {{skipped}} atlandı, {{unmatched}} eşleşmedi.",
  "settings.libraryScanToastTitle": "Kitaplık taraması: {{facet}}",
  "settings.libraryScanDiscovering": "Yapımlar bulunuyor…",
  "settings.libraryScanProgressPending": "Keşif bekleniyor…",
  "settings.libraryScanProgressCalculatingTotal": "Toplam hesaplanıyor…",
  "settings.libraryScanProgressScannedCount": "{{count}} tarandı",
  "settings.libraryScanTitleMatch": "Yapım eşleştirme",
  "settings.libraryScanFilesScanned": "Medya analizi",
  "settings.libraryScanNoTitleMatchNeeded": "Yapım eşleştirmesi gerekmiyor",
  "settings.libraryScanNoFilesToScan": "Medya analizi gerekmiyor",
  "settings.libraryScanAlreadyRunning":
    "Kitaplık taraması zaten çalışıyor: {{facet}}.",
  "settings.libraryScanProgressCount": "{{current}} / {{total}}",
  "settings.libraryScanScanningSubtitle":
    "{{count}} yapım bulundu · medya analiz ediliyor…",
  "settings.libraryScanDoneSubtitle": "Tarama tamamlandı · {{count}} yapım",
  "settings.libraryScanIssuesSubtitle":
    "Sorunlarla tamamlandı · {{count}} yapım",
  "settings.libraryScanFailedSubtitle": "Tarama başarısız oldu",
  "settings.libraryScanCanceledSubtitle": "Tarama iptal edildi",
  "settings.libraryScanBadgeDone": "Bitti",
  "settings.libraryScanBadgeReview": "İncele",
  "settings.libraryScanBadgeFailed": "Başarısız",
  "settings.libraryScanBadgeCanceled": "İptal edildi",
  "settings.libraryScanViewTitles": "{{count}} yapımı görüntüle",
  "settings.libraryScanReviewUnmatched": "Eşleşmeyen {{count}} öğeyi incele",
  "jobs.title": "İşler",
  "jobs.schedule": "Zamanlama",
  "jobs.never": "Hiç",
  "jobs.runSummaryCompleted": "Tamamlandı",
  "jobs.runSummaryRunning": "Çalışıyor",
  "jobs.recentRuns": "Son çalıştırmalar",
  "jobs.loadingRecentRuns": "Son çalıştırmalar yükleniyor…",
  "jobs.noRunsYet": "Henüz kaydedilmiş çalıştırma yok.",
  "jobs.healthCheckIssues": "Sağlık denetimi sorunları",
  "jobs.fullHashBackfillFailures": "Sağlaması alınamayan dosyalar",
  "jobs.fullHashBackfillFailuresMore": "…ve listelenmeyen {{count}} tane daha",
  "jobs.nextRunPrefix": "Sonraki çalıştırma: {{value}}",
  "jobs.nothingToDo": "Yapılacak bir şey yok, denetlendi: {{value}}",
  "jobs.startedAt": "Başladı: {{value}}",
  "activity.jobs.queuedAt": "Kuyruğa eklendi: {{value}}",
  "jobs.completedAt": "Tamamlandı: {{value}}",
  "jobs.failedToTrigger": "İş tetiklenemedi",
  "jobs.column.name": "Ad",
  "jobs.column.schedule": "Zamanlama",
  "jobs.column.nextRun": "Sonraki çalıştırma",
  "jobs.column.lastRun": "Son çalıştırma",
  "jobs.column.status": "Durum",
  "jobs.action.run": "Çalıştır",
  "jobs.scheduleReason.SCRIPTS_SCHEDULE_INVALID":
    "Bu zamanlama artık geçerli değil, bu yüzden betik ona göre çalışmayacak. Yeni bir zamanlama seçmek için betiği düzenleyin.",
  "jobs.scheduleReason.unknown":
    "Bu zamanlama değerlendirilemiyor, bu yüzden betik ona göre çalışmayacak.",
  "jobs.action.runNow": "Şimdi çalıştır",
  "jobs.cancelSearchRequested":
    "İptal istendi. Kalan adımlar durmadan önce geçerli arama adımı bitecek.",
  "jobs.cancelSearchNotRunning": "Bu arama artık çalışmıyor.",
  "jobs.cancelSearchFailed": "Arama iptal edilemedi.",
  "jobs.action.runArtworkNow": "Şimdi çalıştır (zamanlamayı geçersiz kıl)",
  "jobs.status.idle": "Boşta",
  "jobs.status.queued": "Kuyrukta",
  "jobs.status.discovering": "Keşfediliyor",
  "jobs.status.running": "Çalışıyor",
  "jobs.status.completed": "Tamamlandı",
  "jobs.status.warning": "Uyarı",
  "jobs.status.failed": "Başarısız",
  "jobs.status.paused": "Duraklatıldı",
  "jobs.status.cancelling": "İptal ediliyor",
  "jobs.status.cancelled": "İptal edildi",
  "jobs.healthCheckReason.ARCHIVE_WORKSPACE_SCRATCH_IN_USE":
    "{{workspaces}} indirme çalışma alanı {{bytes}} bayt çıkarılmış arşiv tutuyor",
  "jobs.healthCheckReason.ARCHIVE_WORKSPACE_EXTRACTIONS_BLOCKED":
    "{{blocked}} indirme her denemede çıkarılamadı; yeniden denemek için içe aktarmalarını tekrarlayın",
  "jobs.healthCheckReason.ARCHIVE_WORKSPACE_UNMARKED_ENTRIES":
    "Kitaplık köklerinin .scry-ex klasörlerindeki {{unmarked}} öğe Scryer tarafından oluşturulmadı ve yerinde bırakıldı",
  "jobs.triggerSource.manual": "Elle",
  "jobs.triggerSource.scheduledStartup": "Zamanlanmış başlangıç",
  "jobs.triggerSource.scheduledInterval": "Zamanlanmış aralık",
  "jobs.triggerSource.scheduledDaily": "Zamanlanmış günlük",
  "jobs.triggerSource.systemInternal": "Sistem içi",
  "jobs.triggerSource.rule": "Kural",
  "jobs.triggerSource.qualityProfile": "Kalite profili",
  "jobs.builtin.title": "İş zamanlaması",
  "jobs.custom.title": "İşleriniz",
  "jobs.custom.description":
    "Bir zamanlamaya göre ya da istendiğinde çalıştırdığınız betikler.",
  "jobs.custom.add": "İş ekle",
  "jobs.custom.addTitle": "İş ekle",
  "jobs.custom.editTitle": "İşi düzenle",
  "jobs.custom.editorDescription":
    "Bir betik yazın ya da diskteki bir betiği gösterin, ardından ne zaman çalışacağını seçin.",
  "jobs.custom.empty":
    "Henüz iş yok. Bir zamanlamaya göre çalıştırmak için bir betik ekleyin.",
  "jobs.custom.edit": "İşi düzenle",
  "jobs.custom.enable": "İşi etkinleştir",
  "jobs.custom.disable": "İşi devre dışı bırak",
  "jobs.custom.disabled": "Devre dışı",
  "jobs.custom.delete": "İşi sil",
  "jobs.custom.capturedOutput": "Yakalanan çıktı",
  "jobs.custom.noOutput": "Henüz çıktısı yakalanan çalıştırma yok.",
  "jobs.custom.started": "Başladı",
  "jobs.custom.duration": "Süre",
  "jobs.custom.exitCode": "Çıkış kodu",
  "deletePreview.counting": "Silinecek dosyalar sayılıyor...",
  "deletePreview.error": "Silme önizlemesi hazırlanamadı.",
  "deletePreview.folderUnknown":
    "Scryer bu yapımın dosyalarını hangi klasörün tuttuğunu belirleyemiyor, bu yüzden diskten hiçbir şey silmeyecek.",
  "deletePreview.removeFromCatalogOnly": "Yalnızca katalogdan kaldır",
  "deletePreview.files": "Dosyalar",
  "deletePreview.media": "Medya",
  "deletePreview.subtitles": "Altyazılar",
  "deletePreview.images": "Görseller",
  "deletePreview.other": "Diğer",
  "deletePreview.folders": "Klasörler",
  "deletePreview.samplePaths": "Örnek yollar",
  "deletePreview.confirmPrompt": "Bu silmeyi onaylamak için DELETE yazın.",
  "settings.movieSettingsSaved": "Film ayarları kaydedildi.",
  "settings.seriesSettingsSaved": "Dizi ayarları kaydedildi.",
  "settings.qualityProfileSection": "Kalite profili",
  "settings.qualityProfileGlobalLabel": "Varsayılan kalite profili (genel)",
  "settings.qualityProfileNameRequired": "Kalite profili adı gerekli.",
  "settings.qualityProfileNameDuplicate":
    "Kalite profili adları benzersiz olmalıdır.",
  "settings.qualityProfileGlobalHelp":
    "Bir kategori geçersiz kılmadığında kullanılır.",
  "settings.qualityProfileOverrideLabel": "Kalite geçersiz kılma: {{category}}",
  "settings.qualityProfileOverridesLabel":
    "Kategori kalite profili geçersiz kılmaları",
  "settings.qualityProfileOverrideHelp":
    "Bu içerik kategorisinde genel varsayılana dönmek için devral seçeneğini kullanın.",
  "settings.qualityProfileInheritLabel": "Genelden devral",
  "settings.qualityProfileInheritNamed": "Genelden devral ({{name}})",
  "settings.qualityProfileCatalogInvalid":
    "Kalite profili kataloğu geçerli JSON değil.",
  "settings.qualityProfileUnknown":
    "Bilinmeyen kalite profili kimliği: “{{id}}”.",
  "settings.qualitySettingsSaved": "Kalite ayarları kaydedildi.",
  "settings.audioLanguagePreferences": "Ses dili tercihleri",
  "settings.audioLanguagePreferencesInfo":
    "Sürümleri hiçbirini reddetmeden ses diline göre sıralayın. Gerekli dillerden farklı olarak, bu dilleri içermeyen bir sürüm daha iyisi yoksa yine alınır ve daha iyisi çıktığında değiştirilir.",
  "settings.libraryAudioLanguagePreferencesHelp":
    "Bu kitaplık için geçersiz kılmalar. Boş bir liste veya devral seçimi katalog varsayılanını kullanır.",
  "settings.audioPreferredLanguages": "Tercih edilen diller",
  "settings.audioPreferredLanguagesHint":
    "Tercih sırasına göre. İlk dili içeren bir sürüm yalnızca ikinciyi içerenden üstte sıralanır, ve böyle devam eder. Hiçbirini içermeyen bir dosya yükseltme hedefi olarak kalır.",
  "settings.audioPreferredMoveUp": "Yukarı taşı: {{language}}",
  "settings.audioPreferredMoveDown": "Aşağı taşı: {{language}}",
  "settings.audioOptionalLanguages": "İsteğe bağlı diller",
  "settings.audioOptionalLanguagesHint":
    "Olsa iyi olur. Aynı kalitedeki sürümler arasında bu dillerden daha fazlasını içeren kazanır.",
  "settings.audioOptionalKeepSearching":
    "İsteğe bağlı diller için aramayı sürdür",
  "settings.audioOptionalKeepSearchingHint":
    "Açıkken isteğe bağlı dilleri eksik olan bir dosya yükseltme hedefi olarak kalır. Kapalıyken böyle sürümler bulunduğunda yine onun yerini alır, ama bunlar için arama yapılmaz.",
  "settings.downloadClientRoutingSaved":
    "İndirme istemcisi yönlendirmesi kaydedildi.",
  "settings.downloadClientRoutingSavedFor":
    "İndirme istemcisi yönlendirmesi kaydedildi: “{{name}}”.",
  "settings.delayProfiles": "Gecikme profilleri",
  "settings.acquisition": "Edinim",
  "settings.acquisitionSaved": "Edinim ayarları kaydedildi.",
  "settings.acquisitionIntro":
    "RSS kalıcı edinim yoludur: aranan her öğe her indeksleyicide bir kez etkin olarak aranır, ardından RSS ile izlenir. Etkin tamamlama ölçülü ve sınırlıdır.",
  "settings.acquisitionEnabled": "Otomatik edinimi etkinleştir",
  "settings.acquisitionEnabledHelp":
    "Arka plan edinim döngüsünü çalıştırır: yakınsama arama taramaları ve RSS eşleştirmesi.",
  "qualityProfile.minUpgradeScoreDelta": "Aynı düzeyde en küçük puan farkı",
  "qualityProfile.minUpgradeScoreDeltaInfo":
    "Aynı kalite düzeyindeki bir sürüm, mevcut dosyanın puanını en az bu kadar geçmelidir.",
  "qualityProfile.minMissingEpisodesForPack": "Paket için en az eksik bölüm",
  "qualityProfile.minMissingEpisodesForPackInfo":
    "Sezon paketi yalnızca sezonun en az bu kadar bölümü eksikse aranır. Varsayılan 2. 1 olduğunda tek bir eksik bölüm için yapılan otomatik arama da bir paket alabilir; bu, zaten sahip olduğunuz bölümleri indirebilir.",
  "qualityProfile.minMissingPercentForSeriesPack":
    "Çok sezonlu paket için en az eksik bölüm (%)",
  "qualityProfile.minMissingPercentForSeriesPackInfo":
    "Çok sezonlu paket yalnızca dizinin bölümlerinin bu yüzdeden fazlası eksikse dikkate alınır. Varsayılan 30. 0 olduğunda herhangi bir eksik bölüm yeterlidir; 100 olduğunda çok sezonlu paketler hiç alınmaz.",
  "settings.acquisitionConvergence": "Yakınsama ve hız ayarı",
  "settings.acquisitionPollIntervalSeconds": "Yoklama aralığı (saniye)",
  "settings.acquisitionPollIntervalSecondsHelp":
    "İndirme istemcilerinin başarısız indirmeler için ne sıklıkla denetleneceği.",
  "settings.acquisitionWalkIntervalSeconds": "Arama turu aralığı (saniye)",
  "settings.acquisitionWalkIntervalSecondsHelp":
    "Kitaplığın eksik ve yükseltilebilir medya için ne sıklıkla denetleneceği ve bir grup yapımın aranacağı. Yapım eklemek, kalite profilini düzenlemek ve benzeri değişiklikler hemen bir tur başlatır. Bir tur hiçbir zaman yoklama aralığından daha sık çalışmaz.",
  "settings.acquisitionWalkIntensity": "Arama turu yoğunluğu",
  "settings.acquisitionWalkIntensityHelp":
    "Arama turunun makinenin ne kadarını kullanabileceği. Normal, 10.000'den fazla öğe eksik ya da kalite sınırının altında olduğunda kendiliğinden Sessiz'e geçer; böylece büyük bir kitaplık arka planda kalır. İstekli hiç geçiş yapmaz.",
  "settings.acquisitionWalkIntensity.QUIET":
    "Sessiz: zamanın yaklaşık onda biri, aynı anda bir yapım",
  "settings.acquisitionWalkIntensity.NORMAL":
    "Normal: zamanın yaklaşık beşte biri, aynı anda iki yapım",
  "settings.acquisitionWalkIntensity.EAGER":
    "İstekli: zamanın yaklaşık yarısı, aynı anda dört yapım",
  "settings.acquisitionMaxScopesPerCycle":
    "Döngü başına değerlendirilecek en fazla öğe",
  "settings.acquisitionMaxScopesPerCycleHelp":
    "Bir tamamlama döngüsü için değerlendirme üst sınırı. Gerçek istek hızını bu sayı değil, indeksleyici hız sınırları belirler.",
  "settings.acquisitionReconvergeDays": "Yeniden yakınsama süresi (gün)",
  "settings.acquisitionReconvergeDaysHelp":
    "0 bunu kapatır (önerilir): yakınsamış öğeler RSS ile izlenir. Yalnızca bir akışın eksik olduğu anlaşıldığında acil durum yeniden denetimi olarak etkinleştirin.",
  "settings.movieAvailability": "Film kullanılabilirliği",
  "settings.libraryMovieAvailabilityDescription":
    "Bu kitaplık için Film medya türünün kullanılabilirlik ayarlarını geçersiz kılın. Her film yine kendi en düşük kullanılabilirliğini ayarlayabilir.",
  "settings.movieAvailabilityFacetDescription":
    "Otomatik aramanın bir filmi aramaya ne zaman başlayacağı. Her film kitaplığı bu ayarları geçersiz kılabilir ve her film kendi en düşük kullanılabilirliğini ayarlayabilir.",
  "settings.movieDefaultAvailability": "Varsayılan en düşük kullanılabilirlik",
  "settings.movieDefaultAvailabilityHelp":
    "Kendi en düşük kullanılabilirliğini ayarlamayan her film için geçerlidir.",
  "settings.movieReleaseMarket": "Çıkış pazarı",
  "settings.movieReleaseMarketHelp":
    "Sinema, dijital ve fiziksel tarihleri seçmek için kullanılan iki harfli ISO-3166 ülke kodu.",
  "settings.movieAvailabilityDelay": "Kullanılabilirlik kaydırması (gün)",
  "settings.movieAvailabilityDelayHelp":
    "Negatif değerler erken edinime izin verir; pozitif değerler onu geciktirir. Sıfır çıkış tarihinde başlar.",
  "settings.movieAvailabilityStatus.available": "Kullanılabilir",
  "settings.movieAvailabilityStatus.waiting": "Bekliyor",
  "settings.movieAvailabilityStatus.unknown": "Bilinmiyor",
  "settings.movieAvailability.known": "Bilinen tarih",
  "settings.movieAvailability.estimated": "Tahmini tarih",
  "settings.movieAvailability.reason.available": "Seçilen eşik karşılandı.",
  "settings.movieAvailability.reason.release_dates_unknown":
    "Çıkış tarihleri henüz bilinmiyor.",
  "settings.movieAvailability.reason.release_market_refresh_pending":
    "Seçilen pazar için tarihler yenileniyor.",
  "settings.movieAvailability.reason.theatrical_release_date_unknown":
    "Sinema çıkış tarihi bilinmiyor.",
  "settings.movieAvailability.reason.home_release_date_unknown":
    "Dijital veya fiziksel çıkış tarihi bilinmiyor.",
  "settings.movieAvailability.reason.home_release_date_unusable":
    "Bilinen ev sürümü çıkış tarihi okunamadı.",
  "settings.movieAvailability.reason.home_release_date_estimated_worldwide":
    "Herhangi bir pazardaki en erken dijital veya fiziksel çıkıştan tahmin edildi.",
  "settings.movieAvailability.reason.home_release_date_estimated_from_worldwide_theatrical":
    "Herhangi bir pazardaki en erken sinema çıkışından 90 gün sonrası olarak tahmin edildi.",
  "settings.movieAvailability.reason.theatrical_release_date_estimated_worldwide":
    "Herhangi bir pazardaki en erken sinema çıkışından tahmin edildi.",
  "settings.movieAvailability.reason.theatrical_release_date_estimated_from_worldwide_home":
    "Herhangi bir pazardaki en erken ev sürümü çıkışından tahmin edildi.",
  "settings.movieAvailability.reason.waiting_for_release_date":
    "Çıkış tarihi bekleniyor.",
  "settings.movieAvailability.reason.effective_release_date_out_of_range":
    "Geçerli çıkış tarihi aralık dışında.",
  "settings.delayProfileExisting": "Mevcut gecikme profilleri",
  "settings.delayProfileNone":
    "Yapılandırılmış gecikme profili yok. Sürümler hemen alınacak.",
  "settings.delayProfileCreate": "Profil oluştur",
  "settings.delayProfileCreateNew": "Yeni gecikme profili oluştur",
  "settings.delayProfileEdit": "Profili düzenle",
  "settings.delayProfileConfirmDiscardTitle":
    "Geçerli gecikme profili düzenlemeleri atılsın mı?",
  "settings.delayProfileConfirmDiscardDescription":
    "Geçerli gecikme profili düzenlemeleriniz kaybolacak.",
  "settings.delayProfileDeleteConfirm": "Bu gecikme profili silinsin mi?",
  "settings.delayProfileNameLabel": "Ad",
  "settings.delayProfileNamePlaceholder": "örn. Daha iyi kaliteyi bekle",
  "settings.delayProfileNameRequired": "Gecikme profili adı gerekli.",
  "settings.delayProfileUsenetDelay": "Usenet gecikmesi (dakika)",
  "settings.delayProfileUsenetDelayHelp":
    "Usenet sürümlerinin alınmadan önce ne kadar bekletileceği. 0 = hemen al.",
  "settings.delayProfileTorrentDelay": "Torrent gecikmesi (dakika)",
  "settings.delayProfileTorrentDelayHelp":
    "Torrent sürümlerinin alınmadan önce ne kadar bekletileceği. 0 = hemen al.",
  "settings.delayProfileProtocolModeLabel": "Protokol modu",
  "settings.delayProfileProtocolModeHelp":
    "Gecikmeler, indeksleyicinizin sürümü yayımladığı zamandan itibaren ölçülür. Tercih edilen protokol, diğer açılardan eşdeğer sürümler arasında seçim yapar ve atlamaya uygunluğu belirler.",
  "settings.delayProfileProtocolMode.preferUsenet": "Usenet'i tercih et",
  "settings.delayProfileProtocolMode.preferTorrent": "Torrent'i tercih et",
  "settings.delayProfileProtocolMode.onlyUsenet": "Yalnızca Usenet",
  "settings.delayProfileProtocolMode.onlyTorrent": "Yalnızca Torrent",
  "settings.delayProfileMinAge": "En düşük yaş (dakika)",
  "settings.delayProfileMinAgeHelp":
    "Yalnızca Usenet. Kesin engel: bundan yeni sürümler puandan bağımsız olarak bekletilir. Eksik NZB'lerin alınmasını önler. 0 = devre dışı.",
  "settings.delayProfileBypassLabel": "Atlama puan eşiği",
  "settings.delayProfileBypassPlaceholder": "Hiç atlamamak için boş bırakın",
  "settings.delayProfileBypassHelp":
    "Tercih edilen protokoldeki bir sürüm bu eşikte veya üstünde puan alırsa, gecikmeden bağımsız olarak hemen alın.",
  "settings.delayProfileBypassHighestQualityLabel":
    "En yüksek kalite için gecikmeyi atla",
  "settings.delayProfileBypassHighestQualityHelp":
    "Uygun en yüksek kaliteli sürüm tercih edilen protokoldeyse onu hemen alın.",
  "settings.delayProfileFacetsLabel": "Uygulandığı yer",
  "settings.delayProfileFacetsHelp":
    "Bu profilin hangi içerik türlerine uygulanacağı. Tüm türler için hiçbirini işaretlemeyin.",
  "settings.delayProfileLibrariesLabel": "Kitaplıklar",
  "settings.delayProfileLibrariesHelp":
    "Bu profilin uygulandığı kitaplıklar. Her kitaplığa uygulamak için tümünü seçili bırakın. Bir profilin son kitaplığını silmek profili devre dışı bırakır.",
  "settings.delayProfileUnknownLibrary": "Bilinmeyen kitaplık",
  "settings.delayProfileAllFacets": "Tümü",
  "settings.delayProfileTagsLabel": "Etiketler",
  "settings.delayProfileTagsPlaceholder":
    "Virgülle ayrılmış etiketler (boş = varsayılan, her şeyi kapsar)",
  "settings.delayProfileTagsHelp":
    "Yapımları etikete göre eşleştirin. Boş olması bu profilin her şeyi kapsayan varsayılan olduğu anlamına gelir.",
  "settings.delayProfilePriorityLabel": "Öncelik",
  "settings.delayProfilePriorityHelp":
    "Küçük sayı = yüksek öncelik. İlk eşleşen profil kazanır.",
  "settings.delayProfileEnabledLabel": "Etkin",
  "settings.delayProfilesSaved": "Gecikme profilleri kaydedildi.",
  "settings.delayProfileSaveError": "Gecikme profilleri kaydedilemedi.",
  "settings.seedingProfiles": "Gönderim profilleri",
  "settings.seedingProfileExisting": "Mevcut gönderim profilleri",
  "settings.seedingProfileNone":
    "Yapılandırılmış gönderim profili yok. Torrentler Scryer gönderim hedefleri olmadan alınır ve indirme istemcinizin kendi sınırlarına uyar.",
  "settings.seedingProfileCreate": "Profil oluştur",
  "settings.seedingProfileCreateNew": "Yeni gönderim profili oluştur",
  "settings.seedingProfileEdit": "Profili düzenle",
  "settings.seedingProfileConfirmDiscardTitle":
    "Geçerli gönderim profili düzenlemeleri atılsın mı?",
  "settings.seedingProfileConfirmDiscardDescription":
    "Geçerli gönderim profili düzenlemeleriniz kaybolacak.",
  "settings.seedingProfileDeleteConfirm": "Bu gönderim profili silinsin mi?",
  "settings.seedingProfileNameLabel": "Ad",
  "settings.seedingProfileNamePlaceholder": "örn. Özel izleyici — 1.0 oran",
  "settings.seedingProfileGoalPlaceholder":
    "İstemcinin kendi sınırını kullanmak için boş bırakın",
  "settings.seedingProfileRatioLabel": "Oran",
  "settings.seedingProfileRatioHelp":
    "Bu paylaşım oranına ulaşıldığında gönderimi durdurun. Gönderim yükümlülüğü olmaması için 0.00 girin; uyulan izleyici en düşük değerleri bunu yükseltebilir. Boş bırakılırsa indirme istemcisinin kendi sınırı geçerli olur.",
  "settings.seedingProfileNameRequired": "Bu profil için bir ad girin.",
  "settings.seedingProfileRatioInvalid":
    "Sıfır veya daha büyük bir sayı girin ya da boş bırakın.",
  "settings.seedingProfileDurationInvalid":
    "90m, 36h, 1d 12h veya 2w gibi bir süre girin ya da boş bırakın.",
  "settings.seedingProfileMinimumSeedersInvalid":
    "0 veya daha büyük bir tam sayı girin ya da boş bırakın.",
  "settings.seedingProfileSeedTimeFormatHint":
    "90m, 36h, 1d 12h veya 2w gibi bir süre. Yalın bir sayı dakika demektir.",
  "settings.seedingProfileSeedTimeLabel": "Gönderim süresi",
  "settings.seedingProfileMinimumSeedersLabel": "En az gönderen",
  "settings.seedingProfileMinimumSeedersHelp":
    "Bu profili kullanan bir indeksleyicinin sürümlerinin alınması için en az bu kadar gönderen gerekir. Sistem varsayılanını kullanmak için boş bırakın; denetimi kapatmak için 0 girin.",
  "settings.seedingProfileMinimumSeedersUnknownHelp":
    "Gönderen sayısı bildirmeyen indeksleyiciler her zaman uygundur.",
  "settings.seedingProfileMinimumSeedersRoutingHelp":
    "Yalnızca bir indirme istemcisi yönlendirme girdisiyle atanan bir profil en az değerini uygulamaz: denetim istemci seçilmeden önce çalışır, bu yüzden önce indeksleyicinin profiline, sonra Prowlarr'dan içe aktarılan profile, sonra varsayılan profile bakar.",
  "settings.seedingProfileMinimumSeedersInheritHelp":
    "Boş bir alan, Prowlarr'dan içe aktarılan değeri değil, Varsayılan en az gönderen ayarını devralır; bu profili Prowlarr tarafından yönetilen bir indeksleyiciye atamak içe aktarılan en az değerin yerini alır.",
  "settings.seedingProfileMinimumSeedersPlaceholder":
    "Sistem varsayılanını kullanmak için boş bırakın",
  "settings.seedingProfileMinimumSeedersOffBadge": "Gönderen denetimi kapalı",
  "settings.seedingProfileMinimumSeedersBadge": "≥ {{value}} gönderen",
  "settings.seedingMinimumSeedersFloorLabel": "Varsayılan en az gönderen",
  "settings.seedingMinimumSeedersFloorHelp":
    "Sürümün geldiği indeksleyiciyi hiçbir gönderim profili kapsamadığında uygulanır. Hiç gönderen olmayan sürümlere her yerde izin vermek için 0 girin.",
  "settings.seedingMinimumSeedersFloorSaved":
    "Varsayılan en az gönderen kaydedildi.",
  "settings.seedingProfileSeedTimeHelp":
    "Torrent bu kadar süre gönderildiğinde gönderimi durdurun. Boş bırakılırsa indirme istemcisinin kendi sınırı geçerli olur.",
  "settings.seedingProfileSeedTimeTransmissionHelp":
    "Transmission'da toplam gönderim süresi sınırı yoktur, bu yüzden orada boşta kalma sınırına eşlenir.",
  "settings.seedingProfileBehaviorColumn": "Davranış",
  "settings.seedingProfileSeasonPackSummary": "Sezon paketleri: {{value}}",
  "settings.seedingProfileIgnoresMinimums":
    "İzleyici en düşük değerlerini yok sayar",
  "settings.seedingProfileNoneAvailable":
    "Henüz profil yok; Ayarlar → Gönderim profilleri altında bir tane oluşturun",
  "settings.seedingProfileSeasonPackAdvanced":
    "Sezon paketi geçersiz kılmaları (Gelişmiş)",
  "settings.seedingProfileSeasonPackModeLabel": "Sezon paketi hedefleri",
  "settings.seedingProfileSeasonPackModeHelp":
    "Devral, sezon paketleri için de yukarıdaki hedefleri kullanır. Geçersiz kıl, bunun yerine sezon paketi hedeflerini uygular.",
  "settings.seedingProfileSeasonPackInherit": "Devral",
  "settings.seedingProfileSeasonPackOverride": "Geçersiz kıl",
  "settings.seedingProfileSeasonPackRatioLabel": "Sezon paketi oranı",
  "settings.seedingProfileSeasonPackSeedTimeLabel":
    "Sezon paketi gönderim süresi",
  "settings.seedingProfileSeasonPackGoalsHelp":
    "Yalnızca geçersiz kılma modunda kullanılır. 0.00 oranının gönderim yükümlülüğü yoktur; uyulan izleyici en düşük değerleri bunu yükseltebilir. Boş bir alan o hedefi indirme istemcisine bırakır.",
  "settings.seedingProfileHonorTrackerMinimumsLabel":
    "İzleyici en düşük değerlerine uy",
  "settings.seedingProfileHonorTrackerMinimumsHelp":
    "Özel izleyicilerin bir hit and run kaydetmemesi için, çözümlenen hedefleri sürümün bildirdiği en düşük orana ve gönderim süresine yükseltin.",
  "settings.seedingProfilePostImportTrackingLabel": "İçe aktarmadan sonra",
  "settings.seedingProfilePostImportTrackingHelp":
    "Dosyalar içe aktarıldıktan sonra Scryer'ın torrenti yönetmeye devam edip etmeyeceği.",
  "settings.seedingProfilePostImportTrackingPark":
    "Hedefler karşılanana kadar yönetmeye devam et",
  "settings.seedingProfilePostImportTrackingHandOff":
    "İndirme istemcisine devret",
  "settings.seedingProfilePostImportTrackingHandOffBadge": "Devredildi",
  "settings.seedingProfilePostImportTrackingHandOffHelp":
    "İçe aktarmadan sonra Scryer bu torrenti yönetmeyi bırakır: girdi istemcide kalır, hiçbir zaman otomatik kaldırılmaz ve kuyruktan çıkar. Gönderim hedefleri ve hedef karşılandığındaki eylem artık uygulanmaz; istemcinizin kendi sınırları devreye girer. Torrent gönderilirken dosyalar yine sabit bağlantı veya kopyalama ile içe aktarılır.",
  "settings.seedingProfileGoalMetActionLabel": "Hedef karşılandığında",
  "settings.seedingProfileGoalMetActionHelp":
    "Gönderim hedefine ulaşıldığında torrente ne olacağı.",
  "settings.seedingProfileGoalMetRemoveEntry": "Girdiyi kaldır",
  "settings.seedingProfileGoalMetStopSeeding": "Gönderimi durdur",
  "settings.seedingProfileGoalMetKeep": "Gönderime devam et",
  "settings.seedingProfileNeverRemoveLabel": "Hiçbir zaman kaldırma",
  "settings.seedingProfileNeverRemoveHelp":
    "Bu profille alınan torrentlerin hedef karşılandıktan sonra bile otomatik kaldırılmasını tamamen engeller. Onları kendiniz kaldırmanız gerekir.",
  "settings.seedingProfileNeverRemoveBadge": "Hiç kaldırılmaz",
  "settings.seedingProfileDefaultTitle": "Varsayılan gönderim profili",
  "settings.seedingProfileDefaultLabel":
    "Daha özel bir eşleşme olmadığında uygulanır",
  "settings.seedingProfileDefaultHelp":
    "Ne indeksleyici ne de indirme istemcisi yönlendirme girdisi bir profil belirttiğinde torrent almaları için kullanılır.",
  "settings.seedingProfileDefaultNone":
    "Varsayılan yok: istemcinin kendi sınırlarını kullan",
  "settings.seedingProfileDefaultBadge": "Varsayılan",
  "settings.seedingProfileMissing": "Eksik profil: “{{id}}”",
  "settings.seedingProfileSaved": "Gönderim profili kaydedildi.",
  "settings.seedingProfileSaveError": "Gönderim profili kaydedilemedi.",
  "settings.seedingProfileDeleted": "Gönderim profili silindi.",
  "settings.seedingProfileDeleteError": "Gönderim profili silinemedi.",
  "settings.seedingProfileDefaultSaved":
    "Varsayılan gönderim profili kaydedildi.",
  "settings.seedingProfileProwlarrManaged": "Prowlarr tarafından yönetiliyor",
  "settings.seedingProfileProwlarrManagedMinimum":
    "Prowlarr tarafından yönetiliyor · en az {{count}} gönderen",
  "settings.seedingProfileProwlarrManagedMinimumOne":
    "Prowlarr tarafından yönetiliyor · en az 1 gönderen",
  "settings.seedingProfileProwlarrManagedMinimumOff":
    "Prowlarr tarafından yönetiliyor · gönderen denetimi kapalı",
  "settings.seedingProfileInherit": "Varsayılanı devral",
  "settings.seedingProfileInheritProwlarrMinimum":
    "Varsayılanı devral · Prowlarr en az {{count}} gönderen",
  "settings.seedingProfileInheritProwlarrMinimumOne":
    "Varsayılanı devral · Prowlarr en az 1 gönderen",
  "settings.seedingProfileInheritProwlarrMinimumOff":
    "Varsayılanı devral · Prowlarr gönderen denetimi kapalı",
  "settings.seedingProfileRoutingInherit": "Genel varsayılanı devral",
  "settings.seedingProfileColumn": "Gönderim profili",
  "settings.seedingProfileIndexerLabel": "Gönderim profili: {{name}}",
  "settings.seedingProfileRoutingLabel": "Gönderim profili: {{name}}",
  "settings.seedingProfileNotApplicable": "Yalnızca torrent indeksleyicileri",
  "status.indexerSeedingProfileSaving": "Gönderim profili kaydediliyor…",
  "status.indexerSeedingProfileSaved":
    "Gönderim profili kaydedildi: “{{name}}”.",
  "settings.mediaServersSection": "Medya sunucusu bağlantıları",
  "settings.mediaServerCreate": "Medya sunucusunu kaydet",
  "settings.mediaServerCreateNew": "Yeni bir medya sunucusu bağla",
  "settings.mediaServerUpdate": "Medya sunucusunu güncelle",
  "settings.mediaServerConfirmDiscardTitle":
    "Geçerli medya sunucusu düzenlemeleri atılsın mı?",
  "settings.mediaServerConfirmDiscardDescription":
    "Geçerli medya sunucusu düzenlemeleriniz kaybolacak.",
  "settings.mediaServerAuthCapabilities": "İzinler",
  "settings.mediaServerAutoAddEnabled":
    "Doğrulanmış yeni kullanıcıları otomatik ekle",
  "settings.mediaServerRefreshOffer":
    "Scryer medyayı içe aktardığında, yeniden adlandırdığında, sildiğinde veya taşıdığında bu sunucunun kitaplığını yenile",
  "settings.mediaServerRefreshOfferHelp":
    "Bu bağlantıyı Bildirimler altında şu olaylara abone eder: {{events}}. Orada değiştirebilir veya kaldırabilirsiniz.",
  "settings.mediaServerRefreshPluginMissing":
    "İçe aktarmalardan sonra kitaplık yenileme, bu sunucunun yüklü olmayan bildirim eklentisini gerektirir. Yüklemek için şurayı açın:",
  "settings.mediaServerSiloApiUrl": "Silo API adresi",
  "settings.mediaServerSiloApiUrlHelp":
    "Silo üzerinden sunulan bir Jellyfin bağlantısı için: Silo'nun kendi API adresi. Scryer bunu, kaplama göndermek gibi Jellyfin API'sinin yapamadığı işler için kullanır. Jellyfin için boş bırakın.",
  "settings.mediaServerSiloDetected": "Silo algılandı",
  "settings.mediaServerPathMappings": "Yol eşlemeleri",
  "settings.mediaServerPathMappingsHelp":
    "Her kural sunucu yolu => Scryer yolu olarak kaydedilir.",
  "settings.mediaServerValidation": "Ad ve temel URL gerekli.",
  "settings.noMediaServersFound": "Medya sunucusu bağlantısı bulunamadı.",
  "settings.capabilities": "Yetenekler",
  "settings.credentials": "Kimlik bilgileri",
  "settings.watchHistory": "İzleme geçmişi",
  "settings.watchHistoryNotRead": "Henüz okunmadı",
  "settings.watchHistoryLastFullRead": "Son tam okuma: {{time}}",
  "settings.watchHistoryIncomplete": "Son okuma eksik",
  "settings.watchHistoryIncompleteHelp":
    "Yaşam döngüsü kuralları, etkin her medya sunucusu tamamen okunana kadar izleme geçmişini bilinmiyor sayar. Neden: {{reason}}",
  "settings.watchHistorySignalCount":
    "Bağlı {{accounts}} hesaptan {{count}} izlenmiş öğe",
  "settings.watchHistoryDisabled": "Devre dışıyken okunmaz",
  "settings.watchHistoryStale": "Güncel değil",
  "settings.watchHistoryStaleHelp":
    "Yaşam döngüsü kuralları, etkin her medya sunucusu yakın zamanda tamamen okunana kadar izleme geçmişini bilinmiyor sayar.",
  "settings.watchSyncReason.credentialMissing":
    "Bu bağlantı için kayıtlı API anahtarı yok.",
  "settings.watchSyncReason.providerUnsupported":
    "Bu medya sunucusu türü izleme geçmişi okumayı desteklemiyor.",
  "settings.watchSyncReason.baseUrlInvalid":
    "Bağlantının temel URL'si kullanılabilir bir adres değil.",
  "settings.watchSyncReason.plexServerNotSelected":
    "Bu bağlantı için Plex sunucusu seçilmedi.",
  "settings.watchSyncReason.plexServerUnreachable":
    "Seçilen Plex sunucusu hesapta listelenmiyor ya da ona ulaşmak için bir adres listelemiyor.",
  "settings.watchSyncReason.plexAccountIdInvalid":
    "Bağlı bir Plex hesabının kimliği sunucunun arayamayacağı türden.",
  "settings.watchSyncReason.participantIdMissing":
    "Bağlı bir hesabın medya sunucusu kullanıcı kimliği yok.",
  "settings.watchSyncReason.accessDenied": "Medya sunucusu erişimi reddetti.",
  "settings.watchSyncReason.requestRejected": "Medya sunucusu isteği reddetti.",
  "settings.watchSyncReason.requestFailed": "Medya sunucusuna ulaşılamadı.",
  "settings.watchSyncReason.responseUnreadable":
    "Medya sunucusu Scryer'ın okuyamadığı bir yanıt gönderdi.",
  "settings.watchSyncReason.itemsUnreadable": "Bazı izlenmiş öğeler okunamadı.",
  "settings.watchSyncReason.pagingNotHonoured":
    "Medya sunucusu izleme geçmişini istendiği gibi sayfa sayfa döndürmedi.",
  "settings.watchSyncReason.filterNotHonoured":
    "Medya sunucusu izlenmiş öğeler istendiğinde izlenmemiş öğeler döndürdü.",
  "settings.watchSyncReason.unmappedPlayedMovies":
    "Bazı izlenmiş filmler bir kitaplık yapımıyla eşleştirilemedi.",
  "settings.watchSyncReason.unplacedFavorites":
    "Bazı favoriler kitaplık medyasıyla eşleştirilemedi, bu yüzden o hesabın favorileri bilinen olarak sayılmıyor.",
  "settings.watchSyncReason.storeFailed":
    "Scryer okuduğu izleme geçmişini kaydedemedi.",
  "settings.watchSyncReason.sourceUnavailable":
    "İzleme geçmişi okuma bu derlemede kullanılamıyor.",
  "settings.apiKeyConfigured": "API anahtarı kaydedildi",
  "settings.apiKeyMissing": "API anahtarı eksik",
  "settings.plexServerSelected": "Plex sunucusu seçildi",
  "settings.plexServerMissing": "Plex sunucusu seçilmedi",
  "settings.discoverPlexServers": "Sunucuları bulmak için Plex ile oturum açın",
  "settings.plexServer": "Plex sunucusu",
  "settings.plexServerDiscoveryEmpty":
    "Plex erişilebilir bir sunucu döndürmedi.",
  "settings.plexServerDiscoveryRequired":
    "Plex ile oturum açmayı, bağlamayı veya otomatik eklemeyi etkinleştirmeden önce Plex ile oturum açıp bir sunucu seçin.",
  "settings.setupViaApiKey": "API anahtarıyla kur",
  "settings.loginAsAdmin": "Yönetici olarak oturum aç",
  "settings.clearSavedApiKey": "Kayıtlı API anahtarını temizle",
  "settings.adminUsername": "Yönetici kullanıcı adı",
  "settings.adminPassword": "Yönetici parolası",
  "settings.downloadClientCreate": "İndirme istemcisi bağla",
  "settings.downloadClientCreateNew": "İndirme istemcisi bağla",
  "settings.downloadClientUpdate": "İndirme istemcisini güncelle",
  "settings.downloadClientConfirmDiscardTitle":
    "Geçerli indirme istemcisi düzenlemeleri atılsın mı?",
  "settings.downloadClientConfirmDiscardDescription":
    "Geçerli indirme istemcisi düzenlemeleriniz kaybolacak.",
  "settings.downloadClientUseSsl": "SSL kullan",
  "settings.downloadClientUrlBase": "URL tabanı",
  "settings.downloadClientUrlPreview": "Hesaplanan temel URL",
  "settings.downloadClientCategory": "Kategori",
  "settings.downloadClientRecentPriority": "Yeni öğeler için kuyruk önceliği",
  "settings.downloadClientOlderPriority": "Eski öğeler için kuyruk önceliği",
  "settings.downloadClientPriorityForce": "Zorla",
  "settings.downloadClientPriorityVeryHigh": "Çok yüksek",
  "settings.downloadClientPriorityHigh": "Yüksek",
  "settings.downloadClientPriorityNormal": "Normal",
  "settings.downloadClientPriorityLow": "Düşük",
  "settings.downloadClientPriorityVeryLow": "Çok düşük",
  "settings.downloadClientPriority": "Öncelik",
  "settings.downloadClientRemoveCompleted": "Tamamlananları kaldır",
  "settings.downloadClientRemoveFailed": "Başarısız olanları kaldır",
  "settings.downloadClientRemoveFailedTorrentHelp":
    "Başarısız olanları kaldır, istemcide başarısız olan indirmeleri kapsar. İçe aktarılması Scryer tarafından reddedilen bir torrent her zaman içe aktarılmış gibi temizlenir: hedefine kadar gönderilir, ardından istemci onu kaldırır.",
  "settings.downloadClientUseSslInfo":
    "Bu indirme istemcisine bağlanırken SSL/TLS kullanın.",
  "settings.downloadClientFilesystemPathMapping":
    "Dosya sistemi yol eşlemesi (Gelişmiş)",
  "settings.downloadClientFilesystemPathMappingHelp":
    "Uzak yol eşlemelerine nadiren gerek duyulur. Bunları yalnızca Scryer ve bu indirme istemcisi aynı indirme klasörünü farklı dosya sistemi yollarında görüyorsa kullanın.",
  "settings.downloadClientRemotePathMappings": "Uzak yol eşlemeleri",
  "settings.downloadClientRemotePathMappingsHelp":
    "Her kural UZAK => YEREL olarak kaydedilir.",
  "settings.downloadClientRemotePathMappingsRemoteLabel": "Uzak yol",
  "settings.downloadClientRemotePathMappingsRemoteHelp":
    "İndirme istemcisinin bildirdiği yol.",
  "settings.downloadClientRemotePathMappingsLocalLabel": "Yerel yol",
  "settings.downloadClientRemotePathMappingsLocalHelp":
    "Scryer'ın bu makinede kullanması gereken yol.",
  "settings.downloadClientRemotePathMappingsAdd": "Eşleme ekle",
  "settings.downloadClientRemotePathMappingsEmptyState":
    "Henüz yapılandırılmış yol eşlemesi yok. Yalnızca Scryer indirme istemcisinin bildirdiği yolu okuyamıyorsa bir tane ekleyin.",
  "settings.downloadClientRemotePathMappingsExampleLabel": "Örnek",
  "settings.downloadClientRemotePathMappingsRemoteRequired":
    "Bir eşleme satırı varsa Uzak yol gereklidir.",
  "settings.downloadClientRemotePathMappingsLocalRequired":
    "Bir eşleme satırı varsa Yerel yol gereklidir.",
  "settings.downloadClientRemotePathMappingsLocalAbsolute":
    "Yerel yol mutlak bir yol olmalıdır.",
  "settings.downloadClientRemotePathMappingsRemoteDuplicate":
    "Uzak yol bu istemcideki başka bir eşlemeyle aynı.",
  "settings.downloadClientSabnzbdAuthHelp":
    "SABnzbd bir API anahtarını ya da kullanıcı adı/parolayı destekler. Decypharr için bu genellikle ana makine :8282, URL tabanı /sabnzbd, kullanıcı adı = Arr URL'niz, parola = Arr belirteciniz şeklindedir.",
  "settings.downloadClientSabnzbdNzbdavHelp":
    "NzbDav için SAB uyumlu tamamlanan indirmeleri takılı completed-symlinks yoluna yönlendirin, Scryer'ın bu bağlama noktasını yerel olarak okuyabildiğinden emin olun ve NzbDav farklı bir görünür yol bildiriyorsa uzak yol eşlemeleri ekleyin.",
  "settings.downloadClientQbittorrentDecypharrHelp":
    "Decypharr destekli qBittorrent için kullanıcı adı olarak Arr URL'nizi, parola olarak Arr belirtecinizi kullanın. Eşleşen Arr adını (radarr veya sonarr gibi) o medya türü için İndirme istemcisi yönlendirmesi bölümünde ayarlayın.",
  "settings.downloadClientDecypharrFilesystemHelp":
    "Tamamlanan indirmelerin içe aktarılması yalnızca Scryer'ın yerel olarak okuyabildiği yollardan çalışır. Decypharr ve NzbDav için Scryer, istemcinin bildirdiği tamamlanmış sembolik bağlantı klasöründen içe aktarır; bu yüzden o yolu Scryer'a bağlayın ve bildirilen yollar farklıysa uzak yol eşlemeleri ekleyin.",
  "settings.downloadClientNamePlaceholder": "İndirme istemcim",
  "settings.downloadClientHostPlaceholder": "download.example.com",
  "settings.downloadClientUrlBasePlaceholder": "örn. api",
  "settings.downloadClientPortPlaceholder": "8080",
  "settings.downloadClientCategoryPlaceholder": "series",
  "settings.downloadClientStatus": "Durum",
  "settings.downloadClientLastError": "Hata",
  "settings.downloadClientLastSeen": "Son görülme: {{time}}",
  "settings.downloadClientNoActivity": "Etkinlik yok",
  "settings.downloadClientRoutingScope":
    "İndirme istemcisi üst verisi ({{scope}})",
  "settings.downloadClientRoutingGloballyEnabled": "Genel olarak etkin",
  "settings.downloadClientRoutingEnabled": "Etkin",
  "settings.noDownloadClientsFound": "İndirme istemcisi bulunamadı.",
  "settings.indexerRoutingScope": "İndeksleyici üst verisi ({{scope}})",
  "settings.indexerRoutingCategories": "Kategoriler",
  "settings.indexerRoutingGloballyEnabled": "Genel olarak etkin",
  "settings.indexerRoutingEnabled": "Etkin",
  "settings.indexerRoutingCategoriesPlaceholder": "Kategori seçin",
  "settings.indexerRoutingNoIndexers": "İndeksleyici bulunamadı.",
  "settings.indexerRoutingCustomCategories": "Özel kodlar",
  "settings.indexerRoutingCustomCategoryPlaceholder":
    "İndeksleyici yeteneklerinden sayısal kimlik",
  "settings.indexerRoutingCustomCategoryAdd": "Ekle",
  "settings.indexerRoutingIndexerCategories": "Bu indeksleyicide ayrıca",
  "settings.indexerCategorySeries": "Diziler",
  "settings.indexerCategoryMovies": "Filmler",
  "settings.indexerCategoryOther": "Diğer",
  "settings.indexerCategoryForeign": "Yabancı",
  "settings.indexerCategorySd": "SD",
  "settings.indexerCategoryHd": "HD",
  "settings.indexerCategoryUhd": "UHD",
  "settings.indexerCategorySport": "Spor",
  "settings.indexerCategoryAnime": "Anime",
  "settings.indexerCategoryDocumentary": "Belgesel",
  "settings.indexerCategoryBluRay": "Blu-ray",
  "settings.indexerCategoryThreeD": "3D",
  "settings.indexerCategoryMisc": "Çeşitli",
  "indexerCategory.labelCategory": "Kategori",
  "settings.downloadClientValidation": "Ad ve ana makine gerekli.",
  "settings.downloadClientBaseUrlRequired":
    "Geçerli bir ana makine ve bağlantı noktası gerekli.",
  "settings.folderTemplateLabel": "Klasör şablonu",
  "settings.folderTemplatePlaceholder": "Yer tutucu",
  "settings.folderTemplateRequired": "Klasör şablonu gerekli.",
  "settings.seasonFolderTemplateLabel": "Sezon klasörü şablonu",
  "settings.seasonFolderTemplatePlaceholder": "Season {season}",
  "settings.seasonFolderTemplateRequired": "Sezon klasörü şablonu gerekli.",
  "settings.specialsFolderTemplateLabel": "Özel bölümler klasörü şablonu",
  "settings.specialsFolderTemplatePlaceholder": "Specials",
  "settings.specialsFolderTemplateRequired":
    "Özel bölümler klasörü şablonu gerekli.",
  "settings.seasonFolderTemplateMustContainSeason":
    "Sezon klasörü şablonu {season} içermelidir.",
  "settings.seasonFolderValidationUnknownToken":
    "Sezon klasörü şablonları {season}, başlık, yıl ve dış kimlik belirteçlerini destekler. Geçersiz belirteç: {{token}}",
  "settings.folderRenameSectionTitle": "Klasör yeniden adlandırma",
  "settings.folderValidationUnknownToken":
    "Klasör şablonları {title}, {year} ve dış kimlik belirteçlerini destekler. Geçersiz belirteç: {{token}}",
  "settings.folderValidationEmpty": "Klasör şablonu boş olamaz",
  "settings.folderValidationLeafTitleToken":
    "Şablondaki son klasör bir başlık veya dış kimlik belirteci içermelidir",
  "settings.folderValidationIllegalCharacter":
    "Klasör şablonu dosya sisteminde geçersiz bir karakter içeriyor: {{character}}",
  "settings.renameTemplateLabel": "Yeniden adlandırma şablonu",
  "settings.renameTemplateNoExtensionTitle": "{ext} olmadan kaydedilsin mi?",
  "settings.renameTemplateNoExtensionDescription":
    "Bu yeniden adlandırma şablonunda {ext} belirteci yok. Scryer her dosyanın uzantısını adın sonuna ekleyecek.",
  "settings.renameTemplateNoExtensionConfirm": "Yine de kaydet",
  "settings.renameTemplatePlaceholder": "Yer tutucu",
  "settings.renameTemplateRequired": "Yeniden adlandırma şablonu gerekli.",
  "settings.renameCollisionPolicyLabel": "Çakışma ilkesi",
  "settings.renameCollisionPolicySkip": "Atla",
  "settings.renameCollisionPolicyError": "Hata",
  "settings.renameCollisionPolicyReplaceIfBetter": "Daha iyiyse değiştir",
  "settings.renameMissingMetadataPolicyLabel": "Eksik üst veri ilkesi",
  "settings.renameMissingMetadataPolicyFallbackTitle": "Başlığa geri dön",
  "settings.renameMissingMetadataPolicySkip": "Atla",
  "settings.renameSectionTitle": "Dosya yeniden adlandırma",
  "settings.renameReferenceTitle": "Başvuru",
  "settings.renameReferenceTokens": "Belirteçler",
  "settings.renameReferenceFunctions": "İşlevler",
  "settings.renameReferenceFiles": "Dosyalar",
  "settings.renameReferenceFolders": "Klasörler",
  "settings.renameLiteralBracesLabel": "Düz küme parantezleri",
  "settings.renameFunctionTruncateTitle": "Uzunluk",
  "settings.renameFunctionOptionalGroupTitle": "İsteğe bağlı grup",
  "settings.renameOptionalGroupDescription":
    "Grubu yalnızca koruma belirtecinin bir değeri olduğunda işleyin. İsteğe bağlı gruplar iç içe olamaz.",
  "settings.renameFunctionWhitespaceTitle": "Boşluk",
  "settings.renameFunctionWhitespaceDescription":
    "Belirteç metninin ayırıcısını seçmek için tek bir boşluk filtresi kullanın.",
  "settings.renameFunctionPaddingTitle": "Sayı doldurma",
  "settings.renameFunctionChainTitle": "Zincirleme",
  "settings.renameFunctionBracesTitle": "Küme parantezleri",
  "settings.renameTruncateFilterLabel":
    "Bir belirteci ilk N karakterle sınırlayın.",
  "settings.renameNumberPaddingLabel":
    "Sayısal belirteçleri N basamağa doldurun.",
  "settings.renameSpaceUnderscoreFilterLabel":
    "Boşlukları alt çizgiyle değiştirin.",
  "settings.renameSpaceDotFilterLabel": "Boşlukları noktayla değiştirin.",
  "settings.renameSpaceDashFilterLabel": "Boşlukları tireyle değiştirin.",
  "settings.renameSpaceRemoveFilterLabel":
    "Belirteç değerinden boşlukları kaldırın.",
  "settings.renameFilterChainLabel": "Filtreleri soldan sağa çalıştırın.",
  "settings.renameTokenTitle": "Yapım adı",
  "settings.renameTokenYear": "Çıkış yılı",
  "settings.renameTokenTitleWithYear":
    "Yapım adı ve ardından yıl; yalnızca ad zaten onunla bitmiyorsa eklenir",
  "settings.renameTokenTitleWithoutYear": "Sonundaki yıl kaldırılmış yapım adı",
  "settings.renameTokenTitleWithArticle":
    "Baştaki tanımlık, üst veri dili kullanılarak sona taşınmış başlık",
  "settings.renameTokenTitleFirstCharacter":
    "Dile duyarlı tanımlık sıralamasından sonraki ilk harf veya rakam; Latin olmayan karakterleri korur ve _ karakterine geri döner",
  "rename.namingLanguage": "Adlandırma dili: {{language}}",
  "rename.organizingFolderChanges":
    "Düzenleme klasörü değişen yapımlar: {{count}}",
  "settings.renameTokenQuality": "Kalite (örn. 1080p)",
  "settings.renameTokenEdition": "Baskı (örn. Director's Cut)",
  "settings.renameTokenImdbId": "IMDb kimliği",
  "settings.renameTokenTmdbId": "TMDb kimliği",
  "settings.renameTokenTvdbId": "TVDb kimliği",
  "settings.renameTokenAnidbId": "AniDB kimliği",
  "settings.renameTokenMalId": "MAL kimliği",
  "settings.renameTokenAnilistId": "AniList kimliği",
  "settings.renameTokenSource": "Kaynak (örn. BluRay, WEB-DL)",
  "settings.renameTokenDynamicRange": "Dinamik aralık (örn. HDR10, DV, HDR10+)",
  "settings.renameTokenRevision": "Sürüm revizyonu (Proper/REPACK)",
  "settings.renameTokenIs3d": "3D işareti",
  "settings.renameTokenVideoCodec": "Video kodeki (örn. x265)",
  "settings.renameTokenAudioCodec": "Ses kodeki (örn. DTS)",
  "settings.renameTokenAudioChannels": "Ses kanalları (örn. 5.1)",
  "settings.renameTokenAudioLanguages": "Ses parçası dilleri (örn. JPN+ENG)",
  "settings.renameTokenVideoBitDepth": "Video bit derinliği (örn. 10)",
  "settings.renameTokenSeason": "Sezon numarası",
  "settings.renameTokenSeasonOrder": "Sezon sırası (anlatıdaki konum)",
  "settings.renameTokenSeasonName": "Topluluk numaralandırmasındaki sezon adı",
  "settings.renameTokenEpisode": "Bölüm numarası",
  "settings.renameTokenAbsoluteEpisode": "Mutlak bölüm numarası",
  "settings.renameTokenEpisodeTitle": "Bölüm başlığı",
  "settings.renameTokenGroup": "Sürüm grubu",
  "settings.renameTokenExt": "Dosya uzantısı",
  "settings.renameValidationUnmatchedOpen": "Eşleşmeyen açılış parantezi '{'",
  "settings.renameValidationUnmatchedClose": "Eşleşmeyen kapanış parantezi '}'",
  "settings.renameValidationUnknownToken": "Bilinmeyen belirteç: {{token}}",
  "settings.renameValidationInvalidPadding":
    "Sayı doldurma 0 ile 240 arasında bir ASCII tam sayı olmalıdır: {{padding}}",
  "settings.renameValidationInvalidFilter":
    "Geçersiz belirteç filtresi: {{filter}}",
  "settings.renameValidationEmpty": "Yeniden adlandırma şablonu boş olamaz",
  "settings.renameValidationInvalidOptionalGroup": "Geçersiz isteğe bağlı grup",
  "settings.renameValidationNestedOptionalGroup":
    "İsteğe bağlı gruplar iç içe olamaz",
  "settings.renameValidationUnsupportedOptionalFallback":
    "İsteğe bağlı gruplar yedek dalları desteklemez",
  "settings.mediaSettingsSaved": "Medya ayarları kaydedildi.",
  "rename.previewButton": "Yeniden adlandırmayı önizle",
  "rename.previewing": "Önizleniyor…",
  "rename.applyButton": "Yeniden adlandırmayı uygula",
  "rename.applying": "Uygulanıyor…",
  "rename.currentPath": "Geçerli",
  "rename.proposedPath": "Önerilen",
  "rename.planSummary":
    "{{total}} öğe, {{renamable}} yeniden adlandırılabilir, {{noop}} değişiklik yok, {{conflicts}} çakışma, {{errors}} hata",
  "rename.noRenamableFiles": "Yeniden adlandırılması gereken dosya yok.",
  "rename.blockedFiles":
    "{{count}} dosya yeniden adlandırılamıyor ve bu yapımın yeniden adlandırılmasını durduracak.",
  "rename.sampleNote":
    "Yeniden adlandırılacak {{renamable}} dosyanın ilk {{shown}} tanesi gösteriliyor.",
  "settings.sectionTitle": "Ayarlar • {{section}}",
  "settings.generalText": "Genel uygulama ayarları.",
  "settings.generalPlaceholder": "Dili ve diğer genel tercihleri yapılandırın.",
  "settings.dateTimeFormatLabel": "Tarih ve saat biçimi",
  "settings.dateTimeFormatLocale": "Bölgesel varsayılan",
  "settings.dateTimeFormatIso24h": "YYYY-AA-GG, 24 saat biçimi",
  "settings.dateTimeFormatHelp":
    "Tarih ve saatlerin arayüzde nasıl gösterileceğini belirler.",
  "settings.historyRetentionTitle": "Geçmiş saklama",
  "settings.historyRetentionHelp":
    "Bu, Scryer'ın kullanıcıya gösterilen geçmişini ve denetim kaydını korur. Değişiklikler sonraki bakım çalıştırmasında geçerli olur.",
  "settings.historyRetentionExternalHelp":
    "Edinim geçici verilerinin işletimsel temizliği yine çalışır ve bu ayar SABnzbd, NZBGet veya Weaver'ın tuttuğu geçmişi denetlemez.",
  "settings.featuresHeader": "Özellikler",
  "settings.apiExplorerLabel": "API gezginini etkinleştir",
  "settings.apiExplorerHelp":
    "Sistem ayarlarını yönetme iznine sahip kullanıcılar için API gezinme öğesine GraphiQL ekler. İstekler API anahtarı veya OAuth kitaplık izinleriyle çalışır.",
  "apiExplorer.accessMode": "Erişim türü",
  "apiExplorer.renameTab": "Sekmeyi yeniden adlandır",
  "apiExplorer.tabName": "Sekme adı",
  "apiExplorer.apiKey": "API anahtarı",
  "apiExplorer.oauth": "OAuth uygulaması",
  "apiExplorer.apiKeyHelp":
    "Etkileşimli hesap erişimi olmadan uygulama ve kitaplık izinleriniz. Abonelikler kullanılamaz.",
  "apiExplorer.oauthHelp":
    "Yalnızca kitaplık izinleriniz. Uygulama ayarları ve hesap işlemleri kullanılamaz.",
  "apiExplorer.sessionHelp":
    "Geçerli oturumunuzu kullanır. Kimlik bilgisi veya istemci kurulumu gerekmez.",
  "settings.experimentalFeaturesLabel": "Deneysel özellikleri etkinleştir",
  "settings.experimentalFeaturesHelp":
    "Deneysel özellikler herhangi bir zamanda haber verilmeden değişebilir. Önceki değişikliklerle uyumluluğu korumak için elimizden geleni yaparız, ancak bunu garanti edemeyiz.",
  "settings.personalizedDiscoveryLabel": "Kişiselleştirilmiş keşif",
  "settings.personalizedDiscoveryHelp":
    "Keşif'in sahip olduklarınıza göre yapım önerebilmesi için kitaplığınızın bir özetini üst veri ağ geçidine gönderir. Keşif'i yalnızca genel akışlarla sınırlı tutmak için kapatın.",
  "settings.disabledFacetsLabel": "Medya türleri",
  "settings.disabledFacetsHelp":
    "Bir medya türünü herkes için kapatın. Gezinmeden, keşiften, aramadan ve seçicilerden kalkar; aramaları, taramaları ve yenilemeleri durur. Zaten sahip olduğunuz yapımlara yine ulaşılabilir.",
  "settings.disabledFacetsLastEnabled": "En az bir medya türü açık kalmalıdır.",
  "settings.thediscdbLookupLabel":
    "Bir Blu-ray'deki hangi başlığın film olduğunu TheDiscDB'ye sor",
  "settings.thediscdbLookupHelp":
    "Otomatik bir içe aktarma bir Blu-ray disk klasörü olduğunda Scryer, hangi başlığın film olduğunu bulmak için diskin video dosyalarının boyutlarından oluşturulan bir parmak izini üçüncü taraf bir hizmet olan TheDiscDB'ye gönderir. Kitaplığınız veya disk hakkında başka hiçbir şey gönderilmez.",
  "settings.srrdbFilenameRecoveryLabel":
    "Gizlenmiş dosya adlarını srrdb.com'dan kurtar",
  "settings.srrdbFilenameRecoveryHelp":
    "SABnzbd veya NZBGet'ten otomatik bir içe aktarma gizlenmiş adlı video dosyaları içerdiğinde, Scryer özgün dosya adını bulmak için her dosyanın CRC-32 sağlama toplamını ve boyutunu üçüncü taraf bir hizmet olan srrdb.com'a gönderir. Kitaplığınız veya dosya hakkında başka hiçbir şey gönderilmez. Diskteki dosyalar hiçbir zaman yeniden adlandırılmaz.",
  "discovery.personalizedDisabled":
    "Kişiselleştirilmiş keşif bu kurulumda kapalı.",
  "discovery.browseBy.action": "Aksiyon",
  "discovery.browseBy.adventure": "Macera",
  "discovery.browseBy.comedy": "Komedi",
  "discovery.browseBy.crime": "Suç",
  "discovery.browseBy.documentary": "Belgeseller",
  "discovery.browseBy.drama": "Dram",
  "discovery.browseBy.family": "Aile",
  "discovery.browseBy.fantasy": "Fantastik",
  "discovery.browseBy.history": "Tarih",
  "discovery.browseBy.horror": "Korku",
  "discovery.browseBy.mystery": "Gizem",
  "discovery.browseBy.romance": "Romantik",
  "discovery.browseBy.science-fiction": "Bilim kurgu",
  "discovery.browseBy.thriller": "Gerilim",
  "discovery.browseBy.war": "Savaş",
  "discovery.browseBy.western": "Western",
  "discovery.browseBy.sports": "Spor",
  "discovery.browseBy.supernatural": "Doğaüstü",
  "discovery.browseBy.coming-of-age": "Büyüme hikâyeleri",
  "discovery.browseBy.found-family": "Seçilmiş aile",
  "discovery.browseBy.revenge": "İntikam",
  "discovery.browseBy.heist": "Soygun",
  "discovery.browseBy.time-travel": "Zaman yolculuğu",
  "discovery.browseBy.dystopia": "Distopya",
  "discovery.browseBy.cyberpunk": "Siberpunk",
  "discovery.browseBy.superhero": "Süper kahramanlar",
  "discovery.browseBy.vampire": "Vampirler",
  "discovery.browseBy.zombie": "Zombiler",
  "discovery.browseBy.survival": "Hayatta kalma",
  "discovery.browseBy.space": "Uzay",
  "discovery.browseBy.detective": "Dedektifler",
  "discovery.browseBy.organized-crime": "Organize suç",
  "discovery.browseBy.period-drama": "Dönem dramaları",
  "discovery.browseBy.psychological": "Psikolojik",
  "discovery.browseBy.mythology": "Mitoloji",
  "discovery.browseBy.isekai": "Isekai",
  "discovery.browseBy.mecha": "Mecha",
  "discovery.browseBy.martial-arts": "Dövüş sanatları",
  "discovery.browseBy.music": "Müzik",
  "discovery.browseBy.workplace": "İş yeri",
  "discovery.browseBy.medical": "Tıp",
  "discovery.browseBy.military": "Askerî",
  "discovery.browseBy.spy": "Casuslar",
  "discovery.browseBy.royal-politics": "Saray entrikaları",
  "discovery.browseBy.first-love": "İlk aşk",
  "discovery.browseBy.forbidden-love": "Yasak aşk",
  "discovery.browseBy.lgbtq": "LGBTQ+",
  "discovery.browseBy.samurai": "Samuray",
  "discovery.browseBy.magical-girl": "Büyülü kızlar",
  "discovery.browseBy.genreHeading": "Türe göre göz at",
  "discovery.browseBy.themeHeading": "Temaya göre göz at",
  "discovery.browseBy.titleCount": "{{count}} yapım",
  "discovery.railScroll.right": "{{heading}}: sağa kaydır",
  "discovery.railScroll.left": "{{heading}}: sola kaydır",
  "discovery.section.seeAll": "Tümünü gör",
  "discovery.section.seeAllLabel": "Tümünü gör: {{section}}",
  "discovery.section.backToDiscovery": "Keşif'e dön",
  "discovery.section.titleCount": "{{count}} yapım",
  "discovery.section.sortLabel": "Sırala",
  "discovery.section.sort.relevance": "İlgi düzeyi",
  "discovery.section.sort.popularity": "Popülerlik",
  "discovery.section.sort.rating": "Değerlendirme",
  "discovery.section.sort.releaseDate": "Çıkış tarihi",
  "discovery.section.sort.title": "Başlık",
  "discovery.section.hideOwned": "Sahip olunanları gizle",
  "discovery.section.hideRequested": "İstenenleri gizle",
  "discovery.section.empty": "Bu filtrelerle eşleşen yapım yok.",
  "discovery.section.loadMore": "Daha fazla yükle",
  "discovery.section.preferenceSaveFailed": "Izgara tercihi kaydedilemedi.",
  "discovery.rail.becauseYouLike.action": "Aksiyon sevdiğiniz için",
  "discovery.rail.becauseYouLike.adventure": "Macera sevdiğiniz için",
  "discovery.rail.becauseYouLike.comedy": "Komedi sevdiğiniz için",
  "discovery.rail.becauseYouLike.crime": "Suç hikâyeleri sevdiğiniz için",
  "discovery.rail.becauseYouLike.documentary": "Belgesel sevdiğiniz için",
  "discovery.rail.becauseYouLike.drama": "Dram sevdiğiniz için",
  "discovery.rail.becauseYouLike.family": "Aile favorilerini sevdiğiniz için",
  "discovery.rail.becauseYouLike.fantasy":
    "Fantastik yapımları sevdiğiniz için",
  "discovery.rail.becauseYouLike.history": "Tarih sevdiğiniz için",
  "discovery.rail.becauseYouLike.horror": "Korku sevdiğiniz için",
  "discovery.rail.becauseYouLike.mystery": "Gizem sevdiğiniz için",
  "discovery.rail.becauseYouLike.romance": "Romantik yapımları sevdiğiniz için",
  "discovery.rail.becauseYouLike.science-fiction":
    "Bilim kurgu sevdiğiniz için",
  "discovery.rail.becauseYouLike.thriller": "Gerilim sevdiğiniz için",
  "discovery.rail.becauseYouLike.war": "Savaş hikâyeleri sevdiğiniz için",
  "discovery.rail.becauseYouLike.western": "Western sevdiğiniz için",
  "discovery.rail.becauseYouLike.sports": "Spor hikâyeleri sevdiğiniz için",
  "discovery.rail.becauseYouLike.supernatural":
    "Doğaüstü yapımları sevdiğiniz için",
  "discovery.rail.becauseYouLike.coming-of-age":
    "Büyüme hikâyeleri sevdiğiniz için",
  "discovery.rail.becauseYouLike.found-family":
    "Seçilmiş aile hikâyeleri sevdiğiniz için",
  "discovery.rail.becauseYouLike.revenge": "İntikam hikâyeleri sevdiğiniz için",
  "discovery.rail.becauseYouLike.heist": "Soygun hikâyeleri sevdiğiniz için",
  "discovery.rail.becauseYouLike.time-travel":
    "Zaman yolculuğu sevdiğiniz için",
  "discovery.rail.becauseYouLike.dystopia": "Distopya sevdiğiniz için",
  "discovery.rail.becauseYouLike.cyberpunk": "Siberpunk sevdiğiniz için",
  "discovery.rail.becauseYouLike.superhero":
    "Süper kahramanları sevdiğiniz için",
  "discovery.rail.becauseYouLike.vampire": "Vampirleri sevdiğiniz için",
  "discovery.rail.becauseYouLike.zombie": "Zombileri sevdiğiniz için",
  "discovery.rail.becauseYouLike.survival":
    "Hayatta kalma hikâyeleri sevdiğiniz için",
  "discovery.rail.becauseYouLike.space": "Uzay maceraları sevdiğiniz için",
  "discovery.rail.becauseYouLike.detective":
    "Dedektif hikâyeleri sevdiğiniz için",
  "discovery.rail.becauseYouLike.organized-crime":
    "Organize suç hikâyeleri sevdiğiniz için",
  "discovery.rail.becauseYouLike.period-drama":
    "Dönem dramaları sevdiğiniz için",
  "discovery.rail.becauseYouLike.psychological":
    "Psikolojik hikâyeler sevdiğiniz için",
  "discovery.rail.becauseYouLike.mythology": "Mitoloji sevdiğiniz için",
  "discovery.rail.becauseYouLike.isekai": "Isekai sevdiğiniz için",
  "discovery.rail.becauseYouLike.mecha": "Mecha sevdiğiniz için",
  "discovery.rail.becauseYouLike.martial-arts":
    "Dövüş sanatları sevdiğiniz için",
  "discovery.rail.becauseYouLike.music": "Müzik hikâyeleri sevdiğiniz için",
  "discovery.rail.becauseYouLike.workplace":
    "İş yeri hikâyeleri sevdiğiniz için",
  "discovery.rail.becauseYouLike.medical": "Tıp dramaları sevdiğiniz için",
  "discovery.rail.becauseYouLike.military": "Askerî hikâyeler sevdiğiniz için",
  "discovery.rail.becauseYouLike.spy": "Casus hikâyeleri sevdiğiniz için",
  "discovery.rail.becauseYouLike.royal-politics":
    "Saray entrikaları sevdiğiniz için",
  "discovery.rail.becauseYouLike.first-love":
    "İlk aşk hikâyeleri sevdiğiniz için",
  "discovery.rail.becauseYouLike.forbidden-love":
    "Yasak aşk hikâyeleri sevdiğiniz için",
  "discovery.rail.becauseYouLike.lgbtq": "LGBTQ+ hikâyeleri sevdiğiniz için",
  "discovery.rail.becauseYouLike.samurai": "Samuray hikâyeleri sevdiğiniz için",
  "discovery.rail.becauseYouLike.magical-girl":
    "Büyülü kız hikâyeleri sevdiğiniz için",
  "settings.keepHistoryForever": "Geçmişi sonsuza kadar sakla",
  "settings.historyRetentionDaysHeader": "Geçmişi saklama süresi",
  "settings.historyRetentionDaysSuffix": "gün",
  "settings.securitySessionDurationSuffix": "gün",
  "settings.generalSaved": "Genel ayarlar kaydedildi.",
  "settings.verificationDepthHelp":
    "Scryer'ın kopyalanan bir dosyayı kaynağa dokunmadan önce ne kadar ayrıntılı doğrulayacağı.",
  "settings.verificationDepthLabel": "Doğrulama derinliği",
  "settings.verificationDepthFull": "Tam geri okuma",
  "settings.verificationDepthFullHelp":
    "Kopyayı baştan sona geri okur ve kopyalama sırasında hesaplanan sağlama toplamıyla karşılaştırır.",
  "settings.verificationDepthQuick": "Hızlı denetim (varsayılan)",
  "settings.verificationDepthQuickHelp":
    "Dosya boyutunu ve örneklenen baş ve son içeriği karşılaştırır. Daha hızlıdır, ancak güvencesi daha zayıftır.",
  "settings.verificationDepthSaved": "Doğrulama derinliği kaydedildi.",
  "settings.uiSaved": "Görüntü ayarları kaydedildi.",
  "settings.historyRetentionValidation":
    "Geçmiş sonsuza kadar saklanmıyorsa geçmiş saklama süresi en az 1 gün olmalıdır.",
  "settings.imageCacheTitle": "Görsel önbelleği",
  "settings.imageCacheMaxSizeLabel": "Görsel önbelleği boyutu",
  "settings.imageCacheMbSuffix": "MiB",
  "settings.imageCacheEnvOverride":
    "SCRYER_IMAGE_CACHE_MAX_BYTES etkin. Geçerli olan onun değeridir; kayıtlı sınır, ortam geçersiz kılması kaldırıldıktan sonra uygulanır.",
  "settings.imageCacheMaxSizeValidation":
    "Görsel önbelleğinin en büyük boyutu en az 1 MiB olmalıdır.",
  "settings.clearImageCache": "Görsel önbelleğini temizle",
  "settings.clearingImageCache": "Görsel önbelleği temizleniyor…",
  "settings.imageCacheClearQueued":
    "Görsel önbelleği sıfırlama kuyruğa eklendi.",
  "settings.pluginHttpTrustTitle": "Eklenti HTTPS güvenilen sertifikaları",
  "settings.pluginHttpTrustAdvancedLabel": "Gelişmiş özellik",
  "settings.pluginHttpTrustStoredCount": "{{count}} kayıtlı",
  "settings.pluginHttpTrustDescription":
    "WASM eklentilerinin giden HTTPS güvenini ek özel veya kendi yönettiğiniz sertifika yetkilileriyle genişletin.",
  "settings.pluginHttpTrustWarningTitle":
    "Bunu yalnızca sertifika yetkilisine güveniyorsanız kullanın",
  "settings.pluginHttpTrustWarningBody":
    "Bu sertifikalar eklentilerin giden istekleri için HTTPS güvenini genişletir. Yalnızca denetiminizdeki veya açıkça güvendiğiniz sertifika yetkilisi dosyalarını yükleyin.",
  "settings.pluginHttpTrustUploadButton": "Güvenilen sertifikaları yükle",
  "settings.pluginHttpTrustClearButton": "Tümünü temizle",
  "settings.pluginHttpTrustEmpty": "Ek güvenilen sertifika yüklenmedi.",
  "settings.pluginHttpTrustEntryLabel": "Güvenilen sertifika",
  "settings.pluginHttpTrustUploadMissingCertificate":
    "Yüklenen dosya bir PEM sertifika bloğu veya DER sertifikası içermiyordu.",
  "settings.pluginHttpTrustUploadTrailingText":
    "Yüklenen PEM dosyası beklenmeyen, sertifika olmayan metin içeriyordu.",
  "settings.pluginHttpTrustUploadInvalidCertificate":
    "Yüklenen sertifika ayrıştırılamadı.",
  "settings.pluginHttpTrustUploadReadError":
    "Yüklenen sertifika dosyası işlenemedi.",
  "settings.languageChangeTitle": "Dili değiştir",
  "settings.languageChangeWarning":
    "Dili değiştirmek (yeni dil: {{language}}) kitaplığınızdaki tüm yapımların üst verisini (adlar, açıklamalar, sıralama başlıkları) yeni dilde yeniden indirir. Arayüz hemen değişir, ancak tüm dil içeriğinin değişmesi 24 saate kadar sürebilir.",
  "settings.languageChangeConfirm": "Dili değiştir",
  "settings.metadataRehydrationStarted":
    "Üst veri yenileme başladı. Yapımlar arka planda güncellenecek.",
  "settings.metadataLanguageMismatch":
    "Başlıklar ve açıklamalar şu dilde alınıyor: {{current}}.",
  "settings.metadataLanguageApply": "Üst veri için kullan: {{language}}",
  "theme.label": "Tema",
  "theme.light": "Açık",
  "theme.dark": "Koyu",
  "theme.system": "Sistem",
  "search.globalPlaceholder": "Film, dizi, anime, eylem ve ayar arayın…",
  "search.globalPlaceholderNoLibrary":
    "Film, dizi, anime, eylem ve ayar arayın…",
  "search.overlayPlaceholder":
    "Kitaplıklarınızda, eylemlerde, ayarlarda ve diğer her yerde arayın…",
  "search.overlayPlaceholderNoLibrary":
    "Film, dizi, anime, eylem ve ayar arayın…",
  "search.shortcutHint": "⌘K",
  "search.shortcutHintControl": "Ctrl+K",
  "search.title": "Genel arama",
  "search.subtitle":
    "Film, dizi, anime, kitaplığınız, eylemler ve ayarlar arasında arayın.",
  "search.subtitleNoLibrary": "Film, dizi, anime, eylem ve ayar arayın.",
  "search.subtitleWithQuery": "“{{query}}” için sonuçlar",
  "search.statusLoading": "“{{query}}” aranıyor…",
  "search.statusResultOne": "“{{query}}” için 1 sonuç",
  "search.statusResultOther": "“{{query}}” için {{count}} sonuç",
  "search.statusNoResults": "“{{query}}” için eşleşme yok",
  "search.tabAll": "Tümü",
  "search.tabLibrary": "Kitaplıkta",
  "search.inLibrary": "Kitaplıkta",
  "search.actionsAndSettings": "Eylemler ve ayarlar",
  "search.alreadyInCollection": "zaten koleksiyonunuzda",
  "search.resultCountOne": "1 sonuç",
  "search.resultCountOther": "{{count}} sonuç",
  "search.monitored": "Takip ediliyor",
  "search.unmonitored": "Takip edilmiyor",
  "search.view": "Görüntüle",
  "search.viewAll": "Tümünü görüntüle",
  "search.add": "Ekle",
  "search.addToAnotherLibrary": "Başka bir kitaplığa ekle",
  "search.requestForAnotherLibrary": "Başka bir kitaplık için iste",
  "search.chooseLibraryToView":
    "Görüntülemek için bir kitaplık seçin: {{name}}",
  "search.footerTip":
    "Bulamıyor musunuz? Başka bir terim deneyin veya indeksleyicilerinizi denetleyin.",
  "search.searchTips": "Arama ipuçları",
  "search.tipTitles":
    "Film, dizi veya anime başlığına, katalog adına, eyleme ya da ayara göre arayın.",
  "search.tipTitlesNoLibrary":
    "Film, dizi veya anime başlığına, eyleme ya da ayara göre arayın.",
  "search.tipTabs":
    "Sonuçları kitaplığınızla veya tek bir katalog türüyle sınırlamak için sekmeleri kullanın.",
  "search.tipTabsNoLibrary":
    "Sonuçları tek bir katalog türüyle sınırlamak için sekmeleri kullanın.",
  "search.tipIndexers":
    "Üst veri sonuçlarında olmayan yapımlar için indeksleyicileri denetlemeden önce daha geniş bir terim kullanın.",
  "search.noMatchesFor": "“{{query}}” için eşleşme yok",
  "search.emptyHint":
    "Başka bir film, dizi, anime başlığı, katalog adı, eylem veya ayar deneyin.",
  "search.emptyHintNoLibrary":
    "Başka bir film, dizi, anime başlığı, eylem veya ayar deneyin.",
  "search.minimumQueryTitle": "Yazmaya devam edin",
  "search.minimumQueryHint":
    "Kitaplığınızda ve üst veride aramak için en az 2 karakter yazın.",
  "search.minimumQueryHintNoLibrary":
    "Üst veride aramak için en az 2 karakter yazın.",
  "search.noCatalogMatches": "Henüz yönetilen katalogda eşleşme yok.",
  "search.noMetadataMatches": "Bu bölümde henüz üst veri eşleşmesi yok.",
  "search.alreadyCataloged": "Zaten katalogda",
  "search.cataloged": "Katalogda",
  "search.unavailable": "Kullanılamıyor",
  "search.configureAdd": "Ekleme seçeneklerini yapılandır",
  "search.addConfigLibrary": "Kitaplık",
  "search.addConfigQualityProfile": "Kalite profili",
  "search.addConfigRequiredAudio": "Gerekli ses dili",
  "search.addConfigPreferredAudio": "Tercih edilen ses dili",
  "search.addConfigAudioChoose": "Dil seçin",
  "search.addConfigAudioRequireNone": "Hiçbirini gerektirme",
  "search.addConfigInheritLibrary": "Kitaplıktan devral",
  "search.addConfigRootFolder": "Kök klasör",
  "search.addConfigSeasonFolder": "Sezon klasörü",
  "search.addConfigMinAvailabilityNoReleaseDate":
    "Henüz bilinen bir çıkış tarihi yok. Otomatik aramalar biri bilinene kadar bekler.",
  "search.addConfigMonitorType": "Takip türü",
  "search.addConfigNoQualityProfiles": "Yapılandırılmış kalite profili yok.",
  "search.seasonFolder.enabled": "Etkin",
  "search.seasonFolder.disabled": "Devre dışı",
  "search.monitorType.monitored": "Takip ediliyor",
  "search.monitorType.unmonitored": "Takip edilmiyor",
  "search.monitorType.futureEpisodes": "Gelecek bölümler",
  "search.monitorType.missingAndFutureEpisodes": "Eksik + gelecek bölümler",
  "search.monitorType.allEpisodes": "Tüm bölümler",
  "search.monitorType.firstSeason": "İlk sezon",
  "search.monitorType.pilot": "Pilot bölüm",
  "search.monitorType.allSeasonPilots": "Her sezonun ilk bölümü",
  "search.monitorType.none": "Hiçbiri",
  "search.monitorType.advanced": "Gelişmiş",
  "monitorSelection.seasons": "Sezonlar",
  "monitorSelection.seriesMovies": "Dizi filmleri",
  "monitorSelection.specials": "Özel bölümler",
  "monitorSelection.season": "Sezon {{number}}",
  "monitorSelection.seasonNamed": "Sezon {{number}}: {{name}}",
  "monitorSelection.selectAll": "Tümünü seç",
  "monitorSelection.clear": "Temizle",
  "monitorSelection.retry": "Yeniden dene",
  "monitorSelection.loading": "Sezonlar yükleniyor…",
  "monitorSelection.loadFailed": "Bu yapımın sezonları yüklenemedi.",
  "monitorSelection.noSeasons": "Bu yapım için sezon döndürülmedi.",
  "monitorSelection.unavailable":
    "Gelişmiş takip bir TVDB eşleşmesi gerektirir ve bu sonucun TVDB eşleşmesi yok.",
  "monitorSelection.emptyHint": "En az bir sezon veya dizi filmi seçin.",
  "monitorSelection.summaryPrefix": "İstenen: {{selection}}",
  "monitorSelection.summaryMovies": "Filmler: {{movies}}",
  "search.adding": "Ekleniyor…",
  "search.request": "İste",
  "search.requesting": "İsteniyor…",
  "search.facetMovie": "Film",
  "search.facetSeries": "Dizi",
  "search.facetAnime": "Anime",
  "search.metadataSearch": "Üst veri araması",
  "toast.catalogAdded": "Kataloğa eklendi",
  "toast.catalogAddedAutoSearch": "Otomatik arama kuyruğa eklendi.",
  "toast.releaseGrabbed": "Sürüm alındı",
  "toast.titleImported": "Yapım içe aktarıldı",
  "toast.viewInCatalog": "Katalogda görüntüle",
  "toast.viewInActivity": "Etkinlikte görüntüle",
  "label.back": "Geri",
  "label.close": "Kapat",
  "label.dismiss": "Kapat",
  "label.copy": "Kopyala",
  "label.copied": "Kopyalandı",
  "pwa.offline": "Çevrimdışısınız. Bazı özellikler kullanılamayabilir.",
  "pwa.installApp": "Scryer'ı yükle",
  "pwa.iosInstallHint":
    "Yüklemek için paylaş düğmesine dokunup “Ana Ekrana Ekle” seçeneğini seçin.",
  "smgUpgrade.deprecatedTitle": "Scryer güncellemesi önerilir",
  "smgUpgrade.deprecatedBody":
    "Bu Scryer sürümünün desteği sona ermek üzere. Scryer'ı kullanmaya devam etmek için yakında yükseltin.",
  "smgUpgrade.blockedTitle": "Scryer güncellemesi gerekli",
  "smgUpgrade.blockedBody":
    "Bu Scryer sürümü artık desteklenmiyor. Scryer'ı kullanmaya devam etmek için şimdi yükseltin.",
  "smgUpgrade.minimumVersion": "Desteklenen en düşük sürüm: {{version}}",
  "smgUpgrade.deadline": "Desteğin bitişi: {{date}}",
  "smgUpdate.title": "Scryer güncellemesi var",
  "smgUpdate.body": "Çalışan sürüm: {{current}}. En son sürüm: {{latest}}.",
  "smgUpdate.releaseNotes": "Sürüm notları",
  "title.addAndQueue": "Yapımı ekle ve kuyruğa al",
  "title.addToCatalog": "Kataloğa ekle",
  "title.name": "Yapım adı",
  "title.namePlaceholder": "TVDB'de başlığa göre ara",
  "title.facet": "Medya türü",
  "title.manageMovies": "Filmleri yönet",
  "title.manageSeries": "Dizileri yönet",
  "title.manageAnime": "Animeyi yönet",
  "title.monitored": "Takip ediliyor",
  "title.unmonitored": "Takip edilmiyor",
  "title.ended": "Bitti",
  "title.continuing": "Devam ediyor",
  "title.upcoming": "Yakında",
  "title.backToFacet": "Geri dön: {{facet}}",
  "title.notFound": "Yapım bulunamadı.",
  "title.noPoster": "Afiş yok",
  "title.addedAt": "Eklendi: {{date}}",
  "title.monitorAction": "Takip et",
  "title.unmonitorAction": "Takibi bırak",
  "title.renameAction": "Yeniden adlandır",
  "title.moveAction": "Taşı",
  "title.filterPlaceholder": "Yönetilen yapımları filtrele",
  "title.loading": "Veri yüklenmedi",
  "title.noManaged": "Bu bölüm için yapım bulunamadı.",
  "title.statusTemplate": "{{count}} yapım yüklendi.",
  "title.contextPanelTitle": "Yapım ayrıntıları",
  "title.contextTitleList": "Yapım listesi",
  "title.contextListDisclosure": "Liste",
  "title.showTitleList": "Listeyi göster",
  "title.sortBy": "Sırala",
  "title.sortAscending": "Artan",
  "title.sortDescending": "Azalan",
  "title.sameFilmAsSeriesMovie":
    "Ayrıca şu yapımların dizi filmi olarak izleniyor: {{titles}}.",
  "title.sameFilmAsMovieTitle": "Ayrıca film olarak izleniyor: {{titles}}.",
  "title.sameFilmBeforeAdd":
    "Zaten şu yapımların dizi filmi olarak izleniyor: {{titles}}.",
  "title.sameFilmMarker": "Ayrıca film olarak izleniyor",
  "title.hideTitleList": "Listeyi gizle",
  "title.contextForYouTitle": "Keşfet",
  "title.contextForYouTop": "Öne çıkanlar",
  "title.contextPopular": "Popüler",
  "title.contextForYouTopMoviesThisWeek": "Bu haftanın öne çıkan filmleri",
  "title.contextForYouTopSeriesThisWeek": "Bu haftanın öne çıkan dizileri",
  "title.contextForYouTopAnimeThisWeek": "Bu haftanın öne çıkan animeleri",
  "title.contextForYouGenre": "Sevdiğiniz tür: {{genre}}",
  "title.contextForYouTag": "Sevdiğiniz etiket: {{tag}}",
  "title.contextForYouAcclaimed": "Beğenilenler - Kitaplığınızda yok",
  "title.contextForYouCompleteCollection": "Koleksiyonu tamamlayın",
  "title.contextForYouReasonTop": "Güçlü kitaplık eşleşmesi",
  "title.contextForYouReasonWeekly": "Haftalık kitaplık sinyali",
  "title.contextForYouReasonGenre": "Rafınızla eşleşiyor: {{genre}}",
  "title.contextForYouReasonTag": "Rafınızla eşleşiyor: {{tag}}",
  "title.contextForYouReasonAcclaimed": "Yüksek puanlı ve kitaplığınızda yok",
  "title.contextForYouReasonCollection":
    "Sahip olduğunuz bir koleksiyonun parçası",
  "title.contextForYouEmptyTitle": "Henüz öneri yok",
  "title.contextForYouEmptyBody":
    "Bu kitaplık görünümünü oluşturmak için yapım ekleyin veya tarayın.",
  "title.topBilledCast": "Başrol oyuncuları",
  "title.dubCast": "Seslendirme kadrosu",
  "title.dubCastLanguage": "Dil",
  "title.contextMoreLikeThis": "Benzerleri",
  "title.contextBlockedReleases": "Engellenen sürümler",
  "title.clearBlockedRelease":
    "Engellenenler listesinden kaldır: {{releaseName}}",
  "title.clearBlockedReleaseHint":
    "Bu sürümü yeniden alınabilmesi için engellenenler listesinden kaldırın",
  "title.markedBadFile": "Kötü olarak işaretlendi",
  "title.badFileEntry": "Kötü dosya ({{size}})",
  "title.unmarkBadFile": "Kötü dosya işaretini kaldır: {{releaseName}}",
  "title.unmarkBadFileAction": "Kötü işaretini kaldır",
  "title.unmarkBadFileHint":
    "Aynı içeriğin yeniden içe aktarılabilmesi için bu dosyanın işaretini kaldırın.",
  "title.contextAdded": "Eklendi",
  "title.columns": "Sütunlar",
  "title.toggleColumns": "Sütunları aç/kapat",
  "title.table.groupCore": "Temel",
  "title.table.groupRatings": "Değerlendirmeler",
  "title.table.groupMedia": "Medya",
  "title.table.groupOperational": "İşletim",
  "title.table.facet": "Medya türü",
  "title.table.library": "Kitaplık",
  "title.table.monitored": "Takip ediliyor",
  "title.table.qualityTier": "Kalite",
  "title.table.profile": "Profil",
  "title.table.episodes": "Bölümler",
  "title.table.year": "Yıl",
  "title.table.runtime": "Süre",
  "title.table.avgRuntime": "Ort. süre",
  "title.table.episodeProgressTooltip": "{{owned}} / {{total}} bölüm",
  "title.table.episodeProgressExpectedTooltip":
    "{{onDisk}} / {{expected}} bölüm (toplam: {{total}})",
  "title.table.status": "Durum",
  "title.table.root": "Kök",
  "title.table.popularity": "Popülerlik",
  "title.table.resolution": "Çözünürlük",
  "title.table.hdr": "HDR",
  "title.table.audioCodec": "Ses kodeki",
  "title.table.size": "Boyut",
  "title.viewModeToggle": "Görünüm modu",
  "title.viewModeCompact": "Sıkışık",
  "title.viewModePosterTable": "Liste",
  "title.viewModePoster": "Afiş görünümü",
  "title.viewModeGraph": "Grafik görünümü",
  "libraryGraph.regionLabel": "Kitaplık grafiği",
  "libraryGraph.resetView": "Grafiği sığdır",
  "libraryGraph.clustersLabel": "Kümeler",
  "libraryGraph.clusterAroundTitle": "Çevresindekiler: {{title}}",
  "libraryGraph.unplaced": "Diğer her şey",
  "libraryGraph.collapsedCluster": "{{name}} ({{count}} yapım)",
  "libraryGraph.linkedBy": "Bağlantı nedeni",
  "libraryGraph.empty":
    "Bu görünümdeki yapımların hiçbiri henüz kitaplık grafiğinde değil.",
  "libraryGraph.edgeKind.semantic": "Benzer",
  "libraryGraph.edgeKind.sequel": "Devam",
  "libraryGraph.edgeKind.prequel": "Öncesi",
  "libraryGraph.edgeKind.coWatch": "Sık birlikte izlenir",
  "libraryGraph.edgeKind.relation": "İlişkili",
  "libraryGraph.edgeKind.affinity": "Ortak ilgi: {{label}}",
  "libraryGraph.edgeKind.sharedTaste": "Ortak ilgi",
  "libraryGraph.edgeKind.other": "Bağlantılı",
  "libraryGraph.edgeKind.recommendation": "Önerilen",
  "libraryGraph.notBuilt": "Kitaplık grafiği henüz oluşturulmadı.",
  "discovery.refusal.neighborTargetKeyUnsupported":
    "Bu yapım daha fazla keşfedilemez.",
  "discovery.refusal.neighborTargetKeyFacetMismatch":
    "Bu yapım bu kitaplığın medya türüyle eşleşmiyor, bu yüzden burada keşfedilemez.",
  "libraryGraph.moreLikeThisEmpty": "Henüz benzeri yok.",
  "libraryGraph.backToOverview": "Genel bakışa dön",
  "libraryGraph.findingMoreLikeThis": "Benzerleri bulunuyor…",
  "libraryGraph.reason.recommendedBy": "Şuralarda önerildi: {{sources}}",
  "libraryGraph.reason.similarOn": "Şuralara göre benzer: {{sources}}",
  "libraryGraph.reason.shares": "Ortak noktalar: {{terms}}",
  "libraryGraph.recommendationGroupsLabel": "Öneri grupları",
  "libraryGraph.notInLibrary": "Kitaplığınızda yok",
  "libraryGraph.inLibrary": "Kitaplığınızda",
  "libraryGraph.focusedOutsideLibrary": "{{title}}, kitaplığınızda yok",
  "libraryGraph.trailLabel": "Keşfedilenler",
  "libraryGraph.canvasLabel":
    "Kitaplık grafiği. Bir kümedeki yapımlar arasında gezinmek için ok tuşlarını, birini açmak için Enter tuşunu kullanın.",
  "title.bulkSelectionCount": "{{count}} seçili",
  "title.bulkSelectionPanelTitle": "Toplu seçim",
  "title.bulkEditTitle": "Seçili yapımları düzenle",
  "title.bulkEditDescription":
    "Değişiklikleri seçili {{count}} yapıma uygulayın.",
  "title.bulkDeleteTitle": "Seçili yapımları sil",
  "title.bulkDeleteDescription": "Seçili {{count}} yapımı katalogdan kaldırın.",
  "title.bulkRenameTitle": "Seçili yapımları yeniden adlandır",
  "title.bulkRenameDescription":
    "Seçili {{count}} yapım için yeniden adlandırmaları önizleyin ve uygulayın.",
  "title.selectTitle": "Seç: {{name}}",
  "title.selectAllTitles": "Görünen tüm yapımları seç",
  "title.seasonMonitored": "Sezon takip ediliyor",
  "title.episodeMonitored": "Bölüm takip ediliyor",
  "title.seriesMovieMonitored": "Dizi filmi takip ediliyor",
  "title.deleteFilesOnDisk": "Dosyaları diskten kalıcı olarak sil",
  "title.seasonsAndEpisodes": "Sezonlar ve bölümler",
  "title.noTrackedSeasons": "Bu dizi için henüz izlenen sezon yok.",
  "title.fetchingData": "Veriler alınıyor",
  "title.files": "Dosyalar",
  "title.noFilesTracked": "İzlenen dosya yok.",
  "title.noFilesTrackedHint":
    "Diskteki dosyaları algılamak için bir kitaplık taraması çalıştırın.",
  "title.configureRootFoldersHint":
    "Bu kitaplığı taramadan önce medya türü ayarlarında kök veri klasörlerinizi yapılandırın.",
  "title.invalidRootFoldersTitle": "Bir veya daha fazla kök klasör geçersiz.",
  "title.invalidRootFoldersHint":
    "Kitaplık taraması çalıştırmadan önce medya türü ayarlarında yapılandırılmış kök veri klasörlerinizi düzeltin.",
  "title.configureRootFoldersButton": "Kök veri klasörlerini yapılandır",
  "title.descriptionUnavailable": "Açıklama yok.",
  "title.canon": "Kanon",
  "title.mixed": "Karışık",
  "title.specials": "Özel bölümler",
  "title.seasonNumber": "Sezon {{number}}",
  "title.episodeRange": "Bölüm {{start}} - {{end}}",
  "title.episodeCountOne": "{{count}} bölüm",
  "title.episodeCountOther": "{{count}} bölüm",
  "title.contextReleaseSearchSummary":
    "{{releaseCount}} sürüm · {{indexerCount}} indeksleyicide arandı",
  "title.contextReleaseSearchProgress":
    "{{releaseCount}} sürüm · {{done}}/{{total}} indeksleyici",
  "title.contextReleaseSearchSummaryDetailed":
    "{{releaseCount}} sürüm · {{searched}}/{{total}} indeksleyicide arandı",
  "title.contextReleaseSearchIndexerFailures":
    "{{count}} indeksleyici başarısız oldu: {{names}}",
  "title.contextReleaseSearchIndexerSkipped":
    "{{count}} indeksleyici atlandı: {{names}}",
  "title.contextReleaseSearchIndexerPartlySearched":
    "{{count}} indeksleyicide sorgu bütçesi aşıldığından kısmen arandı: {{names}}",
  "title.contextReleaseSearchIndexerRetryAfter":
    "{{name}}: {{seconds}} sn sonra yeniden sorulabilir",
  "title.contextReleaseSearchUnroutable.noUsenetClient":
    "{{count}} Usenet sürümü gizlendi, etkin Usenet indirme istemcisi yok: {{names}}",
  "title.contextReleaseSearchUnroutable.noTorrentClient":
    "{{count}} torrent sürümü gizlendi, etkin torrent indirme istemcisi yok: {{names}}",
  "title.contextReleaseSearchUnroutable.noHttpClient":
    "{{count}} doğrudan indirme sürümü gizlendi, etkin HTTP indirme istemcisi yok: {{names}}",
  "title.contextReleaseSearchUnroutable.usenetClientPluginUnavailable":
    "{{count}} Usenet sürümü gizlendi, etkin bir indirme istemcisinin eklentisi yüklenmedi: {{names}}",
  "title.contextReleaseSearchUnroutable.torrentClientPluginUnavailable":
    "{{count}} torrent sürümü gizlendi, etkin bir indirme istemcisinin eklentisi yüklenmedi: {{names}}",
  "title.contextReleaseSearchUnroutable.httpClientPluginUnavailable":
    "{{count}} doğrudan indirme sürümü gizlendi, etkin bir indirme istemcisinin eklentisi yüklenmedi: {{names}}",
  "title.contextReleaseSearchUnroutable.unknown":
    "{{count}} sürüm gizlendi, hiçbir etkin indirme istemcisi bunları kabul etmiyor: {{names}}",
  "title.noReleasesFound": "Sürüm bulunamadı: {{name}}.",
  "title.searchNeedsDownloadClientTitle":
    "Arama bir indirme istemcisi gerektirir",
  "title.searchNeedsDownloadClientDescription":
    "Bu yapım sayfasından arama veya etkileşimli arama kullanmadan önce en az bir indirme istemcisi yapılandırın.",
  "title.searchNeedsDownloadClientAction": "İndirme istemcilerini aç",
  "title.qualityProfile": "Kalite profili",
  "title.rootFolder": "Kök klasör",
  "title.catalogFilters.allRootFolders": "Tüm kök klasörler",
  "title.catalogFilters.selectedCount": "{{count}} seçili",
  "title.catalogFilters.minimumYear": "En erken çıkış yılı",
  "title.catalogFilters.maximumYear": "En geç çıkış yılı",
  "title.catalogFilters.loadError": "Filtre seçenekleri yenilenemedi.",
  "title.catalogFilters.retry": "Filtre seçeneklerini yeniden dene",
  "title.defaultRootFolder": "Varsayılan ({{path}})",
  "title.inheritDefault": "Varsayılanı devral",
  "title.inheritQualityProfile": "Devral ({{name}})",
  "title.monitoredSection": "Takip edilenler: {{facet}}",
  "title.searchReleasesAction": "Sürüm ara",
  "title.queueLatest": "En yeniyi kuyruğa al",
  "title.preferredAudioLanguages": "Tercih edilen ses dilleri",
  "title.requiredAudioLanguages": "Gerekli ses dilleri",
  "title.originalAudioLanguagePerTitle": "Özgün dil (yapıma göre)",
  "title.requiredAudioLanguagesFacetInfo":
    "Bu diller, bu medya türü için sürüm seçimi ve içe aktarma doğrulaması sırasında zorunlu tutulur.",
  "title.fixMatchHeading": "Üst veri eşleşmesini düzelt",
  "title.fixMatchAction": "Eşleşmeyi düzelt",
  "title.fixMatchDescriptionMovie":
    "Bu filmin TVDB eşleşmesini onarın. Yerel başlık ve klasör adlandırması aynı kalır.",
  "title.fixMatchDescriptionSeries":
    "Bu yapımın TVDB eşleşmesini onarın. Yerel başlık ve klasör adlandırması aynı kalır.",
  "title.fixMatchDialogTitle": "Eşleşmeyi düzelt",
  "title.fixMatchDialogDescription":
    "TVDB eşleşmesini onarın: {{name}}. Yerel başlık ve klasör adı aynı kalır. Diziler ve animeler sezonları ve bölümleri dahili olarak yeniden oluşturur.",
  "title.fixMatchUnnamed": "bu yapım",
  "title.fixMatchSearchPlaceholder": "TVDB yapımlarında ara",
  "title.fixMatchCurrentTvdbId": "Geçerli TVDB kimliği",
  "title.fixMatchCurrentTvdbNone": "yok",
  "title.fixMatchSearching": "Üst veride aranıyor…",
  "title.fixMatchNoResults": "Üst veri eşleşmesi bulunamadı.",
  "title.fixMatchSelected": "Seçildi",
  "title.fixMatchChoose": "Seç",
  "title.fixMatchApplying": "Eşleşme düzeltiliyor…",
  "title.fixMatchApply": "Eşleşmeyi uygula",
  "title.fixMatchSearchFailed": "Üst veride arama yapılamadı.",
  "title.fixMatchApplyFailed": "Yapım eşleşmesi düzeltilemedi.",
  "title.changeFolderHeading": "Klasörü değiştir",
  "title.changeFolderDescription":
    "Bu yapımın hangi mevcut klasöre sahip olduğunu düzeltin. Hiçbir dosya taşınmaz.",
  "title.changeFolderAction": "Klasörü değiştir",
  "title.changeFolderDialogTitle": "Klasörü değiştir",
  "title.changeFolderDialogDescription":
    "Şu yapıma ait klasörü seçin: {{name}}. Scryer sahipliği yeniden atar ve klasörü yeniden tarar; hiçbir dosya taşınmaz.",
  "title.changeFolderLibrary": "Kitaplık",
  "title.changeFolderCurrentFolder": "Geçerli klasör",
  "title.changeFolderCurrentFolderUnknown":
    "Bir klasör seçtiğinizde gösterilir",
  "title.changeFolderCurrentRoot": "Geçerli kök",
  "title.changeFolderCurrentRootUnknown": "Bilinmiyor",
  "title.changeFolderRootLabel": "Kök",
  "title.changeFolderRootScopeHelp":
    "Yalnızca bu yapımın kitaplık köklerinin içindeki klasörler seçilebilir.",
  "title.changeFolderNoRoots": "Bu yapımın kitaplığında göz atılacak kök yok.",
  "title.changeFolderBrowseLoading": "Klasörler yükleniyor…",
  "title.changeFolderBrowseEmpty": "Burada alt klasör yok.",
  "title.changeFolderBrowseFailed": "Klasörler listelenemedi.",
  "title.changeFolderUp": "Bir üst düzey",
  "title.changeFolderOpen": "Aç",
  "title.changeFolderSelectPrompt":
    "Değişikliği önizlemek için bir klasör seçin.",
  "title.changeFolderPreviewLoading": "Seçilen klasör denetleniyor…",
  "title.changeFolderPreviewFailed": "Klasör değişikliği önizlenemedi.",
  "title.changeFolderSelectedFolder": "Seçilen klasör",
  "title.changeFolderOwnershipUnowned":
    "Bu klasörün sahibi olan bir yapım yok.",
  "title.changeFolderOwnershipThisTitle": "Bu yapım zaten bu klasörün sahibi.",
  "title.changeFolderOwnershipAnother": "Bu klasörün sahibi: {{name}}.",
  "title.changeFolderNoOpHelp":
    "Hiçbir şey gönderilmeyecek. Farklı bir klasör seçin veya bu iletişim kutusunu kapatın.",
  "title.changeFolderTrackedMediaCurrent":
    "Geçerli klasördeki izlenen medya: {{count}}",
  "title.changeFolderTrackedMediaSelected":
    "Seçilen klasördeki izlenen medya: {{count}}",
  "title.changeFolderNoFilesMoved":
    "Hiçbir dosya taşınmayacak. Yalnızca klasör eşleşmesi ve ondan türetilen medya ilişkileri değişir.",
  "title.changeFolderConflictHeading": "Bu klasör zaten başka bir yapıma ait",
  "title.changeFolderChooseResolution":
    "Devam etmek için Klasörleri değiş tokuş et veya Klasörü devral seçeneğini seçin.",
  "title.changeFolderSwapAction": "Klasörleri değiş tokuş et",
  "title.changeFolderSwapExplanation":
    "Bu yapımın geçerli klasörünü şu yapım alır: {{owner}}. Bu yapım ise şu klasörü alır: {{folder}}. Her iki yapım da yeniden taranır.",
  "title.changeFolderTakeOverAction": "Klasörü devral",
  "title.changeFolderTakeOverExplanation":
    "Bu yapım şu klasörü alır: {{folder}}. Şu yapım klasörsüz kalır, eşleşmemiş olur ve Bekleyen içe aktarmalar bölümünde onarılması gerekir: {{owner}}.",
  "title.changeFolderConfirm": "Klasörü değiştir",
  "title.changeFolderApplying": "Klasör değiştiriliyor…",
  "title.changeFolderApplyFailed": "Klasör eşleşmesi değiştirilemedi.",
  "title.changeFolderOutcomeAssigned":
    "“{{name}}” artık şu klasörün sahibi: {{folder}}.",
  "title.changeFolderOutcomeSwapped":
    "“{{name}}” ile “{{other}}” klasörlerini değiş tokuş etti.",
  "title.changeFolderOutcomeAlreadyOwned":
    "“{{name}}” zaten o klasörün sahibiydi; hiçbir şey değişmedi.",
  "title.changeFolderDetachedMedia": "{{count}} medya ilişkisi ayrıldı.",
  "title.changeFolderScanSummary":
    "Tarama: {{scanned}} tarandı • {{matched}} eşleşti • {{imported}} içe aktarıldı • {{unmatched}} eşleşmedi",
  "title.changeFolderDisplacedNote":
    "“{{name}}” şu klasörü kaybetti ve artık eşleşmemiş durumda: {{folder}}. Onu Bekleyen içe aktarmalar bölümünde onarın; orada “Klasör sahipliği kullanıcı tarafından değiştirildi” nedeniyle görünür.",
  "pendingImports.title": "Bekleyen içe aktarmalar",
  "pendingImports.description":
    "Doğru üst veri eşleşmesini seçerek diskteki eşleşmemiş öğeleri çözün. Medya türü: {{facet}}.",
  "pendingImports.unresolvedCountOne": "1 çözülmemiş",
  "pendingImports.unresolvedCountOther": "{{count}} çözülmemiş",
  "pendingImports.loading": "Bekleyen içe aktarmalar yükleniyor…",
  "pendingImports.loadFailed": "Bekleyen içe aktarmalar yüklenemedi.",
  "pendingImports.empty": "Bu medya türü için bekleyen içe aktarma yok.",
  "pendingImports.path": "Yol",
  "pendingImports.searchPlaceholder": "Üst veri başlıklarında ara",
  "pendingImports.searchYearLabel": "Yıl",
  "pendingImports.searchYearPlaceholder": "Yıl",
  "pendingImports.searchYearClear": "Yılı temizle",
  "pendingImports.searchYearHint":
    "Yıl taramadan gelir. Dosya adındaki yıl yanlışsa aramayı genişletmek için temizleyin.",
  "pendingImports.searching": "Üst veride aranıyor…",
  "pendingImports.searchFailed": "Üst veride arama yapılamadı.",
  "pendingImports.searchRequestFailed":
    "Üst veri araması başarısız oldu: {{error}}",
  "pendingImports.noSearchResults": "Üst veri eşleşmesi bulunamadı.",
  "pendingImports.searchAction": "Ara ve eşleştir",
  "pendingImports.match": "Eşleştir",
  "pendingImports.alreadyInLibrary": "Zaten bu kitaplıkta",
  "pendingImports.attachToExistingTitle": "Mevcut yapıma ekle",
  "pendingImports.attachSuccess":
    "Bekleyen içe aktarma şu yapıma eklendi: {{name}}.",
  "pendingImports.ignoredSection": "Yok sayılan içe aktarmalar",
  "pendingImports.ignore": "Yok say",
  "pendingImports.ignoreConfirmTitle": "İçe aktarma yok sayılsın mı?",
  "pendingImports.selectItem": "Seç: {{name}}",
  "pendingImports.selectAll": "Tüm içe aktarmaları seç",
  "pendingImports.bulkIgnoreConfirmTitle":
    "Seçili içe aktarmalar yok sayılsın mı?",
  "pendingImports.bulkIgnoreConfirmDescription":
    "Seçili {{count}} içe aktarma Yok sayılan içe aktarmalar bölümüne taşınsın mı?",
  "pendingImports.bulkIgnoreResult":
    "{{ignored}} içe aktarma yok sayıldı; {{failed}} başarısız oldu.",
  "pendingImports.ignoreSuccess": "İçe aktarma yok sayıldı: {{name}}.",
  "pendingImports.ignoreFailed": "Bekleyen içe aktarma yok sayılamadı.",
  "pendingImports.resolveSuccess": "Bekleyen içe aktarma çözüldü: {{name}}.",
  "pendingImports.resolveFailed": "Bekleyen içe aktarma çözülemedi.",
  "pendingImports.prev": "Önceki",
  "pendingImports.next": "Sonraki",
  "pendingImports.pageRange": "{{start}}–{{end}} / {{total}}",
  "pendingImports.library": "Kitaplık:",
  "pendingImports.knownTitle": "Bilinen yapım:",
  "pendingImports.reason.invalid_title_folder_ownership":
    "Yapım klasörünün kurtarılması gerekiyor",
  "pendingImports.invalidOwnershipHelp":
    "Bu yapım yanlışlıkla bir kitaplık kökünü veya onun üst klasörünü sahipleniyor. Etkinlik bölümünde yapım klasörü kurtarmayı denetleyin. Özgün dosyalar korunur; dosyaları kaydedilen köke taşımayın.",
  "pendingImports.reason.title_already_owns_another_folder":
    "Yapım zaten başka bir klasörün sahibi",
  "pendingImports.reason.metadata_id_lookup_unresolved":
    "Üst veri araması bu klasörün dış kimliğini çözemedi; sonraki tarama yeniden dener",
  "pendingImports.reason.folder_ownership_changed_by_user":
    "Klasör sahipliği kullanıcı tarafından değiştirildi",
  "pendingImports.folderOwnershipChangedHelp":
    "Bu klasör başka bir yapıma verildi, bu yüzden bu yapımın artık klasörü yok. Yapımı açıp doğru klasörü göstermek için Klasörü değiştir seçeneğini kullanın ya da bu öğeyi gizlemek için Yok say seçeneğini kullanın.",
  "pendingImports.ownershipConflictHelp":
    "Bu yapım şu klasöre atanmış: {{folder}}. Bu klasörün dosyalarını oraya taşıyın veya yinelenen klasörü silin, ardından yeniden tarayın.",
  "pendingImports.bindEpisodes": "Bölümleri bağla",
  "pendingImports.bindPreviewLoadFailed": "Bağlama önizlemesi yüklenemedi",
  "pendingImports.bindFailed": "Bekleyen içe aktarma bağlanamadı.",
  "pendingImports.selectAtLeastOneEpisode": "En az bir bölüm seçin.",
  "pendingImports.loadingEpisodeBindings": "Bölüm bağlamaları yükleniyor...",
  "pendingImports.parsedHints": "Ayrıştırılan ipuçları:",
  "pendingImports.parsedHintSeason": " sezon {{season}}",
  "pendingImports.parsedHintEpisodes": " • bölümler {{episodes}}",
  "pendingImports.parsedHintAbsolute": " • mutlak {{absolute}}",
  "pendingImports.useSuggested": "Öneriyi kullan",
  "pendingImports.specials": "Özel bölümler",
  "pendingImports.seasonNumber": "Sezon {{number}}",
  "pendingImports.selectSeason": "Sezon seç",
  "pendingImports.bindSelectedEpisodes": "Seçili bölümleri bağla",
  "pendingImports.episodeNumberLabel": "Bölüm {{number}}",
  "tvdb.searchResults": "Üst veri arama sonuçları",
  "tvdb.searchPrompt": "Yukarıya bir başlık girerek üst veride arayın.",
  "tvdb.searchByTvdb": "Üst veride ara",
  "nzb.searchResultsFor": "NZB sonuçları: {{name}}",
  "nzb.audioLanguagePreferred": "Tercih edilen dil",
  "nzb.audioLanguagePreferredRank": "Tercih edilen dil #{{rank}}",
  "nzb.audioLanguageNotPreferred": "Tercih edilen dil yok",
  "nzb.audioLanguageOptionalHits": "+{{count}} isteğe bağlı",
  "nzb.audioLanguageHint": "Bu sürümün ses dili tercihlerine göre sırası",
  "nzb.noResultsYet": "Henüz eşleşen sürüm yok.",
  "nzb.currentFile": "Geçerli dosya",
  "nzb.searchFailed": "Sürüm araması başarısız oldu.",
  "nzb.queue": "Kuyruğa al",
  "nzb.movieAvailabilityWarning": "Otomatik arama bekliyor: {{reason}}",
  "nzb.queueAdditionalFile": "Ek dosya olarak kuyruğa al",
  "nzb.noConsideredResults": "Hiçbir sürüm kalite profilini geçmedi.",
  "nzb.showScoringLog": "Puanlama günlüğünü göster",
  "nzb.hideScoringLog": "Puanlama günlüğünü gizle",
  "nzb.score": "Puan",
  "nzb.recommended": "Önerilen",
  "nzb.size": "Boyut",
  "nzb.scoringLog": "Puanlama günlüğü",
  "nzb.total": "Toplam",
  "media.posterAlt": "Afiş: {{name}}",
  "activity.filterBarLabel": "İndirme etkinliği filtresi",
  "activity.import": "İçe aktar",
  "activity.activity": "Etkinlik",
  "activity.history": "Geçmiş",
  "activity.running.title": "Scryer'da çalışıyor",
  "activity.running.waiting": "Bekleyen dönüştürme: {{count}}",
  "activity.running.showAllFailures": "Tüm hataları göster ({{count}})",
  "activity.running.dismissAll": "Tümünü kapat",
  "activity.running.openRun": "İşler'de görüntüle",
  "activity.jobs.runsInScryer": "Scryer içinde çalışır",
  "activity.jobs.runsOnWorker": "Çalıştığı yer: {{worker}}",
  "activity.jobs.finishesAt": "Tahmini bitiş: {{value}}",
  "activity.jobs.pause": "Duraklat",
  "activity.jobs.resume": "Sürdür",
  "activity.jobs.cancel": "İptal et",
  "activity.jobs.controlFailed": "İş değiştirilemedi.",
  "activity.jobs.retryFailed": "İş yeniden denenemedi.",
  "activity.jobs.services.title": "Arka plan hizmetleri",
  "activity.jobs.services.wantedWalk": "Arananlar turu",
  "activity.jobs.services.titleHydration": "Yapım üst verisi",
  "activity.jobs.services.posterOverlays": "Afiş kaplamaları",
  "activity.jobs.services.mediaServerPlayback": "Medya sunucusu eşleştirme",
  "activity.jobs.services.downloadQueue": "İndirme kuyruğu",
  "activity.jobs.services.weaverBridge": "Weaver köprüsü",
  "activity.jobs.services.jobScheduler": "İş zamanlayıcı",
  "activity.jobs.services.libraryRefresh": "Kitaplık yenileme",
  "activity.jobs.services.artworkSchedule": "Görsel kodlama",
  "activity.jobs.services.fullHashBackfill": "Tam sağlama doldurma",
  "activity.jobs.services.subtitleSchedule": "Altyazı arama",
  "activity.jobs.services.autoBackupSchedule": "Otomatik yedekleme",
  "activity.jobs.services.customJobSchedule": "Zamanlanmış betikler",
  "activity.jobs.services.manualImports": "Elle içe aktarmalar",
  "activity.jobs.services.downloadDeletes": "İndirme kaldırmaları",
  "activity.jobs.services.notifications": "Bildirimler",
  "activity.jobs.services.navigationBadges": "Gezinme rozetleri",
  "activity.jobs.services.storageCapacity": "Depolama alanı",
  "activity.jobs.services.lifecyclePlaybackWatch":
    "Yaşam döngüsü oynatma izleme",
  "activity.jobs.services.runtimeHealth": "Çalışma sağlığı",
  "activity.jobs.services.imageCache": "Görsel önbelleği",
  "activity.jobs.services.state.idle": "Boşta",
  "activity.jobs.services.state.working": "Çalışıyor",
  "activity.jobs.services.state.waiting": "Bekliyor",
  "activity.jobs.services.state.failing": "Hata veriyor",
  "activity.jobs.services.lastActivity": "Son etkinlik: {{value}}",
  "activity.jobs.services.nextWake": "Sonraki uyanma: {{value}}",
  "activity.jobs.services.noActivity": "Scryer başladığından beri etkinlik yok",
  "activity.jobs.progress.items": "{{done}} / {{total}} öğe",
  "activity.jobs.progress.files": "{{done}} / {{total}} dosya",
  "activity.jobs.progress.titles": "{{done}} / {{total}} yapım",
  "activity.jobs.progress.bytes": "{{done}} / {{total}}",
  "activity.jobs.progress.frames": "{{done}} / {{total}} kare",
  "activity.jobs.progress.seconds": "{{done}} / {{total}} kodlandı",
  "activity.jobs.progressDone.items": "{{done}} öğe",
  "activity.jobs.progressDone.files": "{{done}} dosya",
  "activity.jobs.progressDone.titles": "{{done}} yapım",
  "activity.jobs.progressDone.bytes": "{{done}}",
  "activity.jobs.progressDone.frames": "{{done}} kare",
  "activity.jobs.progressDone.seconds": "{{done}} kodlandı",
  "activity.jobs.refusal.notActive": "Bu iş zaten bitti.",
  "activity.jobs.refusal.notCancellable": "Bu iş iptal edilemez.",
  "activity.jobs.refusal.notPausable": "Bu iş duraklatılamaz.",
  "activity.jobs.refusal.notPaused": "Bu iş duraklatılmış değil.",
  "activity.jobs.refusal.cancelRequested": "Bu iş zaten iptal ediliyor.",
  "activity.jobs.refusal.controlDenied":
    "Bu işi yalnızca başlatan kişi veya bir yönetici değiştirebilir.",
  "activity.jobs.refusal.sharedCancelDenied":
    "Bu iş her kullanıcı için çalışır, bu yüzden yalnızca bir yönetici iptal edebilir.",
  "activity.jobs.outcome.cancelled": "İptal edildi",
  "activity.jobs.outcome.abandoned": "Sonuç bildirmeden durdu",
  "activity.jobs.imagePhase.waitingForScans": "Kitaplık taramaları bekleniyor",
  "activity.jobs.imagePhase.encoding": "Görseller kodlanıyor",
  "activity.jobs.imagePhase.refreshingUrls": "Görsel bağlantıları yenileniyor",
  "activity.jobs.imagePhase.clearingCache": "Görsel önbelleği temizleniyor",
  "activity.jobs.imagePhase.rendering": "Afişler oluşturuluyor",
  "activity.jobs.imageOutcome.outsideWindow":
    "Gece penceresi kapandığında durdu; kalanı sonraki pencereyi bekliyor",
  "activity.jobs.imageOutcome.imagesFailed":
    "Bazı görseller başarısız oldu; sonraki bir çalıştırmada yeniden denenecekler",
  "activity.jobs.imageOutcome.collectionSyncFailed":
    "Afişler güncellendi, ancak koleksiyonların medya sunucularıyla eşitlenmesi başarısız oldu",
  "activity.jobs.queuePosition": "Sırada #{{position}} · {{reason}}",
  "transcoding.job.reason.passFailed": "Kodlama sürekli başarısız oldu.",
  "transcoding.job.reason.passEnd.ffmpegFailed":
    "Kodlama sürekli başarısız oldu: ffmpeg bir hatayla durdu.",
  "transcoding.job.reason.passEnd.stalled":
    "Kodlama sürekli başarısız oldu: ffmpeg çok uzun süre ilerleme kaydetmedi.",
  "transcoding.job.reason.passEnd.uploadFailed":
    "Kodlama sürekli başarısız oldu: çalışan çıktısını Scryer'a gönderemedi.",
  "transcoding.job.reason.passEnd.workerError":
    "Kodlama sürekli başarısız oldu: çalışan ffmpeg'i başlatamadı veya izleyemedi.",
  "transcoding.job.reason.passEnd.sourceFailed":
    "Kodlama sürekli başarısız oldu: kodlama sırasında kaynak okunamadı.",
  "transcoding.job.reason.passEnd.scratchLow":
    "Kodlama sürekli başarısız oldu: çalışanın geçici alanı azaldı.",
  "transcoding.job.reason.passEnd.workerPanicked":
    "Kodlama sürekli başarısız oldu: çalışanın kendisi çalıştırırken başarısız oldu.",
  "transcoding.job.reason.passEnd.sshRunStalled":
    "Kodlama sürekli başarısız oldu: ana makinedeki ffmpeg çok uzun süre ilerleme kaydetmedi.",
  "transcoding.job.reason.passEnd.sshRunScratchFull":
    "Kodlama sürekli başarısız oldu: Scryer'ın dönüştürme geçici klasöründe yer kalmadı.",
  "transcoding.job.reason.passRefused":
    "Çalışan kodlamayı çalıştırmayı reddetti.",
  "transcoding.job.reason.workerRefused": "Çalışan işi almadı.",
  "transcoding.job.reason.sourceSizeOutOfRange":
    "Kaynak dosya bir çalışanın kabul ettiğinden daha büyük veya küçük.",
  "transcoding.job.reason.sourceUnreadable": "Kaynak dosya okunamadı.",
  "transcoding.job.reason.sourceChanged":
    "Kaynak dosyanın boyutu iş kuyruğa eklendikten sonra değişti.",
  "transcoding.job.reason.sourceMoved":
    "Kaynak dosya iş kuyruğa eklendikten sonra değiştirildi, taşındı veya silindi.",
  "transcoding.job.reason.assemblyUnavailable":
    "Tüm parçalar geldi, ancak bu Scryer onları henüz tek bir dosyada birleştiremiyor.",
  "transcoding.job.reason.assemblyFailed":
    "Parçalar tek bir dosyada birleştirilemedi.",
  "transcoding.job.reason.scratchUnavailable":
    "Scryer'ın dönüştürme geçici klasörü kullanılamadı.",
  "transcoding.job.reason.waitingForScratchSpace":
    "Scryer'ın dönüştürme geçici klasöründe boş alan bekleniyor.",
  "transcoding.job.reason.passEnd.stopTimedOut":
    "Kodlama sürekli başarısız oldu: ffmpeg durması istendiğinde durmadı. Çalışan, o bitene kadar başka bir kodlama almaz.",
  "transcoding.job.reason.sourceInterlaced":
    "Kaynak video geçmeli taramalı ve dönüştürme henüz taramasızlaştırma yapmıyor, bu yüzden iş başlatılmadı.",
  "transcoding.job.reason.sourceInterlacedOrder":
    "Kaynak video geçmeli taramalı ({{order}}) ve dönüştürme henüz taramasızlaştırma yapmıyor, bu yüzden iş başlatılmadı.",
  "transcoding.job.reason.sourceInterlacedCounted":
    "Kaynak video geçmeli taramalı: okunan {{pictures}} resmin {{interlaced}} tanesi geçmeli. Dönüştürme henüz taramasızlaştırma yapmıyor, bu yüzden iş başlatılmadı.",
  "transcoding.job.reason.sourceScanUnknown":
    "Analiz kaynak videonun resimlerini okumadı, bu yüzden geçmeli olup olmadıklarını söyleyemiyor. Dosyayı yeniden analiz etmek bunu netleştirir.",
  "transcoding.job.reason.sourceScanUnknownCodec":
    "Analiz kaynağın {{codec}} videosunun resimlerini okumadı, bu yüzden geçmeli olup olmadıklarını söyleyemiyor. Dosyayı yeniden analiz etmek bunu netleştirir.",
  "transcoding.job.fieldOrder.topFirst": "önce üst alan",
  "transcoding.job.fieldOrder.bottomFirst": "önce alt alan",
  "transcoding.job.reason.waitingForScratchSpaceBytes":
    "Scryer'ın dönüştürme geçici klasöründe boş alan bekleniyor: {{available}} boş, {{required}} gerekli.",
  "transcoding.job.reason.notFound": "Dönüştürme işi artık yok.",
  "transcoding.job.reason.mediaFileNotFound": "Medya dosyası artık yok.",
  "transcoding.job.reason.profileNotFound": "Dönüştürme profili artık yok.",
  "transcoding.job.reason.alreadyQueued":
    "Bu dosyanın henüz bitmemiş bir dönüştürmesi var.",
  "transcoding.job.reason.queueFull":
    "Dönüştürme kuyruğu dolu. Kuyruktaki işlerin bitmesini bekleyin.",
  "transcoding.job.reason.queueFullMax":
    "Dönüştürme kuyruğu dolu: en fazla {{max}} bitmemiş iş alır.",
  "transcoding.job.reason.executorUnavailable":
    "Henüz hiçbir dönüştürme çalışanı veya ana bilgisayarı bu profili çalıştıramaz.",
  "transcoding.job.reason.sourceNotAnalyzed":
    "Dosya henüz analiz edilmedi, bu yüzden akışları bilinmiyor. Önce analiz edin.",
  "transcoding.job.reason.sourceFormatUnsupported":
    "Dönüştürme bu dosyanın kapsayıcısını okuyamaz.",
  "transcoding.job.reason.nothingToChange":
    "Profil videoyu ve tüm ses parçalarını kopyalıyor ve dosya zaten Matroska, bu yüzden dönüştürme hiçbir şeyi değiştirmez.",
  "transcoding.job.reason.attachmentsWithoutSideTrack":
    "Dosyada ekler var ve dönüştürmenin bunları bu kapsayıcıdan taşıma yolu yok.",
  "transcoding.job.reason.settingUnsupported":
    "Profil, dönüştürmenin henüz uygulayamadığı bir ayar istiyor.",
  "transcoding.job.reason.settingUnsupportedNamed":
    "Profil, dönüştürmenin henüz uygulayamadığı bir ayar istiyor: {{setting}}.",
  "transcoding.job.reason.stateConflict":
    "Dönüştürme işi buna izin vermeyen bir durumda.",
  "transcoding.job.reason.scratchPathOutside":
    "Kayıtlı bir geçici yol Scryer'ın dönüştürme geçici klasörünün dışında, bu yüzden silinmedi.",
  "transcoding.job.reason.retryUnsupportedSubject":
    "Bir disk içe aktarmasının kopyasını burası değil, kendi içe aktarması yeniden kuyruğa alır.",
  "transcoding.job.reason.destinationTakenAt":
    "Dönüştürülen dosyanın gideceği {{destination}} konumunda zaten başka bir dosya var. Hiçbir şeyin üzerine yazılmadı.",
  "transcoding.job.reason.waitingForFfmpegFix":
    "Bir çalışan bu işi çalıştırabilir, ancak ffmpeg'i işin gerektirdiği sürümden eski. Çalışandaki ffmpeg'i güncelleyin.",
  "transcoding.job.reason.placementWaitingForSpace":
    "Dönüştürülen dosya doğrulandı ve saklanıyor, ancak kitaplığın biriminde henüz ona yer yok.",
  "transcoding.job.reason.placementWaitingForSpaceBytes":
    "Dönüştürülen dosya doğrulandı ve saklanıyor, ancak kitaplığın biriminde {{available}} boş alan var ve dosyanın {{required}} alana ihtiyacı var.",
  "transcoding.job.reason.placementWaitingForSpaceNeeds":
    "Dönüştürülen dosya doğrulandı ve saklanıyor, ancak kitaplığın biriminde gereken {{required}} alan henüz yok.",
  "transcoding.job.reason.placementWaiting":
    "Dönüştürülen dosya doğrulandı ve saklanıyor, ancak henüz kitaplığa yerleştirilemedi. Özgün dosya değişmedi.",
  "transcoding.job.reason.placementRetryAt":
    "Scryer en geç {{time}} itibarıyla yeniden dener.",
  "transcoding.job.reason.placementAttempts":
    "Şu ana kadarki denemeler: {{attempts}}.",
  "transcoding.job.reason.pausedByOperator":
    "Bir yönetici tarafından duraklatıldı.",
  "transcoding.job.reason.pausedBySchedule":
    "Dönüştürme zamanlamasının dışında duraklatıldı.",
  "transcoding.job.reason.pausedByPauseSwitch":
    "Dönüştürme duraklatıldığı için duraklatıldı.",
  "transcoding.job.reason.waitingForSchedule":
    "Dönüştürme zamanlamasının izin vermesi bekleniyor.",
  "transcoding.job.reason.waitingForPauseSwitch":
    "Dönüştürmenin sürdürülmesi bekleniyor.",
  "transcoding.job.reason.waitingForWorker":
    "Bir çalışanın bağlanması bekleniyor.",
  "transcoding.job.reason.waitingForFreeWorker":
    "Bir çalışanın boşalması bekleniyor.",
  "transcoding.job.reason.waitingForCapableWorker":
    "Profilin kodlayıcısına sahip bir çalışan bekleniyor.",
  "transcoding.job.reason.waitingForTenBitEncoder":
    "Kodlayıcısı 10 bit video yazan bir çalışan bekleniyor.",
  "transcoding.job.reason.waitingForDolbyVisionEncoder":
    "ffmpeg'i profilin kodlayıcısıyla Dolby Vision yazan bir çalışan bekleniyor.",
  "transcoding.job.reason.waitingForNewerWorker":
    "Bu işi çalıştıracak kadar yeni bir çalışan bekleniyor.",
  "transcoding.job.reason.attachmentsLost":
    "Kodlanan dosyada kaynakta bulunan ekler eksik.",
  "transcoding.job.reason.guardBitDepth":
    "Kodlayıcı bu kaynak için profilin bit derinliğini yazamıyor.",
  "transcoding.job.reason.guardFilter":
    "Çalışanın ffmpeg'inde kodlamanın gerektirdiği bir filtre yok.",
  "transcoding.job.reason.guardSubtitle":
    "Çalışanın ffmpeg'i kodlamanın gerektirdiği bir altyazı parçasını dönüştüremiyor.",
  "transcoding.job.reason.waitingInQueue": "Önceki işler bekleniyor.",
  "transcoding.job.reason.waitingForWorkerReturn":
    "Çalışanının yeniden bağlanması bekleniyor.",
  "transcoding.job.reason.waitingAfterSshHostRun":
    "Yeniden çalışmak için bekliyor. {{reason}}",
  "transcoding.job.reason.sshHostRunNotHeld":
    "Yeniden çalışmak için bekliyor: bir SSH ana makinesindeki son çalıştırması başlayamadı veya ana makineyle bağlantıyı kaybetti.",
  "transcoding.job.reason.waitingForSourceForward":
    "Kaynağını okuyabilen bir ana makine bekleniyor. Yönlendirme açamayan SSH ana makineleri yalnızca kaynağı kendilerinde eşlenmiş işleri çalıştırır.",
  "transcoding.job.reason.notWorthEncoding":
    "Dönüştürülen dosya özgün dosyadan küçük değil, bu yüzden kitaplığa eklenmedi.",
  "transcoding.job.reason.outputRejected":
    "Dönüştürülen dosya doğrulamayı geçemedi, bu yüzden kitaplığa eklenmedi.",
  "transcoding.job.reason.outputTrackMismatch":
    "Tamamlanan dosya kaynağa karşı bir denetimi geçemedi, bu yüzden kitaplığa eklenmedi. Özgün dosya korundu.",
  "transcoding.job.outputCheck.tracks":
    "Tamamlanan dosyada {{output}} parça var, ancak kaynakta {{source}} parça var.",
  "transcoding.job.outputCheck.start":
    "Kaynak akışı {{stream}}, tamamlanan dosyada {{output}} ms'de, kaynakta ise {{source}} ms'de başlıyor.",
  "transcoding.job.outputCheck.end":
    "Kaynak akışı {{stream}}, tamamlanan dosyada {{output}} ms'de, kaynakta ise {{source}} ms'de bitiyor.",
  "transcoding.job.outputCheck.packets":
    "Kaynak akışı {{stream}} videosunun tamamlanan dosyada hiç karesi yok.",
  "transcoding.job.outputCheck.segments":
    "Kodlanan video kesimi {{source}}, {{output}} kesimi birleştiren tamamlanan dosyada yok.",
  "transcoding.job.outputCheck.content":
    "Kaynak akışı {{stream}} kopyalandı, ancak kaynaktaki {{source}} ms'den itibaren paketleri tamamlanan dosyadaki {{output}} ms'deki paketlerden farklı.",
  "transcoding.job.outputCheck.contentMissing":
    "Kaynak akışı {{stream}} kopyalandı, ancak kaynaktaki {{source}} ms'den itibaren paketleri tamamlanan dosyada yok.",
  "transcoding.job.outputCheck.turn":
    "Kaynağın görüntüsü {{source}}° döndürülmüş, ancak tamamlanan dosyanın videosu {{output}}° döndürülmüş.",
  "transcoding.job.outputCheck.turnLost":
    "Kaynağın görüntüsü {{source}}° döndürülmüş, ancak tamamlanan dosyanın videosu bu dönüşü kaybetti.",
  "transcoding.job.reason.placementFailed":
    "Dönüştürülen dosya kitaplığa yerleştirilemedi. Özgün dosya olduğu gibi bırakıldı.",
  "transcoding.job.reason.destinationTaken":
    "Dönüştürülen dosyanın gideceği yerde zaten başka bir dosya var. Hiçbir şeyin üzerine yazılmadı.",
  "transcoding.job.reason.originalNotChosen":
    "Kalite profilinde özgün dosya için tutma veya silme seçimi yok, bu yüzden özgün dosya olduğu gibi bırakıldı.",
  "transcoding.job.reason.episodeUnlinked":
    "Dosya artık hiçbir bölüme bağlı değil, bu yüzden dönüştürülen dosya yerleştirilmedi ve özgün dosya olduğu gibi bırakıldı.",
  "transcoding.job.reason.diedWithScryer":
    "Scryer bu dönüştürmeyi kendisi çalıştırırken durdu, bu yüzden dönüştürme yeniden başlatılmadı.",
  "transcoding.job.reason.waitingAfterLostRun":
    "Son çalıştırması ana bilgisayar veya bağlantı yüzünden kaybedildi, bu yüzden sonraki çalıştırma bir süre bekler.",
  "transcoding.job.reason.waitingAfterLostRunCounted":
    "Son çalıştırması ana bilgisayar veya bağlantı yüzünden kaybedildi (art arda {{count}}), bu yüzden sonraki çalıştırma bir süre bekler.",
  "transcoding.job.reason.runsKeptBeingLost":
    "Çalıştırmaları yeni parça bitirmeden ana bilgisayar veya bağlantı yüzünden kaybedilmeye devam etti, bu yüzden dönüştürme durdu.",
  "transcoding.job.reason.runsKeptBeingLostCounted":
    "Çalıştırmaları yeni parça bitirmeden ana bilgisayar veya bağlantı yüzünden art arda {{count}} kez kaybedildi, bu yüzden dönüştürme durdu.",
  "transcoding.job.reason.workerAwayTooLong":
    "Çalışanı Scryer'ın beklediğinden uzun süre uzakta kaldı, bu yüzden dönüştürme başka bir çalışan için kuyruğa döndü.",
  "transcoding.job.reason.workerAwayTooLongFor":
    "Çalışanı {{minutes}} dakikadan uzun süre uzakta kaldı, bu yüzden dönüştürme başka bir çalışan için kuyruğa döndü.",
  "transcoding.job.reason.diedWithScryerCounted":
    "Scryer kendi çalıştırdığı bu adım ({{phase}}) sırasında {{count}} kez durdu, bu yüzden dönüştürme yeniden başlatılmadı.",
  "transcoding.job.reason.runPanicked":
    "Dönüştürme Scryer'daki bir iç hata nedeniyle durdu.",
  "transcoding.job.reason.ffmpegCrashed":
    "ffmpeg kodlama sırasında çöktü, bu yüzden dönüştürme yeniden denenmedi. Özgün dosya olduğu gibi bırakıldı.",
  "transcoding.job.reason.discSeamCheckFailed":
    "Diskteki filmin iki kısmı düzgün birleşmedi, bu yüzden film dosyası oluşturulmadı. Disk olduğu gibi bırakıldı.",
  "transcoding.job.reason.discTrackMismatch":
    "Diskteki filmin bir kısmı diğerleriyle aynı parçalara sahip değil, bu yüzden film dosyası oluşturulmadı. Disk olduğu gibi bırakıldı.",
  "transcoding.job.reason.discSourceChanged":
    "Diskin video dosyaları iş kuyruğa alındıktan sonra değişti, bu yüzden film dosyası oluşturulmadı. İçe aktarma inceleme için bekletiliyor.",
  "transcoding.job.reason.discAppendFailed":
    "Diskteki filmin bir kısmı film dosyasına eklenemedi. Disk olduğu gibi bırakıldı.",
  "transcoding.job.reason.discDolbyVisionNotCarried":
    "Diskteki filmde film dosyasına aktarılamayan Dolby Vision var: katmanları birleştirilemedi ya da dönüştürme profili yalnızca sesi dönüştürüyor. Film dosyası oluşturulmadı. Disk olduğu gibi bırakıldı.",
  "transcoding.job.reason.dolbyVisionSourceUnsupported":
    "Bu dosyanın Dolby Vision'ı bu kodlamaya aktarılamaz. HEVC'deki Dolby Vision profil 7 ve 8, AV1'e veya HEVC'ye aktarılabilir; profil 5 yalnızca HEVC'ye aktarılabilir. HDR'yi koruyup Dolby Vision'ı bırakan bir dönüştürme profili seçin.",
  "transcoding.job.reason.dolbyVisionSettingUnsupported":
    "Bu dosyada yalnızca 10 bit yazılım kodlamasının (AV1 için SVT-AV1 veya libaom, HEVC için x265) taşıyabildiği Dolby Vision var ve dönüştürme profilinin ayarları bunu dışarıda bırakıyor.",
  "transcoding.job.reason.dolbyVisionLost":
    "Dönüştürme kaynağın Dolby Vision'ını kaybetti, bu yüzden kitaplığa eklenmedi.",
  "transcoding.job.reason.dolbyVisionNeedsMasteringDisplay":
    "x265 bu dosyanın Dolby Vision'ını yalnızca HDR10 mastering ekranı bilgisiyle yazar ve kaynakta bu bilgi yok. Özgün dosya korundu. Bu başlık için HDR'yi koruyup Dolby Vision'ı bırakan ya da AV1 kodlayan bir dönüştürme profili seçin.",
  "transcoding.job.reason.guardDolbyVision":
    "Kodlayıcı Dolby Vision yazamaz: bunu yalnızca SVT-AV1, libaom ve x265 10 bitte yazar.",
  "transcoding.job.phase.encoding": "Kodlanıyor",
  "transcoding.job.phase.assembling": "Parçalar birleştiriliyor",
  "transcoding.job.phase.placing": "Doğrulanıyor ve yerleştiriliyor",
  "transcoding.job.phase.appending": "Disk kısımları ekleniyor",
  "transcoding.job.source.mapped":
    "Kaynağı çalışanın ana makinesinde eşlenmiş depolamadan okur.",
  "transcoding.job.source.link": "Kaynağı bağlantı üzerinden okur.",
  "transcoding.job.source.linkFallback":
    "Kaynağı bağlantı üzerinden okur: {{reason}}",
  "transcoding.job.sourceFallback.invalid": "eşlenen yol kullanılamıyor",
  "transcoding.job.sourceFallback.inScratch":
    "eşlenen yol çalışanın geçici klasörünün içinde",
  "transcoding.job.sourceFallback.notFound": "eşlenen dosya bulunamadı",
  "transcoding.job.sourceFallback.notAFile": "eşlenen yol bir dosya değil",
  "transcoding.job.sourceFallback.permissionDenied":
    "çalışanın eşlenen dosyayı okuma izni yok",
  "transcoding.job.sourceFallback.sizeDiffers":
    "eşlenen dosyanın boyutu farklı",
  "transcoding.job.sourceFallback.sampleDiffers":
    "eşlenen dosyanın içeriği farklı",
  "transcoding.job.sourceFallback.ioError": "eşlenen dosya okunamadı",
  "transcoding.job.sourceFallback.timedOut":
    "eşlenen dosyanın okunması çok uzun sürdü",
  "transcoding.job.sourceFallback.readFailed":
    "eşlenen dosyanın okunması bir geçiş sırasında durdu",
  "transcoding.job.sourceFallback.failedEarlier":
    "eşlenen dosya önceki bir geçişte başarısız oldu",
  "transcoding.job.sourceFallback.sourceUnreadable":
    "Scryer kaynağı doğrulamak için okuyamadı",
  "transcoding.job.sourceFallback.proofMalformed":
    "kaynağın kayıtlı içerik kanıtı bozuk",
  "activity.importFilter.pending": "Bekleyen",
  "activity.importFilter.blocked": "Engellenen",
  "activity.importFilter.failed": "Başarısız",
  "activity.activityFilter.downloading": "İndiriliyor",
  "activity.activityFilter.queued": "Kuyrukta",
  "activity.activityFilter.paused": "Duraklatıldı",
  "activity.activityFilter.postProcessing": "Son işlem",
  "activity.activityFilter.seeding": "Gönderiliyor",
  "activity.activityFilter.warning": "Uyarı",
  "activity.historyFilter.all": "Tümü",
  "activity.scryerSubmitted": "Scryer gönderdi",
  "activity.selectAllImportItems": "Tüm içe aktarma öğelerini seç",
  "activity.selectImportItem": "İçe aktarma öğesini seç",
  "activity.selectedImportCount": "{{count}} seçili",
  "activity.importEmpty": "İçe aktarma öğesi yok.",
  "activity.activityEmpty": "Etkin indirme yok.",
  "activity.queueStale":
    "Kuyruk verisi eski; son başarılı yenileme gösteriliyor.",
  "queue.title": "Yapım",
  "queue.client": "İstemci",
  "queue.status": "Durum",
  "queue.source": "Kaynak",
  "queue.progress": "İlerleme",
  "queue.size": "Boyut",
  "queue.state.queued": "Kuyrukta",
  "queue.state.downloading": "İndiriliyor",
  "queue.state.verifying": "Doğrulanıyor",
  "queue.state.repairing": "Onarılıyor",
  "queue.state.extracting": "Çıkarılıyor",
  "queue.state.postProcessing": "Son işlem",
  "queue.state.paused": "Duraklatıldı",
  "queue.state.completed": "Tamamlandı",
  "queue.state.importedSeeding": "İçe aktarıldı · Gönderiliyor",
  "queue.state.importing": "İçe aktarılıyor",
  "queue.state.importPending": "İçe aktarma bekliyor",
  "queue.state.waitingForDiskSpace": "Disk alanı bekleniyor",
  "activity.refreshTimedOut": "Yenileme zaman aşımına uğradı",
  "activity.refreshBehind":
    "Kuyruk yenilemesi en son güncellemeye ulaşmadı. Yeniden deneyin.",
  "activity.retry": "Yeniden dene",
  "activity.loadMore": "Daha fazla yükle",
  "activity.staleData":
    "Son başarılı sonuç gösteriliyor. Yenileme başarısız oldu.",
  "activity.countUnknown":
    "İlgi bekleyen içe aktarma sayısı henüz kullanılamıyor",
  "activity.runningJobs": "Uzun süren işler: {{count}}",
  "activity.countStale": "İlgi bekleyen içe aktarma sayısı güncel olmayabilir",
  "queue.state.importBlocked": "İçe aktarma engellendi",
  "queue.state.warning": "Uyarı",
  "queue.state.failed": "Başarısız",
  "queue.state.ignored": "Yok sayıldı",
  "queue.state.unknown": "Bilinmiyor",
  "queue.retryImportNow": "İçe aktarmayı şimdi yeniden dene",
  "queue.retryImportNowSuccess": "İçe aktarma kısa süre içinde çalışacak.",
  "queue.retryImportNowFailed": "İçe aktarma yeniden denenemedi.",
  "queue.manualImport": "Elle içe aktarma",
  "queue.manualImporting": "Kuyruğa alınıyor…",
  "queue.transfer.copying": "Kopyalanıyor",
  "queue.transfer.extracting": "Çıkarılıyor",
  "queue.transfer.finalizing": "Tamamlanıyor",
  "queue.manualImportQueued": "Elle içe aktarma kuyruğa alındı.",
  "queue.manualImportFailed": "Elle içe aktarma başarısız oldu.",
  "queue.manualImportMultipleEpisodes": "Bu dosyada birden fazla bölüm var",
  "queue.manualImportMultipleEpisodesLabel":
    "Bu dosyaya birden fazla bölüm ata",
  "queue.manualImportApplySuggestions": "Önerileri tümüne uygula",
  "queue.manualImportVerdict.UPGRADE": "Yükseltme",
  "queue.manualImportVerdict.EQUAL": "Aynı kalite",
  "queue.manualImportVerdict.DOWNGRADE": "Düşürme",
  "queue.manualImportVerdict.NO_CURRENT_FILE": "Yeni dosya",
  "queue.manualImportVerdictEstimated": "tahmini",
  "queue.manualImportApplySuggestionsSelected": "Önerileri seçililere uygula",
  "queue.manualImportSelectAll": "Tümünü seç",
  "queue.manualImportSelectNone": "Hiçbirini seçme",
  "queue.manualImportSelectInvert": "Seçimi tersine çevir",
  "queue.manualImportSelectMatching": "Eşleşenleri seç",
  "queue.manualImportSelectMatchingLabel": "Dosya adı şunu içerir…",
  "queue.manualImportSelectedCount": "{{count}} seçili",
  "queue.manualImportSkipSelected": "Seçilileri atla",
  "queue.manualImportAssignSelected": "Seçililere hedef ata…",
  "queue.removeFailed": "Başarısız olanları kaldır",
  "queue.manualImportTooltip":
    "Elle içe aktarma, ilgi gerektiren kuyruk öğeleri için kullanılabilir.",
  "queue.releaseTitle": "Sürüm",
  "queue.blockReason": "Engelleme nedeni",
  "queue.blockReasonFallbackUnassigned":
    "Otomatik içe aktarma bir kitaplık yapımı belirleyemedi. Devam etmek için bir yapım atayın.",
  "queue.blockReasonFallbackEpisodic":
    "Otomatik içe aktarma benzersiz bir sezon ve bölüm eşlemesi belirleyemedi. Elle içe aktarmayı açıp doğru sezonu ve bölümü atayın.",
  "queue.blockReasonFallbackReview":
    "Otomatik içe aktarmanın yönetici tarafından incelenmesi gerekiyor. Devam etmek için Elle içe aktarmayı açıp dosya eşlemesini onaylayın.",
  "queue.seeding.stateSeeding": "Gönderiliyor",
  "queue.seeding.stateGoalMet": "Gönderim hedefi karşılandı",
  "queue.seeding.stateHeldPrivate": "Gönderiliyor · özel",
  "queue.seeding.stateNeverRemove": "Süresiz gönderiliyor",
  "queue.seeding.ratio": "Oran {{value}}",
  "queue.seeding.seedTime": "Gönderim süresi: {{value}}",
  "queue.seeding.private": "Özel izleyici",
  "queue.seeding.privateTooltip":
    "Özel izleyici. Bir gönderim profili hedefi karşılanmadıkça Scryer bu torrenti istemciden kendiliğinden hiçbir zaman kaldırmaz.",
  "queue.errorCode": "Hata kodu",
  "queue.showDetails": "Ayrıntıları göster",
  "queue.hideDetails": "Ayrıntıları gizle",
  "queue.assignTitle": "Yapım ata",
  "queue.reassignTitle": "Yapımı değiştir",
  "queue.assignTitleTitle": "İndirmeye yapım ata",
  "queue.assignTitleDescription":
    "Bu engellenen indirmenin ait olduğu kitaplık yapımını seçin. Scryer atamadan sonra içe aktarmayı yeniden denetleyecek.",
  "queue.assignTitlePlaceholder": "Yapım ara...",
  "queue.assignTitleResults": "Eşleşen yapımlar",
  "queue.assignTitleEmpty": "Eşleşen yapım bulunamadı.",
  "queue.assignTitleSearchHint": "Aramak için bir yapım adı yazın…",
  "queue.assignTitleQueued":
    "Yapım atandı. İçe aktarma yeniden değerlendirilecek.",
  "queue.assignTitleFailed": "Yapım atanamadı.",
  "queue.assignTitleBeforeImport":
    "Elle içe aktarmaya başlamadan önce bir yapım atayın.",
  "queue.ignore": "Yok say",
  "queue.dismissImportWarning": "Uyarıyı kapat, gönderime devam et",
  "queue.resumeImportTracking": "İçe aktarma izlemesini sürdür",
  "queue.state.importDismissed": "İçe aktarma uyarısı kapatıldı",
  "activity.importFilter.dismissed": "Kapatılan uyarılar",
  "queue.importTrackingFailed": "İçe aktarma izlemesi değiştirilemedi.",
  "queue.importDismissedSuccess":
    "Uyarı kapatıldı. İndirme istemcisi girdisi, gönderim ve dosyalar değiştirilmeden bırakıldı. İzlemeyi sürdürmek için onu Kapatılan uyarılar altında bulun.",
  "queue.importTrackingResumed":
    "İçe aktarma izlemesi sürdürüldü. Normal içe aktarma denetimleri yine uygulanır.",
  "error.reason.INTEGRATION_IMPORT_TRACKING_STATE_NOT_ELIGIBLE":
    "Yalnızca engellenmiş bir içe aktarma kapatılabilir ve yalnızca kapatılmış bir içe aktarma sürdürülebilir. Kuyruğu yenileyip yeniden deneyin.",
  "error.reason.INTEGRATION_DOWNLOAD_NOT_GRABBED":
    "Bu indirmenin doğrulanmış bir Scryer alma geçmişi yok. Engellenenler listesine eklenmedi veya silinmedi ve yerine geçecek bir arama istenmedi.",
  "error.reason.INTEGRATION_IMPORT_TRACKING_DOWNLOAD_CHANGED":
    "Bu istemci öğesi artık farklı bir indirmeye ait. Kuyruğu yenileyip yeniden deneyin.",
  "error.reason.INTEGRATION_IMPORT_TRACKING_ALREADY_RESOLVED":
    "Bu indirme zaten içe aktarıldı, başarısız oldu veya yok sayıldı, bu yüzden uyarısı artık değişemez.",
  "queue.ignoreSuccess": "İndirme yok sayıldı.",
  "queue.ignoreFailed": "İndirme yok sayılamadı.",
  "queue.releaseHeldSources": "Tutulan kaynakları serbest bırak",
  "queue.releaseHeldSourcesConfirmTitle":
    "Tutulan kaynaklar serbest bırakılsın mı?",
  "queue.releaseHeldSourcesConfirmDescription":
    "“{{download}}” (istemci: {{client}}) içe aktarmayı bitirdi, ancak kaynakları hâlâ tutuluyor. Serbest bırakmak, bu indirmenin her içe aktarmasındaki tutmayı kaldırır. Geçici çıkarma klasörleri yalnızca içlerindeki her video içe aktarıldıysa ve onları başka hiçbir şey kullanmıyorsa kaldırılır.",
  "queue.releaseHeldSourcesClientRemoves":
    "“{{client}}” tamamlanan indirmeleri kaldıracak şekilde ayarlı. Scryer içe aktarmayı onayladığında bu indirme ve dosyaları indirme istemcisinden kaldırılacak.",
  "queue.releaseHeldSourcesClientKeeps":
    "“{{client}}” tamamlanan indirmeleri tutacak şekilde ayarlı, bu yüzden bu indirme indirme istemcisinde kalır.",
  "queue.releaseHeldSourcesSuccess": "Tutulan kaynaklar serbest bırakıldı.",
  "queue.releaseHeldSourcesFailed": "Tutulan kaynaklar serbest bırakılamadı.",
  "queue.releaseHeldSourcesReasonSubtitlesPending":
    "Kaynaklar hâlâ ilgi bekleyen altyazılar için tutuluyor. Serbest bırakmak onları beklemeyi bırakır ve uyarıyı temizler.",
  "queue.releaseHeldSourcesReasonSourceCleanupIncomplete":
    "Kaynaklar, bu içe aktarmanın yerini aldığı dosyaların kaldırılması bitmediği için tutuluyor.",
  "queue.releaseHeldSourcesReasonArchiveExtractionFailed":
    "Bu indirme için arşiv çıkarma başarısız oldu ve çıkarılmamış arşivleri hiç içe aktarılmadı. Serbest bırakmak, indirmeyi içe aktarılmış olarak işaretler ve indirme istemcisinin onu kaldırmasına izin verir; ancak bunu yalnızca içermesi gereken her dosyanın içe aktarıldığı kanıtlanırsa yapar. Hiç içe aktarılmamış her şey onunla birlikte kaldırılır.",
  "queue.releaseHeldSourcesReasonUnknown":
    "Scryer bu kaynakların neden tutulduğuna dair bir kayda sahip değil. Serbest bırakmak, indirmeyi içe aktarılmış olarak işaretler ve indirme istemcisinin onu kaldırmasına izin verir; ancak bunu yalnızca içermesi gereken her dosyanın içe aktarıldığı kanıtlanırsa yapar. İçinde hiç içe aktarılmamış her şey onunla birlikte kaldırılır.",
  "queue.releaseHeldSourcesTitles": "Bu sürümün kapsadıkları: {{titles}}",
  "queue.releaseHeldSourcesClientRemovesAfterSeeding":
    "“{{client}}” tamamlanan indirmeleri gönderim gereksinimleri karşılandığında kaldırır. Scryer içe aktarmayı onayladığında bu indirme ve dosyaları gönderim bittiğinde kaldırılacak.",
  "queue.releaseHeldSourcesClientPolicyUnknown":
    "Scryer, serbest bırakmadan sonra bu indirmeye ne yapılacağını belirleyemedi. İstemci: {{client}}.",
  "queue.releaseHeldSourcesAwaitingImport":
    "Tutulan kaynaklar serbest bırakıldı. İndirme tamamen içe aktarılmadığı için içe aktarmaya geri döndü ve hiçbir şey kaldırılmadı.",
  "queue.releaseHeldSourcesNotSettled":
    "Tutulan kaynaklar serbest bırakıldı, ancak indirme güncellenemedi. Bitirmek için yeniden serbest bırakın.",
  "queue.releaseHeldSourcesUnproven":
    "Tutulan kaynaklar serbest bırakıldı, ancak indirmenin her dosyasının içe aktarıldığını kanıtlayan bir şey yok; bu yüzden içe aktarılmış olarak işaretlenmedi ve hiçbir şey temizlenmedi. Kalanını içe aktarın veya kendiniz kaldırın.",
  "queue.releaseHeldSourcesNotSettledNothingCleaned":
    "Tutulan kaynaklar serbest bırakıldı, ancak indirme sonuçlandırılmadı ve hiçbir şey temizlenmedi.",
  "queue.releaseHeldSourcesWorkspacesPreserved":
    "Bazı geçici çıkarma klasörleri tutuldu: {{reasons}}.",
  "queue.releaseHeldSourcesPreservedNotOwned": "sahiplik doğrulanamadı",
  "queue.releaseHeldSourcesPreservedUnsafe":
    "beklenmeyen veya okunamayan içerik",
  "queue.releaseHeldSourcesPreservedHoldsUnimportedVideo":
    "hiç içe aktarılmamış bir video içeriyor",
  "queue.releaseHeldSourcesPreservedInUse":
    "başka bir içe aktarma için hâlâ gerekli",
  "queue.releaseHeldSourcesPreservedUnverified":
    "içe aktarılan dosyalar doğrulanamadı",
  "queue.releaseHeldSourcesPreservedRemovalFailed": "kaldırma başarısız oldu",
  "queue.releaseHeldSourcesPreservedDownloadNotImported":
    "indirmenin içe aktarıldığı kanıtlanamadı",
  "queue.releaseHeldSourcesPreservedLookupIncomplete":
    "her klasör denetlenemedi",
  "queue.markFailedSearchAgain": "Engelle, verileri sil ve yeniden ara",
  "queue.markFailedOnly": "Engelle ve verileri sil",
  "queue.markFailedSearchSuccess":
    "Engelleme ve veri kaldırma istendi; yeniden edinim etkin.",
  "queue.markFailedOnlySuccess":
    "Engelleme ve veri kaldırma yeniden edinim olmadan istendi.",
  "queue.markFailedFailed": "İndirme başarısız olarak işaretlenemedi.",
  "queue.bulkIgnoreSuccess": "{{count}} indirme yok sayıldı.",
  "queue.bulkIgnorePartial":
    "{{count}} indirme yok sayıldı; {{failed}} başarısız oldu.",
  "queue.bulkIgnoreFailed": "Seçili indirmeler yok sayılamadı.",
  "queue.pause": "Duraklat",
  "queue.pauseSuccess": "İndirme duraklatıldı.",
  "queue.pauseFailed": "İndirme duraklatılamadı.",
  "queue.resume": "Sürdür",
  "queue.resumeSuccess": "İndirme sürdürüldü.",
  "queue.passwordRetryAccepted":
    "Parola güncellendi ve yeniden deneme kabul edildi.",
  "queue.passwordRetryRefused":
    "İndirme istemcisi yeniden denemeyi reddetti. İndirme tutuldu.",
  "queue.passwordRetryUncertain":
    "Yeniden denemenin sonucu belirsiz. İndirme uzlaştırma beklenirken tutuluyor; başka bir yeniden deneme gönderilmedi.",
  "queue.passwordRetryFailed":
    "Parolayla yeniden deneme başlatılamadı. Geçerli durumunu denetlemek için işi yenileyin.",
  "queue.resumeFailed": "İndirme sürdürülemedi.",
  "queue.deleting": "Siliniyor…",
  "queue.deleteQueued": "İndiriciden kaldırma kuyruğa alındı.",
  "queue.deleteFailed": "İndirme indiriciden kaldırılamadı.",
  "queue.removeFromDownloader": "İndiriciden kaldır",
  "queue.deleteConfirmTitle": "İndiriciden kaldır",
  "queue.deleteConfirmDescription":
    "Bu indirme indiriciden kaldırılsın mı? İndirici kaldırmayı onayladıktan sonra yok sayılacak.",
  "queue.bulkDeleteQueued":
    "{{count}} indirme için indiriciden kaldırma kuyruğa alındı.",
  "queue.bulkDeletePartial":
    "{{count}} indirme için kaldırma kuyruğa alındı; {{failed}} başarısız oldu.",
  "queue.bulkDeleteFailed": "Seçili indirmeler silinemedi.",
  "queue.bulkDeleteConfirmTitle": "Seçilileri indiriciden kaldır",
  "queue.bulkDeleteConfirmDescription":
    "Seçili {{count}} indirme indiriciden kaldırılsın mı? Dosyaları diskte kalır. Kaldırma başarılı olduktan sonra yok sayılacaklar.",
  "queue.removeDialog.deleteFiles": "İndirilen dosyaları sil",
  "queue.removeDialog.filesDeleted":
    "İndirme istemcisi bu indirmenin dosyalarını da onunla birlikte siler.",
  "queue.removeDialog.filesKept":
    "İndirmenin dosyaları diskte kalır. Yalnızca indiricideki girdi kaldırılır.",
  "queue.seedingWarning.unmet":
    "Bu torrent gönderim hedefini karşılamadı. Kaldırmak gönderimi hemen durdurur.",
  "queue.seedingWarning.unknown":
    "Scryer bu torrentin gönderim hedefini karşılayıp karşılamadığını belirleyemiyor. Kaldırmak gönderimi hemen durdurur.",
  "queue.markFailedConfirmDescription":
    "Sürüm engellenenler listesine eklenir ve indirme istemcisi bu indirmeyi ve dosyalarını siler.",
  "queue.manualUnavailableForResult":
    "Bu sonuç için elle kuyruğa alma kullanılamıyor.",
  "queue.belowMinimumSeeders":
    "Bu indeksleyicinin en düşük değeri için gönderen sayısı çok az.",
  "importHistory.retry": "İçe aktarmayı yeniden dene",
  "importHistory.retryHelp":
    "Mevcut indirilmiş dosyaları geçerli yapım ve kalite profiliyle yeniden değerlendirin.",
  "importHistory.retryWithPassword": "Parolayla yeniden dene",
  "importHistory.passwordRequired": "Parola gerekli",
  "importHistory.passwordPlaceholder": "Arşiv parolası",
  "importHistory.showPassword": "Parolayı göster",
  "importHistory.hidePassword": "Parolayı gizle",
  "importHistory.retrySuccess": "İçe aktarma yeniden denemesi başladı",
  "system.title": "Sistem sağlığı",
  "system.diagnosticsBundle.download": "Tanılama paketini indir",
  "system.diagnosticsBundle.preparing": "Tanılama hazırlanıyor…",
  "system.diagnosticsBundle.helper":
    "Geliştirici için günlükler, ölçümler ve ayar özeti tek bir dosyada. Paket elden gelen en iyi şekilde temizlenir ve bir Discord destek kaydında paylaşmak güvenlidir, ancak GitHub sorunlarında veya herkese açık Discord kanallarında paylaşılması önerilmez.",
  "system.diagnosticsBundle.failed": "Tanılama paketi indirilemedi.",
  "system.diagnosticsBundle.refusal.authenticationRequired":
    "Tanılamayı indirmek için yeniden oturum açın.",
  "system.diagnosticsBundle.refusal.permissionDenied":
    "Tanılamayı indirmek sistem ayarları iznini gerektirir.",
  "system.diagnosticsBundle.refusal.failed":
    "Tanılama paketi oluşturulamadı. Ayrıntılar için sunucu günlüğünü denetleyin.",
  "system.jobsTitle": "İşler",
  "system.auditTitle": "Denetim",
  "system.auditLoaded": "Denetim günlüğü yüklendi.",
  "system.auditEmpty": "Denetim olayı bulunamadı.",
  "system.auditTarget": "Hedef",
  "system.auditStream": "Akış",
  "system.loaded": "Sistem durumu yüklendi.",
  "system.notReady": "Hizmet hazır değil.",
  "system.serviceReady": "Hizmet hazır",
  "system.monitoredTitlesLabel": "Takip edilen yapımlar",
  "system.dbPathLabel": "Veritabanı yolu",
  "system.totalTitlesLabel": "Toplam yapım",
  "system.usersLabel": "Kullanıcılar",
  "system.facetLabel": "Medya türleri",
  "system.recentEventSample": "Son olay örneği",
  "system.sourcesTitle": "Veri kaynakları",
  "system.sourcesSupport":
    "Bu hizmetler kitaplığınıza katkı sağlıyorsa, imkânınız varsa onları bağışla desteklemeyi düşünün.",
  "system.sourceTvdbName": "TheTVDB",
  "system.sourceTmdbName": "The Movie Database (TMDB)",
  "system.sourceMalName": "MyAnimeList",
  "system.sourceAniBridgeName": "AniBridge",
  "settings.knownUsers": "Bilinen kullanıcılar",
  "settings.user": "Kullanıcı",
  "settings.createUser": "Kullanıcı oluştur",
  "settings.username": "Kullanıcı adı",
  "settings.password": "Parola",
  "settings.passwordMinLengthError": "Parola en az {{min}} karakter olmalıdır.",
  "settings.permissions": "İzinler",
  "settings.noUsers": "Kullanıcı yüklenmedi.",
  "settings.temporaryPassword": "Geçici parola",
  "settings.resetPassword": "Parolayı sıfırla",
  "settings.setTemporaryPassword": "Geçici parola ayarla",
  "settings.temporaryPasswordHelp":
    "Kullanıcı yerel oturum açtıktan sonra bu parolayı değiştirmelidir. Parolayı güvenli, ayrı bir kanaldan gönderin.",
  "settings.passwordChangeRequired": "Parola değişikliği gerekli",
  "settings.temporaryPasswordResetTitle": "Geçici parola ayarlansın mı?",
  "settings.temporaryPasswordResetDescription":
    "Bu işlem şu kullanıcının etkin oturumlarını iptal eder ve yerel oturum açtıktan sonra yeni bir parola seçmesini zorunlu kılar: {{name}}.",
  "settings.apiKey": "API anahtarı",
  "settings.existingIndexers": "Mevcut indeksleyiciler",
  "settings.indexerProvider": "Sağlayıcı",
  "settings.indexerInteractiveSearch": "Etkileşimli",
  "settings.indexerAutoSearch": "Otomatik",
  "settings.indexerStatus": "Durum",
  "settings.indexerDisabledUntil": "Şu zamana kadar devre dışı: {{time}}",
  "settings.indexerCoolingDownUntil": "Bekleme süresinde · sürdürme: {{time}}",
  "settings.indexerCoolingDownHelp":
    "İndeksleyici Scryer'dan yavaşlamasını istedi. Arama otomatik olarak sürdürülür.",
  "settings.indexerLastError": "Hata: {{time}}",
  "settings.indexerLastSearched": "Son arama: {{time}}",
  "settings.indexerNoActivity": "Etkinlik yok",
  "settings.indexerSyncNow": "Şimdi eşitle",
  "settings.indexerUpdate": "İndeksleyiciyi güncelle",
  "settings.indexerCreate": "İndeksleyici bağla",
  "settings.indexerCreateNew": "İndeksleyici bağla",
  "settings.indexerManagedParentHint":
    "Prowlarr üst yapılandırmaları yalnızca yönetim içindir. Arama modları eşitlenen alt indeksleyicilerden gelir.",
  "settings.indexerConfirmDiscardTitle":
    "Geçerli indeksleyici düzenlemeleri atılsın mı?",
  "settings.indexerConfirmDiscardDescription":
    "Geçerli indeksleyici düzenlemeleriniz kaybolacak.",
  "settings.indexerFilterPlaceholder": "Sağlayıcı türüne göre filtrele",
  "settings.noIndexersFound": "İndeksleyici bulunamadı.",
  "settings.indexerConfig": "Sağlayıcı yapılandırması",
  "settings.indexerDynamicFieldsLoading": "Bu seçimin alanları yükleniyor…",
  "settings.indexerDynamicFieldsError":
    "Bu seçimin alanları yüklenemedi: {{error}}",
  "settings.indexerLoginChallengeLoading": "Oturum açma görseli yükleniyor…",
  "settings.indexerLoginChallengeImageAlt": "Oturum açma görseli",
  "settings.indexerLoginChallengeError":
    "Oturum açma görseli yüklenemedi: {{error}}",
  "settings.indexerLoginChallengeRefresh": "Yeni görsel",
  "settings.indexerLoginChallengeRefusal.malformed":
    "Eklentinin oturum açma görseli okunamadı.",
  "settings.indexerLoginChallengeRefusal.kindUnsupported":
    "Bu indeksleyici, Scryer'ın gösteremediği türde bir oturum açma denetimi istiyor.",
  "settings.indexerLoginChallengeRefusal.imageTypeUnsupported":
    "Oturum açma görseli Scryer'ın göstermediği bir biçimde.",
  "settings.indexerLoginChallengeRefusal.imageTooLarge":
    "Oturum açma görseli gösterilemeyecek kadar büyük.",
  "settings.advancedConfig": "Gelişmiş",
  "settings.managedIndexerBadge": "Yönetilen",
  "settings.managedByIndexer": "Yöneten: {{name}}",
  "settings.managedByParent": "Üst öğe tarafından yönetiliyor",
  "settings.managesIndexerCount": "{{count}} indeksleyiciyi yönetiyor",
  "settings.managedIndexerReadOnly":
    "Yönetilen indeksleyiciler üst öğe eşitlemesi tarafından denetlenir ve doğrudan düzenlenemez.",
  "settings.indexerRateLimits": "Hız sınırları",
  "settings.indexerDownloadClient": "İndirme istemcisi",
  "settings.indexerDownloadClientLabel": "İndirme istemcisi: {{name}}",
  "settings.indexerDownloadClientAutomatic": "Otomatik",
  "settings.indexerDownloadClientLoading": "İndirme istemcileri yükleniyor…",
  "settings.indexerDownloadClientLoadRetry":
    "İndirme istemcilerini yüklemeyi yeniden dene",
  "settings.indexerDownloadClientCatalogStale":
    "İndirme istemcisi seçenekleri güncel olmayabilir.",
  "settings.indexerDownloadClientSelectionInvalid":
    "Otomatik'i veya bu indeksleyiciyle uyumlu bir indirme istemcisini seçin.",
  "settings.indexerDownloadClientNotApplicable": "Uygulanamaz",
  "settings.indexerDownloadClientDisabled": "Devre dışı",
  "settings.indexerDownloadClientDisabledWarning":
    "“{{name}}” devre dışı. Etkinleştirilene kadar almalar başarısız olacak.",
  "settings.indexerDownloadClientChooseAutomatic": "Otomatik'i seç",
  "settings.indexerDownloadClientInvalidOption": "Geçersiz: {{name}}",
  "settings.indexerDownloadClientInvalidMissing":
    "Eşlenen indirme istemcisi eksik. Geçerli bir istemci veya Otomatik'i seçin.",
  "settings.indexerDownloadClientInvalidIncompatible":
    "Eşlenen indirme istemcisi bu indeksleyiciyle uyumsuz.",
  "settings.indexerDownloadClientInvalidUnavailable":
    "Eşlenen indirme istemcisi kullanılamıyor. Geçerli bir istemci veya Otomatik'i seçin.",
  "settings.downloadClientDeleteConfirmDescription":
    "Silinsin mi: {{name}}? Ona eşlenmiş indeksleyiciler Otomatik'e döner.",
  "settings.mfa": "MFA",
  "settings.passkey": "Geçiş anahtarı",
  "settings.setUp": "Kuruldu",
  "settings.notSetUp": "Kurulmadı",
  "settings.resetMfa": "Kimlik doğrulama faktörlerini sıfırla",
  "settings.resetMfaConfirm":
    "Kimlik doğrulama faktörleri sıfırlansın mı: {{name}}? Tüm etkin oturumlar ve kayıtlı kimlik doğrulama faktörleri iptal edilecek. Kullanıcının birincil kimlik bilgilerine yeniden ihtiyacı olacak. Oturum açma ilkesi MFA gerektiriyorsa yeni bir geçiş anahtarı veya kimlik doğrulayıcı kaydetmesi gerekecek; aksi halde sonraki parolayla oturum açması kayıt olmadan başarılı olur.",
  "settings.loginEnabled": "Oturum açma etkin",
  "settings.loginDisabled": "Oturum açma devre dışı",
  "settings.accountOrigin.scryer": "Scryer hesabı",
  "settings.accountOrigin.mediaServerLogin":
    "Oturum açmayla oluşturuldu: {{provider}}",
  "settings.accountOrigin.mediaServerLoginUnknown":
    "Medya sunucusuyla oturum açmayla oluşturuldu",
  "settings.linkedMediaServer": "Bağlı: {{provider}}",
  "settings.enableLogin": "Oturum açmayı etkinleştir",
  "settings.disableLogin": "Oturum açmayı devre dışı bırak",
  "settings.disableLoginConfirm":
    "Oturum açma devre dışı bırakılsın mı: {{name}}? Kimlik bilgileri ve faktörler korunur, ancak mevcut oturumlar iptal edilir.",
  "settings.rules": "Özel kurallar",
  "settings.noRulesFound": "Yapılandırılmış özel kural yok.",
  "settings.trashPacksTitle": "TRaSH Guides yerel ayar paketleri",
  "settings.trashPacksHelp":
    "TRaSH Guides'tan türetilmiş, yalnızca puan veren paketler. Önceden tanımlanmış yerel ayar ilkesini uygulamak için bir paket seçin.",
  "settings.trashPackFrenchConflict":
    "“{{name}}” zaten etkin. Başka bir Fransızca paketi etkinleştirmeden önce onu devre dışı bırakın.",
  "settings.ruleCreate": "Kural oluştur",
  "settings.ruleCreateNew": "Yeni kural oluştur",
  "settings.ruleCopyAsCustom": "Özel kural olarak kopyala",
  "settings.ruleUpdate": "Kuralı güncelle",
  "settings.ruleApplyTemplate": "Şablonu uygula",
  "settings.ruleConfirmDiscardTitle": "Geçerli kural düzenlemeleri atılsın mı?",
  "settings.ruleConfirmDiscardDescription":
    "Geçerli kural düzenlemeleriniz kaybolacak.",
  "settings.ruleDescription": "Açıklama",
  "settings.ruleRegoSource": "Rego kaynağı",
  "settings.ruleAppliedFacets": "Uygulanan medya türleri",
  "settings.ruleAppliedFacetsHelp":
    "Tüm medya türlerine uygulamak için boş bırakın.",
  "settings.ruleValidating": "Doğrulanıyor…",
  "settings.ruleValid": "Kural geçerli.",
  "settings.ruleValidationRequired": "Ad ve Rego kaynağı gerekli.",
  "settings.ruleLibrary": "Kural kitaplığı",
  "settings.ruleLibraryDescription":
    "Tek tıkla ekleyebileceğiniz hazır kurallar. Düzenleyiciyi doldurmak için bir şablon seçin.",
  "settings.ruleLibraryAll": "Tümü",
  "settings.scoringNavRules": "Kurallar",
  "settings.scoringNavCommunity": "Topluluk",
  "settings.communityRulePacks": "Kullanılabilir kural paketleri",
  "settings.communityRulePacksAllInstalled":
    "Her topluluk kural paketi zaten yüklü.",
  "settings.rulePackAuthor": "Yazar",
  "settings.rulePackInstall": "Yükle",
  "settings.rulePackInstalling": "Yükleniyor…",
  "settings.rulePackTagFilter": "Etiket filtresi",
  "settings.rulePackTagFilterAll": "Tüm yapımlar",
  "settings.ruleLibraryCommunityEmpty":
    "Kullanılabilir topluluk kural paketi yok. Yeni paketleri denetlemek için eklenti kayıt defterini yenileyin.",
  "settings.arrImportAction": "Arr'dan içe aktar",
  "settings.ruleAiPrompt": "Yapay zekâ istemi",
  "settings.ruleAiPromptTitle": "Yapay zekâyla kural oluştur",
  "settings.ruleAiPromptDescription":
    "İstediğiniz sonucu açıklayın, ardından istemi bir yapay zekâ asistanına kopyalayın.",
  "settings.ruleAiPromptOutcome": "İstenen sonuç",
  "settings.ruleAiPromptOutcomePlaceholder":
    "Örneğin: Japonca sesli sürümlere 100 puan ver.",
  "settings.ruleAiPromptCopy": "İstemi kopyala",
  "settings.ruleAiPromptCopied": "Kopyalandı",
  "settings.arrImportTitle": "Arr özel formatlarını içe aktar",
  "settings.arrImportSource": "Kaynak uygulama",
  "settings.arrImportJson": "Özel format JSON'u",
  "settings.arrImportJsonPlaceholder":
    "Tek bir özel format ya da özel formatlardan oluşan bir dizi yapıştırın.",
  "settings.arrImportReviewAction": "Formatları incele",
  "settings.arrImportReview": "Çevrilmeye hazır {{count}} özel format",
  "settings.arrImportNoFormats": "Bu JSON'da geçerli özel format bulunamadı.",
  "settings.arrImportInvalidJson":
    "Sonarr veya Radarr'ın dışa aktardığı geçerli bir JSON yapıştırın.",
  "settings.arrImportRefusalTooLarge":
    "En fazla {{maxBytes}} bayt JSON yapıştırın.",
  "settings.arrImportRefusalEmpty": "En az bir özel format yapıştırın.",
  "settings.arrImportRefusalTooMany":
    "Bir seferde en fazla {{maxFormats}} özel format yapıştırın.",
  "settings.arrImportReviewFailed": "Bu özel formatlar incelenemiyor.",
  "settings.arrImportScore": "Puan",
  "settings.arrImportScoreRequired":
    "Çevirmeden önce tam sayı bir puan girin: {{name}}.",
  "settings.arrImportSuggestedScore": "Önerilen puan: {{score}}.",
  "settings.arrImportUseSuggestion": "Öneriyi kullan",
  "settings.arrImportScoreReasonExported": "Dışa aktarmadaki puanı kullanır.",
  "settings.arrImportScoreReasonDefault":
    "Dışa aktarmanın varsayılan puanını kullanır; diğer profil seçenekleri aşağıdadır.",
  "settings.arrImportScoreReasonPreference":
    "Format adı bir tercihi ifade ediyor.",
  "settings.arrImportScoreReasonPenalty":
    "Format adı istenmeyen bir şeyi belirtiyor.",
  "settings.arrImportScoreReasonExtras":
    "Format ekstraları veya örnekleri belirtiyor gibi görünüyor.",
  "settings.arrImportAmbiguousScore":
    "Bu formatın birden fazla önerilen puanı var. Uygulamak istediğiniz puanı seçin.",
  "settings.arrImportTranslate": "Rego'ya çevir",
  "settings.arrImportTranslationFailed":
    "Çeviri başarısız oldu. Yapıştırdığınız JSON incelemek veya yeniden denemek için hâlâ duruyor.",
  "settings.arrImportResultSummary":
    "{{translated}} çevrildi; {{disabled}} elle onarım için devre dışı bırakıldı.",
  "settings.arrImportDraftName": "İçe aktarılan Arr özel formatları",
  "settings.arrImportDraftDescription":
    "Arr özel format JSON'undan içe aktarıldı.",
  "settings.arrImportDiagnostics": "Çeviri notları",
  "settings.arrImportApply": "İçe aktarılan taslağı kullan",
  "settings.arrImportDialogDescription":
    "Sonarr veya Radarr özel formatlarını puanlama kuralları olarak içe aktarın.",
  "settings.arrImportTabConnect": "Bağlan",
  "settings.arrImportTabPaste": "JSON yapıştır",
  "settings.arrImportBaseUrl": "Temel URL",
  "settings.arrImportApiKey": "API anahtarı",
  "settings.arrImportStart": "İçe aktarmayı başlat",
  "settings.arrImportStartAnother": "Yeniden içe aktar",
  "settings.arrImportRunning": "Özel formatlar içe aktarılıyor…",
  "settings.arrImportRunFailed":
    "İçe aktarma hiçbir kuralı kaydedemeden durdu.",
  "settings.arrImportCounts":
    "{{total}} özel format: {{saved}} kaydedildi, {{review}} incelenecek, {{skipped}} atlandı, {{failed}} başarısız oldu",
  "settings.arrImportStateSaved": "Kaydedildi, devre dışı",
  "settings.arrImportStateNeedsReview": "Kaydedildi, devre dışı, incelenmeli",
  "settings.arrImportStateSavedFailedTranslation": "Çevrilmeden kaydedildi",
  "settings.arrImportStateSkipped": "Zaten var, atlandı",
  "settings.arrImportStatePending": "Bekliyor",
  "settings.arrImportStateFailed": "İçe aktarılmadı",
  "settings.arrImportUnmatchedProfiles":
    "Aynı adda Scryer profili olmayan kalite profilleri: {{names}}",
  "settings.arrImportDuplicateProfiles":
    "Kaynağın farklı puanlarla tekrarladığı kalite profili adları: {{names}}",
  "settings.arrImportDiagnosticAt": "{{message}} ({{location}})",
  "settings.maintainerrImportAction": "Maintainerr'dan taşı",
  "settings.maintainerrImportTitle": "Maintainerr'dan taşı",
  "settings.maintainerrImportDescription":
    "Scryer çalışan bir Maintainerr'ın kural gruplarını okur ve her birini bir yaşam döngüsü kuralı olarak kaydeder.",
  "settings.maintainerrImportBaseUrl": "Maintainerr URL'si",
  "settings.maintainerrImportStart": "İçe aktarmayı başlat",
  "settings.maintainerrImportStartAnother": "Yeniden içe aktar",
  "settings.maintainerrImportRunning": "Kural grupları içe aktarılıyor…",
  "settings.maintainerrImportRunningCount":
    "Kural grupları içe aktarılıyor… {{done}} / {{total}}",
  "settings.maintainerrImportRunFailed":
    "İçe aktarma her kural grubu kaydedilmeden durdu.",
  "settings.maintainerrImportCounts":
    "{{total}} kural grubu: {{saved}} kaydedildi, {{untranslated}} çevrilmeden kaydedildi, {{skipped}} atlandı, {{failed}} içe aktarılmadı",
  "settings.maintainerrImportStateSaved": "Kaydedildi, devre dışı",
  "settings.maintainerrImportStateSavedFailedTranslation":
    "Çevrilmeden kaydedildi, devre dışı",
  "settings.maintainerrImportStateSkipped": "Zaten var, atlandı",
  "settings.maintainerrImportStatePending": "Bekliyor",
  "settings.maintainerrImportStateFailed": "İçe aktarılmadı",
  "settings.maintainerrImportSeverityError": "Çevrilmedi",
  "settings.maintainerrImportSeverityWarning": "Denetleyin",
  "settings.maintainerrImportDiagnostic": "{{severity}}: {{message}}",
  "settings.maintainerrImportDiagnosticAtRule":
    "{{severity}}: {{message}} (kural {{rule}})",
  "settings.maintainerrImportCode.groupInvalid":
    "Grubun kuralları, Maintainerr'ın birleştirdiği şekilde, hiçbir zaman eşleşemez.",
  "settings.maintainerrImportCode.groupRulesDisabled":
    "Grup kural kullanmıyor.",
  "settings.maintainerrImportCode.groupRulesEmpty": "Grubun kuralı yok.",
  "settings.maintainerrImportCode.groupRulesTooMany":
    "Grubun kuralları bir yaşam döngüsü kuralının alabileceğinden fazla.",
  "settings.maintainerrImportCode.groupMediaTypeUnsupported":
    "Grubun medya türü Scryer'ın işlem yaptığı türlerden değil.",
  "settings.maintainerrImportCode.ruleInvalid": "Bir kural bozuk.",
  "settings.maintainerrImportCode.ruleSecondValueMissing":
    "Bir kural eksik olan başka bir özellikle karşılaştırma yapıyor.",
  "settings.maintainerrImportCode.ruleUsernameMissing":
    "Kullanıcıya özel bir kural hiçbir kullanıcı belirtmiyor.",
  "settings.maintainerrImportCode.applicationUnknown":
    "Bir kural, Maintainerr'ın listelemediği bir uygulamayı okuyor; genellikle bağlı olmadığı bir uygulamayı.",
  "settings.maintainerrImportCode.propertyUnknown":
    "Bir kural, Maintainerr'ın listelemediği bir özelliği okuyor.",
  "settings.maintainerrImportCode.propertyUnmapped":
    "Bir kural, Scryer'da karşılığı olan bir bilgi bulunmayan bir özelliği okuyor.",
  "settings.maintainerrImportCode.propertyCollectionUnsupported":
    "Bir kural medya sunucusu koleksiyonlarını, oynatma listelerini veya etiketlerini okuyor.",
  "settings.maintainerrImportCode.propertyLevelUnsupported":
    "Bir kural, Scryer'da yalnızca başka bir medya türü için bulunan bir özelliği okuyor.",
  "settings.maintainerrImportCode.comparatorUnsupported":
    "Bir kuralın karşılaştırması Scryer'da tam olarak ifade edilemiyor.",
  "settings.maintainerrImportCode.comparatorDateEqualityUnsupported":
    "Bir kural tarihlerin eşitliğini karşılaştırıyor; bu Maintainerr'ın saat dilimine bağlıdır.",
  "settings.maintainerrImportCode.comparatorPartialListWidens":
    "Bir kural, Scryer'ın yalnızca bir kısmını tuttuğu bir listeyi, Maintainerr'ın eşleştirmeyeceği yapımları eşleştirebilecek şekilde okuyor.",
  "settings.maintainerrImportCode.comparatorAbsenceWidens":
    "Bir kural bir değerin yokluğunu eşleştiriyor; Maintainerr'da bulunan bu değer Scryer'da eksik olabilir.",
  "settings.maintainerrImportCode.comparatorDateDriftWidens":
    "Bir kural, Scryer'ın Maintainerr'dan farklı kaydedebileceği bir tarihi, Maintainerr'ın eşleştirmeyeceği yapımları eşleştirebilecek yönde karşılaştırıyor.",
  "settings.maintainerrImportCode.usernameUnknownWidens":
    "Bir kural, hiçbir Scryer kullanıcısının adı olmayan bir kullanıcıyı belirtiyor ve o kullanıcının hiç oynatmadığı her yapımı eşleştirir.",
  "settings.maintainerrImportCode.scopeAllLibraries":
    "Grup Maintainerr'da tek bir medya sunucusu kitaplığına uygulanıyor; içe aktarılan kural her Scryer kitaplığına uygulanır.",
  "settings.maintainerrImportCode.customValueInvalid":
    "Bir kuralın değeri Maintainerr'ın okuduğu şekilde okunamıyor.",
  "settings.maintainerrImportCode.actionMissing": "Grubun eylemi yok.",
  "settings.maintainerrImportCode.actionUnsupported":
    "Grubun eyleminin medya türü için Scryer'da karşılığı yok.",
  "settings.maintainerrImportCode.qualityProfileUnresolved":
    "Grubun kalite profili Sonarr veya Radarr'ın listelediği profillerden değil.",
  "settings.maintainerrImportCode.qualityProfileNotInScryer":
    "Hiçbir Scryer kalite profili grubun kalite profiliyle aynı adı taşımıyor.",
  "settings.maintainerrImportCode.sourceTooLarge":
    "Çevrilen kural bir yaşam döngüsü kuralının olabileceğinden büyük.",
  "settings.maintainerrImportCode.sourceInvalid":
    "Çevrilen kural yaşam döngüsü kuralı doğrulamasını geçemedi.",
  "settings.maintainerrImportCode.usernameUnknown":
    "Bir kural, hiçbir Scryer kullanıcısının adı olmayan bir kullanıcıyı belirtiyor, bu yüzden o kullanıcı için hiçbir şeyle eşleşmez.",
  "settings.maintainerrImportCode.factApproximate":
    "Bir kural, Maintainerr'dakinden biraz farklı olan bir Scryer bilgisini okuyor.",
  "settings.maintainerrImportCode.actionApproximate":
    "Grubun eylemi, Maintainerr'dakilerden biraz farklı olan Scryer eylemlerine karşılık geliyor.",
  "settings.arrImportDiagnosticAtCondition": "{{message}} (koşul {{number}})",
  "settings.refTitle": "Girdi bağlamı başvurusu",
  "settings.refSubtitle":
    "Rego kurallarınızın kullanabildiği tüm alanların tam başvurusunu açmak için tıklayın.",
  "settings.refIntro":
    "Her kural, beş üst düzey belge içeren bir girdi nesnesi alır. Rego kodunuz bunlara input.release, input.profile, input.context, input.builtin_score ve input.file üzerinden erişir. input.file, bir indeksleyici sonucu puanlanırken null olur; dosyanın kendisi analiz edildiğinde ise doldurulur: indirme sonrası içe aktarma denetiminde ve kitaplıktaki bir dosya yeniden puanlandığında.",
  "settings.refColField": "Alan",
  "settings.refColType": "Tür",
  "settings.refColDescription": "Açıklama",
  "settings.refColFunction": "İşlev",
  "settings.refColReturns": "Döndürür",
  "settings.refSectionRelease": "— Ayrıştırılmış sürüm üst verisi",
  "settings.refReleaseRawTitle":
    "İndeksleyiciden gelen, ayrıştırılmamış özgün sürüm başlığı",
  "settings.refReleaseQuality":
    "Algılanan kalite düzeyi, küçük harfle (ör. 2160p, 1080p, 720p)",
  "settings.refReleaseSource":
    "Addan ayrıştırılan medya kaynağı (ör. WEB-DL, WEBRip, BluRay, HDTV). scryer.normalize_source büyük harfli biçimi verir (WEBDL, WEBRIP, BLURAY)",
  "settings.refReleaseVideoCodec": "Video kodeki (ör. H.265, H.264, AV1)",
  "settings.refReleaseAudio":
    "Birincil ses kodeki (ör. DDP, AAC, TRUEHD, DTSMA)",
  "settings.refReleaseAudioCodecs": "Algılanan tüm ses kodekleri, dizi olarak",
  "settings.refReleaseNormalizedTokens":
    "Sürüm ayrıştırıcısının ürettiği sıralı, normalleştirilmiş belirteçler",
  "settings.refReleaseAudioChannels":
    "Ses kanalı yapılandırması (ör. 5.1, 7.1, 2.0)",
  "settings.refReleaseLangsAudio":
    "ISO 639-3 ses dili kodları (ör. eng, jpn). İndeksleyici listesinin bildirdiği, sürüm alındığında sabitlenen diller ile Scryer'ın çıkardığı dilleri içerir: dual-audio veya MULTi işareti yapımın özgün dilini ekler (hiçbir dil belirtilmemişse eng'yi de), etiketsiz bir sürüm ise profil ses dilleri gerektirdiğinde özgün dili ekler. Liste anlık görüntüleri tutulmaya başlanmadan önce taranan, benimsenen veya içe aktarılan dosyalar yalnızca adın ve dosyanın gösterdiğini katar",
  "settings.refReleaseIndexerLanguages":
    "İndeksleyici listesinin kendisinin bildirdiği, sürüm alındığında sabitlenen ISO 639-3 ses dili kodları. Asla addan veya yapımdan çıkarılmaz; indeksleyici bir şey söylemediyse boştur",
  "settings.refReleaseLangsSub": "ISO 639-3 altyazı dili kodları",
  "settings.refReleaseIsDualAudio":
    "Sürüm adı dual-audio işareti taşıyorsa true",
  "settings.refReleaseIsAtmos": "Dolby Atmos ses varsa true",
  "settings.refReleaseIsDV": "Dolby Vision üst verisi algılanırsa true",
  "settings.refReleaseHasHdrFallback":
    "Sürüm ayrıştırıcısı bir HDR yedek katmanı algılarsa true",
  "settings.refReleaseDetectedHdr": "HDR algılanırsa true (DV dışı)",
  "settings.refReleaseIsRemux": "Tam remux için true (dönüştürme yok)",
  "settings.refReleaseIsBdDisk": "Blu-ray disk kaynağı için true",
  "settings.refReleaseStereoscopy":
    "Sürüm adının iddia ettiği sunum; null bilinmiyor demektir",
  "settings.refSectionStereoscopy": "— Stereoskopik sunum",
  "settings.refStereoPresentation":
    "two_d, three_d veya mixed_2d_3d; bunlar adın iddialarıdır, doğrulanmış akış özellikleri değildir",
  "settings.refStereoLayout":
    "side_by_side, top_bottom, frame_sequential, row_interleaved, column_interleaved, checkerboard veya anaglyph; belirtilmemiş, çelişkili veya karışıksa null",
  "settings.refStereoSampling":
    "Yan yana veya üst/alt için half ya da full; bilinmiyorsa null",
  "settings.refStereoEncoding":
    "Bir 3D işaretiyle açıkça doğrulandığında mvc; bilinmiyorsa null",
  "settings.refReleaseStereoscopyTokens":
    "Standart stereo belirteçleri: stereo:two_d, stereo:three_d, stereo:mixed_2d_3d, stereo:has_3d, stereo:layout:<layout>, stereo:sampling:half/full, stereo:encoding:mvc ve stereo:<field>_conflict. Boş, bilinmiyor demektir. Ham normalized_tokens özgün anlamlarını korur.",
  "settings.refReleaseRevision":
    "Sayısal sürüm revizyonu: özgün için 0, PROPER/REPACK/RERIP için 1, REPACK2 için 2 ve böyle devam eder",
  "settings.refReleaseIsProper": "Sürüm Proper olarak etiketlenmişse true",
  "settings.refReleaseIsRepack": "Sürüm Repack olarak etiketlenmişse true",
  "settings.refReleaseIsAiEnhanced":
    "Ayrıştırıcı yapay zekâyla iyileştirilmiş kodlama işareti algılarsa true",
  "settings.refReleaseIsHardcodedSubs":
    "Sürüm adında gömülü altyazı algılanırsa true",
  "settings.refReleaseIsPasswordProtected":
    "İndeksleyici listesi sürümü parola korumalı olarak işaretlediyse true. Sürüm alındığında sabitlenen bir indeksleyici listesi bilgisi; indeksleyici belirtmediyse null, liste anlık görüntüleri tutulmaya başlanmadan önce taranan, benimsenen veya içe aktarılan dosyalar için de null",
  "settings.refReleaseIsHdr10Plus":
    "Sürüm üst verisinden HDR10+ algılanırsa true",
  "settings.refReleaseIsHlg": "Sürüm üst verisinden HLG algılanırsa true",
  "settings.refReleaseIs10Bit":
    "Sürüm üst verisinden 10 bit video algılanırsa true",
  "settings.refReleaseIsUncensored":
    "Sürüm sansürsüz olarak etiketlenmişse true",
  "settings.refReleaseIsDubsOnly":
    "Sürüm yalnızca dublaj olarak etiketlenmişse true",
  "settings.refReleaseHasReleaseGroup":
    "Boş olmayan bir sürüm grubu ayrıştırıldıysa true",
  "settings.refReleaseIsObfuscated": "Sürüm adı gizlenmiş görünüyorsa true",
  "settings.refReleaseIsRetagged":
    "Sürüm adı yeniden etiketlenmiş veya yeniden gönderilmiş görünüyorsa true",
  "settings.refReleaseStreamingService":
    "Varsa, algılanan akış hizmeti etiketi",
  "settings.refReleaseEdition":
    "extended, IMAX veya criterion gibi baskı etiketi",
  "settings.refReleaseAnimeVersion":
    "Varsa, v2 veya v3 gibi anime sürüm numarası",
  "settings.refReleaseEpisodeReleaseType":
    "single_episode, multi_episode, season_pack veya unknown gibi bölüm paketleme türü",
  "settings.refReleaseIsSeasonPack":
    "Sürüm tam veya kısmi bir sezon paketi içeriyor gibi görünüyorsa true",
  "settings.refReleaseIsMultiEpisode":
    "Sürüm birden fazla bölüm içeriyor gibi görünüyorsa true",
  "settings.refReleaseGroup": "Sürüm grubu veya yükleyen adı",
  "settings.refReleaseYear": "Yayın yılı",
  "settings.refReleaseParseConf":
    "Ayrıştırmanın güven puanı (0.0 ile 1.0 arası)",
  "settings.refReleaseSizeBytes":
    "Bayt cinsinden dosya boyutu (dönüştürmek için scryer.size_gib() kullanın)",
  "settings.refReleaseAgeDays":
    "İndeksleyicinin yayımlama zamanından sürümün alındığı zamana kadar geçen tam gün sayısı. Alındığında sabitlenen bir indeksleyici listesi bilgisi: alındığı andaki yaş, sonradan değişmez. Henüz alınmamış bir sürümün yaşı şu ana göre hesaplanır. Yayımlama zamanı bilinmiyorsa null, liste anlık görüntüleri tutulmaya başlanmadan önce taranan, benimsenen veya içe aktarılan dosyalar için de null",
  "settings.refReleaseThumbsUp":
    "İndeksleyicideki beğeni oyları. Sürüm alındığında sabitlenen bir indeksleyici listesi bilgisi; indeksleyici oy bildirmediyse null, liste anlık görüntüleri tutulmaya başlanmadan önce taranan, benimsenen veya içe aktarılan dosyalar için de null",
  "settings.refReleaseThumbsDown":
    "İndeksleyicideki beğenmeme oyları. Sürüm alındığında sabitlenen bir indeksleyici listesi bilgisi; indeksleyici oy bildirmediyse null, liste anlık görüntüleri tutulmaya başlanmadan önce taranan, benimsenen veya içe aktarılan dosyalar için de null",
  "settings.refReleaseExtra":
    "İndeksleyiciye özgü liste öznitelikleri (düz değerler ve değer listeleri), input.release.extra.<key> olarak okunabilir. Sürüm alındığında sabitlenen indeksleyici listesi bilgileri; liste anlık görüntüleri tutulmaya başlanmadan önce taranan, benimsenen veya içe aktarılan dosyalar için boş bir nesnedir, bu yüzden her input.release.extra.<key> araması undefined olur (null değil) ve == null gibi bir karşılaştırma eşleşmez",
  "settings.refReleaseProtocol":
    "İndirme protokolü: usenet, torrent veya http; bilinmiyorsa null. İçe aktarma ve sonraki yeniden puanlama için listeden sabitlenir. Eski dosyalar, listeleri protokol üst verisini tutmadıkça bilinmiyor olarak kalır.",
  "settings.ruleTestListingProtocol": "İndirme protokolü",
  "settings.ruleTestModeLabel": "Neyin test edileceği",
  "settings.ruleTestModeRelease": "Sürüm adı",
  "settings.ruleTestModeStoredFile": "Depolanan bir dosyayı test et",
  "settings.ruleTestStoredFile": "Depolanan dosya",
  "settings.ruleTestStoredFileHelp":
    "Dosyanın kendi boyutu ve alındığında sabitlenen indeksleyici listesi bilgileriyle puanlanır.",
  "settings.ruleTestStoredFileSelectTitle": "Önce bir kitaplık yapımı seçin",
  "settings.ruleTestStoredFileLoading": "Dosyalar yükleniyor…",
  "settings.ruleTestStoredFilePlaceholder": "Bir dosya seçin",
  "settings.ruleTestStoredFileNone": "Bu yapım veya bölüm için dosya yok",
  "settings.ruleTestStoredFileFilter": "Dosyaları filtrele",
  "settings.ruleTestStoredFileLoadFailed": "Bu yapımın dosyaları yüklenemiyor.",
  "settings.ruleTestListingFacts": "Liste bilgileri",
  "settings.ruleTestListingFactsHelp":
    "İsteğe bağlı indeksleyici listesi bilgileri. Boş bırakılan her şey kurallar için bilinmiyordur (null). Sürümün yaşı yayımlama zamanından şu ana göre hesaplanır.",
  "settings.ruleTestListingPublishedAt": "Yayımlanma zamanı",
  "settings.ruleTestListingPublishedAtPlaceholder":
    "2024-01-31, 2024-01-31T12:00:00Z veya Wed, 31 Jan 2024 12:00:00 +0000",
  "settings.ruleTestListingThumbsUp": "Beğeni",
  "settings.ruleTestListingThumbsDown": "Beğenmeme",
  "settings.ruleTestListingPasswordProtected": "Parola korumalı",
  "settings.ruleTestListingUnknown": "Bilinmiyor",
  "settings.ruleTestListingYes": "Evet",
  "settings.ruleTestListingNo": "Hayır",
  "settings.ruleTestListingIndexerLanguages":
    "İndeksleyici dilleri (virgülle ayrılmış)",
  "settings.ruleTestListingExtra": "Ek öznitelikler (JSON nesnesi)",
  "settings.ruleTestListingPublishedAtInvalid":
    "Yayımlanma zamanı bir tarih (2024-01-31), saniye ve saat dilimi içeren bir RFC 3339 zamanı (2024-01-31T12:00:00Z) veya bir RFC 2822 tarihi (Wed, 31 Jan 2024 12:00:00 +0000) olmalıdır.",
  "settings.ruleTestListingVotesInvalid":
    "Oylar sıfır veya daha büyük tam sayılar olmalıdır.",
  "settings.ruleTestListingExtraInvalid":
    "Ek öznitelikler bir JSON nesnesi olmalıdır.",
  "settings.ruleTestResultRelease": "Puanlanan sürüm",
  "settings.ruleTestResultListingUnknown":
    "Liste bilgileri bilinmiyor: bu dosya liste anlık görüntüleri tutulmaya başlanmadan önce taranmış, benimsenmiş veya içe aktarılmış, bu yüzden her liste bilgisi kurallar için null.",
  "settings.ruleTestResultAgeDays": "Yaş (gün)",
  "settings.ruleTestResultAgeAtGrab": "Alındığında: {{days}}",
  "settings.ruleTestResultCapturedAt": "Kaydedilme",
  "settings.refSectionProfile": "— Etkin kalite profili yapılandırması",
  "settings.refProfileId": "Profilin benzersiz tanımlayıcısı",
  "settings.refProfileName": "Profilin görünen adı",
  "settings.refProfileMain":
    "Bunun yapımın ana kalite profili olup olmadığı; eklenmiş bir kalite profili için false",
  "settings.refProfileQualityTiers":
    "Kabul edilebilir kalite düzeylerinin sıralı listesi",
  "settings.refProfileArchivalQuality":
    "Arşivlik sayılan en yüksek kalite düzeyi",
  "settings.refProfileAllowUnknown":
    "Tanınmayan kalitelerin kabul edilip edilmediği",
  "settings.refProfileSourceAllow":
    "İzin verilen kaynaklar (boş, tümüne izin verilir demektir)",
  "settings.refProfileSourceBlock": "Engellenen kaynaklar",
  "settings.refProfileVCodecAllow":
    "İzin verilen video kodekleri (boş, tümüne izin verilir demektir)",
  "settings.refProfileVCodecBlock": "Engellenen video kodekleri",
  "settings.refProfileACodecAllow":
    "İzin verilen ses kodekleri (boş, tümüne izin verilir demektir)",
  "settings.refProfileACodecBlock": "Engellenen ses kodekleri",
  "settings.refProfileAtmosPreferred":
    "Profil, varsa Dolby Atmos'u tercih eder",
  "settings.refProfileDVAllowed": "Dolby Vision sürümleri kabul edilir",
  "settings.refProfileHdrAllowed": "HDR sürümleri kabul edilir",
  "settings.refProfilePreferRemux": "Profil tam remux sürümlerini tercih eder",
  "settings.refProfileAllowBdDisk": "Blu-ray disk kaynakları kabul edilir",
  "settings.refProfileAllowUpgrades":
    "Mevcut dosyaların yükseltilmesine izin verilir",
  "settings.refProfilePreferDualAudio":
    "Profil dual-audio sürümlerini tercih eder",
  "settings.refProfileRequiredLangs": "Zorunlu ses dilleri (ISO 639-3 kodları)",
  "settings.refProfileScoringPersona":
    "Çözümlenen kişilik: balanced, audiophile, efficient veya compatible",
  "settings.refProfileScoringOverrides":
    "Açık profil seçimleri; null kişiliğin varsayılanını değiştirmez",
  "settings.refSectionScoringOverrides": "— Puanlama geçersiz kılmaları",
  "settings.refOverrideX265":
    "4K olmayan HEVC'ye izin ver; null kişiliğin varsayılanını devralır",
  "settings.refOverrideDolbyVision":
    "Yedeksiz Dolby Vision'ı reddet; null kişiliğin varsayılanını devralır",
  "settings.refOverrideCompact":
    "Kompakt kodlamaları tercih et; null kişiliğin varsayılanını devralır",
  "settings.refOverrideLossless":
    "Kayıpsız sesi tercih et; null kişiliğin varsayılanını devralır",
  "settings.refOverrideUpscaled":
    "Ölçeği büyütülmüş sürümleri cezalandır; null kişiliğin varsayılanını devralır",
  "settings.refCtxCoverageTotalRuntime":
    "Biliniyorsa, sürümün kapsadıklarının dakika cinsinden toplam süresi",
  "settings.refCtxCoverageMemberRuntime":
    "Biliniyorsa, kapsanan bir öğenin dakika cinsinden süresi",
  "settings.refCtxCoverageMemberCount": "Biliniyorsa, kapsanan öğe sayısı",
  "settings.refSectionContext": "— Yapım ve arama bağlamı",
  "settings.refCtxTitleId":
    "Somut bir yapım zaten biliniyorsa, Scryer'ın iç yapım kimliği",
  "settings.refCtxLibraryName":
    "Değerlendirme belirli bir kitaplıkla sınırlıysa, çözümlenen kitaplık adı",
  "settings.refCtxMediaType":
    "Değerlendirilen medya türü, genellikle movie, series veya anime",
  "settings.refCtxCategory":
    "Puanlama ve kural değerlendirmesinde kullanılan kategori ipucu",
  "settings.refCtxOriginalLanguage":
    "Üst veri sağlıyorsa, normalleştirilmiş özgün yapım dili",
  "settings.refCtxOriginalCountry":
    "Üst veri sağlıyorsa, normalleştirilmiş özgün yapım ülkesi",
  "settings.refCtxInferredOriginalAudioLanguage":
    "Etiketsiz sürümler için çıkarılan, normalleştirilmiş özgün ses dili",
  "settings.refCtxTags":
    "Yapımdaki kullanıcı tanımlı etiketler, küçük harfle; bir yöneticinin Ayarlar'da tuttuğu etiket kayıt defterinden gelir. Ayrılmış scryer: ayar girdileri hariç tutulur",
  "settings.refCtxHasExisting":
    "Bu yuvayı zaten bir dosya dolduruyorsa true. Yalnızca indirme sonrası içe aktarma denetiminde ayarlanır; bir indeksleyici sonucu puanlanırken her zaman false",
  "settings.refCtxExistingScore":
    "Yuvadaki mevcut dosyanın kurallar dahil tam puanı. Yalnızca indirme sonrası içe aktarma denetiminde ayarlanır; diğer durumlarda null",
  "settings.refCtxSearchMode":
    "Puanın kullanıldığı yer: canonical (arama, alma ve kitaplık puanlaması) veya post_download (indirilen dosyadaki içe aktarma denetimi)",
  "settings.refCtxRuntimeMin":
    "Puanlanan şeyin dakika cinsinden süresi; çok bölümlü veya sezon sürümlerinde bölümler boyunca toplanır",
  "settings.refCtxIsAnime": "Yapım anime olarak sınıflandırılmışsa true",
  "settings.refCtxIsFiller": "Bölüm dolgu olarak işaretlenmişse true",
  "settings.refSectionBuiltinScore": "— Yerleşik puanlama motoru sonuçları",
  "settings.refBuiltinTotal":
    "Yerleşik puanlama motorunun toplam puanı. Temel kurallar varsa, sonraki kurallar burada temel ara toplamı görür ve bir temel kuralın kendisi 0 görür",
  "settings.refBuiltinBlocked": "Yerleşik kurallar bu sürümü engellediyse true",
  "settings.refBuiltinCodes":
    "Uygulanan puanlama kodlarının listesi (ör. quality_resolution_1080p). Temel kurallar varsa onların kodları da dahildir",
  "settings.refSectionFile":
    "— Analiz edilen dosya üst verisi (bir indeksleyici sonucu puanlanırken null)",
  "settings.refFileVideoCodec": "Medya analizinden doğrulanmış video kodeki",
  "settings.refFileVideoWidth": "Piksel cinsinden doğrulanmış video genişliği",
  "settings.refFileVideoHeight":
    "Piksel cinsinden doğrulanmış video yüksekliği",
  "settings.refFileVideoBitrateKbps":
    "kbps cinsinden doğrulanmış video bit hızı",
  "settings.refFileVideoBitDepth": "Doğrulanmış video bit derinliği",
  "settings.refFileVideoHdrFormat":
    "Dolby Vision, HDR10, HDR10+ veya HLG gibi doğrulanmış HDR biçimi",
  "settings.refFileDoviProfile": "Varsa Dolby Vision profil numarası",
  "settings.refFileDoviBlCompatId":
    "Varsa Dolby Vision temel katman uyumluluk kimliği",
  "settings.refFileVideoFrameRate":
    "Medya analizinden doğrulanmış kare hızı dizesi",
  "settings.refFileVideoProfile":
    "Main 10 veya High gibi doğrulanmış kodek profili",
  "settings.refFileAudioCodec": "Doğrulanmış birincil ses kodeki",
  "settings.refFileAudioProfile":
    "LC, Dolby TrueHD + Dolby Atmos veya DTS-HD MA + DTS:X IMAX gibi doğrulanmış birincil ses profili veya uzantı etiketi",
  "settings.refFileAudioChannels": "Doğrulanmış birincil ses kanalı sayısı",
  "settings.refFileAudioBitrateKbps":
    "kbps cinsinden doğrulanmış birincil ses bit hızı",
  "settings.refFileAudioLanguages": "Gerçek dosyada algılanan tüm ses dilleri",
  "settings.refFileAudioStreams":
    "Ses akışı başına ayrıntılar; aşağıdaki input.file.audio_streams[] bölümüne bakın",
  "settings.refFileSubtitleLanguages":
    "Gerçek dosyada algılanan tüm altyazı dilleri",
  "settings.refFileSubtitleCodecs":
    "Gerçek dosyada algılanan tüm altyazı kodekleri",
  "settings.refFileSubtitleStreams":
    "Altyazı akışı başına ayrıntılar; aşağıdaki input.file.subtitle_streams[] bölümüne bakın",
  "settings.refFileHasMultiAudio":
    "Gerçek dosyada birden fazla ses akışı varsa true",
  "settings.refFileDurationSeconds": "Saniye cinsinden doğrulanmış süre",
  "settings.refFileNumChapters":
    "Kapsayıcı bölümleri gösteriyorsa doğrulanmış bölüm sayısı",
  "settings.refFileContainerFormat":
    "matroska veya mp4 gibi doğrulanmış kapsayıcı biçimi",
  "settings.refSectionAudioStreams": "— İç içe ses akışı girdileri",
  "settings.refAudioStreamCodec": "Akış başına ses kodeki",
  "settings.refAudioStreamProfile":
    "Akış başına doğrulanmış ses profili veya uzantı etiketi",
  "settings.refAudioStreamChannels": "Akış başına kanal sayısı",
  "settings.refAudioStreamLanguage": "Akış başına dil kodu",
  "settings.refAudioStreamName": "Varsa, akış başına ses parçası başlığı",
  "settings.refAudioStreamBitrateKbps": "kbps cinsinden akış başına bit hızı",
  "settings.refSectionSubtitleStreams": "— İç içe altyazı akışı girdileri",
  "settings.refSubtitleStreamCodec": "Akış başına altyazı kodeki",
  "settings.refSubtitleStreamLanguage": "Akış başına dil kodu",
  "settings.refSubtitleStreamName":
    "Varsa, akış başına altyazı parçası başlığı",
  "settings.refSubtitleStreamForced":
    "Altyazı akışı zorunlu olarak işaretlenmişse true",
  "settings.refSubtitleStreamDefault":
    "Altyazı akışı varsayılan olarak işaretlenmişse true",
  "settings.refSectionBuiltins": "Özel Scryer işlevleri",
  "settings.refBuiltinsIntro":
    "Bu yardımcı işlevler, temel Rego yerleşikleri, regex ve time'a ek olarak Rego kurallarınızda kullanılabilir. encoding, glob, semver, net ve http gibi diğer OPA yerleşik grupları kullanılamaz.",
  "settings.refFnBlockScore":
    "Diğer puanların dengeleyebileceği bir ceza olarak -10000 döndürür",
  "settings.refFnSizeGib":
    "Baytı GiB'ye dönüştürür (ör. scryer.size_gib(input.release.size_bytes) > 50)",
  "settings.refFnLangMatches":
    'ISO 639-3 kodlarını takma adlarıyla eşleştirir (ör. scryer.lang_matches("jpn", "ja") true döner)',
  "settings.refFnNormalizeSource":
    'Kaynak adlarını normalleştirir (ör. "webdl", "WEB-DL" olur)',
  "settings.refFnNormalizeCodec":
    'Kodek adlarını normalleştirir (ör. "h264", "H.264" olur)',
  "settings.refSectionSandbox": "Korumalı alan ve kısıtlamalar",
  "settings.refSandboxIntro":
    "Tüm kullanıcı kuralları, aşağıdaki kısıtlamalarla korumalı bir Rego değerlendiricisinde çalışır:",
  "settings.refSandboxNoIO":
    "Ağ veya dosya sistemi erişimi yok — kurallar HTTP isteği yapamaz, dosya okuyamaz veya herhangi bir G/Ç işlemi yapamaz. http.send gibi standart OPA yerleşikleri kullanılamaz.",
  "settings.refSandboxPkgIsolation":
    "Paket yalıtımı — her kural otomatik olarak kendi paketinin ad alanına yerleştirilir ve başka bir kuralı değiştiremez. Temel kural olmayan bir kural, başka bir kuralın çıktısını data.scryer.rules.user.<id> üzerinden okuyabilir.",
  "settings.refSandboxReadOnly":
    "Salt okunur girdi — kurallar yalnızca girdi belgesini okuyabilir. Uygulama durumunu değiştiremez veya değerlendirmeler arasında veri saklayamazlar.",
  "settings.refSandboxOutputRestricted":
    "Çıktı score_entry ile sınırlı — her kuraldan yalnızca score_entry eşlemesi alınır. Diğer tanımlar veya atamalar yok sayılır.",
  "settings.refSandboxIntegerOnly":
    "Yalnızca tam sayı puan farkları — score_entry içindeki değerler i32 aralığında tam sayılar olmalıdır. Ondalık sayılar doğrulama sırasında reddedilir (dönüştürmek için round() veya ceil() kullanın).",
  "settings.refSandboxValidation":
    "Kayıt öncesi doğrulama — kurallar kaydedilmeden önce derlenir ve yapay girdiyle deneme çalıştırmasından geçirilir. Geçersiz kurallar reddedilir.",
  "settings.refSandboxErrorIsolation":
    "Hata yalıtımı — bir kural çalışma sırasında başarısız olursa diğer tüm kurallar normal şekilde değerlendirilmeye devam eder. Puanlama sırasında hata günlüğe yazılır ve kural 0 katkıda bulunur. İndirme sonrası içe aktarma denetiminde, kuralınızdaki bir hata içe aktarmayı inceleme için bekletir.",
  "settings.refSectionOutput": "Kural çıktı biçimi",
  "settings.refOutputIntro":
    "Kurallar, dize anahtarlarını (puan kodları) tam sayı değerlere (puan farkları) eşleyen bir eşleme döndüren bir score_entry kuralı tanımlamalıdır. Pozitif değerler sürümü öne çıkarır, negatif değerler cezalandırır ve scryer.block_score() telafi edilebilir bir -10000 ceza katar. Uygunluk tüm katkılardan sonra belirlenir; zorunlu profil gereksinimleri engelleyici kalır. Dosya tabanlı kurallar indirme öncesinde doğal olarak hiçbir şey yapmaz, çünkü input.file indirme sonrası değerlendirmeye kadar null'dur.",
  "settings.subtitles": "Altyazılar",
  "settings.overlays.title": "Kaplamalar",
  "settings.overlays.navTemplates": "Kitaplık şablonları",
  "settings.overlays.navCollections": "Listeler ve koleksiyonlar",
  "settings.overlays.navSync": "Eşitleme ayarları",
  "settings.overlays.loadError": "Kaplama ayarları yüklenemedi.",
  "settings.overlays.saveError": "Değişiklik kaydedilemedi.",
  "settings.overlays.revertError": "Afişler geri alınamadı.",
  "settings.overlays.validateError": "Şablon denetlenemedi.",
  "settings.overlays.statusTitle": "Durum",
  "settings.overlays.counts":
    "Etkin kitaplıklardaki {{total}} afişten {{rendered}} tanesi kaplama taşıyor.",
  "settings.overlays.failedCount": "{{count}} tanesi oluşturulamadı.",
  "settings.overlays.noArtworkCount":
    "{{count}} tanesinin henüz üzerine çizilecek afiş görseli yok.",
  "settings.overlays.rebuild": "Şimdi yeniden oluştur",
  "settings.overlays.rebuildQueued":
    "Kaplamaların yeniden oluşturulması başladı. Değişmeyen afişler atlanır.",
  "settings.overlays.passRunning":
    "Yeniden oluşturuluyor: {{total}} yapımdan {{processed}} tanesi denetlendi, {{rendered}} tanesi yeniden oluşturuldu.",
  "settings.overlays.passQueued": "Yeniden oluşturma kuyruğa alındı.",
  "settings.overlays.pushTitle": "Medya sunucuları",
  "settings.overlays.pushHelp":
    "Sonradan sunucuda değiştirdiğiniz bir afişe dokunulmaz. Bir sunucuyu kapatmak her afişi kaplamasız haline geri getirir.",
  "settings.overlays.pushFor": "Afişleri gönder: {{server}}",
  "settings.overlays.pushOn": "Afişler şuraya gönderilecek: {{server}}.",
  "settings.overlays.pushOff":
    "Kaplamasız afişler şuraya geri konacak: {{server}}.",
  "settings.overlays.pushCounts": "{{count}} güncel",
  "settings.overlays.pushChangedCount":
    "{{count}} tanesi orada değiştirilmiş, dokunulmadı",
  "settings.overlays.pushFailedCount": "{{count}} başarısız",
  "settings.overlays.pushItemSeasons": "Sezon afişleri:",
  "settings.overlays.pushItemEpisodes": "Bölüm başlık kartları:",
  "settings.overlays.pushItemBadged":
    "{{count}} tanesi Scryer görseli gösteriyor",
  "settings.overlays.pushItemUnsupported":
    "{{count}} tanesi sunucu tarafından desteklenmiyor",
  "settings.overlays.pushItemSkipped": "{{count}} atlandı",
  "settings.overlays.pushUnavailable":
    "Erişilemiyor: bağlantı kapalı veya kimlik bilgisi yok.",
  "settings.overlays.pushSilo": "Silo",
  "settings.overlays.pushNoServers":
    "Henüz medya sunucusu bağlantısı yok. Medya sunucuları altından bir tane ekleyin.",
  "settings.overlays.pushLoadError": "Medya sunucuları yüklenemedi.",
  "settings.overlays.refusal.unavailable":
    "Kaplamalar bu sunucuda kullanılamıyor.",
  "settings.overlays.refusal.reconcileIntervalTooShort":
    "Tam denetimler arasında en az 15 dakika olmalıdır.",
  "settings.overlays.refusal.templateNameEmpty": "Şablona bir ad verin.",
  "settings.overlays.refusal.previewFacetUnknown":
    "Önizleme afişleri film, dizi veya anime kitaplıklarından gelir.",
  "settings.overlays.refusal.pushProviderUnsupported":
    "Afişler bu tür bir sunucuya gönderilemez.",
  "settings.overlays.refusal.pushFormatUnsupported":
    "Sunucu bu görsel biçimindeki afişleri kabul etmiyor.",
  "settings.overlays.refusal.pushImageTooLarge":
    "Afiş küçültüldükten sonra da gönderilemeyecek kadar büyük kaldı.",
  "settings.overlays.refusal.plexCollectionsUnavailable":
    "Plex koleksiyonları bu sunucuda kullanılamıyor.",
  "settings.overlays.refusal.collectionListNotPublic":
    "Plex'te yalnızca ortak listeler koleksiyon olarak gösterilebilir.",
  "settings.overlays.refusal.collectionNotShown":
    "Önce bu listeyi Plex'te koleksiyon olarak gösterin.",
  "settings.overlays.refusal.collectionProviderNotShown":
    "Bu sağlayıcının listelerinden hiçbiri Plex'te gösterilmiyor.",
  "settings.overlays.refusal.collectionColourInvalid":
    "#rrggbb biçiminde yazılmış bir renk kullanın.",
  "settings.overlays.refusal.collectionTextTooLong":
    "Etiket en fazla 60 karakter olabilir.",
  "settings.overlays.refusal.collectionLogoTooLarge":
    "Logo en fazla 2 MB olabilir.",
  "settings.overlays.refusal.collectionLogoUnsupported":
    "Logolar PNG, JPEG veya WebP görselleri olabilir.",
  "settings.overlays.refusal.collectionLogoSourceUnknown":
    "Logo sağlayıcıdan veya bir yüklemeden gelmeli ya da hiç kullanılmamalıdır.",
  "settings.overlays.refusal.episodeFacetUnsupported":
    "Bölüm kaplamaları yalnızca dizi ve anime kitaplıkları içindir.",
  "settings.overlays.refusal.episodeStillFetchFailed":
    "Bölüm karesi alınamadı. Daha sonra yeniden denenecek.",
  "settings.overlays.revertAll": "Tümünü özgün haline döndür",
  "settings.overlays.revertConfirmTitle": "Her afiş geri alınsın mı?",
  "settings.overlays.revertConfirm":
    "Kaplamalar her kitaplıkta kapatılır ve her afiş yeniden özgün halinden sunulur. Oluşturulan kaplamalar kaldırılır; özgün afişler korunur.",
  "settings.overlays.reverted": "{{count}} afiş özgün haline döndürüldü.",
  "settings.overlays.librariesTitle": "Kitaplıklar",
  "settings.overlays.library": "Kitaplık",
  "settings.overlays.template": "Şablon",
  "settings.overlays.enabled": "Etkin",
  "settings.overlays.enableFor": "Afiş kaplamaları: {{library}}",
  "settings.overlays.episodes": "Bölümler",
  "settings.overlays.episodesFor": "Bölüm kaplamaları: {{library}}",
  "settings.overlays.enablePostersTitle": "Afiş kaplamaları açılsın mı?",
  "settings.overlays.enablePostersConfirm":
    "Scryer, şu kitaplıktaki her yapım için oluşturulmuş bir afişi veri klasöründe saklar: {{library}}. Bunun için yer olduğundan emin olun.",
  "settings.overlays.enableEpisodesTitle": "Bölüm kaplamaları açılsın mı?",
  "settings.overlays.enableEpisodesConfirm":
    "Scryer, şu kitaplıkta dosyası olan her bölüm için kendi görselini veri klasöründe saklar ve bu çok disk alanı kaplayabilir: {{library}}. Scryer, medya sunucusunun bölüm görsellerini kaynaktaki bölüm karesinin kendi kopyasıyla değiştirir. Bunu sonradan kapatmak, daha önce orada olan özel bir başlık kartını değil, düz kareyi geri getirir.",
  "settings.overlays.diskEstimatePosters":
    "Tahmini disk alanı: {{count}} yapım için {{size}}.",
  "settings.overlays.diskEstimateEpisodes":
    "Tahmini disk alanı: dosyası olan {{count}} bölüm için {{size}}.",
  "settings.overlays.diskEstimateLoading": "Disk alanı tahmin ediliyor…",
  "settings.overlays.diskEstimateError": "Disk alanı tahmin edilemedi.",
  "settings.overlays.episodeStillsTitle": "Bölüm kareleri",
  "settings.overlays.episodeStillsFailed":
    "Alınamayan: {{count}}. En sık neden: {{reason}}",
  "settings.overlays.episodeStillsNoFailures": "Başarısız alma yok.",
  "settings.overlays.episodeStillsCount": "Bölümleri say",
  "settings.overlays.episodeStillsCounting": "Sayılıyor…",
  "settings.overlays.episodeStillsCounts":
    "Dosyası olan bölümler: {{withFile}}. Tutulan kareler: {{ready}}. Bekleyen: {{pending}}.",
  "settings.overlays.episodeStillsLoadError":
    "Bölüm karesi ilerlemesi yüklenemedi.",
  "settings.overlays.episodeStillsCountError": "Bölümler sayılamadı.",
  "settings.overlays.turnOn": "Aç",
  "settings.overlays.builtinTemplate": "Yerleşik",
  "settings.overlays.countdownTitle": "Silme geri sayımı",
  "settings.overlays.builtinCountdown": "Yerleşik şablonun geri sayımı",
  "settings.overlays.builtinCountdownHelp":
    "Özel afiş şablonları kendi geri sayımını seçer. Bölüm başlık kartları yerleşik tek satırlık rozeti korur.",
  "settings.overlays.templateCountdownHelp":
    "Bir yaşam döngüsü kuralının silmek üzere olduğu yapımlarda gösterilir; şablon kendisi bir yaşam döngüsü alanı gösteriyorsa gösterilmez.",
  "settings.overlays.countdownStyle.cornerRibbon": "Köşe şeridi, sağ üst",
  "settings.overlays.countdownStyle.cornerRibbonLeft": "Köşe şeridi, sol üst",
  "settings.overlays.countdownStyle.flag": "Bayrak",
  "settings.overlays.countdownStyle.bookmark": "Yer imi",
  "settings.overlays.countdownStyle.badge": "Rozet",
  "settings.overlays.renderingTitle": "Oluşturma",
  "settings.overlays.reconcileHours": "Güvenlik denetimi (saat)",
  "settings.overlays.reconcileHelp":
    "Denetimler yalnızca gece, 03.00 ile 09.00 arasında çalışır.",
  "settings.overlays.settingsSaved": "Kaplama ayarları kaydedildi.",
  "settings.overlays.settingsInvalid": "Her iki ayar için de bir sayı girin.",
  "settings.overlays.templatesTitle": "Şablonlar",
  "settings.overlays.newTemplate": "Yeni şablon",
  "settings.overlays.noTemplates":
    "Özel şablon yok. Kitaplıklar yerleşik şablonu kullanır.",
  "settings.overlays.templateName": "Ad",
  "settings.overlays.templateNameRequired": "Şablona bir ad verin.",
  "settings.overlays.templateSvg": "SVG",
  "settings.overlays.templateFormatVersion": "Şablon biçimi sürümü {{version}}",
  "settings.overlays.templateFieldsTitle": "Alanlar",
  "settings.overlays.validate": "Şablonu denetle",
  "settings.overlays.addBadge": "Rozet ekle",
  "settings.overlays.badges": "Rozetler",
  "settings.overlays.noBadges": "Henüz rozet yok. Yukarıdan bir tane ekleyin.",
  "settings.overlays.removeBadge": "Rozeti kaldır",
  "settings.overlays.badgeKindResolution": "Çözünürlük",
  "settings.overlays.badgeKindHdr": "HDR",
  "settings.overlays.badgeKindAudio": "Ses",
  "settings.overlays.badgeKindEdition": "Baskı",
  "settings.overlays.badgeKindStatus": "Dizi durumu",
  "settings.overlays.badgeKindRatings": "Değerlendirmeler",
  "settings.overlays.ratingSources": "Kaynaklar",
  "settings.overlays.ratingSourcesNone": "Kaynak seçin",
  "settings.overlays.ratingsHelp":
    "Yapımın puanı olmayan kaynakların kutucukları dışarıda bırakılır ve kalanlar birleşir.",
  "settings.overlays.ratingLayout": "Logo",
  "settings.overlays.ratingLayoutAbove": "Puanın üstünde",
  "settings.overlays.ratingLayoutBeside": "Puanın yanında",
  "settings.overlays.stackDirection": "Dizilim",
  "settings.overlays.stackDown": "Aşağı doğru",
  "settings.overlays.stackUp": "Yukarı doğru",
  "settings.overlays.stackRight": "Sağa doğru",
  "settings.overlays.stackLeft": "Sola doğru",
  "settings.overlays.stackGap": "Boşluk",
  "settings.overlays.textFit": "Metin sığdırma",
  "settings.overlays.textFitOff": "Sabit boyut",
  "settings.overlays.textFitShrink": "Sığacak şekilde küçült",
  "settings.overlays.textFitWrap": "Kaydır, en fazla {{lines}} satır",
  "settings.overlays.formatLogos": "Biçim logolarını göster",
  "settings.overlays.formatLogosHelp":
    "Dolby Vision, HDR10+, HDR, Dolby Atmos, TrueHD, Digital Plus, DTS-HD ve IMAX'i, metne göre boyutlandırılmış logoları olarak çizer. Diğer değerler metin olarak kalır.",
  "settings.overlays.badgeKindCodec": "Video kodeki",
  "settings.overlays.badgeKindSource": "Kaynak",
  "settings.overlays.badgeKindCountdown": "Silme geri sayımı",
  "settings.overlays.countdownToday": "Bugün ayrılıyor",
  "settings.overlays.countdownTomorrow": "Yarın ayrılıyor",
  "settings.overlays.countdownInDays": "{{count}} gün içinde ayrılıyor",
  "settings.overlays.previewOn": "Şuradan bir afişte önizle",
  "settings.overlays.episodeCoordinatesHelp":
    "Konumlar ve boyutlar, her bölüm görseline ölçeklenen {{width}} x {{height}} boyutunda bir ızgara üzerindedir. Taşımak için önizlemedeki bir rozeti sürükleyin.",
  "settings.overlays.previewOnEpisodes": "Şuradan bir bölümde önizle",
  "settings.overlays.previewEpisodePlaceholder":
    "Yer tutucu üzerinde gösteriliyor. Kitaplığınızdan henüz hiçbir bölüm görseli saklanmadı.",
  "settings.overlays.episodeTemplatesTitle": "Bölüm şablonları",
  "settings.overlays.newEpisodeTemplate": "Yeni bölüm şablonu",
  "settings.overlays.noEpisodeTemplates":
    "Özel bölüm şablonu yok. Kitaplıklar yerleşik bölüm şablonunu kullanır.",
  "settings.overlays.episodeTemplate": "Bölüm şablonu",
  "settings.overlays.episodeTemplateFor": "Bölüm şablonu: {{library}}",
  "settings.overlays.duplicateTemplate": "Çoğalt",
  "settings.overlays.templateCopyName": "{{name}} (kopya)",
  "settings.overlays.deleteEpisodeTemplateConfirm":
    "“{{name}}” şablonunu kullanan kitaplıklar yerleşik bölüm şablonuna geçer ve bölüm görselleri yeniden çizilir.",
  "settings.overlays.refusal.templateShapeMismatch":
    "Bu şablon farklı bir görsel biçimi içindir. Afişler için afiş şablonu, bölümler için bölüm şablonu kullanın.",
  "settings.overlays.previewOnMovies": "Filmler",
  "settings.overlays.previewOnSeries": "Diziler",
  "settings.overlays.previewOnAnime": "Anime",
  "settings.overlays.previewShuffle": "Karıştır",
  "settings.overlays.previewLibraryPosterTitle":
    "Kitaplığınızdan şu yapım üzerinde gösteriliyor: {{title}}.",
  "settings.overlays.previewCatalogPosterTitle":
    "Şu yapımın küçük kitaplık afişi üzerinde gösteriliyor: {{title}}. Gerçek oluşturma tam boyutlu afişi kullanır.",
  "settings.overlays.badgeKindCustom": "Metin",
  "settings.overlays.badgeText": "Metin",
  "settings.overlays.badgeTextHelp":
    "Sabit metin ve alan yer tutucuları, örneğin {{example}}.",
  "settings.overlays.showWhen": "Şu durumda göster",
  "settings.overlays.hideWhen": "Şu durumda gizle",
  "settings.overlays.conditionHelp":
    "Rozet, Şu durumda göster altında işaretlenen değerler için gösterilir; Şu durumda gizle altında işaretlenenler hariç.",
  "settings.overlays.conditionTextOnly":
    "Bu koşullar açılır listelerin gösteremediği bir söz dizimi kullanıyor, bu yüzden metin olarak düzenlenirler: bir alan (bir değeri var), field=a|b veya field!=a|b, koşullar arasında ; ile.",
  "settings.overlays.conditionField": "Şunun için göster",
  "settings.overlays.conditionFieldNone": "Her zaman (koşul yok)",
  "settings.overlays.conditionAll": "Tümü",
  "settings.overlays.conditionNever": "Hiçbir zaman",
  "settings.overlays.editionValuesHelp":
    "Virgülle ayrılmış baskı adları, örneğin Director's Cut, Extended. Her baskı için göstermek üzere Şu durumda göster alanını boş bırakın. Gizleme önceliklidir.",
  "settings.overlays.positionX": "X",
  "settings.overlays.positionY": "Y",
  "settings.overlays.width": "Genişlik",
  "settings.overlays.height": "Yükseklik",
  "settings.overlays.fontSize": "Yazı tipi boyutu",
  "settings.overlays.letterSpacing": "Harf aralığı",
  "settings.overlays.cornerRadius": "Köşe yarıçapı",
  "settings.overlays.backgroundOpacity": "Arka plan opaklığı (%)",
  "settings.overlays.textColor": "Metin rengi",
  "settings.overlays.backgroundColor": "Arka plan rengi",
  "settings.overlays.textAlign": "Metin hizalaması",
  "settings.overlays.alignLeft": "Sol",
  "settings.overlays.alignCenter": "Orta",
  "settings.overlays.alignRight": "Sağ",
  "settings.overlays.coordinatesHelp":
    "Konumlar ve boyutlar, her afişe ölçeklenen {{width}} x {{height}} boyutunda bir ızgara üzerindedir. Taşımak için önizlemedeki bir rozeti sürükleyin.",
  "settings.overlays.editAsSvg": "SVG olarak düzenle",
  "settings.overlays.unsupportedTemplate":
    "Bu şablon, görsel düzenleyicinin gösteremediği SVG kullanıyor, bu yüzden yalnızca aşağıda SVG olarak düzenlenebilir.",
  "settings.overlays.resetToBuiltin": "Yerleşik şablondan yeniden başla",
  "settings.overlays.preview": "Önizleme",
  "settings.overlays.previewRendering": "Önizleme oluşturuluyor",
  "settings.overlays.previewLibraryPoster":
    "Kitaplığınızdan bir afiş üzerinde gösteriliyor.",
  "settings.overlays.previewPlaceholder":
    "Yer tutucu üzerinde gösteriliyor: bu tür bir kitaplıktan henüz oluşturulmuş afiş yok.",
  "settings.overlays.previewError": "Önizleme oluşturulamadı.",
  "settings.overlays.sampleTitle": "Önizleme değerleri",
  "settings.overlays.sampleChannels": "Kanallar",
  "settings.overlays.sampleNone": "Yok",
  "settings.overlays.sampleEditionDefault": "Director's Cut",
  "settings.overlays.templateValid": "Şablon geçerli.",
  "settings.overlays.deleteTemplateTitle": "Şablon silinsin mi?",
  "settings.overlays.deleteTemplateConfirm":
    "“{{name}}” şablonunu kullanan kitaplıklar yerleşik şablona geçer ve afişleri yeniden oluşturulur.",
  "settings.subtitlesDescription":
    "Altyazı dillerini, eşleşme eşiklerini, eşitleme davranışını ve sağlayıcı bağlantılarını yapılandırın.",
  "settings.existingSubtitleProviders": "Yapılandırılmış altyazı sağlayıcıları",
  "settings.subtitleProviderType": "Sağlayıcı",
  "settings.subtitleProviderStatus": "Durum",
  "settings.subtitleProviderFacets": "İçerik türleri",
  "settings.subtitleProviderFacetsHelp":
    "Scryer bu sağlayıcıda yalnızca seçili içerik türleri için arama yapar. Eklenti önerileri bu varsayılanları belirler, ancak seçimlerinizi kısıtlamaz.",
  "settings.subtitleProviderEmpty":
    "Henüz yapılandırılmış altyazı sağlayıcısı yok.",
  "settings.subtitleProviderCreate": "Altyazı sağlayıcısı ekle",
  "settings.subtitleProviderCreateNew": "Yeni altyazı sağlayıcısı oluştur",
  "settings.subtitleProviderEdit": "Altyazı sağlayıcısını düzenle",
  "settings.subtitleProviderConfirmDiscardTitle":
    "Geçerli altyazı sağlayıcısı düzenlemeleri atılsın mı?",
  "settings.subtitleProviderConfirmDiscardDescription":
    "Geçerli altyazı sağlayıcısı düzenlemeleriniz kaybolacak.",
  "settings.subtitleProviderNamePlaceholder": "OpenSubtitles",
  "settings.subtitleProviderCreated": "Altyazı sağlayıcısı oluşturuldu.",
  "settings.subtitleProviderUpdated": "Altyazı sağlayıcısı güncellendi.",
  "settings.subtitleProviderDeleted": "Silindi: {{name}}.",
  "settings.subtitleProviderNoActivity": "Henüz etkinlik yok",
  "settings.subtitleProviderDisabledUntil":
    "Şu zamana kadar devre dışı: {{time}}",
  "settings.subtitleProviderLastError": "Son hata: {{time}}",
  "settings.subtitleProviderUnknownType":
    "Bu sağlayıcı türü yüklü, ancak alan şeması henüz kullanılamıyor.",
  "settings.subtitleProviderSecretStored":
    "Kayıtlı değer, değiştirilmedikçe korunur",
  "settings.sub.languages": "Altyazı dilleri",
  "settings.sub.languagePickerAriaLabel": "Altyazı dillerini seç",
  "settings.sub.languagePickerSelect": "Dil seçin...",
  "settings.sub.languagePickerSearch": "Dil ara...",
  "settings.sub.languagePickerEmpty": "Dil bulunamadı",
  "settings.sub.languagePickerRemove": "Kaldır: {{language}}",
  "settings.sub.hiPreference": "İşitme engelli",
  "settings.sub.forcedOnly": "Yalnızca zorunlu altyazılar",
  "settings.sub.minScoreSeries": "Diziler için en düşük eşleşme yüzdesi",
  "settings.sub.minScoreMovie": "Filmler için en düşük eşleşme yüzdesi",
  "settings.sub.minScoreHelp":
    "Bu eşleşme yüzdesinin altındaki altyazılar atlanır. Diziler daha yüksek bir eşik gerektirir, çünkü bölüm düzeyindeki eşleşme tam olmalıdır.",
  "settings.sub.searchInterval": "Arama aralığı (saat)",
  "settings.sub.autoDownload": "İçe aktarmada otomatik indir",
  "settings.sub.excludeAi": "Yapay zekâyla çevrilmiş altyazıları hariç tut",
  "settings.sub.excludeMachine": "Makine çevirisi altyazıları hariç tut",
  "settings.sub.syncEnabled": "Altyazı zamanlamasını otomatik düzelt",
  "settings.sub.syncEnabledHelp":
    "İndirilen altyazılardaki zamanlama kaymasını düzeltmek için ses analizi kullanır.",
  "settings.sub.syncThresholdSeries":
    "Bu yüzdede veya altında otomatik düzelt (diziler)",
  "settings.sub.syncThresholdMovie":
    "Bu yüzdede veya altında otomatik düzelt (filmler)",
  "settings.sub.syncThresholdHelp":
    "Düşük puanlı altyazılarda zamanlama sorunları olma olasılığı daha yüksektir. Bu eşleşme yüzdesinin üstündeki altyazıların zamanlamasının iyi olduğu varsayılır.",
  "settings.sub.syncMaxOffset": "En fazla düzeltme (saniye)",
  "settings.sub.syncMaxOffsetHelp":
    "Muhtemelen zaten yeterince yakın olan bir altyazıya zarar vermemek için bu değerden büyük zamanlama değişikliklerini atla.",
  "settings.sub.syncPluginRequiredTitle": "Enhanced Subtitle Sync gerekli",
  "settings.sub.syncPluginRequiredDescription":
    "Otomatik zamanlama düzeltme ayarlarının kilidini açmak için şu eklentiyi yükleyin: {{plugin}}.",
  "settings.sub.syncPluginLoadingCatalog": "Eklenti kataloğu denetleniyor...",
  "settings.sub.syncPluginInstall": "Eklentiyi yükle",
  "settings.sub.syncPluginInstalling": "Yükleniyor...",
  "settings.sub.syncPluginUnavailable":
    "Enhanced Subtitle Sync eklenti kataloğunda bulunmuyor.",
  "settings.sub.syncPluginBlocked":
    "Enhanced Subtitle Sync yüklenemiyor: {{reason}}",
  "settings.sub.syncPluginDisabled":
    "Enhanced Subtitle Sync yüklü ancak devre dışı. Zamanlama düzeltmeyi kullanmak için Eklentiler'den etkinleştirin.",
  "settings.sub.syncPluginInstalled": "Yüklendi: {{plugin}}",
  "settings.sub.syncPluginLoadFailed": "Eklenti kataloğu yüklenemedi.",
  "settings.sub.syncPluginInstallFailed": "Yüklenemedi: {{plugin}}: {{error}}",
  "settings.postProcessing": "Son işlem",
  "settings.pp.title": "Son işlem betikleri",
  "settings.pp.description":
    "Betikler medya içe aktarıldıktan sonra otomatik olarak çalışır. Engelleyen betikler öncelik sırasına göre yürütülür. Çalıştır ve unut betikleri içe aktarma hattını geciktirmeden paralel çalışır.",
  "settings.pp.noScripts": "Yapılandırılmış son işlem betiği yok.",
  "settings.pp.name": "Betik adı",
  "settings.pp.namePlaceholder": "ör. Plex'i bilgilendir",
  "settings.pp.descriptionLabel": "Açıklama",
  "settings.pp.descriptionPlaceholder": "Bu betik ne yapıyor?",
  "settings.pp.scriptType": "Betik türü",
  "settings.pp.filePath": "Dosya yolu",
  "settings.pp.filePathHelp":
    "Sunucudaki çalıştırılabilir bir betiğin mutlak yolu. Bağımsız değişkenler, yönlendirme ve kabuk genişletmesi uygulanmaz.",
  "settings.pp.blocking": "Engelleyen",
  "settings.pp.fireAndForget": "Çalıştır ve unut",
  "settings.pp.executionMode": "Çalıştırma modu",
  "settings.pp.timeout": "Zaman aşımı (saniye)",
  "settings.pp.timeoutLabel": "Zaman aşımı",
  "settings.pp.priority": "Öncelik",
  "settings.pp.priorityHelp": "Küçük sayı önce çalışır.",
  "settings.pp.facets": "Uygulandığı yer",
  "settings.pp.debug": "Betik çıktısını yakala",
  "settings.pp.runHistory": "Çalıştırma geçmişi",
  "settings.pp.noRuns": "Henüz çalıştırma yok.",
  "settings.pp.outputNotCaptured":
    "Çıktı yakalanmadı. Çıktıyı görmek için bu betikte hata ayıklama modunu etkinleştirin.",
  "settings.pp.envHeading": "Ortam değişkenleri",
  "settings.pp.envDescription":
    "Betikler SCRYER_METADATA içinde bir JSON yükü ve aşağıda gösterilen kolaylık değişkenlerini alır. Scryer'da olmayan değerler null olabilir.",
  "settings.pp.created": "Betik oluşturuldu.",
  "settings.pp.updated": "Betik güncellendi.",
  "settings.pp.deleted": "Betik silindi.",
  "settings.pp.toggled": "Betik: {{state}}.",
  "settings.pp.createNewScript": "Yeni betik oluştur",
  "settings.pp.confirmDiscardTitle":
    "Geçerli son işlem betiği düzenlemeleri atılsın mı?",
  "settings.pp.confirmDiscardDescription":
    "Geçerli son işlem betiği düzenlemeleriniz kaybolacak.",
  "settings.pp.inlineShellConfirmTitle":
    "Satır içi kabuk betiğine izin verilsin mi?",
  "settings.pp.inlineShellConfirmDescription":
    "Satır içi son işlem betikleri içe aktarmalardan sonra sunucu kabuğu üzerinden çalışır. Yalnızca incelediğiniz ve güvendiğiniz betikleri kaydedin.",
  "settings.pp.inlineShellConfirm": "Satır içi kabuğa izin ver",
  "settings.plugins": "Eklentiler",
  "settings.scripts": "Betikler",
  "settings.pluginRuntimeMemoryEstimate":
    "Tahmini eklenti çalışma zamanı bellek kullanımı",
  "settings.pluginsRefresh": "Kataloğu yenile",
  "settings.pluginAutoUpdateEnabled": "Eklenti yamalarını otomatik güncelle",
  "settings.pluginAutoUpdateEnabledHelp":
    "Etkinleştirildiğinde, zamanlanmış Eklenti kataloğu yenileme işi (veya bu işin elle çalıştırılması) resmi eklentileri en son yama sürümlerine günceller, ör. 1.0.1 → 1.0.2, ve varsa yüklü sürümün optimize edilmiş derlemelerini yükler. Küçük ve büyük sürümler yöneticinin denetiminde kalır.",
  "settings.pluginsUpdateAll": "Tümünü güncelle",
  "settings.pluginsUpdatingAll": "Tümü güncelleniyor…",
  "settings.host": "Ana makine",
  "settings.port": "Bağlantı noktası",
  "settings.baseUrl": "Temel URL",
  "settings.externalUrl": "Harici URL",
  "settings.externalUrlHint":
    "Jellyfin veya Emby oynatma bağlantıları için kullanılan, tarayıcının eriştiği URL.",
  "label.watchIn": "Şurada izle:",
  "settings.pluginsInstalled": "Yüklü",
  "settings.pluginsAvailable": "Kullanılabilir",
  "settings.pluginsNoInstalled": "Yüklü eklenti yok.",
  "settings.pluginsNoAvailable": "Geçerli filtreyle eşleşen eklenti yok.",
  "settings.pluginsNoPlugins":
    "Eklenti bulunamadı. Kullanılabilir eklentileri denetlemek için kataloğu yenileyin.",
  "settings.pluginAllCategories": "Tüm kategoriler",
  "settings.pluginCategoryIndexer": "İndeksleyici",
  "settings.pluginCategoryUsenetIndexer": "Usenet indeksleyicisi",
  "settings.pluginCategoryTorrentIndexer": "Torrent indeksleyicisi",
  "settings.pluginCategoryDownloadClient": "İndirme istemcisi",
  "settings.pluginCategoryArchiveExtractor": "Arşiv çıkarma",
  "settings.pluginCategoryNotification": "Bildirim",
  "settings.pluginCategorySubtitleProvider": "Altyazı sağlayıcısı",
  "settings.pluginOfficialOnly": "Yalnızca resmi",
  "settings.pluginInstall": "Yükle",
  "settings.pluginInstalling": "Yükleniyor…",
  "settings.pluginInstallDownloading": "İndiriliyor",
  "settings.pluginInstallVerifying": "Doğrulanıyor",
  "settings.pluginInstallInstalling": "Yükleniyor",
  "settings.pluginUninstall": "Kaldır",
  "settings.pluginRevertToBundled": "Paketle gelene geri dön",
  "settings.pluginRevert": "Geri dön",
  "settings.pluginUninstallWarning":
    "Bu eklentiyi kaldırmak tüm ayarlarını kalıcı olarak siler. Ayarlarınızı korumak için bunun yerine eklentiyi devre dışı bırakın.",
  "settings.pluginRevertToBundledWarning":
    "Bu işlem “{{name}}” için indirilen geçersiz kılmayı kaldırır ve paketle gelen yerleşik eklentiye geri döner.",
  "settings.pluginBuiltin": "Yerleşik",
  "settings.pluginInstalled": "Yüklü",
  "settings.pluginOfficial": "Resmi",
  "settings.pluginVerifiedCommunity": "Doğrulanmış topluluk",
  "settings.pluginUnverified": "Doğrulanmamış",
  "settings.pluginBeta": "Beta",
  "settings.pluginDeprecated": "Kullanımdan kaldırıldı",
  "settings.pluginBlocked": "Engellendi",
  "settings.pluginBlockedNotRunning": "Çalışmıyor",
  "settings.pluginSource": "Kaynak",
  "settings.pluginDocs": "Belgeler",
  "settings.pluginInstallManually": "Elle yükle",
  "settings.pluginManualUploadTitle": "Yerel dosya yükleme",
  "settings.pluginManualUploadHelp":
    "Hızlı deneme için yerel bir eklenti derlemesi yükleyin. Scryer ham .wasm dosyalarını ve .wasm.zst paketlerini kabul eder.",
  "settings.pluginManualUploadSelect": "Eklenti dosyası seç",
  "settings.pluginManualUploadInstall": "Dosyayı incele ve yükle",
  "settings.pluginManualUploadNoFile": "Eklenti dosyası seçilmedi.",
  "settings.pluginManualUploadFormats":
    "Kabul edilen biçimler: .wasm ve .wasm.zst",
  "settings.pluginManualFileUnsupported":
    "Elle eklenti yüklemesi bir .wasm veya .wasm.zst dosyası olmalıdır.",
  "settings.pluginManualUploadConfirmTitle":
    "Yerel eklenti dosyası yüklensin mi?",
  "settings.pluginManualUploadConfirmDescription":
    "Scryer içinde doğrulanmamış yerel eklenti kodu çalıştırmak üzeresiniz. Yalnızca kendiniz derlediğiniz veya açıkça güvendiğiniz dosyaları yükleyin.",
  "settings.pluginManualUploadConfirmCheckbox":
    "Bu eklentinin, bildiriminde belirtilen izinlerle özel kod çalıştıracağını anlıyorum.",
  "settings.pluginManualUploadConfirmAction": "Yerel eklentiyi yükle",
  "settings.pluginManualRepoTitle": "GitHub deposundan yükleme",
  "settings.pluginManualRepoHelp":
    "Scryer eklenti kataloğu biçimini yayımlayan bir GitHub eklenti deposundan doğrudan doğrulanmamış bir eklenti yükleyin.",
  "settings.pluginManualRepoUrl": "GitHub eklenti deposu",
  "settings.pluginInspectManual": "Depoyu incele",
  "settings.pluginOverride": "Geçersiz kılma",
  "settings.pluginVersion": "v{{version}}",
  "settings.pluginUpdateAvailable": "Güncelleme: v{{version}}",
  "settings.pluginUpgrade": "Yükselt: v{{version}}",
  "settings.pluginOptimizedBuildAvailable":
    "Optimize edilmiş derleme kullanılabilir",
  "settings.pluginInstallOptimizedBuild": "Optimize edilmiş derlemeyi yükle",
  "status.pluginInstalled": "“{{name}}” eklentisi yüklendi.",
  "status.pluginInstallAlreadyInProgress":
    "“{{name}}” eklentisi zaten yükleniyor veya yükseltiliyor.",
  "status.pluginInstallFailedWithReason":
    "“{{name}}” eklentisi yüklenemedi: {{reason}}",
  "status.pluginRevertedToBundled":
    "“{{name}}” eklentisi paketle gelen yerleşik sürüme geri döndürüldü.",
  "status.pluginUninstalled": "“{{name}}” eklentisi kaldırıldı.",
  "status.pluginUpgraded": "“{{name}}” eklentisi yükseltildi: v{{version}}.",
  "status.pluginsUpgradeQueued":
    "{{count}} eklenti için yükseltme kuyruğa alındı.",
  "status.pluginAutoUpdateSettingsSaved":
    "Otomatik eklenti güncelleme ayarı kaydedildi.",
  "status.pluginToggled": "“{{name}}” eklentisi: {{state}}.",
  "status.catalogRefreshed": "Eklenti kataloğu yenilendi.",
  "form.indexerNamePlaceholder": "Newznab indeksleyicim",
  "form.indexerRateLimitSeconds": "Sorgular arasındaki en az saniye",
  "form.indexerRateLimitSecondsPlaceholder": "Gecikme yok",
  "form.indexerRateLimitSecondsInvalid":
    "Sorgular arasındaki en az saniye bir tam sayı olmalı ya da gecikme olmaması için boş bırakılmalıdır.",
  "form.indexerMaxQueriesPerMinute": "Dakika başına en fazla sorgu",
  "form.indexerMaxQueriesPerMinutePlaceholder": "Sınır yok",
  "form.indexerMaxQueriesPerMinuteInvalid":
    "Dakika başına en fazla sorgu en az 1 olan bir tam sayı olmalı ya da sınır olmaması için boş bırakılmalıdır.",
  "form.indexerMaxRequestsPerMonth": "Ay başına en fazla istek",
  "form.indexerMaxGrabsPerMonth": "Ay başına en fazla alma",
  "form.indexerMonthlyLimitPlaceholder": "Sınır yok",
  "form.indexerMonthlyLimitHelp":
    "Yalnızca bu Scryer kurulumunun gördüğü trafiği sayar. Bir alma, sürüm getirilmeden önce ayrılır ve sonucu belirsizse sayılmış kalır. Sınırlar her ayın ilk günü 00:00 UTC'de sıfırlanır.",
  "form.indexerMaxRequestsPerMonthInvalid":
    "Ay başına en fazla istek en az 1 olan bir tam sayı olmalı ya da sınır olmaması için boş bırakılmalıdır.",
  "form.indexerMaxGrabsPerMonthInvalid":
    "Ay başına en fazla alma en az 1 olan bir tam sayı olmalı ya da sınır olmaması için boş bırakılmalıdır.",
  "form.providerTypePlaceholder": "Sağlayıcı türü",
  "form.subtitleProviderValidation": "Ad ve sağlayıcı türü gerekli.",
  "form.subtitleProviderFacetsRequired":
    "En az bir içerik türü seçin. Scryer hiç içerik türü olmayan bir sağlayıcıda asla arama yapmaz.",
  "form.apiKeyInputPlaceholder": "api anahtarı",
  "form.apiKeyStoredPlaceholder": "kayıtlı (korumak için boş bırakın)",
  "form.usernamePlaceholder": "kullanıcı adı",
  "form.passwordPlaceholder": "parola",
  "form.newPasswordPlaceholder": "yeni parola",
  "form.indexerValidation": "Ad, sağlayıcı türü ve temel URL gerekli.",
  "qualityProfile.noProfilesFound": "Profil bulunamadı.",
  "qualityProfile.createNewProfile": "Yeni kalite profili oluştur",
  "qualityProfile.editProfile": "Kalite profilini düzenle",
  "qualityProfile.confirmDiscardTitle":
    "Geçerli kalite profili düzenlemeleri atılsın mı?",
  "qualityProfile.confirmDiscardDescription":
    "Geçerli kalite profili düzenlemeleriniz kaybolacak.",
  "qualityProfile.profileNameLabel": "Profil adı",
  "qualityProfile.qualityTiersAndArchival":
    "Kalite düzeyleri ve arşiv kalitesi",
  "qualityProfile.qualityPreference": "Kalite tercihi",
  "qualityProfile.qualityPreferenceHelp":
    "En yüksek tercih önce. Sürümler, karar sırasının kalite düzeyi adımında bu sıraya göre karşılaştırılır. Yeni düzeyler en düşük tercihle eklenir.",
  "qualityProfile.moveQualityTierUp": "Yukarı taşı: {{value}}",
  "qualityProfile.moveQualityTierDown": "Aşağı taşı: {{value}}",
  "qualityProfile.dragQualityTier":
    "Yeniden sıralamak için sürükleyin: {{value}}",
  "qualityProfile.noQualityTiersSelected": "Kalite düzeyi seçilmedi.",
  "qualityProfile.removeQualityTier": "Kalite düzeyini kaldır: {{value}}",
  "qualityProfile.addQualityTier": "Seçime ekle: {{value}}",
  "qualityProfile.availableQualityTiers": "Kullanılabilir kalite düzeyleri",
  "qualityProfile.allQualityTiersSelected":
    "Bilinen tüm kalite düzeyleri seçildi.",
  "qualityProfile.archivalQuality": "Arşiv kalitesi",
  "qualityProfile.archivalQualityInfo":
    "Uzun süreli saklama için tutulacak kalite düzeyi. Henüz arşiv kalitesinde bir sürüm yoksa Scryer önce daha yüksek bir kaliteyi indirebilir, ardından arşiv kalitesindeki sürüm bulunduğunda onu değiştirir.",
  "qualityProfile.qualityTiers": "Kalite düzeyleri",
  "qualityProfile.allowHdr": "HDR",
  "qualityProfile.detectedHdrAllowed": "HDR'ye izin verilir",
  "qualityProfile.detectedHdrAllowedInfo":
    "HDR olarak algılanan sürümlere (HDR10, HLG, Dolby Vision vb.) izin ver. Not: birçok sürüm adı HDR'yi açıkça içermez, bu yüzden bu ayar HDR sürümlerinin filtreleneceğini garanti etmez.",
  "qualityProfile.allowUnknownQuality": "Bilinmeyen kaliteye izin verilir",
  "qualityProfile.allowUnknownQualityInfo":
    "Kalitesi ayrıştırıcı kurallarıyla belirlenemeyen sürümlere izin ver. Alışılmadık kodlamalarda yardımcı olabilir, ancak güveni daha düşük eşleşmelere izin verebilir.",
  "qualityProfile.dolbyVisionAllowed": "Dolby Vision",
  "qualityProfile.dolbyVisionInfo":
    "Dolby Vision sürümlerine izin ver. Bazı ekranlar Dolby Vision içeriğini doğru gösteremez, bu yüzden bu herkes için istenmeyebilir.",
  "qualityProfile.preferRemux": "Remux tercih edilir",
  "qualityProfile.preferRemuxInfo":
    "Remux'lar fiziksel medyanın tam kaliteli kopyalarıdır. Bu daha çok Audiophile kişiliğiyle yararlıdır.",
  "qualityProfile.allowBdDisk": "BD disk",
  "qualityProfile.allowBdDiskInfo":
    "BD/disk görüntüsü sürümlerinin (ISO/Blu-ray disk tarzı sürümler) profili geçmesine izin ver.",
  "qualityProfile.allowDv": "Dolby Vision",
  "qualityProfile.allowUpgrades": "Yükseltmelere izin verilir",
  "qualityProfile.allowUpgradesInfo":
    "Yönetilen kopyaların sonradan daha iyi bir eşleşmeyle değiştirilmesine izin ver, ancak hiçbir zaman seçili arşiv kalitesinin üstüne çıkılmaz.",
  "qualityProfile.sourceAllowlist": "Kaynaklar",
  "qualityProfile.videoCodecAllowlist": "Video kodekleri",
  "qualityProfile.audioCodecAllowlist": "Ses kodekleri",
  "qualityProfile.sourceAllowlistInfo":
    "Yalnızca seçili kaynak değerlerinden biriyle (örneğin WEB-DL, HDTV) eşleşen sürümlere izin ver.",
  "qualityProfile.sourceBlocklistDefault":
    "Varsayılan olarak hiçbir kaynak engellenmez.",
  "qualityProfile.videoCodecAllowlistInfo":
    "Yalnızca bu video kodeklerinden biriyle kodlanmış sürümlere izin ver.",
  "qualityProfile.videoCodecBlocklistDefault":
    "Varsayılan olarak engellenen video kodeki yok.",
  "qualityProfile.audioCodecAllowlistInfo":
    "Yalnızca eşleşen ses kodeklerine sahip sürümlere izin ver.",
  "qualityProfile.audioCodecBlocklistDefault":
    "Varsayılan olarak engellenen ses kodeki yok.",
  "qualityProfile.noSelectedItems": "Hiçbiri seçilmedi.",
  "qualityProfile.aboutSection": "Hakkında: {{title}}",
  "qualityProfile.useDefaultQualityFallback":
    "Varsayılan kalite yedeğini kullan",
  "qualityProfile.defaultCategoryProfiles": "Varsayılan kategori profilleri",
  "qualityProfile.scoringAndPreferences": "Puanlama ve tercihler",
  "qualityProfile.scoringAndPreferencesInfo":
    "Sürümlerin nasıl sıralanıp filtreleneceğini denetleyin. Bir puanlama kişiliği, tercihler ve yükseltme davranışı ayarlayın.",
  "qualityProfile.facetPersonaUseDefault": "Varsayılanı kullan",
  "qualityProfile.scoringPersona": "Puanlama kişiliği",
  "qualityProfile.scoringPersonaInfo":
    "Farklı sürüm niteliklerini önceliklendiren hazır puanlama ağırlıkları. Çoğu kullanıcı için Dengeli önerilir.",
  "qualityProfile.personaBalanced": "Dengeli",
  "qualityProfile.personaAudiophile": "Audiophile",
  "qualityProfile.personaEfficient": "Verimli",
  "qualityProfile.personaCompatible": "Uyumlu",
  "qualityProfile.scoringOverrides": "Puanlama geçersiz kılmaları",
  "qualityProfile.scoringOverridesInfo":
    "Seçili kişilikten bağımsız olarak belirli puanlama davranışlarını geçersiz kılın. Kişiliğin ayarını kullanmak için 'Varsayılan' olarak bırakın.",
  "qualityProfile.overrideAllowX265Non4k": "4K dışında x265'e izin ver",
  "qualityProfile.overrideAllowX265Non4kInfo":
    "4K altındaki çözünürlüklerde x265/HEVC ile kodlanmış sürümlere izin ver. Bazı cihazlar düşük çözünürlüklerde x265 ile zorlanır.",
  "qualityProfile.overrideBlockDvNoFallback": "Yedeksiz DV'yi engelle",
  "qualityProfile.overrideBlockDvNoFallbackInfo":
    "HDR10 yedek katmanı olmayan Dolby Vision sürümlerini engelle; bunlar DV desteklemeyen ekranlarda yeşil/mor görünebilir.",
  "qualityProfile.overridePreferCompact": "Kompakt kodlamaları tercih et",
  "qualityProfile.overridePreferCompactInfo":
    "Daha küçük, bant genişliği açısından verimli kodlamaları ödüllendir. Sınırlı depolama veya yavaş bağlantılar üzerinden akış için yararlıdır.",
  "qualityProfile.overridePreferLossless": "Kayıpsız sesi tercih et",
  "qualityProfile.overridePreferLosslessInfo":
    "Kayıpsız ses parçaları (TrueHD, FLAC, DTS-HD MA) olan sürümlere ek puan ver.",
  "qualityProfile.overrideBlockUpscaled":
    "Yapay zekâyla büyütülmüşleri engelle",
  "qualityProfile.overrideBlockUpscaledInfo":
    "Yapay zekâyla ölçeği büyütülmüş sürümleri engelle. Bu sürümlerde sık sık bozulmalar olur ve gerçek doğal çözünürlükte değildirler.",
  "qualityProfile.cutoffTier": "Kalite sınırı düzeyi",
  "qualityProfile.cutoffTierInfo":
    "Bu kalite düzeyi (veya daha iyisi) alındığında yükseltmeyi durdur. Gereksiz yeniden indirmeleri önler.",
  "qualityProfile.cutoffNone": "Kalite sınırı yok",
  "qualityProfile.minScoreToGrab": "Almak için en düşük puan",
  "qualityProfile.minScoreToGrabInfo":
    "Yalnızca bu eşikte veya üstünde puan alan sürümleri al. En düşük değer olmaması için boş bırakın.",
  "qualityProfile.minScorePlaceholder": "En düşük değer yok",
  "qualityProfile.confirmDeleteTitle": "Kalite profilini sil",
  "qualityProfile.confirmDeleteDescription":
    "“{{name}}” kalite profilini silmek istediğinizden emin misiniz? Bu işlem geri alınamaz.",
  "qualityProfile.deleteDisabledInUse":
    "Bu profil kullanımda. Silmeden önce onu tüm yapımlardan ve kategori varsayılanlarından kaldırın.",
  "episode.details": "Ayrıntılar",
  "episode.search": "Ara",
  "episode.blocklist": "Engellenenler listesi",
  "episode.overview": "Genel bakış",
  "episode.fileOnDisk": "Diskteki dosya",
  "episode.airDate": "Yayın tarihi",
  "episode.numberLabel": "Bölüm",
  "episode.quality": "Kalite",
  "episode.missing": "Eksik",
  "episode.noBlockedReleases":
    "Bu bölüm için kaydedilmiş engellenen sürüm yok.",
  "episode.untitledRelease": "Başlıksız sürüm",
  "episode.filler": "Dolgu",
  "episode.recap": "Özet",
  "episode.titleTba": "Belirsiz",
  "episode.special": "Özel",
  "episode.ova": "OVA",
  "episode.ona": "ONA",
  "episode.alternate": "Alternatif",
  "seasonSection.seasonSearchResults": "{{season}} arama sonuçları",
  "seasonSection.noEpisodeRecords": "Bu sezon için bölüm kaydı yok.",
  "seriesOverview.selectColumn": "Seç",
  "seriesOverview.layoutSeasonOther": "Diğer bölümler",
  "seriesOverview.officialEpisodeNumber": "Resmi numara: {{number}}",
  "seriesOverview.selectEpisodeForDelete": "Seç: {{name}}",
  "seriesOverview.selectSeasonForDelete": "Tüm bölümleri seç: {{name}}",
  "seriesOverview.deleteSelectedEpisodeFiles": "Seçili {{count}} öğeyi sil",
  "seriesOverview.deleteEpisodeFilesTitle": "Seçili bölüm dosyalarını sil",
  "seriesOverview.deleteEpisodeFilesDescription":
    "Bu işlem seçili bölümlerin diskteki dosyalarını kalıcı olarak siler. Bölüm kayıtları korunur.",
  "seriesOverview.deleteEpisodeFilesSummary":
    "{{episodes}} bölümde {{files}} dosya",
  "seriesOverview.deleteEpisodeFilesPreviewFailures":
    "{{count}} dosya önizlenemedi ve silinmeleri başarısız olabilir.",
  "mediaFile.pendingScan": "Tarama bekliyor",
  "mediaFile.scanFailed": "Tarama başarısız",
  "mediaFile.reviewRequired": "İnceleme gerekli",
  "mediaFile.discReviewInventory":
    "Son incelemedeki başlıklar. Kayıtlı seçim ve bölüm eşlemeleri, doğrulanmış bir seçimi kaydedene kadar yerinde kalır.",
  "scoring.current": "Geçerli puan",
  "scoring.score": "Puan",
  "scoring.previous": "Önceki puan",
  "scoring.change": "Değişiklik",
  "scoring.decision": "Karar",
  "scoring.manualOverride": "Elle seçim",
  "scoring.needsRefresh": "Yenilenmeli",
  "scoring.timeSensitive": "Zamana bağlı",
  "scoring.customRule": "Özel kural",
  "scoring.systemRule": "Sistem kuralı",
  "scoring.rejected": "Reddedildi",
  "scoring.refreshOne": "Puanı yenile",
  "scoring.refreshSelected": "Puanları yenile",
  "scoring.refreshFailed":
    "Puanlar yenilenemedi. Seçiminizi ve izinlerinizi denetleyin.",
  "mediaFile.primary": "Birincil",
  "mediaFile.additional": "Ek",
  "mediaFile.makePrimary": "Birincil yap",
  "mediaFile.audioCount": "{{count}} ses",
  "mediaFile.commentary": "Yorum",
  "mediaFile.audioDescription": "Sesli betimleme",
  "mediaFile.hearingImpaired": "İşitme engelli",
  "mediaFile.program": "Program {{id}}",
  "mediaFile.discTitle": "Disk oynatma başlığı",
  "mediaFile.discReviewAction": "Disk ilgi bekliyor",
  "mediaFile.discOutcomeAutomatic":
    "Oynatılan başlık {{id}} ({{duration}}); en uzun eksiksiz başlık olarak otomatik seçildi.",
  "mediaFile.discOutcomeManual":
    "Oynatılan başlık {{id}} ({{duration}}); sizin tarafınızdan seçildi. Bu disk için otomatik seçim kapalı.",
  "mediaFile.discOutcomeUnselected":
    "Oynatılabilir bir başlık seçilemedi. Aşağıdan birini seçin.",
  "mediaFile.discOutcomeIncomplete":
    "Seçilen başlığın incelemesi tamamlanmadı ({{status}}). Eksiksiz bir başlık seçin veya dosyayı yeniden denetleyin.",
  "mediaFile.discChooseTitle": "Hangi başlık oynatılsın",
  "mediaFile.discAutomaticCurrent": "Şu anda başlık {{id}}",
  "mediaFile.discTitleChapterCount": "{{count}} bölüm",
  "mediaFile.discTitleAudioCount": "{{count}} ses parçası",
  "mediaFile.discTitleNotSelectable": "İnceleme: {{status}}",
  "mediaFile.discTitleMissing": "Artık diskte değil",
  "mediaFile.discPlaying": "Oynatılıyor",
  "mediaFile.discUseTitle": "Bu başlığı kullan",
  "mediaFile.discStreamsAndChapters": "Akışlar ve bölümler",
  "mediaFile.discTechnicalDetails": "Teknik ayrıntılar",
  "mediaFile.discTitleIdentity": "Başlık {{id}}",
  "mediaFile.discInspectTitles": "Başlık akışlarını ve bölümlerini incele",
  "mediaFile.discAngleInventory":
    "{{count}} açı. Medya incelemesi, varsa ilk açıyı kapsar.",
  "mediaFile.discTitleAliases": "Eşdeğer başlık kimlikleri: {{ids}}",
  "mediaFile.discTitleBudgetExhausted":
    "Bu başlığın incelemesi yoklama bütçesine ulaştı.",
  "mediaFile.discTitleStreams": "Başlık akışları",
  "mediaFile.discTitleStreamsUnknown":
    "Bu başlık için akış üst verisi kurtarılamadı.",
  "mediaFile.discTitleChapters": "Başlık bölümleri",
  "mediaFile.discTitleChaptersUnknown":
    "Bu başlık için bölüm üst verisi kurtarılamadı.",
  "mediaFile.discChapterIdentity": "Bölüm {{id}}",
  "mediaFile.discEpisodeMapping": "Disk başlıklarını bölümlere eşle",
  "mediaFile.discMappingScope":
    "Hazırlanmış her oynatma başlığı için bir bölüm seçin. Eşlenmemiş başlıklar bölümleri kullanılabilir yapmaz. ISO tek bir dosya olarak kalır.",
  "mediaFile.discMappingSave": "Bölüm eşlemelerini kaydet",
  "mediaFile.discMappingFailed": "Bölüm eşlemeleri kaydedilemedi",
  "mediaFile.discMappingLoading": "Bölümler yükleniyor…",
  "mediaFile.discMappingNone": "Bölüm yok",
  "mediaFile.discAutomatic": "Otomatik: en uzun geçerli başlık",
  "mediaFile.discSaving": "Başlık inceleniyor…",
  "mediaFile.discSelectionFailed": "Disk başlığı seçimi kaydedilemedi",
  "mediaFile.analysisHeading": "Medya incelemesi: {{status}}",
  "mediaFile.analysisLatestInspection": "Son inceleme: {{status}} ({{time}})",
  "mediaFile.analysisPreviousRetained": "Önceki kayıtlı inceleme korunuyor.",
  "mediaFile.analysisNoneSaved": "Bu dosya için kaydedilmiş inceleme yok.",
  "mediaFile.analysisBudgetExhausted": "İnceleme bütçesi tükendi.",
  "mediaFile.analysisSummary":
    "Süre {{duration}} · genel {{overall}} · video {{video}}",
  "mediaFile.analysisBudgetStopped": "İnceleme yoklama bütçesinde durdu.",
  "mediaFile.analysisProgram": "Program {{id}}",
  "mediaFile.analysisProgramStreams": "akışlar {{ids}}",
  "mediaFile.analysisSelected": "seçili",
  "mediaFile.analysisChapters": "Bölümler",
  "mediaFile.analysisAttachments": "Ekler",
  "mediaFile.analysisUnknownType": "bilinmeyen tür",
  "mediaFile.analysisBytes": "{{count}} bayt",
  "mediaFile.analysisCaptionService":
    "{{standard}} altyazı hizmeti {{number}} · {{language}}",
  "mediaFile.analysisUnknownLanguage": "bilinmeyen dil",
  "mediaFile.streamUnknownCodec": "bilinmeyen kodek",
  "mediaFile.streamLanguage": "Dil",
  "mediaFile.streamProfileLevel": "Profil / düzey",
  "mediaFile.streamBitrate": "Bit hızı",
  "mediaFile.streamEstimatedBitrate": "Tahmini bit hızı",
  "mediaFile.streamDimensions": "Boyutlar",
  "mediaFile.streamPixelFormat": "Piksel biçimi / derinlik",
  "mediaFile.streamFieldOrder": "Alan sırası",
  "mediaFile.streamAspectRotation": "En boy / döndürme",
  "mediaFile.streamDeclaredFrameRate": "Bildirilen kare hızı",
  "mediaFile.streamObservedFrameRate": "Gözlenen kare hızı",
  "mediaFile.streamVfrUnknown": "değişken kare hızı bilinmiyor",
  "mediaFile.streamVfrObserved": "değişken kare hızı gözlendi",
  "mediaFile.streamVfrNotObserved": "sabit kare hızı",
  "mediaFile.streamHdr": "HDR sinyalleri",
  "mediaFile.streamNoHdr": "yok",
  "mediaFile.streamColor": "Renk primerleri / aktarım / matris",
  "mediaFile.streamContentLight": "MaxCLL / MaxFALL",
  "mediaFile.streamMasteringLuminance": "Mastering parlaklığı",
  "mediaFile.streamDolbyVision": "Dolby Vision profili / uyumluluk",
  "mediaFile.streamChannels": "Kanallar / düzen",
  "mediaFile.streamSampleRate": "Örnekleme hızı / biçim",
  "mediaFile.streamSampleDepth": "Örnek derinliği",
  "mediaFile.streamUnknownLayout": "bilinmeyen düzen",
  "mediaFile.diagnose": "Yapısal başlıkları incele",
  "mediaFile.diagnosing": "Başlıklar inceleniyor…",
  "mediaFile.diagnosticsFailed": "Bu dosya incelenemedi",
  "mediaFile.diagnosticsScope":
    "Sınırlı başlık örneklemesi her paketi ya da çözülmüş görüntü ve ses içeriğini doğrulamaz.",
  "mediaFile.diagnosticsRead":
    "{{milliseconds}} ms içinde {{bytes}} bayt okundu",
  "mediaFile.diagnosticsSamples":
    "{{packets}} aktarım paketi ve {{frames}} kare başlığı örneklendi",
  "mediaFile.diagnosticsCoverage":
    "Kaynak baytlarının %{{percent}} kadarı incelendi",
  "mediaFile.diagnosticsRanges": "İncelenen bayt aralıkları",
  "mediaFile.diagnosticsTruncated":
    "Rapor sınırına ulaşıldığı için bazı aralıklar veya uyarılar atlandı.",
  "mediaFile.subtitleCount": "{{count}} altyazı",
  "mediaFile.delete": "Dosyayı sil",
  "mediaFile.markBad": "Kötü olarak işaretle",
  "mediaFile.markBadFile": "Kötü olarak işaretle: {{file}}",
  "mediaFile.numberedVersion": "Dosya sürümü {{number}}",
  "mediaFile.markBadDescription":
    "Kötü olarak bildir: {{file}}. Sonrasında ne olacağına bildirim kuralları veya bir yönetici karar verir.",
  "mediaFile.markBadOnly": "Yalnızca kötü olarak işaretle",
  "mediaFile.markBadOnlyHint":
    "Dosyayı diskte tut ve kötü olarak işaretle, böylece aynı dosya bu yapım için yeniden içe aktarılmaz.",
  "mediaFile.markBadDeleteSearch": "Kötü olarak işaretle, sil ve ara",
  "mediaFile.markBadDeleteSearchHint":
    "Ayrıca bir yöneticiden dosyayı silmesini ve yerine geçecek birini aramasını iste.",
  "mediaFile.markBadReason": "Bu dosyanın sorunu ne?",
  "mediaIssue.reasonLabel": "Neden",
  "mediaIssue.reason.corrupted": "Oynatılmıyor veya bozuk oynatılıyor",
  "mediaIssue.reason.wrongContent": "Yanlış film veya bölüm",
  "mediaIssue.reason.wrongLanguage": "Yanlış ses dili",
  "mediaIssue.reason.audioOutOfSync": "Ses senkronize değil",
  "mediaIssue.reason.poorQuality": "Kalitesinin gösterdiğinden çok daha kötü",
  "mediaIssue.reason.other": "Başka bir şey",
  "mediaFile.submitBadReport": "Bildirimi gönder",
  "mediaFile.markBadSubmitted": "Kötü medya bildirimi gönderildi",
  "mediaFile.markBadApplied": "Dosya kötü olarak işaretlendi",
  "mediaFile.markBadDeleting":
    "Dosya kötü olarak işaretlendi. Siliniyor ve yerine geçecek biri aranıyor.",
  "mediaFile.markBadSubmitFailed":
    "Bildirim gönderilemedi. Bu sürümün hâlâ kullanılabilir olduğunu denetleyip yeniden deneyin.",
  "mediaIssue.reviewTitle": "Kötü medya incelemesi",
  "mediaIssue.reviewHint":
    "Kötü olarak işaretlenen bir dosyanın işareti, yapımının engellenen sürümlerinden kaldırılabilir.",
  "mediaIssue.library": "Kitaplık",
  "mediaIssue.reviewStatus": "İnceleme durumu",
  "mediaIssue.pending": "İnceleme bekliyor",
  "mediaIssue.approved": "Kabul edildi",
  "mediaIssue.rejected": "Reddedildi",
  "mediaIssue.canceled": "İptal edildi",
  "mediaIssue.allReports": "Tüm bildirimler",
  "mediaIssue.noPending": "Bu kitaplıkta inceleme bekleyen bildirim yok.",
  "mediaIssue.noReports": "Bu kitaplıkta kötü medya bildirimi yok.",
  "mediaIssue.reportsFailed":
    "Bildirimler yüklenemedi. Yeniden denemek için yenileyin.",
  "mediaIssue.previousPage": "Önceki sayfa",
  "mediaIssue.nextPage": "Sonraki sayfa",
  "mediaIssue.viewReport": "Bildirimi görüntüle",
  "mediaIssue.hideReport": "Bildirimi gizle",
  "mediaIssue.episodes": "Bölümler",
  "mediaIssue.requestedAction": "İstenen eylem",
  "mediaIssue.approvedAction": "Uygulanan eylem",
  "mediaIssue.executionError": "Yürütme hatası",
  "mediaIssue.notStarted": "Başlatılan eylem yok",
  "mediaIssue.blocked": "Kötü olarak işaretlendi",
  "mediaIssue.deleting": "Siliniyor",
  "mediaIssue.deleteFailed": "Silme başarısız oldu",
  "mediaIssue.noEligibleRelease": "Uygun yedek sürüm yok",
  "mediaIssue.downloadQueued": "Yedek indirme kuyruğa alındı",
  "mediaIssue.replacementImported": "Yedek içe aktarıldı",
  "mediaIssue.searching": "Yedek aranıyor",
  "mediaIssue.delete": "Sil",
  "mediaIssue.deleteTitle": "Bu dosya silinip yeniden aransın mı?",
  "mediaIssue.deleteHint":
    "Dosya kötü olarak işaretlenir ve indirme klasöründe kalan kopyalarla birlikte silinir. Ardından Scryer yerine geçecek birini arar.",
  "mediaIssue.deleteRecycleHint":
    "Dosya kötü olarak işaretlenir ve indirme klasöründe kalan kopyalarla birlikte geri dönüşüm kutusuna taşınır. Ardından Scryer yerine geçecek birini arar.",
  "mediaIssue.deletePermanentHint":
    "Geri dönüşüm kutusu kapalı. Dosya kötü olarak işaretlenir ve indirme klasöründe kalan kopyalarla birlikte kalıcı olarak silinir. Ardından Scryer yerine geçecek birini arar.",
  "mediaIssue.deleteAndSearch": "Sil ve ara",
  "mediaIssue.markBadKeepFile": "Kötü olarak işaretle, dosyayı tut",
  "mediaIssue.markBadTitle": "Bu dosya kötü olarak işaretlensin mi?",
  "mediaIssue.markBadHint":
    "Dosya diskte kalır. Aynı dosya bu yapım için yeniden içe aktarılmaz.",
  "mediaIssue.rejectTitle": "Bu bildirim reddedilsin mi?",
  "mediaIssue.hardLinkedPair":
    "Bu dosya indirme klasöründeki kopyasına sabit bağlantılı, bu yüzden her iki ad da aynı veriyi gösteriyor. Silmek alanı yalnızca her iki ad da kaldırılırsa boşaltır. Her iki adı da silin veya iptal edin.",
  "mediaIssue.deleteBothNames": "Her iki adı da sil",
  "mediaIssue.unexpectedPreviewScope":
    "Önizleme tam olarak tek bir medya dosyasını belirlemiyor, bu yüzden bu dosya silinemez.",
  "mediaIssue.reviewSaved":
    "İnceleme kaydedildi. Yürütme durumunu görmek için Tüm bildirimler'e geçin.",
  "mediaIssue.recycleBinUnavailable":
    "Geri dönüşüm kutusu açık ancak kullanılamıyor, bu yüzden hiçbir şey silinmedi. Ayarlarını denetleyin ya da dosyayı kötü olarak işaretleyip tutun.",
  "mediaIssue.remediationUnavailable":
    "Bu bildirim seçili eylem için uygun değil.",
  "mediaIssue.reportedFileChanged":
    "Bildirilen dosya artık bildirimle eşleşmiyor. Geçerli dosya için yeni bir bildirim isteyin.",
  "mediaIssue.reject": "Reddet",
  "mediaIssue.rejectHint":
    "Dosya kötü olarak işaretlenmez ve diskte hiçbir şey değişmez.",
  "subtitle.batchProgress":
    "Altyazılar aranıyor: {{completed}} / {{total}} işlendi.",
  "subtitle.batchCompleted":
    "Altyazı araması bitti: {{downloaded}} indirildi, {{warnings}} öğede uyarı var.",
  "subtitle.batchRunFailed":
    "Altyazı araması başarısız oldu. İş ayrıntılarını denetleyip yeniden deneyin.",
  "subtitle.batchSearch": "Altyazı ara",
  "subtitle.batchQueued": "Altyazı araması arka planda kuyruğa alındı.",
  "subtitle.batchFailed": "Altyazı araması kuyruğa alınamadı.",
  "subtitle.batchSelectionInvalid":
    "Aynı diziden bir ile 1000 arasında bölüm seçin.",
  "subtitle.batchLanguagesRequired":
    "Aramadan önce istenen altyazı dillerini yapılandırın.",
  "subtitle.batchAlreadyRunning":
    "Bir bölüm altyazı toplu işlemi zaten çalışıyor.",
  "subtitle.search": "Altyazı ara",
  "subtitle.searching": "Aranıyor...",
  "subtitle.download": "İndir",
  "subtitle.downloading": "İndiriliyor...",
  "subtitle.noResults": "Altyazı bulunamadı",
  "subtitle.score": "Puan",
  "subtitle.scoreWithValue": "Puan: {{score}}",
  "subtitle.hearingImpaired": "İE",
  "subtitle.forced": "Zorunlu",
  "subtitle.aiTranslated": "YZ",
  "subtitle.machineTranslated": "Makine",
  "subtitle.external": "Harici",
  "subtitle.manualSearch": "Elle arama",
  "subtitle.providersRequiredTitle": "Altyazı sağlayıcısı gerekli",
  "subtitle.providersRequiredBody":
    "Altyazı aramadan önce en az bir altyazı sağlayıcısı ekleyip etkinleştirin.",
  "subtitle.providersRequiredAction": "Altyazı sağlayıcılarını aç",
  "subtitle.providerUnavailableTitle": "Altyazı hizmeti kullanılamıyor",
  "subtitle.providerUnavailableBody":
    "Altyazı hizmeti şu anda bu dosya için kullanılamıyor.",
  "subtitle.subtitlesDisabledTitle": "Altyazı indirmeleri kapalı",
  "subtitle.subtitlesDisabledBody":
    "Altyazı aramadan önce altyazı ayarlarından altyazı indirmelerini açın.",
  "subtitle.blocklist": "Engelle",
  "subtitle.blocklisted": "Altyazı engellenenler listesine eklendi",
  "subtitle.deleted": "Altyazı silindi",
  "subtitle.onDisk": "Diskte",
  "subtitle.releaseInfo": "Sürüm",
  "subtitle.provider": "Sağlayıcı",
  "subtitle.flags": "İşaretler",
  "subtitle.synced": "Eşitlendi",
  "settings.fillerPolicyLabel": "Dolgu bölüm ilkesi",
  "settings.fillerPolicyDownloadAll": "Tüm bölümleri indir",
  "settings.fillerPolicySkipFiller": "Dolgu bölümleri atla",
  "settings.recapPolicyLabel": "Özet bölüm ilkesi",
  "settings.recapPolicyDownloadAll": "Tüm bölümleri indir",
  "settings.recapPolicySkipRecap": "Özet bölümleri atla",
  "settings.releaseNumberingLabel": "Sürüm numaralandırması",
  "settings.releaseNumberingAuto": "Otomatik",
  "settings.releaseNumberingOfficial": "Resmi sıra",
  "settings.releaseNumberingAlternate": "Alternatif sıra",
  "settings.releaseNumberingDvd": "DVD sırası",
  "settings.releaseNumberingHelper":
    "Sürüm adlarındaki bölüm numaralarının nasıl okunacağı.",
  "settings.libraryNumberingLabel": "Kitaplık numaralandırması",
  "settings.libraryNumberingOfficial": "Resmi sezonlar",
  "settings.libraryNumberingCommunity": "Topluluk sezonları",
  "settings.libraryNumberingSameAsOfficial": "Bu dizi için resmiyle aynı",
  "settings.libraryNumberingSwitchTitle":
    "Dosyaları yeni kitaplık numaralandırmasına göre yeniden adlandır",
  "settings.libraryNumberingSwitched": "Kitaplık numaralandırması değiştirildi",
  "settings.monitorSpecialsLabel": "Özel bölümleri ve OVA'ları takip et",
  "settings.monitorSpecialsDescription":
    "Anime eklerken özel bölümleri ve OVA'ları otomatik olarak takip et",
  "settings.interSeasonMoviesLabel": "Sezonlar arası filmler",
  "settings.interSeasonMoviesDescription":
    "Sezonlar arasındaki kanonik filmler için anlatı girdileri oluştur",
  "settings.monitorFillerMoviesLabel": "Dolgu filmleri takip et",
  "settings.monitorFillerMoviesDescription":
    "Dolgu olarak sınıflandırılan filmleri indirme kuyruğuna dahil et",
  "settings.importModeLabel": "İçe aktarma modu",
  "settings.importModeDescription":
    "Scryer'ın doğrulanmış bir kitaplık içe aktarmasından sonra indirme tarafındaki dosyayı koruyup korumayacağını veya kaldırıp kaldırmayacağını seçin.",
  "settings.importModeHardlinkCopy": "Sabit bağlantı / Kopyala",
  "settings.importModeMove": "Taşı",
  "settings.setPermissionsLinuxLabel": "Unix izinlerini ayarla",
  "settings.setPermissionsLinuxDescription":
    "Unix içe aktarmalarında yapılandırılmış dosya modunu ve grubu uygula. Sayısal gruplar GID olarak değerlendirilir.",
  "settings.fileChmodLabel": "Dosya chmod",
  "settings.folderChmodLabel": "Klasör chmod",
  "settings.chownGroupLabel": "Grup sahibi",
  "settings.fileChmodDeriveFromFolder": "Klasör chmod'undan türet",
  "settings.chmodPresetOwnerWriteEveryoneRead":
    "Sahip yazar, diğer herkes okur",
  "settings.chmodPresetOwnerGroupWriteOtherRead":
    "Sahip ve grup yazar, diğerleri okur",
  "settings.chmodPresetOwnerGroupWrite": "Sahip ve grup yazar",
  "settings.chmodPresetOwnerWriteGroupRead": "Sahip yazar, grup okur",
  "settings.chmodPresetEveryoneWrite": "Herkes yazar",
  "settings.chmodPresetCustom": "Özel",
  "settings.sidecarFilesTitle": "Yan dosyalar",
  "settings.libraryFullHashBackfillTitle": "Arka planda sağlama hesaplama",
  "settings.libraryFullHashBackfillLabel":
    "Dosyaların sağlamasını her gece hesapla",
  "settings.libraryFullHashBackfillDescription":
    "Tam içerik sağlamasını kaydetmek için bu kitaplıktaki her dosyayı bir kez, gece okur. Sürekli uykuda tuttuğunuz disklerdeki kitaplıklar için bunu kapatın; bu durumda bir dosyanın sağlaması yalnızca bir taşıma, içe aktarma veya denetim gerektirdiğinde okunur.",
  "settings.libraryFullHashBackfillDisableTitle":
    "Gece sağlama hesaplama kapatılsın mı?",
  "settings.libraryFullHashBackfillDisableWarning":
    "Bunu devre dışı bırakmak, Scryer'ın belirli dosya taşımalarının %100 güvenli olduğundan emin olma yeteneğini azaltır.",
  "settings.libraryFullHashBackfillDisableConfirm": "Kapat",
  "settings.libraryFullHashBackfillEnabledStatus":
    "Bu kitaplık için gece sağlama hesaplama açıldı.",
  "settings.libraryFullHashBackfillDisabledStatus":
    "Bu kitaplık için gece sağlama hesaplama kapatıldı.",
  "settings.identityStorageTitle": "Kimlik ve depolama",
  "settings.mediaProfilesTitle": "Medya profilleri",
  "settings.mediaProfilesHelp":
    "Kataloğu izlemek için Katalog varsayılanını devral seçeneğinde bırakın ya da kitaplık başına geçersiz kılın. Çözümlenen değer her denetimin altında gösterilir.",
  "settings.importBehaviorTitle": "İçe aktarma davranışı",
  "settings.libraryUnsavedChanges": "Kaydedilmemiş değişiklikler",
  "settings.nfoWriteOnImportLabel": "İçe aktarmada NFO yaz",
  "settings.nfoWriteOnImportDescription":
    "İçe aktarılan medyanın yanına Kodi/Jellyfin/Emby uyumlu .nfo üst veri dosyaları yaz; mevcut bir .nfo dosyasının üzerine asla yazılmaz",
  "settings.plexmatchWriteOnImportLabel": "İçe aktarmada .plexmatch yaz",
  "settings.plexmatchWriteOnImportDescription":
    "Ad tahmini olmadan doğru dizi eşleşmesi için Plex ipucu dosyaları yaz",
  "settings.minAvailabilityLabel": "En düşük kullanılabilirlik",
  "settings.minAvailability.default": "Kitaplık varsayılanını kullan",
  "settings.minAvailability.announced": "Duyuruldu",
  "settings.minAvailability.in_cinemas": "Sinemalarda",
  "settings.minAvailability.released": "Yayınlandı",
  "status.titleRequired": "Başlık gerekli.",
  "status.facetRequired": "Medya türü gerekli.",
  "status.catalogAddSuccess": "Kataloğa eklendi: {{name}}.",
  "status.catalogAddSuccessAutoSearch":
    "Kataloğa eklendi: {{name}}. Otomatik arama kuyruğa alındı.",
  "status.requestSubmitted": "İstek gönderildi: {{name}}.",
  "status.queueSuccess": "Kuyruğa alındı: {{name}}",
  "status.primaryMovieFileUpdated": "Birincil film dosyası güncellendi",
  "status.blocklistEntryCleared": "Engellenen sürüm kaldırıldı",
  "status.episodeFilesDeleteQueued":
    "{{count}} bölüm dosyasının silinmesi kuyruğa alındı",
  "status.episodeFilesDeleted": "{{count}} bölüm dosyası silindi",
  "status.mediaFileDeleteQueued": "Medya dosyasının silinmesi kuyruğa alındı",
  "status.mediaFileDeleted": "Medya dosyası silindi",
  "status.queuedLatest": "En son sürüm kuyruğa alındı: {{name}}",
  "status.nothingFound": "Sonuç bulunamadı.",
  "status.searchingTvdb": "“{{query}}” için TVDB üst verisi aranıyor.",
  "status.foundTvdb": "{{count}} TVDB sonucu bulundu.",
  "status.foundNzb": "{{count}} NZBGeek sonucu bulundu.",
  "status.renamePreviewGenerated":
    "Yeniden adlandırma önizlemesi hazır: {{total}} dosyadan {{renamable}} tanesi yeniden adlandırılabilir.",
  "status.renameQueued":
    "Arka planda yeniden adlandırılıyor; ilerleme Etkinlik'te görünür.",
  "status.releaseMissingCandidateToken":
    "Seçili sürümde doğrulanmış bir aday belirteci eksik.",
  "status.searchResultsExpired":
    "Arama sonuçlarının süresi doldu, lütfen yeniden arayın",
  "status.deleteCatalogConfirm":
    "Katalogdan kaldırılsın mı: {{name}}? Yerel dosyaları da kaldırmak için aşağıdaki seçeneği kullanın.",
  "status.bulkMonitorSuccess": "{{count}} yapım takip ediliyor.",
  "status.bulkMonitorPartial":
    "{{count}} yapım takip ediliyor; {{failed}} başarısız oldu.",
  "status.bulkMonitorFailed": "Seçili yapımlar takip edilemedi.",
  "status.bulkUnmonitorSuccess": "{{count}} yapımın takibi bırakıldı.",
  "status.bulkUnmonitorPartial":
    "{{count}} yapımın takibi bırakıldı; {{failed}} başarısız oldu.",
  "status.bulkUnmonitorFailed": "Seçili yapımların takibi bırakılamadı.",
  "status.bulkTitleUpdateSuccess": "{{count}} yapım güncellendi.",
  "status.bulkTitleUpdatePartial":
    "{{count}} yapım güncellendi; {{failed}} başarısız oldu.",
  "status.bulkTitleUpdateFailed": "Seçili yapımlar güncellenemedi.",
  "status.bulkDeletePreviewFailed":
    "Seçili {{failed}} yapım için silme önizlemesi hazırlanamadı.",
  "status.bulkTitleDeleteFailed": "Seçili yapımlar silinemedi.",
  "status.bulkRenamePreviewFailed":
    "{{failed}} yapım için yeniden adlandırma önizlenemedi.",
  "status.bulkRenameFailed": "Seçili yapımlar yeniden adlandırılamadı.",
  "status.bulkRenameQueued":
    "{{count}} yapım arka planda yeniden adlandırılıyor; ilerleme Etkinlik'te görünür.",
  "status.bulkRenameForbidden":
    "Seçili her kitaplıkta yapımları yeniden adlandırma izniniz yok.",
  "status.titleMatchUpdated": "Eşleşme güncellendi: {{name}}.",
  "status.languageChanged": "Arayüz dili ayarlandı: {{language}}.",
  "status.languageSaveFailed":
    "Dil profilinize kaydedilemedi; diğer tarayıcılar geçerli dillerini korur.",
  "status.catalogViewSaveFailed":
    "Bu düzen profilinize kaydedilemedi; yalnızca bu tarayıcıda geçerli.",
  "status.editingIndexer": "İndeksleyici düzenleniyor: {{name}}",
  "status.editingDownloadClient": "İndirme istemcisi düzenleniyor: {{name}}",
  "status.editingSubtitleProvider":
    "Altyazı sağlayıcısı düzenleniyor: {{name}}",
  "status.deletingUser": "Kullanıcı silinsin mi: {{name}}?",
  "status.deletingUserListsWarning":
    "Bu kullanıcının takip ettiği listeler ve eşitleme geçmişleri de silinir.",
  "status.userDeleted": "Kullanıcı silindi: {{name}}.",
  "status.userLoginEnabled": "Oturum açma etkinleştirildi: {{name}}.",
  "status.userLoginDisabled": "Oturum açma devre dışı bırakıldı: {{name}}.",
  "status.deletingIndexer": "İndeksleyici silinsin mi: {{name}}?",
  "status.deletingSubtitleProvider":
    "Altyazı sağlayıcısı silinsin mi: {{name}}?",
  "status.userRequired": "Kullanıcı adı ve parola gerekli.",
  "status.passwordRequired": "Parola gerekli.",
  "status.failedToCreate": "Öğe oluşturulamadı.",
  "status.failedToDelete": "Öğe silinemedi.",
  "status.failedToLoad": "Veriler yüklenemedi.",
  "status.failedToUpdate": "Öğe güncellenemedi.",
  "status.managePermissionsRequired":
    "İzinleri düzenlemek için İzinleri yönet izni gerekli.",
  "status.indexerCreated": "İndeksleyici kaydedildi.",
  "status.indexerUpdated": "İndeksleyici güncellendi.",
  "status.indexerSynced":
    "Şunun yönettiği indeksleyiciler eşitlendi: {{name}}.",
  "status.mismatchRecoveryQueued":
    "{{count}} uyuşmazlık kurtarma öğesi kuyruğa alındı.",
  "status.titleScanSuccess":
    "Tarama tamamlandı. {{imported}} içe aktarıldı, {{skipped}} atlandı, {{unmatched}} eşleşmedi.",
  "status.titleMonitoringEnabled": "Yapım takibi etkinleştirildi.",
  "status.titleMonitoringDisabled": "Yapım takibi devre dışı bırakıldı.",
  "status.indexerDeleted": "İndeksleyici silindi: {{name}}.",
  "plugins.failure.invalidConfig":
    "Eklenti bu ayarları kullanamadı. Ayarları denetleyip yeniden deneyin.",
  "plugins.failure.authFailed":
    "Hizmet oturum açma bilgilerini reddetti. API anahtarını, kullanıcı adını veya parolayı denetleyin.",
  "plugins.failure.rateLimited":
    "Hizmet Scryer'dan yavaşlamasını istedi. Biraz sonra yeniden deneyin.",
  "plugins.failure.upstreamUnavailable":
    "Hizmete ulaşılamadı veya yanıt vermedi. Adresi denetleyip yeniden deneyin.",
  "plugins.failure.unsupported": "Eklenti bunu desteklemiyor.",
  "plugins.failure.temporary":
    "Eklenti geçici bir sorunla karşılaştı. Biraz sonra yeniden deneyin.",
  "plugins.failure.permanent":
    "İstek tamamlanamadı. Bir şey değişene kadar yeniden denemek işe yaramaz.",
  "plugins.failure.hostFailure":
    "Eklenti beklenmedik şekilde durdu. Ayrıntılar Scryer günlüğünde.",
  "plugins.failure.timedOut": "Eklentinin yanıt vermesi çok uzun sürdü.",
  "plugins.failure.resourceLimit": "Eklentinin belleği tükendi.",
  "plugins.failure.withDetail": "{{reason}} Ayrıntılar: {{detail}}",
  "plugins.failure.invalidUsernamePassword":
    "Hizmet kullanıcı adını veya parolayı reddetti. İkisini de denetleyip yeniden deneyin.",
  "plugins.failure.invalidApiKey":
    "Hizmet API anahtarını reddetti. Anahtarı denetleyip yeniden deneyin.",
  "plugins.failure.invalidPasskey":
    "Hizmet passkey'i reddetti. Passkey'i denetleyip yeniden deneyin.",
  "plugins.failure.invalidCookie":
    "Hizmet oturum çerezini reddetti. Tarayıcınızdan yeni bir çerez kopyalayıp yeniden deneyin.",
  "plugins.failure.captchaRequired":
    "Hizmet bir CAPTCHA istiyor. Web sitesinde bir kez oturum açın, ardından yeniden deneyin.",
  "plugins.failure.twoFactorRequired":
    "Hizmet bu oturum açma için iki faktörlü bir kod gerektiriyor. Bunun yerine bir API anahtarı veya uygulama parolası kullanın.",
  "plugins.failure.accountBanned":
    "Hizmet bu hesabı yasakladı. Çözmek için hizmetle iletişime geçin.",
  "plugins.failure.accountDisabled":
    "Hizmet bu hesabı devre dışı bıraktı. Hizmetin web sitesinde hesabı denetleyin.",
  "plugins.failure.endpointNotFound":
    "Hizmet bu adreste bulunamadı. URL'yi ve temel yolu denetleyin.",
  "plugins.failure.tlsError":
    "Hizmete güvenli bağlantı başarısız oldu. Adresi ve sertifikasını denetleyin.",
  "plugins.failure.invalidResponse":
    "Hizmet, eklentinin okuyamadığı bir yanıt gönderdi. Adresin doğru hizmeti gösterdiğini denetleyin.",
  "plugins.failure.quotaExceeded":
    "Hesap hizmetteki kotasını doldurdu. Sıfırlanmasını bekleyin veya sınırı yükseltin.",
  "plugins.failure.itemNotFound": "Bu öğe artık hizmette yok.",
  "plugins.failure.downloadRejected":
    "İndirme istemcisi bu indirmeyi reddetti.",
  "plugins.failure.pathNotWritable":
    "Eklenti yapılandırılmış klasöre yazamadı. Klasörün var olduğunu ve yazılabilir olduğunu denetleyin.",
  "plugins.failure.unknown": "Eklenti bir sorun bildirdi: {{code}}.",
  "status.testingIndexerConnection": "Bağlantı test ediliyor…",
  "status.indexerConnectionTestPassed": "İndeksleyici bağlantı testi başarılı.",
  "status.indexerConnectionTestFailed":
    "İndeksleyici bağlantı testi başarısız oldu.",
  "status.testingSubtitleProviderConnection":
    "Altyazı sağlayıcısı bağlantısı test ediliyor…",
  "status.subtitleProviderConnectionTestPassed":
    "Altyazı sağlayıcısı bağlantı testi başarılı.",
  "status.subtitleProviderConnectionTestFailed":
    "Altyazı sağlayıcısı bağlantı testi başarısız oldu.",
  "status.ruleCreated": "Kural kaydedildi.",
  "status.ruleUpdated": "Kural güncellendi.",
  "status.ruleDeleted": "Kural silindi: {{name}}.",
  "status.ruleToggled": "“{{name}}” kuralı: {{state}}.",
  "status.editingRule": "Kural düzenleniyor: {{name}}",
  "status.deletingRule": "Kural silinsin mi: {{name}}?",
  "status.mediaServerCreated": "Medya sunucusu bağlantısı kaydedildi.",
  "status.mediaServerRefreshSubscriptionFailed":
    "Medya sunucusu bağlantısı kaydedildi, ancak şu kitaplık yenileme abonelikleri oluşturulmadı: {{events}}. {{reason}}",
  "status.mediaServerUpdated": "Medya sunucusu bağlantısı güncellendi.",
  "status.mediaServerDeleted": "Medya sunucusu silindi: {{name}}.",
  "status.plexServersDiscovered": "Plex sunucuları yüklendi.",
  "status.editingMediaServer": "Medya sunucusu düzenleniyor: {{name}}",
  "status.deletingMediaServer": "Medya sunucusu silinsin mi: {{name}}?",
  "status.testingMediaServerConnection": "Bağlantı test ediliyor: {{server}}…",
  "status.mediaServerConnectionTestPassed":
    "Bağlantı testi başarılı: {{server}}.",
  "status.mediaServerConnectionTestFailed":
    "Bağlantı testi başarısız oldu: {{server}}.",
  "status.downloadClientCreated": "İndirme istemcisi kaydedildi.",
  "status.downloadClientUpdated": "İndirme istemcisi güncellendi.",
  "status.downloadClientDeletedWithMappings":
    "İndirme istemcisi silindi: {{name}}. {{count}} indeksleyici Otomatik'e döndü.",
  "status.indexerDownloadClientMappingSaving":
    "İndirme istemcisi yönlendirmesi kaydediliyor…",
  "status.indexerDownloadClientMappingSaved":
    "İndirme istemcisi yönlendirmesi kaydedildi: {{name}}.",
  "status.testingDownloadClient": "Bağlantı test ediliyor: {{client}}…",
  "status.downloadClientConnectionTestPassed":
    "Bağlantı testi başarılı: {{client}}.",
  "status.downloadClientConnectionTestFailed":
    "Bağlantı testi başarısız oldu: {{client}}.",
  "status.autoSearchNoCandidates":
    "Sürüm bulunamadı: {{name}}. Hiçbir indeksleyici aday döndürmedi. İndeksleyici yönlendirme kategorilerini ve indeksleyici sağlığını denetleyin.",
  "status.autoSearchAllRejected":
    "Sürüm bulunamadı: {{name}}. Otomatik arama {{count}} adayın tümünü reddetti. {{reasons}}",
  "status.queueFailed": "Kuyruk işlemi başarısız oldu.",
  "status.grabFailed": "Alma başarısız oldu.",
  "status.grabResultUnavailable":
    "Alma bitti, ancak sonucu artık kullanılamıyor. İndirme kuyruğunu denetleyin.",
  "status.grabOutcomeUnknown":
    "Alma sonuna kadar izlenemedi. İndirme kuyruğunu denetleyin.",
  "status.apiError": "İstek başarısız oldu",
  "status.permissionDenied": "Bu işlem için izniniz yok.",
  "user.created": "Kullanıcı oluşturuldu: {{name}}.",
  "user.permissionsUpdated": "İzinler güncellendi: {{name}}.",
  "user.passwordUpdated": "Parola güncellendi: {{name}}.",
  "user.mfaReset": "Kimlik doğrulama faktörleri sıfırlandı: {{name}}.",
  "profile.accountInfo": "Hesap",
  "profile.appearance": "Görünüm",
  "profile.facetVisibility": "Medya türleri",
  "profile.facetVisibilityDescription":
    "Gezinmede, keşifte, aramada ve seçicilerde hangi medya türlerinin görüneceğini seçin. Zaten sahip olduğunuz yapımlara erişim sürer.",
  "profile.facetVisibilityLastVisible":
    "En az bir medya türü görünür kalmalıdır.",
  "profile.facetVisibilityDisabledByAdmin":
    "Bir yönetici bu medya türünü herkes için kapattı.",
  "profile.facetVisibilitySaved": "Medya türü tercihi kaydedildi.",
  "profile.appearanceDescription":
    "Scryer'ın hesabınızda nasıl görüneceğini kişiselleştirin.",
  "profile.highlightColor": "Vurgu rengi",
  "profile.highlightColorHelp":
    "Seçimde, etkin gezinmede, rozetlerde ve birincil eylemlerde kullanılır.",
  "profile.highlightColorCustom": "Özel renk",
  "profile.highlightColorModel": "Renk modeli",
  "profile.highlightColorApply": "Rengi uygula",
  "profile.highlightColorCancel": "İptal",
  "profile.highlightColorSaved": "Vurgu rengi güncellendi.",
  "profile.highlightColorSaveFailed": "Vurgu rengi güncellenemedi.",
  "color.indigo": "Çivit",
  "color.violet": "Menekşe",
  "color.sky": "Gök mavisi",
  "color.teal": "Deniz mavisi",
  "color.emerald": "Zümrüt",
  "color.green": "Yeşil",
  "color.cyan": "Camgöbeği",
  "color.rose": "Gül",
  "color.red": "Kırmızı",
  "color.fuchsia": "Fuşya",
  "color.magenta": "Eflatun",
  "color.crab": "Yengeç",
  "profile.changePassword": "Parolayı değiştir",
  "profile.currentPassword": "Geçerli parola",
  "profile.newPassword": "Yeni parola",
  "profile.confirmPassword": "Parolayı onayla",
  "profile.passwordMismatch": "Parolalar eşleşmiyor",
  "profile.passwordUpdated": "Parola başarıyla güncellendi.",
  "profile.passkeys": "Geçiş anahtarları",
  "profile.passkeysDescription":
    "Cihazlarınızda daha hızlı oturum açmak için geçiş anahtarı ekleyin veya kaldırın.",
  "profile.passkeyAdd": "Geçiş anahtarı ekle",
  "profile.passkeyAdding": "Geçiş anahtarı ekleniyor…",
  "profile.passkeyLabel": "Geçiş anahtarı",
  "profile.passkeyCreatedAt": "Oluşturulma",
  "profile.passkeyLastUsedAt": "Son kullanım",
  "profile.passkeyNeverUsed": "Hiç kullanılmadı",
  "profile.passkeyAdded": "Geçiş anahtarı eklendi.",
  "profile.passkeyDeleted": "Geçiş anahtarı silindi.",
  "profile.passkeyDeleteConfirmTitle": "Geçiş anahtarı silinsin mi?",
  "profile.passkeyDeleteConfirmDescription":
    "Bu geçiş anahtarı artık hesabınızda oturum açmak için kullanılamayacak.",
  "profile.passkeyDeleteFailed": "Geçiş anahtarı silinemedi.",
  "profile.passkeyOperationFailed": "Geçiş anahtarı isteği başarısız oldu.",
  "profile.totp": "Kimlik doğrulayıcı uygulaması",
  "profile.totpDescription":
    "Ek doğrulama için 1Password'den veya başka bir kimlik doğrulayıcıdan tek kullanımlık bir kod kullanın.",
  "profile.totpStartEnrollment": "Kimlik doğrulayıcıyı kur",
  "profile.totpOpenSetupLink": "Kurulum bağlantısını aç",
  "profile.totpSecret": "Kurulum anahtarı",
  "profile.totpCode": "Tek kullanımlık kod",
  "profile.totpVerifyAndEnable": "Doğrula ve etkinleştir",
  "profile.totpEnabled": "Kimlik doğrulayıcı uygulaması etkinleştirildi.",
  "profile.totpDisabled":
    "Kimlik doğrulayıcı uygulamasının bağlantısı kaldırıldı.",
  "profile.totpEnabledAt": "Etkinleştirilme",
  "profile.totpLastUsedAt": "Son kullanım",
  "profile.totpRecoveryRemaining": "Kalan kurtarma kodları",
  "profile.totpRecoveryCodes": "Kurtarma kodları",
  "profile.totpActionDescription":
    "Bu kimlik doğrulayıcıyı yönetmek için bir kimlik doğrulayıcı kodu girin.",
  "profile.totpDisable": "Kimlik doğrulayıcının bağlantısını kaldır",
  "profile.totpRegenerateRecoveryCodes": "Yeni kurtarma kodları",
  "profile.totpRecoveryCodesRegenerated":
    "Kurtarma kodları yeniden oluşturuldu.",
  "profile.totpOperationFailed": "Kimlik doğrulayıcı isteği başarısız oldu.",
  "profile.linkedAccountsEmpty": "Henüz bağlı harici hesap yok.",
  "profile.linkedAccountsLoadFailed": "Bağlı hesaplar yüklenemedi.",
  "profile.linkAccountLoadFailed": "Bağlama seçenekleri yüklenemedi.",
  "profile.linkedAccountConnection": "Bağlantı",
  "profile.linkedAccountUnknownConnection": "Bilinmeyen bağlantı",
  "profile.linkedAccountStatus": "Durum",
  "profile.linkJellyfinAccount": "Jellyfin / Silo bağla",
  "profile.linkPlexAccount": "Plex bağla",
  "profile.linkAccountConnection": "Bağlantı",
  "profile.linkAccountUsername": "Kullanıcı adı",
  "profile.linkAccountChooseAccount": "Bir hesap seçin",
  "profile.linkAccountAlreadyLinked": "{{username}} (zaten bağlı)",
  "profile.linkAccountPassword": "Parola",
  "profile.linkAccountPasswordlessHint":
    "Bu Jellyfin hesabının parolası yoksa boş bırakın. Parolasız hesaplar bağlanabilir, ancak Scryer'da oturum açmak için kullanılamaz.",
  "profile.linkAccountSubmit": "Hesabı bağla",
  "profile.linkAccountCancel": "İptal",
  "profile.linkAccountNoConnections": "Uygun bağlantı yok.",
  "profile.linkAccountLinked": "Harici hesap bağlandı.",
  "profile.linkAccountFailed": "Harici hesap bağlanamadı.",
  "profile.signInWithPlexToLink": "Plex ile oturum aç",
  "profile.unlinkAccount": "Bağlantıyı kaldır",
  "profile.linkedAccountUnlinked": "Bağlı hesap kaldırıldı.",
  "profile.linkedAccountUnlinkFailed": "Hesabın bağlantısı kaldırılamadı.",
  "auth.signIn": "Oturum aç",
  "auth.signingIn": "Oturum açılıyor…",
  "auth.username": "Kullanıcı adı",
  "auth.password": "Parola",
  "auth.totpCode": "Tek kullanımlık kod",
  "auth.signInFailedGeneric":
    "Oturum açılamadı. Oturum açma bilgilerinizi denetleyip yeniden deneyin.",
  "auth.signInRateLimited":
    "Çok fazla oturum açma denemesi. Lütfen biraz bekleyip yeniden deneyin.",
  "auth.signInWithScryerPassword": "Scryer parolasıyla oturum aç",
  "auth.signInWithJellyfin": "Jellyfin / Silo ile oturum aç",
  "auth.jellyfinFailed": "Jellyfin ile oturum açılamadı.",
  "auth.signInWithPlex": "Plex ile oturum aç",
  "auth.plexFailed": "Plex ile oturum açılamadı.",
  "auth.plexPinFlowPending": "Oturum açmayı Plex penceresinde tamamlayın.",
  "auth.passkeySigningIn": "Geçiş anahtarıyla oturum açılıyor…",
  "auth.passkeyUnsupported": "Bu tarayıcı geçiş anahtarlarını desteklemiyor.",
  "auth.passkeyCancelled": "Geçiş anahtarı isteği iptal edildi.",
  "auth.totpCodeRequired":
    "Oturum açmayı bitirmek için Scryer tek kullanımlık kodunuzu girin.",
  "auth.mfaSetupTitle": "Scryer MFA'yı kur",
  "auth.mfaSetupDescription":
    "Oturum açma başarılı. Gelecekteki oturum açmaların doğrulanabilmesi için Scryer tek kullanımlık kodlarını şimdi kurun.",
  "auth.mfaSetupStartFailed": "MFA kurulumu başlatılamadı.",
  "auth.mfaSetupCompleteFailed": "MFA kurulumu tamamlanamadı.",
  "auth.mfaSetupCancel": "Oturum açmaya dön",
  "auth.mfaRecoveryCodesDescription":
    "Bu kurtarma kodlarını güvenli bir yere kaydedin. Kimlik doğrulayıcınıza erişemezseniz her kod bir kez kullanılabilir.",
  "auth.continue": "Devam",
  "auth.logoutButton": "Oturumu kapat",
  "nav.wanted": "Aranan",
  "nav.requests": "İstekler",
  "requests.empty": "Bu filtre için bekleyen istek yok.",
  "requests.emptyMine": "Bu filtre için istek yok.",
  "requests.mode.admin": "Kuyruk",
  "requests.mode.mine": "Benimkiler",
  "requests.approve": "Onayla",
  "requests.approveTitle": "İsteği onayla",
  "requests.approvedQualityProfile": "Onaylanan kalite profili",
  "requests.approvedMonitorType": "Onaylanan takip",
  "requests.dismiss": "Kapat",
  "requests.reopen": "Yeniden aç",
  "requests.requesterFilter.label": "İsteyen",
  "requests.requesterFilter.all": "Tüm isteyenler",
  "status.requestReopened": "İstek yeniden açıldı: {{name}}.",
  "requests.modify": "Değiştir",
  "requests.modifyTitle": "İsteği değiştir",
  "requests.saveChanges": "Değişiklikleri kaydet",
  "requests.cancelRequest": "İsteği iptal et",
  "requests.requesters": "İsteyenler",
  "requests.requestedQualityProfile": "İstenen kalite profili",
  "requests.requestedAudioLanguages": "İstenen ses dilleri",
  "requests.requestedRequiredAudio": "Zorunlu: {{languages}}",
  "requests.requestedPreferredAudio": "Tercih edilen: {{languages}}",
  "requests.requestedMonitorType": "İstenen takip",
  "requests.libraryDefaultProfile": "Kitaplık varsayılanı",
  "requests.updated": "Güncellendi",
  "requests.status.pending": "Bekliyor",
  "requests.status.approved": "Onaylandı",
  "requests.status.canceled": "İptal edildi",
  "status.requestApproved": "Onaylandı: {{name}}.",
  "status.requestApprovedSearchFailed":
    "Onaylandı: {{name}}. Ancak aranan araması kuyruğa alınmadı: {{error}}",
  "status.requestDismissed": "İstek kapatıldı: {{name}}.",
  "status.requestUpdated": "İstek güncellendi: {{name}}.",
  "status.requestCanceled": "İstek iptal edildi: {{name}}.",
  "wanted.title": "Aranan öğeler",
  "wanted.refreshing": "Yenileniyor…",
  "wanted.filterTitle": "Yapım filtresi",
  "wanted.filterTitlePlaceholder": "Yapımları filtrele…",
  "wanted.totalCount": "{{count}} öğe",
  "wanted.colTitle": "Yapım",
  "wanted.colType": "Tür",
  "wanted.colStatus": "Durum",
  "wanted.colConvergence": "Yakınsama",
  "wanted.colLastSearch": "Son arama",
  "wanted.colIndexers": "İndeksleyiciler",
  "wanted.convergence.searching": "Aranıyor {{covered}}/{{routed}}",
  "wanted.convergence.converged": "RSS izleniyor",
  "wanted.convergence.convergedHint":
    "Tüm indeksleyicilerde arandı; yeni sürümler RSS üzerinden gelir. Yeniden denetlemek için bir arama çalıştırın.",
  "wanted.convergence.deferred": "İndeksleyici kotası bekleniyor",
  "wanted.convergence.deferredHint":
    "Kalan tüm indeksleyiciler bekleme süresinde veya kotaları dolmuş; arama otomatik olarak sürdürülür.",
  "wanted.convergence.queuedHot": "Kuyrukta · yeni",
  "wanted.convergence.queuedCold": "Kuyrukta · uzun kuyruk",
  "wanted.searchJobStarted": "Arama başladı.",
  "wanted.searchJobProgress":
    "{{processed}}/{{total}} arama adımı tamamlandı. {{title}}",
  "wanted.searchNoEligibleWork":
    "İndirilmesi veya yükseltilmesi gereken takip edilen öğe yok.",
  "wanted.searchNoAcceptableReleases":
    "Arama tamamlandı; kabul edilebilir sürüm bulunamadı.",
  "wanted.searchSnapshotMissing":
    "Arama yanıtı eksikti. Yeniden denemeden önce Etkinlik'i denetleyin.",
  "wanted.searchInvalidSeason":
    "Bu sezon belirlenemedi. Yapımı yenileyip yeniden deneyin.",
  "wanted.searchJobComplete":
    "Arama bitti: {{processed}} arandı, {{grabbed}} alındı, {{failed}} başarısız oldu.",
  "wanted.searchJobCancelled":
    "Arama {{processed}} öğeden sonra iptal edildi; {{grabbed}} alındı.",
  "wanted.colPhase": "Aşama",
  "wanted.colLatestDecision": "Son karar",
  "wanted.colScore": "Puan",
  "wanted.searchNow": "Şimdi ara",
  "wanted.pause": "Duraklat",
  "wanted.resume": "Sürdür",
  "wanted.actionRecoverMismatch": "Uyuşmazlığı kurtar",
  "wanted.status.wanted": "Aranıyor",
  "wanted.status.grabbed": "Alındı",
  "wanted.status.completed": "Tamamlandı",
  "wanted.status.paused": "Duraklatıldı",
  "wanted.type.movie": "Film",
  "wanted.type.episode": "Bölüm",
  "wanted.type.seriesMovie": "Dizi filmi",
  "wanted.decision.eligible": "Uygun",
  "wanted.decision.titleMismatch": "Başlık uyuşmazlığı",
  "wanted.decision.titleYearMismatch": "Farklı yıl",
  "wanted.decision.episodicReleaseForMovie": "Film değil, bölümler",
  "wanted.decision.episodeMismatch": "Bölüm uyuşmazlığı",
  "wanted.decision.categoryMismatch": "Kategori uyuşmazlığı",
  "wanted.decision.ambiguousIdentity": "Belirsiz kimlik",
  "wanted.decision.qualityBlocked": "Kalite engellendi",
  "wanted.decision.episodeAvailabilityBlocked": "Yayın tarihi bekleniyor",
  "wanted.decision.minimumSeeders": "Gönderen sayısı çok az",
  "wanted.decision.packBelowMissingThreshold": "Paket eksik eşiğinin altında",
  "wanted.decision.packForSingleEpisode": "Tek bir bölüm için paket",
  "wanted.decision.upgradeRejected": "Yükseltme reddedildi",
  "wanted.decision.pendingDelay": "Gecikme bekleniyor",
  "wanted.decision.alreadyActive": "Zaten etkin",
  "wanted.decision.queuedItemBlocksUpgrade": "Geçerli indirme bekleniyor",
  "wanted.decision.acceptInitial": "İlk olarak kabul",
  "wanted.decision.acceptUpgrade": "Yükseltme olarak kabul",
  "wanted.decision.rejectInsufficientDelta": "Yetersiz fark",
  "wanted.decision.rejectCooldown": "Bekleme süresi",
  "wanted.decision.rejectNotAllowed": "İzin verilmiyor",
  "wanted.loadingDecisions": "Sürüm kararları yükleniyor…",
  "wanted.noDecisions": "Henüz kaydedilmiş sürüm kararı yok.",
  "wanted.standby": "Yedekte · {{count}}",
  "wanted.standbyTooltip":
    "Geçerli alma başarısız olursa {{count}} kayıtlı aday denenecek.",
  "wanted.standbyScopeNote":
    "Bu kapsama bağlı satırları sayar; sezon paketleri sezonun bağlantı bölümünde sayılır.",
  "wanted.loadingStandby": "Kayıtlı adaylar yükleniyor…",
  "wanted.standbyCandidates": "Yedek adaylar · {{count}}",
  "wanted.downloadStandby": "İndir",
  "wanted.downloadStandbyLabel": "İndir: {{name}}",
  "wanted.standbyConflictTitle": "Zaten süren indirmeler var",
  "wanted.standbyConflictDescription":
    "“{{name}}” sürümünü bu indirmelerin yanında kuyruğa alın ya da onları iptal edip yerine bunu kuyruğa alın.",
  "wanted.standbyQueue": "Kuyruğa al",
  "wanted.standbyQueuedRefreshFailed":
    "Sürüm kuyruğa alındı, ancak liste yenilenemedi. Geçerli durumu görmek için sayfayı yenileyin.",
  "wanted.standbyCancelAndQueue": "İptal et ve kuyruğa al",
  "wanted.standbyQueuedCancelFailed":
    "Sürüm kuyruğa alındı, ancak çakışan {{count}} indirme iptal edilemedi ve hâlâ çalışıyor.",
  "wanted.standbyRank": "Sıra {{rank}}",
  "wanted.standbyIndexer": "İndeksleyici",
  "wanted.standbySize": "Boyut",
  "wanted.standbySeeders": "Gönderenler",
  "wanted.standbyScore": "Puan",
  "wanted.standbyAge": "Yaş",
  "wanted.seasonPack": "Sezon paketi",
  "wanted.noStandbyCandidates": "yedek aday yok",
  "wanted.noItems": "Aranan öğe bulunamadı.",
  "wanted.context.movie": "Aranan film öğesi",
  "wanted.context.episode": "Aranan bölüm öğesi",
  "wanted.context.seasonEpisode": "Sezon {{seasonNumber}} aranan bölüm öğesi",
  "wanted.context.seriesMovie": "Aranan dizi filmi öğesi",
  "wanted.prev": "Önceki",
  "wanted.next": "Sonraki",
  "wanted.timeNow": "şimdi",
  "wanted.timeHoursMinutes": "{{hours}} sa {{minutes}} dk",
  "wanted.timeMinutes": "{{minutes}} dk",
  "wanted.decRelease": "Sürüm",
  "wanted.decDecision": "Karar",
  "wanted.decScore": "Puan",
  "wanted.decDelta": "Fark",
  "wanted.decSize": "Boyut",
  "wanted.decDate": "Tarih",
  "wanted.scoreBreakdown": "Puanlama dökümü",
  "wanted.tabWanted": "Aranan öğeler",
  "wanted.tabCutoff": "Kalite sınırına ulaşılmadı",
  "wanted.tabWaiting": "Bekleyen",
  "waiting.title": "Kullanılabilirlik bekleniyor",
  "waiting.noItems": "Kullanılabilir olmayı bekleyen takip edilen film yok.",
  "cutoff.title": "Yükseltmeler",
  "cutoff.searchAll": "Tümünü ara",
  "cutoff.searchProgress": "Aranıyor: {{current}} / {{total}}…",
  "cutoff.colTitleEpisode": "Yapım / Bölüm",
  "cutoff.colCurrentQuality": "Geçerli",
  "cutoff.colTargetQuality": "Hedef",
  "cutoff.noItems":
    "Takip edilen tüm filmler ve bölümler kalite profillerinin kalite sınırını karşılıyor.",
  "cutoff.totalCount": "Kalite sınırının altında {{count}} öğe",
  "cutoff.filterFacet": "Tür",
  "cutoff.allFacets": "Tüm türler",
  "settings.notifications": "Bildirimler",
  "settings.notificationChannels": "Kanallar",
  "settings.notificationSubscriptions": "Abonelikler",
  "settings.notificationChannelCreate": "Kanal ekle",
  "settings.notificationChannelCreateNew": "Yeni kanal oluştur",
  "settings.notificationChannelUpdate": "Kanalı güncelle",
  "settings.notificationSubscriptionCreate": "Abonelik ekle",
  "settings.notificationSubscriptionCreateNew": "Yeni abonelik oluştur",
  "settings.notificationSubscriptionUpdate": "Aboneliği güncelle",
  "settings.notificationChannelConfirmDiscardTitle":
    "Geçerli kanal düzenlemeleri atılsın mı?",
  "settings.notificationChannelConfirmDiscardDescription":
    "Geçerli bildirim kanalı düzenlemeleriniz kaybolacak.",
  "settings.notificationSubscriptionConfirmDiscardTitle":
    "Geçerli abonelik düzenlemeleri atılsın mı?",
  "settings.notificationSubscriptionConfirmDiscardDescription":
    "Geçerli bildirim aboneliği düzenlemeleriniz kaybolacak.",
  "settings.notificationNoChannels": "Yapılandırılmış bildirim kanalı yok.",
  "settings.notificationNoSubscriptions":
    "Yapılandırılmış bildirim aboneliği yok.",
  "settings.notificationEventType": "Olay türü",
  "settings.notificationScope": "Kapsam",
  "settings.notificationScope.global": "Genel",
  "settings.notificationScope.facet": "Medya türü",
  "settings.notificationScope.title": "Yapım",
  "settings.notificationScopeId": "Kapsam kimliği",
  "settings.notificationScopeIdPlaceholderTitle": "Yapım kimliği",
  "settings.notificationChannel": "Kanal",
  "settings.notificationTest": "Test et",
  "settings.notificationTestSuccess": "Test bildirimi başarıyla gönderildi.",
  "settings.notificationTestFailed": "Test bildirimi başarısız oldu.",
  "settings.notificationProviderType": "Sağlayıcı türü",
  "settings.notificationNoProviders":
    "Yüklü bildirim eklentisi yok. Önce Eklentiler sayfasından bir bildirim eklentisi yükleyin.",
  "settings.notificationJellyfinSubscriptionHint":
    "İçe aktarma tamamlandı, içe aktarma sonrası Jellyfin / Silo taramasının olağan tetikleyicisidir. Burada yalnızca kitaplığı yenileyebilen Jellyfin / Silo olayları kullanılabilir.",
  "settings.notificationEvent.grab": "Sürüm alındı",
  "settings.notificationEvent.download": "İndirme başarısız oldu",
  "settings.notificationEvent.upgrade": "Yükseltme içe aktarıldı",
  "settings.notificationEvent.importComplete": "İçe aktarma tamamlandı",
  "settings.notificationEvent.importRejected": "İçe aktarma reddedildi",
  "settings.notificationEvent.rename": "Dosya yeniden adlandırıldı",
  "settings.notificationEvent.titleAdded": "Yapım eklendi",
  "settings.notificationEvent.titleDeleted": "Yapım silindi",
  "settings.notificationEvent.titleMoved": "Yapım taşındı",
  "settings.notificationEvent.fileDeleted": "Dosya silindi",
  "settings.notificationEvent.fileDeletedForUpgrade":
    "Dosya yükseltme için silindi",
  "settings.notificationEvent.fileRestored": "Dosya geri yüklendi",
  "settings.notificationEvent.postProcessingCompleted": "Son işlem tamamlandı",
  "settings.notificationEvent.subtitleDownloaded": "Altyazı indirildi",
  "settings.notificationEvent.subtitleSearchFailed":
    "Altyazı araması başarısız oldu",
  "settings.notificationEvent.mediaRequestSubmitted": "Medya isteği gönderildi",
  "settings.notificationEvent.mediaRequestApproved": "Medya isteği onaylandı",
  "settings.notificationEvent.mediaRequestRejected": "Medya isteği reddedildi",
  "settings.notificationEvent.mediaRequestCanceled":
    "Medya isteği iptal edildi",
  "settings.notificationEvent.healthIssue": "Sağlık sorunu",
  "settings.notificationEvent.healthRestored": "Sağlık düzeldi",
  "settings.notificationEvent.applicationUpdate": "Uygulama güncellemesi",
  "settings.notificationEvent.manualInteractionRequired":
    "Elle müdahale gerekli",
  "settings.notificationEvent.test": "Test bildirimi",
  "settings.notificationEvent.listTitleAdded": "Liste yapım ekledi",
  "settings.notificationEvent.listRequestSubmitted": "Liste isteği gönderildi",
  "settings.notificationEvent.listItemHeld": "Liste öğesi bekletildi",
  "settings.notificationEvent.listTitleLeft": "Yapım listeden çıktı",
  "settings.notificationEvent.listSyncFailed":
    "Liste eşitlemesi başarısız oldu",
  "settings.notificationEvent.listUnfollowed": "Liste takipten çıkarıldı",
  "status.notificationChannelCreated": "Bildirim kanalı kaydedildi.",
  "status.notificationChannelUpdated": "Bildirim kanalı güncellendi.",
  "status.notificationChannelDeleted": "Bildirim kanalı silindi: {{name}}.",
  "status.notificationSubscriptionCreated": "Bildirim aboneliği kaydedildi.",
  "status.notificationSubscriptionUpdated": "Bildirim aboneliği güncellendi.",
  "status.notificationSubscriptionDeleted": "Bildirim aboneliği silindi.",
  "status.editingNotificationChannel": "Kanal düzenleniyor: {{name}}",
  "status.deletingNotificationChannel":
    "Bildirim kanalı silinsin mi: {{name}}?",
  "status.editingNotificationSubscription": "Abonelik düzenleniyor",
  "status.deletingNotificationSubscription":
    "Bu bildirim aboneliği silinsin mi?",
  "wanted.tabPending": "Bekleyen",
  "pending.title": "Bekleyen sürümler",
  "pending.noItems": "Bekleyen sürüm yok.",
  "pending.colRelease": "Sürüm",
  "pending.colScore": "Puan",
  "pending.colSize": "Boyut",
  "pending.colIndexer": "İndeksleyici",
  "pending.colAddedAt": "Eklenme",
  "pending.colDelayUntil": "Kullanılabilir",
  "pending.colReason": "Neden",
  "pending.colRole": "Rol",
  "pending.role.primary": "Birincil",
  "pending.role.fallback": "Yedek",
  "pending.status.needsReview": "İncelenmeli",
  "pending.phase.needsReview": "İnceleme",
  "pending.forceGrab": "Şimdi al",
  "pending.dismiss": "Kapat",
  "pending.grabbed": "Sürüm alındı.",
  "pending.grabRejected":
    "Alma reddedildi: sürüm engellenmiş veya kullanılamıyor.",
  "pending.dismissed": "Sürüm kapatıldı.",
  "setup.welcomeTitle": "Scryer'a hoş geldiniz",
  "setup.welcomeDescription": "Başlamanız için temel ayarları yapılandıralım.",
  "setup.freshSetup": "Sıfırdan kur",
  "setup.freshSetupDescription":
    "Medya yollarını yapılandırın, qBittorrent gibi sağlayıcıları yükleyin, istemcileri ve indeksleyicileri adım adım ekleyin.",
  "setup.importSetup": "Sonarr / Radarr'dan içe aktar",
  "setup.importSetupDescription": "Mevcut yapılandırmanızı Scryer'a getirin.",
  "setup.restoreSetup": "Yedekten geri yükle",
  "setup.restoreSetupDescription":
    "Bir Scryer yedek paketi yükleyin ve bu yeni kurulumu geri yükleyin.",
  "setup.stepPersona": "Kişilik",
  "setup.stepMediaPaths": "Medya yolları",
  "setup.stepPlugins": "Eklentiler",
  "setup.stepDownloadClient": "İndirme istemcisi",
  "setup.stepIndexer": "İndeksleyici",
  "setup.stepSummary": "Özet",
  "setup.stepConnect": "Bağlan",
  "setup.stepRestore": "Geri yükle",
  "setup.restoreTitle": "Bir yedek paketinden geri yükle",
  "setup.restoreDropTargetTitle":
    "Bir yedek paketini buraya sürükleyip bırakın",
  "setup.restoreDropTargetFormats":
    "Yalnızca şifrelenmiş .enc yedekleri desteklenir.",
  "setup.restoreSelectFile": "Dosya seç",
  "setup.restoreClearFile": "Seçimi temizle",
  "setup.restoreNoFile": "Devam etmek için bir yedek paketi seçin.",
  "setup.restorePasswordRequired": "Devam etmeden önce paket parolasını girin.",
  "setup.restoreInspect": "Paketi incele",
  "setup.restoreApply": "Şimdi geri yükle",
  "setup.restoreChooseAnother": "Başka bir paket seç",
  "setup.restoreSummaryTitle": "Paket içeriği",
  "setup.restoreConfirmDescription":
    "Bu işlem yeni kurulum veritabanını değiştirir, geri yüklenen kurulum gizli anahtarlarını yazar ve Scryer'ı geri yüklenen kurulumla yeniden başlatır.",
  "setup.restoreRefusal.deadlineExceeded":
    "Geri yükleme bir saatlik sınırını aştı ve güvenli şekilde durduruldu. Yeniden deneyin.",
  "setup.restoreRefusal.maintenanceActive":
    "Zaten süren bir geri yükleme veya kurtarma var. Bitmesini bekleyin.",
  "setup.restoreRefusal.interrupted":
    "Geri yükleme bitmeden kesildi. Yeniden deneyin.",
  "setup.restoreRefusal.attemptNotFound":
    "Bu geri yükleme denemesi artık yok. Geri yüklemeyi yeniden başlatın.",
  "setup.restoreRefusal.recoveryRequired":
    "Geri yüklemenin güvenli olduğu doğrulanamadı. Yeniden denemeden önce sunucu günlüklerini denetleyin.",
  "setup.restoreRefusal.operationInvalid":
    "Geri yükleme istekleri tek başına gönderilmelidir. Sayfayı yeniden yükleyip yeniden deneyin.",
  "setup.restoreRefusal.restartFailed":
    "Geri yükleme hazırlandı, ancak Scryer onunla yeniden başlatılamadı. Geri yüklemeyi yeniden denemek, yedeği ikinci kez hazırlamadan yeniden başlatmayı tekrar çalıştırır; bitirmek için Scryer'ı yeniden de başlatabilirsiniz.",
  "setup.restoreCreatedAt": "Oluşturulma",
  "setup.restoreSourceVersion": "Kaynak sürüm",
  "setup.restoreSourceEngine": "Kaynak motor",
  "setup.restoreMigrationKey": "Kaynak geçiş anahtarı",
  "setup.restoreTotalRows": "Toplam satır",
  "setup.personaTitle": "Kalite tercihleri",
  "setup.personaDescription":
    "Her içerik türü için bir kalite hedefi ve puanlama odağı seçin.",
  "setup.facetMovies": "Filmler",
  "setup.facetSeries": "Diziler",
  "setup.facetAnime": "Anime",
  "setup.qualityTarget": "Kalite",
  "setup.scoringFocus": "Kişilik",
  "setup.personaBalancedDesc":
    "Çoğu kurulum için mantıklı varsayılanlar. Remux sürümlerin peşine düşmeden iyi kalite.",
  "setup.personaAudiophileDesc":
    "En yüksek doğruluk. BluRay, remux, kayıpsız ses, HDR ve büyük dosyalara öncelik verir.",
  "setup.personaEfficientDesc":
    "GB başına en iyi kalite. x265, WEB-DL ve kompakt kodlamaları tercih eder.",
  "setup.personaCompatibleDesc":
    "Her şeyde oynatılır. H.265 yerine H.264, Dolby Vision'dan kaçınır, geniş cihaz desteği.",
  "setup.pluginsTitle": "Kullanmak istediğiniz sağlayıcıları yükleyin",
  "setup.pluginsDescription":
    "qBittorrent gibi bazı hizmetler, Scryer'da yapılandırılmadan önce eklenti olarak eklenir.",
  "setup.pluginsBuiltInTitle": "Zaten dahil",
  "setup.pluginsBuiltInDescription":
    "NZBGet ve SABnzbd ek bir şey yüklemeden yapılandırılmaya hazır.",
  "setup.pluginsAvailableHint":
    "Bu ana makinede kullanmayı planladığınız resmi eklentileri yükleyin. Bunları daha sonra Ayarlar'dan yine değiştirebilirsiniz.",
  "setup.pluginsNoneFound":
    "Eklenti bulunamadı. Kayıt defterini yenileyin veya yerleşik sağlayıcılarla devam edin.",
  "setup.recommendedHeading": "Önerilen",
  "setup.recommendedHint":
    "Çoğu kurulumun ihtiyaç duyduğu eklentiler. Scryer'ı kullanma şeklinize uyanları yükleyin.",
  "setup.recommendedArchiveTitle": "Arşiv çıkarma",
  "setup.recommendedArchiveReason":
    "Torrent kullanıyor veya altyazı indiriyorsanız yükleyin. İkisi de çoğu zaman RAR veya ZIP arşivlerinde paketlenmiş gelir.",
  "setup.recommendedQbittorrentTitle": "qBittorrent",
  "setup.recommendedSubtitlesTitle": "Altyazılar",
  "setup.recommendedSubtitlesReason":
    "Altyazılarınızı Scryer yönetiyorsa yükleyin. Enhanced Sync altyazıları videonuzla hizalar, OpenSubtitles filmleri ve dizileri, Jimaku ile AnimeTosho ise animeleri kapsar.",
  "setup.recommendedAdvancedIndexersTitle": "Gelişmiş indeksleyiciler",
  "setup.recommendedAdvancedIndexersReason":
    "Prowlarr'ın Cardigann motoru üzerine kurulu daha karmaşık indeksleyicilerini kullanıyorsanız yükleyin.",
  "setup.recommendedMediaServerTitle": "Medya sunucusu",
  "setup.recommendedMediaServerReason":
    "Scryer bir şey içe aktardığında medya sunucunuzu yeniler. Kullandığınızı seçin.",
  "setup.rulePacksHeading": "Kural paketleri",
  "setup.rulePacksHint":
    "Scryer'ın en iyi sürümü seçmesine yardımcı olan topluluk puanlama kuralları. Bunları daha sonra Ayarlar → Kurallar'dan ayarlayabilirsiniz.",
  "setup.rulePackTrashTitle": "TRaSH Guides",
  "setup.rulePackTrashReason":
    "Sürümleri, TRaSH Guides'ın sürüm grupları, ses, HDR, boyut ve istenmeyen sürümler için önerilerine göre puanlar.",
  "setup.rulePackSeadexTitle": "SeaDex",
  "setup.rulePackSeadexReason":
    "Anime topluyorsanız açın. SeaDex'in mevcut en iyi olarak listelediği sürümleri tercih eder.",
  "setup.rulePackUnavailable":
    "Şu anda kullanılamıyor. Yeniden denemek için kayıt defterini yenileyin.",
  "setup.otherPluginsHeading": "Diğer eklentiler",
  "setup.mediaPathsTitle": "Medyanız nerede depolanıyor?",
  "setup.mediaPathsDescription":
    "Scryer'ın filmlerinizi ve dizilerinizi düzenleyeceği kök klasörleri ayarlayın.",
  "setup.moviesPath": "Filmler yolu",
  "setup.seriesPath": "Diziler yolu",
  "setup.animePath": "Anime yolu",
  "setup.optional": "(isteğe bağlı)",
  "setup.browse": "Gözat",
  "setup.addMediaFolder": "Klasör ekle",
  "setup.removeMediaFolder": "Klasörü kaldır",
  "setup.mediaPathsNoneChosen":
    "Klasör seçilmedi, bu yüzden bu kitaplık mevcut klasörlerini korur.",
  "setup.mediaPathNotReachable": "Henüz erişilemiyor",
  "setup.mediaPathsNotReachableWarning":
    "Bazı medya yollarına henüz erişilemiyor. Kaydedildiler ve daha sonra Ayarlar'dan değiştirilebilirler.",
  "setup.mediaPathsStoredRootsLoaded":
    "Kitaplıklarınızın kayıtlı klasörleri yüklendi ve listenin yerini aldı. Klasörleri gözden geçirin, ardından İleri'ye yeniden basın.",
  "setup.mediaPathsVerificationUnavailable":
    "Bu yollar doğrulanamadı. Devam edebilir ve onları daha sonra Ayarlar'dan değiştirebilirsiniz.",
  "setup.downloadClientTitle": "İndirme istemcisi ekle",
  "setup.downloadClientDescription":
    "Scryer indirmeleri tercih ettiğiniz istemciye gönderir. Önceki adımda yüklenen eklentiler burada görünür.",
  "setup.indexerTitle": "İndeksleyici ekle",
  "setup.indexerDescription":
    "İndeksleyiciler, Scryer'ın aradığı sürüm veritabanını sağlar.",
  "setup.summaryTitle": "Her şey hazır",
  "setup.summaryDescription":
    "Yapılandırdıklarınız burada. Bunlardan herhangi birini daha sonra Ayarlar'dan değiştirebilirsiniz.",
  "setup.summaryPersona": "Kişilik",
  "setup.summaryMediaPaths": "Medya yolları",
  "setup.summaryDownloadClient": "İndirme istemcisi",
  "setup.summaryIndexer": "İndeksleyici",
  "setup.next": "İleri",
  "setup.back": "Geri",
  "setup.finish": "Kurulumu bitir",
  "setup.importOnly": "Yalnızca içe aktar",
  "setup.importAndScan": "İçe aktar ve tara",
  "setup.connectionSuccess": "Bağlantı başarılı",
  "setup.connectionFailed": "Bağlantı başarısız oldu",
  "setup.saved": "Kaydedildi",
  "setup.required": "Bu alan gerekli",
  "setup.skip": "Atla",
  "setup.skipSetup": "Kurulumu tamamen atla",
  "setup.skipping": "Atlanıyor…",
  "setup.findApiKey": "API anahtarınızı bulun",
  "setup.connectAndScan": "Bağlan ve tara",
  "setup.connectError": "Bağlantı başarısız oldu",
  "setup.connected": "bağlandı",
  "setup.notSupported": "Desteklenmiyor",
  "setup.importing": "İçe aktarılıyor…",
  "setup.summaryImportedClients": "İçe aktarılan indirme istemcileri",
  "setup.summaryImportedIndexers": "İçe aktarılan indeksleyiciler",
  "setup.monitorWarmupTitle": "Takip durumu içe aktarması hazırlanıyor",
  "setup.monitorWarmupDescription":
    "Scryer, son içe aktarma adımı daha hızlı olsun diye takip durumunu arka planda çekiyor.",
  "setup.monitorWarmupQueued": "İlerleme ayrıntıları bekleniyor…",
  "setup.monitorWarmupLoadingIndexers": "İndeksleyiciler keşfediliyor",
  "setup.monitorWarmupLoadingMovies": "Filmler yükleniyor",
  "setup.monitorWarmupLoadingSeries": "Diziler yükleniyor",
  "setup.monitorWarmupLoadingEpisodes": "Bölümler yükleniyor",
  "setup.monitorWarmupBuildingSnapshot": "Anlık görüntü oluşturuluyor",
  "setup.monitorWarmupReady": "Hazır",
  "setup.monitorWarmupFailed":
    "Arka plan hazırlığı bir hatayla karşılaştı. İçe aktarmayı başlattığınızda Scryer yeniden deneyecek.",
  "setup.monitorWarmupCanceled":
    "Arka plan hazırlığı iptal edildi. Gerekirse Scryer onu yeniden başlatacak.",
  "setup.importFinalizeFailed":
    "Scryer bu içe aktarma için takip durumunu hazırlamayı bitiremedi.",
  "setup.apiKeyMasked":
    "Sonarr/Radarr bu API anahtarını gizliyor. İçe aktarmaya devam etmek için onu elle girin:",
  "setup.stepLibraries": "Kitaplıklar",
  "setup.stepQuality": "Kalite",
  "setup.stepSources": "Kaynaklar",
  "setup.continue": "Devam",
  "setup.finishImport": "İçe aktarmayı bitir",
  "setup.connectMultiTitle": "Sonarr, Radarr ve Prowlarr'a bağlan",
  "setup.connectMultiDescription":
    "Scryer'ın veri çekmesi gereken her kurulum için URL'yi ve API anahtarını ekleyin. Her birinden birden fazla bağlayabilirsiniz; en az bir tane gereklidir.",
  "setup.librariesTitle": "Kitaplıklar ve eşleme",
  "setup.librariesDescription":
    "İçeriği sıralamak istediğiniz her yol için bir kitaplık oluşturun, ardından her kaynak kökü ona eşleyin.",
  "setup.qualityPersonaTitle": "Kalite ve kişilik",
  "setup.qualityPersonaDescription":
    "Eşlediğiniz her kitaplık için kalite profilini ve ayar kişiliğini seçin.",
  "setup.sourcesTitle": "İstemciler ve indeksleyiciler",
  "setup.sourcesDescription":
    "Hangi indirme istemcilerinin ve indeksleyicilerin aktarılacağını seçin.",
  "setup.importReadyTitle": "İçe aktarmaya hazır",
  "setup.importReadyDescription":
    "Scryer içeri almadan önce her şeyi gözden geçirin.",
  "setup.addInstance": "Ekle: {{product}}",
  "setup.instanceName": "Kurulum adı",
  "setup.unnamedInstance": "Adsız kurulum",
  "setup.removeInstance": "Kurulumu kaldır",
  "setup.testing": "Test ediliyor…",
  "setup.couldntConnect": "Bağlanılamadı",
  "setup.enterUrlAndKey": "Doğrulamak için URL'yi ve API anahtarını girin",
  "setup.apiKeyHelpHint": "Ayarlar → Genel",
  "setup.secretDraftOtherUserWarning":
    "Başka bir kullanıcının kayıtlı bir içe aktarma taslağı var. Buraya kendi anahtarlarınızı girmek onun kayıtlı kimlik bilgilerinin yerini alır.",
  "setup.sourceRoots": "Kaynak kökler",
  "setup.addSourceRoot": "Kaynak kök ekle",
  "setup.chooseFolder": "Klasör seç…",
  "setup.unmappedCountOne": "1 eşlenmemiş",
  "setup.unmappedCountMany": "{{count}} eşlenmemiş",
  "setup.allRootsMapped":
    "Tüm kaynak kökler eşlendi; atamayı kaldırmak için birini buraya geri sürükleyin",
  "setup.dragRootIntoLibrary": "Her kökü bir kitaplığa sürükleyin",
  "setup.dropRootsHere": "Kökleri buraya bırakın",
  "setup.removeSourceRoot": "Kaynak kökü kaldır",
  "setup.manualRootPathAria": "Elle kaynak kök yolu",
  "setup.renameLibraryAria": "Yeniden adlandır: {{name}}",
  "setup.previewLoading": "Kurulumlarınızdan kaynak kökler yükleniyor…",
  "setup.previewError": "Kaynak kökler yüklenemedi.",
  "setup.retry": "Yeniden dene",
  "setup.noCompatibleLibrary": "Henüz uyumlu kitaplık yok.",
  "setup.createFacetLibrary": "{{facet}} kitaplığı oluştur",
  "setup.addLibrary": "Kitaplık ekle",
  "setup.newLibraryFor": "Şunun için yeni kitaplık…",
  "setup.cancel": "İptal",
  "setup.renameLibrary": "Yeniden adlandır",
  "setup.renameInstance": "Yeniden adlandır",
  "setup.deleteLibrary": "Kitaplığı sil",
  "setup.remap": "Yeniden eşle",
  "setup.assignToLibrary": "Kitaplığa ata",
  "setup.moveToAnotherLibrary": "Başka bir kitaplığa taşı",
  "setup.assignSheetTitle": "Kitaplığa ata",
  "setup.moveToUnassigned": "Atanmamışlara taşı",
  "setup.noPathSet": "(yol ayarlanmadı)",
  "setup.remapTitle": "Yolu yeniden eşle",
  "setup.remapExplain":
    "Scryer, takip durumunu doğru şekilde yeniden uygulayabilmek için {{instance}} tarafından bildirilen yolu köken bilgisi olarak tutar. Bu dosyalar Scryer ana makinesinde farklı bir yoldaysa aşağıda ayarlayın.",
  "setup.remapAsReported": "Kaynağın bildirdiği şekliyle",
  "setup.remapScryerHostPath": "Scryer ana makinesindeki yol",
  "setup.remapResetToSource": "Kaynağa sıfırla",
  "setup.remapSave": "Yeniden eşlemeyi kaydet",
  "setup.mappedPathValidationChecking":
    "Scryer'ın eşlenen her kaynak yola erişebildiği denetleniyor…",
  "setup.invalidMappedPathTitle": "Scryer bu eşlenen kaynak yola erişemiyor",
  "setup.invalidMappedPathsTitle":
    "Scryer eşlenen {{count}} kaynak yola erişemiyor",
  "setup.invalidMappedPathsHelp":
    "Bu kökler atanmış, ancak yolları Scryer tarafından görülemiyor. Devam etmeden önce her birini Scryer ana makinesindeki eşdeğer klasöre yeniden eşleyin.",
  "setup.remapInvalidRootAria": "Yeniden eşle: {{name}} ({{path}})",
  "setup.library": "Kitaplık",
  "setup.qualityProfile": "Kalite profili",
  "setup.persona": "Kişilik",
  "setup.qualityNoLibraries":
    "Kalitesini ayarlamak için en az bir kaynak kökü bir kitaplığa eşleyin.",
  "setup.persona.balanced.name": "Dengeli",
  "setup.persona.balanced.desc": "Makul boyutta sağlam kalite",
  "setup.persona.audiophile.name": "Audiophile",
  "setup.persona.audiophile.desc": "En yüksek doğruluk, daha büyük dosyalar",
  "setup.persona.efficient.name": "Verimli",
  "setup.persona.efficient.desc": "Daha küçük kodlamalar, disk tasarrufu",
  "setup.persona.compatible.name": "Uyumlu",
  "setup.persona.compatible.desc": "Doğrudan oynatmaya uygun, geniş destek",
  "setup.downloadClients": "İndirme istemcileri",
  "setup.indexers": "İndeksleyiciler",
  "setup.merged": "BİRLEŞTİRİLDİ",
  "setup.from": "KAYNAK",
  "setup.passwordRequired": "Parola gerekli.",
  "setup.indexerApiKeyHelpLink": "İndeksleyicinizin API anahtarını bulun",
  "setup.provenanceSource": "Kaynak",
  "setup.provenanceScryer": "Scryer",
  "setup.sourcesLoading": "İstemciler ve indeksleyiciler yükleniyor…",
  "setup.duplicatesMerged": "Kurulumlar arasındaki yinelenenler birleştirildi",
  "setup.summaryLibraries": "Kitaplıklar",
  "setup.summaryLibrariesDetail": "Filmler, Diziler ve Anime genelinde",
  "setup.summaryInstancesConnected": "Bağlı kurulumlar",
  "setup.summaryInstancesConnectedDetail":
    "{{sonarr}} Sonarr · {{radarr}} Radarr",
  "setup.summaryRootsMapped": "Eşlenen kaynak kökler",
  "setup.summaryRootsMappedDetail": "Bir Scryer kitaplığına yönlendirildi",
  "setup.summaryPathsRemapped": "Yeniden eşlenen yollar",
  "setup.summaryPathsRemappedDetail": "Takip durumu için köken bilgisi korundu",
  "setup.summaryClientsMerged": "Kurulumlar arasında birleştirildi",
  "setup.summaryIndexersEnabled": "Desteklenen ve etkin",
  "setup.sourceImportProgress": "Kaynaklar içe aktarılıyor",
  "setup.sourceImportInvalidRequest":
    "Seçili bir kaynak kullanılamıyor. Kaynak keşfini yenileyip yeniden seçin.",
  "setup.sourceImportSelectionChanged":
    "Gönderilen kaynak seçimleri sabittir. Başarısız kaynakları Özet'ten yeniden deneyin.",
  "setup.sourceImportNotOwned":
    "Bu kaynak içe aktarması hesabınız için kullanılamıyor.",
  "setup.sourceImportQueueFull":
    "Kaynak içe aktarma kapasitesi dolu. Başka bir içe aktarma bittikten sonra yeniden deneyin.",
  "setup.sourceImportActive": "Bu kaynak içe aktarması hâlâ çalışıyor.",
  "setup.sourceImportNotRetryable":
    "Yalnızca başarısız olan veya kesilen kaynaklar yeniden denenebilir ya da atlanabilir.",
  "setup.sourceImportUnresolved":
    "Kurulumu bitirmeden önce çözülmemiş kaynakları yeniden deneyin veya açıkça atlayın.",
  "setup.sourceImportCredentialRequired":
    "Devam etmeden önce kaynak kimlik bilgisini girin.",
  "setup.sourceImportConfigConflict":
    "Ayrılmış yapılandırma değişti. Yeniden denemeden önce kaynağı gözden geçirin.",
  "setup.sourceImportSourceNotReady":
    "Devam etmeden önce kaynak keşfinin bitmesini bekleyin.",
  "setup.sourceImportResume": "İlerlemeye yeniden bağlan",
  "setup.sourceImportLoading": "Kaynak içe aktarma ilerlemesi yükleniyor",
  "setup.sourceImportCredential": "Düzeltilmiş kimlik bilgisi: {{name}}",
  "setup.sourceImportRetry": "Başarısız kaynakları yeniden dene",
  "setup.sourceImportSkip": "Bu kaynağı atla",
  "setup.sourceImportItemFailed":
    "Bağlantıyı ve kimlik bilgilerini denetleyin, ardından yeniden deneyin veya atlayın.",
  "setup.sourceImportState.queued": "Kuyrukta",
  "setup.sourceImportState.installing": "Sağlayıcı yükleniyor",
  "setup.sourceImportState.checking": "Bağlantı denetleniyor",
  "setup.sourceImportState.saving": "Yapılandırma kaydediliyor",
  "setup.sourceImportState.succeeded": "İçe aktarıldı",
  "setup.sourceImportState.failed": "Başarısız",
  "setup.sourceImportState.interrupted": "Kesildi",
  "setup.sourceImportState.skipped": "Atlandı",
  "setup.fetchingMonitoredStatus": "Takip durumu getiriliyor…",
  "setup.fetchingMonitoredStatusDetail":
    "Her yapımın takip durumu kurulumlarınızdan arka planda çekiliyor.",
  "setup.monitoredStatusSynced": "Takip durumu eşitlendi",
  "setup.monitoredStatusSyncedDetail":
    "Her yapımın takip durumu kurulumlarınızdan çekildi.",
  "setup.importGateHint":
    "Takip durumu eşitlemesi tamamlanana kadar içe aktarma bitemez.",
  "setup.importGateDoneHint": "Tamam; içe aktarmayı şimdi bitirebilirsiniz.",
  "setup.titlesFetched": "{{fetched}} / {{total}} yapım",
  "setup.importWarmupFailedTitle": "Takip durumu eşitlemesi başarısız oldu",
  "setup.importWarmupFailedDetail":
    "Scryer takip durumunu kurulumlarınızdan çekmeyi bitiremedi. Bağlantıları denetleyip yeniden deneyin.",
  "setup.importWarmupRetrying": "Eşitleme yeniden başlatılıyor…",
  "setup.importWarmupSessionExpiredTitle":
    "İçe aktarma hazırlığının süresi doldu",
  "setup.importWarmupSessionExpired":
    "İçe aktarma hazırlığınız artık kullanılamıyor; Scryer yeniden başlamış veya çok uzun süre boşta kalmış olabilir. Yeni bir içe aktarma başlatmak için kurulumlarınıza yeniden bağlanın.",
  "setup.importReconnect": "Yeniden bağlan",
  "setup.applyingImport": "İçe aktarma uygulanıyor…",
  "setup.applyingImportDetail":
    "İçe aktarılan takip durumu kitaplıklarınıza yazılıyor. Sayfadan ayrılsanız da çalışmaya devam eder.",
  "setup.importApplied": "İçe aktarma uygulandı",
  "setup.importAppliedDetail":
    "İçe aktarılan her yapımın takip durumu kitaplıklarınıza yazıldı.",
  "setup.importFinalizeFailedTitle": "İçe aktarma bitirilemedi",
  "setup.importFileEvidence":
    "{{source}}, {{direct}} dosya için sürüm ayrıntılarını doğrudan, {{history}} dosya için de indirme geçmişi üzerinden sağladı.",
  "setup.importFileEvidencePartial":
    "Bazı dosya ayrıntıları veya indirme geçmişi okunamadı. Tarama mevcut sürüm ayrıntılarını kullanacak.",
  "settings.libraryScanArrEvidence":
    "Sürüm ayrıntıları {{direct}} dosya için Arr dosyalarından, {{history}} dosya için de bağlantılı geçmişten geldi. Atlanan çakışmalar: {{conflicts}}.",
  "setup.titlesApplied": "{{applied}} / {{total}} yapım",
  "setup.importUnmappedRootsNotice":
    "Algılanan bazı kaynak klasörlerin hâlâ bir kitaplığa ihtiyacı var. Bitirmeden önce onları eşlemek için Kitaplıklar adımına geri dönün.",
  "settings.runSetupWizard": "Kurulum sihirbazını çalıştır",
  "history.title": "Geçmiş",
  "history.empty": "Geçmiş olayı yok",
  "history.loadError": "Geçmiş yüklenemedi.",
  "history.retry": "Yeniden dene",
  "history.event": "Olay",
  "history.initial": "İlk",
  "history.upgrade": "Yükseltme",
  "history.prospectiveEpisodes": "Olası bölümler",
  "history.titleColumn": "Yapım",
  "history.date": "Tarih",
  "history.actor": "Yapan",
  "history.allEvents": "Tüm olaylar",
  "history.eventTypes": "Olay türleri",
  "history.eventTypesSelected": "{{count}} olay türü",
  "history.grabbed": "Alındı",
  "history.downloadFailed": "İndirme başarısız oldu",
  "history.blocklisted": "Engellendi",
  "history.scanned": "Tarandı",
  "history.imported": "İçe aktarıldı",
  "history.importFailed": "İçe aktarma başarısız oldu",
  "history.importSkipped": "İçe aktarma atlandı",
  "history.importRejectedByRule": "Kural tarafından reddedildi",
  "history.downloadCompleted": "İndirildi",
  "history.fileUpgraded": "Yükseltildi",
  "history.fileRecycled": "Geri dönüşüme taşındı",
  "history.fileDeleted": "Silindi",
  "history.fileRestored": "Geri yüklendi",
  "history.markedBad": "Kötü olarak işaretlendi",
  "history.fileRenamed": "Yeniden adlandırıldı",
  "history.titleMoved": "Taşındı",
  "history.rematched": "Yeniden eşleştirildi",
  "history.seedingStarted": "Gönderiliyor",
  "history.seedingCompleted": "Gönderim bitti",
  "history.subtitleDownloaded": "Altyazı indirildi",
  "history.subtitleFailed": "Altyazı başarısız oldu",
  "history.subtitleDeleted": "Altyazı silindi",
  "history.subtitleBlocklisted": "Altyazı engellendi",
  "history.downloadIgnored": "Yok sayıldı",
  "history.downloadMissing": "İstemcide görünmüyor",
  "history.actions": "Eylemler",
  "history.expandDetails": "Olay ayrıntılarını genişlet",
  "history.collapseDetails": "Olay ayrıntılarını daralt",
  "history.collectionId": "Koleksiyon kimliği",
  "history.episodeCountSingle": "1 bölüm",
  "history.episodeCountMultiple": "{{count}} bölüm",
  "history.unknownEvent": "Bilinmiyor",
  "history.noMore": "Başka olay yok",
  "history.pageRange": "{{start}}–{{end}}",
  "history.loadMore": "Daha fazla yükle",
  "history.placement": "Yerleştirme",
  "history.placementHardLink": "Sabit bağlantı yapıldı",
  "history.placementCopy": "Kopyalandı",
  "history.placementSymlink": "Sembolik bağlantı yapıldı",
  "history.placementRenamed": "Yerine taşındı",
  "history.placementAlreadyPresent": "Zaten kitaplıkta",
  "history.linkFallbackFailed":
    "Sabit bağlantı başarısız olduğu için kopyalandı",
  "history.linkFallbackNotPossible":
    "Burada sabit bağlantı mümkün olmadığı için kopyalandı",
  "history.linkFallbackUnverifiable":
    "Sabit bağlantı doğrulanamadığı için kopyalandı",
  "history.linkFallbackError": "hata {{code}}",
  "indexerErrors.title": "İndeksleyici hata geçmişi",
  "indexerErrors.scopedTitle": "{{indexer}} — hata geçmişi",
  "indexerErrors.history": "Hata geçmişi",
  "indexerErrors.refresh": "Yenile",
  "indexerErrors.retry": "Yeniden dene",
  "indexerErrors.loading": "İndeksleyici hataları yükleniyor…",
  "indexerErrors.loadingResponse": "Yakalanan yanıt yükleniyor…",
  "indexerErrors.loadMore": "Daha fazla yükle",
  "indexerErrors.noMore": "Başka yakalanan yanıt yok",
  "indexerErrors.loadError": "İndeksleyici hata geçmişi yüklenemedi.",
  "indexerErrors.detailLoadError": "Yakalanan yanıt yüklenemedi.",
  "indexerErrors.detailMissing": "Bu yakalanan yanıt artık kullanılamıyor.",
  "indexerErrors.empty": "Son 30 günde kaydedilmiş indeksleyici hatası yok.",
  "indexerErrors.retentionNotice":
    "İndeksleyici hataları 30 gün tutulur. HTTP yanıtları yakalanan başlıkları ve gövdeyi içerir; aktarım hatalarında yalnızca tanılama bilgisi tutulur.",
  "indexerErrors.occurred": "Oluşma",
  "indexerErrors.indexer": "İndeksleyici",
  "indexerErrors.operation": "İşlem",
  "indexerErrors.http": "HTTP",
  "indexerErrors.classification": "Sınıflandırma",
  "indexerErrors.message": "İleti",
  "indexerErrors.contentType": "İçerik türü",
  "indexerErrors.providerCode": "Sağlayıcı kodu {{code}}",
  "indexerErrors.expand": "Yakalanan yanıtı genişlet",
  "indexerErrors.collapse": "Yakalanan yanıtı daralt",
  "indexerErrors.response": "Yakalanan HTTP yanıtı",
  "indexerErrors.noHttpResponse":
    "HTTP yanıtı alınmadı; bu aktarım hatasının yalnızca tanılama ayrıntıları var.",
  "indexerErrors.headers": "Yanıt başlıkları",
  "indexerErrors.noHeaders": "Yanıt başlığı yakalanmadı.",
  "indexerErrors.body": "Yanıt gövdesi",
  "indexerErrors.formatted": "Biçimlendirilmiş",
  "indexerErrors.raw": "Ham",
  "indexerErrors.redacted": "[depolamadan önce gizlendi]",
  "indexerErrors.base64Value": "Base64",
  "indexerErrors.previewTruncated":
    "Önizleme, toplam {{size}} içinden ilk 1 MiB ile sınırlı. Yakalanan tüm baytları incelemek için gövdenin tamamını indirin.",
  "indexerErrors.emptyBody": "Yanıt gövdesi boş.",
  "indexerErrors.binaryBody":
    "Bu {{size}} boyutundaki yanıt geçerli UTF-8 değil. Yakalanan baytları incelemek için indirin.",
  "indexerErrors.downloadFullBody": "Gövdenin tamamını indir",
  "settings.autoBackupsTitle": "Otomatik yedeklemeler",
  "settings.autoBackupsDisabledMissingKeyToastTitle":
    "Otomatik yedeklemeler devre dışı bırakıldı",
  "settings.autoBackupsDisabledMissingKeyToastDescription":
    "Otomatik yedeklemeler artık kayıtlı bir yedek anahtarı gerektiriyor. Bir anahtar ayarlamak ve yeniden etkinleştirmek için Yedekler'i açın.",
  "settings.autoBackupsDisabledMissingKeyToastAction": "Yedekler'i aç",
  "settings.autoBackupsTime": "Günlük yedekleme saati",
  "settings.autoBackupsHour": "Saat",
  "settings.autoBackupsMinute": "Dakika",
  "settings.autoBackupsNextRun": "Sonraki otomatik yedekleme",
  "settings.autoBackupsNextRunNeedsKey": "Devre dışı (önce parolayı kaydedin)",
  "settings.autoBackupsKeyLabel": "Otomatik yedek anahtarı",
  "settings.autoBackupsKeyHelpLabel": "Otomatik yedek anahtarı hakkında",
  "settings.autoBackupsSetKey": "Otomatik yedek anahtarını ayarla",
  "settings.autoBackupsKeyAlreadySetHint": "(yedek anahtarı zaten ayarlı)",
  "settings.autoBackupsKeyCleared": "Yedek anahtarı temizlendi.",
  "settings.autoBackupsClearKeyTitle": "Yedek anahtarı temizlensin mi?",
  "settings.autoBackupsClearKeyConfirm":
    "Kayıtlı otomatik yedek anahtarı kaldırılacak. Onunla oluşturulmuş mevcut yedeklerin geri yüklenmesi için yine bu anahtar gerekir.",
  "settings.autoBackupsClearKeyConfirmBackupsOff":
    "Kayıtlı otomatik yedek anahtarı kaldırılacak ve yeni bir anahtar kaydedilene kadar otomatik yedeklemeler kapanacak. Onunla oluşturulmuş mevcut yedeklerin geri yüklenmesi için yine bu anahtar gerekir.",
  "settings.autoBackupsKeyClearedBackupsOff":
    "Yedek anahtarı temizlendi. Yeni bir anahtar kaydedilene kadar otomatik yedeklemeler kapalı.",
  "settings.autoBackupsKeyHelp":
    "Mevcut kayıtlı anahtarı korumak için alanı boş bırakın. Değiştirmek için boşluk dışında en az {{count}} karakterden oluşan yeni bir değer girin.",
  "settings.autoBackupsKeyRequired":
    "Otomatik yedeklemeler, boşluk dışında en az {{count}} karakterden oluşan kayıtlı bir yedek anahtarı gerektirir.",
  "settings.autoBackupsKeyTooShort":
    "Otomatik yedek anahtarları boşluk dışında en az {{count}} karakter olmalıdır.",
  "settings.autoBackupsShowKey": "Otomatik yedek anahtarını göster",
  "settings.autoBackupsHideKey": "Otomatik yedek anahtarını gizle",
  "settings.autoBackupsSaved": "Otomatik yedekleme ayarları kaydedildi.",
  "settings.backupLocationTitle": "Yedek konumu",
  "settings.backupLocationCustomPath": "Yedek klasörü",
  "settings.backupLocationBrowse": "Gözat",
  "settings.backupLocationEffectivePath": "Yedeklerin kaydedildiği yer",
  "settings.backupLocationReset": "Varsayılanı kullan",
  "settings.backupLocationResetTitle":
    "Varsayılan yedek klasörü kullanılsın mı?",
  "settings.backupLocationResetConfirm":
    "Yeni yedekler şuraya kaydedilecek: {{path}}. Mevcut yedekler oldukları yerde kalır ve geri geçene kadar gizlenir.",
  "settings.backupLocationPickerTitle": "Yedek klasörünü seç",
  "settings.backupLocationSaved": "Yedek konumu kaydedildi.",
  "settings.backupsEmpty": "Henüz yedek oluşturulmadı.",
  "settings.backupsCreate": "Yedek oluştur",
  "settings.backupsCreateTitle": "Yedek paketi oluştur",
  "settings.backupsCreateDescription":
    "Bu yedeği bir parolayla koruyun. Geri yükleme sırasında aynı parola gerekir.",
  "settings.backupsConfirmPassword": "Parolayı onayla",
  "settings.backupsPasswordMismatch": "Parolalar eşleşmiyor",
  "settings.backupsQueued": "Yedek oluşturma arka planda başladı.",
  "settings.backupsDeletedCount": "{{count}} yedek silindi.",
  "settings.backupsDeleteFailedCount": "{{count}} yedek silinemedi.",
  "settings.backupsCreating": "Oluşturuluyor",
  "settings.backupsReady": "Hazır",
  "settings.backupsInvalid": "Geçersiz",
  "settings.backupsFailed": "Başarısız",
  "settings.backupsEncrypted": "Şifreli",
  "settings.backupsPlaintext": "Düz metin",
  "settings.backupsManual": "Elle",
  "settings.backupsAutomatic": "Otomatik",
  "settings.backupsDownload": "İndir",
  "settings.backupsDelete": "Sil",
  "settings.backupsDeleteConfirm":
    "Bu yedek paketi sunucudan silinsin mi? İndirilmiş kopyalar etkilenmez.",
  "settings.backupsDeleteSelected": "Seçilileri sil",
  "settings.backupsDeleteSelectedConfirm":
    "Seçili {{count}} yedek paketi sunucudan silinsin mi? İndirilmiş kopyalar etkilenmez.",
  "settings.backupsSelect": "Seç: {{name}}",
  "settings.backupsSelectAll": "Tüm yedekleri seç",
  "settings.unsavedBackupChangesTitle": "Kaydedilmemiş yedekleme ayarları",
  "settings.unsavedBackupChangesConfirm":
    "Kaydedilmemiş yedekleme ayarı değişiklikleriniz var. Kaydetmeden çıkılsın mı?",
  "settings.recycleBin": "Geri dönüşüm kutusu",
  "settings.recycleBinEnabled": "Geri dönüşüm kutusunu etkinleştir",
  "settings.recycleBinEnabledHelp":
    "Silinen ve değiştirilen medya dosyaları kalıcı olarak kaldırılmadan önce geri dönüşüm kutusuna taşınır.",
  "settings.recycleBinEnabledReadonly":
    "Geri dönüşüm kutusu durumu, yapılandırmayı yönetebilen kullanıcılar tarafından denetlenir.",
  "settings.recycleBinPath": "Geri dönüşüm kutusu klasörü",
  "settings.recycleBinPathPlaceholder": "Her kitaplık kökünde .scryer-recycle",
  "settings.recycleBinPathHelp":
    "Her kitaplık kökünün içinde bir .scryer-recycle klasörü kullanmak için boş bırakın. Özel bir klasör, tüm kitaplık köklerinin dışında mutlak bir yol olmalıdır.",
  "settings.recycleBinPathFilesystemWarning":
    "Klasörü medyanızla aynı dosya sisteminde tutun. Farklı bir dosya sisteminde geri dönüşüm her dosyayı kopyalayıp ardından özgününü siler; bu daha yavaştır ve indirme istemcinizle paylaşılan sabit bağlantıları bozar.",
  "settings.recycleBinPathExistingItems":
    "Klasörü değiştirmek, zaten geri dönüşümde olan öğeleri yeni klasöre taşır. Taşınamayan bir öğe önceki klasörde kalır ve kaydettikten sonra burada listelenir.",
  "settings.recycleBinRetentionDays":
    "Geri dönüşümdeki dosyaların tutulma süresi (gün)",
  "settings.recycleBinRetentionDaysHelp":
    "Geri dönüşümdeki dosyalar bu kadar gün sonra kalıcı olarak silinir.",
  "settings.recycleBinRetentionDaysInvalid":
    "{{min}} ile {{max}} arasında tam gün sayısı girin.",
  "settings.recycleBinEffectivePaths":
    "Silinen dosyaların şu anda gittiği yer:",
  "settings.recycleBinNoEffectivePaths":
    "Henüz yapılandırılmış kitaplık kökü yok.",
  "settings.recycleBinValidationError":
    "Bu düzeltilene kadar otomatik temizlik duraklatıldı: {{error}}",
  "settings.recycleBinSection": "Geri dönüşümdeki medya dosyalarını yönet",
  "settings.recycleBinLibraryFilter": "Kitaplıklar",
  "settings.recycleBinEmpty": "Geri dönüşüm kutusu boş.",
  "settings.recycleBinNoManageableLibraries":
    "Geri dönüşüm kutusu öğe yönetimi için kullanılabilir kitaplık yok.",
  "settings.recycleBinRestore": "Geri yükle",
  "settings.recycleBinDelete": "Sil",
  "settings.recycleBinEmptyAll": "Geri dönüşüm kutusunu boşalt",
  "settings.recycleBinEmptyConfirm":
    "Geçerli geri dönüşüm kutusu görünümündeki {{count}} öğe kalıcı olarak silinsin mi? Bu işlem geri alınamaz.",
  "settings.recycleBinReason": "Neden",
  "settings.recycleBinSize": "Boyut",
  "settings.recycleBinRecycled": "Geri dönüşüme taşınma",
  "settings.recycleBinScheduledDeletion": "Zamanlanmış silme",
  "settings.recycleBinFilterPlaceholder":
    "Dosya veya yapım adına göre filtrele",
  "settings.recycleBinFilterAria":
    "Geri dönüşüm kutusu dosyalarını dosya veya yapım adına göre filtrele",
  "settings.recycleBinSelectedCount": "{{count}} seçili",
  "settings.recycleBinRestoreSelected": "Seçilileri geri yükle",
  "settings.recycleBinDeleteSelected": "Seçilileri sil",
  "settings.recycleBinClearSelection": "Seçimi temizle",
  "settings.recycleBinNoFilterMatches":
    "Bu filtreyle eşleşen geri dönüşüm kutusu dosyası yok.",
  "settings.recycleBinSelectAllFiltered":
    "Filtrelenen tüm geri dönüşüm kutusu dosyalarını seç",
  "settings.recycleBinSelectTitle": "Seç: {{title}}",
  "settings.recycleBinSelectFile": "Seç: {{name}}",
  "settings.recycleBinUnassociatedFiles": "İlişkilendirilmemiş dosyalar",
  "settings.recycleBinHistory": "İlgili yapım geçmişi",
  "settings.recycleBinHistoryFor": "İlgili geçmişi göster: {{name}}",
  "settings.recycleBinHistoryEmpty":
    "Bu kurulumda bağlantılı geçmiş yok. Yapım veya olaylar bulunmuyor olabilir ya da girdi, tutulan dosya ve edinim bağlantılarından daha eski olabilir.",
  "settings.recycleBinHistoryTruncated":
    "Bu özet, yapımın en son 5.000 edinim ve dosya olayından en fazla 50 ilgili olayı gösterir. Daha eski ilgili geçmiş dahil olmayabilir.",
  "settings.recycleBinFileCountOne": "{{count}} dosya",
  "settings.recycleBinFileCountOther": "{{count}} dosya",
  "settings.recycleBinBatchLimit":
    "Bir seferde en fazla {{count}} geri dönüşüm kutusu dosyası seçin.",
  "settings.recycleBinRestoreQueuedOne":
    "{{count}} geri dönüşüm kutusu dosyası için geri yükleme kuyruğa alındı.",
  "settings.recycleBinRestoreQueuedOther":
    "{{count}} geri dönüşüm kutusu dosyası için geri yükleme kuyruğa alındı.",
  "settings.recycleBinDeleteQueuedOne":
    "{{count}} geri dönüşüm kutusu dosyası için silme kuyruğa alındı.",
  "settings.recycleBinDeleteQueuedOther":
    "{{count}} geri dönüşüm kutusu dosyası için silme kuyruğa alındı.",
  "settings.recycleBinRestoreSelectedTitle":
    "Geri dönüşüm kutusu dosyalarını geri yükle",
  "settings.recycleBinRestoreOccupiedOne":
    "{{count}} hedef dolu. Geri yüklemeden önce iki dosyayı da tutmayı veya geçerli dosyayı geri dönüşüm kutusuna taşımayı seçin.",
  "settings.recycleBinRestoreOccupiedOther":
    "{{count}} hedef dolu. Geri yüklemeden önce iki dosyayı da tutmayı veya geçerli dosyayı geri dönüşüm kutusuna taşımayı seçin.",
  "settings.recycleBinRestoreDescriptionOne":
    "Seçili {{count}} dosyayı özgün yoluna geri yükle.",
  "settings.recycleBinRestoreDescriptionOther":
    "Seçili {{count}} dosyayı özgün yollarına geri yükle.",
  "settings.recycleBinRestoreBadFileOne":
    "1 öğe, yapımı için kötü olarak işaretlenmiş bir dosya.",
  "settings.recycleBinRestoreBadFileOther":
    "{{count}} öğe, yapımları için kötü olarak işaretlenmiş dosyalar.",
  "settings.recycleBinRestoreClearBadFiles":
    "Yine de geri yükle ve işaretlerini kaldır. Bu, o yapımları yönetme izni gerektirir.",
  "settings.recycleBinDeleteSelectedConfirmOne":
    "Seçili {{count}} geri dönüşüm kutusu dosyasını kalıcı olarak sil. Bu işlem geri alınamaz.",
  "settings.recycleBinDeleteSelectedConfirmOther":
    "Seçili {{count}} geri dönüşüm kutusu dosyasını kalıcı olarak sil. Bu işlem geri alınamaz.",
  "settings.recycleBinKeepBothAndRestore": "İkisini de tut ve geri yükle",
  "settings.recycleBinReplaceExistingAndRestore":
    "Mevcudu değiştir ve geri yükle",
  "settings.recycleBinKeepBoth": "İkisini de tut",
  "settings.recycleBinKeepBothDescription":
    "Çakışan dosyaları -restored sonekiyle geri yükle.",
  "settings.recycleBinReplaceExisting": "Mevcudu değiştir",
  "settings.recycleBinReplaceExistingDescription":
    "Her geçerli dosyayı geri dönüşüm kutusuna taşı, ardından seçili dosyayı yerine geri yükle.",
  "status.recycleBinSettingsSaved": "Geri dönüşüm kutusu ayarları kaydedildi.",
  "settings.recycleBinRelocatedOne":
    "Geri dönüşümdeki {{count}} öğe yeni klasöre taşındı.",
  "settings.recycleBinRelocatedOther":
    "Geri dönüşümdeki {{count}} öğe yeni klasöre taşındı.",
  "settings.recycleBinRelocationFailedOne":
    "Geri dönüşümdeki {{count}} öğe taşınamadı:",
  "settings.recycleBinRelocationFailedOther":
    "Geri dönüşümdeki {{count}} öğe taşınamadı:",
  "status.recycleBinSettingsSavedWithRelocationFailures":
    "Geri dönüşüm kutusu ayarları kaydedildi, ancak geri dönüşümdeki bazı öğeler taşınamadı.",
  "appUpgrade.title": "Uygulama yükseltmesi",
  "appUpgrade.subtitle": "Sürüm ve yükseltme yönetimi",
  "appUpgrade.upgradeNow": "Şimdi yükselt",
  "appUpgrade.confirmTitle": "Uygulama yükseltilsin mi?",
  "appUpgrade.confirmDescription":
    "Yükseltilecek sürüm: {{version}}. Devam edilsin mi?",
  "appUpgrade.confirmAction": "Yükseltmeyi başlat",
  "appUpgrade.restartNotice":
    "Scryer bu yükseltme sırasında yeniden başlayacak.",
  "appUpgrade.uacNotice":
    "Windows yerel bir yetki yükseltme istemi gösterecek.",
  "appUpgrade.startFailed": "Yükseltme başlatılamıyor.",
  "appUpgrade.targetChanged":
    "Kullanılabilir güncelleme değişti. Gözden geçirip yeniden deneyin.",
  "appUpgrade.loading": "Yükseltme durumu yükleniyor…",
  "appUpgrade.currentVersion": "Geçerli sürüm",
  "appUpgrade.availableVersion": "Kullanılabilir sürüm",
  "appUpgrade.noUpdate": "Güncelleme yok",
  "appUpgrade.installationKind": "Kurulum türü",
  "appUpgrade.managementOwner": "Yükseltmeyi yöneten",
  "appUpgrade.owner.inApp": "Scryer",
  "appUpgrade.owner.operator": "Yönetici",
  "appUpgrade.eligibility": "Yükseltme uygunluğu",
  "appUpgrade.eligibility.eligible":
    "Bu kurulum uygulama içinden yükseltilebilir.",
  "appUpgrade.eligibility.managed_by_docker":
    "Bu kurulum Docker tarafından yönetiliyor.",
  "appUpgrade.eligibility.managed_by_homebrew":
    "Bu kurulum Homebrew tarafından yönetiliyor.",
  "appUpgrade.eligibility.managed_by_winget":
    "Bu kurulum winget tarafından yönetiliyor.",
  "appUpgrade.eligibility.windows_supervised":
    "Bu Windows kurulumu dışarıdan denetleniyor.",
  "appUpgrade.eligibility.disabled_by_operator":
    "Uygulama içi yükseltmeler yönetici tarafından devre dışı bırakıldı.",
  "appUpgrade.eligibility.unsupported_layout":
    "Bu kurulum düzeni desteklenmiyor.",
  "appUpgrade.eligibility.install_dir_not_writable":
    "Kurulum dizini yazılabilir değil.",
  "appUpgrade.eligibility.app_bundle_translocated":
    "macOS, Scryer'ı geçici bir kopyadan çalıştırıyor. Scryer'ı Uygulamalar klasörünüze taşıyıp oradan açın.",
  "appUpgrade.eligibility.app_bundle_read_only_volume":
    "Scryer salt okunur bir birimden çalışıyor. Scryer'ı Uygulamalar klasörünüze sürükleyip oradan açın.",
  "appUpgrade.eligibility.app_bundle_not_tray_supervised":
    "Bu uygulama Scryer uygulaması tarafından başlatılmadı, bu yüzden yükseltmeden sonra yeniden başlatılamaz.",
  "appUpgrade.eligibility.unknown": "Yükseltme uygunluğu bilinmiyor.",
  "appUpgrade.rebootRequired":
    "Bu yükseltmeyi bitirmek için Windows'u yeniden başlatın.",
  "appUpgrade.activeRun": "Yükseltme sürüyor",
  "appUpgrade.latestRun": "Son yükseltme",
  "appUpgrade.runStatusLabel": "Durum: {{status}}",
  "appUpgrade.runStatus.queued": "Kuyrukta",
  "appUpgrade.runStatus.discovering": "Hazırlanıyor",
  "appUpgrade.runStatus.running": "Çalışıyor",
  "appUpgrade.runStatus.completed": "Tamamlandı",
  "appUpgrade.runStatus.warning": "Uyarılarla tamamlandı",
  "appUpgrade.runStatus.failed": "Başarısız",
  "appUpgrade.phase.checking": "Denetleniyor",
  "appUpgrade.phase.downloading": "İndiriliyor",
  "appUpgrade.phase.verifying": "Doğrulanıyor",
  "appUpgrade.phase.staging": "Hazırlanıyor",
  "appUpgrade.phase.applying": "Uygulanıyor",
  "appUpgrade.phase.awaiting_elevation": "Yetki yükseltme bekleniyor",
  "appUpgrade.phase.restarting": "Yeniden başlatılıyor",
  "appUpgrade.phase.reboot_required": "Yeniden başlatma gerekli",
  "appUpgrade.phase.unknown": "Çalışıyor",
  "appUpgrade.downloadProgress": "İndirilen: {{downloaded}} / {{total}}",
  "appUpgrade.downloadedBytes": "İndirilen: {{downloaded}}",
  "appUpgrade.operatorGuidance": "Yönetici tarafından yönetilen yükseltme",
  "appUpgrade.guidance.winget":
    "Bu komutu yönetici yetkili bir terminalde çalıştırın.",
  "appUpgrade.guidance.wingetCommand": "winget upgrade ScryerMedia.Scryer",
  "appUpgrade.guidance.docker":
    "Yeni görüntüyü çekin ve dağıtım yapılandırmanızı kullanarak kapsayıcıyı yeniden oluşturun.",
  "appUpgrade.guidance.homebrew": "Bu komutu bir terminalde çalıştırın.",
  "appUpgrade.guidance.homebrewCommand": "brew upgrade scryer",
  "appUpgrade.guidance.disabled":
    "Uygulama içi yükseltmeler bir ortam ayarıyla devre dışı bırakılmış.",
  "appUpgrade.guidance.disabledVariable": "SCRYER_DISABLE_SELF_UPGRADE",
  "appUpgrade.guidance.other":
    "Bu kurulumun yöneticisinin sağladığı yükseltme yöntemini kullanın.",
  "appUpgrade.installationKind.portable": "Taşınabilir",
  "appUpgrade.installationKind.directMsi": "Doğrudan MSI",
  "appUpgrade.installationKind.macosAppBundle": "macOS uygulaması",
  "appUpgrade.installationKind.docker": "Docker",
  "appUpgrade.installationKind.homebrew": "Homebrew",
  "appUpgrade.installationKind.winget": "winget",
  "appUpgrade.installationKind.windowsSupervised": "Windows denetimli",
  "appUpgrade.installationKind.disabled": "Devre dışı",
  "appUpgrade.installationKind.unsupported": "Desteklenmiyor",
  "appUpgrade.success": "Yükseltildi: {{version}}",
  "appUpgrade.failed": "Yükseltme başarısız oldu.",
  "settings.lifecycleRules": "Yaşam döngüsü kuralları",
  "nav.rules": "Kurallar",
  "settings.rulesScoring": "Puanlama kuralları",
  "settings.lifecycleNavRules": "Kurallar",
  "settings.lifecycleNavTry": "Bir kuralı dene",
  "settings.lifecycleNavHistory": "Geçmiş",
  "settings.lifecycleRuleAction": "Eylemler",
  "settings.lifecycleActionSequence": "Eylem dizisi",
  "settings.lifecycleSequenceObserveOnly": "Yalnızca deneme çalıştırması",
  "settings.lifecycleSequenceHistoryWaiting": "önceki bir adım bekleniyor",
  "settings.lifecycleSequenceHistorySearchRequested": "arama istendi",
  "settings.lifecycleSequenceHistorySearchAccepted": "kabul edildi",
  "settings.lifecycleSequenceHistoryJob": "iş {{id}}",
  "settings.lifecycleSequenceStepUnmonitor": "Takibi bırak",
  "settings.lifecycleSequenceStepDeleteFiles": "Dosyaları sil",
  "settings.lifecycleSequenceStepChangeQualityProfile":
    "Kalite profilini değiştir",
  "settings.lifecycleSequenceStepSearch": "Ara",
  "settings.lifecycleSequenceStepAddTags": "Etiket ekle",
  "settings.lifecycleSequenceStepRemoveTags": "Etiketleri kaldır",
  "settings.lifecycleSequenceStepDeleteTitleAndFiles":
    "Yapımı ve dosyaları sil",
  "settings.lifecycleRuleGraceDays": "Ek süre (gün)",
  "settings.lifecycleRuleGraceDaysHelp":
    "Her öğe ilk kez eşleştikten sonra eyleminin vadesi gelene kadar geçecek gün sayısı.",
  "settings.lifecycleRuleScheduleHelp":
    "Her kural kendi zamanlamasıyla çalışır. Bir çalıştırma kuralı değerlendirir, ardından ek süresi dolmuş adaylarına eylemi uygular. Zamanlamayı değiştirmek kuralın durumunu korur. Günlük, haftalık ve cron saatleri sunucunun yerel saatini kullanır.",
  "settings.lifecycleRuleScheduleManualHelp":
    "Bu kural kendiliğinden hiç çalışmaz. Onu Çalıştırmalar ve geçmiş bölümünden başlatın.",
  "settings.lifecycleRuleLibraries": "Uygulanan kitaplıklar",
  "settings.lifecycleRuleLibrariesHelp":
    "Tüm kitaplıklara uygulamak için boş bırakın.",
  "settings.lifecycleRuleLibrariesAll": "Tüm kitaplıklar",
  "settings.lifecycleRuleCreate": "Yaşam döngüsü kuralı oluştur",
  "settings.lifecycleRuleUpdate": "Yaşam döngüsü kuralını güncelle",
  "settings.lifecycleRuleCopy": "Yeni kural olarak kopyala",
  "settings.lifecycleRuleCreateNew": "Yeni yaşam döngüsü kuralı oluştur",
  "settings.lifecycleRuleValidationRequired":
    "Ad, eşleştirici kaynağı ve bir eylem gerekli.",
  "settings.lifecycleRuleConfirmDiscardTitle":
    "Kaydedilmemiş değişiklikler atılsın mı?",
  "settings.lifecycleRuleConfirmDiscardDescription":
    "Yaşam döngüsü kuralı düzenleyicisinde kaybolacak kaydedilmemiş değişiklikler var.",
  "settings.lifecycleRuleDeleting":
    "Yaşam döngüsü kuralı silinsin mi: {{name}}?",
  "settings.noLifecycleRulesFound": "Henüz yaşam döngüsü kuralı yok.",
  "settings.lifecycleActionDoNothing": "Hiçbir şey yapma",
  "settings.lifecycleActionUnmonitorScopeKeepFiles":
    "Kapsamın takibini bırak, dosyaları tut",
  "settings.lifecycleActionDeleteTitleAndFiles": "Yapımı ve dosyalarını sil",
  "settings.lifecycleActionUnmonitorTitleDeleteAllFiles":
    "Yapımın takibini bırak, tüm dosyaları sil",
  "settings.lifecycleActionUnmonitorShowDeleteExistingFiles":
    "Dizinin takibini bırak, mevcut dosyaları sil",
  "settings.lifecycleActionUnmonitorScopeDeleteFiles":
    "Kapsamın takibini bırak, dosyalarını sil",
  "settings.lifecycleActionUnmonitorSeasonDeleteFilesThenDeleteShowIfEmpty":
    "Sezonun takibini bırak, dosyalarını sil, ardından boşsa diziyi sil",
  "settings.lifecycleActionUnmonitorSeasonThenUnmonitorShowIfEmpty":
    "Sezonun takibini bırak, ardından boşsa dizinin takibini bırak",
  "settings.lifecycleActionChangeQualityProfileAndSearchIfChanged":
    "Kalite profilini değiştir ve değiştiyse ara",
  "settings.lifecyclePreviewTitle": "Önizleme",
  "settings.lifecyclePreviewSubtitle":
    "Eşleştiriciyi kapsamındaki yapımlar, sezonlar veya bölümler üzerinde çalıştırın. Önizleme neyin eşleşeceğini bildirir ve hiçbir şeyi değiştirmez.",
  "settings.lifecyclePreviewLibrary": "Kitaplık",
  "settings.lifecyclePreviewLibraryPlaceholder": "Bir kitaplık seçin",
  "settings.lifecyclePreviewLimit": "Öğeler",
  "settings.lifecyclePreviewLimitHelp":
    "Çalıştırma başına en fazla {{max}} öğe.",
  "settings.lifecyclePreviewRun": "Önizlemeyi çalıştır",
  "settings.lifecyclePreviewRunning": "Önizleme çalışıyor...",
  "settings.lifecyclePreviewNoTitles": "Hiçbir yapım değerlendirilmedi.",
  "settings.lifecyclePreviewColOutcome": "Sonuç",
  "settings.lifecyclePreviewColReasons": "Neden kodları",
  "settings.lifecyclePreviewOutcomeMatch": "EŞLEŞTİ",
  "settings.lifecyclePreviewOutcomeNoMatch": "EŞLEŞMEDİ",
  "settings.lifecyclePreviewOutcomeUnknown": "BİLİNMİYOR",
  "settings.lifecyclePreviewOutcomeError": "HATA",
  "settings.lifecyclePreviewMeta":
    "Değerlendirme: {{time}} · eşleştirici {{hash}}",
  "settings.lifecyclePreviewRuleSelect": "Kural",
  "settings.lifecyclePreviewRuleSelectPlaceholder": "Kayıtlı bir kural seçin",
  "settings.lifecycleRuleUpdated": "Yaşam döngüsü kuralı güncellendi.",
  "settings.lifecycleRuleCreated":
    "Yaşam döngüsü kuralı oluşturuldu ve devre dışı olarak kaydedildi.",
  "settings.lifecycleRuleDeleted": "Yaşam döngüsü kuralı silindi: {{name}}.",
  "settings.lifecycleRuleState": "Durum",
  "settings.lifecycleRuleStateHelp":
    "Devre dışı kurallar hiç değerlendirilmez. Deneme çalıştırması adayları üzerlerinde işlem yapmadan kaydeder. Etkin kurallar, her ek süre dolduğunda adayları üzerinde işlem yapar.",
  "settings.lifecycleRuleStateUpdated": "Güncellendi: {{name}}.",
  "settings.lifecycleRuleStateDisabled": "Devre dışı",
  "settings.lifecycleRuleStateDisabledHelp": "Hiç değerlendirilmez.",
  "settings.lifecycleRuleStateDryRun": "Deneme çalıştırması",
  "settings.lifecycleRuleStateDryRunHelp": "Adayları kaydeder; işlem yapmaz.",
  "settings.lifecycleRuleStateEnabled": "Etkin",
  "settings.lifecycleRuleStateEnabledHelp":
    "Ek süreleri dolduğunda adaylar üzerinde işlem yapar.",
  "settings.lifecycleRuleEditedSinceEnabled":
    "Etkinleştirildikten sonra düzenlendi. Adayları gözden geçirip yeniden etkinleştirin.",
  "settings.lifecycleRuleSystemOwned": "Yerleşik",
  "settings.lifecycleRuleView": "Görüntüle",
  "settings.lifecycleRuleViewTitle": "Yerleşik kuralı görüntüle",
  "settings.lifecycleRuleSystemOwnedNote":
    "Bu kural Scryer ile birlikte gelir ve düzenlenemez. Durumunu kural listesinden ayarlayın.",
  "settings.lifecycleSwitchEnabled": "Yaşam döngüsü",
  "settings.lifecycleSwitchEnabledHelp":
    "Bu kurulumda kuralları değerlendir ve adaylarını göster.",
  "settings.lifecycleSwitchActionsPaused": "Tüm eylemleri duraklat",
  "settings.lifecycleSwitchActionsPausedHelp":
    "Duraklatıldığında etkin kurallar adayları kaydetmeye devam eder, ancak hiçbir şeyin takibi bırakılmaz, değiştirilmez veya silinmez.",
  "settings.lifecycleSwitchesLocked":
    "Yaşam döngüsü anahtarlarını okumak sistem ayarları izni gerektirir. Yaşam döngüsü kurallarının açık olup olmadığını ve eylemlerin duraklatılıp duraklatılmadığını bir yöneticiye sorun.",
  "settings.lifecycleSwitchesUpdated": "Yaşam döngüsü ayarları güncellendi.",
  "settings.lifecycleUnpauseConfirmTitle":
    "Yaşam döngüsü eylemleri sürdürülsün mü?",
  "settings.lifecycleUnpauseConfirmBody":
    "Etkin kurallar, dosya silen kurallar dahil, her ek süre dolduğunda adayları üzerinde işlem yapacak.",
  "settings.lifecycleUnpauseConfirmAction": "Eylemleri sürdür",
  "settings.lifecycleCandidatesEmptyLifecycleOff":
    "Bu kurulumda yaşam döngüsü kuralları açık değil, bu yüzden aday gösterilmiyor.",
  "settings.lifecycleCandidatesEmptyAllDisabled":
    "Her kural devre dışı, bu yüzden hiçbir şey değerlendirilmiyor. Önce bir kuralı Deneme çalıştırması olarak ayarlayın.",
  "settings.lifecycleArmDestructiveIntro":
    "“{{name}}” kuralı dosya siler. Etkinleştirildikten sonra, eylemler duraklatılmadıkça, her ek süre dolduğunda aşağıdaki adaylar üzerinde işlem yapar.",
  "settings.lifecycleArmDestructiveTitle":
    "Dosya silen bir kural etkinleştirilsin mi?",
  "settings.lifecycleArmDestructiveLoading":
    "Bu kuralın zaten tuttuğu adaylar sayılıyor…",
  "settings.lifecycleArmDestructiveCount":
    "{{count}} aday üzerinde işlem yapılabilir.",
  "settings.lifecycleArmDestructiveNoCandidates":
    "Bu kural şu anda üzerinde işlem yapılabilecek aday tutmuyor.",
  "settings.lifecycleArmDestructiveCountChanged":
    "Aday sayısı değişti: bu kural artık {{count}} aday tutuyor. Devam etmek için geçerli sayıyı onaylayın.",
  "settings.lifecycleArmDestructiveAcknowledge":
    "{{count}} yapım için dosya silmeyi etkinleştir.",
  "settings.lifecycleArmDestructiveConfirm": "Etkinleştir",
  "settings.lifecycleCandidatesTitle": "Yakında gidecekler",
  "settings.lifecycleCandidatesSubtitle":
    "Bir kuralın eşleştirdiği yapımlar, vadesi en yakın olan önce. Buradakilerin hiçbiri üzerinde henüz işlem yapılmadı.",
  "settings.lifecycleCandidatesFilterRule": "Kural",
  "settings.lifecycleCandidatesFilterState": "Durum",
  "settings.lifecycleCandidatesFilterLibrary": "Kitaplık",
  "settings.lifecycleCandidatesAllRules": "Tüm kurallar",
  "settings.lifecycleCandidatesAllStates": "Tüm durumlar",
  "settings.lifecycleCandidatesAllLibraries": "Tüm kitaplıklar",
  "settings.lifecycleCandidatesColRule": "Kural",
  "settings.lifecycleCandidatesColState": "Durum",
  "settings.lifecycleCandidatesColFirstMatched": "İlk eşleşme",
  "settings.lifecycleCandidatesColDue": "Vade",
  "settings.lifecycleCandidatesHeldSince": "Bekletilme başlangıcı: {{time}}",
  "settings.lifecycleCandidatesEmpty": "Bu filtrelerle eşleşen aday yok.",
  "settings.lifecycleCandidateExclude": "Bu yapımı hariç tut",
  "settings.lifecycleCandidateStateObserving": "Gözlemleniyor",
  "settings.lifecycleCandidateStatePendingAction": "Eylem bekliyor",
  "settings.lifecycleCandidateStateDue": "Vadesi geldi",
  "settings.lifecycleCandidateStateExecuting": "Yürütülüyor",
  "settings.lifecycleCandidateStateSucceeded": "Başarılı",
  "settings.lifecycleCandidateStateFailed": "Başarısız",
  "settings.lifecycleCandidateStateCanceled": "İptal edildi",
  "settings.lifecycleCandidateStateExcluded": "Hariç tutuldu",
  "settings.lifecycleCandidateStateBlocked": "Engellendi",
  "settings.lifecycleCountdownDueNow": "Vadesi şimdi",
  "settings.lifecycleCountdownInMinutes": "{{count}} dk içinde",
  "settings.lifecycleCountdownInHours": "{{count}} sa içinde",
  "settings.lifecycleCountdownInDays": "{{count}} gün içinde",
  "settings.lifecycleCountdownOverdueMinutes": "{{count}} dk gecikti",
  "settings.lifecycleCountdownOverdueHours": "{{count}} sa gecikti",
  "settings.lifecycleCountdownOverdueDays": "{{count}} gün gecikti",
  "settings.lifecycleRunScope": "Kapsam",
  "settings.lifecycleRunScopeAll": "Her kural",
  "settings.lifecycleRunEvaluationNow": "Şimdi değerlendir",
  "settings.lifecycleRunEvaluationRunning": "Değerlendiriliyor…",
  "settings.lifecycleRunActionsNow": "Eylemleri şimdi çalıştır",
  "settings.lifecycleRunActionsRunning": "Eylemler çalışıyor…",
  "settings.lifecycleRunActionsNeedsRule":
    "Şimdi üzerinde işlem yapmak için yukarıdan bir kural seçin.",
  "settings.lifecycleRunActionsHeldHelp":
    "Şimdi işlem yapmak, her zamanlanmış çalıştırmada olduğu gibi önce kuralı değerlendirir, bu yüzden bekletilen yapımlara yeniden bakar. Değerlendirmenin eklediği ve vadesi zaten gelmiş bir yapım, örneğin ek süresi olmayan bir kural altında, silmeler dahil aynı çalıştırmada işleme alınır.",
  "error.reason.LIFECYCLE_ACTION_RUN_RULE_REQUIRED":
    "Üzerinde işlem yapılacak kuralı seçin. Kurallar yalnızca kendileri için işlem yapar, bu yüzden şimdi işlem yapmak tek bir kural gerektirir.",
  "settings.lifecycleRunStarted": "Çalıştırma başladı.",
  "settings.lifecycleRunNotStarted": "Hiçbir şey başlatılmadı: {{message}}",
  "settings.lifecycleEvaluationRunsTitle": "Değerlendirme çalıştırmaları",
  "settings.lifecycleEvaluationRunsEmpty":
    "Henüz kaydedilmiş değerlendirme çalıştırması yok.",
  "settings.lifecycleActionRunsTitle": "Eylem çalıştırmaları",
  "settings.lifecycleActionRunsEmpty":
    "Henüz kaydedilmiş eylem çalıştırması yok.",
  "settings.lifecycleRunColStarted": "Başlangıç",
  "settings.lifecycleRunColStatus": "Durum",
  "settings.lifecycleRunColCounts": "Sayılar",
  "settings.lifecycleRunColDuration": "Süre",
  "settings.lifecycleRunCounts":
    "{{evaluated}} değerlendirildi · {{matched}} eşleşti · {{noMatch}} eşleşmedi · {{unknown}} bilinmiyor · {{errors}} hata",
  "settings.lifecycleRunDuration": "{{seconds}} sn",
  "settings.lifecycleRunRevision": "rev {{revision}}",
  "settings.lifecycleRunStatusRunning": "Çalışıyor",
  "settings.lifecycleRunStatusSucceeded": "Başarılı",
  "settings.lifecycleRunStatusFailed": "Başarısız",
  "settings.lifecycleRunStatusHeld": "Bekletildi",
  "settings.lifecycleRunStatusAlreadySatisfied": "Zaten karşılanmış",
  "settings.lifecycleRunStatusSkipped": "Atlandı",
  "settings.lifecycleActionRunColAttempt": "Deneme",
  "settings.lifecycleExclusionsTitle": "Hariç tutulanlar",
  "settings.lifecycleExclusionsSubtitle":
    "Bir yaşam döngüsü kuralının asla işlem yapmaması gereken yapımlar. Genel bir hariç tutma her kurala uygulanır.",
  "settings.lifecycleExclusionsEmpty": "Hariç tutulan yok.",
  "settings.lifecycleExclusionColScope": "Kapsam",
  "settings.lifecycleExclusionColReason": "Neden",
  "settings.lifecycleExclusionColCreated": "Eklenme",
  "settings.lifecycleExclusionScopeGlobal": "Her kural",
  "settings.lifecycleExclusionRemove": "Hariç tutmayı kaldır",
  "settings.lifecycleExclusionRemoved": "Hariç tutma kaldırıldı: {{title}}.",
  "settings.lifecycleExclusionRemoving":
    "Hariç tutma kaldırılsın mı: {{title}}?",
  "settings.lifecycleExcludeTitle": "Yaşam döngüsü kurallarından hariç tut",
  "settings.lifecycleExcludeBody":
    "“{{title}}” bir sonraki değerlendirmeden itibaren hariç tutulacak ve adayı hariç tutulanlara geçecek.",
  "settings.lifecycleExcludeScope": "Kapsam",
  "settings.lifecycleExcludeScopeGlobal": "Her kural",
  "settings.lifecycleExcludeReason": "Neden",
  "settings.lifecycleExcludeReasonPlaceholder":
    "Bu yapımın neden hariç tutulduğu (isteğe bağlı)",
  "settings.lifecycleExcludeConfirm": "Hariç tut",
  "settings.lifecycleExcluded":
    "Yaşam döngüsü kurallarından hariç tutuldu: {{title}}.",
  "settings.refLifecycleTitle": "Yaşam döngüsü girdisi başvurusu",
  "settings.refLifecycleIntro":
    "Her yaşam döngüsü kuralı, öğe başına bir girdi nesnesi alır: input.subject neyin değerlendirildiğini belirtir, input.library nerede bulunduğunu söyler, input.facts olgu anlık görüntüsünü taşır ve değerlendirme zarfı doğrudan input üzerindedir. Bir olgu düz bir değerdir ve bildirilecek bir şey olmadığında anahtar hiç bulunmaz; bu yüzden bir durum denetimi değil, input.facts.monitored yazın. Bir kural, Scryer'ın o öğe için gözlemleyemediği bir olguyu okursa Scryer öğeyi sizin için bekletir; bu korumayı hiçbir zaman kendiniz yazmanız gerekmez.",
  "settings.refLifecycleOutputTitle": "Kural çıktısı",
  "settings.refLifecycleOutputIntro":
    "Bir kural ne yapılacağını actions tanımlayarak, isteğe bağlı olarak da unknown ve reasons ile belirtir. En az bir eylem bir öğe için geçerliyse o öğe eşleşir. Tam olarak bu biçimde olmayan bir karar zorla dönüştürülmez, reddedilir.",
  "settings.refLifecycleOutputUnknown":
    "unknown — boolean. Kuralın kendisi karar vermek için yeterince göremediğinde ayarlayın; unknown her zaman eşleşmeye üstün gelir. Scryer'ın gözlemleyemediği olgular sizin için zaten ele alınır, bu yüzden bu yalnızca kendi yargılarınız içindir.",
  "settings.refLifecycleOutputReasons":
    "reasons — kararı açıklayan, her biri en fazla 120 karakterlik, en fazla 32 kısa makine kodundan oluşan bir liste veya küme. Adayda saklanır ve önizlemede gösterilir.",
  "settings.refLifecycleOutputNoPackage":
    "package veya import satırı yazmayın. Scryer kuralı saklarken ikisini de ekler ve düzenleyici için geri çıkarır.",
  "settings.refLifecycleSectionInput": "— Değerlendirme zarfı",
  "settings.refLifecycleInputSchemaVersion":
    "Bu kuralın yazıldığı yaşam döngüsü girdi belgesinin sürümü",
  "settings.refLifecycleInputEvaluationTime":
    "Her öğe aynı saatle karşılaştırılsın diye çalıştırma başına bir kez yakalanan RFC3339 anı. Tarih hesapları için bunu kullanın; time.now_ns() vardır, ancak aynı öğenin yeniden denemede farklı karar vermesine yol açar.",
  "settings.refLifecycleSectionSubject":
    "— Değerlendirilen yapım, sezon veya bölüm",
  "settings.lifecycleFileSummary": "{{count}} dosya · {{size}}",
  "settings.lifecycleTestTitle": "Test edilecek bir yapım seçin",
  "settings.lifecyclePreviewExcluded": "Eylemlerden hariç tutuldu",
  "settings.lifecyclePreviewEstimatedDue": "Şimdi eşleşirse: {{time}}",
  "settings.lifecyclePreviewDue": "Ek süre sonu: {{time}}",
  "settings.lifecyclePreviewSubject": "Test öğesi",
  "settings.lifecyclePreviewSample": "Kitaplık örneği",
  "settings.lifecycleRuleTemplate": "Şablon",
  "settings.lifecycleRuleTemplatePlaceholder": "Bir şablondan başla",
  "settings.lifecycleFileDeleted": "Silindi",
  "settings.lifecycleFilePending": "Bekliyor",
  "settings.lifecycleFileColPath": "Dosya",
  "settings.lifecycleFileResults": "Dosya sonuçları",
  "settings.lifecycleFileProgress":
    "{{completed}} silindi · {{remaining}} kaldı",
  "settings.refLifecycleSubjectId":
    "Seçili kapsam için Scryer yapım, koleksiyon veya bölüm kimliği",
  "settings.refLifecycleCollectionId":
    "Sezon ve bölüm öğeleri için, biliniyorsa, sahip sezon koleksiyonunun kimliği",
  "settings.refLifecycleSubjectKind":
    "Değerlendirilen ayrıntı düzeyi: title, season veya episode",
  "settings.refLifecycleSubjectTitleId":
    "Öğenin ait olduğu yapımın Scryer tanımlayıcısı",
  "settings.refLifecycleSubjectSeasonNumber":
    "Sezon ve bölüm öğeleri için, biliniyorsa, sezon numarası",
  "settings.refLifecycleSubjectEpisodeId":
    "Bölüm tanımlayıcısı; yalnızca bölüm öğelerinde bulunur",
  "settings.refLifecycleSubjectFacet":
    "Yapımın medya türü (movie, series, anime)",
  "settings.refLifecycleSubjectName":
    "Yapımın, sezonun veya bölümün görünen etiketi",
  "settings.refLifecycleSubjectYear": "Biliniyorsa yapımın çıkış yılı",
  "settings.refLifecycleSectionLibrary": "— Öğenin bulunduğu kitaplık",
  "settings.refLifecycleLibraryId": "Öğeyi barındıran kitaplığın tanımlayıcısı",
  "settings.refLifecycleLibraryName": "O kitaplığın görünen adı",
  "settings.refLifecycleSectionQualityProfile":
    "— Bu değerlendirmenin ait olduğu kalite profili",
  "settings.refLifecycleQualityProfileId":
    "Biliniyorsa kalite profilinin kimliği",
  "settings.refLifecycleQualityProfileName":
    "Biliniyorsa kalite profilinin adı",
  "settings.refLifecycleQualityProfileMain":
    "Yapımın ana kalite profili olup olmadığı",
  "settings.refLifecycleQualityProfileEvaluation":
    '"title" tüm dosyalar üzerinden yapım genelindeki eylemlere karar verir; "quality_profile" yalnızca bu profilin dosyaları için dosya, arama, kalite profili ve altyazı eylemlerine karar verir',
  "settings.refLifecycleSectionSeason": "Sezon (yalnızca sezon kural başları)",
  "settings.refLifecycleSeasonId": "Karar verilen sezonun kimliği.",
  "settings.refLifecycleSeasonFacts":
    "Sezonun kendi olguları; delete_season_files gibi sezon kural başlarınca okunur.",
  "settings.refLifecycleSeasonObservations":
    "Sezonun olguları için gözlem zarfları.",
  "settings.refLifecycleSectionEpisode": "Bölüm (yalnızca bölüm kural başları)",
  "settings.refLifecycleEpisodeId": "Karar verilen bölümün kimliği.",
  "settings.refLifecycleEpisodeNumber":
    "Biliniyorsa sezonu içindeki bölüm numarası.",
  "settings.refLifecycleEpisodeFacts":
    "Bölümün kendi olguları; delete_episode_files gibi bölüm kural başlarınca okunur.",
  "settings.refLifecycleEpisodeObservations":
    "Bölümün olguları için gözlem zarfları.",
  "settings.refLifecycleFactsStorageRoots":
    "Öğenin dosyalarının bulunduğu her yapılandırılmış kök için, o kökün boş alanıyla birlikte bir girdi. Bu köklerden herhangi biri okunamazsa unknown.",
  "settings.refLifecycleSectionStorageRoots": "Depolama kökü",
  "settings.refLifecycleStorageRootId": "Yapılandırılmış kökün kimliği.",
  "settings.refLifecycleStorageRootPath": "Yapılandırılmış kökün yolu.",
  "settings.refLifecycleStorageRootAvailableBytes":
    "Kökün bulunduğu birimdeki boş bayt.",
  "settings.refLifecycleStorageRootTotalBytes":
    "Kökün bulunduğu birimdeki toplam bayt.",
  "settings.refLifecycleStorageRootAvailablePercent":
    "Kökün bulunduğu birimdeki boş alan, toplamın yüzdesi olarak.",
  "settings.refLifecycleFactsStorageRootsValue":
    "Biliniyorsa öğenin dosyalarının bulunduğu kökler.",
  "settings.refLifecycleSectionFacts":
    "— Olgu anlık görüntüsü; her olgu düz bir değerdir ve olgu yoksa ya da gözlemlenemediyse anahtar bulunmaz",
  "settings.refLifecycleFactsMonitored": "Öğenin takip edilip edilmediği",
  "settings.refLifecycleFactsTags":
    "Sahip yapımdan devralınan, bir yöneticinin Ayarlar'da tuttuğu etiket kayıt defterinden gelen küçük harfli kullanıcı tanımlı etiketler; ayrılmış scryer: ayar girdileri hariçtir",
  "settings.refLifecycleFactsQualityProfileId":
    "Sahip yapımdan devralınan kalite profili",
  "settings.refLifecycleFactsAddedAt": "Öğenin kitaplığa eklendiği zaman",
  "settings.refLifecycleFactsAddedByUserId":
    "Öğeyi hangi kullanıcının eklediği; bir tarama veya keşif oluşturduysa bulunmaz",
  "settings.refLifecycleFactsAddedByUsername": "Öğeyi ekleyen kullanıcının adı",
  "settings.refLifecycleFactsRequested":
    "Öğeyi bir medya isteğinin oluşturup oluşturmadığı",
  "settings.refLifecycleFactsRequestedByUserIds":
    "Öğeyi isteyen kullanıcılar: gönderen ve varsa ek isteyenler",
  "settings.refLifecycleFactsRequestedByUsernames": "Bu isteyenlerin adları",
  "settings.refLifecycleFactsRequestedAt": "Yapımın ilk istendiği zaman",
  "settings.refLifecycleFactsFirstImportedAt":
    "Öğe için ilk dosyanın içe aktarıldığı zaman",
  "settings.refLifecycleFactsLastUpgradedAt":
    "Öğenin son yükseltme aldığı zaman. Henüz toplanmıyor, bu yüzden her zaman unknown.",
  "settings.refLifecycleFactsHasFile":
    "Öğenin diskte en az bir dosyası olup olmadığı",
  "settings.refLifecycleFactsFileCount": "Öğenin diskte kaç dosyası olduğu",
  "settings.refLifecycleFactsTotalFileSizeBytes":
    "Öğenin dosyalarının diskteki toplam boyutu",
  "settings.refLifecycleFactsFiles":
    "Öğenin dosyaları, dosya başına medya ayrıntısıyla",
  "settings.refLifecycleFactsEpisodeCount": "Öğenin kapsadığı bölüm sayısı",
  "settings.refLifecycleFactsEpisodeFileCount":
    "Bu bölümlerden kaçının dosyası olduğu",
  "settings.refLifecycleFactsMonitoredEpisodeCount":
    "Bu bölümlerden kaçının takip edildiği",
  "settings.refLifecycleFactsPolicySkippedEpisodeCount":
    "Bu bölümlerden kaçının, dolgu veya özet ilkesi onları atladığı için takip edilmediği",
  "settings.refLifecycleFactsEpisodePositionByAirDate":
    "Dizisi içinde yayın tarihine göre bölüm sırası",
  "settings.refLifecycleFactsSeasonPositionByAirDate":
    "En yeni uygun indirilmiş bölüme göre sezon sırası",
  "settings.refLifecycleFactsActiveDownloads":
    "Öğenin süren bir indirmesi olup olmadığı. Henüz toplanmıyor, bu yüzden her zaman unknown.",
  "settings.refLifecycleFactsWatchedByUserIds":
    "Öğeyi izleyen kullanıcılar. Bir sezon veya dizinin tamamı için yalnızca, dosyası eksik bölümler dahil, içindeki yayınlanmış her bölümü izleyen kullanıcılar. Gelecekteki bölümler hariçtir; çözülmemiş yayın tarihleri veya eksik sinyaller unknown olur. Yayınlanmış bölümü olmayan bir sezon veya dizi hiçbir zaman tamamlanmış sayılmaz.",
  "settings.refLifecycleFactsLastWatchedAt":
    "Öğenin herhangi biri tarafından en son oynatıldığı zaman",
  "settings.refLifecycleFactsWatchedByUsernames":
    "Öğeyi izleyen kullanıcıların adları",
  "settings.refLifecycleFactsWatchedByUsers":
    "Öğeyi izleyen her kullanıcı, son oynatması ve kaç kez oynattığıyla",
  "settings.refLifecycleFactsWatchedByAnyRequester":
    "Öğeyi isteyenlerden en az birinin onu oynatıp oynatmadığı",
  "settings.refLifecycleFactsWatchedByAllRequesters":
    "Öğeyi isteyenlerin her birinin onu oynatıp oynatmadığı",
  "settings.refLifecycleFactsRequestLeaseState":
    "Öğenin istek kiralarının toplu durumu: none, dormant, active veya expired",
  "settings.refLifecycleFactsRequestLeaseExpiresAt":
    "Öğe üzerindeki son geçerli kiranın bittiği zaman",
  "settings.refLifecycleFactsActiveRetentionClaims":
    "Öğeyi hâlâ tutan istek kirası sayısı",
  "settings.refLifecycleFactsListsAddedByList":
    "Öğeyi kitaplığa bir kişinin değil bir listenin ekleyip eklemediği",
  "settings.refLifecycleFactsListsOnEnabledList":
    "Ortak veya kişisel, etkin herhangi bir listenin öğeyi hâlâ listeleyip listelemediği",
  "settings.refLifecycleFactsListsNames":
    "Öğeyi hâlâ listeleyen etkin ortak listelerin adları",
  "settings.refLifecycleFactsListsLeftAll":
    "Öğeyi bir zamanlar listeleyen her listenin onu çıkarıp çıkarmadığı",
  "settings.refLifecycleFactsListsLeftAt": "Son listenin öğeyi çıkardığı zaman",
  "settings.refLifecycleFactsListsLastListName":
    "Öğenin en son ayrıldığı ortak liste",
  "settings.refLifecycleFactsListsEnabledIds":
    "Öğeyi hâlâ listeleyen, ortak veya kişisel, etkin listelerin tanımlayıcıları",
  "settings.refLifecycleFactsListsPublicCount":
    "Öğeyi hâlâ listeleyen ortak liste sayısı",
  "settings.refLifecycleFactsListsPersonalCount":
    "Öğeyi hâlâ listeleyen kişisel liste sayısı",
  "settings.refLifecycleFactsListsFirstSeenAt":
    "Öğeyi hâlâ tutan bir listenin onu ilk listelediği zaman",
  "settings.refLifecycleFactsListsLastSeenAt":
    "Öğeyi hâlâ tutan bir listenin onu son listelediği zaman",
  "settings.refLifecycleFactsListsDaysOnList":
    "Öğeyi hâlâ tutan bir listenin onu ilk listelemesinden bu yana geçen tam gün",
  "settings.refLifecycleFactsListsBestRank":
    "Öğeyi hâlâ tutan herhangi bir listenin ona verdiği en iyi (en düşük) sıra",
  "settings.refLifecycleFactsListsOnLeave":
    "Öğeyi tutan etkin listelerin onu çıkardığında ne yaptığı",
  "settings.refLifecycleFactsListsLeftHandled":
    "Her liste ayrılışının ayrılma eyleminin uygulanıp uygulanmadığı",
  "settings.refLifecycleFactsListsMembershipStates":
    "Öğenin onu hâlâ tutan listelerdeki durumları",
  "settings.refLifecycleFactsRequestOrigin":
    "Yapımı oluşturan isteğin nereden geldiği",
  "settings.refLifecycleFactsRequestListName": "Yapımı isteyen ortak liste",
  "settings.refLifecycleObsStatus":
    "known, absent veya unknown. absent, kaynağın yanıt verdiği ve değerin olmadığı anlamına gelir; unknown, Scryer'ın öğrenemediği anlamına gelir. value okumadan önce bunu sınayın; unknown bir olgu hiçbir zaman false, 0 veya boş dizeye dönüştürülmez.",
  "settings.refLifecycleSectionObservations":
    "— Aynı olgular, absent ile unknown arasını ayırması veya nedeni okuması gereken kurallar için tam zarflar olarak. Bir olguyu buradan okumak o olguyu otomatik bekletmenin dışına çıkarır: üç değerli yanıtın sorumluluğunu siz üstlenirsiniz.",
  "settings.refLifecycleSectionObsFiles":
    "— input.observations.files.value içindeki her dosya için bir girdi",
  "settings.refLifecycleObsObservedAt":
    "Kaynak bir zaman kaydettiyse değerin gözlemlendiği zaman",
  "settings.refLifecycleObsReason":
    "Olgunun neden unknown olduğunu veya absent bir olgunun neden değeri olmadığını açıklayan kalıcı makine kodu",
  "settings.refLifecycleFactsMonitoredValue": "Öğe takip ediliyorsa true",
  "settings.refLifecycleFactsTagsValue":
    "Yönetici etiket kayıt defterinden küçük harfli kullanıcı tanımlı etiket adları; ayrılmış scryer: ayar girdileri asla dahil değildir",
  "settings.refLifecycleFactsQualityProfileIdValue":
    "Atanan kalite profilinin tanımlayıcısı",
  "settings.refLifecycleFactsAddedAtValue":
    "Öğenin eklendiği RFC3339 zaman damgası",
  "settings.refLifecycleFactsAddedByUserIdValue":
    "Öğeyi ekleyen kullanıcının tanımlayıcısı; kimse eklemediyse neden title_added_by_system olur",
  "settings.refLifecycleFactsAddedByUsernameValue":
    "O kullanıcının kullanıcı adı; hesap artık yoksa user_not_found nedeniyle unknown",
  "settings.refLifecycleFactsRequestedValue":
    "Öğeyi en az bir medya isteği oluşturduysa true; aksi halde doğrulanmış false",
  "settings.refLifecycleFactsRequestedByUserIdsValue":
    "Yinelenenleri çıkarılmış isteyen tanımlayıcıları; öğe istenmediyse boş liste",
  "settings.refLifecycleFactsRequestedByUsernamesValue":
    "İsteyenlerin kullanıcı adları; bu hesaplardan herhangi biri artık yoksa user_not_found nedeniyle unknown",
  "settings.refLifecycleFactsRequestedAtValue":
    "Yapımı oluşturan en eski isteğin RFC 3339 zamanı; onu hiçbir istek oluşturmadıysa title_not_requested nedeniyle absent",
  "settings.refLifecycleFactsFirstImportedAtValue":
    "İlk içe aktarmanın RFC3339 zaman damgası",
  "settings.refLifecycleFactsLastUpgradedAtValue":
    "Her zaman not_yet_collected nedeniyle unknown: Scryer henüz yükseltmeleri kaydetmiyor, bu yüzden bunu okuyan bir kural bekletilir",
  "settings.refLifecycleFactsHasFileValue": "Diskte en az bir dosya varsa true",
  "settings.refLifecycleFactsFileCountValue": "Diskteki dosya sayısı",
  "settings.refLifecycleFactsTotalFileSizeBytesValue":
    "Bu dosyaların bayt cinsinden toplam boyutu",
  "settings.refLifecycleFactsFilesValue":
    "Dosya başına bir girdi; aşağıdaki input.observations.files.value[] bölümüne bakın",
  "settings.refLifecycleFactsEpisodeCountValue": "Kapsamdaki bölüm sayısı",
  "settings.refLifecycleFactsEpisodeFileCountValue":
    "Bu bölümlerden dosyası olanların sayısı",
  "settings.refLifecycleFactsMonitoredEpisodeCountValue":
    "Bu bölümlerden takip edilenlerin sayısı",
  "settings.refLifecycleFactsPolicySkippedEpisodeCountValue":
    "Bu bölümlerden dolgu veya özet ilkesince takip dışı bırakılanların sayısı; anime olmayan bir yapım için her zaman 0",
  "settings.refLifecycleFactsEpisodePositionByAirDateValue":
    "1. sıra, uygun, indirilmiş ve yayınlanmış en yeni özel olmayan bölümdür. Eşit yayın tarihlerinde sezon ve bölüm numaraları, ardından kalıcı kimlikler kullanılır.",
  "settings.refLifecycleFactsSeasonPositionByAirDateValue":
    "1. sıra, uygun, indirilmiş ve yayınlanmış en yeni özel olmayan bölüme sahip sezondur. Korunan dosyalar yine bir sıra kaplar.",
  "settings.refLifecycleFactsActiveDownloadsValue":
    "Her zaman not_yet_collected nedeniyle unknown: indirme durumu henüz okunmuyor, bu yüzden bunu okuyan bir kural bekletilir",
  "settings.refLifecycleFactsWatchedByUserIdsValue":
    "Onu oynatan herkesin sıralanmış ve yinelenenleri çıkarılmış tanımlayıcıları; boş liste kimsenin oynatmadığı anlamına gelir. Bir sezon veya dizi için bir kişi, eksik dosyalar dahil, içindeki yayınlanmış her bölümü izledikten sonra sayılır. Gelecekteki bölümler hariçtir; eksik bölüm geçmişi veya çözülmemiş yayın tarihleri unknown olur. İzleme olguları şu durumlarda unknown olur: bağlı medya sunucusu yoksa (no_media_server_connection), bir bağlantı hiç temiz eşitlenmediyse (signal_sync_never_succeeded), son temiz eşitleme 48 saatten eskiyse (signals_stale), kimsenin doğrulanmış bağlı medya sunucusu hesabı yoksa (no_linked_participants), bağlı hesaplar olduğu halde henüz hiçbir eşitleme onları okumadıysa (participants_not_yet_swept) ve bir oynatma bir Scryer kullanıcısına atfedilemiyorsa (signal_identity_missing).",
  "settings.refLifecycleFactsWatchedByUsernamesValue":
    "watched_by_user_ids kullanıcı adları, aynı sırada; o kimlikler unknown olduğunda unknown, bu hesaplardan herhangi biri artık yoksa user_not_found nedeniyle unknown",
  "settings.refLifecycleFactsWatchedByUsersValue":
    "watched_by_user_ids içindeki her kullanıcı için aynı sırada, gözlemlenen tüm medya sunucuları üzerinden birleştirilmiş bir girdi; watched_by_usernames unknown olduğunda unknown",
  "settings.refLifecycleFactsLastWatchedAtValue":
    "En son oynatmanın RFC3339 zaman damgası; kimse oynatmadıysa never_watched nedeniyle absent, bir oynatmanın kayıtlı zamanı yoksa play_time_missing nedeniyle unknown",
  "settings.refLifecycleFactsWatchedByAnyRequesterValue":
    "En az bir isteyen oynattıysa true; yayınlanmış bölümü olmayan bir sezon veya dizi için bilinen false; öğeyi kimse istemediyse title_not_requested nedeniyle absent; bir isteyenin bağlı medya sunucusu hesabı yoksa requester_not_linked, bir isteyenin bağlı hesabı henüz bir eşitlemece okunmadıysa requester_not_yet_swept nedeniyle unknown",
  "settings.refLifecycleFactsWatchedByAllRequestersValue":
    "Her isteyen oynattıysa true; yayınlanmış bölümü olmayan bir sezon veya dizi için bilinen false; öğeyi kimse istemediyse title_not_requested nedeniyle absent; bir isteyenin bağlı medya sunucusu hesabı yoksa requester_not_linked, bir isteyenin bağlı hesabı henüz bir eşitlemece okunmadıysa requester_not_yet_swept nedeniyle unknown",
  "settings.refLifecycleFactsRequestLeaseStateValue":
    "Öğe için hiç istek kirası yazılmadıysa none, bir kira ilk içe aktarmayı bekliyorsa dormant, bir kira sürerken active ve her kira bittiğinde expired. Serbest bırakılan veya dönüştürülen bir kira harcanmış değil geri çekilmiş sayılır, bu yüzden durumu expired yapmaz. Süre bitimi değerlendirme zamanına göre ölçülür, bu yüzden bir kira penceresi kapandığı anda expired okunur.",
  "settings.refLifecycleFactsRequestLeaseExpiresAtValue":
    "Geçerli kiralar arasındaki en geç bitişin RFC3339 zaman damgası; öğeyi hiçbir şey tutmuyorsa no_live_lease nedeniyle absent",
  "settings.refLifecycleFactsActiveRetentionClaimsValue":
    "Öğeyi hâlâ tutan kiraların sayısı, dormant olanlar dahil",
  "settings.refLifecycleFactsListsAddedByListValue":
    "Yapımı bir liste eşitlemesi oluşturduysa true; liste deposu okunamadıysa list_store_unreadable nedeniyle unknown",
  "settings.refLifecycleFactsListsOnEnabledListValue":
    "Öğeyi en az bir etkin liste tuttuğu sürece true",
  "settings.refLifecycleFactsListsNamesValue":
    "Yalnızca ortak liste adları, sıralı; bir üyenin kişisel listesinin adı asla verilmez",
  "settings.refLifecycleFactsListsLeftAllValue":
    "Öğeyi listeleyen her liste onu çıkardığında true; biri hâlâ tutuyorsa veya hiçbir liste listelemediyse false",
  "settings.refLifecycleFactsListsLeftAtValue":
    "RFC3339 zaman damgası; öğeyi herhangi bir liste hâlâ tutuyorsa not_left_every_list nedeniyle absent",
  "settings.refLifecycleFactsListsLastListNameValue":
    "O ortak listenin adı; öğe hiçbir ortak listeden ayrılmadıysa no_public_list_left nedeniyle absent",
  "settings.refLifecycleFactsListsEnabledIdsValue":
    "Sıralı liste tanımlayıcıları; asla liste adı değil",
  "settings.refLifecycleFactsListsPublicCountValue":
    "Etkin veya duraklatılmış ortak liste sayısı",
  "settings.refLifecycleFactsListsPersonalCountValue":
    "Etkin veya duraklatılmış kişisel liste sayısı",
  "settings.refLifecycleFactsListsFirstSeenAtValue":
    "RFC3339 zaman damgası; öğeyi hiçbir liste tutmuyorsa not_on_a_list nedeniyle absent",
  "settings.refLifecycleFactsListsLastSeenAtValue":
    "RFC3339 zaman damgası; öğeyi hiçbir liste tutmuyorsa not_on_a_list nedeniyle absent",
  "settings.refLifecycleFactsListsDaysOnListValue":
    "Değerlendirme zamanına kadar tam gün; öğeyi hiçbir liste tutmuyorsa not_on_a_list nedeniyle absent",
  "settings.refLifecycleFactsListsBestRankValue":
    "Sıra numarası; öğeyi tutan hiçbir liste onu sıralamıyorsa no_list_rank nedeniyle absent",
  "settings.refLifecycleFactsListsOnLeaveValue":
    "keep, log, unmonitor ve tag arasından sıralı değerler",
  "settings.refLifecycleFactsListsLeftHandledValue":
    "Her ayrılış ele alındığında true; öğeyi hiçbir liste çıkarmadıysa no_list_left nedeniyle absent",
  "settings.refLifecycleFactsListsMembershipStatesValue":
    "in_library, added, requested veya held gibi sıralı durumlar",
  "settings.refLifecycleFactsRequestOriginValue":
    "manual, public_list veya personal_list değerlerinden biri; yapımı hiçbir istek oluşturmadıysa title_not_requested nedeniyle absent",
  "settings.refLifecycleFactsRequestListNameValue":
    "O ortak listenin adı; elle ve kişisel liste istekleri için no_public_request_list nedeniyle absent, çünkü kişisel bir listenin adı asla verilmez",
  "settings.refLifecycleSectionFiles":
    "— input.facts.files içindeki her dosya için bir girdi",
  "settings.refLifecycleFileSizeBytes": "Dosyanın bayt cinsinden boyutu",
  "settings.refLifecycleFileQuality":
    "Dosyanın algılanan kalitesi (ör. 2160P, 1080P)",
  "settings.refLifecycleFileVideoCodec":
    "Dosyanın video kodeki (ör. H.265, H.264)",
  "settings.refLifecycleFileIs3d":
    "Medya üst verisi 3D video bildiriyorsa true. false, henüz analiz edilmemiş dosyalar dahil, algılanmadığı anlamına gelir.",
  "settings.refLifecycleFileVideoWidth": "Piksel cinsinden video genişliği",
  "settings.refLifecycleFileVideoHeight": "Piksel cinsinden video yüksekliği",
  "settings.refLifecycleFactsRuntimeMinutes":
    "Üst veri sağlayıcısının verdiği şekliyle dakika cinsinden süre",
  "settings.refLifecycleFactsOriginalLanguage": "Yapımın özgün dili",
  "settings.refLifecycleFactsSeriesStatus":
    "Üst veri sağlayıcısının verdiği şekliyle bir dizinin durumu, ör. continuing veya ended",
  "settings.refLifecycleFactsFirstAired":
    "Dizinin ilk yayın tarihi (YYYY-MM-DD)",
  "settings.refLifecycleFactsNetwork": "Diziyi yayınlayan kanal",
  "settings.refLifecycleFactsStudio": "Yapımı yapan stüdyo",
  "settings.refLifecycleFactsCountry": "Menşe ülke",
  "settings.refLifecycleFactsPopularity":
    "Üst veri sağlayıcısından gelen popülerlik puanı",
  "settings.refLifecycleFactsReleaseDate":
    "Bir filmin çıkış tarihi (YYYY-MM-DD)",
  "settings.refLifecycleFactsDaysSinceAdded":
    "Öğe eklendiğinden bu yana geçen tam gün",
  "settings.refLifecycleFactsMaxVideoHeight":
    "Öğenin dosyaları arasındaki en yüksek video akışı, piksel cinsinden",
  "settings.refLifecycleFactsSeasonCount":
    "Özel bölümler hariç dizinin sezon sayısı",
  "settings.refLifecycleFactsAiredEpisodeCount":
    "Dizinin yayınlanmış normal bölüm sayısı",
  "settings.refLifecycleFactsUnairedEpisodeCount":
    "Dizinin henüz yayınlanmamış normal bölüm sayısı",
  "settings.refLifecycleFactsMissingEpisodeCount":
    "Dizinin dosyası olmayan, yayınlanmış ve takip edilen bölüm sayısı",
  "settings.refLifecycleFactsAiredEpisodeFilePercent":
    "Dosyası olan yayınlanmış bölümler, yayınlanmış bölümlerin yüzdesi olarak",
  "settings.refLifecycleFactsLatestSeasonNumber":
    "Dizinin en son sezonunun numarası",
  "settings.refLifecycleFactsLatestAiredEpisodeDate":
    "Dizinin en son yayınlanan bölümünün yayın tarihi (YYYY-MM-DD)",
  "settings.refLifecycleFactsNextEpisodeAirDate":
    "Dizinin bir sonraki planlanmış bölümünün yayın tarihi (YYYY-MM-DD)",
  "settings.refLifecycleFactsGenres":
    "Yapımın kayıtlı üst verisindeki tür adları",
  "settings.refLifecycleFactsRating": "Yapımın kayıtlı değerlendirme özeti",
  "settings.refLifecycleFactsRatings":
    "Değerlendirme özetinin arkasındaki her dış değerlendirme",
  "settings.refLifecycleFactsPlayCountTotal":
    "Öğenin etkin her medya sunucusundaki her hesap tarafından oynatılma sayısının toplamı; kimseyi adlandırmaz",
  "settings.refLifecycleFactsWatchlistedByUserIds":
    "İzleme listelerinde yapım bulunan kullanıcılar",
  "settings.refLifecycleFactsWatchlistedByUsernames":
    "İzleme listelerinde yapım bulunan kullanıcıların kullanıcı adları",
  "settings.refLifecycleFactsWatchlistedByAnyone":
    "Herhangi bir kullanıcının izleme listesinde yapımın bulunup bulunmadığı",
  "settings.refLifecycleFactsWatchlistedByAnyRequester":
    "Yapımı isteyenlerden birinin izleme listesinde yapımın bulunup bulunmadığı",
  "settings.refLifecycleFactsWatchlistAddedAt":
    "Scryer'ın yapımı herhangi bir izleme listesinde ilk gördüğü zaman",
  "settings.refLifecycleFactsWatchlistOrigins":
    "İzleme listelerinde yapım şu anda bulunan sağlayıcılar",
  "settings.refLifecycleFactsFavoritedByUserIds":
    "Öğeyi Jellyfin veya Emby'de favori olarak işaretleyen kullanıcılar",
  "settings.refLifecycleFactsFavoritedByUsernames":
    "Öğeyi Jellyfin veya Emby'de favori olarak işaretleyen kullanıcıların kullanıcı adları",
  "settings.refLifecycleFactsFavoritedByAnyone":
    "Herhangi bir kullanıcının öğeyi Jellyfin veya Emby'de favori olarak işaretleyip işaretlemediği",
  "settings.refLifecycleFactsFavoritedByAnyRequester":
    "Yapımı isteyenlerden birinin öğeyi Jellyfin veya Emby'de favori olarak işaretleyip işaretlemediği",
  "settings.refLifecycleFactsSeasonProgress":
    "Kapsamdaki her sezon için, izleyenlerinin ne kadar ilerlediğini gösteren bir girdi; özel bölümler hariç",
  "settings.refLifecycleFactsRequesterFurthestSeasonNumber":
    "Yapımı isteyenlerden birinin oynattığı veya şu anda oynattığı en ileri bölümün sezonu",
  "settings.refLifecycleFactsRequesterFurthestEpisodeNumber":
    "Yapımı isteyenlerden birinin oynattığı veya şu anda oynattığı en ileri bölümün, sezonu içindeki numarası",
  "settings.refLifecycleFactsRequesterFurthestSeasonProgressPercent":
    "O en ileri sezonun yayınlanmış bölümlerinden isteyenin oynattığı pay, 0 ile 100 arasında; sezonda yayınlanıp yayınlanmadığı anlaşılamayan bir bölüm varsa unknown",
  "settings.refLifecycleFactsRequesterLastWatchedSeasonNumber":
    "Bir isteyenin en son oynattığı veya şu anda oynattığı bölümün sezonu",
  "settings.refLifecycleFactsRequesterLastWatchedEpisodeNumber":
    "Bir isteyenin en son oynattığı veya şu anda oynattığı bölümün, sezonu içindeki numarası",
  "settings.refLifecycleFactsWatchProgressByUser":
    "Kapsamdaki bir bölümü oynatan her bağlı kullanıcı için, ne kadar ilerlediğini gösteren bir girdi",
  "settings.refLifecycleFileAudioCodec": "Dosyanın ana ses akışının ses kodeki",
  "settings.refLifecycleFileAudioChannels": "Ses kanalı sayısı",
  "settings.refLifecycleFileAudioBitrateKbps": "kbps cinsinden ses bit hızı",
  "settings.refLifecycleFileVideoBitrateKbps": "kbps cinsinden video bit hızı",
  "settings.refLifecycleFileVideoBitDepth": "Video bit derinliği",
  "settings.refLifecycleFileVideoHdrFormat":
    "Videonun HDR biçimi, ör. HDR10 veya Dolby Vision",
  "settings.refLifecycleSectionRatings":
    "— input.facts.ratings içindeki her dış değerlendirme için bir girdi",
  "settings.refLifecycleSectionObsRatings":
    "— input.observations.ratings.value içindeki her dış değerlendirme için bir girdi",
  "settings.refLifecycleSectionWatchedByUsers":
    "— input.facts.watched_by_users içindeki her izleyen için bir girdi",
  "settings.refLifecycleSectionObsWatchedByUsers":
    "— input.observations.watched_by_users.value içindeki her izleyen için bir girdi",
  "settings.refLifecycleWatcherUserId": "Scryer kullanıcısının kimliği.",
  "settings.refLifecycleWatcherUsername": "Scryer kullanıcısının kullanıcı adı",
  "settings.refLifecycleWatcherLastPlayedAt":
    "Öğeyi en son oynattığı zaman; oynatmalarından birinin zamanı yoksa null",
  "settings.refLifecycleWatcherPlayCount":
    "Öğeyi kaç kez oynattığı, medya sunucuları genelinde toplam",
  "settings.refLifecycleSectionSeasonProgress":
    "— input.facts.season_progress içindeki her sezon için bir girdi",
  "settings.refLifecycleSectionObsSeasonProgress":
    "— input.observations.season_progress.value içindeki her sezon için bir girdi",
  "settings.refLifecycleSectionWatchProgressByUser":
    "— input.facts.watch_progress_by_user içindeki her izleyen için bir girdi",
  "settings.refLifecycleSectionObsWatchProgressByUser":
    "— input.observations.watch_progress_by_user.value içindeki her izleyen için bir girdi",
  "settings.refLifecycleSeasonProgressSeasonNumber": "Sezon numarası",
  "settings.refLifecycleSeasonProgressAiredEpisodeCount":
    "Sezonun yayınlanmış bölümleri; bölümlerinden birinin yayınlanıp yayınlanmadığı anlaşılamıyorsa null",
  "settings.refLifecycleSeasonProgressRequesterWatchedEpisodeCount":
    "Bir isteyenin oynattığı, sezonun yayınlanmış bölümlerinin en yüksek sayısı; yapımı kimse istemediyse veya yayınlanan sayı null ise null",
  "settings.refLifecycleSeasonProgressRequesterFurthestEpisodeNumber":
    "Bir isteyenin oynattığı veya şu anda oynattığı, yayın tarihi ne olursa olsun sezonun en yüksek bölümü; hiçbiri oynatmadıysa null",
  "settings.refLifecycleSeasonProgressAnyoneLinkedWatchedEpisodeCount":
    "Herhangi bir bağlı kullanıcının oynattığı, sezonun yayınlanmış bölümleri; yayınlanan sayı null ise null",
  "settings.refLifecycleWatchProgressUserId": "Scryer kullanıcısının kimliği.",
  "settings.refLifecycleWatchProgressUsername":
    "Scryer kullanıcısının kullanıcı adı",
  "settings.refLifecycleWatchProgressIsRequester":
    "Kullanıcının yapımı isteyip istemediği",
  "settings.refLifecycleWatchProgressWatchedEpisodeCount":
    "Kullanıcının oynattığı, yayınlanmış olsun olmasın, kapsamdaki bölümler",
  "settings.refLifecycleWatchProgressFurthestSeasonNumber":
    "Kullanıcının oynattığı veya şu anda oynattığı en ileri bölümün sezonu",
  "settings.refLifecycleWatchProgressFurthestEpisodeNumber":
    "Kullanıcının oynattığı veya şu anda oynattığı en ileri bölümün, sezonu içindeki numarası",
  "settings.refLifecycleWatchProgressLastWatchedSeasonNumber":
    "Kullanıcının, şu anda oynatılan bölüm dahil, en son oynatmasının sezonu; oynatmalarından birinin zamanı yoksa null",
  "settings.refLifecycleWatchProgressLastWatchedEpisodeNumber":
    "Kullanıcının, şu anda oynatılan bölüm dahil, en son oynatmasının bölüm numarası; oynatmalarından birinin zamanı yoksa null",
  "settings.refLifecycleWatchProgressLastPlayedAt":
    "Kullanıcının kapsamdaki bir bölümü en son oynattığı veya oynatırken en son görüldüğü zaman; oynatmalarından birinin zamanı yoksa null",
  "settings.refLifecycleRatingSource": "Değerlendirmenin kaynağı",
  "settings.refLifecycleRatingValue":
    "Kaynak veriyorsa, kaynağın kendi ölçeğindeki değerlendirme",
  "settings.refLifecycleRatingNormalized":
    "Scryer'ın ortak ölçeğindeki, kaynaklar arasında karşılaştırılabilir değerlendirme",
  "settings.refLifecycleRatingVotes":
    "Kaynak veriyorsa, değerlendirmenin arkasındaki oy sayısı",
  "settings.refLifecycleFactsRuntimeMinutesValue":
    "Dakika cinsinden süre; üst veri sağlayıcısı değer vermediyse absent",
  "settings.refLifecycleFactsOriginalLanguageValue":
    "Özgün dil; üst veri sağlayıcısı değer vermediyse absent",
  "settings.refLifecycleFactsSeriesStatusValue":
    "Sağlayıcının verdiği şekliyle dizi durumu; film için veya sağlayıcı değer vermediyse absent",
  "settings.refLifecycleFactsFirstAiredValue":
    "İlk yayın tarihi (YYYY-MM-DD), zaman damgası değil tarih; film için veya sağlayıcı değer vermediyse absent",
  "settings.refLifecycleFactsNetworkValue":
    "Kanal adı; sağlayıcı değer vermediyse absent",
  "settings.refLifecycleFactsStudioValue":
    "Stüdyo adı; sağlayıcı değer vermediyse absent",
  "settings.refLifecycleFactsCountryValue":
    "Menşe ülke; sağlayıcı değer vermediyse absent",
  "settings.refLifecycleFactsPopularityValue":
    "Popülerlik puanı; sağlayıcı değer vermediyse absent",
  "settings.refLifecycleFactsReleaseDateValue":
    "Çıkış tarihi (YYYY-MM-DD): Scryer'ın film için bildiği, herhangi bir türden ve herhangi bir pazardan en erken çıkış tarihi. Dizi için veya getirilen çıkış tarihlerinde hiç yoksa absent; filmin tarihi yokken ve çıkış tarihleri getirilmemişken not_yet_collected nedeniyle unknown",
  "settings.refLifecycleFactsDaysSinceAddedValue":
    "Öğe eklendiğinden bu yana, değerlendirme saatine göre sayılan tam gün",
  "settings.refLifecycleFactsMaxVideoHeightValue":
    "Dosyalar arasındaki en yüksek video akışının piksel cinsinden yüksekliği; hiçbir dosya bildirmiyorsa absent. Yapımın her dosyasının, taraması başarısız olan veya inceleme gerektiren dosya dahil, tamamlanmış bir taraması olana kadar not_yet_collected nedeniyle unknown",
  "settings.refLifecycleFactsSeasonCountValue":
    "Öğe ne olursa olsun, dizinin tüm bölüm listesindeki sezonlar, özel bölümler hariç; filmler için absent, bölüm deposu okunamadıysa episode_store_unreadable, dizinin henüz kayıtlı normal bölümü yoksa episode_list_empty nedeniyle unknown",
  "settings.refLifecycleFactsAiredEpisodeCountValue":
    "Yayın tarihi değerlendirme gününde veya öncesinde olan normal bölümler; yayın tarihi olmayan bir bölüm yayınlanmamış sayılır. Filmler için absent, bölüm deposu okunamadıysa episode_store_unreadable, dizinin henüz kayıtlı normal bölümü yoksa episode_list_empty nedeniyle unknown",
  "settings.refLifecycleFactsUnairedEpisodeCountValue":
    "Yayın tarihi olmayan veya değerlendirme gününden sonra olan normal bölümler; filmler için absent, bölüm deposu okunamadıysa episode_store_unreadable, dizinin henüz kayıtlı normal bölümü yoksa episode_list_empty nedeniyle unknown",
  "settings.refLifecycleFactsMissingEpisodeCountValue":
    "Yayınlanmış, takip edilen ve dosyası olmayan normal bölümler; filmler için absent, bölüm deposu okunamadıysa episode_store_unreadable, dizinin henüz kayıtlı normal bölümü yoksa episode_list_empty nedeniyle unknown",
  "settings.refLifecycleFactsAiredEpisodeFilePercentValue":
    "Yayınlanmış bölümlerden dosyası olanların yüzdesi; hiçbir şey yayınlanmadıysa no_aired_episode nedeniyle absent, bölüm deposu okunamadıysa episode_store_unreadable, dizinin henüz kayıtlı normal bölümü yoksa episode_list_empty nedeniyle unknown",
  "settings.refLifecycleFactsLatestSeasonNumberValue":
    "En yüksek normal sezon numarası; filmler veya sezonu olmayan bir dizi için absent, bölüm deposu okunamadıysa episode_store_unreadable, dizinin henüz kayıtlı normal bölümü yoksa episode_list_empty nedeniyle unknown",
  "settings.refLifecycleFactsLatestAiredEpisodeDateValue":
    "En son yayınlanan normal bölümün yayın tarihi (YYYY-MM-DD); hiçbir şey yayınlanmadıysa no_aired_episode nedeniyle absent, bölüm deposu okunamadıysa episode_store_unreadable, dizinin henüz kayıtlı normal bölümü yoksa episode_list_empty nedeniyle unknown",
  "settings.refLifecycleFactsNextEpisodeAirDateValue":
    "Değerlendirme gününden sonraki en erken yayın tarihi (YYYY-MM-DD); planlanmış bölüm yoksa no_scheduled_episode nedeniyle absent, bölüm deposu okunamadıysa episode_store_unreadable, dizinin henüz kayıtlı normal bölümü yoksa episode_list_empty nedeniyle unknown",
  "settings.refLifecycleFactsGenresValue":
    "Tür adları; kayıtlı üst veri okunamadıysa metadata_unreadable nedeniyle unknown",
  "settings.refLifecycleFactsRatingValue":
    "Değerlendirme özeti; hiçbir kaynak yapımı değerlendirmediyse absent, değerlendirme deposu okunamadıysa metadata_unreadable nedeniyle unknown",
  "settings.refLifecycleFactsRatingsValue":
    "Her dış değerlendirme için bir girdi; değerlendirme deposu okunamadıysa metadata_unreadable nedeniyle unknown",
  "settings.refLifecycleFactsAgeRating":
    "Yapımın kayıtlı içerik derecelendirmelerinden en düşük yaş",
  "settings.refLifecycleFactsCertifications":
    "Yapımın kayıtlı içerik derecelendirmelerindeki her sertifika; aşağıdaki input.facts.certifications[] bölümüne bakın",
  "settings.refLifecycleFactsCertificationLabel":
    "ABD sertifika etiketi (ör. G, PG, PG-13, R)",
  "settings.refLifecycleFactsCertificationRank":
    "Kuralların etiket listelemek yerine karşılaştırabilmesi için o etiketin en düşükten başlayan sayı karşılığı",
  "settings.refLifecycleFactsAwardCount":
    "Kayıtlı üst verisine göre yapımın kazandığı ödül sayısı",
  "settings.refLifecycleFactsAwards":
    "Yapımın kazandığı her ödül; aşağıdaki input.facts.awards[] bölümüne bakın",
  "settings.refLifecycleFactsAgeRatingValue":
    "Kayıtlı içerik derecelendirmelerinin verdiği en düşük yaş, önce ABD derecelendirmesi; hiçbiri vermiyorsa no_age_rating nedeniyle absent; yapımın üst verisi, Scryer onu tutmaya başladığından beri veya yeniden eşleştirmeden sonra kaydedilene kadar metadata_not_stored, depo okunamadıysa metadata_unreadable nedeniyle unknown",
  "settings.refLifecycleFactsCertificationsValue":
    "Her sertifika için bir girdi; hiç yoksa no_certifications nedeniyle absent; yapımın üst verisi, Scryer onu tutmaya başladığından beri veya yeniden eşleştirmeden sonra kaydedilene kadar metadata_not_stored, depo okunamadıysa metadata_unreadable nedeniyle unknown",
  "settings.refLifecycleFactsCertificationLabelValue":
    "ABD sertifika etiketi; yoksa no_us_certification nedeniyle absent; yapımın üst verisi, Scryer onu tutmaya başladığından beri veya yeniden eşleştirmeden sonra kaydedilene kadar metadata_not_stored, depo okunamadıysa metadata_unreadable nedeniyle unknown",
  "settings.refLifecycleFactsCertificationRankValue":
    "O etiketin en düşükten başlayan sayı karşılığı; ABD etiketi yoksa no_us_certification, Scryer onu sıralamıyorsa unrankable_certification nedeniyle absent; yapımın üst verisi, Scryer onu tutmaya başladığından beri veya yeniden eşleştirmeden sonra kaydedilene kadar metadata_not_stored, depo okunamadıysa metadata_unreadable nedeniyle unknown",
  "settings.refLifecycleFactsAwardCountValue":
    "Kazanılan ödül sayısı; hiç kazanmadıysa bilinen sıfır; yapımın üst verisi, Scryer onu tutmaya başladığından beri veya yeniden eşleştirmeden sonra kaydedilene kadar metadata_not_stored, depo okunamadıysa metadata_unreadable nedeniyle unknown",
  "settings.refLifecycleFactsAwardsValue":
    "Kazanılan her ödül için bir girdi; hiç kazanmadıysa bilinen boş liste; yapımın üst verisi, Scryer onu tutmaya başladığından beri veya yeniden eşleştirmeden sonra kaydedilene kadar metadata_not_stored, depo okunamadıysa metadata_unreadable nedeniyle unknown",
  "settings.refLifecycleSectionCertifications":
    "— input.facts.certifications içindeki her sertifika için bir girdi",
  "settings.refLifecycleSectionObsCertifications":
    "— input.observations.certifications.value içindeki her sertifika için bir girdi",
  "settings.refLifecycleSectionAwards":
    "— input.facts.awards içindeki kazanılan her ödül için bir girdi",
  "settings.refLifecycleSectionObsAwards":
    "— input.observations.awards.value içindeki kazanılan her ödül için bir girdi",
  "settings.refLifecycleCertCountry": "Sertifikanın verildiği ülke",
  "settings.refLifecycleCertValue": "Sertifikanın kendisi (ör. PG-13)",
  "settings.refLifecycleCertSource": "Sertifikanın nereden geldiği",
  "settings.refLifecycleAwardName": "Ödülün adı",
  "settings.refLifecycleAwardId": "Ödülün Wikidata kimliği (ör. Q102427)",
  "settings.refLifecycleAwardYear": "Biliniyorsa ödülün kazanıldığı yıl",
  "settings.refLifecycleAwardRecipient":
    "Kimin kazandığı: yapımın kendisi veya yapım için kazanan kişi",
  "settings.refLifecycleAwardRecipientId": "Kazananın Wikidata kimliği",
  "settings.refLifecycleAwardGivenTo":
    "Yapım kazandıysa work, yapım için bir kişi kazandıysa person",
  "settings.refLifecycleFactsPlayCountTotalValue":
    "Etkin her medya sunucusundaki, bir Scryer kullanıcısına bağlı olsun olmasın, her hesabın oynatmalarının toplamı. Her hesap yakın zamanda okunana kadar audience_not_read nedeniyle, izleme olguları unknown olduğunda da olağan izleme olgusu nedenleriyle unknown.",
  "settings.refLifecycleFactsWatchlistedByUserIdsValue":
    "İzleme listelerinde yapım bulunan kullanıcıların kimlikleri. İzleme listesi, bir kullanıcının kendi etkin ve oturum açılmış Plex, Trakt, TMDb veya MDBList izleme listesi, Simkl veya MyAnimeList izlenecekler listesi ya da AniList planlama listesidir. Herhangi bir izleme listesi hiç eşitlenmediyse, son eşitlemesi başarısız olduysa, kapatıldıysa, eşitlenmeyecek şekilde ayarlandıysa veya hesabını kaybettiyse watchlist_not_synced, herhangi biri yakın zamanda eşitlenmediyse watchlist_stale nedeniyle unknown.",
  "settings.refLifecycleFactsWatchlistedByUsernamesValue":
    "İzleme listelerinde yapım bulunan kullanıcıların kullanıcı adları; biri artık yoksa user_not_found, herhangi bir izleme listesi yakın zamanda eşitlenmediyse watchlist_not_synced veya watchlist_stale nedeniyle unknown",
  "settings.refLifecycleFactsWatchlistedByAnyoneValue":
    "Herhangi bir kullanıcının izleme listesinde yapım varsa true; herhangi bir izleme listesi yakın zamanda eşitlenmediyse watchlist_not_synced veya watchlist_stale nedeniyle unknown",
  "settings.refLifecycleFactsWatchlistedByAnyRequesterValue":
    "Bir isteyenin izleme listesinde yapım varsa true; kimse istemediyse title_not_requested nedeniyle absent, herhangi bir izleme listesi yakın zamanda eşitlenmediyse watchlist_not_synced veya watchlist_stale nedeniyle unknown",
  "settings.refLifecycleFactsWatchlistAddedAtValue":
    "Scryer'ın yapımı herhangi bir izleme listesinde ilk gördüğü zamanın RFC3339 zaman damgası; hiçbir izleme listesinde yoksa not_on_a_watchlist nedeniyle absent, herhangi bir izleme listesi yakın zamanda eşitlenmediyse watchlist_not_synced veya watchlist_stale nedeniyle unknown",
  "settings.refLifecycleFactsWatchlistOriginsValue":
    "İzleme listelerinde yapım şu anda bulunan sağlayıcılar; herhangi bir izleme listesi yakın zamanda eşitlenmediyse watchlist_not_synced veya watchlist_stale nedeniyle unknown",
  "settings.refLifecycleFactsFavoritedByUserIdsValue":
    "Öğeyi etkin bir Jellyfin veya Emby sunucusunda favori olarak işaretleyen kullanıcıların kimlikleri. Bir yapım, kendisinin her favorisini sayar; bir dizi veya sezon favorisi dizinin her sezonu ve bölümü için sayılır; bir bölüm favorisi o bölüm, sezonu ve dizi için sayılır. Scryer Plex favorilerini okuyamaz: etkin her sunucu Plex ise favorites_unsupported, bağlı bir kullanıcı yalnızca Plex üzerinden görülebiliyorsa favorite_member_unobservable nedeniyle unknown. Bağlı bir kullanıcının favorilerinin yakın zamanda tam okunması yoksa favorites_member_not_read, kayıtlı favoriler okunamadıysa favorites_unreadable nedeniyle unknown. Bir yükseltmeden sonra favori olguları, ilk tarama favorileri okuyana kadar unknown kalır.",
  "settings.refLifecycleFactsFavoritedByUsernamesValue":
    "Öğeyi favori olarak işaretleyen kullanıcıların kullanıcı adları, favorited_by_user_ids gibi sayılır; biri artık yoksa user_not_found nedeniyle ve favorited_by_user_ids ile aynı nedenlerle unknown.",
  "settings.refLifecycleFactsFavoritedByAnyoneValue":
    "Jellyfin veya Emby'den okunan bir favori öğeyi kapsıyorsa, hesap bir Scryer kullanıcısına bağlı olsun olmasın, favorited_by_user_ids gibi sayılarak true. Etkin her Jellyfin ve Emby sunucusundaki her hesabın favorileri yakın zamanda tam okunduğunda ve hiçbiri öğeyi kapsamıyorsa false. Böyle bir sunucudaki bir hesabın yakın zamanda tam okunması yoksa audience_favorites_not_read, bir Plex sunucusu etkinse, Plex hesaplarının Scryer'ın okuyamadığı favorileri olabileceğinden audience_favorites_unsupported, favorited_by_user_ids'deki gibi favorites_unsupported, favorite_member_unobservable veya favorites_unreadable nedeniyle unknown.",
  "settings.refLifecycleFactsFavoritedByAnyRequesterValue":
    "Bir isteyen öğeyi favori olarak işaretlediyse, favorited_by_user_ids gibi sayılarak true; kimse istemediyse title_not_requested nedeniyle absent; bir isteyenin bağlı medya sunucusu hesabı yoksa requester_not_linked, bir isteyenin favorilerinin yakın zamanda tam okunması yoksa favorites_member_not_read, favorited_by_user_ids'deki gibi favorites_unsupported, favorite_member_unobservable veya favorites_unreadable nedeniyle unknown.",
  "settings.refLifecycleFactsSeasonProgressValue":
    "Kapsamdaki her sezon için, sezon numarasına göre bir girdi. Oynatılan bir bölüm, yayın tarihi ne derse desin, izleyenin ne kadar ilerlediğine sayılır; yayınlanıp yayınlanmadığı anlaşılamayan bir bölümü olan sezonun yayınlanan ve izlenen sayıları null olur. İsteyen rakamları en iyi tek isteyeninkidir ve yapımı kimse istemediyse null olur. Bir isteyen gözlemlenemiyorsa requester_not_linked veya requester_not_yet_swept nedeniyle unknown. İzleme sinyalleri eksik veya eskiyken ya da oynatılan bir öğenin bağlı kullanıcısı yokken unknown; film için not_a_series nedeniyle absent.",
  "settings.refLifecycleFactsRequesterFurthestSeasonNumberValue":
    "Herhangi bir isteyenin oynattığı veya şu anda oynattığı en yüksek sezon ve bölüm; önceki bir bölümü yeniden izlemek bunu asla düşürmez. Yapımı kimse istemediyse title_not_requested, hiçbir isteyen kapsamdaki bir bölümü oynatmadıysa veya oynatmıyorsa never_watched nedeniyle absent; bir isteyen gözlemlenemiyorsa requester_not_linked veya requester_not_yet_swept nedeniyle unknown. İzleme sinyalleri eksik veya eskiyken ya da oynatılan bir öğenin bağlı kullanıcısı yokken unknown; film için not_a_series nedeniyle absent.",
  "settings.refLifecycleFactsRequesterFurthestEpisodeNumberValue":
    "requester_furthest_season_number değerinin en ileri bölümünün, sezonu içindeki bölüm numarası. Yapımı kimse istemediyse title_not_requested, hiçbir isteyen kapsamdaki bir bölümü oynatmadıysa veya oynatmıyorsa never_watched nedeniyle absent; bir isteyen gözlemlenemiyorsa requester_not_linked veya requester_not_yet_swept nedeniyle unknown. İzleme sinyalleri eksik veya eskiyken ya da oynatılan bir öğenin bağlı kullanıcısı yokken unknown; film için not_a_series nedeniyle absent.",
  "settings.refLifecycleFactsRequesterFurthestSeasonProgressPercentValue":
    "En ileri sezonun, oradaki isteyenin oynattığı yayınlanmış bölümleri, sezonun yayınlanmış bölümlerinin yüzdesi olarak. Şu anda oynatılan bir bölüm en ileri sezonu değiştirir, ancak oynatma bir tarama tarafından kaydedildikten sonra oynatılmış sayılır. O sezonda yayınlanıp yayınlanmadığı anlaşılamayan bir bölüm varsa episode_air_date_unresolved nedeniyle unknown. Yapımı kimse istemediyse title_not_requested, hiçbir isteyen kapsamdaki bir bölümü oynatmadıysa veya oynatmıyorsa never_watched nedeniyle absent; bir isteyen gözlemlenemiyorsa requester_not_linked veya requester_not_yet_swept nedeniyle unknown. İzleme sinyalleri eksik veya eskiyken ya da oynatılan bir öğenin bağlı kullanıcısı yokken unknown; film için not_a_series nedeniyle absent.",
  "settings.refLifecycleFactsRequesterLastWatchedSeasonNumberValue":
    "Bir isteyenin, şu anda oynatılan bölüm dahil, en son oynatmasının sezonu. Oynatmalarından birinin zamanı yoksa episode_play_time_missing nedeniyle unknown. Yapımı kimse istemediyse title_not_requested, hiçbir isteyen kapsamdaki bir bölümü oynatmadıysa veya oynatmıyorsa never_watched nedeniyle absent; bir isteyen gözlemlenemiyorsa requester_not_linked veya requester_not_yet_swept nedeniyle unknown. İzleme sinyalleri eksik veya eskiyken ya da oynatılan bir öğenin bağlı kullanıcısı yokken unknown; film için not_a_series nedeniyle absent.",
  "settings.refLifecycleFactsRequesterLastWatchedEpisodeNumberValue":
    "Bir isteyenin, şu anda oynatılan bölüm dahil, en son oynatmasının sezonu içindeki bölüm numarası. Oynatmalarından birinin zamanı yoksa episode_play_time_missing nedeniyle unknown. Yapımı kimse istemediyse title_not_requested, hiçbir isteyen kapsamdaki bir bölümü oynatmadıysa veya oynatmıyorsa never_watched nedeniyle absent; bir isteyen gözlemlenemiyorsa requester_not_linked veya requester_not_yet_swept nedeniyle unknown. İzleme sinyalleri eksik veya eskiyken ya da oynatılan bir öğenin bağlı kullanıcısı yokken unknown; film için not_a_series nedeniyle absent.",
  "settings.refLifecycleFactsWatchProgressByUserValue":
    "Kapsamdaki bir bölümü oynatan her bağlı kullanıcı için, kullanıcı kimliğine göre bir girdi. Biri artık yoksa user_not_found nedeniyle unknown. İzleme sinyalleri eksik veya eskiyken ya da oynatılan bir öğenin bağlı kullanıcısı yokken unknown; film için not_a_series nedeniyle absent.",
  "settings.refLifecycleFileAudioLanguages": "Dosyada bulunan ses dilleri",
  "settings.refLifecycleFileSubtitleLanguages":
    "Dosyada bulunan altyazı dilleri",
  "settings.refLifecycleFileAddedAt":
    "Dosyanın eklendiği RFC3339 zaman damgası",
  "settings.refLifecycleFactsSeriesMovies":
    "Bu dizinin zaman çizelgesine bağlanmış filmler, her biri kendi etiketleriyle. Yalnızca diziler için bulunur: film öğesi için anahtar hiç yoktur, bağlı filmi olmayan bir dizi için bilinen boş değerdir. add_tags ve remove_tags bunlara asla yazmaz; öğe yapım üzerinde işlem yapar.",
  "settings.refLifecycleFactsSeriesMoviesValue":
    "Her bağlı film için bir girdi; aşağıdaki input.observations.series_movies.value[] bölümüne bakın",
  "settings.refLifecycleSectionSeriesMovies":
    "— input.facts.series_movies içindeki her bağlı film için bir girdi",
  "settings.refLifecycleSectionObsSeriesMovies":
    "— input.observations.series_movies.value içindeki her bağlı film için bir girdi",
  "settings.refLifecycleSeriesMovieLinkId":
    "Dizi-film bağlantısının tanımlayıcısı",
  "settings.refLifecycleSeriesMovieName": "Bağlı filmin başlığı",
  "settings.refLifecycleSeriesMovieYear": "Biliniyorsa bağlı filmin çıkış yılı",
  "settings.refLifecycleSeriesMovieMonitored":
    "Bu bağlı film için edinimin etkin olup olmadığı",
  "settings.refLifecycleSeriesMovieHasFile":
    "Bu bağlı filmin diskte dosyası olup olmadığı",
  "settings.refLifecycleSeriesMovieTags":
    "Bu bağlı filmdeki, yapım etiketleriyle aynı kayıt defterinden gelen kullanıcı tanımlı etiketler. Bir dizi filmi kendi etiketlerini taşır; dizininkileri devralmaz.",
  "settings.ruleBuilderModeLabel": "Düzenleyici",
  "settings.ruleBuilderModeSimple": "Basit",
  "settings.ruleBuilderUnavailable":
    "Bu kuralın kaynağı elle düzenlendi veya basit oluşturucudan gelmedi, bu yüzden yalnızca Rego olarak düzenlenebilir.",
  "settings.ruleBuilderEditAsRego": "Rego olarak düzenle",
  "settings.ruleBuilderEditAsRegoTitle": "Bu kural Rego olarak düzenlensin mi?",
  "settings.ruleBuilderEditAsRegoIntro":
    "Kodu düzenledikten sonra kural Gelişmiş kural olarak kalmak zorundadır ve kaydettikten sonra bile artık Basit modda açılamaz.",
  "settings.ruleBuilderIncomplete":
    "Bazı seçimler tamamlanmadı. Oluşturucuda işaretli öğeleri düzeltin, ardından kaydedin.",
  "settings.ruleBuilderConditions": "Koşullar",
  "settings.ruleBuilderJoinAll": "Tüm koşullar eşleşir",
  "settings.ruleBuilderJoinAny": "Herhangi bir koşul eşleşir",
  "settings.ruleBuilderAddCondition": "Koşul ekle",
  "settings.ruleBuilderActionSubject": "Şunun üzerinde çalışır",
  "settings.ruleBuilderAction": "Eylem",
  "settings.ruleBuilderActionPlaceholder": "Bir eylem seçin",
  "settings.ruleBuilderActionConditions": "Yalnızca şu durumda",
  "settings.ruleBuilderActionConditionsHelp":
    "Bu eylem yalnızca, kuralın koşullarına ek olarak bunlar da eşleştiğinde çalışır. Diğer eylemler etkilenmez.",
  "settings.ruleBuilderAddActionCondition": "Yalnızca bu eylem için koşul ekle",
  "settings.ruleBuilderAddAction": "Eylem ekle",
  "settings.ruleBuilderProblemActionRequired": "Bir eylem seçin.",
  "settings.ruleBuilderFact": "Olgu",
  "settings.ruleBuilderFactPlaceholder": "Bir olgu seçin",
  "settings.ruleBuilderOperator": "Karşılaştırma",
  "settings.ruleBuilderValue": "Değer",
  "settings.ruleBuilderDays": "Gün",
  "settings.lifecycleBuilderActionsHelp":
    "Eylemler listelendikleri sırayla çalışır. Birleştirilemeyen eylemler, çakışan biri seçildiğinde devre dışı kalır.",
  "settings.ruleBuilderOutputConflict":
    "Şunlarla birleştirilemez: {{outputs}}.",
  "settings.ruleBuilderQualityProfilePlaceholder": "Bir kalite profili seçin",
  "settings.ruleBuilderUserPlaceholder": "Bir kullanıcı seçin",
  "settings.ruleBuilderListPlaceholder": "Bir liste seçin",
  "settings.lifecycleBuilderLibraryPlaceholder": "Bir kitaplık seçin",
  "settings.lifecycleBuilderRootPlaceholder": "Bir kök klasör seçin",
  "settings.ruleBuilderTagsPlaceholder": "Etiket seçin",
  "settings.ruleBuilderNoTags": "Henüz etiket oluşturulmadı.",
  "settings.ruleBuilderActionChoice": "Seçenek",
  "settings.ruleBuilderActionChoicePlaceholder": "Bir seçenek seçin",
  "settings.ruleBuilderProblemActionChoiceRequired":
    "Bu eylem için bir seçenek seçin.",
  "settings.ruleBuilderTranscodeProfilePlaceholder":
    "Bir dönüştürme profili seçin",
  "settings.ruleBuilderNoTranscodeProfiles":
    "Henüz dönüştürme profili oluşturulmadı.",
  "settings.lifecycleSequenceStepTranscodeKeep": "Dönüştür, özgünü tut",
  "settings.lifecycleSequenceStepTranscodeReplace":
    "Dönüştür, özgünün yerine koy",
  "settings.lifecycleExecutionReason.transcodeProfileUnresolved":
    "Bekletildi: bu kuralın verdiği adda bir dönüştürme profili yok.",
  "settings.lifecycleExecutionReason.transcodeRefused":
    "Bekletildi: bir dosya dönüştürme için kuyruğa alınamadı. Dosyalar olduğu gibi kalır ve adım yeniden denenir.",
  "error.reason.LIFECYCLE_TRANSCODE_PROFILE_NOT_FOUND":
    "Bu kuralın verdiği adda bir dönüştürme profili yok.",
  "settings.refLifecycleFileTranscoded":
    "Bu dosyayı Scryer'ın dönüştürme işlemi oluşturduysa true",
  "settings.refLifecycleFileTranscodeProfile":
    "Bu dosyayı oluşturan dönüştürme profilinin adı; dosya dönüştürülmediyse absent",
  "settings.refLifecycleFileSource":
    "Bu dosyanın oluşturulduğu dosyayla ilgili olgular; dönüştürülmemiş bir dosya için dosyanın kendisi",
  "settings.refLifecycleSectionFileSource":
    "— input.facts.files içindeki her dosyanın kaynağı",
  "settings.refLifecycleSectionObsFileSource":
    "— input.observations.files.value içindeki her dosyanın kaynağı",
  "settings.ruleBuilderOpIsTrue": "doğru",
  "settings.ruleBuilderOpIsFalse": "yanlış",
  "settings.ruleBuilderOpEquals": "eşittir",
  "settings.ruleBuilderOpNotEquals": "eşit değildir",
  "settings.ruleBuilderOpGreaterThan": "büyüktür",
  "settings.ruleBuilderOpGreaterOrEqual": "en az",
  "settings.ruleBuilderOpLessThan": "küçüktür",
  "settings.ruleBuilderOpLessOrEqual": "en fazla",
  "settings.ruleBuilderOpContains": "içerir",
  "settings.ruleBuilderOpNotContains": "içermez",
  "settings.ruleBuilderOpIsEmpty": "boş",
  "settings.ruleBuilderOpIsNotEmpty": "boş değil",
  "settings.ruleBuilderOpMoreThanDaysAgo": "N günden daha önce",
  "settings.ruleBuilderOpLessThanDaysAgo": "son N gün içinde",
  "settings.ruleBuilderOpHasValue": "değeri var",
  "settings.ruleBuilderOpHasNoValue": "değeri yok",
  "settings.ruleBuilderProblemNoConditions": "En az bir koşul ekleyin.",
  "settings.ruleBuilderOpIsOneOf": "şunlardan biri",
  "settings.ruleBuilderOpIsNotOneOf": "şunlardan biri değil",
  "settings.ruleBuilderOpContainsAny": "şunlardan herhangi birini içerir",
  "settings.ruleBuilderOpContainsNone": "şunlardan hiçbirini içermez",
  "settings.ruleBuilderValues": "Değerler",
  "settings.ruleBuilderValuesPerLine": "Satır başına bir değer",
  "settings.ruleBuilderProblemNoOutputs": "En az bir sonuç seçin.",
  "settings.ruleBuilderProblemFactRequired": "Bir olgu seçin.",
  "settings.ruleBuilderProblemFactUnknown":
    "Bu olgu bu kural için kullanılamıyor.",
  "settings.ruleBuilderProblemOperatorInvalid":
    "Bu olgu için bir karşılaştırma seçin.",
  "settings.ruleBuilderProblemValueRequired": "Bir değer girin.",
  "settings.ruleBuilderProblemValueNotNumber": "Bir sayı girin.",
  "settings.ruleBuilderProblemValueNotDays":
    "100000'e kadar tam gün sayısı girin.",
  "settings.ruleBuilderProblemValueUnrepresentable":
    "Bu değer, bir kuralın tutamayacağı karakterler içeriyor.",
  "settings.ruleBuilderProblemValueDuplicate":
    "Her girdi yalnızca bir kez listelenebilir.",
  "settings.ruleBuilderProblemOutputNotInScope":
    "Bu seçenek bu kural için kullanılamıyor.",
  "settings.ruleBuilderProblemOutputsConflict":
    "Bu seçenek seçilen başka bir seçenekle birleştirilemez.",
  "settings.ruleBuilderProblemOutputRequired":
    "Şunlardan birini seçin: {{outputs}}.",
  "settings.ruleBuilderProblemValueNotWhole": "Bir tam sayı girin.",
  "settings.ruleBuilderProblemValueOutOfRange":
    "Bu sayı izin verilen aralığın dışında.",
  "settings.ruleBuilderProblemValueNotOffered":
    "Sunulan değerlerden birini seçin.",
  "settings.ruleBuilderProblemValueInvalid":
    "Bu değer burada izin verilmeyen karakterler içeriyor.",
  "settings.ruleBuilderProblemValueTooLong": "Bu değer çok uzun.",
  "settings.ruleBuilderProblemValueTooMany": "Bu listede çok fazla girdi var.",
  "settings.ruleBuilderProblemOutputUnknown":
    "Bu kural, bu sürümün tanımadığı bir seçeneği adlandırıyor.",
  "settings.ruleBuilderProblemOutputNeedsOther":
    "Bu seçenek ayrıca şunları gerektirir: {{outputs}}.",
  "settings.ruleBuilderProblemValueNotInCatalog":
    "Artık sunulmuyor: {{values}}. Kural, siz başka birini seçene kadar onu korur.",
  "settings.ruleBuilderSchemaLoading":
    "Basit düzenleyici yükleniyor. Bu sırada Rego düzenleyicisi çalışır.",
  "settings.ruleBuilderSchemaFailed":
    "Basit düzenleyici yüklenemedi. Kuralı Rego olarak düzenleyin veya yeniden denemek için sayfayı yeniden açın.",
  "settings.scoringBuilderOutputs": "Puan",
  "settings.scoringBuilderOutputsHelp":
    "Birini seçin: sürümün puanına puan ekleyin veya sürümü engelleyin. Kod, karar izlerinde puan girdisini adlandırır.",
  "settings.scoringBuilderAdjustScore": "Puanı ayarla",
  "settings.scoringBuilderBlock": "Sürümü engelle",
  "settings.scoringBuilderCode": "Kod",
  "settings.scoringBuilderCodePlaceholder": "example_code",
  "settings.scoringBuilderPoints": "Puan",
  "settings.requestBuilderOutputs": "Karar ve değişiklikler",
  "settings.requestBuilderOutputsHelp":
    "En fazla bir oy seçin: onayla, reddet veya inceleme için beklet. Bir kural ayrıca, oyla veya oysuz, bir onayın yazdıklarını değiştirebilir, etiket ekleyebilir veya bildirim gönderebilir. Neden kodları bunlardan herhangi biriyle birlikte kullanılabilir.",
  "settings.requestBuilderMonitorPlaceholder": "Takip seçin",
  "settings.requestBuilderLanguagesPlaceholder": "Dil seçin",
  "settings.requestDeclaredActionsTitle": "Bu kuralın yapabilecekleri",
  "settings.requestDeclaredActionsNone": "Hiçbir şey bildirilmedi",
  "settings.requestRuleWarningsTitle": "Uyarılar",
  "settings.requestRuleWarningLocation": "Satır {{line}}, sütun {{column}}:",
  "settings.requestBuilderOriginManual": "Elle istendi",
  "settings.requestBuilderOriginPublicList": "Ortak bir listeden",
  "settings.requestBuilderOriginPersonalList": "Kişisel bir listeden",
  "settings.lifecycleDeclaredActionsNone": "Eylem yok",
  "settings.lifecycleDecidedActionsNone": "Eylem yok",
  "settings.lifecycleRuleWarningsTitle": "Uyarılar",
  "settings.lifecycleRuleWarningLocation": "Satır {{line}}, sütun {{column}}:",
  "settings.refLifecycleOutputFlagHeads":
    "Değeri olmayan eylemler boolean'dır: onları if ile tanımlayın; gövde sağlandığında eylem uygulanır. Yapım için: unmonitor, monitor, search, fetch_subtitles, delete_files ve delete_title. Bir dizinin tek bir sezonu için: monitor_season, unmonitor_season, delete_season_files ve fetch_season_subtitles. Tek bir bölüm için: monitor_episode, unmonitor_episode, delete_episode_files ve fetch_episode_subtitles.",
  "settings.refLifecycleOutputValueHeads":
    "Değeri olan eylemler := ile bir değişmez atar. set_quality_profile, move_to_library, move_to_root, notify, notify_season ve notify_episode bir dize alır; add_tags ve remove_tags bir dize listesi alır. Bir else zinciri değişmezler arasında seçim yapabilir; hesaplanmış bir değer reddedilir.",
  "settings.refLifecycleOutputHelpers":
    "Diğer her kural adı sizin kendi yardımcınızdır. Yalnızca bir eylem, unknown veya reasons onu kullandığında etkisi olur.",
  "settings.refLifecycleActionsTitle": "Eylemler",
  "settings.refLifecycleActionsOrder":
    "Scryer bir öğenin eylemlerini, kaynak onları hangi sırayla listelerse listelesin, şu sırayla uygular: {{order}}.",
  "settings.refLifecycleActionsDaysSince":
    "days_since(timestamp), bir RFC3339 zaman damgası ile değerlendirme zamanı arasındaki tam gün sayısını döndürür; yani days_since(input.facts.added_at) > 180, 180 günden daha önce eklendi demektir.",
  "settings.refLifecycleActionsNotify":
    "notify, iletisini kuralın diğer eylemleri gerçekten bir şeyi değiştirdikten sonra bir kez gönderir; notify kuralın tek eylemiyse hemen gönderir. Her eylem zaten yerindeyse hiçbir şey gönderilmez. Önizlemeler ve deneme çalıştırmaları onu asla göndermez.",
  "settings.refLifecycleActionsConflicts":
    "Çakışan eylemler, ikisini de uygulamak yerine bir nedenle bekletilir. Bu, monitor ile unmonitor veya aynı etiketin hem eklenip hem kaldırılması gibi tek bir öğeyi kapsar; ayrıca bir yapımı sezonlarına veya bölümlerine karşı, bir sezonu da bölümlerine karşı kapsar, örneğin bir diziyi takip ederken sezonlarından birinin dosyalarını silmek gibi.",
  "settings.refLifecycleTagActionsTitle": "Etiket eylemleri",
  "settings.refLifecycleTagActionsNote":
    "add_tags ve remove_tags eşleşen yapıma kullanıcı etiketleri yazar. Her etiketin, bir yöneticinin Ayarlar'da tuttuğu etiket kayıt defterinde bulunması gerekir ve etiketler küçük harfle saklanır; sonradan silinmiş bir etiketi adlandıran kural onu yazmak yerine tag_not_defined ile bekletilir.",
  "settings.refLifecycleTagOscillationNote":
    "Aynı yapımda aynı etiket için zıt yamayı yazan iki kural, en son çalışanın kazanmasına izin vermek yerine her iki adayı da tag_patch_conflict ile bekletir. Bir etiketi ekleyen bir kural ile sonraki bir çalıştırmada onu kaldıran başka bir kural bu şekilde yakalanmaz: bu, etiketi sonsuza kadar ileri geri çeviren bir yazım hatasıdır, bu yüzden ikisinin kapsamını aynı anda eşleşemeyecek şekilde ayarlayın.",
  "settings.lifecycleTemplateGallery": "Başlangıç şablonları",
  "settings.lifecycleTemplateApply": "Şablonu kullan",
  "settings.lifecycleTemplateFacetMovie": "Filmler",
  "settings.lifecycleTemplateFacetShow": "Diziler",
  "settings.lifecycleTemplateGraceBadge": "{{count}} gün ek süre",
  "settings.lifecycleTemplateNoGraceBadge": "Ek süre yok",
  "settings.lifecycleTemplateNeedsProfileBadge": "Bir hedef profil adlandırın",
  "settings.lifecycleTemplateDeadWantedTitle": "Ölü aranan girdileri",
  "settings.lifecycleTemplateDeadWantedDescription":
    "Hâlâ takip ettiğiniz, ancak hiç dosyası gelmemiş yapımlar. Olgular düz değerlerdir, bu yüzden Scryer'ın takip veya dosya durumunu göremediği bir yapım eşleşmek yerine bekletilir. 30 günlük ek süreden sonra kapsamın takibi bırakılır ve diskte zaten olanlara dokunulmaz.",
  "settings.lifecycleTemplateLibraryAgingTitle": "Kitaplık yaşlanması",
  "settings.lifecycleTemplateLibraryAgingDescription":
    'Dikkat: bu şablon yapımı ve dosyalarını siler. Dosyası olan her şey, "keep" etiketini taşımadıkça süresi dolunca gider. Önce 180 günlük bir ek süre işler; bir şey kaldırılmadan önce kurulum geçitleri ve bu kuralın kendi etkinleştirmesi de onay vermelidir.',
  "settings.lifecycleTemplateAddedLongAgoTitle": "180 günden önce eklenenler",
  "settings.lifecycleTemplateAddedLongAgoDescription":
    "180 günden daha önce eklenen yapımlarla eşleşir. Kapsamın takibi bırakılır ve dosyalar kalır. Kayıtlı ekleme tarihi olmayan bir yapım eşleşmez.",
  "settings.lifecycleTemplateOversizedTitle": "Aşırı büyük sürümler",
  "settings.lifecycleTemplateOversizedDescription":
    'Dosyalarının toplamı 40 GB\'ı aşan yapımlar. Yapımı adı verilen bir kalite profiline taşır ve yeniden arar. Kaydetmeden önce "Compact 1080p" yer tutucusunu profillerinizden biriyle değiştirin.',
  "settings.lifecycleTemplateFourKPurgeTitle": "4K temizliği",
  "settings.lifecycleTemplateFourKPurgeDescription":
    '2160p dosyası olan her yapım. 7 günlük ek süreden sonra adı verilen bir kalite profiline taşınır ve yeniden aranır. Kaydetmeden önce kaynaktaki "Compact 1080p" yer tutucusunu profillerinizden biriyle değiştirin.',
  "settings.lifecycleTemplateRequestedExpiryTitle":
    "İstenen medyanın süresinin dolması",
  "settings.lifecycleTemplateRequestedExpiryDescription":
    'Dikkat: bu şablon yapımı ve dosyalarını siler. Bir istekle gelen yapımlar, "keep" etiketini taşımadıkça 120 gün sonra gider.',
  "settings.lifecycleTemplateDepartedRequesterTitle": "Ayrılan isteyen",
  "settings.lifecycleTemplateDepartedRequesterDescription":
    'Dikkat: bu şablon yapımı ve dosyalarını siler. Adı verilen tek bir kullanıcının istediği yapımlarla eşleşir; kaydetmeden önce "departed-user" yer tutucusunu kastettiğiniz kullanıcı adıyla değiştirin, yoksa hiçbir şeyle eşleşmez.',
  "settings.lifecycleTemplateSystemAddedTitle":
    "Sistemin eklediklerini temizleme",
  "settings.lifecycleTemplateSystemAddedDescription":
    "Bir kişinin eklemediği, bir taramanın keşfettiği ve dosyası olan yapımlar. 60 gün sonra kapsamın takibi bırakılır ve dosyalar oldukları yerde kalır.",
  "settings.lifecycleTemplateWatchedRequestedTitle":
    "İsteyen herkes tarafından izlendi",
  "settings.lifecycleTemplateWatchedRequestedDescription":
    "Dikkat: bu şablon yapımı ve dosyalarını siler. 30 günlük ek süreden sonra, isteyenlerin her birinin artık oynattığı istenmiş filmlerle eşleşir. Yalnızca filmler: Scryer oynatmaları film ve bölüm başına kaydeder, asla dizi başına değil, bu yüzden bir dizi eşleşmek yerine bekletilir. Ayrıca bir isteyenin bağlı medya sunucusu hesabı yoksa veya son sinyal eşitlemesi 48 saatten eskiyse de bekletilir; kısmi bir izleme tablosu silme için kanıt değildir.",
  "settings.lifecycleTemplateExpiredLeasesTitle":
    "Süresi dolmuş istek kiraları",
  "settings.lifecycleTemplateExpiredLeasesDescription":
    "Dikkat: bu şablon yapımı ve dosyalarını siler. 7 günlük ek süreden sonra, istek kiralarının tümü bitmiş yapımlarla eşleşir. Henüz başlamamış bir kiraya (yapım içe aktarılmamış) dokunulmaz, hiç kirası olmamış bir yapıma da.",
  "settings.lifecycleTemplateNoProfileTitle": "Kalite profili yok",
  "settings.lifecycleTemplateNoProfileDescription":
    "Kalite profili atanmamış yapımlar. Bir kişinin profil seçebilmesi için needs-review etiketini ekler; başka hiçbir şey değişmez.",
  "settings.lifecycleTemplateNewestEpisodesTitle":
    "İndirilmiş en yeni 3 bölümü tut",
  "settings.lifecycleTemplateNewestEpisodesDescription":
    "Dikkat: bu bölüm kapsamlı şablon, yayın tarihine göre en yeni üçten daha eski sıralanan indirilmiş bölümlerin takibini bırakır ve onları siler. Özel bölümler, gelecekteki bölümler, eksik dosyalar ve çözülmemiş tarihler sıra almaz, bu yüzden eşleşmez. Korunan bölümler yine en yeni üç yeri kaplar.",
  "settings.lifecycleTemplateNewestSeasonsTitle":
    "İndirilmiş en yeni 2 sezonu tut",
  "settings.lifecycleTemplateNewestSeasonsDescription":
    "Dikkat: bu sezon kapsamlı şablon, her sezonun en yeni uygun indirilmiş bölümüne göre en yeni ikiden daha eski sıralanan sezonların takibini bırakır ve dosyalarını siler. Özel bölümler, gelecekteki bölümler, eksik dosyalar ve çözülmemiş tarihler sıra almaz; korunan sezonlar yine yer kaplar.",
  "settings.lifecycleTemplateLeftEveryListTitle": "Her listeden ayrıldı",
  "settings.lifecycleTemplateLeftEveryListDescription":
    "Her ayrılış ele alındıktan ve sonuncusu 30 günden eski olduktan sonra, ortak veya kişisel her listenin çıkardığı yapımlar. Kapsamın takibi bırakılır ve dosyalar oldukları yerde kalır.",
  "settings.lifecycleTemplateListAddedUnwatchedTitle":
    "Bir listenin ekleyip hiç izlenmemiş olanlar",
  "settings.lifecycleTemplateListAddedUnwatchedDescription":
    "Bir listenin 90 günden daha önce eklediği ve kimsenin oynatmadığı yapımlara needs-review etiketini ekler. İzleme tablosu eksik olduğunda bekletir. Hiçbir şey silinmez.",
  "settings.lifecycleTemplateRollingSeasonsTitle":
    "İsteyen %80'e geldiğinde sonraki sezon",
  "settings.lifecycleTemplateRollingSeasonsDescription":
    "Bir isteyen önceki sezonun yayınlanmış bölümlerinin %80'ine ulaştığında (ör. 10 bölümün 8.'si) bir sezonu takip eder; bu ayrıca onu arar. Bu, isteyen o bölümü başlattıktan sonra yaklaşık 15 dakika içinde olur. Yalnızca ilk sezonu isteyin; sonraki her sezon izlendikçe gelir. İsteyenin zaten bitirdiği bir sezona dokunulmaz. İzleme tablosu eksik olduğunda bekletir. Hiçbir şey silinmez.",
  "settings.lifecycleTemplatePulsarrPilotRollingTitle":
    "Pulsarr: Pilot Rolling",
  "settings.lifecycleTemplatePulsarrPilotRollingDescription":
    "Pilot bölüm takip türüyle eklenen diziler için. İzleyen biri pilot bölümü başlattığında 1. sezonun geri kalanı takip edilir; sonraki her sezon ise izleyen biri ondan önceki sezonun bitmesine iki bölüm kala takip edilir. Bir sezonu takip etmek onu ayrıca arar. Bu, o bölüm başladıktan sonra yaklaşık 15 dakika içinde olur. Birinin zaten bitirdiği bir sezona dokunulmaz. İzleme tablosu eksik olduğunda bekletir. Hiçbir şey silinmez.",
  "settings.lifecycleTemplatePulsarrFirstSeasonRollingTitle":
    "Pulsarr: First Season Rolling",
  "settings.lifecycleTemplatePulsarrFirstSeasonRollingDescription":
    "İlk sezon takip türüyle eklenen diziler için. Sonraki her sezon, izleyen biri ondan önceki sezonun bitmesine iki bölüm kala takip edilir; bu ayrıca onu arar. Bu, o bölüm başladıktan sonra yaklaşık 15 dakika içinde olur. Zaten tamamen takip edilen veya birinin zaten bitirdiği bir sezona dokunulmaz. İzleme tablosu eksik olduğunda bekletir. Hiçbir şey silinmez.",
  "settings.lifecycleTemplatePulsarrAllSeasonPilotRollingTitle":
    "Pulsarr: All Season Pilot Rolling",
  "settings.lifecycleTemplatePulsarrAllSeasonPilotRollingDescription":
    "Her sezonun ilk bölümü takip türüyle eklenen diziler için. İzleyen biri bir sezonun ilk bölümünü başlattığında o sezonun geri kalanı takip edilir; bu ayrıca onu arar. Bu, o bölüm başladıktan sonra yaklaşık 15 dakika içinde olur. Birinin zaten bitirdiği bir sezona dokunulmaz. İzleme tablosu eksik olduğunda bekletir. Hiçbir şey silinmez.",
  "settings.requestRules": "İstek kuralları",
  "settings.noRequestRulesFound": "Henüz istek kuralı yok.",
  "settings.requestRulesDefault":
    "Etkin kural yokken, İstekleri otomatik onayla iznine sahip üyelerin istekleri onaylanır ve diğer her istek incelemeyi bekler.",
  "settings.requestRuleEnabledUpdated": "Güncellendi: {{name}}.",
  "settings.requestRuleRequesterFieldsHint":
    "Bu kural isteyen alanlarını okur ve kaydetmek için Yönetim izinleri gerektirir.",
  "settings.requestRuleLibraries": "Uygulanan kitaplıklar",
  "settings.requestRuleLibrariesAll": "Tüm kitaplıklar",
  "settings.requestRuleLibrariesHelp":
    "Tüm kitaplıklara uygulamak için boş bırakın.",
  "settings.requestRuleCopy": "Kuralı kopyala",
  "settings.requestRuleCreate": "Kural oluştur",
  "settings.requestRuleUpdate": "Kuralı güncelle",
  "settings.requestRuleCreateNew": "Yeni istek kuralı",
  "settings.requestRuleCreated":
    "İstek kuralı oluşturuldu. Siz etkinleştirene kadar devre dışı kalır.",
  "settings.requestRuleUpdated": "İstek kuralı güncellendi.",
  "settings.requestRuleDeleted": "İstek kuralı silindi: {{name}}.",
  "settings.requestRuleDeleting":
    "İstek kuralı silinsin mi: {{name}}? Kaydedilmiş kararları korunur.",
  "settings.requestRuleValidationRequired":
    "Bir istek kuralının adı ve eşleştiricisi olmalıdır.",
  "settings.requestRuleConfirmDiscardTitle":
    "Kaydedilmemiş değişiklikler atılsın mı?",
  "settings.requestRuleConfirmDiscardDescription":
    "Düzenleyicideki eşleştirici kaydedilmedi. Devam etmek onun yerini alır.",
  "settings.requestPreviewTitle": "Bu kuralı bir istek üzerinde deneyin",
  "settings.requestPreviewSubtitle":
    "Tarif ettiğiniz bir istek üzerinde bir eşleştirici çalıştırır. Hiçbir şey gönderilmez ve hiçbir şey kaydedilmez.",
  "settings.requestPreviewRuleSelect": "Kural",
  "settings.requestPreviewRuleSelectPlaceholder": "Bir kural seçin",
  "settings.requestPreviewUser": "İsteyen",
  "settings.requestPreviewUserPlaceholder": "Bir hesap seçin",
  "settings.requestPreviewLibrary": "Kitaplık",
  "settings.requestPreviewLibraryPlaceholder": "Bir kitaplık seçin",
  "settings.requestPreviewProfile": "Kalite profili",
  "settings.requestPreviewProfilePlaceholder": "Bir profil seçin",
  "settings.requestPreviewMonitor": "Takip",
  "settings.requestPreviewLease": "Tutma süresi",
  "settings.requestPreviewLeaseDays": "Gün",
  "settings.requestPreviewMedia": "Medya",
  "settings.requestPreviewMediaPlaceholder": "Bir yapım arayın",
  "settings.requestPreviewMediaSelected": "Kullanılan: {{title}}.",
  "settings.requestPreviewRun": "Önizlemeyi çalıştır",
  "settings.requestPreviewRunning": "Çalışıyor…",
  "settings.requestPreviewMetadataPartial": "Üst veri eksik",
  "settings.requestPreviewShowInput": "Eşleştiricinin gördüğü girdiyi göster",
  "settings.requestPreviewHideInput": "Girdiyi gizle",
  "settings.requestPreviewInputUnavailable": "Girdi belgesi geri okunamadı.",
  "settings.requestPreviewUndefinedTags":
    "Uygulanabilmeleri için bunları Ayarlar › Etiketler'de tanımlayın.",
  "settings.requestDecisionsTitle": "Son kararlar",
  "settings.requestNavRules": "Kurallar",
  "settings.requestNavTry": "Bir istek dene",
  "settings.requestNavDecisions": "Kararlar",
  "settings.requestDecisionsOutcomeFilter": "Sonuç",
  "settings.requestDecisionsOutcomeAll": "Her sonuç",
  "settings.requestDecisionsColTime": "Değerlendirme",
  "settings.requestDecisionsColOutcome": "Sonuç",
  "settings.requestDecisionsColVotes": "Oylar",
  "settings.requestDecisionsColReasons": "Nedenler",
  "settings.requestDecisionsEmpty": "Henüz kaydedilmiş karar yok.",
  "settings.requestDecisionsPolicySaid": "Kuralların kararı: {{outcome}}.",
  "settings.requestDecisionNoVotes": "Hiçbir kural oy vermedi.",
  "settings.requestDecisionOtherRules":
    "Değerlendirilen diğer kurallar: {{count}}",
  "settings.requestDecisionHeld": "bekletildi",
  "settings.requestTemplateGallery": "Başlangıç kuralları",
  "settings.requestTemplateGalleryTagNote":
    "Etiket üreten bir şablon, o etiketin Ayarlar › Etiketler'de tanımlı olmasını gerektirir; tanımsız olanlar bir istek karara bağlandığında atılır.",
  "settings.requestTemplateApply": "Düzenleyiciye yükle",
  "settings.requestTemplatePersonTargetedBadge": "Kişileri adlandırır",
  "settings.requestTemplateNamedRequestersTitle":
    "Adı verilen isteyenler, aile için uygun medya",
  "settings.requestTemplateNamedRequestersDescription":
    "Sertifika aile için uygunsa adı verilen üç kişinin isteklerini onaylar ve bunlardan aileye en uygun olanları etiketler. Adlar yer tutucudur: kaydetmeden önce hesap seçiciyle değiştirin.",
  "settings.requestTemplateShortLeaseTitle": "Tek bir kişiden kısa kiralar",
  "settings.requestTemplateShortLeaseDescription":
    "Adı verilen bir kişinin, medyayı iki hafta veya daha kısa süre tutmak istediği isteklerini onaylar. Sonsuza kadar tutma isteği gün sayısı taşımaz, bu yüzden burada onaylanmaz.",
  "settings.requestTemplateLowResolutionTitle": "Düşük çözünürlüklü istekler",
  "settings.requestTemplateLowResolutionDescription":
    "Adı verilen bir kişinin, seçtiği kalite profilinin üst sınırı 720p veya daha düşükse isteklerini onaylar.",
  "settings.requestTemplateDenyAdultTitle": "Yetişkin içeriği reddet",
  "settings.requestTemplateDenyAdultDescription":
    "Üst verinin yetişkin olarak işaretlediği medya için her isteği reddeder ve nedenini kaydeder. Kimseyi adlandırmaz, bu yüzden her isteyene uygulanır.",
  "settings.requestTemplateMonthlyQuotaTitle": "Aylık onay kotası",
  "settings.requestTemplateMonthlyQuotaDescription":
    "İsteyenin son otuz günde beş isteği onaylandıktan sonra isteği incelemeye gönderir. Asla reddetmez; bir kişinin bakmasını ister.",
  "settings.requestTemplateHoldApprovalListsTitle":
    "Onay ilkesindeki üyelerin liste isteklerini beklet",
  "settings.requestTemplateHoldApprovalListsDescription":
    "Listenin sahibi Onay liste ilkesindeyse liste isteğini incelemeye gönderir. Elle yapılan isteklere dokunulmaz.",
  "settings.requestTemplateDenyPersonalListAbove1080pTitle":
    "1080p üzerindeki kişisel liste isteklerini reddet",
  "settings.requestTemplateDenyPersonalListAbove1080pDescription":
    "Bir üyenin kişisel listesinden gelen isteği, kalite profili 1080p'nin üzerine çıkıyorsa reddeder. Ortak listelere ve elle yapılan isteklere dokunulmaz.",
  "settings.refReqTitle": "İstek girdisi başvurusu",
  "settings.refReqIntro":
    "Bir istek kuralı; isteği, onu yapan kişiyi, hedeflediği kitaplığı ve Scryer'ın medya hakkında bildiklerini tanımlayan tek bir belge okur. Olgular düz değerlerdir. Scryer'ın gözlemleyemediği bir olgu basitçe bulunmaz ve eksik bir olguyu okuyan kural, tahmin yürütmek yerine isteği bir kişi için bekletir; bu korumayı hiçbir zaman kendiniz yazmazsınız.",
  "settings.refReqOutputTitle": "Bir istek kuralının tanımladıkları",
  "settings.refReqOutputIntro":
    "Bir kural bir oy, onaya biçim veren bir değer veya add_tags tanımlamalıdır; bunların hiçbirini tanımlamayan kural kaydedilirken reddedilir. Değerli kural başları := ile düz değişmezler alır.",
  "settings.refReqOutputApprove":
    "approve — istek, bir kişi görmeden kabul edilebilir.",
  "settings.refReqOutputDeny":
    "deny — istek reddedilir. Kurallar arasında ret diğer her oya üstün gelir; tek bir kural içinde manual, deny'den önce gelir.",
  "settings.refReqOutputManual":
    "manual — başka bir kural reddetmedikçe istek bir kişiye gider. Hata veren veya bekletilen kural manual sayılır.",
  "settings.refReqOutputTags":
    'add_tags := ["…"] — yapım için etiketler, yalnızca onayda uygulanır.',
  "settings.refReqOutputSetQualityProfile":
    'set_quality_profile := "Profile name" — istenen yerine bu kalite profiliyle onayla.',
  "settings.refReqOutputSetLeaseDays":
    "set_lease_days := 30 — bu kirayla onayla. 0 yapımı sonsuza kadar tutar; aksi halde 1 ile 3650 gün.",
  "settings.refReqOutputSetMonitor":
    'set_monitor := "FUTURE_EPISODES" — bu takiple onayla: filmler için MONITORED veya UNMONITORED; diziler ve anime için FUTURE_EPISODES, MISSING_AND_FUTURE_EPISODES, ALL_EPISODES, PILOT, ALL_SEASON_PILOTS veya NONE.',
  "settings.refReqOutputSetMonitorSeasons":
    "set_monitor_seasons := [1] — diziler ve anime için yalnızca bu sezonları takip ederek onayla. İstenen takibin yerini alır ve set_monitor ile birleştirilemez.",
  "settings.refReqOutputSetAudioLanguages":
    'set_required_audio_languages := ["eng"] ve set_preferred_audio_languages := ["jpn", "eng"] — istenen ses dili listelerinin yerini alır.',
  "settings.refReqOutputNotify": 'notify := "…" — bu bildirimi gönder.',
  "settings.refReqOutputShapingOutcome":
    "Otomatik onaylanan bir istek bu değerleri alır. İnceleme için bekletilen bir istek bunları onaylayana öneri olarak gösterir, reddedilen bir istek ise yalnızca izinde listeler. İki kural aynı şey için farklı değerler ayarlarsa istek inceleme için bekletilir.",
  "settings.refReqOutputNoSchedule":
    "İstek kurallarının zamanlaması yoktur: her istekte ve isteyenin ön denetiminde çalışırlar.",
  "settings.refReqOutputReasons":
    'reasons contains "…" — isteyene gösterilen kalıcı kodlar.',
  "settings.refReqOutputNoPackage":
    "package veya import satırı yazmayın. Scryer ikisini de üretir ve eşleştiriciyi bu düzenleyiciye verirken geri çıkarır.",
  "search.keepFor": "Tutma süresi",
  "search.keepForForever": "Sonsuza kadar",
  "search.keepForDays": "{{count}} gün",
  "search.keepForCustom": "Gün sayısı…",
  "search.keepForCustomLabel": "Tutulacak gün",
  "search.keepForHelp":
    "Scryer'ın bu medyayı sizin için ne kadar süre tuttuğu. Süre dolduğunda bir yaşam döngüsü kuralı onu kaldırabilir; sonsuza kadar tutmanın süresi hiç dolmaz.",
  "requests.preflightAutoApprove": "Bu otomatik olarak onaylanacak",
  "requests.preflightManualReview": "Bu onay gerektiriyor",
  "requests.preflightDeny": "Bu reddedilecek: {{reasons}}",
  "requests.preflightTags": "Eklenecek etiketler: {{tags}}.",
  "requests.shapingTitle": "Bir onay şu şekilde değiştirilir",
  "requests.shapingSetBy": "ayarlayan: {{rule}}",
  "requests.shapingConflict":
    "{{head}}: kurallar farklı değerler ayarlıyor, bu yüzden bir kişi karar verir",
  "requests.shapingSuggested": "Öneren kural: {{rule}}",
  "requests.shapingLeaseDays": "{{count}} gün",
  "requests.shapingSeasons": "Sezonlar: {{seasons}}",
  "requests.fallbackShapingConflict":
    "Kurallar aynı şey için farklı değerler ayarlıyor, bu yüzden bir kişi karar verir.",
  "requests.fallbackShapingInvalid":
    "Kurallar onaylardı, ancak ayarladıkları bir değer bu isteğe uygulanamıyor, bu yüzden bir kişi karar verir.",
  "requests.fallbackReportConflict":
    "Bildirim kuralları bu bildirim hakkında anlaşamıyor, bu yüzden bir kişi karar verir.",
  "settings.refReqSectionReport":
    "— Bir bildirim kuralının karar verdiği kötü dosya bildirimi; medya isteğinde bulunmaz",
  "settings.refReqReportReason":
    "corrupted, wrong_content, wrong_language, audio_out_of_sync, poor_quality veya other",
  "settings.refReqReportRemediation":
    "Bildirenin istediği: mark_bad veya recycle_and_search",
  "settings.refReqReportProvenance":
    "Dosya bilinen bir almadan geldiyse grabbed, aksi halde unknown",
  "settings.refReqReportHasDetails": "Bildirenin sorunu tarif edip etmediği",
  "settings.refReqReportTitleId": "Bildirilen dosyanın yapımı",
  "settings.refReqReportMediaFileId": "Bildirilen dosya; yollar gösterilmez",
  "settings.refReqReportAffectedEpisodeIds":
    "Bildirilen dosyanın içerdiği bölümler",
  "settings.refReqReportAffectedSeriesMovieLinkIds":
    "Bildirilen dosyanın hizmet ettiği diziden filme bağlantılar",
  "settings.refReqSectionReportFacts":
    "— Scryer'ın bildiren ve medya hakkında bildikleri",
  "settings.refReqSectionReportObservations":
    "— Her bildirim olgusunun bilinip bilinmediği",
  "settings.refReqReportFactsReporterRequestedMedia":
    "Bildirenin onaylanmış bir isteği yapımı oluşturduysa ve bildirilen medyayı kapsıyorsa true",
  "settings.refReqReportFactsReporterRequestedMediaValue":
    "Biliniyorsa olgunun değeri",
  "settings.requestPreviewReportReview":
    "Bu örnek bildirimi göndermek onu incelemeye bırakır.",
  "settings.requestPreviewReportReject":
    "Bu örnek bildirimi göndermek onu reddeder.",
  "settings.requestPreviewReportMarkBad":
    "Bu örnek bildirimi göndermek dosyayı kötü olarak işaretler. İstenen silme ve arama yine bir yöneticiyi bekler.",
  "requests.preflightReason": "Neden: {{reason}}.",
  "requests.preflightMetadataPartial":
    "Scryer bu yapım hakkındaki her şeyi okuyamadı, bu yüzden bir kişi karar verecek.",
  "requests.leaseForever": "Sonsuza kadar tutulur",
  "requests.leaseRequested": "İstenen: {{count}} gün",
  "requests.leaseDormant": "İlk içe aktarmadan itibaren {{count}} gün",
  "requests.leaseActive": "Tutulma bitişi: {{date}}",
  "requests.leaseExpired": "Kiranın süresi doldu",
  "requests.leaseReleased": "Kira serbest bırakıldı",
  "requests.decisionTitle": "Bunun nasıl karara bağlandığı",
  "requests.decisionPolicySaid":
    "Kuralların kararı: {{outcome}}; isteğe başka bir şey karar verdi.",
  "requests.decisionVotes": "Kural oyları",
  "requests.decisionNothingToShow":
    "Hiçbir kuralın bu istek hakkında söyleyecek bir şeyi yoktu.",
  "requests.decisionOutcomeAutoApprove": "Kuralca onaylandı",
  "requests.decisionOutcomeManualReview": "İncelemeye gönderildi",
  "requests.decisionOutcomeDeny": "Kuralca reddedildi",
  "requests.denyReason": "Ret nedeni: {{reasons}}",
  "requests.policyTagsLabel": "Eklenecek etiketler",
  "requests.voteApprove": "onayla",
  "requests.voteDeny": "reddet",
  "requests.voteManual": "inceleme",
  "requests.voteAbstain": "görüş yok",
  "requests.voteNone": "oy yok",
  "requests.voteFailed": "çalıştırılamadı",
  "requests.fallbackRuleManual": "Bir kural buna bir kişinin bakmasını istedi.",
  "requests.fallbackHeld":
    "Bir kural karar veremedi, çünkü okuduğu bir şey bilinmiyordu.",
  "requests.fallbackError":
    "Bir kural çalıştırılamadı, bu yüzden istek bir kişiye gitti.",
  "requests.fallbackErrorRules":
    "Çalıştırılamayan kurallar: {{rules}}. Bu yüzden istek bir kişiye gitti.",
  "requests.fallbackNoRuleMatched": "Bu istekle hiçbir kural eşleşmedi.",
  "requests.fallbackLibraryPermission":
    "İsteyenin İstekleri otomatik onayla izniyle onaylandı.",
  "requests.approvedLease": "Tutma süresi",
  "requests.approvedLeaseKeepForever": "İstendiği gibi sonsuza kadar",
  "requests.approvedLeaseKeepRequested": "İstendiği gibi {{count}} gün",
  "requests.approvedAudioLanguages": "Ses dilleri",
  "requests.approvedTags": "Etiketler",
  "requests.approvedTagsHelp":
    "Onayladığınızda yapıma uygulanır. Kuralların ürettikleriyle önceden doldurulur; bir yöneticinin Ayarlar > Etiketler'de tanımladığı herhangi bir etiketi ekleyin veya kaldırın.",
  "requests.approvedTagsNone": "Hiçbir etiket uygulanmayacak.",
  "requests.claimsShow": "Tutma",
  "requests.claimsHide": "Tutmayı gizle",
  "requests.claimsEmpty": "Bu yapımı hiçbir şey tutmuyor.",
  "requests.claimExpiresAt": "Tutulma bitişi: {{date}}",
  "requests.claimDurationDays": "İlk içe aktarmadan başlayarak {{count}} gün",
  "requests.claimReleasedReason": "Serbest bırakıldı: {{reason}}",
  "requests.claimStateDormant": "İçe aktarma bekleniyor",
  "requests.claimStateActive": "Tutuyor",
  "requests.claimStateExpired": "Süresi doldu",
  "requests.claimStateReleased": "Serbest bırakıldı",
  "requests.claimStateConverted": "Değiştirildi",
  "requests.claimExtend": "Uzat",
  "requests.claimExtendTitle": "Bu tutmayı uzat",
  "requests.claimExtendUntil": "Tutma bitişi",
  "requests.claimMakePermanent": "Kalıcı olarak tut",
  "requests.claimRelease": "Serbest bırak",
  "requests.claimReleaseTitle": "Bu tutmayı serbest bırak",
  "requests.claimReleaseReason": "Neden",
  "requests.claimReleaseReasonPlaceholder": "Bu tutmanın neden kaldırıldığı",
  "requests.claimReleaseReasonHelp":
    "Bir neden gereklidir; tutmayla birlikte kaydedilir.",
  "status.requestApprovedClaimFailed":
    "Onaylandı: {{name}}, ancak onu hiçbir şey tutmuyor: {{error}}",
  "status.claimExtended": "Tutma uzatıldı.",
  "status.claimMadePermanent": "Yapım artık kalıcı olarak tutuluyor.",
  "status.claimReleased": "Tutma serbest bırakıldı.",
  "settings.refReqSectionInput": "— Karar verilen istek",
  "settings.refReqInputSchemaVersion":
    "Bu belgenin biçiminin sürümü; yalnızca alan eklendiğinde değişir",
  "settings.refReqInputEvaluationTime":
    "İsteğin değerlendirildiği RFC3339 zaman damgası",
  "settings.refReqSectionNow":
    "— İsteğin ne zaman geldiğine bağlı kurallar için değerlendirme anındaki saat",
  "settings.refReqNowWeekday":
    "UTC'ye göre haftanın günü, küçük harfle ve İngilizce (monday … sunday)",
  "settings.refReqNowHourUtc": "UTC'ye göre günün saati, 0 ile 23 arası",
  "settings.refReqSectionRequester":
    "— İsteği yapan kişi. Bunlardan herhangi birini okuyan bir eşleştiricinin kaydedilmesi izin yönetimi yetkisi gerektirir",
  "settings.refReqRequesterUserId": "İsteyen hesabın tanımlayıcısı",
  "settings.refReqRequesterUsername": "İsteyen hesabın kullanıcı adı",
  "settings.refReqRequesterAccountKind":
    "Hesabın nasıl oluşturulduğu: local veya bir kimlik sağlayıcısı üzerinden ilk oturum açmada oluşturulan hesap için external_auto_provisioned",
  "settings.refReqRequesterAppPermissions":
    "Hesabın sahip olduğu uygulama genelindeki izinler",
  "settings.refReqRequesterLibraryPermissions":
    "Hesabın istek yapılan kitaplıktaki izinleri",
  "settings.refReqRequesterLinkedProviders":
    "Hesabın bağladığı medya sunucusu ve kimlik sağlayıcıları",
  "settings.refReqRequesterCreatedAt":
    "Hesabın oluşturulduğu zaman; Scryer bunu kaydetmeden önce oluşturulan hesap için absent",
  "settings.refReqRequesterLastLoginAt":
    "Hesabın en son oturum açtığı zaman; Scryer'da oturum açma kaydı yoksa absent",
  "settings.refReqRequesterAccountAgeDays":
    "Hesap oluşturulduğundan bu yana geçen tam gün; oluşturulma zamanı absent ise absent",
  "settings.refReqSectionLibrary": "— İsteğin hedeflediği kitaplık",
  "settings.refReqLibraryId": "Kitaplığın tanımlayıcısı",
  "settings.refReqLibraryName": "Kitaplığın adı",
  "settings.refReqLibraryFacet":
    "Kitaplığın barındırdığı medya türü (movie, series veya anime)",
  "settings.refReqLibraryIsDefault": "Bu, türünün varsayılan kitaplığıysa true",
  "settings.refReqSectionRequest": "— İstenen",
  "settings.refReqRequestOrigin":
    "İsteğin nereden geldiği: manual, public_list veya personal_list",
  "settings.refReqRequestTitle": "İstek anındaki başlık",
  "settings.refReqRequestYear": "Sağlayıcı biliyorsa çıkış yılı",
  "settings.refReqRequestExternalIds":
    "Sağlayıcı tanımlayıcıları; aşağıdaki input.request.external_ids bölümüne bakın",
  "settings.refReqRequestQualityProfileId":
    "İsteyenin seçtiği kalite profilinin tanımlayıcısı",
  "settings.refReqRequestQualityProfileName": "O profilin adı",
  "settings.refReqRequestMonitorType":
    "İsteyenin istediği takip; küçük harfle, boşluk, tire ve alt çizgiler kaldırılmış olarak (ör. allepisodes)",
  "settings.refReqRequestMonitorSelectionSeasonCount":
    "Gelişmiş bir takip seçiminin adlandırdığı sezon sayısı",
  "settings.refReqRequestMonitorSelectionSeasons":
    "Gelişmiş bir takip seçiminin adlandırdığı sezon numaraları, en düşükten başlayarak; seçim yoksa null",
  "settings.refReqRequestLeaseForever":
    "İsteyen medyayı sonsuza kadar tutmayı istediyse true",
  "settings.refReqRequestLeaseDays":
    "İsteyenin onu kaç gün tutmayı istediği; sonsuza kadar istediyse null",
  "settings.refReqRequestRequiredAudioLanguages":
    "İsteyenin yapımda bulunması gerektiğini söylediği ses dilleri. null kararı kitaplığa bırakır; boş liste hiçbir gereklilik istemez",
  "settings.refReqRequestPreferredAudioLanguages":
    "İsteyenin sırayla tercih ettiği ses dilleri. null kararı kitaplığa bırakır",
  "settings.refReqRequestList":
    "İsteği gönderen liste; aşağıdaki input.request.list bölümüne bakın. Elle yapılan istekte bulunmaz",
  "settings.refReqSectionExternalIds":
    "— input.request.external_ids üzerindeki sağlayıcı tanımlayıcıları",
  "settings.refReqSectionRequestList":
    "— Bir liste isteğinin arkasındaki liste, input.request.list üzerinde. Elle yapılan istekte ve liste okunamadığında bulunmaz",
  "settings.refReqRequestListSubscriptionId": "Listenin tanımlayıcısı",
  "settings.refReqRequestListName":
    "Listenin adı; adı hiçbir zaman verilmeyen kişisel liste için absent",
  "settings.refReqRequestListScope": "public veya personal",
  "settings.refReqRequestListMode":
    "Listenin öğeleriyle yaptığı: add, hold, request veya discover",
  "settings.refReqRequestListProvider": "Liste sağlayıcısı",
  "settings.refReqRequestListOwnerIsRequester":
    "Listenin sahibi isteyense true",
  "settings.refReqRequestListOwnerListPolicy":
    "Sahibin liste ilkesi: auto, approval veya none; hiçbiri kayıtlı değilse approval",
  "settings.refReqRequestListRank":
    "Öğenin listedeki sırası; liste onu sıralamıyorsa absent",
  "settings.refReqRequestListIsWatchlist":
    "Liste, sahibin bağlı bir hesaptaki kendi sonra izle listesiyse true",
  "settings.refReqRequestListSourceType":
    "Sağlayıcıdaki liste türü, küçük harfle (ör. watchlist, plantowatch veya list)",
  "settings.refReqExternalIdsTmdb": "Sağlayıcıda varsa TMDB tanımlayıcısı",
  "settings.refReqExternalIdsImdb": "Sağlayıcıda varsa IMDb tanımlayıcısı",
  "settings.refReqExternalIdsTvdb": "Sağlayıcıda varsa TVDB tanımlayıcısı",
  "settings.refReqSectionFacts":
    "— Scryer'ın medya ve bu isteyenin geçmişi hakkında bildikleri. Scryer'ın gözlemleyemediği bir olgu bulunmaz ve eksik bir olguyu okumak isteği bir kişi için bekletir",
  "settings.refReqFactsAgeRating": "Sertifikanın gerektirdiği en düşük yaş",
  "settings.refReqFactsCertifications":
    "Üst verinin taşıdığı her sertifika; aşağıdaki input.facts.certifications[] bölümüne bakın",
  "settings.refReqFactsCertificationLabel":
    "ABD sertifika etiketi (ör. G, PG, PG-13, R)",
  "settings.refReqFactsCertificationRank":
    "Kuralların etiket listelemek yerine karşılaştırabilmesi için o etiketin en düşükten başlayan sayı karşılığı",
  "settings.refReqFactsCommonsenseRecommended":
    "Common Sense Media'nın yapımı yaş grubu için önerip önermediği",
  "settings.refReqFactsGenres": "Yapımdaki tür adları",
  "settings.refReqFactsCanonicalTagKeys":
    "Yapım için Scryer'ın standart etiket anahtarları",
  "settings.refReqFactsThemes": "Yapımdaki tema adları",
  "settings.refReqFactsIsAdult":
    "Üst verinin yapımı yetişkin olarak işaretleyip işaretlemediği",
  "settings.refReqFactsRating": "Birleşik üst veri değerlendirmesi",
  "settings.refReqFactsRatingsBySource":
    "Aynı değerlendirmeler, onları veren kaynağa göre anahtarlanmış",
  "settings.refReqFactsTmdbVoteAverage": "TMDB'nin ortalama oyu",
  "settings.refReqFactsTmdbVoteCount": "O ortalamanın kaç oydan oluştuğu",
  "settings.refReqFactsPopularity": "Sağlayıcı popülerlik puanı",
  "settings.refReqFactsRuntimeMinutes": "Dakika cinsinden süre",
  "settings.refReqFactsOriginalLanguage": "Özgün dil kodu",
  "settings.refReqFactsCountry": "Menşe ülke",
  "settings.refReqFactsNetwork": "Yayınlayan kanal",
  "settings.refReqFactsStudio": "Yapan stüdyo",
  "settings.refReqFactsContentStatus":
    "Sağlayıcı içerik durumu (ör. Continuing, Ended)",
  "settings.refReqFactsReleaseDate": "Filmler için çıkış tarihi",
  "settings.refReqFactsFirstAired": "Diziler için ilk yayın tarihi",
  "settings.refReqFactsReleaseAgeDays":
    "Kaç gün önce çıktığı veya ilk yayınlandığı",
  "settings.refReqFactsAwardCount": "Üst verinin kaydettiği ödül sayısı",
  "settings.refReqFactsQualityProfileTiers":
    "İsteyenin seçtiği kalite profilindeki düzey adları",
  "settings.refReqFactsQualityProfileMaxResolution":
    "O profilin izin verdiği en yüksek dikey çözünürlük, piksel cinsinden",
  "settings.refReqFactsQualityProfileAllowsUpgrades":
    "O profilin ilk almadan sonra yükseltmeye devam edip etmediği",
  "settings.refReqFactsExistsInLibraryIds":
    "Bu yapımı zaten barındıran kitaplıklar",
  "settings.refReqFactsPreviousRequestCount":
    "Bu yapımın daha önce kaç kez istendiği",
  "settings.refReqFactsPreviouslyDenied":
    "Bu önceki isteklerden birinin reddedilip reddedilmediği",
  "settings.refReqFactsPreviouslyApproved":
    "Bu önceki isteklerden birinin onaylanıp onaylanmadığı",
  "settings.refReqFactsPendingRequestCount":
    "Bu isteyenin kaç isteğinin hâlâ beklediği",
  "settings.refReqFactsApprovedLast30d":
    "Bu isteyenin son otuz günde onaylanan istek sayısı",
  "settings.refReqFactsDeniedLast30d": "Son otuz günde reddedilenlerin sayısı",
  "settings.refReqFactsTotalApproved":
    "Bu isteyenin şimdiye kadar onaylanan istek sayısı",
  "settings.refReqFactsActiveLeaseCount":
    "Bu isteyenin şu anda kirasını tuttuğu yapım sayısı",
  "settings.refReqFactsDaysSinceLastRequest":
    "Bu isteyenin son isteğinden bu yana geçen gün",
  "settings.refReqFactsLibraryTitleCount":
    "Hedef kitaplığın barındırdığı yapım sayısı",
  "settings.refReqFactsSeasonCount": "Diziler için dizinin sezon sayısı",
  "settings.refReqFactsEpisodeCount":
    "Diziler için dizinin normal bölüm sayısı",
  "settings.refReqFactsAiredEpisodeCount":
    "Bu bölümlerden değerlendirme gününe kadar yayınlananların sayısı",
  "settings.refReqFactsUnairedEpisodeCount":
    "Bu bölümlerden henüz yayınlanmamış olanların sayısı",
  "settings.refReqFactsNextEpisodeAirDate": "Sonraki bölümün yayın zamanı",
  "settings.refReqFactsTheatricalReleaseDate":
    "Filmler için sinema çıkış tarihi",
  "settings.refReqFactsDigitalReleaseDate": "Filmler için dijital çıkış tarihi",
  "settings.refReqFactsPhysicalReleaseDate":
    "Filmler için fiziksel (disk) çıkış tarihi",
  "settings.refReqFactsHomeReleaseAvailable":
    "Filmin dijital olarak veya diskte çıkıp çıkmadığı",
  "settings.refReqFactsDaysUntilRelease": "Filmin ilk çıkışına kalan gün",
  "settings.refReqFactsOtherRequesterCount":
    "Bu yapımı isteyen diğer üye sayısı",
  "settings.refReqFactsPendingByOtherRequester":
    "Başka bir üyenin bu yapım için isteğinin bekleyip beklemediği",
  "settings.refReqFactsOnRequesterWatchlist":
    "Yapımın isteyenin kendi izleme listesinde olup olmadığı",
  "settings.refReqFactsRequesterWatchlistDays":
    "Yapımın ne zamandır isteyenin izleme listesinde olduğu",
  "settings.refReqFactsListExcluded":
    "Bir liste hariç tutmasının bu yapımı kapsayıp kapsamadığı",
  "settings.refReqFactsRequesterTitlesInLibraryCount":
    "Bu isteyenin isteklerinin hedef kitaplığa eklediği yapım sayısı",
  "settings.refReqFactsStorageRootId": "Yapımın depolanacağı kök klasör",
  "settings.refReqFactsStorageAvailableBytes":
    "O kökteki boş alan, bayt cinsinden",
  "settings.refReqFactsStorageTotalBytes":
    "O kökün dosya sisteminin toplam boyutu, bayt cinsinden",
  "settings.refReqFactsStorageAvailablePercent":
    "O kökteki boş alan, yüzde olarak",
  "settings.refReqSectionCertifications":
    "— input.facts.certifications içindeki her sertifika için bir girdi",
  "settings.refReqCertCountry": "Sertifikanın verildiği ülke",
  "settings.refReqCertValue": "Sertifikanın kendisi (ör. PG-13)",
  "settings.refReqCertSource": "Sertifikanın nereden geldiği",
  "settings.refReqSectionObservations":
    "— Aynı olgular, absent ile unknown arasını ayırması veya nedeni okuması gereken kurallar için tam zarflar olarak. Bir olguyu buradan okumak o olguyu otomatik bekletmenin dışına çıkarır: üç değerli yanıtın sorumluluğunu siz üstlenirsiniz.",
  "settings.refReqObsStatus":
    "known, absent veya unknown. absent, kaynağın yanıt verdiği ve değerin olmadığı anlamına gelir; unknown, Scryer'ın öğrenemediği anlamına gelir. value okumadan önce bunu sınayın; unknown bir olgu hiçbir zaman false, 0 veya boş dizeye dönüştürülmez.",
  "settings.refReqObsObservedAt":
    "Kaynak bir zaman kaydettiyse değerin gözlemlendiği zaman",
  "settings.refReqObsReason":
    "Olgunun neden unknown olduğunu veya absent bir olgunun neden değeri olmadığını açıklayan kalıcı makine kodu",
  "settings.refReqSectionObsCertifications":
    "— input.observations.certifications.value içindeki her sertifika için bir girdi",
  "settings.refReqFactsAgeRatingValue":
    "Sertifikanın gerektirdiği en düşük yaş; üst veri hiç vermiyorsa no_age_rating nedeniyle absent",
  "settings.refReqFactsCertificationsValue":
    "Her sertifika için bir girdi; aşağıdaki input.observations.certifications.value[] bölümüne bakın",
  "settings.refReqFactsCertificationLabelValue":
    "ABD sertifika etiketi; üst veri ABD sertifikası taşımıyorsa absent",
  "settings.refReqFactsCertificationRankValue":
    "O etiketin en düşükten başlayan sayı karşılığı; etiket Scryer'ın sıralamadığı bir etiketse absent",
  "settings.refReqFactsCommonsenseRecommendedValue":
    "Common Sense Media yapımı yaş grubu için öneriyorsa true",
  "settings.refReqFactsGenresValue":
    "Yinelenenleri çıkarılmış tür adları; üst veri hiç tür adlandırmıyorsa boş liste",
  "settings.refReqFactsCanonicalTagKeysValue":
    "Yinelenenleri çıkarılmış standart etiket anahtarları",
  "settings.refReqFactsThemesValue": "Yinelenenleri çıkarılmış tema adları",
  "settings.refReqFactsIsAdultValue":
    "Üst veri yapımı yetişkin olarak işaretliyorsa true",
  "settings.refReqFactsRatingValue": "Sayı olarak birleşik değerlendirme",
  "settings.refReqFactsRatingsBySourceValue":
    "Kaynak adına göre anahtarlanmış bir nesne; her değer o kaynağın değerlendirmesidir",
  "settings.refReqFactsTmdbVoteAverageValue":
    "Sayı olarak TMDB'nin ortalama oyu",
  "settings.refReqFactsTmdbVoteCountValue": "O ortalamanın kaç oydan oluştuğu",
  "settings.refReqFactsPopularityValue": "Sayı olarak popülerlik puanı",
  "settings.refReqFactsRuntimeMinutesValue": "Tam dakika cinsinden süre",
  "settings.refReqFactsOriginalLanguageValue": "Kod olarak özgün dil",
  "settings.refReqFactsCountryValue": "Menşe ülke",
  "settings.refReqFactsNetworkValue": "Kanalın adı",
  "settings.refReqFactsStudioValue": "Stüdyonun adı",
  "settings.refReqFactsContentStatusValue": "Sağlayıcının içerik durumu dizesi",
  "settings.refReqFactsReleaseDateValue":
    "Kaynağın bildirdiği şekliyle çıkış tarihi, RFC3339 veya YYYY-MM-DD",
  "settings.refReqFactsFirstAiredValue":
    "Kaynağın bildirdiği şekliyle ilk yayın tarihi, RFC3339 veya YYYY-MM-DD",
  "settings.refReqFactsReleaseAgeDaysValue":
    "Çıkıştan veya ilk yayından bu yana geçen tam gün",
  "settings.refReqFactsAwardCountValue":
    "Kaydedilen ödül sayısı; hiç yoksa doğrulanmış sıfır",
  "settings.refReqFactsAwards":
    "Yapımın kazandığı her ödül; aşağıdaki input.facts.awards[] bölümüne bakın",
  "settings.refReqFactsAwardsValue":
    "Kazanılan her ödül için bir girdi; hiç kazanmadıysa bilinen boş liste. Aşağıdaki input.observations.awards.value[] bölümüne bakın",
  "settings.refReqSectionAwards":
    "— input.facts.awards içindeki kazanılan her ödül için bir girdi",
  "settings.refReqSectionObsAwards":
    "— input.observations.awards.value içindeki kazanılan her ödül için bir girdi",
  "settings.refReqAwardName": "Ödülün adı",
  "settings.refReqAwardId": "Ödülün Wikidata kimliği (ör. Q102427)",
  "settings.refReqAwardYear": "Biliniyorsa ödülün kazanıldığı yıl",
  "settings.refReqAwardRecipient":
    "Kimin kazandığı: yapımın kendisi veya yapım için kazanan kişi",
  "settings.refReqAwardRecipientId": "Kazananın Wikidata kimliği",
  "settings.refReqAwardGivenTo":
    "Yapım kazandıysa work, yapım için bir kişi kazandıysa person",
  "settings.refReqFactsQualityProfileTiersValue":
    "Seçilen profildeki düzey adları, profil sırasıyla",
  "settings.refReqFactsQualityProfileMaxResolutionValue":
    "Profilin izin verdiği en yüksek dikey çözünürlük, piksel cinsinden",
  "settings.refReqFactsQualityProfileAllowsUpgradesValue":
    "Profil ilk almadan sonra yükseltmeye devam ediyorsa true",
  "settings.refReqFactsExistsInLibraryIdsValue":
    "Yapımı zaten barındıran kitaplıkların tanımlayıcıları; hiçbiri barındırmıyorsa boş liste",
  "settings.refReqFactsPreviousRequestCountValue":
    "Herhangi bir isteyenin bu yapım için önceki istek sayısı",
  "settings.refReqFactsPreviouslyDeniedValue":
    "Bu önceki isteklerden biri reddedildiyse true",
  "settings.refReqFactsPreviouslyApprovedValue":
    "Bu önceki isteklerden biri onaylandıysa true",
  "settings.refReqFactsPendingRequestCountValue":
    "Bu isteyenin hâlâ karar bekleyen istek sayısı",
  "settings.refReqFactsApprovedLast30dValue":
    "Değerlendirme zamanına göre ölçülen, son otuz günde onaylananların sayısı",
  "settings.refReqFactsDeniedLast30dValue":
    "Değerlendirme zamanına göre ölçülen, son otuz günde reddedilenlerin sayısı",
  "settings.refReqFactsTotalApprovedValue":
    "Bu isteyenin şimdiye kadar onaylanan istek sayısı",
  "settings.refReqFactsActiveLeaseCountValue":
    "Bu isteyenin şu anda kirasını tuttuğu yapım sayısı, dormant kiralar dahil",
  "settings.refReqFactsDaysSinceLastRequestValue":
    "İsteyenin önceki isteğinden bu yana geçen tam gün; bu ilk isteğiyse no_previous_request nedeniyle absent",
  "settings.refReqFactsLibraryTitleCountValue":
    "Hedef kitaplıktaki yapım sayısı",
  "settings.refReqFactsSeasonCountValue":
    "Sezon sayısı; film için not_a_series nedeniyle absent, istek dizi biçimi taşımıyorsa metadata_unavailable nedeniyle unknown",
  "settings.refReqFactsEpisodeCountValue":
    "Normal bölüm sayısı; absent ve unknown, season_count'taki gibi",
  "settings.refReqFactsAiredEpisodeCountValue":
    "İstek yapıldığında yayınlanmış bölümler ile değerlendirme gününde veya öncesinde planlananlar",
  "settings.refReqFactsUnairedEpisodeCountValue":
    "episode_count eksi aired_episode_count, asla sıfırın altında değil",
  "settings.refReqFactsNextEpisodeAirDateValue":
    "Değerlendirme gününden sonraki ilk bölümün YYYY-MM-DD tarihi; planlanmış bölüm yoksa no_scheduled_episode nedeniyle absent",
  "settings.refReqFactsTheatricalReleaseDateValue":
    "YYYY-MM-DD; yoksa no_theatrical_release_date, dizi için not_a_movie nedeniyle absent; tarihler toplanmadıysa not_yet_collected veya metadata_unavailable nedeniyle unknown",
  "settings.refReqFactsDigitalReleaseDateValue":
    "YYYY-MM-DD; yoksa no_digital_release_date nedeniyle absent; aksi halde theatrical_release_date gibi",
  "settings.refReqFactsPhysicalReleaseDateValue":
    "YYYY-MM-DD; yoksa no_physical_release_date nedeniyle absent; aksi halde theatrical_release_date gibi",
  "settings.refReqFactsHomeReleaseAvailableValue":
    "Dijital veya fiziksel bir tarih değerlendirme gününde veya öncesindeyse true",
  "settings.refReqFactsDaysUntilReleaseValue":
    "Bilinen en erken tarihe kalan tam gün; çıktıktan sonra already_released, tarih bilinmiyorsa no_release_date nedeniyle absent",
  "settings.refReqFactsOtherRequesterCountValue":
    "Farklı diğer isteyenlerin sayısı; Scryer isteklerini okuyamadıysa catalog_unavailable nedeniyle unknown",
  "settings.refReqFactsPendingByOtherRequesterValue":
    "Başka bir üyenin isteği hâlâ karar bekliyorsa true; unknown, other_requester_count'taki gibi",
  "settings.refReqFactsOnRequesterWatchlistValue":
    "İsteyenin bağladığı eşitlenmiş bir izleme listesinde yapım varsa true; hiç bağlamadıysa no_watchlist_linked nedeniyle absent; listelere güvenilemiyorsa watchlist_not_synced, watchlist_stale veya list_store_unreadable nedeniyle unknown",
  "settings.refReqFactsRequesterWatchlistDaysValue":
    "Oraya ilk girdiğinden bu yana geçen tam gün; bir izleme listesinde değilse not_on_a_watchlist nedeniyle absent; aksi halde on_requester_watchlist gibi",
  "settings.refReqFactsListExcludedValue":
    "Tüm listeler veya bu isteğin arkasındaki liste için bir hariç tutma yapımı adlandırıyorsa true; okunamadılarsa list_exclusions_unavailable nedeniyle unknown",
  "settings.refReqFactsRequesterTitlesInLibraryCountValue":
    "Hedef kitaplıkta bu isteyenin isteklerinden oluşturulan yapım sayısı; sayılamadılarsa requester_titles_unavailable nedeniyle unknown",
  "settings.refReqFactsStorageRootIdValue":
    "Kitaplığın varsayılan kökünün veya ilk kökünün tanımlayıcısı; kitaplığın hiç kökü yoksa storage_root_unavailable nedeniyle unknown",
  "settings.refReqFactsStorageAvailableBytesValue":
    "Scryer'ın kökü en son örneklediği andaki boş bayt, en fazla on dakika önce; ne zaman olduğunu observed_at söyler. storage_not_sampled, storage_sample_stale veya storage_capacity_unavailable nedeniyle unknown, asla sıfır değil",
  "settings.refReqFactsStorageTotalBytesValue":
    "Aynı örnekten toplam bayt; unknown, storage_available_bytes'taki gibi",
  "settings.refReqFactsStorageAvailablePercentValue":
    "Aynı örnekten, boş bayt çarpı 100 bölü toplam bayt; unknown, storage_available_bytes'taki gibi",
  "move.dialogTitle": "Yapımları taşı",
  "move.destinationLibrary": "Hedef kitaplık",
  "move.destinationRoot": "Hedef kök",
  "move.destinationRootPlaceholder": "Bir kök seçin",
  "move.actionHeading": "Şuraya taşı…",
  "move.actionDescription":
    "Bu yapımın dosyalarını başka bir kök klasöre veya başka bir kitaplığa taşıyın.",
  "move.actionButton": "Şuraya taşı…",
  "move.kindRootHeading": "Başka bir köke taşı",
  "move.kindLibraryHeading": "Başka bir kitaplığa taşı",
  "move.noOtherRoots":
    "Bu kitaplığın taşınabilecek başka kök klasörü yok. Kitaplığa bir tane ekleyin veya yapımı başka bir kitaplığa taşıyın.",
  "move.back": "Geri",
  "move.next": "İleri",
  "move.destinationNoSelection": "Seçili yapım yok.",
  "move.destinationMixedSourceLibraries":
    "Seçim birden fazla kitaplığa yayılıyor; her seferinde bir kitaplık taşıyın.",
  "move.destinationCrossLibraryNotice":
    "Bu yapımlar geçerli kitaplıklarından ayrılır ve şu kitaplığın parçası olur: {{library}}.",
  "move.transferIntoLibrary": "Aktarılacağı kitaplık: {{library}}.",
  "move.sameNameWarning":
    "“{{library}}” kitaplığında “{{title}}” adlı bir yapım zaten var. Scryer asla ada göre birleştirmez, bu yüzden bu aktarım o adda iki yapım bırakır.",
  "move.ambiguousDestinationHelp":
    "Hedef kitaplıktaki birden fazla yapım bu yapımın kimliğini paylaşıyor ve Scryer aralarında tahmin yürütmez. Önce kimliği hedef kitaplıkta çözün, ardından bu yapımı yeniden taşıyın.",
  "move.ambiguousCandidateShared": "Paylaşılan: {{identities}}",
  "move.mergeStatement":
    "“{{title}}” ile birleşir. İkisi tek bir yapım olur: bu yapımın kimliği emilir ve “{{title}}” yapımının ayarları geçerli olur.",
  "move.mergeSummaryHeading": "Bu birleştirmenin yaptıkları",
  "move.mergeNoDetails": "Bu birleştirme başka hiçbir şey taşımaz.",
  "move.mergeBlockedHeading":
    "Bu birleştirme çalıştırılamaz: bu kayıtlar aktarılamaz.",
  "move.mergeCarried":
    "{{files}} medya dosyası ve {{history}} geçmiş girdisi birlikte gelir.",
  "move.mergeDropped":
    "Bu yapımdaki diğer {{count}} kayıt (etiketler, istekler, edinim durumu) onunla birlikte emekliye ayrılır.",
  "move.mergeRoleChangesHeading": "{{demotions}} dosya ek kopya olur",
  "move.mergeRoleChangesHeadingPlain": "Dosya rolleri",
  "move.mergeRoleGroup.DESTINATION_PRIMARY_RETAINED":
    "“{{title}}” yapımının bu bölümler için zaten birincil dosyası var. Gelen dosyalar ek kopya olarak tutulur ve orada zaten olan hiçbir şey değiştirilmez.",
  "move.mergeRoleGroup.DESTINATION_PRIMARY_RETAINED_TITLE":
    "“{{title}}” yapımının zaten birincil dosyası var. Gelen dosya ek kopya olarak tutulur ve orada zaten olan hiçbir şey değiştirilmez.",
  "move.mergeRoleGroup.SOURCE_PRIMARY_ALREADY_CLAIMED":
    "Bu taşımadaki başka bir dosya bu bölümler için zaten birincil, bu yüzden bunlar ek kopya olarak tutulur.",
  "move.mergeRoleGroup.SOURCE_PRIMARY_ALREADY_CLAIMED_TITLE":
    "Bu taşımadaki başka bir dosya zaten birincil, bu yüzden bu dosya ek kopya olarak tutulur.",
  "move.mergeRoleGroup.COLLAPSED_SOURCE_EPISODES":
    "Bu dosyalar burada, hedefte tek bir bölüm olan iki bölüm altında listeleniyor. Orada her biri bir kez listelenir.",
  "move.mergeRoleUnnamedFile": "dosya {{id}}",
  "move.catalogOnlyFastPath":
    "Bu yapımların diskte dosyası yok, bu yüzden bu yalnızca katalogda yeniden atamadır: hiçbir şey taşınmaz ve mod gerekmez.",
  "move.selectDestinationPrompt": "Planı görmek için bir hedef kök seçin.",
  "move.previewLoading": "Tüm bilgiler toplanıyor...",
  "move.gatheringInfo": "Tüm bilgiler toplanıyor...",
  "move.methodManaged": "Dosyaları Scryer taşısın",
  "move.methodManual": "Dosyaları ben taşıyacağım",
  "move.manualLoading": "Klasör talimatları yükleniyor...",
  "move.manualInstructions":
    "Dosyaları taşıyın, ardından geri gelip İleri'ye tıklayın.",
  "move.changeDestination": "Hedefi değiştir",
  "move.manualMappingChanged":
    "Katalog konumları değişti. İleri'ye yeniden tıklamadan önce güncellenen klasörleri gözden geçirin.",
  "move.manualStructure":
    "Dosya adlarını ve göreli dizinleri koruyarak aşağıdaki hedef klasörleri kullanın. İleri kataloğu günceller ve dosyaları taşıdığınıza güvenir; Scryer onları denetlemez veya değiştirmez.",
  "move.manualSource": "Geçerli klasör",
  "move.manualDestination": "Taşınacak klasör",
  "move.retryInstructions": "Talimatları yeniden yükle",
  "move.previewFailed": "Taşıma önizlenemedi.",
  "move.planChanged":
    "Plan siz önizledikten sonra değişti. Onaylamadan önce yeni planı gözden geçirin.",
  "move.rePreview": "Yeniden önizle",
  "move.summaryTitles": "Yapımlar",
  "move.summaryFiles": "Dosyalar",
  "move.summarySize": "Toplam boyut",
  "move.sampledItems": "örnek",
  "move.blockedHeading": "{{count}} yapım henüz taşınamıyor",
  "move.blockedHelp":
    "Geri kalanını taşımak için seçimlerini kaldırın veya işlerinin bitmesini bekleyin.",
  "move.deselect": "Seçimi kaldır",
  "move.deselectedCount": "{{count}} yapım bu taşımadan çıkarıldı.",
  "move.restoreSelection": "Seçimi geri yükle",
  "move.titleFileSummary": "{{files}} dosya · {{size}}",
  "move.freeSpaceRequired":
    "Hedefte gereken: {{required}}; boş: {{available}}.",
  "move.freeSpaceUnknown": "bilinmiyor",
  "move.freeSpaceInsufficient": "Hedefte yeterli boş alan yok.",
  "move.startRefusedNoSpace":
    "Hedefte bu taşıma için yeterli boş alan yok. Yer açın veya daha az yapım taşıyın, ardından yeniden deneyin.",
  "move.freeSpaceNotProbed": "Hedef birim ölçülemedi.",
  "move.freeSpaceRecycleOtherVolume":
    "Geri dönüşüm kutusu başka bir birimde; gereken: {{required}}.",
  "move.typedConfirmationPrompt": "Onaylamak için ifadeyi yazın",
  "move.confirm": "Taşımayı başlat",
  "move.startFailed": "Taşıma başlatılamadı.",
  "move.operationLoading": "İşlem yükleniyor…",
  "move.operationLoadFailed": "İşlem yüklenemedi.",
  "move.operationMissing": "Bu işlem artık yok.",
  "move.operationProgress":
    "Yapımlar {{titles}} · Dosyalar {{files}} · {{bytes}}",
  "move.transferShowMore": "Daha fazla göster",
  "move.groupShowing": "Gösterilen: {{shown}} / {{total}}",
  "move.groupShowMore": "{{count}} tane daha göster",
  "move.transferFilesForTitle": "Dosyaları göster: {{title}}",
  "move.transferFilePath": "Dosya",
  "move.transferCopyProgress": "Yerleştirme",
  "move.transferPlacementAwaitingComparison": "Karşılaştırma bekleniyor",
  "move.transferVerifyProgress": "Doğrulama",
  "move.transferNoFiles": "Bu yapım için dosya aktarımı yok.",
  "move.transferFileState.QUEUED": "Kuyrukta",
  "move.transferFileState.WAITING_FOR_STORAGE":
    "Depolama bekleniyor · 2 dakikada bir denetleniyor",
  "move.transferFileState.DUPLICATE": "Yinelenen (kopya yok)",
  "move.transferFileState.MOVING": "Taşınıyor",
  "move.transferFileState.VERIFYING": "Doğrulanıyor",
  "move.transferFileState.COMPARING": "Dosyalar karşılaştırılıyor",
  "move.transferFileState.RECORDING": "Sonuç kaydediliyor",
  "move.transferFileState.DONE": "Bitti",
  "move.transferFileState.FAILED": "Hata",
  "move.transferFileState.BLOCKED": "Engellendi",
  "move.transferFileState.CANCELED": "İptal edildi",
  "move.transferFileState.NOT_PROCESSED": "İşlenmedi",
  "move.transferShowLess": "Daha az göster",
  "move.transferOverallProgress": "Genel ilerleme",
  "move.transferEstimating": "Tahmin ediliyor…",
  "move.transferDisconnected": "Yeniden bağlanılıyor…",
  "move.transferEta": "Yaklaşık {{minutes}} dk kaldı",
  "move.transferColumnTitle": "Yapım",
  "move.transferColumnStatus": "Durum",
  "move.transferColumnFiles": "Biten/toplam dosya",
  "move.transferColumnCurrentFile": "Geçerli dosya",
  "move.transferColumnProgress": "İlerleme",
  "move.transferRange": "{{from}}–{{to}} / {{total}}",
  "move.transferPrevious": "Önceki",
  "move.transferNext": "Sonraki",
  "move.transferActive": "{{copying}} taşınıyor · {{verifying}} doğrulanıyor",
  "move.transferActiveRecording":
    "{{copying}} taşınıyor · {{verifying}} doğrulanıyor · {{recording}} kaydediliyor",
  "move.transferTitleRecording": "Sonuçlar kaydediliyor",
  "move.transferDetailPending": "Başka ayrıntı yok.",
  "move.assetRenamedAs": "{{from}} → {{to}}",
  "move.assetDeduplicatedAgainst":
    "{{from}}, {{to}} ile karşılaştırılarak yinelenenden arındırıldı",
  "move.cancelAction": "İşlemi iptal et",
  "move.cancelRequested":
    "İptal istendi; süren işler güvenli şekilde bitiriliyor.",
  "move.cancelNotPossible": "Bu işlem zaten bitti.",
  "move.cancelFailed": "İptal istenemedi.",
  "move.cancelDraining": "Süren işler bitiriliyor",
  "move.resumeAction": "Sürdür",
  "move.resumeRequested": "Son doğrulanmış denetim noktasından sürdürülüyor.",
  "move.resumeNotPossible": "Bu işlem sürdürülemez.",
  "move.resumeFailed": "İşlem sürdürülemedi.",
  "move.retryAction": "Yeniden dene",
  "move.retryRequested":
    "Son doğrulanmış denetim noktasından yeniden deneniyor.",
  "move.retryNotPossible": "Bu işlem yeniden denenemez.",
  "move.retryFailed": "İşlem yeniden denenemedi.",
  "move.abandonAction": "Vazgeç",
  "move.abandonRequested":
    "Vazgeçildi. Yapımları ve kökleri serbest bırakıldı; biten yapımlar değişmedi ve depolama geri geldiğinde Yeniden dene geri kalanını taşır.",
  "move.abandonNotPossible": "Bu işlem zaten durdu.",
  "move.abandonFailed": "İşlemden vazgeçilemedi.",
  "move.stalledNoRunner": "Çalıştıran yok",
  "move.stalledGuidance":
    "Bu işlem üzerinde çalışan bir çalıştırıcı yok. Depolama geri geldiyse Sürdür'e basın. Geri gelmeyecekse yapımlarını ve köklerini serbest bırakmak için Vazgeç'e basın; ardından Yeniden dene kullanılabilir.",
  "move.planAgainAction": "Yeniden planla",
  "move.planAgainTitleAction": "Bu yapımı yeniden planla",
  "move.planAgainFailed": "Taşıma iletişim kutusu açılamadı.",
  "move.planAgainCatalogBlocked":
    "{{count}} yapım, dosyalar doğrulandıktan sonra katalog güncellemeleri bitmediği için Yeniden planla dışında bırakıldı; Yeniden dene onları bitirir.",
  "move.reason.ownership_conflict":
    "Bu yapımların veya köklerin bazıları hâlâ başka bir işleme ait. Bitmesini bekleyin (veya iptal edin), ardından yeniden deneyin.",
  "move.reason.storage_error":
    "Bir dosya okunamadı veya yazılamadı. Kaynaktan hiçbir şey kaldırılmadı. Depolama sorununu (boş alan, izinler, bağlama noktası) düzeltin, ardından yeniden deneyin; zaten doğrulanmış dosyalar yeniden kopyalanmaz.",
  "move.reason.verification_mismatch":
    "Kopyalanan bir dosya kaynağıyla eşleşmedi. Kaynağa dokunulmadı ve kopyaya güvenilmiyor. Yeniden deneyin; aynı dosya yine başarısız olursa hedef diski denetleyin.",
  "move.reason.stale_plan":
    "Önizleme alındıktan sonra planın altında bir şey değişti. Tamamlanan yapımlar tutarlı. Yeni bir önizlemeyle devam etmek için taşımayı yeniden planlayın.",
  "move.reason.merge_unavailable":
    "Bu yapım artık hedefiyle birleşemez. Hedef yapımı düzeltin (veya seçimini kaldırın), ardından taşımayı yeniden planlayın.",
  "move.reason.catalog_write_failed":
    "Dosyalar kopyalandı ve doğrulandı, ancak katalog güncellemesi başarısız oldu. Kaynaktan hiçbir şey kaldırılmadı. Katalog güncellemesini bitirmek için yeniden deneyin; başarılı olana kadar bu yapım için yeni bir taşıma planlamayın.",
  "move.reason.source_cleanup_failed":
    "Taşıma bitti, ancak eski kopya kaldırılamadı. Kaldırmak için yeniden deneyin veya yapımın yeni konumundan oynatıldığını doğrulayıp eski klasörü kendiniz silin.",
  "move.reason.stranded":
    "Bu işlem kabul edildi ama hiç çalışmadı. Yeniden deneyin veya taşımayı yeniden planlayın.",
  "move.reason.canceled":
    "Bir yapım sınırında iptal edildi. Tamamlanan yapımlar değişmedi; geri kalanını taşımak için yeniden deneyin.",
  "move.reason.abandoned":
    "Vazgeçildi. Tamamlanan yapımlar değişmedi. Depolama geri geldiğinde yeniden deneyin.",
  "move.reason.root_unavailable":
    "Bu işlemin gerektirdiği bir kök kullanılamıyor. Yeniden bağlandığında sürdürün veya yapımlarını serbest bırakmak için işlemden vazgeçin.",
  "move.class.ROOT_MOVE": "Hedef köke taşınıyor",
  "move.class.CROSS_LIBRARY_TRANSFER": "Başka bir kitaplığa aktarılıyor",
  "move.class.CATALOG_ONLY": "Yalnızca katalog (diskte dosya yok)",
  "move.class.NO_OP": "Zaten hedefte",
  "move.class.NEEDS_RESOLUTION": "Karar gerekiyor",
  "move.class.INCOMPATIBLE": "Oraya gidemez",
  "move.planKind.MOVE": "Taşımalar",
  "move.planKind.RENAME": "Yeniden adlandırmalar",
  "move.planKind.MERGE": "Birleştirmeler",
  "move.planKind.DEDUP": "Özdeş dosyalarla birleşebilir",
  "move.planKind.CATALOG_CHANGE": "Katalog değişiklikleri",
  "move.planKind.ROLE_CHANGE": "Rol değişiklikleri",
  "move.planKind.NO_OP": "İşlem gerektirmeyenler",
  "move.planKind.BLOCKED": "Engellendi",
  "move.planKind.UNMANAGED_CONTENT": "Yönetilmeyen içerik",
  "move.planKind.WARNING": "Uyarılar",
  "move.operationState.QUEUED": "Kuyrukta",
  "move.operationState.PREPARING": "Hazırlanıyor",
  "move.operationState.MOVING": "Taşınıyor",
  "move.operationState.VERIFYING": "Doğrulanıyor",
  "move.transferDismiss": "Kapat",
  "move.operationState.RECONCILING": "Sonlandırılıyor",
  "move.operationState.CLEANING_UP": "Sonlandırılıyor",
  "move.operationState.COMPLETED": "Tamamlandı",
  "move.operationState.COMPLETED_WITH_WARNINGS": "Uyarılarla tamamlandı",
  "move.operationState.CANCELED": "İptal edildi",
  "move.operationState.FAILED": "Başarısız",
  "move.checkpointState.PENDING": "Bekliyor",
  "move.checkpointState.MOVING": "Taşınıyor",
  "move.checkpointState.VERIFYING": "Doğrulanıyor",
  "move.checkpointState.RECONCILING": "Sonlandırılıyor",
  "move.checkpointState.CLEANING_UP": "Sonlandırılıyor",
  "move.checkpointState.COMPLETED": "Tamamlandı",
  "move.checkpointState.COMPLETED_WITH_WARNINGS": "Uyarılarla tamamlandı",
  "move.checkpointState.SKIPPED": "Atlandı",
  "move.checkpointState.BLOCKED": "Engellendi",
  "move.checkpointState.FAILED": "Başarısız",
  "move.operationType.TITLE_FOLDER_RECOVERY":
    "Yapım klasörü kurtarma (özgünler korunur)",
  "move.operationType.FOLDER_REASSIGNMENT": "Klasör yeniden ataması",
  "move.operationType.ROOT_MOVE": "Kök taşıma",
  "move.operationType.ROOT_CHANGE": "Kök değişikliği",
  "move.operationType.ROOT_CONSOLIDATION": "Kök birleştirme",
  "move.operationType.CROSS_LIBRARY_TRANSFER": "Kitaplıklar arası aktarım",
  "move.toastPreparing": "Hazırlanıyor…",
  "move.toastTitlesProgress": "{{current}} / {{total}} yapım",
  "move.toastDoneSubtitle": "Taşıma tamamlandı · {{count}} yapım",
  "move.toastWarningsSubtitle": "Uyarılarla tamamlandı · {{count}} yapım",
  "move.toastWarningsChip": "Bazı yapımlara Etkinlik'te bakmak gerekiyor.",
  "move.toastFailedSubtitle": "Taşıma başarısız oldu",
  "move.toastCanceledSubtitle": "Taşıma iptal edildi",
  "move.startedHeading": "Taşıma başladı. Etkinlik'ten takip edin.",
  "move.viewInActivity": "Etkinlik'te görüntüle",
  "rootChange.rowAction": "Kökü değiştir",
  "rootChange.unavailableWhileUnsaved":
    "Önce bekleyen kök düzenlemelerini kaydedin veya atın.",
  "rootChange.dialogTitle": "Kökü değiştir",
  "rootChange.dialogDescription":
    "Şu konumdaki her şey taşınır: {path}. Kök genelindeki bir işlem hiçbir yapımı geride bırakamaz.",
  "rootChange.destinationHeading": "Bu kökün gideceği yer",
  "rootChange.destinationNewPath": "Yeni bir yol",
  "rootChange.destinationNewPathHelp":
    "Kök kimliğini ve yapım atamalarını korur; yalnızca yolu değişir.",
  "rootChange.destinationExistingRoot": "Bu kitaplığın başka bir kökü",
  "rootChange.destinationExistingRootHelp":
    "Bu kök seçtiğiniz köke katılır ve yapılandırması emekliye ayrılır.",
  "rootChange.destinationNoOtherRoots":
    "Bu kitaplığın katılınabilecek başka kökü yok.",
  "rootChange.destinationPathPlaceholder": "/mnt/new-disk/movies",
  "rootChange.planChanged":
    "Plan siz önizledikten sonra değişti. Onaylamadan önce yeniden önizleyin.",
  "rootChange.previewFailed": "Bu kök değişikliği önizlenemedi.",
  "rootChange.previewing": "Kökün tamamı okunuyor.",
  "rootChange.preview": "Önizle",
  "rootChange.confirm": "Başlat",
  "rootChange.startFailed": "Bu kök değişikliği başlatılamadı.",
  "rootChange.startedHeading":
    "Kök değişikliği başladı. Etkinlik'ten takip edin.",
  "rootChange.viewInActivity": "Etkinlik'te görüntüle",
  "rootChange.identityKeepsRoot":
    "Bu kök kimliğini ve yapım atamalarının tümünü ({titles}) korur.",
  "rootChange.identityKeepsDefault":
    "Bu kitaplığın varsayılan kökü olarak kalır.",
  "rootChange.identityLosesDefault":
    "Artık bu kitaplığın varsayılan kökü değildir.",
  "rootChange.consolidationStatement":
    "Bu kökteki {titles} yapımın tümü seçtiğiniz köke taşınır.",
  "rootChange.consolidationRetiresConfiguration":
    "Her şey yerine ulaştığında ve tüm geri dönüşüm bittiğinde kaynak kökün yapılandırması emekliye ayrılır.",
  "rootChange.defaultTransfers":
    "Hedef kök bu kitaplığın varsayılanı olur, bu yüzden yeni içerik oraya gelir.",
  "rootChange.defaultStays": "Bu kitaplığın varsayılan kökü değişmez.",
  "rootChange.accountingHeading": "Bu kökteki her yapım",
  "rootChange.accountingAssigned": "Atanmış",
  "rootChange.accountingRelocating": "Taşınıyor",
  "rootChange.accountingCatalogOnly": "Yalnızca katalog",
  "rootChange.accountingBlocked": "Engellendi",
  "rootChange.accountingDoesNotClose":
    "Sayılar toplamı tutmuyor. Bu planı onaylamayın.",
  "rootChange.blockedTitlesHeading": "{count} yapım bu işleme giremiyor.",
  "rootChange.blockedTitlesNoExclude":
    "Başlamadan önce bunları onarın. Kök genelindeki bir işlem hiçbir yapımı geride bırakamaz.",
  "rootChange.groupsHeading": "Bu birleştirmenin yaptıkları",
  "rootChange.group.movingIntoUnusedFolders": "Boş klasörlere",
  "rootChange.group.mergingWithDestinationTitles": "Birleştiriliyor",
  "rootChange.group.folderNameCollisions": "Klasör adı alınmış",
  "rootChange.group.mediaCollisions": "Medya adı alınmış",
  "rootChange.group.dedupEligibleFiles": "Özdeş olabilir",
  "rootChange.group.companionCollisions": "Eşlik eden dosya adı alınmış",
  "rootChange.group.untrackedSourceEntries": "Kaynakta izlenmeyen",
  "rootChange.renamedFoldersHeading": "Adı değişen klasörler",
  "rootChange.renamedFoldersSampled":
    "Burada yalnızca ilk klasörler listelenir.",
  "rootChange.contentHeading": "Bu kökte olanlar",
  "rootChange.contentManaged": "İzlenen medya",
  "rootChange.contentCompanions": "Eşlik eden dosyalar",
  "rootChange.contentUnknown": "Açıklanamayan",
  "rootChange.contentSampled": "Burada yalnızca ilk girdiler listelenir.",
  "rootChange.unknownContentHelp":
    "Hiçbir şeyin izlemediği içerik: {bytes}. Asla taşınmaz, asla silinmez ve eski konumun yerinde kalmasını sağlar.",
  "rootChange.retirementHeading": "Sonrasında eski konum",
  "rootChange.retirementEmptyDirectoriesOnly":
    "Yalnızca boş dizinler kaldırılır: {count} tane.",
  "rootChange.retirementVerificationFirst":
    "Kaynaktaki hiçbir şey, hedef kopyası doğrulanmadan kaldırılmaz.",
  "rootChange.retirementRetainedHeading":
    "İçerikleriyle birlikte yerinde bırakılanlar:",
  "rootChange.retirementBlockedHeading":
    "Eski konum, bunlar çözülene kadar kalır:",
  "rootChange.retirementPermitted":
    "Eski konumun emekliye ayrılmasını engelleyen bir şey yok.",
  "rootChange.verificationStatement":
    "{files} dosya ({bytes}), herhangi bir kaynak geri dönüşüme gönderilmeden önce hedefte tam olarak doğrulanır.",
  "rootChange.insufficientSpace":
    "Hedefte bunun gerektirdiği alan yok: {required}.",
  "rootChange.typedConfirmationPrompt": "Onaylamak için ifadeyi yazın",
  "rootChange.reason.root_identity_retained":
    "Kök kimliğini korur; yalnızca yolu değişir.",
  "rootChange.reason.catalog_only_root_change":
    "İzlenen dosya yok, bu yüzden bu bir katalog yeniden atamasıdır.",
  "rootChange.reason.title_blocked_for_root_change":
    "Bu yapım henüz kök değişikliğine giremez.",
  "rootChange.reason.unknown_root_content":
    "Kökte hiçbir yapımın açıklamadığı içerik.",
  "rootChange.reason.source_retirement_blocked":
    "Eski konum henüz emekliye ayrılamaz.",
  "rootChange.reason.file_outside_title_folder":
    "Yapımının klasörü dışında duran izlenen bir dosya.",
  "rootChange.reason.hardlinked_source":
    "Kaynak dosyanın taşımayı izlemeyen başka sabit bağlantıları var.",
  "rootChange.reason.roots_consolidated":
    "Bu kökteki her yapım hedef köke taşınır.",
  "rootChange.reason.default_root_transferred":
    "Hedef kök bu kitaplığın varsayılanı olur.",
  "rootChange.reason.moves_into_unused_folder":
    "Hiçbir şeyin kullanmadığı bir klasöre taşınır.",
  "rootChange.reason.merges_with_destination_title":
    "Kimliğini paylaştığı bir hedef yapımla birleşir.",
  "rootChange.reason.folder_name_uniqued":
    "Klasör adı hedefte alınmış, bu yüzden bu klasör yeniden adlandırılır.",
  "rootChange.reason.catalog_only_consolidation":
    "İzlenen dosya yok, bu yüzden bu bir katalog yeniden atamasıdır.",
  "rootChange.reason.destination_folder_exists": "Hedef klasör zaten var.",
  "rootChange.retirementBlocker.blocked_titles":
    "Bazı yapımlar işleme giremiyor.",
  "rootChange.retirementBlocker.unexplained_source_content":
    "Kaynakta hiçbir şeyin açıklamadığı içerik.",
  "rootChange.refusal.root_change_path_not_absolute": "Mutlak bir yol verin.",
  "rootChange.refusal.root_change_paths_overlap":
    "Yeni yol eskisinin içinde veya tersi.",
  "rootChange.refusal.root_change_source_root_is_symlink":
    "Bu kök bir sembolik bağlantı. Önce onu gerçek dizine yönlendirin.",
  "rootChange.refusal.root_change_source_root_unavailable":
    "Bu kök şu anda okunamıyor, bu yüzden içeriği planlanamaz.",
  "rootChange.refusal.root_change_destination_not_empty":
    "Yeni yolda zaten içerik var. Boş veya yeni bir dizin seçin.",
  "rootChange.refusal.root_change_destination_parent_missing":
    "Yeni yolun üst dizini yok.",
  "rootChange.refusal.root_change_destination_is_configured_root":
    "Bu yol zaten başka bir kitaplığın kökü olarak yapılandırılmış.",
  "rootChange.refusal.root_change_destination_conflicts_with_recycle_bin":
    "Bu yol özel geri dönüşüm kutusuyla çakışıyor: geri dönüşüm kutusunu içermemeli ve onun içinde de olmamalıdır.",
  "rootChange.refusal.root_change_mode_not_supported":
    'Kök değişikliği her zaman dosyaları taşır; "dosyalar zaten orada" seçeneği burada sunulmaz.',
  "rootChange.refusal.root_consolidation_path_not_absolute":
    "Mutlak bir yol verin.",
  "rootChange.refusal.root_consolidation_same_root":
    "Bir kök kendisine katılamaz.",
  "rootChange.refusal.root_consolidation_paths_overlap":
    "Bu köklerden biri diğerinin içinde.",
  "rootChange.refusal.root_consolidation_source_root_is_symlink":
    "Bu kök bir sembolik bağlantı. Önce onu gerçek dizine yönlendirin.",
  "rootChange.refusal.root_consolidation_source_root_unavailable":
    "Bu kök şu anda okunamıyor, bu yüzden içeriği planlanamaz.",
  "rootChange.refusal.root_consolidation_destination_root_unavailable":
    "Hedef kök şu anda okunamıyor, bu yüzden zaten barındırdıklarına göre plan yapılamaz.",
  "rootChange.refusal.root_consolidation_mode_not_supported":
    'Birleştirme her zaman dosyaları taşır; "dosyalar zaten orada" seçeneği burada sunulmaz.',
  "indexerSearch.queryPlaceholder":
    "Bir sürüm için tüm indeksleyicilerde arayın…",
  "indexerSearch.scope.indexers": "İndeksleyiciler",
  "indexerSearch.scope.indexersAll": "Tümü ({{count}})",
  "indexerSearch.scope.indexersSome": "{{count}} seçili",
  "indexerSearch.scope.indexersAllOption": "Tüm indeksleyiciler",
  "indexerSearch.scope.categories": "Kategoriler",
  "indexerSearch.advanced": "Gelişmiş",
  "indexerSearch.advanced.minSize": "En küçük boyut",
  "indexerSearch.advanced.maxSize": "En büyük boyut",
  "indexerSearch.advanced.minSeeders": "En az gönderen",
  "indexerSearch.advanced.maxAge": "En fazla yaş",
  "indexerSearch.advanced.limit": "Kaynak sayfa boyutu",
  "indexerSearch.page.next": "Sonraki sayfa",
  "indexerSearch.page.localSort":
    "Sıralama ve filtreler bu sayfaya uygulanır. Her yeni sayfa sunucunun en yeni önce sırasını izler.",
  "indexerSearch.page.pending":
    "Bazı indeksleyiciler hâlâ arıyor. Daha fazla sonuç için devam edin.",
  "indexerSearch.error.capacity":
    "Arama önbelleği dolu. Diğer aramalar bittikten sonra yeni bir arama başlatın.",
  "indexerSearch.error.cursor":
    "Bir indeksleyici sayfa imlecini tekrarladı ve bu aramaya devam edemiyor.",
  "indexerSearch.error.offset":
    "Bu arama devamı geçersiz. Aramayı yeniden başlatın.",
  "indexerSearch.error.cancelled": "Bu arama iptal edildi.",
  "indexerSearch.error.expired":
    "Bu sayfanın süresi doldu. Aramayı yeniden başlatın.",
  "indexerSearch.error.limited":
    "Seçili tüm indeksleyiciler bekleme süresinde. Daha sonra yeniden deneyin.",
  "indexerSearch.error.unavailable":
    "Seçili hiçbir indeksleyici bu aramayı yanıtlayamadı.",
  "indexerSearch.unit.gib": "GiB",
  "indexerSearch.unit.days": "gün",
  "indexerSearch.unit.perIndexer": "indeksleyici başına",
  "indexerSearch.saveSearch": "Kayıtlı",
  "indexerSearch.saveCurrentSearch": "Geçerli aramayı kaydet",
  "indexerSearch.savedSearchesEmpty": "Henüz kayıtlı arama yok.",
  "indexerSearch.health.releases": "{{count}} sürüm",
  "indexerSearch.health.indexers": "{{answered}}/{{total}} indeksleyici",
  "indexerSearch.health.elapsed": "{{seconds}} sn",
  "indexerSearch.health.stillSearching": "{{count}} / {{total}} hâlâ arıyor",
  "indexerSearch.health.failed": "başarısız",
  "indexerSearch.health.coolingDown": "bekleme süresinde",
  "indexerSearch.health.partial": "{{count}} · kısmi",
  "indexerSearch.health.skipped": "atlandı",
  "indexerSearch.health.retryFailed": "Başarısızları yeniden dene",
  "indexerSearch.skipReason.indexerDisabled": "İndeksleyici devre dışı",
  "indexerSearch.skipReason.temporarilyDisabled": "Geçici olarak devre dışı",
  "indexerSearch.skipReason.temporarilyDisabledUntil":
    "Geçici olarak devre dışı, bitiş: {{time}}",
  "indexerSearch.skipReason.backedOff": "Son hatalardan sonra geri çekilmede",
  "indexerSearch.skipReason.backedOffUntil": "Geri çekilmede, bitiş: {{time}}",
  "indexerSearch.skipReason.noTextSearch": "Metin aramayı desteklemiyor",
  "indexerSearch.skipReason.queryBudget": "Sorgu bütçesini aştı",
  "indexerSearch.skipReason.queryBudgetUntil":
    "Sorgu bütçesini aştı, bitiş: {{time}}",
  "indexerSearch.skipReason.queryBudgetRetryAfter":
    "Sorgu bütçesini aştı; {{seconds}} sn sonra yeniden sorulabilir",
  "indexerSearch.queryBudget.partlySearched":
    "Kısmen arandı: sorgu bütçesi kalan istekleri durdurdu. Gönderdiği isteklerin sonuçları korunur.",
  "indexerSearch.caps.fresh": "Önbellekteki anlık görüntüden yetenekler",
  "indexerSearch.caps.managed": "Yönetilen indeksleyiciden yetenekler",
  "indexerSearch.caps.refreshed": "Yetenekler yenilendi",
  "indexerSearch.caps.stale": "Önceki yetenekler kullanılıyor",
  "indexerSearch.caps.permissive":
    "Yetenekler bilinmiyor; istenen arama deneniyor",
  "indexerSearch.caps.provider": "Sağlayıcının bildirdiği yetenekler",
  "indexerSearch.caps.unknown": "Yetenek kaynağı kullanılamıyor",
  "indexerSearch.caps.refreshFailed": "Yetenek yenileme başarısız oldu",
  "indexerSearch.caps.refreshDeferred": "Yetenek yenileme ertelendi",
  "indexerSearch.caps.refreshUnavailable": "Yetenek yenileme kullanılamıyor",
  "indexerSearch.caps.retryAfter":
    "Sağlayıcının yeniden deneme gecikmesi: {{seconds}} saniye",
  "indexerSearch.refine.title": "Daralt",
  "indexerSearch.refine.reset": "Sıfırla",
  "indexerSearch.facet.protocol": "Protokol",
  "indexerSearch.facet.resolution": "Çözünürlük",
  "indexerSearch.facet.source": "Kaynak",
  "indexerSearch.facet.videoCodec": "Video kodeki",
  "indexerSearch.facet.audioCodec": "Ses kodeki",
  "indexerSearch.facet.audioChannels": "Ses kanalları",
  "indexerSearch.facet.audio": "Ses ve HDR",
  "indexerSearch.facet.flags": "İşaretler",
  "indexerSearch.facet.indexer": "İndeksleyici",
  "indexerSearch.facet.size": "Boyut",
  "indexerSearch.facet.usenet": "Usenet",
  "indexerSearch.facet.torrent": "Torrent",
  "indexerSearch.facet.atmos": "Atmos",
  "indexerSearch.facet.dolbyVision": "Dolby Vision",
  "indexerSearch.facet.hdr": "HDR",
  "indexerSearch.facet.freeleech": "Freeleech",
  "indexerSearch.facet.uploadFactor": "{{factor}}× gönderim",
  "indexerSearch.facet.proper": "Proper",
  "indexerSearch.sizeRange": "{{min}} – {{max}} GiB",
  "indexerSearch.results.matched": "{{count}} gösteriliyor",
  "indexerSearch.sort.label": "Sırala",
  "indexerSearch.column.release": "Sürüm",
  "indexerSearch.column.indexer": "İndeksleyici",
  "indexerSearch.column.size": "Boyut",
  "indexerSearch.column.age": "Yaş",
  "indexerSearch.column.peers": "Eşler / Almalar",
  "indexerSearch.row.select": "Sürümü seç",
  "indexerSearch.row.grab": "Al",
  "indexerSearch.row.download": "Dosyayı indir",
  "indexerSearch.download.unavailable":
    "Bu sürüm bir magnet bağlantısı ve indirilecek dosyası yok",
  "indexerSearch.row.expand": "Ayrıntıları göster",
  "indexerSearch.row.collapse": "Ayrıntıları gizle",
  "indexerSearch.row.grabs": "{{count}} alma",
  "indexerSearch.row.swarm":
    "{{seeders}} gönderen · {{leechers}} çeken · {{peers}} eş",
  "indexerSearch.protocol.nzb": "NZB",
  "indexerSearch.protocol.torrent": "Torrent",
  "indexerSearch.protocol.http": "HTTP",
  "indexerSearch.detail.title": "Sürüm ayrıntısı",
  "indexerSearch.detail.publishDate": "Yayınlanma",
  "indexerSearch.detail.releaseGroup": "Sürüm grubu",
  "indexerSearch.detail.openOnIndexer": "İndeksleyicide aç",
  "indexerSearch.detail.notAvailable": "Bildirilmedi",
  "indexerSearch.detail.leechers": "Çekenler",
  "indexerSearch.detail.volumeFactors": "İndirme / gönderim katsayısı",
  "indexerSearch.detail.minimumSeedRatio": "En düşük gönderim oranı",
  "indexerSearch.detail.minimumSeedTime": "En kısa gönderim süresi",
  "indexerSearch.age.hours": "{{count}} sa",
  "indexerSearch.age.days": "{{count}} g",
  "indexerSearch.age.months": "{{count}} ay",
  "indexerSearch.age.years": "{{count}} yıl",
  "indexerSearch.footer.selected": "{{count}} seçili",
  "indexerSearch.footer.grabSelected": "Seçilenleri al",
  "indexerSearch.footer.downloadSelected": "İndir: {{count}}",
  "indexerSearch.empty.prompt":
    "Bir sorgu girin ve indeksleyicilerinizde arayın.",
  "indexerSearch.empty.searching": "İndeksleyicilerde aranıyor…",
  "indexerSearch.empty.noResults": "Eşleşen sürüm yok.",
  "grabDialog.title.one": "Sürümü al",
  "grabDialog.title.many": "{{count}} sürümü al",
  "grabDialog.summary.mix": "KARMA",
  "grabDialog.summary.mixed": "{{count}} seçili sürüm",
  "grabDialog.assign.label": "Yapıma ata",
  "grabDialog.assign.placeholder": "Kitaplık yapımlarınızda arayın…",
  "grabDialog.assign.count": "{{shown}} / {{total}} yapım",
  "grabDialog.assign.loading": "Yapımlar aranıyor…",
  "grabDialog.assign.empty": "Eşleşen kitaplık yapımı yok.",
  "grabDialog.gap.missing": "{{count}} eksik",
  "grabDialog.gap.complete": "Tamamlandı",
  "grabDialog.gap.wanted": "Aranan",
  "grabDialog.season": "Sezon",
  "grabDialog.episode": "Bölüm",
  "grabDialog.episodic.help":
    "İkisini de boş bırakırsanız Scryer sezonu ve bölümü sürüm adından okur.",
  "grabDialog.episodic.incomplete":
    "Hem sezon hem bölüm girin veya ikisini de boş bırakın.",
  "grabDialog.assign.suggested": "Önerilen yapımlar",
  "grabDialog.routing.loading": "İndirme istemcileri belirleniyor…",
  "grabDialog.routing.single": "1 sürüm",
  "grabDialog.routing.group": "{{count}} sürüm",
  "grabDialog.category": "Kategori",
  "grabDialog.category.default": "İstemci varsayılanı",
  "grabDialog.footer.partial": "{{count}} gönderildi",
  "grabDialog.cta.grab": "Al",
  "grabDialog.client": "İndirme istemcisi",
  "grabDialog.client.placeholder": "Bir indirme istemcisi seçin",
  "grabDialog.client.none": "Etkin indirme istemcisi yok.",
  "grabDialog.option.replace": "Mevcut dosyayı bu sürümle değiştir",
  "grabDialog.option.acknowledge":
    "Bu sürümün şu kodlarla reddedildiğini anlıyorum: {{codes}}",
  "grabDialog.conflict": "Şunun için zaten süren bir indirme var: {{name}}.",
  "grabDialog.status.unlinked": "Gönderildi: {{name}} → {{client}}",
  "grabDialog.status.failed": "{{name}}: {{reason}}",
  "grabDialog.error.expired":
    "Bu sürüm artık canlı bir aramada değil. Aramayı yeniden çalıştırın.",
  "grabDialog.error.additionalScope":
    "Birden fazla bölümü kapsadığı için ek dosya olarak kuyruğa alınamaz: {{name}}. Yalnızca bir film veya tek bir bölüm alınabilir.",
  "settings.titleTags": "Etiketler",
  "settings.titleTagsExisting": "Tanımlı etiketler",
  "settings.titleTagsHelp":
    "Bir yapıma uygulanabilecek etiketler yalnızca burada tanımlananlardır. Birini yeniden adlandırmak onu taşıyan her yapımı ve gecikme profilini yeniden yazar; birini silmek onu her yapımdan kaldırır.",
  "settings.titleTagsNone": "Henüz tanımlı etiket yok.",
  "settings.titleTagsLoadError": "Etiketler yüklenemedi.",
  "settings.titleTagLabelLabel": "Etiket adı",
  "settings.titleTagLabelPlaceholder": "keep",
  "settings.titleTagLabelHelp":
    "Küçük harfle ve fazla boşluklar kaldırılarak saklanır. En fazla 64 karakter.",
  "settings.titleTagDescriptionLabel": "Açıklama",
  "settings.titleTagDescriptionPlaceholder": "Bu etiketin amacı (isteğe bağlı)",
  "settings.titleTagTitleCount": "Yapımlar",
  "settings.titleTagCreate": "Etiket tanımla",
  "settings.titleTagCreateNew": "Yeni bir etiket tanımla",
  "settings.titleTagEdit": "Etiketi düzenle",
  "settings.titleTagSaved": "Etiket kaydedildi.",
  "settings.titleTagSaveError": "Etiket kaydedilemedi.",
  "settings.titleTagDeleteError": "Etiket silinemedi.",
  "settings.titleTagDeleted": "{{count}} yapımdan silindi: {{label}}.",
  "settings.titleTagDeleteConfirmTitle": "Etiketi sil",
  "settings.titleTagDeleteConfirm":
    "“{{label}}” etiketi {{count}} yapımda var. Silmek onu bunların her birinden ve ona göre filtreleyen gecikme profillerinden kaldırır. Onu adlandıran kurallar eşleşmeyi bırakır.",
  "settings.titleTagLabelRequired": "Etiket için bir ad girin.",
  "settings.titleTagLabelReserved":
    "Etiket adları scryer: ile başlayamaz; bu önek Scryer'ın kendi yazdığı ayarlar için ayrılmıştır.",
  "settings.titleTagLabelTooLong": "Etiket adı en fazla 64 karakter olabilir.",
  "settings.titleTagLabelInvalid": "Etiket adı denetim karakterleri içeremez.",
  "settings.titleTagRenameSummary":
    "Yeni ad: {{label}}. {{titles}} yapım, {{seriesMovies}} dizi filmi ve {{delayProfiles}} gecikme profili yeniden yazıldı.",
  "settings.titleTagRenameWarning":
    "Kural kaynakları asla yeniden yazılmaz, bu yüzden {{count}} kural başvurusu hâlâ eski “{{label}}” adını kullanıyor ve eşleşmeyi bırakacak: {{references}}.",
  "settings.titleTagReferenceLifecycleRuleSets":
    "{{count}} yaşam döngüsü kural kümesi",
  "settings.titleTagReferenceReleaseRuleSets": "{{count}} sürüm kural kümesi",
  "settings.titleTagReferenceManagedTagFilters":
    "{{count}} yönetilen etiket filtresi",
  "settings.titleTagReferenceRequestRuleSets": "{{count}} istek kural kümesi",
  "title.tagsLabel": "Etiketler",
  "title.tagsNone": "Etiket yok",
  "title.tagsAdd": "Etiket ekle…",
  "title.tagsRemove": "Kaldır: {{label}}",
  "title.tagsEmptyRegistry":
    "Henüz tanımlı etiket yok. Bir yönetici bunları Ayarlar > Etiketler bölümünde tanımlar.",
  "title.bulkAddTags": "Etiket ekle",
  "title.bulkAddedQualityProfiles": "Eklenen kalite profilleri",
  "title.bulkQualityProfileSkipped":
    "{{count}} yapım değiştirilmedi: {{reason}}",
  "title.bulkQualityProfileSkippedOther": "Değişiklik bunlara uygulanmıyor.",
  "title.bulkRemoveTags": "Etiketleri kaldır",
  "title.catalogFilters.themes": "Temalar",
  "title.catalogFilters.selectThemes": "Tema seçin...",
  "title.catalogFilters.userTags": "Etiketler",
  "title.catalogFilters.selectUserTags": "Etiket seçin...",
  "title.catalogFilters.incompleteFiles": "Eksik veya kısmi",
  "title.catalogFilters.onDiskFiles": "Tamam veya ilgi gerekiyor",
  "title.catalogFilters.presenceMissing": "Eksik",
  "title.catalogFilters.presenceMissingHint": "Diskte hiçbir şey yok.",
  "title.catalogFilters.presencePartial": "Kısmi",
  "title.catalogFilters.presencePartialHint":
    "Diskte bazı dosyalar var ve yayınlanmış ama dosyası olmayan bazı takip edilen bölümler var. Filmler tek dosya tutar, bu yüzden hiçbir zaman kısmi değildir.",
  "title.catalogFilters.presenceComplete": "Tamam",
  "title.catalogFilters.presenceCompleteHint":
    "Takip edilen her şey diskte: yayınlanmış her takip edilen bölümün dosyası var veya filmin kendi dosyası mevcut.",
  "title.catalogFilters.needsAttention": "İlgi gerekiyor",
  "title.catalogFilters.needsAttentionHint":
    "Taraması başarısız olmuş veya incelenmesi gereken bir dosya barındırıyor; kullanılabilir olmadan önce bir şeye bakılması gerekiyor.",
  "settings.titleTagSeriesMovieCount": "Dizi filmleri",
  "settings.lifecycleActionAddTags": "Etiket ekle",
  "settings.lifecycleActionRemoveTags": "Etiketleri kaldır",
  "settings.lifecycleTemplateTaggedForRemovalTitle":
    "Kaldırma için etiketlenmiş",
  "settings.lifecycleTemplateTaggedForRemovalDescription":
    'Dikkat: bu şablon yapımı ve dosyalarını siler. Bir haftalık ek süreden sonra "remove" etiketini taşıyan her şeyle eşleşir; yani bir yapımı elle etiketlemek tek tetikleyicidir ve hafta içinde etiketi kaldırmak silmeyi iptal eder. Önce Ayarlar > Etiketler bölümünde "remove" etiketini tanımlayın.',
  "settings.lifecycleTemplateFlagForReviewTitle": "İnceleme için işaretle",
  "settings.lifecycleTemplateFlagForReviewDescription":
    "Bir yıldan uzun süre önce içe aktarılan her şeye needs-review etiketini ekler; böylece bir kişi ne yapılacağına karar verebilir. Hiçbir şey silinmez.",
  "mediaFile.allInfo": "Bilgi",
  "mediaFile.noAnalysis": "Bu dosya için henüz yerel analiz kaydedilmedi.",
  "mediaInfo.sectionFile": "Dosya",
  "mediaInfo.sectionVideo": "Video",
  "mediaInfo.sectionAudio": "Ses parçaları",
  "mediaInfo.sectionSubtitles": "Altyazı parçaları",
  "mediaInfo.sectionCaptions": "Kapalı altyazı hizmetleri",
  "mediaInfo.sectionRelease": "Sürüm",
  "mediaInfo.sectionChapters": "Bölümler",
  "mediaInfo.sectionAttachments": "Ekler",
  "mediaInfo.path": "Yol",
  "mediaInfo.size": "Boyut",
  "mediaInfo.container": "Kapsayıcı",
  "mediaInfo.duration": "Süre",
  "mediaInfo.chapterCount": "Bölümler",
  "mediaInfo.scanStatus": "Tarama durumu",
  "mediaInfo.role": "Rol",
  "mediaInfo.added": "Eklenme",
  "mediaInfo.originalPath": "Özgün yol",
  "mediaInfo.releaseHash": "Sürüm sağlaması",
  "mediaInfo.resolution": "Çözünürlük",
  "mediaInfo.videoCodec": "Kodek",
  "mediaInfo.profile": "Profil",
  "mediaInfo.bitDepth": "Bit derinliği",
  "mediaInfo.hdr": "HDR",
  "mediaInfo.threeD": "3D",
  "mediaInfo.frameRate": "Kare hızı",
  "mediaInfo.videoBitrate": "Video bit hızı",
  "mediaInfo.pixelFormat": "Piksel biçimi",
  "mediaInfo.fieldOrder": "Alan sırası",
  "mediaInfo.aspectRatio": "En boy oranı",
  "mediaInfo.rotation": "Döndürme",
  "mediaInfo.color": "Renk primerleri / aktarım / matris",
  "mediaInfo.contentLight": "İçerik ışığı MaxCLL / MaxFALL",
  "mediaInfo.masteringDisplay": "Mastering ekran parlaklığı",
  "mediaInfo.dolbyVision": "Dolby Vision profili",
  "mediaInfo.sceneName": "Sahne adı",
  "mediaInfo.releaseGroup": "Sürüm grubu",
  "mediaInfo.sourceType": "Kaynak",
  "mediaInfo.parsedResolution": "Ayrıştırılan çözünürlük",
  "mediaInfo.parsedVideoCodec": "Ayrıştırılan video kodeki",
  "mediaInfo.parsedAudioCodec": "Ayrıştırılan ses kodeki",
  "mediaInfo.edition": "Baskı",
  "mediaInfo.indexer": "İndeksleyici",
  "mediaInfo.grabbedTitle": "Alınan sürüm",
  "mediaInfo.grabbedAt": "Alınma zamanı",
  "mediaInfo.acquisitionScore": "Edinim puanı",
  "mediaInfo.sectionReleaseListing": "Sürüm kaydı",
  "mediaInfo.listingPublishedAt": "Yayınlanma",
  "mediaInfo.listingAgeAtGrab": "Alındığındaki yaşı",
  "mediaInfo.listingAgeDay": "{{count}} gün",
  "mediaInfo.listingAgeDays": "{{count}} gün",
  "mediaInfo.listingThumbsUp": "Olumlu oy",
  "mediaInfo.listingThumbsDown": "Olumsuz oy",
  "mediaInfo.listingPasswordProtected": "Parola korumalı",
  "mediaInfo.listingIndexerLanguages": "İndeksleyici dilleri",
  "mediaInfo.listingCapturedAt": "Kaydedilme zamanı",
  "mediaInfo.colIndex": "#",
  "mediaInfo.colLanguage": "Dil",
  "mediaInfo.colCodec": "Kodek",
  "mediaInfo.colProfile": "Profil",
  "mediaInfo.colChannels": "Kanallar",
  "mediaInfo.colBitrate": "Bit hızı",
  "mediaInfo.colSampleRate": "Örnekleme hızı",
  "mediaInfo.colSampleDepth": "Örnek derinliği",
  "mediaInfo.colRoles": "Roller",
  "mediaInfo.colName": "Ad",
  "mediaInfo.inferredLanguageFootnote":
    "Parçanın dil alanı olmadığı için parça adından çıkarıldı.",
  "mediaInfo.colForced": "Zorunlu",
  "mediaInfo.colDefault": "Varsayılan",
  "mediaInfo.colStart": "Başlangıç",
  "mediaInfo.colEnd": "Bitiş",
  "mediaInfo.colTitle": "Başlık",
  "mediaInfo.colType": "Tür",
  "mediaInfo.colSize": "Boyut",
  "mediaInfo.roleDefault": "Varsayılan",
  "mediaInfo.roleForced": "Zorunlu",
  "mediaInfo.roleOriginal": "Özgün",
  "nav.lists": "Listeler",
  "lists.commandDescription":
    "Ortak listeleri ve sıralamaları takip edin ve yapımlarını otomatik olarak ekleyin.",
  "lists.tab.public": "Ortak listeler",
  "lists.tab.exclusions": "Hariç tutulanlar",
  "lists.exclusions.commandDescription":
    "Hiçbir listenin ekleyemeyeceği yapımlar.",
  "lists.action.retry": "Yeniden dene",
  "lists.action.syncAll": "Tümünü eşitle",
  "lists.action.syncNow": "Şimdi eşitle",
  "lists.action.unfollow": "Takibi bırak",
  "lists.url.label": "URL ile bir listeyi takip et",
  "lists.url.placeholder": "Bir liste veya sıralama URL'si yapıştırın",
  "lists.url.submit": "Listeyi denetle",
  "lists.url.help":
    "Desteklenen bir sağlayıcıdan bir listenin adresini yapıştırın.",
  "lists.url.recognized": "{{provider}} · {{list}}",
  "lists.url.unrecognized":
    "Bu adres Scryer'ın takip edebileceği bir liste değil. Desteklenen listeler için aşağıdaki sağlayıcı kataloğuna bakın.",
  "lists.followed.heading": "Takip edilen listeler",
  "lists.followed.empty": "Henüz takip edilen ortak liste yok.",
  "lists.followed.emptyManager":
    "Henüz ortak liste yok. Yukarıya bir liste URL'si yapıştırın veya aşağıdaki katalogdan birini seçin.",
  "lists.table.list": "Liste",
  "lists.table.coverage": "Kapsam",
  "lists.table.mode": "Mod",
  "lists.table.lastSync": "Son eşitleme",
  "lists.table.neverSynced": "Henüz eşitlenmedi",
  "lists.catalog.heading": "Listelere göz at",
  "lists.catalog.providers": "Liste sağlayıcıları",
  "lists.catalog.empty": "Kurulu liste sağlayıcısı yok.",
  "lists.catalog.follow": "Takip et",
  "lists.catalog.followed": "Takip ediliyor",
  "lists.catalog.every": "Eşitleme aralığı: {{interval}}",
  "lists.catalog.auth.memberAccount": "Üye hesabı",
  "lists.catalog.auth.serverKey": "Sunucu API anahtarı",
  "lists.interval.minutes": "{{count}} dk",
  "lists.interval.hours": "{{count}} sa",
  "lists.interval.days": "{{count}} g",
  "lists.kind.movie": "Filmler",
  "lists.kind.series": "Diziler",
  "lists.kind.anime": "Anime",
  "lists.mode.add": "Ekle",
  "lists.mode.hold": "Onay için beklet",
  "lists.mode.request": "İste",
  "lists.mode.discover": "Yalnızca Keşfet'te göster",
  "lists.modeHelp.add":
    "Yeni yapımları her tür için seçilen takip ayarıyla ekler. Takip edilen yapımlar aranır; takip edilmeyenler aranmaz.",
  "lists.modeHelp.hold":
    "Biri onaylayabilsin diye her yeni yapım için bekleyen bir istek oluşturur.",
  "lists.modeHelp.request": "Yeni yapımları bir üye adına ister.",
  "lists.modeHelp.discover":
    "Listenin yapımlarını hiçbir şey eklemeden kaydeder.",
  "lists.mode.discoverUnavailable":
    "Listeler Keşfet'te göründüğünde kullanılabilir.",
  "lists.onLeave.keep": "Yapımı tut",
  "lists.onLeave.log": "Günlüğe yaz",
  "lists.onLeave.unmonitor": "Yapımın takibini bırak",
  "lists.onLeave.tag": "Yapımı etiketle",
  "lists.syncState.ok": "Eşitlendi",
  "lists.syncState.new": "Henüz eşitlenmedi",
  "lists.syncState.waiting": "Eşitleme bekleniyor",
  "lists.syncState.fail": "Eşitleme başarısız oldu",
  "lists.syncState.off": "Duraklatıldı",
  "lists.membershipState.inLibrary": "Kitaplıkta",
  "lists.membershipState.added": "Eklendi",
  "lists.membershipState.requested": "İstendi",
  "lists.membershipState.held": "Onay için bekletiliyor",
  "lists.membershipState.rejected": "Reddedildi",
  "lists.membershipState.filtered": "Filtrelendi",
  "lists.membershipState.excluded": "Hariç tutuldu",
  "lists.membershipState.unresolved": "Eşleştirilemedi",
  "lists.membershipState.blockedPermission": "İzin verilmiyor",
  "lists.membershipState.discover": "Yalnızca Keşfet",
  "lists.membershipState.pending": "Bekliyor",
  "lists.reason.mediaTypeNotIncluded":
    "Bu liste bu tür yapımları tutacak şekilde ayarlanmamış.",
  "lists.reason.noRoute": "Bu tür yapımlar için kitaplık seçilmemiş.",
  "lists.reason.duplicateTarget": "Bu listedeki başka bir girdi aynı yapım.",
  "lists.reason.specials": "Bu listeden özel bölümler tutulmaz.",
  "lists.reason.filler": "Dolgu ayarı nedeniyle dışarıda bırakıldı.",
  "lists.reason.recap": "Özet ayarı nedeniyle dışarıda bırakıldı.",
  "lists.reason.rating": "Değerlendirmesi en düşük değerin altında.",
  "lists.reason.missingRating":
    "En düşük değerle karşılaştırılacak bir değerlendirmesi yok.",
  "lists.reason.genre":
    "Bu listenin dışarıda bıraktığı bir türü veya teması var.",
  "lists.reason.missingGenre":
    "Türleri henüz bilinmiyor, bu yüzden tür filtresinden geçemez.",
  "lists.reason.adult": "Bu listenin dışarıda bıraktığı bir yetişkin yapımı.",
  "lists.reason.missingAdult":
    "Yetişkin yapımı olup olmadığı henüz bilinmiyor, bu yüzden yetişkin filtresinden geçemez.",
  "lists.reason.releaseYear": "Çıkış yılı aralığın dışında.",
  "lists.reason.missingReleaseYear": "Çıkış yılı bilinmiyor.",
  "lists.reason.format": "Biçimi bu listenin tuttuklarından biri değil.",
  "lists.reason.language": "Özgün dili bu listenin tuttuklarından biri değil.",
  "lists.reason.missingLanguage": "Özgün dili bilinmiyor.",
  "lists.reason.streamingService": "Akış hizmetlerinizden birinde var.",
  "lists.reason.unreleased": "Henüz çıkmadı.",
  "lists.reason.missingReleaseDate": "Çıkış tarihi bilinmiyor.",
  "lists.reason.directorCredit": "Bir yönetmenlik katkısı değil.",
  "lists.reason.sequelWithoutBase": "Kitaplıkta olmayan bir yapımın devamı.",
  "lists.reason.ambiguousSeriesMovie":
    "Bir dizinin birden fazla filmine karşılık gelebilir, bu yüzden eşleştirilmedi.",
  "lists.reason.notPermitted":
    "Listenin sahibinin onu ekleme veya isteme izni yok.",
  "lists.reason.refused": "Eklenmesi reddedildi.",
  "lists.reason.notFound": "Eklenirken bulunamadı.",
  "lists.reason.actionFailed": "Eklenemedi. Sonraki eşitleme yeniden dener.",
  "lists.reason.requestRejected": "Onun için yapılan istek reddedildi.",
  "lists.runOutcome.succeeded": "Başarılı",
  "lists.runOutcome.failed": "Başarısız",
  "lists.runOutcome.skipped": "Atlandı",
  "lists.counts.inLibrary": "Kitaplıkta",
  "lists.counts.added": "Eklendi",
  "lists.counts.requested": "İstendi",
  "lists.counts.held": "Bekletiliyor",
  "lists.counts.filtered": "Filtrelendi",
  "lists.counts.excluded": "Hariç tutuldu",
  "lists.counts.unresolved": "Eşleştirilemedi",
  "lists.counts.empty": "Henüz hiçbir şey eşitlenmedi",
  "lists.follow.title": "Listeyi takip et",
  "lists.follow.editTitle": "Listeyi düzenle",
  "lists.follow.submit": "Listeyi takip et",
  "lists.follow.sourceHeading": "Liste ayrıntıları",
  "lists.follow.order": "Liste sırası",
  "lists.follow.orderHint": "Yapımlar listeden bu sırayla okunur.",
  "lists.follow.orderUnset": "Varsayılan sıra",
  "lists.follow.order.rank": "Listenin kendi sıralaması",
  "lists.follow.order.added": "Eklenme tarihi",
  "lists.follow.order.released": "Çıkış tarihi",
  "lists.follow.name": "Ad",
  "lists.follow.kinds": "Dahil et",
  "lists.follow.modeHeading": "Yeni bir yapım göründüğünde",
  "lists.follow.routesHeading": "Yapımların gideceği yer",
  "lists.follow.filtersHeading": "Filtreler",
  "lists.follow.syncHeading": "Eşitleme",
  "lists.follow.maxPerSync": "Eşitleme başına en fazla yapım",
  "lists.follow.maxPerSyncPlaceholder": "Sınır yok",
  "lists.follow.onLeave": "Bir yapım listeden çıktığında",
  "lists.follow.problem.name": "Listeye bir ad verin.",
  "lists.follow.problem.kinds": "En az bir yapım türü dahil edin.",
  "lists.follow.problem.mode": "Yeni yapımlara ne olacağını seçin.",
  "lists.follow.problem.route": "Dahil edilen her tür için bir kitaplık seçin.",
  "lists.follow.problem.maxPerSync": "Sınır en az 1 olmalıdır.",
  "lists.follow.problem.params": "Gerekli liste ayrıntılarını doldurun.",
  "lists.route.heading": "{{kind}}",
  "lists.route.noLibrary":
    "Bu tür yapımlar için yönettiğiniz bir kitaplık yok.",
  "lists.filter.rating": "En düşük değerlendirme",
  "lists.filter.ratings": "Değerlendirmeler",
  "lists.filter.all": "Tümü",
  "lists.filter.any": "En az biri",
  "lists.filter.match": "Değerlendirme alt sınırlarını eşleştir",
  "lists.filter.canonical": "Hariç tutulan türler/temalar",
  "lists.filter.searchCanonical": "Türlerde ve temalarda arayın…",
  "lists.filter.vocabularyError": "Standart türler ve temalar kullanılamıyor.",
  "lists.filter.retry": "Yeniden dene",
  "lists.filter.unavailable": "Kullanılamıyor: {{label}}",
  "lists.filter.unresolved": "Düzeltilmesi gerekiyor: {{label}}",
  "lists.filter.excludeAdult": "Yetişkin yapımlarını hariç tut",
  "lists.filter.excludeAdultHelp":
    "Yetişkin olarak işaretlenen yapımları dışarıda bırakır. Ayrıntıları henüz bilinmeyen bir yapım, bilinene kadar dışarıda bırakılır.",
  "title.tagsCreateSelect": "“{{label}}” etiketini oluştur ve seç",
  "title.tagsSearch": "Bir etiket arayın veya oluşturun…",
  "lists.filter.ratingScale": "Değerlendirme kaynağı",
  "lists.filter.ratingPlaceholder": "Herhangi",
  "lists.filter.scale.tmdb": "TMDB",
  "lists.filter.scale.imdb": "IMDb",
  "lists.filter.releaseYear": "Çıkış yılı",
  "lists.filter.yearFrom": "Başlangıç",
  "lists.filter.yearTo": "Bitiş",
  "lists.filter.excludeGenres": "Atlanacak türler",
  "lists.filter.excludeGenresPlaceholder": "horror, documentary",
  "lists.filter.languages": "Özgün diller",
  "lists.filter.languagesPlaceholder": "en, ja",
  "lists.filter.releasedOnly": "Yalnızca çıkmış yapımlar",
  "lists.filter.releasedOnlyHelp":
    "Henüz çıkmamış yapımları atla. Her eşitlemede yeniden denetlenirler.",
  "lists.preview.heading": "Önizleme",
  "lists.preview.nextSyncHeading": "Sonraki eşitlemenin ekleyecekleri",
  "lists.preview.run": "Önizle",
  "lists.preview.failed": "Bu liste önizlenemedi.",
  "lists.preview.total": "Listede",
  "lists.preview.inLibrary": "Kitaplıkta",
  "lists.preview.wouldAdd": "Eklenecek",
  "lists.preview.filtered": "Filtrelendi",
  "lists.preview.excluded": "Hariç tutuldu",
  "lists.preview.unresolved": "Eşleşme yok",
  "lists.preview.unresolvedHelp":
    "{{count}} yapım henüz eşleştirilemedi. Her eşitlemede yeniden denenirler.",
  "lists.preview.wouldAddHeading": "Sonraki eşitlemenin ekleyeceği yapımlar",
  "lists.preview.nothingToAdd": "Şu anda eklenecek yeni bir şey yok.",
  "lists.detail.coverage": "Kapsam",
  "lists.detail.settings": "Ayarlar",
  "lists.plexCollection.heading": "Plex koleksiyonu",
  "lists.plexCollection.toggle": "Bu listeyi Plex'te koleksiyon olarak göster",
  "lists.plexCollection.help":
    "Koleksiyon listenin adını alır. Yapımlar listede oldukları sürece koleksiyona katılır ve listeden düştüklerinde ayrılır. Plex'te sizin oluşturduğunuz koleksiyonlar asla değiştirilmez.",
  "lists.plexCollection.status":
    "Listedeki {{titles}} yapımdan {{pushed}} Plex öğesi koleksiyonda.",
  "lists.plexCollection.failed": "{{count}} öğe güncellenemedi: {{error}}",
  "lists.plexCollection.syncNow": "Plex koleksiyonlarını şimdi eşitle",
  "lists.plexCollection.syncQueued": "Plex koleksiyon eşitlemesi başladı.",
  "lists.plexCollection.saveFailed": "Plex koleksiyonu ayarı değiştirilemedi.",
  "lists.plexCollection.syncFailed":
    "Plex koleksiyon eşitlemesi başlatılamadı.",
  "lists.plexCollection.sortTitle": "Plex'teki sıralama adı: {{sortTitle}}",
  "lists.plexCollection.order": "Koleksiyon sırası",
  "lists.plexCollection.orderTitle": "Plex koleksiyon sırası",
  "lists.plexCollection.orderHelp":
    "Her sağlayıcının !1000_ ile !9000_ arasında bir sayı bloğu vardır ve listeleri bu blok içinde sıralanır. Bir listeyi taşımak onu sağlayıcısının bloğunda tutar; bir sağlayıcıyı taşımak tüm bloğunu taşır. Plex'te yapılan değişiklikler, sıra burada bir sonraki değiştiğinde değiştirilir.",
  "lists.plexCollection.orderEmpty":
    "Henüz Plex'te koleksiyon olarak gösterilen liste yok.",
  "lists.plexCollection.moveUp": "Yukarı taşı",
  "lists.plexCollection.moveDown": "Aşağı taşı",
  "lists.plexCollection.moveFailed": "Koleksiyon sırası değiştirilemedi.",
  "settings.collectionPosters.title": "Koleksiyon afişleri",
  "settings.collectionPosters.list": "Liste",
  "settings.collectionPosters.poster": "Afiş",
  "settings.collectionPosters.on": "Açık",
  "settings.collectionPosters.off": "Kapalı",
  "settings.collectionPosters.help":
    "Scryer bir afişi yalnızca tasarımını burada değiştirdiğinizde yeniden yükler; Plex'te değiştirilen bir afişe o zamana kadar dokunulmaz.",
  "settings.collectionPosters.empty":
    "Henüz Plex'te koleksiyon olarak gösterilen liste yok.",
  "settings.collectionPosters.enabled": "Bu koleksiyonun afişini çiz",
  "settings.collectionPosters.background": "Arka plan",
  "settings.collectionPosters.label": "Etiket",
  "settings.collectionPosters.labelHelp":
    "Listenin adını göstermek için boş bırakın.",
  "settings.collectionPosters.logoSource": "Logo",
  "settings.collectionPosters.logoSource.provider": "Sağlayıcının logosu",
  "settings.collectionPosters.logoSource.custom": "Kendi görselim",
  "settings.collectionPosters.logoSource.none": "Yok",
  "settings.collectionPosters.logoUpload": "Görsel yükle",
  "settings.collectionPosters.logoReplace": "Görseli değiştir",
  "settings.collectionPosters.logoHelp":
    "En fazla 2 MB PNG, JPEG veya WebP; etiketin üstüne sığacak şekilde ölçeklenir. Saydam arka plan en iyi görünür.",
  "settings.collectionPosters.logoMissing":
    "Henüz görsel yüklenmedi: en fazla 2 MB PNG, JPEG veya WebP. O zamana kadar logo çizilmez.",
  "settings.collectionPosters.logoTooLarge": "Bu görsel 2 MB'tan büyük.",
  "settings.collectionPosters.logoUploaded":
    "Görsel yüklendi; kullanmak için afişi kaydedin.",
  "settings.collectionPosters.logoUploadFailed": "Görsel yüklenemedi.",
  "settings.collectionPosters.noLogo":
    "Scryer'ın bu sağlayıcı için logosu yok.",
  "settings.collectionPosters.resetColour": "Sağlayıcı rengi",
  "settings.collectionPosters.save": "Afişi kaydet",
  "settings.collectionPosters.saved":
    "Afiş kaydedildi; sonraki koleksiyon eşitlemesinde Plex'e ulaşır.",
  "settings.collectionPosters.saveFailed": "Afiş kaydedilemedi.",
  "settings.collectionPosters.previewAlt": "Afiş önizlemesi: {{name}}",
  "lists.detail.interval": "Zamanlama",
  "lists.detail.nextSync": "Sonraki eşitleme",
  "lists.detail.noCap": "Sınır yok",
  "lists.detail.openAtProvider": "Sağlayıcıda aç",
  "lists.detail.pausedUntil":
    "Sağlayıcı Scryer'dan yavaşlamasını istedi. Eşitleme şu zamandan sonra sürer: {{time}}.",
  "lists.detail.titles": "Yapımlar ({{count}})",
  "lists.detail.title": "Yapım",
  "lists.detail.state": "Durum",
  "lists.detail.noTitles": "Henüz kaydedilmiş yapım yok.",
  "lists.detail.sourceRank": "Kaynak sırası",
  "lists.detail.pageRange": "Girdiler {{from}}–{{to}} / {{total}}",
  "lists.detail.previousPage": "Önceki",
  "lists.detail.nextPage": "Sonraki",
  "lists.detail.history": "Eşitleme geçmişi",
  "lists.detail.noRuns": "Henüz eşitleme yok.",
  "lists.detail.olderRuns": "Daha eski eşitlemeleri göster",
  "lists.detail.runCounts":
    "Listede {{total}} · {{added}} eklendi · {{held}} bekletiliyor",
  "lists.unfollow.title": "Takip bırakılsın mı: {{name}}?",
  "lists.unfollow.description":
    "Scryer bu listeyi eşitlemeyi bırakır. Yapımlar kitaplığınızda kalır ve bekleyen istekler İstekler bölümünde kalır.",
  "lists.status.followed": "Takip ediliyor: {{name}}.",
  "lists.status.updated": "Kaydedildi: {{name}}.",
  "lists.status.unfollowed": "Takip bırakıldı: {{name}}.",
  "lists.status.syncQueued": "Eşitleniyor: {{name}}.",
  "lists.status.syncAllQueued": "Tüm listeler eşitleniyor.",
  "lists.refusal.alreadyFollowed": "Bu liste zaten takip ediliyor.",
  "lists.refusal.sourceRequired":
    "Bir sağlayıcı ve liste seçin veya bir bağlantı yapıştırın.",
  "lists.refusal.linkNotRecognized":
    "Bu bağlantı Scryer'ın takip edebileceği bir liste değil.",
  "lists.refusal.providerNotInstalled": "Bu liste sağlayıcısı kurulu değil.",
  "lists.refusal.providerUnavailable":
    "Bu liste sağlayıcısı şu anda kullanılamıyor.",
  "lists.refusal.sourceNotOffered": "Bu sağlayıcı bu listeyi sunmuyor.",
  "lists.refusal.chartUnavailable": "Bu sıralama artık mevcut değil.",
  "lists.refusal.memberAccountOnly":
    "Bu liste bir üyenin kendi hesabını gerektirir ve herkes için takip edilemez.",
  "lists.refusal.modeNotAllowed": "Bu eylem bu tür liste için kullanılamaz.",
  "lists.refusal.kindsRequired": "En az bir yapım türü seçin.",
  "lists.refusal.routeLibraryRequired":
    "Her yapım türü için bir kitaplık seçin.",
  "lists.refusal.routeLibraryNotFound": "Seçilen bir kitaplık artık yok.",
  "lists.refusal.routeAudioLanguageUnknown":
    "Bir yönlendirmenin ses dili Scryer'ın tanıdığı bir dil değil.",
  "lists.refusal.syncCapInvalid":
    "Eşitleme başına en fazla yapım en az 1 olmalıdır.",
  "lists.refusal.disabled": "Bu liste kapalı. Eşitlemek için açın.",
  "lists.refusal.exclusionIdsRequired":
    "Bir hariç tutma en az bir kimlik gerektirir.",
  "lists.refusal.exclusionTitleRequired":
    "Bir hariç tutma bir yapım gerektirir.",
  "lists.refusal.accountRequired": "Bağlı bir hesap seçin.",
  "lists.refusal.accountReconnectRequired":
    "Kullanmaya devam etmek için bu hesabı yeniden bağlayın.",
  "lists.refusal.accountProviderMismatch":
    "Bu hesap farklı bir sağlayıcıya ait.",
  "lists.refusal.accountIdentityMissing":
    "Sağlayıcı bu hesabın kime ait olduğunu bildirmedi. Yeniden bağlanın.",
  "lists.refusal.accountIdentityUnverified":
    "Hesap doğrulanamadı. Yeniden bağlayın.",
  "lists.refusal.accountLinkingUnsupported":
    "Bu sağlayıcı hesap bağlamayı desteklemiyor.",
  "lists.refusal.accountLinkOriginInvalid":
    "Hesap bağlama bu adresten başlatılamaz.",
  "lists.refusal.accountLinksTooMany":
    "Bitirilmeyi bekleyen çok fazla hesap bağlantısı var. Birini bitirin veya süresinin dolmasını bekleyin, ardından yeniden bağlanın.",
  "lists.refusal.accountLinkResultInvalid":
    "Sağlayıcının yanıtı kullanılamadı. Bağlantıyı yeniden başlatın.",
  "lists.refusal.accountLinkIssuerInvalid":
    "Yanıt sağlayıcıdan gelmedi. Bağlantıyı yeniden başlatın.",
  "lists.refusal.accountKeyUnsupported":
    "Bu sağlayıcının hesapları bir anahtarla bağlanmaz.",
  "lists.refusal.accountKeyRequired":
    "Bu sağlayıcı size ait bir anahtarla bağlanır ve kurulu sağlayıcı eklentisi bunu istemiyor. Bir yöneticinin eklentiyi güncellemesi gerekiyor.",
  "lists.refusal.accountKeyInvalid":
    "Bu bir anahtara benzemiyor. Boşluksuz, tek satır olarak yapıştırın.",
  "lists.refusal.accountKeyRejected":
    "Sağlayıcı bu anahtarı kabul etmedi. Tamamını kopyaladığınızı denetleyin, ardından yeniden deneyin.",
  "lists.refusal.accountAuthUnavailable":
    "Bu sunucuda hesap bağlantıları kullanılamıyor.",
  "lists.refusal.accountAuthAccessDenied":
    "Sağlayıcı erişim vermedi. Yeniden bağlanın ve isteği onaylayın.",
  "lists.refusal.accountAuthAuthorizationFailed":
    "Sağlayıcı onayı kabul etmedi. Bağlantıyı yeniden başlatın.",
  "lists.refusal.accountAuthBusy":
    "Scryer şu anda çok fazla hesap bağlantısıyla uğraşıyor. Biraz sonra yeniden deneyin.",
  "lists.refusal.accountAuthInstanceUnrecognized":
    "Scryer'ın oturum açma hizmeti bu sunucuyu doğrulayamadı. Birkaç dakika sonra yeniden deneyin. Sürerse bir yönetici sunucunun saatinin doğru olduğunu ve internete erişebildiğini denetlemelidir.",
  "lists.refusal.accountAuthInvalidProviderApp":
    "Bu sunucunun sağlayıcıdaki kendi uygulamasının geri çağırma adresi, Scryer'ın açıldığı adresle eşleşmiyor. Bir yöneticinin bunu sağlayıcının ayarlarında düzeltmesi gerekiyor.",
  "lists.refusal.accountAuthInvalidProviderResponse":
    "Sağlayıcının yanıtı kullanılamadı. Bağlantıyı yeniden başlatın.",
  "lists.refusal.accountAuthInvalidRequest":
    "Bağlantı isteği kullanılamadı. Bağlantıyı yeniden başlatın.",
  "lists.refusal.accountAuthProviderNotConfigured":
    "Bu sağlayıcı henüz hesap bağlantıları için ayarlanmadı. Bir yöneticinin sağlayıcı kurulumunu bitirmesi gerekiyor.",
  "lists.refusal.accountAuthProviderRejected":
    "Sağlayıcı bağlantıyı reddetti. Bağlantıyı yeniden başlatın.",
  "lists.refusal.accountAuthProviderUnavailable":
    "Sağlayıcı şu anda yanıt vermiyor. Daha sonra yeniden deneyin.",
  "lists.refusal.accountAuthRateLimited":
    "Sağlayıcı Scryer'dan yavaşlamasını istedi. Bir dakika bekleyin, ardından yeniden deneyin.",
  "lists.refusal.accountAuthReconnectRequired":
    "Sağlayıcı bu oturum açmayı artık kabul etmiyor. Bağlantıyı yeniden başlatın.",
  "lists.refusal.accountAuthRelayUnavailable":
    "Scryer'ın oturum açma hizmeti şu anda yanıt vermiyor. Daha sonra yeniden deneyin.",
  "lists.refusal.accountAuthTransportUnavailable":
    "Bu sunucu sağlayıcıya ulaşamadı. İnternet bağlantısını denetleyin, ardından yeniden deneyin.",
  "lists.refusal.accountAuthUnsupported":
    "Bu sağlayıcının hesapları bu şekilde bağlanamaz.",
  "lists.refusal.accountAuthUnsupportedProviderApp":
    "Bu sağlayıcı size ait bir uygulama kabul etmiyor. Bir yöneticinin onu sağlayıcının ayarlarından kaldırması gerekiyor.",
  "lists.refusal.providerAppUnsupported":
    "Bu sağlayıcı size ait bir uygulama kabul etmiyor.",
  "lists.refusal.providerAppRedirectInvalid":
    "Yönlendirme URI'si geçerli bir URL değil.",
  "lists.refusal.providerAppIncomplete":
    "Bir sağlayıcı uygulaması bir istemci kimliği, sağlayıcı gerektiriyorsa bir gizli anahtar ve geçerli bir hesap geri çağırma URI'si gerektirir.",
  "lists.exclusions.addHeading": "Bir yapımı hariç tut",
  "lists.exclusions.titleLabel": "Yapım",
  "lists.exclusions.titlePlaceholder": "Bir yapım arayın",
  "lists.exclusions.yearLabel": "Yıl",
  "lists.exclusions.kindLabel": "Tür",
  "lists.exclusions.idsLabel": "Dış kimlikler",
  "lists.exclusions.idsHelp": "kaynak:kimlik biçiminde, virgülle ayırın.",
  "lists.exclusions.scopeLabel": "Uygulandığı yer",
  "lists.exclusions.scopeAll": "Tüm listeler",
  "lists.exclusions.scopeList": "Yalnızca {{name}}",
  "lists.exclusions.add": "Hariç tut",
  "lists.exclusions.added": "Listelerden hariç tutuldu: {{name}}.",
  "lists.exclusions.removed": "Listeler bunu yeniden ekleyebilir: {{name}}.",
  "lists.exclusions.empty": "Hariç tutulan yapım yok.",
  "lists.exclusions.created": "Eklenme",
  "lists.exclusions.remove": "Hariç tutmayı kaldır: {{name}}",
  "lists.exclusions.removeTitle": "Hariç tutma kaldırılsın mı: {{name}}?",
  "lists.exclusions.removeDescription":
    "Listeler bu yapımı sonraki eşitlemelerinde yeniden ekleyebilir.",
  "lists.exclusions.deleteCheckbox": "Listelerden de hariç tut",
  "lists.exclusions.deleteNoIds":
    "Kaldırıldı, ancak listelerden hariç tutmak için dış kimliği yok: {{name}}.",
  "lists.exclusions.deleteFailed":
    "Kaldırıldı, ancak listelerden hariç tutulamadı: {{name}}. Hariç tutmayı Listeler sayfasında ekleyin.",
  "lists.exclusions.bulkDeleteNoIds":
    "Kaldırılan yapımlardan {{count}} tanesinin listelerden hariç tutmak için dış kimliği yok.",
  "lists.exclusions.bulkDeleteFailed":
    "Kaldırılan yapımlardan {{count}} tanesi listelerden hariç tutulamadı. Bu hariç tutmaları Listeler sayfasında ekleyin.",
  "lists.policy.heading": "Üye listesi ilkesi",
  "lists.policy.help":
    "Üyelerin kişisel listelerinin isteğe nasıl dönüştüğünü denetler.",
  "lists.policy.empty": "Gösterilecek üye yok.",
  "lists.policy.member": "Üye",
  "lists.policy.requests30d": "Liste istekleri (30 gün)",
  "lists.policy.policy": "İlke",
  "lists.policy.policyFor": "Liste ilkesi: {{name}}",
  "lists.policy.value.auto": "Otomatik onayla",
  "lists.policy.value.approval": "Onay gerekiyor",
  "lists.policy.value.none": "Listelere izin yok",
  "lists.providerSettings.heading": "Sağlayıcı ayarları",
  "lists.providerSettings.copy":
    "Bu sunucuda bu sağlayıcıdan gelen tüm listeler tarafından paylaşılır.",
  "lists.providerSettings.required": "Gerekli",
  "lists.providerSettings.secretStored": "Kayıtlı",
  "lists.providerSettings.secretEmpty": "Ayarlanmadı",
  "lists.providerSettings.secretPlaceholder":
    "Kayıtlı değeri korumak için boş bırakın",
  "lists.providerSettings.clearSecret": "Temizle",
  "lists.providerSettings.keepSecret": "Koru",
  "lists.providerSettings.save": "Ayarları kaydet",
  "lists.providerSettings.saved": "Sağlayıcı ayarları kaydedildi.",
  "lists.tab.personal": "Kişisel",
  "lists.accounts.heading": "Hesaplarınız",
  "lists.accounts.copy":
    "Özel listelerinizi ve izleme listelerinizi takip etmek için bir hesap bağlayın. Hesaplarınızı ve kişisel listelerinizi yalnızca siz görebilirsiniz.",
  "lists.accounts.connect": "Bağlan",
  "lists.accounts.installProviders":
    "Aşağıdan bir kişisel liste sağlayıcısı kurup etkinleştirin, ardından hesabınızı buradan bağlayın.",
  "lists.plugins.heading": "Liste sağlayıcı eklentileri",
  "lists.accounts.askForProviders":
    "Hesabınızı bağlayıp özel listeleri veya izleme listelerini takip edebilmeniz için bir yöneticiden bir liste sağlayıcı eklentisini kurup etkinleştirmesini isteyin.",
  "profile.listAccounts": "Kişisel liste hesapları",
  "profile.mediaServerAccounts": "Medya sunucusu hesapları",
  "lists.accounts.connected": "Bağlı",
  "lists.accounts.reconnect": "Yeniden bağlan",
  "lists.accounts.connectAnother": "Başka bir hesap bağla",
  "lists.accounts.connectAnotherHint":
    "Sağlayıcı orada hangi hesapla oturum açılmışsa onu bağlar. Farklı bir hesap eklemek için sağlayıcı penceresinde o hesapla oturum açın.",
  "lists.accounts.notConnected": "Bağlı değil",
  "lists.accounts.needsReconnect": "Yeniden bağlanması gerekiyor",
  "lists.accounts.waiting":
    "Yetkilendirmeyi sağlayıcı penceresinde bitirin. Onay otomatik olarak denetlenir.",
  "lists.accounts.key.checking": "Anahtar sağlayıcıyla denetleniyor…",
  "lists.accounts.key.where": "Nerede bulunur",
  "lists.accounts.key.private":
    "Anahtarınız bu sunucuda şifrelenmiş olarak saklanır, yalnızca kendi listeleriniz için kullanılır ve bir daha gösterilmez.",
  "lists.accounts.key.replace":
    "Yeni bir anahtar kaydetmek bu hesap için kayıtlı olanın yerini alır.",
  "lists.accounts.key.approval":
    "Anahtar kabul edildikten sonra bağlantıyı onaylamanız için bir sağlayıcı penceresi açılır.",
  "lists.accounts.key.missing": "Önce anahtarınızı girin.",
  "lists.accounts.linkFailed":
    "Hesap bağlanamadı. Yeniden bağlanmak için baştan başlayın.",
  "lists.accounts.pollRetrying":
    "Onay şu anda denetlenemedi. Oturumun süresi dolana kadar denemeye devam ediliyor.",
  "lists.accounts.originNotAllowed":
    "Hesap bağlama bu adresten kullanılamıyor. Scryer'a yayımlanmış bir kapsayıcı bağlantı noktası, ters proksi veya bir ana makine adı üzerinden ulaşılıyorsa bir yöneticiden Scryer'ın genel URL'sini ayarlamasını isteyin; aksi halde Scryer'ı localhost üzerinden veya dinlediği adresten açın.",
  "lists.accounts.linkExpired":
    "Bu hesap bağlama oturumunun süresi doldu. Listeler'den yeni bir bağlantı başlatın.",
  "lists.accounts.popupBlocked":
    "Bu hesabı onaylamak için açılır pencerelere izin verin, ardından yeniden bağlanın.",
  "lists.accounts.finishing": "Hesap bağlantınız tamamlanıyor…",
  "lists.accounts.linked": "Hesap bağlandı.",
  "lists.accounts.returnToLists": "Kişisel listelerinize dönün",
  "lists.accounts.unlink": "Hesap bağlantısını kaldır",
  "lists.accounts.confirmUnlink": "Bağlantı kaldırmayı onayla",
  "lists.accounts.unlinkHelp":
    "Bağlantıyı kaldırmak bu hesabı kullanan abonelikleri kaldırır. Kitaplık dosyalarınız korunur.",
  "lists.accounts.unlinked": "Hesap bağlantısı kaldırıldı.",
  "lists.providerApps.heading": "Özel OAuth",
  "lists.providerApps.copy":
    "Varsayılan proje uygulamaları kayıt gerektirmeden çalışır. İsterseniz bu kurulumdan doğrudan bağlanmak için kendi Trakt, AniList veya MyAnimeList uygulamanızı kaydedin.",
  "lists.providerApps.simklDefault":
    "Simkl varsayılan proje uygulamasını kullanır.",
  "lists.providerApps.useOwn": "Kendi sağlayıcı uygulamanızı kullanın",
  "lists.providerApps.clientId": "İstemci kimliği",
  "lists.providerApps.clientSecret": "İstemci gizli anahtarı",
  "lists.providerApps.traktSecretHint":
    "Trakt için isteğe bağlı. Trakt üyelerin oturumunu PKCE ile açar; yalnızca eski Trakt uygulamaları gizli anahtar gerektirir.",
  "lists.providerApps.redirectUri": "Yönlendirme URI'si",
  "lists.providerApps.redirectHelp":
    "Bu kurulumun /lists/oauth/callback URL'sini sağlayıcıya kaydedin. Kayıtlı değeri korumak için gizli anahtarı boş bırakın.",
  "title.listProvenance.added": "Ekleyen liste: {{name}}",
  "title.listProvenance.left": "Çıktığı liste: {{name}}",
  "script.editor.jobNamePlaceholder": "ör. Gece temizliği",
  "script.editor.inline": "Satır içi",
  "script.editor.interpreter": "Yorumlayıcı",
  "script.editor.interpreterHelp":
    "Betiği çalıştıran yorumlayıcı. Yorumlayıcı yollarını Ayarlar > Betikler bölümünde ayarlayın.",
  "script.editor.format": "Girintiyi biçimlendir",
  "script.editor.formatHelp":
    "Betiği seçili dile göre yeniden girintile (Shift+Alt+F).",
  "script.editor.assistanceHint":
    "Ctrl+Space: öneriler · Tab: girinti · Shift+Alt+F: girintiyi biçimlendir",
  "script.editor.injectedVariable": "Scryer ortam değişkeni",
  "script.editor.snippet": "Dil parçacığı",
  "script.editor.env.SCRYER_METADATA":
    "Bu içe aktarmayı veya zamanlanmış işi tanımlayan JSON üst verisi. Ortamdan okuyun ve JSON olarak ayrıştırın.",
  "script.editor.env.SCRYER_EVENT":
    "Betiği başlatan olay: post_import veya scheduled_job.",
  "script.editor.env.SCRYER_FILE_PATH":
    "İçe aktarılan medya dosyasının tam yolu.",
  "script.editor.env.SCRYER_FACET":
    "İçe aktarılan yapımın medya kategorisi: movie, series veya anime.",
  "script.editor.env.SCRYER_TITLE_NAME": "İçe aktarılan yapımın adı.",
  "script.editor.env.SCRYER_TITLE_ID":
    "İçe aktarılan yapımın Scryer tanımlayıcısı.",
  "script.editor.env.SCRYER_JOB_ID": "Zamanlanmış işin Scryer tanımlayıcısı.",
  "script.editor.env.SCRYER_JOB_NAME": "Zamanlanmış işin adı.",
  "script.editor.env.SCRYER_RUN_ID":
    "Bu zamanlanmış iş çalıştırmasının tanımlayıcısı.",
  "script.editor.env.SCRYER_TRIGGER_SOURCE":
    "Bu iş çalıştırmasının nasıl başlatıldığı; ör. manual, startup veya schedule.",
  "script.editor.inlineHelp": "Betik yukarıda seçilen dille çalışır.",
  "script.editor.filePathHelp":
    "Scryer ana makinesindeki bir betiğin mutlak yolu.",
  "script.editor.selectFile": "Betik dosyası seç",
  "script.editor.fileRequired": "Kaydetmeden önce bir betik dosyası seçin.",
  "script.editor.required": "Ad ve betik gereklidir.",
  "script.editor.schedule": "Zamanlama",
  "script.language.shell": "Shell",
  "script.language.python": "Python",
  "script.language.powershell": "PowerShell",
  "script.language.batch": "Batch",
  "script.language.go": "Go",
  "script.output.filter": "Çıktı akışı",
  "script.output.filter.combined": "Birleşik",
  "script.output.filter.stdout": "Stdout",
  "script.output.filter.stderr": "Stderr",
  "script.output.stream.stdout": "stdout",
  "script.output.stream.stderr": "stderr",
  "script.schedule.kind": "Çalışma",
  "script.schedule.kind.manual": "Elle",
  "script.schedule.kind.interval": "Aralık",
  "script.schedule.kind.daily": "Günlük",
  "script.schedule.kind.weekly": "Haftalık",
  "script.schedule.kind.cron": "Cron",
  "script.schedule.runOnStartup": "Scryer başladığında da çalıştır",
  "script.schedule.manualHelp":
    "İş yalnızca Şimdi çalıştır'ı seçtiğinizde çalışır.",
  "script.schedule.every": "Her",
  "script.schedule.unit": "Birim",
  "script.schedule.unit.minutes": "Dakika",
  "script.schedule.unit.hours": "Saat",
  "script.schedule.unit.days": "Gün",
  "script.schedule.minimumInterval": "En kısa aralık bir dakikadır.",
  "script.schedule.time": "Saat",
  "script.schedule.days": "Günler",
  "script.schedule.day.monday": "Pzt",
  "script.schedule.day.tuesday": "Sal",
  "script.schedule.day.wednesday": "Çar",
  "script.schedule.day.thursday": "Per",
  "script.schedule.day.friday": "Cum",
  "script.schedule.day.saturday": "Cmt",
  "script.schedule.day.sunday": "Paz",
  "script.schedule.cronExpression": "Cron ifadesi",
  "script.schedule.cronHelp":
    "Beş alan: dakika, saat, ayın günü, ay, haftanın günü.",
  "script.schedule.cronUnreadable": "Bu ifade açıklanamıyor.",
  "script.schedule.invalid": "Geçersiz zamanlama",
  "script.schedule.nextRuns": "Sonraki çalıştırmalar",
  "script.schedule.describe.everySeconds": "Her {{count}} saniyede bir",
  "script.schedule.describe.everyMinute": "Her dakika",
  "script.schedule.describe.everyMinutes": "Her {{count}} dakikada bir",
  "script.schedule.describe.everyHour": "Her saat",
  "script.schedule.describe.everyHours": "Her {{count}} saatte bir",
  "script.schedule.describe.everyDay": "Her gün",
  "script.schedule.describe.everyDays": "Her {{count}} günde bir",
  "script.schedule.describe.daily": "Her gün, saat {{time}}",
  "script.schedule.describe.weekly": "{{days}}, saat {{time}}",
  "settings.scriptInterpreters.title": "Betik yorumlayıcıları",
  "settings.scriptInterpreters.description":
    "Scryer'ın her dilde yazılmış betikleri çalıştırmak için kullandığı programlar. PATH üzerinde bulunan programı kullanmak için bir alanı boş bırakın.",
  "settings.scriptInterpreters.python": "Python",
  "settings.scriptInterpreters.powershell": "PowerShell",
  "settings.scriptInterpreters.batch": "Batch",
  "settings.scriptInterpreters.go": "Go",
  "settings.scriptInterpreters.containerHelp":
    "Scryer kapsayıcı görüntüsü yorumlayıcı içermez. İhtiyacınız olanları kurun ve bu yolları onlara yönlendirin.",
  "settings.scriptInterpreters.powershellHelp":
    "PowerShell betikleri PowerShell 7 olan pwsh ile çalışır.",
  "settings.scriptInterpreters.saved": "Yorumlayıcı yolları kaydedildi",
  "episodeAssign.action": "Yeniden ata",
  "episodeAssign.dialogTitle": "Bölüme ata",
  "episodeAssign.dialogDescription":
    "Şu dosyanın ait olduğu bölümü seçin: {{name}}. Scryer dosyayı o bölüm için yeniden adlandırır ve yerine taşır.",
  "episodeAssign.pendingDescription":
    "Scryer şu dosyanın hangi bölüm olduğunu anlayamadı: {{name}}. Bölümü seçin, Scryer onu oraya içe aktarsın.",
  "episodeAssign.unnamed": "bu dosya",
  "episodeAssign.targetLabel": "Bölüm",
  "episodeAssign.loadingEpisodes": "Bölümler yükleniyor…",
  "episodeAssign.loadFailed": "Bölümler yüklenemedi.",
  "episodeAssign.unchanged": "Dosya zaten bu bölüme atanmış.",
  "episodeAssign.apply": "Ata ve yeniden adlandır",
  "episodeAssign.originalReleaseName": "Özgün sürüm adı",
  "episodeAssign.applying": "Atanıyor…",
  "episodeAssign.replaceTitle": "Bu bölümün zaten bir dosyası var",
  "episodeAssign.replaceDescription":
    "Bu dosyayı atamak onu bölümün birincil dosyası yapar. Geçerli dosya ek dosya olarak diskte kalır.",
  "episodeAssign.replaceApply": "Değiştir ve ata",
  "episodeAssign.success": "Dosya atandı ve yeniden adlandırıldı.",
  "episodeAssign.failed": "Dosya atanamadı.",
  "episodeAssign.seasonGroup": "Sezon {{season}}",
  "episodeAssign.filterPlaceholder": "Bölümleri filtreleyin…",
  "episodeAssign.filterLabel": "Bölümleri filtrele",
  "episodeAssign.listLabel": "Bölümler",
  "episodeAssign.noMatches": "Eşleşen bölüm yok.",
  "episodeAssign.selectPlaceholder": "Bir bölüm seçin…",
  "episodeAssign.refusal.noEpisodes": "En az bir bölüm seçin.",
  "episodeAssign.refusal.outsideTitle": "Bu bölüm farklı bir yapıma ait.",
  "episodeAssign.refusal.primaryConflict":
    "Bu bölümün zaten birincil dosyası var.",
  "episodeAssign.refusal.notEpisodic":
    "Bölümlere yalnızca dizi ve anime dosyaları atanabilir.",
  "episodeAssign.refusal.unsupportedFile":
    "Bu dosya bölümler arasında taşınamaz. Dizi filmi dosyaları ve disk görüntüleri yerlerinde kalır.",
  "episodeAssign.refusal.destinationOccupied":
    "Bu bölümün oluşturduğu ad zaten başka bir dosyada. Onu taşıyın veya kaldırın, ardından yeniden deneyin.",
  "episodeAssign.refusal.renameRefused":
    "Scryer dosyayı bu bölüm için adlandıramadı. Yapımın kitaplık klasörünü ve adlandırma şablonunu denetleyin.",
  "episodeAssign.refusal.renameFailed":
    "Dosya yeni adına taşınamadı. Dosya ve bölümleri olduğu gibi bırakıldı.",
  "pendingImports.reason.anime_numbering_ambiguous":
    "Bölüm numaralandırması belirsiz",
  "pendingImports.reason.library_layout_choice_required":
    "Bu dosyalar resmî sezonlara da topluluk sezonlarına da uyabilir",
  "pendingImports.layoutChoice.official": "Dosyalar resmî sezonları kullanıyor",
  "pendingImports.layoutChoice.community":
    "Dosyalar topluluk sezonlarını kullanıyor",
  "pendingImports.layoutChoice.failed":
    "Kitaplık numaralandırması kaydedilemedi.",
  "settings.lifecycleExecutionReason.playbackHold":
    "Bekletildi: bu yapım bir medya sunucusunda oynatılıyor.",
  "settings.lifecycleExecutionReason.playbackUnknown":
    "Bekletildi: bir medya sunucusuna bir şeyin oynatılıp oynatılmadığı sorulamadı.",
  "settings.lifecycleExecutionReason.watchRecheckNewerPlay":
    "Bekletildi: medya sunucusu kayıtlı izleme geçmişinden daha yeni bir oynatma gösteriyor.",
  "settings.lifecycleExecutionReason.watchRecheckUncreditedPlay":
    "Bekletildi: medya sunucusunun geçmişi, izleme geçmişinin saymadığı bir hesaba ait bir oynatma gösteriyor.",
  "settings.lifecycleExecutionReason.watchRecheckUnavailable":
    "Bekletildi: medya sunucusu işlem yapmadan önce izleme geçmişini doğrulayamadı.",
  "settings.lifecycleExecutionReason.watchRecheckUnmapped":
    "Bekletildi: bağlı bir medya sunucusunda bununla eşleşen öğe yok, bu yüzden işlem yapmadan önce izleme geçmişi denetlenemedi.",
  "error.reason.LIFECYCLE_RULE_ARMED_WITHOUT_MAX_TITLES_PER_RUN":
    "Bu kural siler ama çalıştırma başına yapım sınırı yok, bu yüzden eylemleri çalışmaz. Değerlendirmeye ve önizlemeye devam eder; işlem yapabilmesi için bir sınır ayarlayın.",
  "settings.lifecycleExecutionReason.watchRecheckNewerFavorite":
    "Bekletildi: favoriler en son okunduktan sonra, medya sunucusundaki bir hesap bu öğeyi veya denetlenen bölümlerin dizisini ya da bir sezonunu favori olarak işaretledi.",
  "settings.lifecycleExecutionReason.ruleNotEligible":
    "Bekletildi: eylem çalışmadan önce kural devre dışı bırakıldı, deneme çalıştırmasına alındı veya devreden çıkarıldı ya da güvenlik kapısı kapandı.",
  "settings.lifecycleExecutionReason.noMatchAtExecution":
    "İşlem yapılmadı: işlemden hemen önce yeniden denetlendiğinde yapım artık kuralla eşleşmiyor.",
  "settings.lifecycleExecutionReason.unknownAtExecution":
    "Bekletildi: işlemden hemen önce yeniden denetlendiğinde kural karar veremedi. Sonraki çalıştırmada yeniden denetlenir.",
  "settings.lifecycleExecutionReason.activeAcquisition":
    "Bekletildi: yapımın süren bir alma, indirme veya içe aktarma işlemi var.",
  "settings.lifecycleExecutionReason.acquisitionUnknown":
    "Bekletildi: Scryer yapımın süren bir alma, indirme veya içe aktarma işlemi olup olmadığını anlayamadı.",
  "settings.lifecycleExecutionReason.storageDeletionInProgress":
    "Bekletildi: bir depolama alanı temizliği dosya siliyor. Eylem bitmesini bekler.",
  "settings.lifecycleExecutionReason.actionNotFullySupported":
    "Bekletildi: bu eylem bu öğe üzerinde çalışamaz; ör. bir sezon veya bölüm üzerinde tüm yapıma yönelik bir eylem.",
  "settings.lifecycleExecutionReason.titleMissing":
    "Yapım artık kitaplıkta değil, bu yüzden hiçbir şey yapılmadı.",
  "settings.lifecycleExecutionReason.locationOperationHold":
    "Bekletildi: yapımın dosyaları taşınıyor veya yeniden adlandırılıyor. Eylem bu bittiğinde çalışır.",
  "settings.lifecycleExecutionReason.passActionStepBudget":
    "Eylem adımlarını tüketmiş daha önceki bir çalıştırma tarafından bekletildi. Çalıştırmaların artık bu sınırı yok; eylem sonraki çalıştırmada çalışır.",
  "settings.lifecycleExecutionReason.passHighRiskStepBudget":
    "Bekletildi: bu çalıştırmada silmeler tekrar tekrar başarısız oldu, bu yüzden kalan silmeler sonraki çalıştırmayı bekliyor.",
  "settings.lifecycleExecutionReason.actionSucceeded": "Eylem tamamlandı.",
  "settings.lifecycleExecutionReason.alreadySatisfied":
    "Değiştirilecek bir şey yok: yapım zaten eylemin bırakacağı durumdaydı.",
  "settings.lifecycleExecutionReason.retryPending":
    "Eylem geçebilecek bir nedenle başarısız oldu. Yeniden denenir.",
  "settings.lifecycleExecutionReason.actionFailed":
    "Eylem başarısız oldu ve yeniden denenmeyecek. Hata, eylem geçmişinde.",
  "settings.lifecycleExecutionReason.leaseReclaimed":
    "Eylem bitmeden durdu; ör. Scryer yeniden başladığında. Yeniden çalışması için serbest bırakıldı.",
  "settings.lifecycleExecutionReason.ambiguousEpisodeFileCoverage":
    "Bekletildi: bazı dosyalar bu sezonun veya bölümün bölümlerine yerleştirilemiyor, bu yüzden onları silmek güvenli değil.",
  "settings.lifecycleExecutionReason.qualityProfileUnresolved":
    "Bekletildi: bu kuralın ayarladığı kalite profili artık tam olarak tek bir profili adlandırmıyor. Yeniden adlandırıldı veya kaldırıldı ya da iki profil aynı adı paylaşıyor.",
  "settings.lifecycleExecutionReason.actionsNotRunnable":
    "Bekletildi: bu öğe için kararlaştırılan eylemler birlikte çalışamaz; ör. aynı etiketi hem eklemek hem kaldırmak.",
  "settings.lifecycleExecutionReason.actionsChangedAtExecution":
    "Bekletildi: işlemden hemen önce yeniden denetlendiğinde kural artık farklı eylemlere karar veriyor. Sonraki değerlendirme bu adayın yerini alır.",
  "settings.lifecycleExecutionReason.actionNotDeclared":
    "Bekletildi: bu aday, kuralın geçerli kaynağının artık bildirmediği bir eylem taşıyor, bu yüzden asla çalışmaz.",
  "settings.lifecycleRuleMaxTitlesPerRun": "Çalıştırma başına yapım",
  "settings.lifecycleRuleMaxTitlesPerRunHelp":
    "Bu kuralın bir çalıştırmada üzerinde işlem yaptığı en fazla yapım sayısı. Dosya veya yapım silen bir kural bu sınırı gerektirir.",
  "settings.lifecycleRuleMaxTitlesPerRunNone": "Sınır yok",
  "settings.lifecycleRuleLoadRefused":
    "Bu kural kaydedildiği hâliyle çalışamaz.",
  "settings.lifecycleSequenceStepMonitor": "Takip et",
  "settings.lifecycleSequenceStepFetchSubtitles": "Altyazıları getir",
  "settings.lifecycleSequenceStepMoveToLibrary": "Kitaplığa taşı",
  "settings.lifecycleSequenceStepMoveToRoot": "Kök klasöre taşı",
  "settings.notificationEvent.lifecycleRuleNotified":
    "Yaşam döngüsü kuralı bildirimi",
  "settings.lifecycleExecutionReason.tagNotDefined":
    "Bekletildi: bu kuralın yazdığı bir etiket artık Ayarlar › Etiketler bölümünde tanımlı değil.",
  "settings.lifecycleExecutionReason.tagPatchConflict":
    "Bekletildi: başka bir kural bu kuralın kaldırdığı bir etiketi ekleyecek veya eklediği bir etiketi kaldıracak.",
  "settings.lifecycleExecutionReason.monitoringConflict":
    "Bekletildi: başka bir kural yakın zamanda bu yapımın takibini ters yönde değiştirdi.",
  "settings.lifecycleExecutionReason.actionsConflict":
    "Bekletildi: kural birlikte çalışamayan eylemlere karar verdi, bu yüzden hiçbir şey uygulanmadı.",
  "settings.lifecycleExecutionReason.moveLibraryUnresolved":
    "Bekletildi: bu taşımanın adlandırdığı kitaplık artık tam olarak tek bir kitaplıkla eşleşmiyor.",
  "settings.lifecycleExecutionReason.moveLibraryFacetMismatch":
    "Bekletildi: bu taşımanın adlandırdığı kitaplık başka türde yapımlar barındırıyor.",
  "settings.lifecycleExecutionReason.moveRootNotInLibrary":
    "Bekletildi: bu taşımanın adlandırdığı kök klasör, yapımın kitaplığının bir kökü değil.",
  "settings.lifecycleExecutionReason.moveRefused":
    "Bekletildi: taşıma reddedildi veya planı eskidi. Dosyalar yerinde kalır ve taşıma yeniden denenir.",
  "settings.lifecycleExecutionReason.qualityProfileGone":
    "İşlem yapılmadı: bunun için karar verilen kalite profili artık yapımın profillerinden biri değil. Kaldırıldı veya kapatıldı.",
  "settings.lifecycleExecutionCause.qualityProfilePartialDeleteUnsupported":
    "Eklenmiş bir kalite profili için bir sezonun veya bölümün dosyaları silinemez. Yalnızca o profildeki tüm yapım dosyaları silinebilir.",
  "settings.lifecycleExecutionCause.staleMovePlan":
    "Taşıma planı başlayamadan değişti. Sonraki geçişte yeniden planlanır.",
  "settings.lifecycleExecutionCause.blockedItems":
    "Bazı dosyaların taşınabilmesi için bir karar gerekiyor.",
  "settings.lifecycleExecutionCause.insufficientSpace":
    "Hedefte bu dosyalar için yer yok.",
  "error.ruleActionRequired":
    "Bu kuralın bir şey yapabilmesi için unmonitor, delete_files veya add_tags gibi en az bir eylem tanımlayın.",
  "error.ruleActionHeadFunction":
    "Bir eylem fonksiyon olarak yazılamaz. Bunun yerine kural olarak yazın.",
  "error.ruleMixesReportAndRequestHeads":
    "Bir kural medya isteklerine veya kötü dosya bildirimlerine karar verir, ikisine birden değil. Bildirim kural başlarını (mark_bad, reject_report) ayrı bir kurala taşıyın.",
  "error.ruleForeignDataReference":
    "Bu kural kendi paketi dışındaki verileri okuyor. Bunun yerine input kullanın.",
  "error.ruleWithTargetNotAllowed":
    'Bu kural {{path}} değerini "with" ile değiştiremez. Kararı Scryer\'ın gözlemlediklerine dayanmalıdır.',
  "error.ruleHeadDefinedAsFunction":
    "Scryer için anlamı olduğundan şu öğe fonksiyon olamaz: {{path}}. Bunun yerine kural olarak yazın.",
  "error.ruleQualityProfileUnknown":
    "Bu adda bir kalite profili yok, bu yüzden kural onu uygulayamaz.",
  "error.ruleQualityProfileAmbiguous":
    "Bu adda birden fazla kalite profili var. Kuralın tek bir profili adlandırması için birini yeniden adlandırın.",
  "error.ruleAddedQualityProfileUnknown":
    "Bu kuralın uygulandığı hiçbir kitaplık bu adda bir kalite profili eklemiyor, bu yüzden kural onu kapatamaz.",
  "error.ruleAddedQualityProfileAmbiguous":
    "Bu kuralın uygulandığı bir kitaplık bu adda birden fazla kalite profili ekliyor. Kuralın tek bir profili adlandırması için birini yeniden adlandırın.",
  "error.ruleMonitorUnsupported":
    "Bu kuralın uygulandığı hiçbir kitaplık bu takip türünü kabul etmiyor.",
  "error.ruleAudioLanguageUnknown": "Scryer bu ses dilini tanımıyor.",
  "error.lifecycleMaxTitlesPerRunRequiredNamed":
    "Çalıştırma başına yapım sayısını ayarlayın. Kuralın şu eylemleri bunu gerektirir: {{actions}}.",
  "error.reason.LIFECYCLE_ACTION_HEAD_REQUIRED":
    "Kural hiçbir eylem tanımlamıyor, bu yüzden hiçbir zaman bir şey yapamaz.",
  "error.reason.LIFECYCLE_MOVE_LIBRARY_FACET_MISMATCH":
    "Bu taşımanın adlandırdığı kitaplık, kuralın kitaplıklarından farklı türde yapımlar barındırıyor.",
  "error.reason.LIFECYCLE_MOVE_LIBRARY_NOT_FOUND":
    "Bu taşımanın adlandırdığı kitaplık yok.",
  "error.reason.LIFECYCLE_MOVE_ROOT_NOT_FOUND":
    "Bu taşımanın adlandırdığı kök klasör yapılandırılmış bir kitaplık kökü değil.",
  "error.reason.LIFECYCLE_PREVIEW_NO_DECISION":
    "Kural bu öğe için ne bir karar ne de bir hata verdi.",
  "error.reason.LIFECYCLE_QUALITY_PROFILE_NOT_FOUND":
    "Bu kuralın ayarladığı kalite profili yok.",
  "error.reason.LIFECYCLE_RULE_MAX_TITLES_PER_RUN_INVALID":
    "Çalıştırma başına yapım en az 1 olmalıdır.",
  "error.reason.LIFECYCLE_RULE_MAX_TITLES_PER_RUN_REQUIRED":
    "Çalıştırma başına yapım sayısını ayarlayın: bu kural silebilir.",
  "error.reason.LIFECYCLE_RULE_REVISION_CONFLICT":
    "Başka bir kaydetme bu kuralı önce değiştirdi. Hiçbir şey kaydedilmedi; kuralı yeniden yükleyip yeniden deneyin.",
  "error.reason.LIFECYCLE_RULE_ACTIONS_UNREADABLE":
    "Bu kural, kurallar kendi eylemlerini bildirmeden önce kaydedildi, bu yüzden hiç çalışmaz. Yeniden çalıştırmak için kaynağını değiştirin.",
  "settings.refLifecycleFactsWatchedByAnyone":
    "Bağlı bir medya sunucusunda hesabı olan herhangi birinin, Scryer'a bağlı olsun olmasın, öğeyi oynatıp oynatmadığı; kimseyi adlandırmaz",
  "settings.refLifecycleFactsLastWatchedByAnyoneAt":
    "Bağlı bir medya sunucusunda hesabı olan herhangi birinin öğeyi en son ne zaman oynattığı",
  "settings.refLifecycleFactsWatchedByAnyoneValue":
    "Etkin bir medya sunucusundaki herhangi bir hesap onu oynattıysa, hesap bir Scryer kullanıcısına bağlı olsun olmasın true; sezonlar ve diziler için yayınlanmış herhangi bir bölüm sayılır. Son 48 saatteki bir eşitleme her etkin bağlantıdaki her hesabı okuyana kadar audience_not_read nedeniyle unknown; izleme olguları bilinmediğinde de olağan izleme olgusu nedenleriyle unknown.",
  "settings.refLifecycleFactsLastWatchedByAnyoneAtValue":
    "Herhangi bir hesabın en son oynatmasının RFC3339 zaman damgası; kimse oynatmadıysa never_watched nedeniyle absent; bir oynatmanın kayıtlı zamanı yoksa play_time_missing (sezonlar ve diziler için episode_play_time_missing), hesapların tümü okunmadıysa audience_not_read nedeniyle unknown",
  "settings.lifecyclePreviewFacts": "Kuralın okuduğu olgular",
  "uiText.tables": "Tablolar",
  "uiText.table": "Tablo",
  "uiText.rows": "Satırlar",
  "uiText.restoreWarnings": "Geri yükleme uyarıları",
  "uiText.libraryTitle": "Kitaplık yapımı",
  "uiText.sizeGiBOptional": "Boyut (GiB, isteğe bağlı)",
  "uiText.inputsChangedResultIsStale": "Girdiler değişti; sonuç eskidi.",
  "uiText.incompleteScoringPreview": "Eksik puanlama önizlemesi",
  "uiText.thisResultIncludesEvaluationErrorsSoItCannotDetermineDownloadAdmission":
    "Bu sonuç değerlendirme hataları içeriyor, bu yüzden indirmenin kabul edilip edilmeyeceğini belirleyemez.",
  "uiText.profile": "Profil:",
  "uiText.context": "Bağlam:",
  "uiText.tags": "Etiketler:",
  "uiText.evaluationErrors": "Değerlendirme hataları",
  "uiText.createAnIntegrationAPIKeyInWeaver":
    "Weaver'da bir entegrasyon API anahtarı oluşturun:",
  "uiText.openWeaverSecuritySettings": "Weaver güvenlik ayarlarını açın",
  "uiText.finishTheWeaverURLAboveToGenerateTheLink":
    "bağlantıyı oluşturmak için yukarıdaki Weaver URL'sini tamamlayın.",
  "uiText.discoveringProwlarrIndexers":
    "Prowlarr indeksleyicileri keşfediliyor…",
  "uiText.sponsor": "Sponsor ol",
  "uiText.social": "Sosyal",
  "uiText.kbps": "kbps",
  "uiText.forced": "[Zorunlu]",
  "uiText.default": "[Varsayılan]",
  "uiText.matchFilesToEpisodesOrSeriesMoviesFor":
    "Dosyaları bölümlerle veya dizi filmleriyle eşleştirin:",
  "uiText.openDownloadClientsSettings": "İndirme istemcisi ayarlarını aç",
  "uiText.thisDownloadContainsArchivesExtractThemBeforeMappingMediaFiles":
    "Bu indirme arşivler içeriyor. Medya dosyalarını eşlemeden önce onları açın.",
  "uiText.extractArchivesPreview": "Arşivleri aç ve önizle",
  "uiText.theVideoFilesInThisDownloadDoNotHaveARecognizedExtension":
    "Bu indirmedeki video dosyalarının tanınan bir uzantısı yok.",
  "uiText.queueing": "Kuyruğa alınıyor...",
  "uiText.more": "daha",
  "uiText.noSubs": "Altyazı yok",
  "uiText.mON": "Takip",
  "uiText.oAuthApplications": "OAuth uygulamaları",
  "uiText.jellyfinPluginOAuth": "Jellyfin eklentisi OAuth",
  "uiText.createAStandaloneOAuthClientForTheJellyfinPluginThisDoesNotRequireAJellyfinMediaServerConnectionOrAccountLinking":
    "Jellyfin eklentisi için bağımsız bir OAuth istemcisi oluşturun. Bu, bir Jellyfin medya sunucusu bağlantısı veya hesap bağlama gerektirmez.",
  "uiText.oAuthClient": "OAuth istemcisi:",
  "uiText.automaticAccountLinking": "Otomatik hesap bağlama:",
  "uiText.accountLinkingCannotUseThisPublicURL":
    "Hesap bağlama bu genel URL'yi kullanamaz:",
  "uiText.thePluginStillSignsInItGrantsLibraryAccessOnlyUntilThisIsFixed":
    "Eklenti yine de oturum açar; bu düzeltilene kadar yalnızca kitaplık erişimi verir.",
  "uiText.moreThanOneOAuthClientIsRegisteredAsTheJellyfinPluginDeleteAllButOneBeforeThePluginSignsIn":
    "Jellyfin eklentisi olarak birden fazla OAuth istemcisi kayıtlı. Eklenti oturum açmadan önce biri dışında tümünü silin.",
  "uiText.thisClientHasNoCallbackURLRegisteredEditItToAddThePluginCallback":
    "Bu istemcinin kayıtlı geri çağırma URL'si yok. Eklenti geri çağırmasını eklemek için düzenleyin.",
  "uiText.publicJellyfinBaseURL": "Genel Jellyfin temel URL'si",
  "uiText.createJellyfinPluginClient": "Jellyfin eklentisi istemcisi oluştur",
  "uiText.jellyfinPluginOAuthClientReconciliationPending":
    "Jellyfin eklentisi OAuth istemcisi uzlaştırması bekliyor",
  "uiText.retryClientList": "İstemci listesini yeniden dene",
  "uiText.managedApplications": "Yönetilen uygulamalar",
  "uiText.managedByScryer": "Scryer tarafından yönetiliyor",
  "uiText.customApplications": "Özel uygulamalar",
  "uiText.noCustomOAuthApplicationsAreRegistered":
    "Kayıtlı özel OAuth uygulaması yok.",
  "uiText.displayName": "Görünen ad",
  "uiText.hTTPSCallbackURLs": "HTTPS geri çağırma URL'leri",
  "uiText.oneExactHTTPSURLPerLine": "Her satıra tam bir HTTPS URL'si.",
  "uiText.multiFactorAuthentication": "Çok faktörlü kimlik doğrulama",
  "uiText.local": "· yerel",
  "uiText.theSelectedEmbyConnectUserMustBeALocalAdministratorForSetup":
    "Kurulum için seçilen Emby Connect kullanıcısı yerel yönetici olmalıdır.",
  "uiText.embyConnectUsernameOrEmail":
    "Emby Connect kullanıcı adı veya e-posta",
  "uiText.embyServer": "Emby sunucusu",
  "uiText.remote": "· uzak",
  "uiText.allowUsersToSignInThroughEmbyConnect":
    "Kullanıcıların Emby Connect üzerinden oturum açmasına izin ver",
  "uiText.testConnect": "Connect'i sına",
  "uiText.defaultPermissions": "Varsayılan izinler",
  "uiText.allowed": "İzin verildi",
  "uiText.denied": "Reddedildi",
  "uiText.aPIKeys": "API anahtarları",
  "uiText.copyThisKeyNow": "Bu anahtarı şimdi kopyalayın",
  "uiText.forYourSecurityScryerWillNotDisplayItAgain":
    "Güvenliğiniz için Scryer onu bir daha göstermez.",
  "uiText.copyKey": "Anahtarı kopyala",
  "uiText.aPIKeyCreationIsDisabledByTheCurrentSecurityPolicy":
    "API anahtarı oluşturma geçerli güvenlik ilkesiyle devre dışı bırakıldı.",
  "uiText.loadingAPIKeys": "API anahtarları yükleniyor…",
  "uiText.noAPIKeysYet": "Henüz API anahtarı yok.",
  "uiText.expires": "Bitiş",
  "uiText.sponsorButton": "Sponsor düğmesi",
  "uiText.showTheSponsorLinkInTheNavigationFooter":
    "Gezinme alt bilgisinde Sponsor bağlantısını göster.",
  "uiText.connectedApps": "Bağlı uygulamalar",
  "uiText.oAuthIntegrationsAuthorizedToAccessScryerAsYou":
    "Scryer'a sizin adınıza erişme yetkisi verilen OAuth entegrasyonları.",
  "uiText.noConnectedApps": "Bağlı uygulama yok.",
  "uiText.authorized": "Yetki verilme:",
  "uiText.lastUsed": "Son kullanım:",
  "uiText.revoke": "İptal et",
  "uiText.linkEmbyAccount": "Emby hesabını bağla",
  "uiText.verifyAccountSecurity": "Hesap güvenliğini doğrula",
  "uiText.verifyACurrentFactorBeforeManagingPasskeysTOTPOrRecoveryCodes":
    "Geçiş anahtarlarını, TOTP'yi veya kurtarma kodlarını yönetmeden önce geçerli bir faktörü doğrulayın.",
  "uiText.tOTPOrRecoveryCode": "TOTP veya kurtarma kodu",
  "uiText.verifyPassword": "Parolayı doğrula",
  "uiText.verifyWithPasskey": "Geçiş anahtarıyla doğrula",
  "uiText.verifyCode": "Kodu doğrula",
  "uiText.thisAccountHasNoAvailableReauthenticationFactorSignOutAndSignInAgainThenRetryTheAccountSecurityChange":
    "Bu hesabın kullanılabilir bir yeniden kimlik doğrulama faktörü yok. Oturumu kapatıp yeniden açın, ardından hesap güvenliği değişikliğini yeniden deneyin.",
  "uiText.managedByThePackAuthor": "Paket yazarı tarafından yönetiliyor.",
  "uiText.toNotifyAMediaServerIeJellyfinFirstCreateA":
    "Bir medya sunucusunu (ör. Jellyfin) bilgilendirmek için önce şunu oluşturun:",
  "uiText.mediaServerConnection": "medya sunucusu bağlantısı",
  "uiText.enterDetailsManually": "Ayrıntıları elle girin",
  "uiText.bundle": "Paket",
  "uiText.filesystem": "Dosya sistemi",
  "uiText.serviceHealth": "Hizmet sağlığı",
  "uiText.datastore": "Veri deposu",
  "uiText.migration": "Geçiş",
  "uiText.indexerStatsLast24h": "İndeksleyici istatistikleri (son 24 sa)",
  "uiText.countsCoverRequestsScryerSendsProwlarrChildCountsDoNotIncludeRequestsProwlarrMakesInternally":
    "Sayılar Scryer'ın gönderdiği istekleri kapsar. Prowlarr alt sayıları Prowlarr'ın kendi içinde yaptığı istekleri içermez.",
  "uiText.lastQuery": "Son sorgu:",
  "uiText.observedCallsToday": "Bugün gözlemlenen çağrılar:",
  "uiText.since": "(başlangıç:",
  "uiText.observedSince": "Gözlem başlangıcı",
  "uiText.searchRuns": "Arama çalıştırmaları:",
  "uiText.failed": "başarısız)",
  "uiText.providerAPIUsage": "Sağlayıcı API kullanımı:",
  "uiText.providerGrabUsage": "Sağlayıcı alma kullanımı:",
  "uiText.noIndexerActivityInTheLast24Hours":
    "Son 24 saatte indeksleyici etkinliği yok.",
  "uiText.eventsLoaded": "olay yüklendi",
  "uiText.movie": "film",
  "uiText.wantedItem": "Aranan öğe",
  "uiText.confirmItSYou": "Siz olduğunuzu doğrulayın",
  "uiText.completeAnEnrolledAuthenticationFactorToFinishSigningIn":
    "Oturum açmayı bitirmek için kayıtlı bir kimlik doğrulama faktörünü tamamlayın.",
  "uiText.useAnAuthenticatorOrRecoveryCodeInstead":
    "Bunun yerine bir doğrulayıcı veya kurtarma kodu kullanın",
  "uiText.canTUseYourPasskeyContactAnAdministratorToRecoverYourAccount":
    "Geçiş anahtarınızı kullanamıyor musunuz? Hesabınızı kurtarmak için bir yöneticiyle iletişime geçin.",
  "uiText.backToSignIn": "Oturum açmaya dön",
  "uiText.protectYourAccountWithAPasskeyOrAnAuthenticatorApp":
    "Hesabınızı bir geçiş anahtarı veya doğrulayıcı uygulamayla koruyun.",
  "uiText.createAPasskey": "Geçiş anahtarı oluştur",
  "uiText.useAnAuthenticatorAppInstead":
    "Bunun yerine bir doğrulayıcı uygulama kullanın",
  "uiText.keepMeSignedIn": "Oturumumu açık tut",
  "uiText.signInWithEmby": "Emby ile oturum aç",
  "uiText.completingAuthorization": "Yetkilendirme tamamlanıyor…",
  "uiText.scopes": "Kapsamlar",
  "uiText.libraryAccess": "Kitaplık erişimi",
  "uiText.jellyfinAccountLinking": "Jellyfin hesap bağlama",
  "uiText.accountLinkingNotGrantedNoEligibleJellyfinConnection":
    "Hesap bağlama verilmedi: uygun Jellyfin bağlantısı yok.",
  "uiText.retryValidation": "Doğrulamayı yeniden dene",
  "uiText.deny": "Reddet",
  "uiText.isReadyToApply": "uygulanmaya hazır.",
  "uiText.installedRulePacks": "Kurulu kural paketleri",
  "uiText.pack": "Paket",
  "uiText.lastUpdated": "Son güncelleme",
  "uiText.autoUpdate": "Otomatik güncelleme",
  "uiText.available": "kullanılabilir",
  "uiText.updateFailed": "Güncelleme başarısız oldu",
  "uiText.check": "Denetle",
  "uiText.removedUpstream": "Kaynakta kaldırıldı",
  "uiText.serviceIsRestarting": "Hizmet yeniden başlatılıyor…",
  "uiText.noArt": "Görsel yok",
  "uiText.loadingView": "Görünüm yükleniyor…",
  "uiText.loadingLibrary": "Kitaplık yükleniyor...",
  "uiText.checkingYourTitlesAndLibrarySetup":
    "Yapımlarınız ve kitaplık kurulumunuz denetleniyor.",
  "uiText.currentDownload": "Geçerli indirme:",
  "uiText.state": "Durum:",
  "uiText.pageNotFound": "Sayfa bulunamadı",
  "uiText.thePageYouRequestedDoesNotExist": "İstediğiniz sayfa yok.",
  "uiText.goToHome": "Ana sayfaya git",
  "uiText.liveServiceOutput": "Canlı hizmet çıktısı",
  "uiText.buffered": "arabellekte",
  "uiText.line": "Satır",
  "uiText.shown": "gösteriliyor ·",
  "uiText.matching": "eşleşiyor",
  "uiText.noLogsAvailableYet": "Henüz günlük yok.",
  "uiText.thisLegacyTextLogLineHasNoJSONEventPayload":
    "Bu eski metin günlük satırının JSON olay yükü yok.",
  "uiText.aPIExplorerIsUnavailable": "API gezgini kullanılamıyor.",
  "uiText.home": "Ana sayfa",
  "uiText.managedTRaSHGuides": "Yönetilen TRaSH Guides",
  "uiText.scoreOnlyLocalePackFor": "yalnızca puan veren yerel ayar paketi:",
  "routeError.notFoundDetail": "Aradığınız sayfa yok veya taşındı.",
  "routeError.requestFailed": "İstek başarısız oldu",
  "routeError.serverStatus": "Sunucu bir hata döndürdü ({{status}}).",
  "routeError.somethingWrong": "Bir şeyler ters gitti",
  "routeError.unexpected": "Beklenmeyen hata",
  "routeError.unknownDetail":
    "Bu sayfa yüklenirken bilinmeyen bir hata oluştu.",
  "auth.embyConnectMode": "Emby Connect",
  "rules.previewSavedSafety":
    "Yalnızca puanlama önizlemesi. Bu, kuralı kaydetmez, bir indirmeyi kabul etmez veya geçmiş oluşturmaz.",
  "rules.previewDraftSafety":
    "Yalnızca puanlama önizlemesi. Bu, taslağı kaydetmez, bir indirmeyi kabul etmez veya geçmiş oluşturmaz.",
  "uiAttr.18_and_over": "18 yaş ve üzeri",
  "uiAttr.My_Indexer": "İndeksleyicim",
  "uiAttr.Select_provider": "Sağlayıcı seçin",
  "uiAttr.My_Download_Client": "İndirme istemcim",
  "uiAttr.Social_links": "Sosyal bağlantılar",
  "uiAttr.Cancel_import": "İçe aktarmayı iptal et",
  "uiAttr.This_stops_the_queued_or_active_import_Source_files_are_preserved_and_only_temporary_import_output_is_removed":
    "Bu, kuyruktaki veya süren içe aktarmayı durdurur. Kaynak dosyalar korunur ve yalnızca geçici içe aktarma çıktısı kaldırılır.",
  "uiAttr.Calendar_monitoring_filter": "Takvim takip filtresi",
  "uiAttr.Calendar_media_types": "Takvim medya türleri",
  "uiAttr.Refresh_requests": "İstekleri yenile",
  "uiAttr.Request_filters": "İstek filtreleri",
  "uiAttr.Level": "Düzey",
  "uiAttr.Filter_log_text": "Günlük metnini filtreleyin...",
  "uiAttr.App": "Uygulama",
  "uiAttr.Replace_in_progress_download": "Süren indirme değiştirilsin mi?",
  "uiAttr.API_explorer": "API gezgini",
  "uiAttr.Search_movies_shows_and_anime": "Film, dizi ve anime arayın",
  "uiAttr.Library_title": "Kitaplık yapımı",
  "uiAttr.Episode": "Bölüm",
  "uiAttr.Unknown": "Bilinmiyor",
  "uiAttr.New_API_key": "Yeni API anahtarı",
  "uiAttr.e_g_Home_automation": "ör. Ev otomasyonu",
  "uiAttr.Expires": "Bitiş",
  "uiAttr.Revoke_API_key": "API anahtarı iptal edilsin mi?",
  "uiAttr.Copy_Jellyfin_plugin_callback_URL":
    "Jellyfin eklentisi geri çağırma URL'sini kopyala",
  "uiAttr.Example_integration": "Örnek entegrasyon",
  "uiAttr.Enabled": "Etkin",
  "uiAttr.Disabling_immediately_revokes_all_existing_grants_and_tokens_for_this_application":
    "Devre dışı bırakmak bu uygulamanın mevcut tüm izinlerini ve belirteçlerini hemen iptal eder.",
  "uiAttr.Delete_OAuth_application": "OAuth uygulaması silinsin mi?",
  "uiAttr.Deleting_this_application_immediately_revokes_its_existing_OAuth_grants_and_tokens_This_cannot_be_undone":
    "Bu uygulamayı silmek mevcut OAuth izinlerini ve belirteçlerini hemen iptal eder. Bu geri alınamaz.",
  "uiAttr.Copy_OAuth_client_ID": "OAuth istemci kimliğini kopyala",
  "uiAttr.Current_password": "Geçerli parola",
  "uiAttr.TOTP_or_recovery_code": "TOTP veya kurtarma kodu",
  "uiAttr.Restrict_API_keys_to_system_settings_users":
    "API anahtarlarını sistem ayarları kullanıcılarıyla sınırla",
  "uiAttr.Require_MFA_for_Emby_login": "Emby girişi için MFA iste",
  "uiAttr.Show_Sponsor_button": "Sponsor düğmesini göster",
  "uiAttr.Permissions": "İzinler",
  "uiAttr.Block_releases_over_100_GiB": "100 GiB üzerindeki sürümleri engelle",
  "uiAttr.My_Webhook": "Webhook'um",
  "uiAttr.Installed_rule_packs": "Kurulu kural paketleri",
  "uiAttr.Apply_rule_pack_update": "Kural paketi güncellemesini uygula",
  "uiAttr.Uninstall_rule_pack": "Kural paketini kaldır",
  "uiAttr.Select_a_server": "Bir sunucu seçin",
  "uiAttr.Preparing_authorization": "Yetkilendirme hazırlanıyor",
  "uiAttr.Granted_scopes": "Verilen kapsamlar",
  "uiAttr.Authenticator_or_recovery_code": "Doğrulayıcı veya kurtarma kodu",
  "uiAttr.Enter_a_code_from_your_authenticator_app_or_a_recovery_code":
    "Doğrulayıcı uygulamanızdan bir kod veya bir kurtarma kodu girin.",
  "catalog.summary.movie": "{{formattedCount}} yapım",
  "catalog.summary.movies": "{{formattedCount}} yapım",
  "catalog.summary.series": "{{formattedCount}} dizi",
  "catalog.summary.anime": "{{formattedCount}} anime",
  "requests.queueTitle": "İstek kuyruğu",
  "requests.type.label": "İstek türü",
  "requests.type.all": "Tüm türler",
  "requests.type.title": "Yapım istekleri",
  "requests.type.reports": "Kötü medya bildirimleri",
  "requests.type.report": "Kötü medya bildirimi",
  "requests.loadOlderReports": "Daha eski bildirimleri yükle",
  "requests.noMatchingQueueItems": "Bu filtrelerle eşleşen kuyruk öğesi yok.",
  "requests.myTitle": "İsteklerim",
  "requests.status.dismissed": "Kapatıldı",
  "label.movie": "Film",
  "label.all": "Tümü",
  "calendar.locale": "tr",
  "calendar.today": "Bugün",
  "calendar.month": "Ay",
  "calendar.week": "Hafta",
  "calendar.type.anime": "Anime",
  "calendar.type.movie": "Film",
  "calendar.type.series": "Dizi",
  "calendar.seasonEpisode": "Sezon {{season}}, Bölüm {{episode}}",
  "calendar.episode": "Bölüm {{episode}}",
  "calendar.library": "Kitaplık: {{library}}",
  "calendar.typeLabel": "Tür: {{type}}",
  "calendar.notMonitored": "(Takip edilmiyor)",
  "calendar.dateAtTime": "{{date}}, {{time}}",
  "oauth.ui.OAuth_application_updated": "OAuth uygulaması güncellendi.",
  "oauth.ui.OAuth_application_created": "OAuth uygulaması oluşturuldu.",
  "oauth.ui.Enter_a_valid_public_HTTPS_Jellyfin_base_URL":
    "Geçerli bir genel HTTPS Jellyfin temel URL'si girin.",
  "oauth.ui.Multiple_custom_OAuth_clients_use_this_exact_Jellyfin_callback_Remove_duplicates_before_continuing":
    "Birden fazla özel OAuth istemcisi tam olarak bu Jellyfin geri çağırmasını kullanıyor. Devam etmeden önce yinelenenleri kaldırın.",
  "oauth.ui.Jellyfin_plugin_OAuth_client_is_already_configured":
    "Jellyfin eklentisi OAuth istemcisi zaten yapılandırılmış.",
  "oauth.ui.The_create_result_is_uncertain_Reloading_OAuth_applications_before_another_create_is_allowed":
    "Oluşturma sonucu belirsiz. Yeni bir oluşturmaya izin verilmeden önce OAuth uygulamaları yeniden yükleniyor.",
  "oauth.ui.Jellyfin_plugin_OAuth_client_created":
    "Jellyfin eklentisi OAuth istemcisi oluşturuldu.",
  "oauth.ui.OAuth_application_deleted_and_its_grants_revoked":
    "OAuth uygulaması silindi ve izinleri iptal edildi.",
  "oauth.ui.reconciling_the_created_client":
    "oluşturulan istemci uzlaştırılıyor",
  "oauth.ui.ambiguous_multiple_custom_clients_use_this_exact_callback_remove_duplicates_before_continuing":
    "belirsiz: birden fazla özel istemci tam olarak bu geri çağırmayı kullanıyor; devam etmeden önce yinelenenleri kaldırın",
  "oauth.ui.not_configured_for_this_callback":
    "bu geri çağırma için yapılandırılmadı",
  "oauth.ui.ambiguous_more_than_one_eligible_Jellyfin_connection_matches_this_public_URL":
    "belirsiz: bu genel URL ile birden fazla uygun Jellyfin bağlantısı eşleşiyor",
  "oauth.ui.connection_status_unavailable": "bağlantı durumu kullanılamıyor",
  "oauth.ui.enter_a_public_HTTPS_URL_to_check_connection_binding":
    "bağlantı bağını denetlemek için genel bir HTTPS URL'si girin",
  "oauth.ui.requires_exactly_one_enabled_Jellyfin_connection_with_linking_an_API_key_and_this_exact_public_URL":
    "bağlama, API anahtarı ve tam olarak bu genel URL'ye sahip tam olarak bir etkin Jellyfin bağlantısı gerektirir",
  "oauth.ui.Enter_a_public_HTTPS_URL_to_derive_the_exact_callback":
    "Tam geri çağırmayı türetmek için genel bir HTTPS URL'si girin.",
  "oauth.ui.Uses_Scryer_s_built_in_native_callback_policy":
    "Scryer'ın yerleşik yerel geri çağırma ilkesini kullanır.",
  "oauth.ui.Register_an_application": "Bir uygulama kaydet",
  "oauth.ui.Save_application": "Uygulamayı kaydet",
  "oauth.ui.Create_application": "Uygulama oluştur",
  "oauth.ui.Delete_application": "Uygulamayı sil",
  "rules.template.freeleech-bonus.title": "Freeleech sürümleri öne çıkar",
  "rules.template.freeleech-bonus.description":
    "Torznab indeksleyicilerinden gelen freeleech sürümlere 500 puan ekle",
  "rules.template.halfleech-bonus.title": "Half-leech sürümleri öne çıkar",
  "rules.template.halfleech-bonus.description":
    "Half-leech (%50 indirme) sürümlerine 200 puan ekle",
  "rules.template.well-seeded-bonus.title":
    "Çok gönderenli torrentleri tercih et",
  "rules.template.well-seeded-bonus.description":
    "10 veya daha fazla göndereni olan sürümleri öne çıkar, 3'ten az olanlara ceza ver. Sayılar, sürüm bulunduğunda veya alındığında indeksleyicinin listelediği sayılardır",
  "rules.template.block-exe-torrents.title": ".exe torrent yok",
  "rules.template.block-exe-torrents.description":
    "Başlığında çalıştırılabilir dosya uzantısı geçen torrentlere ağır ceza ver",
  "rules.template.prefer-web-dl.title": "WEBRip yerine WEB-DL tercih et",
  "rules.template.prefer-web-dl.description":
    "WEB-DL kaynaklı sürümlere 100 puan ekle",
  "rules.template.prefer-hevc.title": "HEVC tercih et",
  "rules.template.prefer-hevc.description":
    "HEVC sürümlerine 100 puan ekle ve 4K'da x264'e 200 puan ceza ver",
  "rules.template.size-limits.title":
    "Küçük sürümleri tercih et, aşırı büyüklere ceza ver",
  "rules.template.size-limits.description":
    "5 GiB altındaki sürümleri öne çıkar; 100 GiB üzerine -10000 uygula",
  "rules.template.prefer-atmos-audio.title": "Atmos sesi tercih et",
  "rules.template.prefer-atmos-audio.description":
    "Atmos sürümlerine küçük bir bonus, Atmos olmadığında hafif bir ceza ekle",
  "rules.template.release-group-scores.title": "Sürüm gruplarını tercih et",
  "rules.template.release-group-scores.description":
    "Listelediğiniz gruplardan gelen sürümleri öne çıkar; bunun yerine ceza vermek için negatif puan kullanın",
  "rules.template.block-old-releases.title": "1 yıldan eski sürümlere ceza ver",
  "rules.template.block-old-releases.description":
    "Bulunduğunda veya alındığında 365 günden eski olan sürümlere ağır ceza ver. Yaş almada dondurulur, bu yüzden bir dosya kitaplıkta durarak asla eskimez. Yaşı bilinmeyen bir sürüme ceza verilmez",
  "rules.template.block-obfuscated-retagged.title":
    "Gizlenmiş veya yeniden etiketlenmiş sürümlere ceza ver",
  "rules.template.block-obfuscated-retagged.description":
    "Normalleştirilmiş gizleme veya yeniden etiketleme işaretleri olan sürümlere ağır ceza ver",
  "rules.template.block-hardcoded-subs.title": "Gömülü altyazılara ceza ver",
  "rules.template.block-hardcoded-subs.description":
    "Gömülü (görüntüye yakılmış) altyazılı sürümlere ağır ceza ver",
  "rules.category.All": "Tümü",
  "rules.category.Torrent": "Torrent",
  "rules.category.Quality": "Kalite",
  "rules.category.Size": "Boyut",
  "rules.category.Audio": "Ses",
  "rules.category.Groups": "Gruplar",
  "rules.category.Penalties": "Cezalar",
  "jobs.builtin.LibraryScanMovies.name": "Kitaplık taraması: Filmler",
  "jobs.builtin.LibraryScanMovies.description":
    "Film kitaplığını tara ve eksik film dosyalarını içe aktar.",
  "jobs.builtin.LibraryScanSeries.name": "Kitaplık taraması: Diziler",
  "jobs.builtin.LibraryScanSeries.description":
    "Dizi kitaplığını tara ve bölüm dosyalarını uzlaştır.",
  "jobs.builtin.LibraryScanAnime.name": "Kitaplık taraması: Anime",
  "jobs.builtin.LibraryScanAnime.description":
    "Anime kitaplığını tara ve bölüm dosyalarını uzlaştır.",
  "jobs.builtin.BackgroundLibraryRefreshMovies.name":
    "Arka plan kitaplık yenilemesi: Filmler",
  "jobs.builtin.BackgroundLibraryRefreshMovies.description":
    "Yeni bulunan klasörler veya dosyalar için hafif film kitaplığı yenilemesi.",
  "jobs.builtin.BackgroundLibraryRefreshSeries.name":
    "Arka plan kitaplık yenilemesi: Diziler",
  "jobs.builtin.BackgroundLibraryRefreshSeries.description":
    "Yeni klasörleri ve eklenen dosya değişikliklerini bulan hafif dizi yenilemesi.",
  "jobs.builtin.BackgroundLibraryRefreshAnime.name":
    "Arka plan kitaplık yenilemesi: Anime",
  "jobs.builtin.BackgroundLibraryRefreshAnime.description":
    "Yeni klasörleri ve eklenen dosya değişikliklerini bulan hafif anime yenilemesi.",
  "jobs.builtin.ProwlarrSync.name": "Prowlarr eşitlemesi",
  "jobs.builtin.ProwlarrSync.description":
    "Etkin yönetilen Prowlarr üst öğelerini eşitle ve alt indeksleyicileri uzlaştır.",
  "jobs.builtin.RssSync.name": "RSS eşitlemesi",
  "jobs.builtin.RssSync.description":
    "Etkin indeksleyicilerden RSS akışlarını çek ve yeni sürümleri değerlendir.",
  "jobs.builtin.SubtitleSearch.name": "Altyazı araması",
  "jobs.builtin.SubtitleSearch.description":
    "Takip edilen medya için eksik altyazıları ara.",
  "jobs.builtin.PluginRegistryRefresh.name": "Eklenti kataloğu yenilemesi",
  "jobs.builtin.PluginRegistryRefresh.description":
    "Kurulu eklenti kataloğunun üst verisini yenile.",
  "jobs.builtin.Housekeeping.name": "Bakım",
  "jobs.builtin.Housekeeping.description":
    "Eskimiş kayıtları temizle ve süresi dolmuş yapıtları sil.",
  "jobs.builtin.HealthChecks.name": "Sağlık denetimleri",
  "jobs.builtin.HealthChecks.description":
    "Yapılandırılmış sistem sağlık denetimlerini çalıştır.",
  "jobs.builtin.AutoBackup.name": "Otomatik yedekleme",
  "jobs.builtin.AutoBackup.description":
    "Günlük bir yedek anlık görüntüsü oluştur ve en yeni başarılı otomatik yedekleri tut.",
  "jobs.builtin.PendingReleaseProcessing.name": "Bekleyen sürüm işleme",
  "jobs.builtin.PendingReleaseProcessing.description":
    "Uyumluluk işi; bekleyen sürümler RSS eşitlemesi sırasında yeniden değerlendirilir.",
  "jobs.builtin.StagedNzbPrune.name": "Hazırlanan NZB temizliği",
  "jobs.builtin.StagedNzbPrune.description":
    "Süresi dolmuş hazırlanan NZB yapıtlarını temizle.",
  "jobs.builtin.FullHashBackfill.name": "Tam sağlama doldurma",
  "jobs.builtin.FullHashBackfill.description":
    "Yinelenen algılama ve taşıma doğrulamasının karşılaştıracak bir şeyi olsun diye eksik tam dosya içerik sağlamalarını yavaşça hesapla.",
  "jobs.builtin.DiscoverySync.name": "Keşif eşitlemesi",
  "jobs.builtin.DiscoverySync.description":
    "Yerel keşif güncelliğini değerlendir ve SMG keşif anlık görüntülerini yenile.",
  "jobs.builtin.ArtworkEncoding.name": "Görsel kodlama",
  "jobs.builtin.ArtworkEncoding.description":
    "Bekleyen görselleri gece kodla; Şimdi çalıştır gece penceresini geçersiz kılar.",
  "jobs.builtin.TitleImageCacheRefresh.name":
    "Yapım görseli önbellek yenilemesi",
  "jobs.builtin.TitleImageCacheRefresh.description":
    "Uzak görsel URL'lerini SMG'den yenile ve yerel olarak işlenen yapım görsellerini yeniden oluştur.",
  "jobs.builtin.TitleDeletion.name": "Yapım silme",
  "jobs.builtin.TitleDeletion.description": "Seçili yapımları katalogdan sil.",
  "jobs.builtin.LibraryDeletion.name": "Kitaplık silme",
  "jobs.builtin.LibraryDeletion.description":
    "Bir kitaplığı sil ve yapımlarını katalogdan kaldır, dosyaları diskte bırak.",
  "jobs.builtin.TitleRename.name": "Yapım yeniden adlandırma",
  "jobs.builtin.TitleRename.description":
    "Seçili yapımların dosyalarını yeniden adlandır.",
  "jobs.builtin.MediaFileRescore.name": "Dosya puanlarını yenile",
  "jobs.builtin.MediaFileRescore.description":
    "Seçili dosyaları geçerli puanlama kurallarına göre değerlendir.",
  "jobs.builtin.MediaFileDeletion.name": "Medya dosyası silme",
  "jobs.builtin.MediaFileDeletion.description":
    "Bir medya dosyasını diskten ve katalogdan sil.",
  "jobs.builtin.RecycleBinRestore.name": "Geri dönüşüm kutusundan geri yükleme",
  "jobs.builtin.RecycleBinRestore.description":
    "Geri dönüşüme gönderilmiş bir dosyayı kitaplığına geri yükle.",
  "jobs.builtin.RecycleBinPurge.name": "Geri dönüşüm kutusunu boşaltma",
  "jobs.builtin.RecycleBinPurge.description":
    "Seçili geri dönüşüm dosyalarını kalıcı olarak sil.",
  "jobs.builtin.AcquisitionSearch.name": "Edinim araması",
  "jobs.builtin.AcquisitionSearch.description":
    "Seçili aranan/yükseltme kapsamları üzerinde etkileşimli edinim araması.",
  "jobs.builtin.ReleaseGrab.name": "Sürüm alma",
  "jobs.builtin.ReleaseGrab.description":
    "Yöneticinin seçtiği bir sürümü arka planda bir indirme istemcisine ver.",
  "jobs.builtin.ApplicationUpgrade.name": "Uygulama yükseltmesi",
  "jobs.builtin.ApplicationUpgrade.description":
    "İmzalı bir uygulama yükseltmesini indir, doğrula ve uygula.",
  "jobs.builtin.LifecycleRuleEvaluation.name":
    "Yaşam döngüsü kuralı değerlendirmesi",
  "jobs.builtin.LifecycleRuleEvaluation.description":
    "İstek kiralarını zamanında başlat ve sonlandır. Her yaşam döngüsü kuralı kendi zamanlamasıyla değerlendirilir; bunu şimdi çalıştırmak her etkin kuralı değerlendirir ve asla bir eylem yürütmez.",
  "jobs.builtin.MediaServerSignalSync.name": "Medya sunucusu sinyal eşitlemesi",
  "jobs.builtin.MediaServerSignalSync.description":
    "Etkin medya sunucusu bağlantılarındaki doğrulanmış bağlı hesapların oynatıldı durumunu oku ve normalleştirilmiş izleme sinyalleri olarak sakla.",
  "jobs.builtin.ListSync.name": "Liste eşitlemesi",
  "jobs.builtin.ListSync.description":
    "Vadesi gelen liste aboneliklerini oku, ardından yapımlarını her listenin ayarlarına göre ekle, iste veya kaydet.",
  "jobs.builtin.LocationOperation.name": "Konum işlemi",
  "jobs.builtin.LocationOperation.description":
    "Yapım içeriğini ve katalog yerleşimini kökler veya kitaplıklar arasında taşı.",
  "jobs.builtin.ExternalRuleImport.name": "Dış kural içe aktarma",
  "jobs.builtin.ExternalRuleImport.description":
    "Sonarr veya Radarr özel biçimlerini ya da Maintainerr kural gruplarını devre dışı kurallar olarak içe aktar.",
  "jobs.builtin.DownloadImport.name": "İndirme içe aktarma",
  "jobs.builtin.DownloadImport.description":
    "Tamamlanmış bir indirmeyi kitaplığına içe aktar.",
  "jobs.builtin.ManualImport.name": "Elle içe aktarma",
  "jobs.builtin.ManualImport.description":
    "Elle içe aktarmada seçilen dosyaları içe aktar.",
  "jobs.builtin.WantedWalk.name": "Aranan taraması",
  "jobs.builtin.WantedWalk.description":
    "Vadesi gelen aranan öğeler için indeksleyicilerde ara.",
  "jobs.builtin.PosterOverlayReconcile.name": "Afiş kaplaması geçişi",
  "jobs.builtin.PosterOverlayReconcile.description":
    "Güvenlik denetimi. Her afiş kaplamasını yapımına ve kitaplığına göre güncelle.",
  "jobs.builtin.MediaServerPlaybackReconcile.name":
    "Medya sunucusu oynatma uzlaştırması",
  "jobs.builtin.MediaServerPlaybackReconcile.description":
    "Kitaplık yapımlarını ve bölümlerini her medya sunucusundaki öğeleriyle eşleştir.",
  "jobs.builtin.TitleHydration.name": "Yapım üst verisi yenilemesi",
  "jobs.builtin.TitleHydration.description":
    "Vadesi gelen yapımların üst verisini çek.",
  "jobs.builtin.BackupRestore.name": "Yedekten geri yükleme",
  "jobs.builtin.BackupRestore.description":
    "Yüklenen bir yedeği denetle veya sonraki yeniden başlatmada bu kurulumun verilerinin yerini alacak şekilde hazırla.",
  "jobs.builtin.InteractiveReleaseSearch.name": "Etkileşimli arama",
  "jobs.builtin.InteractiveReleaseSearch.description":
    "İndeksleyicilerde tek bir yapımın sürümlerini veya yazılan bir sorguyu ara.",
  "jobs.builtin.ExternalImportWarmup.name": "İçe aktarma kaynağını okuma",
  "jobs.builtin.ExternalImportWarmup.description":
    "Bir içe aktarmadan önce Sonarr, Radarr veya Prowlarr'dan yapımları ve ayarları oku.",
  "jobs.builtin.Transcode.name": "Dönüştürme",
  "jobs.builtin.Transcode.description":
    "Bir medya dosyasını bir dönüştürme profiliyle yeniden kodla.",
  "jobs.builtin.CustomJob.name": "Özel iş",
  "jobs.builtin.CustomJob.description":
    "Kullanıcı tanımlı bir betiği kendi zamanlamasıyla çalıştır.",
  "jobs.builtinText.Manual_only": "Yalnızca elle",
  "jobs.builtinText.Every_2_hours": "2 saatte bir",
  "jobs.builtinText.Every_6_hours": "6 saatte bir",
  "jobs.builtinText.Every_8_hours": "8 saatte bir",
  "jobs.builtinText.Every_12_hours": "12 saatte bir",
  "jobs.builtinText.Every_24_hours": "24 saatte bir",
  "jobs.builtinText.Every_15_minutes": "15 dakikada bir",
  "jobs.builtinText.Every_hour": "Her saat",
  "jobs.builtinText.Daily_at_configured_local_time":
    "Her gün, yapılandırılan yerel saatte",
  "jobs.builtinText.Dynamic_discovery_evaluator_with_daily_backstop":
    "Günlük güvence çalıştırmalı dinamik keşif değerlendiricisi",
  "jobs.builtinText.Every_30_minutes_02_00_06_00_host_local_time":
    "30 dakikada bir, ana makinenin yerel saatiyle 02:00–06:00",
  "jobs.builtinText.Re_evaluated_during_RSS_sync":
    "RSS eşitlemesi sırasında yeniden değerlendirilir",
  "jobs.builtinText.Scheduler_paced_per_indexer_15_minute_target":
    "Zamanlayıcı indeksleyici başına hız ayarlar (15 dakika hedef)",
  "jobs.builtinText.Based_on_subtitle_settings_interval":
    "Altyazı ayarlarındaki aralığa göre",
  "jobs.builtinText.Based_on_overlay_sync_settings_03_00_09_00_host_local_time":
    "Kaplama eşitleme ayarlarına göre, ana makinenin yerel saatiyle 03:00–09:00",
  "jobs.builtinText.Encode_pending_artwork_Run_now_overrides_the_nightly_window_Waiting_for_pending_artwork":
    "Bekleyen görselleri kodla. Şimdi çalıştır gece penceresini geçersiz kılar. Bekleyen görseller bekleniyor.",
  "providerConfig.Known_provider": "Bilinen sağlayıcı",
  "providerConfig.Base_URL": "Temel URL",
  "providerConfig.API_Key": "API anahtarı",
  "providerConfig.API_key": "API anahtarı",
  "providerConfig.API_Path": "API yolu",
  "providerConfig.API_path": "API yolu",
  "providerConfig.Host": "Ana makine",
  "providerConfig.Hostname": "Ana makine adı",
  "providerConfig.Port": "Bağlantı noktası",
  "providerConfig.Username": "Kullanıcı adı",
  "providerConfig.Password": "Parola",
  "providerConfig.Category": "Kategori",
  "providerConfig.Categories": "Kategoriler",
  "providerConfig.Tags": "Etiketler",
  "providerConfig.Priority": "Öncelik",
  "providerConfig.Default": "Varsayılan",
  "providerConfig.Custom": "Özel",
  "providerConfig.None": "Yok",
  "providerConfig.Timeout": "Zaman aşımı",
  "providerConfig.Request_timeout": "İstek zaman aşımı",
  "providerConfig.Use_SSL": "SSL kullan",
  "providerConfig.Verify_SSL": "SSL'yi doğrula",
  "providerConfig.Verify_SSL_certificate": "SSL sertifikasını doğrula",
  "providerConfig.URL_Base": "URL tabanı",
  "providerConfig.URL_base": "URL tabanı",
  "providerConfig.URL_Path": "URL yolu",
  "providerConfig.Download_directory": "İndirme dizini",
  "providerConfig.Completed_directory": "Tamamlananlar dizini",
  "providerConfig.Polling_interval": "Yoklama aralığı",
  "providerConfig.Rate_limit": "Hız sınırı",
  "providerConfig.Search_limit": "Arama sınırı",
  "providerConfig.Page_size": "Sayfa boyutu",
  "providerConfig.Proxy": "Proksi",
  "providerConfig.Enable_RSS": "RSS'yi etkinleştir",
  "providerConfig.Enable_search": "Aramayı etkinleştir",
  "providerConfig.Seed_ratio": "Gönderim oranı",
  "providerConfig.Seed_time": "Gönderim süresi",
  "providerConfig.Minimum_seeders": "En az gönderen",
  "providerConfig.about": "Hakkında: {{label}}",
  "providerConfig.browse": "Göz at: {{label}}",
  "providerConfig.select": "Seç: {{label}}",
  "jobs.artworkWindow":
    "Her gün ana makinenin yerel saatiyle {{start}}–{{end}}; ana makinede şu an {{clock}}",
  "uiAttr.Replace_download": "İndirmeyi değiştir",
  "uiAttr.Keep_current": "Geçerliyi koru",
  "uiAttr.Revoke_key": "Anahtarı iptal et",
  "uiAttr.Cancel": "İptal",
  "uiAttr.All": "Tümü",
  "uiAttr.Global": "Genel",
  "uiAttr.Apply_update": "Güncellemeyi uygula",
  "uiAttr.Uninstall": "Kaldır",
  "uiAttr.Back": "Geri",
  "permissions.MANAGE_USERS": "Kullanıcıları yönet",
  "permissions.MANAGE_PERMISSIONS": "İzinleri yönet",
  "permissions.MANAGE_SYSTEM_SETTINGS": "Sistem ayarlarını yönet",
  "permissions.MANAGE_CATALOG_SETTINGS": "Katalog ayarlarını yönet",
  "permissions.MANAGE_LISTS": "Listeleri yönet",
  "permissions.VIEW": "Görüntüle",
  "permissions.MANAGE_TITLES": "Yapımları yönet",
  "permissions.RESOLVE_IMPORTS": "İçe aktarmaları çöz",
  "permissions.MANAGE_LIBRARY": "Kitaplığı yönet",
  "permissions.REQUEST": "İstek yap",
  "permissions.AUTO_APPROVE_REQUESTS": "İstekleri otomatik onayla",
  "permissions.MANAGE_SUBTITLES": "Altyazıları yönet",
  "permissions.selectAll": "Tümünü seç",
  "permissions.unselectAll": "Tüm seçimleri kaldır",
  "permissions.facet.MOVIE": "Film",
  "permissions.facet.SERIES": "Dizi",
  "permissions.facet.ANIME": "Anime",
  "apiKeys.ui.Revoked": "İptal edildi",
  "apiKeys.ui.Expired": "Süresi doldu",
  "apiKeys.ui.Policy_disabled": "İlke gereği devre dışı",
  "apiKeys.ui.Active": "Etkin",
  "apiKeys.ui.Enter_a_name_for_this_API_key":
    "Bu API anahtarı için bir ad girin.",
  "apiKeys.ui.API_key_copied": "API anahtarı kopyalandı",
  "apiKeys.ui.Copy_API_key": "API anahtarını kopyala",
  "apiKeys.ui.30_days": "30 gün",
  "apiKeys.ui.90_days": "90 gün",
  "apiKeys.ui.1_year": "1 yıl",
  "apiKeys.ui.Never": "Asla",
  "apiKeys.ui.Creating": "Oluşturuluyor…",
  "apiKeys.ui.Create_API_key": "API anahtarı oluştur",
  "apiKeys.ui.Revoking": "İptal ediliyor…",
  "apiKeys.ui.Revoke": "İptal et",
  "jobs.artworkWait.nightly":
    "Bekleyen görselleri kodla. Şimdi çalıştır gece penceresini geçersiz kılar. Gece penceresi bekleniyor.",
  "jobs.artworkWait.scan":
    "Bekleyen görselleri kodla. Şimdi çalıştır gece penceresini geçersiz kılar. Kitaplık taramaları bekleniyor.",
  "auth.mfaVerify": "Doğrula",
  "auth.mfaVerifying": "Doğrulanıyor",
  "oauth.authorizeClient": "Yetki ver: {{name}}",
  "oauth.authorizeIntegration": "Entegrasyona yetki ver",
  "oauth.ui.ready": "hazır",
  "oauth.ui.exactCallback": "Tam geri çağırma: {{url}}",
  "oauth.ui.editApplication": "Düzenle: {{name}}",
  "apiKeys.ui.Action": "Eylem",
  "apiKeys.ui.Managed": "Yönetilen",
  "apiKeys.ui.Actor": "Eylemi yapan",
  "apiKeys.ui.Created": "Oluşturulma",
  "apiKeys.ui.Last_used": "Son kullanım",
  "apiKeys.ui.revokeDescription":
    "“{{label}}” hemen çalışmayı bırakacak. Bu geri alınamaz.",
  "routeError.serverStatusText":
    "Sunucu bir hata döndürdü ({{status}} {{statusText}}).",
  "routeError.technicalDetails": "Teknik ayrıntılar",
  "routeError.retry": "Yeniden dene",
  "mediaFile.bitDepthValue": "{{depth}} bit",
  "qualityProfile.decisionOrder": "Karar sırası",
  "qualityProfile.decisionOrderInfo":
    "İki sürüm de bu profili geçtiğinde Scryer bu adımları yukarıdan başlayarak denetler. Onları ayıran ilk adım karar verir. Puan her zaman en son karar verir.",
  "qualityProfile.decisionGateQualityTier": "Kalite düzeyi",
  "qualityProfile.decisionGateQualityTierDescription":
    "Bu profilin kalite tercihinde daha üst sırada olan düzeydeki sürüm kazanır.",
  "qualityProfile.decisionGateRevision": "PROPER/REPACK",
  "qualityProfile.decisionGateRevisionDescription":
    "Aynı düzey ve sürüm grubu içinde daha yeni bir PROPER veya REPACK kazanır.",
  "qualityProfile.decisionGatePreferredLanguage": "Tercih edilen dil",
  "qualityProfile.decisionGatePreferredLanguageDescription":
    "Sesi kitaplığın tercih edilen ses dillerinde daha üst sırada olan sürüm kazanır.",
  "qualityProfile.decisionGateOptionalLanguages": "İsteğe bağlı diller",
  "qualityProfile.decisionGateOptionalLanguagesDescription":
    "Kitaplığın isteğe bağlı ses dillerinden daha fazlasını taşıyan sürüm kazanır.",
  "qualityProfile.decisionGateUnknown": "Tanınmayan adım ({{value}})",
  "qualityProfile.decisionGateUnknownDescription":
    "Web uygulamasının bu sürümü bu adımı tanımıyor. Olduğu yerde kalır.",
  "qualityProfile.decisionGateScore": "Puan",
  "qualityProfile.decisionGateScoreDescription":
    "Daha yüksek puan kazanır. Puan her zaman son adımdır.",
  "qualityProfile.decisionScoreLocked": "Her zaman son",
  "qualityProfile.decisionStepRemove": "Karar sırasından kaldır: {{value}}",
  "qualityProfile.decisionStepAdd": "Karar sırasına ekle: {{value}}",
  "qualityProfile.decisionAvailableSteps": "Kullanılmayan adımlar",
  "qualityProfile.decisionAllStepsInUse": "Tüm adımlar kullanılıyor.",
  "qualityProfile.decisionWarningTierAbsent":
    "Kalite düzeyi adımı olmadan daha düşük düzeyli bir sürüm daha yüksek düzeyli bir dosyanın yerini alabilir ve kalite sınırı düzeyi uygulanmaz. Yükseltme aramasını yalnızca puan sınırı durdurur; puan sınırı da yoksa profil bir dosyası olduğunda karşılanmış sayılır.",
  "qualityProfile.decisionNoteTierBelowLanguage":
    "Bir dil adımı kalite düzeyinden önce geliyor, bu yüzden tercih edilen bir dildeki daha düşük düzeyli bir sürüm daha yüksek düzeyli bir dosyanın yerini alabilir.",
  "qualityProfile.decisionNoteRevisionAbsent":
    "PROPER/REPACK adımı olmadan PROPER ve REPACK sürümler otomatik öncelik almaz. Puanlama kuralları yine de onları ödüllendirebilir.",
  "qualityProfile.decisionNoteLanguageGates":
    "Dil adımları yalnızca kitaplıkta tercih edilen veya isteğe bağlı ses dilleri ayarlıysa etkili olur.",
  "qualityProfile.cutoffTierNotApplicable":
    "Karar sırasında kalite düzeyi adımı olmadan uygulanmaz.",
  "error.reason.INTERFACE_QUALITY_PROFILE_DECISION_PIPELINE_DUPLICATE_GATE":
    "Her adım bir kalite profilinin karar sırasında yalnızca bir kez yer alabilir.",
  "qualityProfile.decidedBy": "Karar veren: {{step}}",
  "qualityProfile.cutoffScore": "Puan sınırı",
  "qualityProfile.cutoffScoreInfo":
    "Diskteki dosya bu puana ulaştığında profil yükseltme aramayı bırakır. Puan sınırı istemiyorsanız boş bırakın.",
  "qualityProfile.cutoffScorePlaceholder": "Puan sınırı yok",
  "qualityProfile.decisionStepDrag":
    "Yeniden sıralamak için sürükleyin: {{value}}",
  "qualityProfile.decisionStepMoveUp": "Yukarı taşı: {{value}}",
  "qualityProfile.decisionStepMoveDown": "Aşağı taşı: {{value}}",
  "ruleOutput.lifecycle.add_tags": "Etiket ekle",
  "ruleOutput.lifecycle.remove_tags": "Etiketleri kaldır",
  "ruleOutput.lifecycle.set_quality_profile": "Kalite profilini değiştir",
  "ruleOutput.lifecycle.monitor": "Takip et",
  "ruleOutput.lifecycle.search": "Ara",
  "ruleOutput.lifecycle.fetch_subtitles": "Altyazıları getir",
  "ruleOutput.lifecycle.move_to_library": "Kitaplığa taşı",
  "ruleOutput.lifecycle.move_to_root": "Kök klasöre taşı",
  "ruleOutput.lifecycle.unmonitor": "Takibi bırak",
  "ruleOutput.lifecycle.delete_files": "Dosyaları sil",
  "ruleOutput.lifecycle.delete_title": "Yapımı ve dosyaları sil",
  "ruleOutput.lifecycle.notify": "Bildir",
  "ruleOutput.lifecycle.monitor_season": "Sezonu takip et",
  "ruleOutput.lifecycle.fetch_season_subtitles": "Sezon altyazılarını getir",
  "ruleOutput.lifecycle.unmonitor_season": "Sezonun takibini bırak",
  "ruleOutput.lifecycle.delete_season_files": "Sezon dosyalarını sil",
  "ruleOutput.lifecycle.notify_season": "Sezon hakkında bildir",
  "ruleOutput.lifecycle.monitor_episode": "Bölümü takip et",
  "ruleOutput.lifecycle.fetch_episode_subtitles": "Bölüm altyazılarını getir",
  "ruleOutput.lifecycle.unmonitor_episode": "Bölümün takibini bırak",
  "ruleOutput.lifecycle.delete_episode_files": "Bölüm dosyalarını sil",
  "ruleOutput.lifecycle.notify_episode": "Bölüm hakkında bildir",
  "ruleOutput.lifecycle.transcode": "Dönüştür",
  "ruleOutput.lifecycle.transcode.keep": "Özgünü koru",
  "ruleOutput.lifecycle.transcode.replace": "Özgünün yerine koy",
  "ruleOutput.lifecycle.transcode_keep": "Dönüştür, özgünü koru",
  "ruleOutput.lifecycle.transcode_replace": "Dönüştür, özgünün yerine koy",
  "ruleOutput.lifecycle.transcode_season_keep": "Sezonu dönüştür, özgünü koru",
  "ruleOutput.lifecycle.transcode_season_replace":
    "Sezonu dönüştür, özgünün yerine koy",
  "ruleOutput.lifecycle.transcode_episode_keep": "Bölümü dönüştür, özgünü koru",
  "ruleOutput.lifecycle.transcode_episode_replace":
    "Bölümü dönüştür, özgünün yerine koy",
  "ruleSubject.lifecycle.title": "Yapım",
  "ruleSubject.lifecycle.season": "Sezon",
  "ruleSubject.lifecycle.episode": "Bölüm",
  "ruleOutput.lifecycle.notify.placeholder": "Bildirim metni",
  "ruleOutput.request.approve": "Onayla",
  "ruleOutput.request.deny": "Reddet",
  "ruleOutput.request.manual": "İnceleme için beklet",
  "ruleOutput.request.set_quality_profile": "Kalite profili",
  "ruleOutput.request.set_lease_days": "Kira",
  "ruleOutput.request.set_lease_days.placeholder":
    "Gün sayısı veya sonsuza dek tutmak için 0",
  "ruleOutput.request.set_monitor": "Takip",
  "ruleOutput.request.set_monitor_seasons": "Takip edilen sezonlar",
  "ruleOutput.request.set_monitor_seasons.placeholder":
    "Virgülle ayrılmış sezon numaraları",
  "ruleOutput.request.set_required_audio_languages": "Zorunlu ses dilleri",
  "ruleOutput.request.set_preferred_audio_languages":
    "Tercih edilen ses dilleri",
  "ruleOutput.request.disable_quality_profiles": "Kalite profillerini kapat",
  "ruleOutput.request.add_tags": "Etiket ekle",
  "ruleOutput.request.notify": "Bildir",
  "ruleOutput.request.mark_bad": "Dosyayı kötü olarak işaretle",
  "ruleOutput.request.reject_report": "Bildirimi reddet",
  "ruleOutput.request.notify.placeholder": "Bildirim metni",
  "ruleOutput.request.reasons": "Neden kodları",
  "ruleOutput.request.reasons.placeholder": "Her satıra bir neden kodu",
  "settings.proxyReachThrough": "Erişim yolu",
  "settings.proxyReachThroughHelp":
    "Scryer bu çözücüye isteklerini seçilen aktarım proksisi veya tüneli üzerinden gönderir. Doğrudan seçeneği çözücüye Scryer'ın kendi ağından ulaşır.",
  "error.reason.INTEGRATION_PROXY_REACH_THROUGH_IS_SOLVER":
    "Bir sınama çözücüsüne başka bir sınama çözücüsü üzerinden ulaşılamaz.",
  "error.reason.INTEGRATION_PROXY_REACH_THROUGH_SELF":
    "Bir sınama çözücüsüne kendisi üzerinden ulaşılamaz.",
  "error.reason.INTEGRATION_PROXY_REACH_THROUGH_NOT_FOUND":
    "Çözücüye ulaşmak için kullanılacak proksi veya tünel bulunamadı.",
  "error.reason.INTEGRATION_PROXY_REACH_THROUGH_DISABLED":
    "Çözücüye ulaşmak için kullanılacak proksi veya tünel devre dışı.",
  "error.reason.INTEGRATION_PROXY_REACH_THROUGH_REQUIRES_SOLVER":
    "Başka bir proksi üzerinden yalnızca bir sınama çözücüsüne ulaşılabilir.",
  "error.reason.INTEGRATION_PROXY_CONFIG_REACHED_THROUGH_BY_SOLVERS":
    "Bir veya daha fazla sınama çözücüsüne bu proksi üzerinden ulaşılıyor. Önce onları değiştirin.",
  "tours.onboarding.welcome.title": "Scryer'a hoş geldiniz",
  "tours.onboarding.welcome.body":
    "Scryer filmlerinizi, dizilerinizi ve animelerinizi bulur, indirir ve düzenler. İşte kısa bir tur; istediğiniz zaman atlayabilirsiniz.",
  "tours.onboarding.search.title": "Her şeyde arayın",
  "tours.onboarding.search.body":
    "Her yerden bir yapım, ayar veya eylem bulun. Aramayı klavyeden açmak için ⌘K veya Ctrl+K tuşlarına basın.",
  "tours.onboarding.libraries.title": "Kitaplıklarınız",
  "tours.onboarding.libraries.body":
    "Filmlerin, dizilerin ve animelerin her birinin bir kitaplığı var: neyiniz olduğu, neyin eksik olduğu ve neyin yolda olduğu.",
  "tours.onboarding.discover.title": "Keşfedin ve isteyin",
  "tours.onboarding.discover.body":
    "Kitaplıklarınızdan çıkarılan önerilere göz atın, bir yapım isteyin ve her isteği İstekler'den takip edin.",
  "tours.onboarding.lists.title": "Listeler",
  "tours.onboarding.lists.body":
    "Trakt gibi sağlayıcılardan veya Plex izleme listenizden listeleri takip edin. Scryer onları eşitli tutar ve yapımlarını sizin için ekler veya ister.",
  "tours.onboarding.activity.title": "Etkinlik",
  "tours.onboarding.activity.body":
    "Gerçekleştikleri anda indirmeler ve içe aktarmalar, ayrıca sizden karar bekleyen her şey.",
  "tours.onboarding.indexers.title": "İndeksleyiciler ve indirme istemcileri",
  "tours.onboarding.indexers.body":
    "Scryer'ın sürüm bulmak için en az bir indeksleyiciye ve onları çekmek için bir indirme istemcisine ihtiyacı var. İndirme istemcileri menüdeki bir sonraki öğedir.",
  "tours.onboarding.qualityProfiles.title": "Kalite profilleri",
  "tours.onboarding.qualityProfiles.body":
    "Kalite profili bir yapımın hangi kalitelerde olabileceğini ve Scryer'ın daha iyi bir sürüm aramayı ne zamana kadar sürdüreceğini belirler.",
  "tours.onboarding.rules.title": "Kurallar",
  "tours.onboarding.rules.body":
    "Kurallar sürümleri puanlar; böylece Scryer istediklerinizi tercih eder ve istemediklerinizi geçer.",
  "tours.onboarding.mediaServers.title": "Medya sunucuları",
  "tours.onboarding.mediaServers.body":
    "Scryer neleri izlediğinizi bilsin diye Jellyfin / Silo, Plex veya Emby'yi bağlayın. Scryer bir şey içe aktardığında sunucunuzun yenilenmesi için o sunucunun eklentisini Eklentiler'den de kurun.",
  "tours.onboarding.notifications.title": "Bildirimler",
  "tours.onboarding.notifications.body":
    "Almalar, içe aktarmalar ve ilgi gerektiren her şey hakkında istediğiniz yerde haberdar olun. Hizmetleri bu Eklentiler tepsisinden ekleyin. Jellyfin / Silo, Plex ve Emby de burada: sunucunuz, Medya sunucuları altında zaten bağlı olsa bile, içe aktarmadan sonra yalnızca eklentisi bu tepsiden kurulduğunda yenilenir.",
  "tours.onboarding.plugins.title": "Eklentiler",
  "tours.onboarding.plugins.body":
    "Eklentiler indeksleyiciler, indirme istemcileri ve bildirim hizmetleri ekler. Onları buradan kurun ve güncelleyin.",
  "tours.release0234.welcome.title": "Scryer 0.23.4'teki yenilikler",
  "tours.release0234.welcome.body":
    "Bu sürümdeki başlıca yeniliklere hızlı bir bakış. İstediğiniz zaman atlayabilirsiniz.",
  "tours.release0234.qualityProfiles.title":
    "Bir yapımı birden fazla kalitede tutun",
  "tours.release0234.qualityProfiles.body":
    "Bir kitaplık artık birkaç kalite profilinin her biri için bir dosya tutabilir; örneğin aynı yapımın 4K ve 1080p sürümleri. Bunları burada, Ek kalite profilleri altında ekleyin.",
  "tours.release0234.filters.title": "Kaydedebileceğiniz filtreler",
  "tours.release0234.filters.body":
    "Koşullardan bir filtre oluşturup sonrası için kaydedin. Kayıtlı filtreler kataloglarınızda, Keşfet, Aranan, Takvim ve Geçmiş sayfalarında çalışır.",
  "tours.release0234.overlays.title": "Afiş kaplamaları",
  "tours.release0234.overlays.body":
    "Scryer afişlerinize kalite rozetleri çizebilir ve bunları medya sunucularınıza gönderebilir. Kitaplıkları ve şablonları buradan seçin.",
  "tours.release0234.jobs.title": "Uzun işler Etkinlik'te",
  "tours.release0234.jobs.body":
    "Taramalar, taşımalar, dönüştürmeler ve diğer uzun işler çalışırken indirmelerinizin üzerinde görünür. Başarısız olan iş, siz kapatana kadar orada kalır.",
  "tours.release0234.notifications.title": "Bildirimler tek yerde",
  "tours.release0234.notifications.body":
    "Zil, kapattığınız mesajları saklar ve arka planda hâlâ çalışan görevleri gösterir.",
  "tours.stepOf": "Adım {{current}} / {{total}}",
  "tours.skip": "Turu atla",
  "tours.back": "Geri",
  "tours.next": "İleri",
  "tours.done": "Bitti",
  "tours.searchInvitation": "Şimdi sıra sizde. Bir şey arayın.",
  "tours.sampleNotification.title": "Bu bir test bildirimi",
  "tours.sampleNotification.body":
    "Kapattığınız iletiler buraya gelir; böylece onları daha sonra okuyabilirsiniz.",
  "tours.saveFailed":
    "Tur ilerlemeniz kaydedilemedi, bu yüzden bu tur yeniden görünebilir.",
  "deletePreview.linkedFilm.heading":
    "Bu film dosyası şunlarla paylaşılıyor: {{names}}.",
  "deletePreview.linkedFilm.anotherTitle": "başka bir yapım",
  "deletePreview.linkedFilm.thisNameOnly": "Yalnızca bu adı kaldır",
  "deletePreview.linkedFilm.thisNameOnlyHint":
    "Adı korunur ve dosya diskte kalır: {{names}}.",
  "deletePreview.linkedFilm.bothNames": "İki adı da kaldır",
  "deletePreview.linkedFilm.bothNamesTitleHint":
    "Kitaplıkta kalan şu yapımın film dosyasını da kaldırır: {{names}}. Dosya diskten silinir.",
  "deletePreview.linkedFilm.bothNamesFileHint":
    "Şu yapımın film dosyasını da siler: {{names}}. İki yapım da kalır.",
  "deletePreview.linkedFilm.otherTitleSummary":
    "{{name}} · {{size}} · dosya: {{count}}",
  "deletePreview.linkedFilm.otherHidden":
    "Diğer yapımın adını kaldıramazsınız, bu yüzden yalnızca bu yapımın adı kaldırılabilir.",
  "deletePreview.linkedFilm.outsideSelection":
    "Bu seçimin dışında {{count}} yapım",
  "title.filmLink.linked": "İki yapım diskte tek bir dosyayı paylaşıyor.",
  "title.filmLink.broken":
    "Bu yapımlar artık diskte tek bir dosyayı paylaşmıyor.",
  "title.filmLink.none": "Her yapımın diskte kendi dosyası var.",
  "title.filmLink.link": "Tek dosya paylaş",
  "title.filmLink.unlink": "Paylaşımı durdur",
  "title.filmLink.linkedStatus": "İki yapım artık tek bir dosyayı paylaşıyor.",
  "title.filmLink.unlinkedStatus":
    "İki yapım artık bir dosya paylaşmıyor. İki ad da kalır.",
  "title.filmLink.addRefused":
    "Film eklendi, ancak dosyası paylaşılmadı: {{reason}}",
  "title.filmLink.addHeading": "Diskte zaten olan bir dosyayı paylaş",
  "title.filmLink.addNone": "Dosya paylaşma",
  "title.filmLink.addShareWith": "Şu yapımın mevcut dosyasını paylaş: {{name}}",
  "title.filmLink.addShareHint":
    "Diskteki tek bir dosya iki yapıma da hizmet eder.",
  "error.reason.FILM_LINK_NOT_SAME_FILM":
    "Bu film, dizi filminin adlandırdığı film değil.",
  "error.reason.FILM_LINK_ALREADY_PAIRED":
    "Bu yapımlardan biri bu film için zaten başka bir girdiyle eşleştirilmiş.",
  "error.reason.FILM_LINK_BOTH_SIDES_HAVE_FILES":
    "İki yapımın da zaten kendi dosyası var.",
  "error.reason.FILM_LINK_AMBIGUOUS_FILES":
    "Bir yapımın bu film için birden fazla dosyası var, bu yüzden hangisinin paylaşılacağı belli değil.",
  "error.reason.FILM_LINK_CROSS_VOLUME":
    "İki yapım, tek bir dosyanın paylaşılamayacağı farklı birimlerde.",
  "error.reason.FILM_LINK_NOT_SUPPORTED":
    "Bu yapımları barındıran disk tek bir dosyayı iki ad arasında paylaşamıyor.",
  "error.reason.FILM_LINK_UNVERIFIABLE":
    "Paylaşılan dosya doğrulanamadı, bu yüzden yeniden kaldırıldı.",
  "error.reason.FILM_LINK_DESTINATION_OCCUPIED":
    "Paylaşılan dosyanın alacağı ad zaten başka bir dosyada.",
  "error.reason.FILM_LINK_PLACEMENT_FAILED": "Dosya paylaşılamadı.",
  "error.reason.FILM_LINK_RECORD_FAILED":
    "Dosya diskte paylaşıldı, ancak kaydı saklanamadı. Yeni ad yerinde bırakıldı.",
  "error.reason.FILM_LINK_OTHER_SIDE_DECLINED":
    "Diğer yapımın kalite profili bu dosyayı kabul etmedi, bu yüzden kendi dosyasını korudu.",
  "error.reason.FILM_LINK_FACET_DISABLED":
    "Diğer yapımın medya türü kapalı, bu yüzden dosyası olduğu gibi bırakıldı.",
  "error.reason.FILM_LINK_MOVED_ACROSS_VOLUMES":
    "Yapımlardan biri başka bir birime taşındı, bu yüzden ikisi artık bir dosya paylaşmıyor.",
  "error.reason.FILM_LINK_NOT_SHARED": "İki ad artık aynı dosyayı tutmuyor.",
  "error.reason.FILM_LINK_DELETE_CHOICE_REQUIRED":
    "Yalnızca bu adı mı yoksa iki adı da mı kaldıracağınızı seçin.",
  "error.reason.FILM_LINK_DELETE_OTHER_PERMISSION_DENIED":
    "İki adı da kaldırmak diğer yapımı da yönetme izni gerektirir.",
  "error.reason.FILM_LINK_SECOND_DELETE_FAILED":
    "İlk ad kaldırıldı, ancak diğer yapımın dosyası korundu.",
  "error.reason.FILM_LINK_OTHER_TITLE_BUSY":
    "Diğer yapım başka bir değişiklikle meşgul. Bittiğinde yeniden deneyin.",
  "error.reason.FILM_LINK_SHARING_UNKNOWN":
    "İki adın tek bir dosyayı tutup tutmadığı anlaşılamadı, bu yüzden hiçbir şey değiştirilmedi.",
  "error.reason.FILM_LINK_PERMISSION_DENIED":
    "Diğer yapımı değiştirme izniniz yok.",
  "error.reason.FILM_LINK_NOT_FOUND": "Diğer yapım veya dosyası artık yok.",
  "error.reason.FILM_LINK_UNEXPECTED_FAILURE":
    "Paylaşılan film dosyası beklenmeyen bir hata nedeniyle işlenemedi.",
  "settings.overlays.showDeletionDates":
    "Yaşam döngüsü silme tarihlerini göster",
  "settings.overlays.showDeletionDatesHelp":
    'Bir yaşam döngüsü kuralının silmek üzere olduğu yapımlar, sezonlar ve bölümler, afiş gönderimi açık medya sunucularında ve Scryer\'da "N gün içinde ayrılıyor" rozeti gösterir. Bir kitaplığın kaplamalarının açık olmasını gerektirmez.',
  "filterBuilder.matchAria": "Değerlendirme koşullarının nasıl birleştiği",
  "filterBuilder.matchAll": "Tümü",
  "filterBuilder.matchAny": "Herhangi biri",
  "filterBuilder.exclude": "Hariç tut",
  "filterBuilder.not": "Değil",
  "filterBuilder.search": "Ara...",
  "filterBuilder.any": "Herhangi",
  "filterBuilder.excludeAria": "Hariç tut: {{label}}",
  "filterBuilder.nothingExcluded": "Hariç tutulan yok",
  "filterBuilder.chipInclude": "Dahil etmek için tıklayın",
  "filterBuilder.chipIncluded": "Dahil; hariç tutmak için tıklayın",
  "filterBuilder.chipExcluded": "Hariç; temizlemek için tıklayın",
  "filterBuilder.legendInclude": "Dahil et",
  "filterBuilder.legendExclude": "Hariç tut",
  "filterBuilder.legendCycle": "Değiştirmek için bir çipe yeniden tıklayın",
  "filterBuilder.removeCondition": "Koşulu kaldır",
  "filterBuilder.atLeast": "en az",
  "filterBuilder.atMost": "en fazla",
  "filterBuilder.exactly": "tam olarak",
  "filterBuilder.between": "arasında",
  "filterBuilder.inNext": "önümüzdeki",
  "filterBuilder.inLast": "son",
  "filterBuilder.notInNext": "önümüzdeki süre dışında",
  "filterBuilder.notInLast": "son süre dışında",
  "filterBuilder.before": "önce",
  "filterBuilder.after": "sonra",
  "filterBuilder.contains": "içerir",
  "filterBuilder.doesNotContain": "içermez",
  "filterBuilder.startsWith": "ile başlar",
  "filterBuilder.doesNotStartWith": "ile başlamaz",
  "filterBuilder.endsWith": "ile biter",
  "filterBuilder.doesNotEndWith": "ile bitmez",
  "filterBuilder.is": "eşittir",
  "filterBuilder.isNot": "eşit değildir",
  "filterBuilder.operatorAria": "Karşılaştırma",
  "filterBuilder.fieldAria": "Alan",
  "filterBuilder.value": "Değer",
  "filterBuilder.maximum": "Üst sınır",
  "filterBuilder.to": "ile",
  "filterBuilder.and": "ile",
  "filterBuilder.days": "gün",
  "filterBuilder.dayCount": "Gün sayısı",
  "filterBuilder.date": "Tarih",
  "filterBuilder.endDate": "Bitiş tarihi",
  "filterBuilder.minimumVotes": "En az oy ekle",
  "filterBuilder.minimumVotesAria": "En az oy",
  "filterBuilder.votesSuffix": "oy ve üzeri",
  "filterBuilder.removeMinimumVotes": "En az oyu kaldır",
  "filterBuilder.unitMinutes": "dk",
  "filterBuilder.yes": "Evet",
  "filterBuilder.no": "Hayır",
  "title.catalogFilters.sectionRatings": "Değerlendirmeler",
  "title.catalogFilters.ratingSource": "Değerlendirme kaynağı",
  "title.catalogFilters.addRating": "Değerlendirme ekle",
  "title.catalogFilters.hideUnrated":
    "Bu değerlendirmeleri olmayan yapımları gizle",
  "title.catalogFilters.legacyMinimumRating":
    "En düşük değerlendirme {{value}}",
  "title.catalogFilters.sectionAbout": "Hakkında",
  "title.catalogFilters.originalLanguage": "Özgün dil",
  "title.catalogFilters.country": "Ülke",
  "title.catalogFilters.studio": "Stüdyo",
  "title.catalogFilters.network": "Kanal",
  "title.catalogFilters.ageRating": "Sertifika",
  "title.catalogFilters.sectionDates": "Tarihler",
  "title.catalogFilters.addDate": "Tarih ekle",
  "title.catalogFilters.dateRelease": "Çıkış",
  "title.catalogFilters.dateDigitalRelease": "Dijital çıkış",
  "title.catalogFilters.dateFirstAired": "İlk yayın",
  "title.catalogFilters.dateEpisodeAired": "Bölüm yayını",
  "title.catalogFilters.dateAdded": "Eklenme",
  "title.catalogFilters.sectionFiles": "Dosyalar",
  "title.catalogFilters.resolution": "Çözünürlük",
  "title.catalogFilters.hdrFormat": "HDR biçimi",
  "title.catalogFilters.audioCodec": "Ses kodeki",
  "title.catalogFilters.sectionLibrary": "Kitaplığımda",
  "title.catalogFilters.qualityProfile": "Kalite profili",
  "title.catalogFilters.minimumAvailability": "En düşük erişilebilirlik",
  "title.catalogFilters.seasonsMonitored": "Takip edilen sezonlar",
  "title.catalogFilters.episodesMonitored": "Takip edilen bölümler",
  "title.catalogFilters.monitoredAll": "Tümü",
  "title.catalogFilters.monitoredSome": "Bazıları",
  "title.catalogFilters.monitoredNone": "Hiçbiri",
  "title.catalogFilters.hasMissingSeason": "Eksik sezonu var",
  "title.catalogFilters.releaseGroup": "Sürüm grubu",
  "title.catalogFilters.sectionNumbers": "Boyutlar ve sayılar",
  "title.catalogFilters.addNumber": "Boyut veya sayı ekle",
  "title.catalogFilters.sizeOnDisk": "Diskteki boyut",
  "title.catalogFilters.averageEpisodeSize": "Ortalama bölüm boyutu",
  "title.catalogFilters.seasonCount": "Sezon sayısı",
  "title.catalogFilters.episodeProgress": "Diskteki bölümler",
  "title.catalogFilters.runtime": "Süre",
  "title.catalogFilters.sectionText": "Metin",
  "title.catalogFilters.addText": "Metin ekle",
  "title.catalogFilters.textTitle": "Başlık",
  "title.catalogFilters.textPath": "Yol",
  "title.catalogFilters.textFileName": "Dosya adı",
  "savedFilters.mine": "Kayıtlı filtrelerim",
  "savedFilters.manage": "Yönet",
  "savedFilters.loadFailed": "Kayıtlı filtreler yüklenemedi.",
  "savedFilters.none": "Kayıtlı filtre yok",
  "savedFilters.defaultMarker": "Varsayılan",
  "savedFilters.save": "Filtreyi kaydet",
  "savedFilters.saveTitle": "Bu filtreleri kaydet",
  "savedFilters.saveHint":
    "Kayıtlı filtrelerinizi, oturum açtığınız her cihazda yalnızca siz görebilirsiniz.",
  "savedFilters.namePlaceholder": "Filtre adı",
  "savedFilters.openWithThis": "Bu kataloğu bu filtrelerle aç",
  "savedFilters.keepView": "Geçerli görünümü ve sıralamayı koru",
  "savedFilters.unsaved": "Bu filtrelerde kaydedilmemiş değişiklikler var.",
  "savedFilters.update": "Güncelle",
  "savedFilters.saveAsNew": "Yeni olarak kaydet",
  "savedFilters.revert": "Geri al",
  "savedFilters.saveFailed": "Filtre kaydedilemedi.",
  "savedFilters.title": "Kayıtlı filtreler",
  "savedFilters.description":
    "Herhangi bir sayfada kaydettiğiniz filtreler. Her biri, koşullarını kullanabilen her sayfada çalışır. Onları yalnızca siz görebilirsiniz.",
  "savedFilters.restoreLast":
    "Bir kataloğun varsayılan filtresi yoksa onu en son kullandığım filtreler ve sıralamayla yeniden aç",
  "savedFilters.restoreFailed": "Ayar kaydedilemedi.",
  "savedFilters.conditionCount": "Koşullar: {{count}}",
  "savedFilters.noConditions": "Koşul yok",
  "savedFilters.keepsView": "Görünümü ve sıralamayı korur",
  "savedFilters.rename": "Yeniden adlandır",
  "savedFilters.renameAria": "Kayıtlı filtre adı",
  "savedFilters.confirmDelete": "Filtreyi sil",
  "savedFilters.defaultFailed": "Varsayılan filtre değiştirilemedi.",
  "savedFilters.deleteFailed": "Filtre silinemedi.",
  "savedFilters.empty":
    "Henüz kayıtlı filtreniz yok. Herhangi bir sayfadaki filtre panelinden bir tane kaydedin.",
  "error.reason.INTERFACE_FILTER_CONDITIONS_TOO_MANY":
    "Bu filtrede bir filtrenin izin verdiğinden fazla koşul veya değer var.",
  "error.reason.INTERFACE_FILTER_CONDITION_VALUE_TOO_LONG":
    "Bir filtre değeri çok uzun.",
  "error.reason.INTERFACE_FILTER_RATING_SOURCE_UNKNOWN":
    "Listeden bir değerlendirme kaynağı seçin.",
  "error.reason.INTERFACE_FILTER_CONDITION_RANGE_INVALID":
    "Bu filtredeki sayıları denetleyin: her birinin bir değeri olmalı, hiçbiri negatif olamaz ve bir aralık düşükten yükseğe gitmelidir.",
  "error.reason.INTERFACE_FILTER_DATE_INVALID":
    "Bu filtredeki tarihleri denetleyin: her birinin geçerli bir tarihi veya gün sayısı olmalı ve bir aralık eskiden yeniye gitmelidir.",
  "error.reason.SETTINGS_SAVED_FILTER_NAME_REQUIRED":
    "Kayıtlı filtre için bir ad girin.",
  "error.reason.SETTINGS_SAVED_FILTER_NAME_TOO_LONG":
    "Kayıtlı filtre adı çok uzun.",
  "error.reason.SETTINGS_SAVED_FILTER_NAME_TAKEN":
    "Burada bu adda kayıtlı bir filtreniz zaten var.",
  "error.reason.SETTINGS_SAVED_FILTER_LIMIT_REACHED":
    "Burada izin verilen en fazla kayıtlı filtre sayısına ulaştınız. Yenisini kaydetmek için birini silin.",
  "error.reason.SETTINGS_SAVED_FILTER_NOT_FOUND":
    "Bu kayıtlı filtre artık yok.",
  "error.reason.SETTINGS_SAVED_FILTER_TOO_LARGE":
    "Bu filtre kaydedilemeyecek kadar büyük.",
  "error.reason.SETTINGS_SAVED_FILTER_INVALID":
    "Bu filtrenin içeriği geçerli olmadığı için kaydedilemedi.",
  "filterBuilder.listIncomplete":
    "Bu liste eksik: yalnızca ilk 2.000 değer gösteriliyor.",
  "title.catalogFilters.unknownProfile": "Bilinmeyen profil",
  "savedFilters.unreadable":
    "Scryer'ın daha yeni bir sürümüyle kaydedilmiş; burada uygulanamaz.",
  "discovery.originalTitle": "Özgün başlık",
  "savedFilters.openDiscoverWithThis": "Keşfet'i bu filtrelerle aç",
  "pageFilters.button": "Filtreler",
  "pageFilters.clearAll": "Tümünü temizle",
  "pageFilters.sectionItem": "Öğe",
  "pageFilters.itemType": "Öğe türü",
  "pageFilters.itemMovie": "Film",
  "pageFilters.itemEpisode": "Bölüm",
  "pageFilters.itemSpecial": "Özel bölüm",
  "pageFilters.sectionEntry": "Girdi",
  "pageFilters.entryKind": "Girdi türü",
  "pageFilters.kindSeriesPremiere": "Dizi prömiyeri",
  "pageFilters.kindSeasonPremiere": "Sezon prömiyeri",
  "pageFilters.kindSeasonFinale": "Sezon finali",
  "pageFilters.kindSpecial": "Özel bölüm",
  "pageFilters.episodeTitle": "Bölüm başlığı",
  "pageFilters.sectionEvent": "Olay",
  "pageFilters.startedBy": "Başlatan",
  "pageFilters.actorUser": "Kullanıcı",
  "pageFilters.actorAnonymous": "Anonim",
  "pageFilters.actorSystem": "Sistem",
  "pageFilters.eventTime": "Olay zamanı",
  "pageFilters.addEventTime": "Olay zamanı ekle",
  "savedFilters.openPageWithThis": "Bu sayfayı bu filtrelerle aç",
  "savedFilters.notApplicable":
    "Bu filtre yalnızca burada göremediğiniz medya türlerini kapsıyor.",
  "error.reason.INTERFACE_FILTER_BLANK": "Filtre girdileri boş olamaz.",
  "title.catalogFilters.minimumAge": "En düşük yaş",
  "title.catalogFilters.certificationLevel": "Sertifika düzeyi",
  "unit.years": "yıl",
  "filterBuilder.choose": "Seçin",
  "savedFilters.skippedHere": "Burada uygulanmayan koşullar: {{count}}",
  "savedFilters.savedOn": "Kaydedildiği sayfa: {{page}}",
  "savedFilters.defaultFor": "Varsayılan olduğu yer:",
  "error.reason.IMPORT_DISC_TITLE_UNCLEAR":
    "Disk, başlıklarından hangisinin film olduğunu belirtmiyor. Elle içe aktarmada inceleyin.",
  "error.reason.IMPORT_DISC_STREAMS_UNCLEAR":
    "Filmin ses ve altyazı parçaları diskin her kısmında aynı değil ya da biri aktarılamıyor. Elle içe aktarmada inceleyin.",
  "error.reason.IMPORT_DISC_SCRAMBLED":
    "Disk hâlâ kopya korumalı, bu yüzden okunamıyor.",
  "error.reason.IMPORT_DISC_NAVIGATION_INCOMPLETE":
    "Diskin dizini veya oynatma listelerinden biri eksik ya da okunamıyor.",
  "error.reason.IMPORT_DISC_MULTI_ANGLE":
    "Bu diskteki filmin birden fazla kamera açısı var. Elle içe aktarmada inceleyin.",
  "error.reason.IMPORT_DISC_BDJ_UNRESOLVED":
    "Bu disk başlıklarını Java programlarından başlatıyor, bu yüzden film otomatik olarak bulunamıyor. Elle içe aktarmada inceleyin.",
  "error.reason.IMPORT_DISC_STILL_OR_INTERACTIVE":
    "Bu diskteki tek uzun başlıklar bir durağan görüntüde duruyor ya da giriş bekliyor.",
  "error.reason.IMPORT_DISC_FORMAT_UNSUPPORTED":
    "Bu disk bir Blu-ray değil. Yalnızca Blu-ray diskler film dosyasına dönüştürülebilir.",
  "error.reason.IMPORT_DISC_REMUX_QUEUED":
    "Disk bir film dosyasına dönüştürülüyor. İçe aktarma bittiğinde devam eder.",
  "error.reason.IMPORT_DISC_NO_REMUX_POLICY":
    "Yapımın kalite profilinin dönüştürme profili yok, bu yüzden disk film dosyasına dönüştürülemiyor. Kalite profilinde bir tane seçin ya da Elle içe aktarmada inceleyin.",
  "error.reason.IMPORT_DISC_TRANSCODING_DISABLED":
    "Bu indirme bir disk klasörü ve bu sunucuda dönüştürme kapalı, bu yüzden film dosyasına dönüştürülemiyor. İndirme inceleme için saklanıyor.",
  "error.reason.IMPORT_DISC_SEAM_UNALIGNED":
    "Bu diskteki filmin bir kısmı klibinden temiz biçimde kesilemiyor. Elle içe aktarmada inceleyin.",
  "error.reason.IMPORT_DISC_LAYOUT_TOO_LARGE":
    "Bu diskteki film, Scryer'ın tek bir kaynak olarak okuyabileceğinden daha fazla parçaya bölünmüş. Elle içe aktarmada inceleyin.",
  "error.reason.IMPORT_DISC_DOLBY_VISION_UNCLEAR":
    "Bu diskin filminde Dolby Vision var, ancak Scryer hangi akışın onu taşıdığını belirleyemiyor, bu yüzden disk kopyalanmadı. Elle içe aktarmada inceleyin.",
  "error.reason.IMPORT_DISC_DOLBY_VISION_NEEDS_REMUX":
    "Bu diskteki filmde Dolby Vision var ve başlığın dönüştürme profili onu kaybeder: yalnızca sesi dönüştürür ya da videoyu Dolby Vision'ı taşıyamayan ayarlarla kodlar. SVT-AV1 veya libaom ile 10 bit AV1 ya da x265 ile 10 bit HEVC kodlayan bir dönüştürme profili, yalnızca kopyalayan bir profil seçin veya Elle içe aktarmada inceleyin.",
  "error.reason.IMPORT_QUALITY_PROFILE_NOT_ON_TITLE":
    "Bu yapımda o kalite profili yok veya bu yapım için kapalı.",
  "error.reason.IMPORT_DESTINATION_OTHER_QUALITY_PROFILE":
    "Dosyanın hedefi bu yapımın başka bir kalite profili için zaten tutuluyor, bu yüzden bu indirme elle içe aktarmayı bekliyor.",
  "error.reason.IMPORT_DISC_OTHER_TITLE_QUEUED":
    "Bu indirmenin başka bir başlığı bu içe aktarma için zaten film dosyasına dönüştürülüyor. Bu seçim kullanılmadı: kopyalamanın bitmesini bekleyin ya da iptal edin, sonra yeniden seçin.",
  "error.reason.IMPORT_DISC_TITLE_ALREADY_PLACED":
    "Bu indirmenin diski kitaplığa zaten bir film dosyası yerleştirdi, bu yüzden ondan başka bir başlık kopyalanmaz. Kitaplıktaki dosya korunur.",
  "error.reason.IMPORT_INCUMBENT_PLACED_BY_THIS_DOWNLOAD":
    "Bu indirme bu filmi zaten kitaplığa yerleştirdi, bu yüzden diskinden kopyalanan başlık yeniden içe aktarılmadı. Kitaplıktaki dosya korundu.",
  "error.reason.IMPORT_INCUMBENT_OTHER_QUALITY_PROFILE":
    "Bunun yerini alacağı kitaplık dosyası bu yapımın başka bir kalite profili için tutuluyor, bu yüzden yerinde bırakıldı.",
  "error.reason.PROFILE_SLOTS_KEY_MISMATCH":
    "Bu, bu yapımın başka bir kalite profiline ait. Sayfayı yeniden yükleyip yeniden deneyin.",
  "error.reason.ACQUISITION_WANTED_ITEM_OTHER_TITLE":
    "Bu aranan öğe başka bir yapıma ait. Sayfayı yeniden yükleyip yeniden deneyin.",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_ADDED_PROFILE_REFERENCES":
    "Bu kalite profili kaldırılamaz, çünkü bir kitaplık onu ana kalite profilinin yanına ekliyor veya bir yapım onun altında dosya tutuyor.",
  "error.reason.INTERFACE_RELEASE_SEARCH_QUALITY_PROFILE_UNSUPPORTED":
    "Bu arama bir kalite profili seçemez. Bunun yerine etkileşimli aramayı kullanın.",
  "error.reason.LIBRARY_TEMPLATE_QUALITY_PROFILE_TOKEN_AFTER_DOT":
    "Yeniden adlandırma şablonu {quality_profile} belirtecini veya onu içeren isteğe bağlı grubu doğrudan bir noktanın arkasına koyuyor. Bunun yerine önüne bir boşluk veya tire koyun.",
  "error.reason.LIBRARY_TEMPLATE_QUALITY_PROFILE_TOKEN_REQUIRED":
    "Bu kitaplık kalite profilleri ekliyor, bu yüzden yeniden adlandırma şablonu {quality_profile} içermelidir. Belirteci şablona ekleyin, ardından yeniden kaydedin.",
  "error.reason.LOCATION_CONFLICT_SPANS_QUALITY_PROFILES":
    "Bu dosyalar yapımın farklı kalite profilleri için tutuluyor, bu yüzden aralarından tek bir birincil dosya seçilemez.",
  "error.reason.LOCATION_MERGE_QUALITY_PROFILE_NOT_ON_DESTINATION":
    "Birleştirme, hedef yapımın kitaplığının eklemediği bir kalite profili için tutulan dosyalar getirecek. Önce o kalite profilini hedef kitaplığa ekleyin.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_DESTINATION_OCCUPIED":
    "Bu dosyanın o kalite profili altında alacağı ad diskte zaten başka bir dosyada.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_FILE_CHANGED":
    "Dosya taşınırken değişti, bu yüzden hiçbir şey taşınmadı. Yeniden deneyin.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_PROFILE_NOT_ON_TITLE":
    "Bu yapımda o kalite profili yok veya bu yapım için kapalı.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_RENAME_FAILED":
    "Dosya yeniden adlandırılamadı. Dosya olduğu gibi bırakıldı.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_RENAME_REFUSED":
    "O kalite profili altında dosya için bir ad planlanamadı. Kitaplığın yeniden adlandırma şablonunu denetleyin.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_SAME_PROFILE":
    "Dosya zaten o kalite profili için tutuluyor.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_SECOND_ROOT_UNSUPPORTED":
    "O kalite profili dosyalarını başka bir kök klasörde tutuyor ve oraya dosya taşımak henüz desteklenmiyor.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_SHARED_FILM_FILE":
    "Bu dosya başka bir yapımın bağlı filmiyle paylaşılıyor, bu yüzden başka bir kalite profiline taşınamaz.",
  "error.reason.PROFILE_SLOTS_DUPLICATE_PROFILE":
    "Bu kitaplık o kalite profilini zaten ekliyor.",
  "error.reason.PROFILE_SLOTS_INVALID_KEY":
    "O kalite profili bulunamadı. Sayfayı yeniden yükleyip yeniden deneyin.",
  "error.reason.PROFILE_SLOTS_LIBRARY_NOT_FOUND": "Kitaplık bulunamadı.",
  "error.reason.PROFILE_SLOTS_MAIN_KEY_NOT_ADDED":
    "Ana kalite profili burada değiştirilemez.",
  "error.reason.PROFILE_SLOTS_REPLACEMENT_OTHER_PROFILE":
    "Yerine geçecek dosya, yerini alacağı dosyadan farklı bir kalite profili için tutuluyor.",
  "error.reason.PROFILE_SLOTS_SAME_AS_MAIN_PROFILE":
    "Bu zaten kitaplığın ana kalite profili. Farklı birini seçin.",
  "error.reason.PROFILE_SLOTS_SAME_FOLDER_TEMPLATE_LACKS_QUALITY_PROFILE":
    "Her kalite profilinin dosyaları yapımın klasöründe durur, bu yüzden onlara kendi adlarını vermek için yeniden adlandırma şablonu {quality_profile} içermelidir. Belirteci şablona ekleyin, ardından yeniden deneyin.",
  "error.reason.PROFILE_SLOTS_SECOND_ROOT_UNAVAILABLE":
    "Bir kalite profilinin dosyalarını başka bir kök klasörde tutmak henüz kullanılamıyor.",
  "error.reason.PROFILE_SLOTS_TITLE_NOT_FOUND": "Yapım bulunamadı.",
  "error.reason.PROFILE_SLOTS_NOT_ADDED_BY_LIBRARY":
    "Yapımın kitaplığı bu kalite profilini eklemiyor.",
  "error.reason.PROFILE_SLOTS_TITLE_CHOSE_OTHER_PROFILE":
    "Yapım bunun yerine başka bir kalite profili kullanıyor.",
  "error.reason.PROFILE_SLOTS_BULK_TOO_MANY_TITLES":
    "Aynı anda değiştirmek için çok fazla yapım seçildi. Daha az yapım seçip yeniden deneyin.",
  "error.reason.PROFILE_SLOTS_UNKNOWN_KEY":
    "O kalite profili bu yapımın kitaplığına eklenmemiş. Sayfayı yeniden yükleyip yeniden deneyin.",
  "error.reason.PROFILE_SLOTS_UNKNOWN_PROFILE": "O kalite profili artık yok.",
  "qualityProfiles.addedFallback": "Ek kalite profili",
  "qualityProfiles.mainFallback": "Ana kalite profili",
  "qualityProfiles.wanted": "Aranan",
  "qualityProfiles.noFileYet": "Henüz dosya yok.",
  "qualityProfiles.moveAction": "Başka bir kalite profiline taşı",
  "qualityProfiles.import.asDownloaded": "İndirildiği gibi",
  "qualityProfiles.import.fileLabel": "Kalite profili: {{file}}",
  "qualityProfiles.library.addLabel": "Kalite profili ekle",
  "qualityProfiles.library.empty":
    "Ek kalite profili yok. Yapımlar yalnızca ana kalite profili için dosya tutar.",
  "qualityProfiles.library.heading": "Ek kalite profilleri",
  "qualityProfiles.library.help":
    "Bu kitaplıktaki yapımlar, burada eklenen her kalite profili için de yapımın klasöründe ana dosyanın yanında bir dosya tutar. Yeniden adlandırma şablonu {quality_profile} içermelidir.",
  "qualityProfiles.library.loadFailed": "Ek kalite profilleri yüklenemedi.",
  "qualityProfiles.library.profileLabel": "Kalite profili",
  "qualityProfiles.library.remove": "Kaldır: {{name}}",
  "qualityProfiles.library.removeDescription":
    "Yapımlar “{{name}}” profili için aramayı bırakır. Onun aranan öğeleri ve bekleyen sürümleri iptal edilir ve onun için hâlâ süren bir indirme elle içe aktarmayı bekler. Onun için zaten tutulan dosyalar diskte kalır; hiçbir şey silinmez. Daha sonra yeniden eklerseniz bu dosyalar ona yeniden atanmaz.",
  "qualityProfiles.library.removeTitle": "Bu kalite profili kaldırılsın mı?",
  "qualityProfiles.library.saveFailed": "Ek kalite profilleri kaydedilemedi.",
  "qualityProfiles.merge.blockedHeading":
    "Bu dosyalar, hedef yapımın kitaplığının eklemediği bir kalite profili için tutuluyor:",
  "qualityProfiles.merge.planItemBlocked":
    "Hedef yapımın kitaplığının eklemediği bir kalite profili için tutuluyor.",
  "qualityProfiles.merge.unnamedFile": "Adsız dosya",
  "qualityProfiles.move.arrivedAsAdditional":
    "O kalite profilinin zaten birincil dosyası vardı, bu yüzden bu dosya ek olarak tutuluyor.",
  "qualityProfiles.move.confirm": "Taşı",
  "qualityProfiles.move.description":
    "Şu dosyanın hangi kalite profili için tutulacağını seçin: {{file}}. Dosya buna uygun olarak yeniden adlandırılır.",
  "qualityProfiles.move.destination": "Kalite profili",
  "qualityProfiles.move.done":
    "{{file}} artık şu profil için tutuluyor: {{name}}.",
  "qualityProfiles.move.failed": "Dosya taşınamadı.",
  "qualityProfiles.move.leftPrimary":
    "Şu profilin artık birincil dosyası yok: {{name}}.",
  "qualityProfiles.move.nothingDeleted":
    "Hiçbir şey silinmez. Yalnızca bu dosyanın kalite profili ve adı değişir.",
  "qualityProfiles.move.title": "Başka bir kalite profiline taşı",
  "qualityProfiles.refusal.importNotOnTitleNamed":
    "Bu yapımda “{{name}}” kalite profili yok veya bu yapım için kapalı.",
  "qualityProfiles.refusal.moveNotOnTitleNamed":
    "Bu yapımda “{{name}}” kalite profili yok veya bu yapım için kapalı.",
  "qualityProfiles.search.label": "Aranacak kalite profili",
  "qualityProfiles.title.heading": "Kalite profilleri",
  "qualityProfiles.title.help":
    "Bu yapımın hangi eklenmiş kalite profilleri için dosya tutacağını seçin. Ana kalite profili her zaman geçerlidir.",
  "qualityProfiles.title.keepFiles": "Dosya tut: {{name}}",
  "qualityProfiles.title.offConfirm": "Dosya tutmayı bırak",
  "qualityProfiles.title.offDescription":
    "Bu yapım “{{name}}” profili için aramayı bırakır. Yapımın onun için aranan öğeleri ve bekleyen sürümleri iptal edilir ve onun için hâlâ süren bir indirme elle içe aktarmayı bekler. Onun için zaten tutulan dosyalar diskte kalır; hiçbir şey silinmez.",
  "qualityProfiles.title.offTitle": "Dosya tutma bırakılsın mı: {{name}}?",
  "qualityProfiles.title.ownChoice": "Bu yapım için ayarla",
  "qualityProfiles.title.saveFailed": "Kalite profili seçimi kaydedilemedi.",
  "qualityProfiles.title.useLibrary": "Kitaplık ayarını kullan",
  "rename.blocked.qualityProfileNamesUnavailable":
    "Bu yapımın kalite profillerinin adları okunamadı, bu yüzden dosyaları geçerli adlarını korur.",
  "settings.renameFunctionQualityProfileTitle": "Kalite profili",
  "settings.renameQualityProfileGroupDescription":
    "{quality_profile}, bir dosyanın tutulduğu eklenmiş kalite profilinin adıdır ve ana profil için boştur, bu yüzden grup ana dosya adlarından çıkar. Ek kalite profilleri olan kitaplıklar bu belirteci gerektirir.",
  "settings.renameTokenQualityProfile":
    "Kalite profili (yalnızca ek profiller)",
  "wanted.decision.heldForOtherProfile":
    "Başka bir kalite profili için bekletiliyor",
  "notifications.title": "Bildirimler",
  "notifications.titleWithCount": "Bildirimler ({{count}})",
  "notifications.empty": "Burada henüz bir şey yok",
  "notifications.emptyHint":
    "Kapatılan iletiler ve arka plana gönderilen görevler burada görünür.",
  "notifications.background": "Arka planda çalışıyor",
  "notifications.recent": "Son",
  "notifications.clearAll": "Tümünü temizle",
  "transcoding.title": "Dönüştürme",
  "transcoding.unavailable":
    "Dönüştürme, deneysel özellikler açıkken kullanılabilir.",
  "transcoding.disabledByEnvironment":
    "Bu sunucunun barındırıcısı dönüştürmeyi {{variable}} ile kapattı. Scryer içinden açılamaz.",
  "transcoding.refusal.disabledByEnvironment":
    "Dönüştürme, bu sunucuda barındırıcısı tarafından kapatıldı.",
  "transcoding.tab.settings": "Ayarlar",
  "transcoding.tab.profiles": "Profiller",
  "transcoding.managedFfmpeg.title": "Scryer'ın ffmpeg'i",
  "transcoding.managedFfmpeg.help":
    "Scryer, bu makinede dönüştürme çalıştırmak için kendi ffmpeg derlemesini indirebilir. Yalnızca Scryer'ın imzalı ffmpeg sürümleri kurulur ve her biri kullanılmadan önce doğrulanır.",
  "transcoding.managedFfmpeg.unavailable":
    "Bu platform için Scryer'ın ffmpeg derlemesi yapılmıyor.",
  "transcoding.managedFfmpeg.notInstalled": "Kurulu değil.",
  "transcoding.managedFfmpeg.installed": "Kurulu: {{version}}",
  "transcoding.managedFfmpeg.updateAvailable":
    "{{version}} sürümü kullanılabilir.",
  "transcoding.managedFfmpeg.upToDate": "Güncel.",
  "transcoding.managedFfmpeg.lastChecked": "Son denetim: {{time}}.",
  "transcoding.managedFfmpeg.check": "Güncellemeleri denetle",
  "transcoding.managedFfmpeg.install": "ffmpeg {{version}} kur",
  "transcoding.managedFfmpeg.update": "Şu sürüme güncelle: {{version}}",
  "transcoding.managedFfmpeg.installStarted":
    "Scryer'ın ffmpeg'i arka planda kuruluyor.",
  "transcoding.managedFfmpeg.updateStarted":
    "Scryer'ın ffmpeg'i arka planda güncelleniyor.",
  "transcoding.managedFfmpeg.phase.verifying":
    "{{version}} sürümü doğrulanıyor…",
  "transcoding.managedFfmpeg.phase.downloading":
    "{{version}} indiriliyor: {{downloaded}} / {{total}}",
  "transcoding.managedFfmpeg.phase.unpacking": "{{version}} açılıyor…",
  "transcoding.managedFfmpeg.lingering":
    "Scryer'ın durdurduğu bir ffmpeg ({{time}}) sonlanmadı. Sonlanana kadar Scryer'ın ffmpeg'inde başka iş çalışmaz.",
  "transcoding.managedFfmpeg.lingeringPid":
    "Scryer'ın durdurduğu bir ffmpeg ({{time}}, işlem {{pid}}) sonlanmadı. Sonlanana kadar Scryer'ın ffmpeg'inde başka iş çalışmaz.",
  "transcoding.managedFfmpeg.lastFailure":
    "Son deneme başarısız oldu ({{time}}): {{reason}}",
  "transcoding.managedFfmpeg.autoUpdate": "Otomatik güncelle",
  "transcoding.managedFfmpeg.autoUpdateHelp":
    "Scryer'ın ffmpeg'inin daha yeni sürümleri yayımlandığında onları kur. Kurulu derleme, yenisi doğrulanana kadar kullanımda kalır.",
  "transcoding.managedFfmpeg.enabled": "Bu makinede dönüştür",
  "transcoding.managedFfmpeg.enabledHelp":
    "Scryer'ın ffmpeg'i bu makinede dönüştürme işlerini üstlenir. Varsayılan olarak kapalı.",
  "transcoding.managedFfmpeg.enabledHelpNotInstalled":
    "Scryer'ın ffmpeg'i kurulduğunda bu makinede dönüştürme işlerini üstlenir. Kurulum bunu açmaz.",
  "transcoding.refusal.managedFfmpegHostTooSmall":
    "Bu makine küçük bir ana makine, bu yüzden yalnızca uzak çalışanlarda ve SSH ana makinelerinde dönüştürme yapar.",
  "transcoding.refusal.managedFfmpegNotInstalled":
    "Scryer'ın ffmpeg'i kurulu değil.",
  "transcoding.refusal.managedFfmpegPlatformUnsupported":
    "Bu platform için Scryer'ın ffmpeg derlemesi yapılmıyor.",
  "transcoding.refusal.managedFfmpegInstallInProgress":
    "Scryer'ın ffmpeg'i için bir kurulum veya güncelleme zaten çalışıyor.",
  "transcoding.refusal.managedFfmpegAlreadyInstalled":
    "Scryer'ın ffmpeg'i zaten kurulu. Değiştirmek için güncellemeyi kullanın.",
  "transcoding.refusal.managedFfmpegNoUpdate":
    "Scryer'ın ffmpeg'inin bilinen daha yeni bir sürümü yok.",
  "transcoding.refusal.managedFfmpegReleaseUnreachable":
    "ffmpeg sürümü indirilemedi. Daha sonra yeniden deneyin.",
  "transcoding.refusal.managedFfmpegSignatureInvalid":
    "ffmpeg sürümünün imzası doğrulanamadı, bu yüzden hiçbir şey kurulmadı.",
  "transcoding.refusal.managedFfmpegManifestInvalid":
    "ffmpeg sürümünün bildirim dosyası Scryer'ın okuyabileceği bir dosya değil, bu yüzden hiçbir şey kurulmadı.",
  "transcoding.refusal.managedFfmpegArchiveMismatch":
    "İndirilen ffmpeg arşivi sürümüyle eşleşmiyor, bu yüzden hiçbir şey kurulmadı.",
  "transcoding.refusal.managedFfmpegArchiveUnsafe":
    "ffmpeg arşivi güvenli olmayan bir girdi içeriyor, bu yüzden hiçbir şey kurulmadı.",
  "transcoding.refusal.managedFfmpegBinaryMismatch":
    "Arşivdeki ffmpeg sürümüyle eşleşmiyor, bu yüzden hiçbir şey kurulmadı.",
  "transcoding.refusal.managedFfmpegWriteFailed":
    "Scryer'ın ffmpeg'i bu makineye kaydedilemedi.",
  "transcoding.refusal.managedFfmpegVerificationNotCompiled":
    "Scryer'ın bu derlemesi ffmpeg sürümlerini doğrulayamıyor, bu yüzden hiçbirini kurmaz.",
  "transcoding.managedFfmpeg.binaryMissing":
    "Bu sürümün ikili dosyası eksik. Scryer'ın ffmpeg'ini yeniden kullanmak için onu yeniden kurun.",
  "transcoding.managedFfmpeg.reinstall": "Yeniden kur: {{version}}",
  "transcoding.refusal.managedFfmpegGlibcTooOld":
    "Scryer'ın ffmpeg'inin bu derlemesi glibc {{required}} veya daha yenisini gerektirir; bu makinede glibc {{host}} var, bu yüzden hiçbir şey kurulmadı.",
  "transcoding.refusal.managedFfmpegNewBinaryDidNotRun":
    "Scryer'ın ffmpeg {{version}} sürümü indirildi ancak çalışmadı, bu yüzden kurulmadı.",
  "transcoding.refusal.managedFfmpegNewBinaryDidNotRunKept":
    "Scryer'ın ffmpeg {{version}} sürümü indirildi ancak çalışmadı, bu yüzden kullanılmıyor. {{kept}} kullanılmaya devam ediyor.",
  "transcoding.refusal.managedFfmpegNewBinaryTooOld":
    "Scryer'ın ffmpeg {{version}} sürümü indirildi ancak Scryer'ın gerektirdiğinden eski bir sürüm bildiriyor, bu yüzden kurulmadı.",
  "transcoding.refusal.managedFfmpegNewBinaryTooOldKept":
    "Scryer'ın ffmpeg {{version}} sürümü indirildi ancak Scryer'ın gerektirdiğinden eski bir sürüm bildiriyor, bu yüzden kullanılmıyor. {{kept}} kullanılmaya devam ediyor.",
  "transcoding.refusal.localFfmpegStopTimedOut":
    "Scryer'ın ffmpeg'ine durması söylendi ancak sonlanmadı, bu yüzden bu çalıştırma onsuz bitti. Sonlanana kadar Scryer'ın ffmpeg'inde başka iş çalışmaz.",
  "transcoding.refusal.managedFfmpegInstallFailed":
    "Scryer'ın ffmpeg'i kurulamadı. Ayrıntılar sunucu günlüğünde.",
  "transcoding.settings.addWindow": "Pencere ekle",
  "transcoding.settings.allowedAlways": "Dönüştürme şu anda çalışabilir.",
  "transcoding.settings.allowedUntil":
    "Dönüştürme şu anda çalışabilir; bitiş: {{time}}.",
  "transcoding.settings.blockedOutsideWindow":
    "Dönüştürme şu anda zamanlamasının dışında.",
  "transcoding.settings.blockedPaused": "Dönüştürme duraklatıldı.",
  "transcoding.settings.blockedUntil":
    "Dönüştürme zamanlamasının dışında; bitiş: {{time}}.",
  "transcoding.settings.noWindows":
    "Pencere yok: dönüştürme her zaman çalışabilir.",
  "transcoding.settings.paused": "Dönüştürmeyi duraklat",
  "transcoding.settings.pausedHelp":
    "Bunu kapatana kadar süren kodlamalar duraklar ve kuyruktakiler bekler.",
  "transcoding.settings.removeWindow": "Pencereyi kaldır",
  "transcoding.settings.saved": "Dönüştürme ayarları kaydedildi.",
  "transcoding.settings.schedule": "Zamanlama",
  "transcoding.settings.scheduleHelp":
    "Dönüştürme yalnızca bu pencerelerin içinde, bu kurulumun yerel saatiyle çalışır.",
  "transcoding.settings.windowEnd": "Bitiş",
  "transcoding.settings.windowHelp":
    "Bitişi başlangıcından sonra olmayan bir pencere gece yarısını geçer; aynı başlangıç ve bitiş tüm gün anlamına gelir.",
  "transcoding.settings.windowStart": "Başlangıç",
  "transcoding.profile.audio": "Ses",
  "transcoding.profile.audioCopied": "Ses değiştirilmeden kopyalanır.",
  "transcoding.profile.deleteHelp":
    "Dönüştürme profili silinir. Bu geri alınamaz.",
  "transcoding.profile.deleteTitle": "Silinsin mi: {{name}}?",
  "transcoding.profile.edit": "Düzenle",
  "transcoding.profile.empty": "Henüz dönüştürme profili yok.",
  "transcoding.profile.intro":
    "Dönüştürme profili bir dosyanın nasıl dönüştürüleceğini belirtir. Kullanmak için bir kalite profilinde birini seçin.",
  "transcoding.profile.mkvNote": "Kodlamalar MKV dosyası olarak yazılır.",
  "transcoding.profile.new": "Yeni profil",
  "transcoding.profile.notWholeNumber": "{{field}} bir tam sayı olmalıdır.",
  "transcoding.profile.saved": "Dönüştürme profili kaydedildi.",
  "transcoding.profile.remux":
    "Remux: video ve ses değiştirilmeden bir Matroska dosyasına kopyalanır. Hiçbir şey yeniden kodlanmaz.",
  "transcoding.profile.video": "Video",
  "transcoding.profile.videoCopied": "Video değiştirilmeden kopyalanır.",
  "transcoding.qualityProfile.help":
    "Bu kalite profilinin getirdiği dosyaları bir dönüştürme profiliyle dönüştürün.",
  "transcoding.qualityProfile.noProfiles":
    "Henüz dönüştürme profili yok. Otomasyon, Dönüştürme altında bir tane oluşturun.",
  "transcoding.qualityProfile.noTranscode": "Dönüştürme yapma",
  "transcoding.qualityProfile.original": "Özgün dosya",
  "transcoding.original.placeholder": "Koru veya sil seçin",
  "transcoding.qualityProfile.profile": "Dönüştürme profili",
  "transcoding.qualityProfile.saved": "Dönüştürme seçimi kaydedildi.",
  "transcoding.original.KEEP": "Özgünü koru",
  "transcoding.original.DELETE": "Özgünü sil",
  "transcoding.originalHelp.KEEP":
    "Kodlanmış hâli kitaplığa girdikten sonra özgün dosya korunur.",
  "transcoding.originalHelp.DELETE":
    "Kodlanmış hâli doğrulanıp kitaplığa girdiğinde özgün dosya kaldırılır; açıksa geri dönüşüm kutusuna gider. Bir disk söz konusuysa, indirme istemcisinde “Tamamlananları kaldır” açıkken ekstralar dahil tüm indirme kalıcı olarak silinir. Torrent önce seed etmeyi tamamlar.",
  "transcoding.mediaInfo.sectionSource": "Kodlandığı kaynak",
  "transcoding.mediaInfo.kind": "Yapan",
  "transcoding.mediaInfo.kind.TRANSCODE": "Scryer dönüştürmesi",
  "transcoding.mediaInfo.kind.EXTERNAL_ENCODE":
    "Scryer dışında yapılan kodlama",
  "transcoding.queue.action": "Dönüştür",
  "transcoding.queue.title": "Bu dosyayı dönüştür",
  "transcoding.queue.description":
    "Scryer bu dosyayı seçtiğiniz profille kodlar ve değiştirmeyi seçmediğiniz sürece özgün dosyayı yanında tutar.",
  "transcoding.queue.pickProfile": "Bir profil seçin",
  "transcoding.queue.replace": "Özgün dosyayı değiştir",
  "transcoding.queue.replaceHelp":
    "Kodlanan dosya kitaplığa girdiğinde, geri dönüşüm kutusu ayarına göre özgün dosya kaldırılır.",
  "transcoding.queue.queued": "Dönüştürme kuyruğuna alındı.",
  "transcoding.queue.failed": "Dönüştürme kuyruğa alınamadı.",
  "transcoding.mediaInfo.originalReplaced": "Özgün dosya değiştirildi",
  "transcoding.mediaInfo.originalReplacedHelp":
    "Bu kodlamanın yapıldığı dosya o zamandan beri yükseltildi, değiştirildi veya silindi.",
  "transcoding.mediaInfo.sourceFile": "Kaynak dosya",
  "transcoding.mediaInfo.quality": "Kalite",
  "transcoding.record.button": "Dönüştürme bilgisi",
  "transcoding.record.title": "Dönüştürme bilgisi",
  "transcoding.record.description": "Scryer'ın bu dosyayı neyle yaptığı.",
  "transcoding.record.none": "Bu dosya için dönüştürme kaydı tutulmuyor.",
  "transcoding.record.sectionProfile": "Profil ayarları",
  "transcoding.record.sectionChoices": "Otomatik seçimler",
  "transcoding.record.sectionInput": "Kodlayıcı girdisi",
  "transcoding.record.sectionTool": "Dönüştürücü",
  "transcoding.record.profile": "Profil",
  "transcoding.record.runsOn": "Çalıştığı yer",
  "transcoding.record.revision": "Revizyon",
  "transcoding.record.videoEncoder": "Video kodlayıcı",
  "transcoding.record.rate": "Hız denetimi",
  "transcoding.record.rate.CRF": "CRF {{value}}",
  "transcoding.record.rate.CQ": "CQ {{value}}",
  "transcoding.record.rate.QUALITY": "Kalite {{value}}",
  "transcoding.record.rate.BITRATE": "{{value}} kbps",
  "transcoding.record.preset": "Hız ön ayarı",
  "transcoding.record.presetSource.PROFILE":
    "{{preset}}, profil tarafından ayarlandı",
  "transcoding.record.presetSource.EFFORT_DEFAULT":
    "{{preset}}, kodlayıcının bu efor için varsayılanı",
  "transcoding.record.hdr.SDR": "HDR değil",
  "transcoding.record.hdr.KEPT": "HDR korundu",
  "transcoding.record.hdr.KEPT_WITHOUT_METADATA":
    "HDR korundu, mastering üst verisi olmadan",
  "transcoding.record.bitDepth.SOURCE": "Kaynakla aynı",
  "transcoding.record.sourceBitDepth": "Kaynak bit derinliği",
  "transcoding.record.bits": "{{count}} bit",
  "transcoding.record.bits.one": "{{count}} bit",
  "transcoding.record.notices": "Aktarılmayanlar",
  "transcoding.record.contentType": "İçerik türü",
  "transcoding.record.contentType.ANIME": "Anime",
  "transcoding.record.contentType.ANIMATION": "Animasyon",
  "transcoding.record.contentType.ACTION": "Aksiyon",
  "transcoding.record.contentType.STANDARD": "Standart",
  "transcoding.record.contentEvidence.TRANSCODE_CONTENT_FACET_ANIME":
    "Anime medya türünde",
  "transcoding.record.contentEvidence.TRANSCODE_CONTENT_ANIME_EXTERNAL_ID":
    "Bir anime katalog kimliği var",
  "transcoding.record.contentEvidence.TRANSCODE_CONTENT_ANIME_TAG":
    "Anime olarak etiketlenmiş",
  "transcoding.record.contentEvidence.TRANSCODE_CONTENT_GENRE_ANIME":
    "Tür: anime",
  "transcoding.record.contentEvidence.TRANSCODE_CONTENT_GENRE_ANIMATION":
    "Tür: animasyon",
  "transcoding.record.contentEvidence.TRANSCODE_CONTENT_GENRE_ACTION":
    "Tür: aksiyon",
  "transcoding.record.contentEvidence.TRANSCODE_CONTENT_NO_SIGNAL":
    "Başka bir türe işaret eden bir şey yok",
  "transcoding.record.tuning": "İçerik türüne göre ayarlar",
  "transcoding.record.tuningChange":
    "{{setting}} → {{after}} (tablo {{version}})",
  "transcoding.record.tuningNone.TRANSCODE_TUNING_EXPERT_PROFILE":
    "Yok: Uzman profilinin ayarları olduğu gibi kullanılır",
  "transcoding.record.tuningNone.TRANSCODE_TUNING_NONE_FOR_ENCODER":
    "Yok: bu kodlayıcı için içerik türüne göre ayar seçilmez",
  "transcoding.record.tuningNone.TRANSCODE_TUNING_NONE_FOR_CONTENT":
    "İçerik türü algılandı; onun için hiçbir ayar değişmedi",
  "transcoding.record.tuningNone.TRANSCODE_TUNING_BY_CONTENT_OFF":
    "Yok: profil ayarları içerik türüne göre seçmiyor",
  "transcoding.record.tuningNone.TRANSCODE_TUNING_NO_VIDEO_ENCODE":
    "Yok: video kopyalanıyor",
  "transcoding.record.tuningNone.TRANSCODE_TUNING_CONTENT_UNKNOWN":
    "Yok: yapımın içerik türü bilinmiyor",
  "transcoding.record.tuningSkipped":
    "{{setting}} dışarıda bırakıldı: {{reason}}",
  "transcoding.record.tuningSkipReason.TRANSCODE_TUNING_NOT_SCRYER_FFMPEG":
    "yürütücünün ffmpeg'i Scryer'ın derlemesi değil",
  "transcoding.record.tuningSkipReason.TRANSCODE_TUNING_FIELD_NOT_READ":
    "yürütücü bu ayarı okumuyor",
  "transcoding.record.tuningSetting.x265Tune": "x265 tune",
  "transcoding.record.tuningSetting.svtAv1VarianceBoostStrength":
    "SVT-AV1 varyans artırma gücü",
  "transcoding.record.argumentsCutByWorker":
    "Çalışan bu komutu raporun sınırına sığdırmak için kısalttı.",
  "transcoding.record.argumentsCutByScryer":
    "Scryer komutun tamamını çalıştırdı; bu kayıt onu sınırına sığdırmak için kısaltılmış olarak tutuyor.",
  "transcoding.record.origin.RUN_BY_SCRYER": "Scryer'ın çalıştırdığı şekliyle",
  "transcoding.record.origin.AWAITING_REPORT":
    "Çalışan çalıştırdığı argümanları henüz bildirmedi",
  "transcoding.record.notReportedYet": "Henüz bildirilmedi",
  "transcoding.record.origin.NOT_REPORTED":
    "Çalışan bu çalıştırma için argüman bildirmedi",
  "transcoding.record.notReported": "Bildirilmedi",
  "transcoding.record.origin.REPORTED_BY_WORKER":
    "Çalışanın çalıştırdığı şekliyle",
  "transcoding.record.commandLine": "Komut satırı",
  "transcoding.record.noArguments": "Henüz kaydedilmiş argüman yok.",
  "transcoding.record.refused": "Scryer argümanları oluşturamadı ({{code}}).",
  "transcoding.record.executor": "Çalıştığı yer",
  "transcoding.record.executor.SCRYER_FFMPEG": "Scryer'ın ffmpeg'i",
  "transcoding.record.executor.SSH_HOST": "SSH ana makinesi",
  "transcoding.record.executor.REMOTE_WORKER": "Uzak çalışan",
  "transcoding.record.encoderLibrary": "Kodlayıcı kitaplığı",
  "transcoding.record.ffmpegVersion": "ffmpeg sürümü",
  "transcoding.record.ffmpegRelease": "ffmpeg yayını",
  "transcoding.record.distribution": "ffmpeg derlemesi",
  "transcoding.record.distribution.SCRYER_MANAGED":
    "scryer-ffmpeg, Scryer tarafından yönetilen",
  "transcoding.record.distribution.SCRYER_FORK": "scryer-ffmpeg",
  "transcoding.record.forkReleaseTag": "scryer-ffmpeg yayını",
  "transcoding.record.forkLevel": "Çatal düzeyi",
  "transcoding.field.audioAction": "Ses parçaları",
  "transcoding.field.bitDepth": "Bit derinliği",
  "transcoding.field.bitratePerChannel": "Kanal başına bit hızı",
  "transcoding.field.channels": "Kanallar",
  "transcoding.field.effort": "Efor",
  "transcoding.field.encoder": "Kodlayıcı",
  "transcoding.field.ffmpegAudio": "ffmpeg ses ayarları",
  "transcoding.field.ffmpegVideo": "ffmpeg video ayarları",
  "transcoding.field.format": "Biçim",
  "transcoding.field.hardware": "Donanım",
  "transcoding.field.byContent": "Kodlayıcı ayarlarını içerik türüne göre seç",
  "transcoding.field.hdr": "HDR",
  "transcoding.field.languages": "Diller",
  "transcoding.field.level": "Düzey",
  "transcoding.field.lossless": "Kayıpsız ses",
  "transcoding.field.quality": "Kalite",
  "transcoding.field.qualityScale": "Kalite (1 ile 10 arası)",
  "transcoding.field.rav1e": "rav1e ayarları",
  "transcoding.field.resolution": "Çözünürlük",
  "transcoding.help.effort":
    "Daha fazla efor aynı kalitede daha küçük bir dosya oluşturur ve daha uzun sürer.",
  "transcoding.help.byContent":
    "Scryer anime ve animasyonu canlı çekimden ayırır ve o tür görüntü için kodlayıcının kendi ince ayarını ekler. Kalite, hız denetimi ve kodlama hızı ayarlandığı gibi kalır.",
  "transcoding.help.expertBlank":
    "Kodlayıcının varsayılanını kullanmak için bir alanı boş bırakın.",
  "transcoding.help.qualityScale": "10 en yüksek kalite ve en büyük dosyadır.",
  "transcoding.help.audioOpus": "Ses Opus olarak kodlanır.",
  "transcoding.help.resolution":
    "Kaynakla aynı seçeneği özgün kare boyutunu korur.",
  "transcoding.help.simpleVideo":
    "Basit düzeyde HDR otomatik işlenir ve bit derinliğini, eforu ve donanımı Scryer seçer.",
  "transcoding.encoder.REMOTE_WORKER": "Uzak çalışan",
  "transcoding.encoder.IN_SCRYER": "Scryer içinde",
  "transcoding.encoderHelp.REMOTE_WORKER":
    "Başka bir makinede çalıştırdığınız bir çalışan ffmpeg ile, varsa donanım kodlayıcılarını kullanarak kodlar.",
  "transcoding.encoderHelp.IN_SCRYER":
    "Scryer AV1'i kendisi, çalıştığı makinede kodlar.",
  "transcoding.level.SIMPLE": "Basit",
  "transcoding.level.INTERMEDIATE": "Orta",
  "transcoding.level.EXPERT": "Uzman",
  "transcoding.levelHelp.SIMPLE":
    "Bir kalite ön ayarı seçin; gerisini Scryer seçer.",
  "transcoding.levelHelp.INTERMEDIATE":
    "Kaliteyi 1 ile 10 arasında ayarlayın; HDR, bit derinliği, efor ve donanımı seçin.",
  "transcoding.levelHelp.EXPERT":
    "Orta düzeydeki her şey, ayrıca kodlayıcının kendi ayarları.",
  "transcoding.videoFormat.AV_1": "AV1",
  "transcoding.videoFormat.HEVC": "HEVC (H.265)",
  "transcoding.resolution.SAME_AS_SOURCE": "Kaynakla aynı",
  "transcoding.resolution.P2160": "2160p (4K)",
  "transcoding.resolution.P1080": "1080p",
  "transcoding.resolution.P720": "720p",
  "transcoding.resolution.P480": "480p",
  "transcoding.qualityPreset.HIGH": "Yüksek kalite",
  "transcoding.qualityPreset.BALANCED": "Dengeli",
  "transcoding.qualityPreset.SMALL_FILE": "Daha küçük dosya",
  "transcoding.hdr.AUTOMATIC": "Otomatik",
  "transcoding.hdr.TO_SDR": "SDR'ye dönüştür",
  "transcoding.hdr.KEEP": "HDR'yi koru",
  "transcoding.hdr.KEEP_DROP_DOLBY_VISION": "HDR'yi koru, Dolby Vision'ı at",
  "transcoding.bitDepth.TEN": "10 bit",
  "transcoding.bitDepth.EIGHT": "8 bit",
  "transcoding.bitDepth.SAME_AS_SOURCE": "Kaynakla aynı",
  "transcoding.effort.SLOW": "Yavaş (daha küçük dosya)",
  "transcoding.effort.NORMAL": "Normal",
  "transcoding.effort.FAST": "Hızlı (daha büyük dosya)",
  "transcoding.hardware.PREFER_GPU": "GPU'yu tercih et",
  "transcoding.hardware.GPU_ONLY": "Yalnızca GPU",
  "transcoding.hardware.CPU_ONLY": "Yalnızca CPU",
  "transcoding.audioAction.CONVERT_EVERY_TRACK": "Her parçayı dönüştür",
  "transcoding.audioAction.ADD_STEREO_TRACK": "Bir stereo parça ekle",
  "transcoding.audioFormat.OPUS": "Opus",
  "transcoding.audioFormat.AAC": "AAC",
  "transcoding.audioChannels.STEREO": "Stereo",
  "transcoding.audioChannels.SAME_AS_SOURCE": "Kaynakla aynı",
  "transcoding.audioChannels.SURROUND_51": "5.1 surround",
  "transcoding.lossless.KEEP": "Kayıpsız parçaları koru",
  "transcoding.lossless.CONVERT": "Kayıpsız parçaları dönüştür",
  "transcoding.audioLanguages.ALL": "Tüm diller",
  "transcoding.audioLanguages.ORIGINAL_AND_USER":
    "Özgün ve tercih edilen diller",
  "transcoding.rav1eTune.PSNR": "PSNR",
  "transcoding.rav1eTune.PSYCHOVISUAL": "Psikogörsel",
  "transcoding.expert.encoder": "Kodlayıcı",
  "transcoding.expert.crf": "CRF (sabit kalite)",
  "transcoding.expert.preset": "Ön ayar",
  "transcoding.expert.filmGrain": "Film greni",
  "transcoding.expert.tune": "İnce ayar",
  "transcoding.expert.keyframeInterval": "Anahtar kare aralığı",
  "transcoding.expert.pixelFormat": "Piksel biçimi",
  "transcoding.expert.toneMap": "Ton eşleme",
  "transcoding.expert.scaler": "Ölçekleyici",
  "transcoding.expert.encoderParams": "Kodlayıcı parametreleri",
  "transcoding.expert.extraArgs": "Ek ffmpeg argümanları",
  "transcoding.expert.maxBitrateKbps": "En yüksek bit hızı (kbps)",
  "transcoding.expert.bufferKbits": "Hız arabelleği (kbit)",
  "transcoding.expert.deinterlace": "Taramasızlaştırma",
  "transcoding.expert.bitrateKbps": "Bit hızı (kbps)",
  "transcoding.expert.vbr": "VBR modu",
  "transcoding.expert.frameDuration": "Kare süresi",
  "transcoding.expert.application": "Uygulama",
  "transcoding.expert.downmix": "Kanal azaltma",
  "transcoding.expert.loudness": "Ses yüksekliği",
  "transcoding.expert.trackRule": "Parça kuralı",
  "transcoding.expert.speed": "Hız",
  "transcoding.expert.quantizer": "Nicemleyici",
  "transcoding.expert.tiles": "Döşemeler",
  "transcoding.expert.minKeyframeInterval": "En kısa anahtar kare aralığı",
  "transcoding.expert.maxKeyframeInterval": "En uzun anahtar kare aralığı",
  "transcoding.expert.lowLatency": "Düşük gecikme",
  "transcoding.expert.encoderDefault": "Kodlayıcı varsayılanı",
  "transcoding.refusal.audioBitrateNotOffered": "Bu ses bit hızı sunulmuyor.",
  "transcoding.refusal.expertSettingsForOtherEncoder":
    "Bu uzman ayarları diğer kodlayıcıya ait.",
  "transcoding.refusal.expertValueInvalid":
    "{{field}} izin verilmeyen bir değere sahip.",
  "transcoding.refusal.formatNotOffered":
    "Bu biçim bu kodlayıcı için sunulmuyor.",
  "transcoding.refusal.hardwareNotOffered":
    "Bu donanım seçimi bu kodlayıcı için sunulmuyor.",
  "transcoding.refusal.nameRequired": "Bir ad girin.",
  "transcoding.refusal.nameTooLong": "Ad çok uzun.",
  "transcoding.refusal.profileInUse":
    "Bir kalite profili bu dönüştürme profilini kullanıyor. Önce o seçimi temizleyin.",
  "transcoding.refusal.profileNameTaken":
    "Bu adda bir dönüştürme profili zaten var.",
  "transcoding.refusal.profileNotFound": "Bu dönüştürme profili artık yok.",
  "transcoding.refusal.qualityOutOfRange":
    "Kalite 1 ile 10 arasında olmalıdır.",
  "transcoding.refusal.qualityProfileNotFound": "Bu kalite profili artık yok.",
  "transcoding.refusal.qualityProfileNotSaved":
    "Bu kalite profili için bir dönüştürme profili seçmeden önce onu kaydedin.",
  "transcoding.refusal.bufferWithoutRateCap":
    "Hız arabelleği bir en yüksek bit hızı gerektirir.",
  "transcoding.refusal.rateCapNotHonoured":
    "Kodlayıcı bu en yüksek bit hızını koruyamaz. x265, libaom-av1 ve NVENC bunu bir arabellekle korur; SVT-AV1 yalnızca arabellek olmadan korur.",
  "transcoding.refusal.encoderNotAvailableOnHost":
    "Bu makine dönüştürme yapmak için çok küçük. Başka bir makinede çalışan bir kodlayıcı seçin.",
  "transcoding.refusal.originalNotChosen":
    "Özgün dosyanın korunacağını mı yoksa silineceğini mi seçin.",
  "transcoding.refusal.settingNotAtLevel": "{{field}} bu düzeyde kullanılamaz.",
  "transcoding.refusal.settingNotCarriedOut":
    "{{field}} henüz hiçbir dönüştürme tarafından uygulanamıyor. Başka bir değer seçin veya alanı boşaltın.",
  "transcoding.refusal.settingRequired": "{{field}} gereklidir.",
  "transcoding.refusal.tooManyWindows":
    "Bir zamanlama en fazla {{max}} pencere içerebilir.",
  "transcoding.refusal.unnamedSetting": "Bir ayar",
  "transcoding.refusal.windowTimeInvalid":
    "{{window}}. pencerenin başlangıç veya bitiş saati geçerli değil.",
  "transcoding.refusal.windowWithoutDays":
    "{{window}}. pencerede seçili gün yok.",
  "transcoding.refusal.workerAlreadyRevoked": "Bu çalışan zaten iptal edildi.",
  "transcoding.refusal.workerLimitReached":
    "En fazla {{max}} çalışan kaydedebilirsiniz.",
  "transcoding.refusal.workerNameTaken": "Bu adda bir çalışan zaten var.",
  "transcoding.refusal.workerNotFound": "Bu çalışan artık yok.",
  "transcoding.health.scratchNotWritable":
    "Geçici klasör yazma testini geçemedi.",
  "transcoding.health.scratchBelowFloor":
    "Geçici klasörde çalışanın ihtiyacından daha az boş alan var.",
  "transcoding.health.ffmpegMissing": "ffmpeg bulunamadı.",
  "transcoding.health.noUsableEncoder":
    "Çalışanın ffmpeg'i Scryer'ın kullanabileceği hiçbir kodlayıcı sunmuyor.",
  "transcoding.health.hardwareOnlyWithoutHardwareEncoder":
    "Çalışan yalnızca donanım kullanacak şekilde ayarlı, ancak hiçbir donanım kodlayıcısı testini geçmedi.",
  "transcoding.health.clockSkew":
    "Çalışanın saati Scryer'ınkinden bağlantının izin verdiğinden fazla farklı.",
  "transcoding.health.sourceGuardUnavailable":
    "Çalışan ffmpeg'in kaynak dosyaları okuma biçimini güvenceye alamadı, bu yüzden iş almıyor.",
  "transcoding.health.ffmpegTooOld":
    "Çalışanın ffmpeg'i ({{release}}), Scryer'ın kullandığı en eski sürüm olan {{minimum}} sürümünden eski, bu yüzden ona iş verilmiyor.",
  "transcoding.health.ffmpegReleaseUnknown":
    "Çalışanın ffmpeg'i sürüm numarası bildirmiyor. Scryer ffmpeg {{minimum}} veya daha yenisini gerektirir, bu yüzden ona iş verilmiyor.",
  "transcoding.workers.title": "Çalışanlar",
  "transcoding.workers.help":
    "Çalışan, Scryer için ffmpeg kodlamaları çalıştıran bir makinedir. Burada bir tane kaydedin, ardından ona belirtecini verin.",
  "transcoding.workers.empty": "Kayıtlı çalışan yok.",
  "transcoding.workers.register": "Çalışan kaydet",
  "transcoding.workers.registerHelp":
    "Çalışana bir ad verin. Scryer ardından onu bağlamak için bir belirteci bir kez gösterir.",
  "transcoding.workers.tokenTitle": "Belirteç: {{name}}",
  "transcoding.workers.tokenHelp":
    "Bağlamak için bu belirteci çalışana verin. Yalnızca şimdi gösterilir, bir kez çalışır ve kullanılmazsa süresi dolar.",
  "transcoding.workers.enrolmentHelp":
    "Bağlamak için bu kayıt dizesini çalışana verin. Scryer'ın bağlantı adresini, anahtarının parmak izini ve bir belirteci taşır. Yalnızca şimdi gösterilir, bir kez çalışır ve kullanılmazsa süresi dolar.",
  "transcoding.workers.linkNotListening":
    "Çalışan bağlantısı dinlemiyor, bu yüzden yalnızca belirteç gösteriliyor. Kayıt dizeleri vermek için SCRYER_TRANSCODE_LINK_BIND ve SCRYER_TRANSCODE_LINK_ADDRESS değerlerini ayarlayıp Scryer'ı yeniden başlatın.",
  "transcoding.workers.connected": "Bağlı",
  "transcoding.workers.disconnected": "Bağlı değil",
  "transcoding.workers.tokenExpires": "Belirtecin sona ermesi: {{time}}",
  "transcoding.workers.lastSeen": "Son görülme: {{time}}",
  "transcoding.workers.busy": "Kodluyor",
  "transcoding.workers.idle": "Boşta",
  "transcoding.workers.takesNoJobs": "İş verilmiyor",
  "transcoding.workers.rename": "Yeniden adlandır",
  "transcoding.workers.revoke": "İptal et",
  "transcoding.workers.revokeTitle": "İptal edilsin mi: {{name}}?",
  "transcoding.workers.revokeHelp":
    "Çalışan artık bağlanamaz. Siz kaldırana kadar bu listede kalır.",
  "transcoding.workers.removeTitle": "Kaldırılsın mı: {{name}}?",
  "transcoding.workers.removeHelp":
    "Çalışan bu listeden çıkar ve artık bağlanamaz.",
  "transcoding.workers.runtime": "Çalışma biçimi",
  "transcoding.workers.runtime.CONTAINER": "Kapsayıcı",
  "transcoding.workers.runtime.NATIVE": "Yerel",
  "transcoding.workers.runtime.UNKNOWN": "Bilinmiyor",
  "transcoding.workers.status.REVOKED": "İptal edildi",
  "transcoding.workers.status.AWAITING_ENROLMENT": "Bağlanmayı bekliyor",
  "transcoding.workers.status.ENROLMENT_EXPIRED": "Belirtecin süresi doldu",
  "transcoding.workers.status.NEVER_CONNECTED":
    "Bağlandı, henüz bildirim yapmadı",
  "transcoding.workers.status.SEEN": "Bildirim yaptı",
  "transcoding.workers.system": "Sistem",
  "transcoding.workers.cpu": "CPU",
  "transcoding.workers.cpuWithThreads": "{{model}} ({{threads}} iş parçacığı)",
  "transcoding.workers.memory": "Bellek",
  "transcoding.workers.scratch": "Geçici alan",
  "transcoding.workers.scratchFreeOfTotal": "{{free}} boş / {{total}}",
  "transcoding.workers.ffmpeg": "ffmpeg",
  "transcoding.workers.ffmpegFound": "Bulundu",
  "transcoding.workers.ffmpegNotFound": "Bulunamadı",
  "transcoding.workers.ffmpegNoRelease": "Sürüm numarası yok",
  "transcoding.workers.ffmpegSource.BUNDLED": "Çalışanla birlikte gelen",
  "transcoding.workers.ffmpegSource.OPERATOR": "Çalışanın ayarlarında seçilen",
  "transcoding.workers.ffmpegSource.PATH": "Sistem yolunda bulunan",
  "transcoding.workers.ffmpegSource.JELLYFIN": "Jellyfin derlemesi",
  "transcoding.workers.ffmpegSource.UNKNOWN": "Kaynak bilinmiyor",
  "transcoding.workers.encoders": "Kodlayıcılar",
  "transcoding.workers.hardwareEncoders": "Donanım kodlayıcıları",
  "transcoding.workers.standing.current": "Güncel",
  "transcoding.workers.standing.behind": "Güncelleme var: {{version}}",
  "transcoding.workers.standing.behindUnknown": "Güncelleme var",
  "transcoding.workers.standing.refused":
    "Bağlanmak için çok eski; güncelleyin",
  "transcoding.workers.standing.tooNew":
    "Bu Scryer için çok yeni; Scryer'ı güncelleyin",
  "transcoding.workers.standing.latestUnknown": "En son sürüm bilinmiyor",
  "transcoding.refusal.tooManyParkedJobs":
    "İş verilmiyor: bu çalışan çok fazla park edilmiş iş tutuyor. Yeniden iş alabilmesi için onları serbest bırakın.",
  "transcoding.refusal.parkedAfterFailedPasses":
    "İş verilmiyor: bu çalışan farklı işlerde art arda birkaç geçişte başarısız oldu. Bir sonraki bildiriminden sonra yeniden iş alır.",
  "transcoding.refusal.subtitleUnsupported":
    "Bu dosyada dönüştürmenin taşıyamayacağı bir altyazı parçası var: TTML, teletext veya Scryer'ın tanımadığı bir biçim.",
  "transcoding.notice.losesHdr10Plus":
    "Kodlama kaynağın HDR10+ dinamik üst verisini atar ve yalnızca HDR10'u korur.",
  "transcoding.notice.losesEmbeddedCaptions":
    "Kodlama kaynağın videosunun içinde taşınan kapalı altyazıları atar ({{standards}}).",
  "transcoding.notice.coverNotCarried":
    "Kaynağın kapak resimleri çıktıya aktarılmaz.",
  "transcoding.notice.scanUndecided":
    "Analiz kaynak videonun geçmeli taramalı olup olmadığını söyleyemedi; kodlamada taramasızlaştırma yapılmaz.",
  "transcoding.notice.scanUndecidedCounted":
    "Analizin okuduğu {{pictures}} resmin {{progressive}} tanesi aşamalı, {{interlaced}} tanesi geçmeli; bu yüzden kaynak videonun geçmeli taramalı olup olmadığını söyleyemedi. Kodlamada taramasızlaştırma yapılmaz.",
  "transcoding.notice.chromaSubsampledTo420":
    "Kaynağın renk alt örneklemesi {{chroma}}; kodlama 4:2:0.",
  "transcoding.notice.objectAudioCopied":
    "Nesne tabanlı bir ses parçası ({{objectAudio}}) Opus'a dönüştürülmek yerine olduğu gibi kopyalanır.",
  "transcoding.notice.hdrColourIncomplete":
    "HDR kaynağı renk tanımının bir kısmını dışarıda bırakıyor ({{missing}}); kodlama yalnızca kaynağın belirttiğini yazar.",
  "transcoding.notice.hdrMasteringNotWritten":
    "Bu kaynak için kodlayıcıya ({{encoder}}) HDR mastering veya ışık düzeyi üst verisi verilmez.",
  "transcoding.refusal.parkedJobNotFound":
    "Çalışan artık bu park edilmiş işi tutmuyor.",
  "transcoding.workers.parkedBadge": "Park edilmiş işler: {{count}}",
  "transcoding.workers.parkedJobs": "Park edilmiş işler",
  "transcoding.workers.parkedTitle": "Park edilmiş işler: {{name}}",
  "transcoding.workers.parkedHelp":
    "Çalışan bu işleri aynı şekilde tekrar tekrar başarısız olduktan sonra kenara ayırdı. Yeniden alınabilmesi için bir işi serbest bırakın.",
  "transcoding.workers.parkedEmpty": "Bu çalışan park edilmiş iş tutmuyor.",
  "transcoding.workers.parkedJob": "İş",
  "transcoding.workers.parkedJobGone": "Artık var olmayan bir iş",
  "transcoding.workers.parkedRun": "Çalıştırma",
  "transcoding.workers.parkedReason": "Neden",
  "transcoding.workers.parkedStrikes": "Art arda başarısızlık",
  "transcoding.workers.parkedAt": "Park edildi",
  "transcoding.workers.parkedRelease": "Serbest bırak",
  "transcoding.workers.parkedReleaseTitle": "Bu iş serbest bırakılsın mı?",
  "transcoding.workers.parkedReleaseHelp":
    "İş artık şu çalışanın hanesine sayılmaz ve çalışan onu yeniden alabilir: {{name}}.",
  "transcoding.workers.parkedReason.panicLoop":
    "Çalışan bu işte tekrar tekrar panik yaşadı.",
  "transcoding.workers.parkedReason.crashLoop":
    "Çalışan bu işte tekrar tekrar çöktü.",
  "transcoding.workers.parkedReason.unknown":
    "Bu Scryer'ın tanımadığı bir neden.",
  "transcoding.workers.capabilities": "Yetenekler",
  "transcoding.capabilities.title": "Yetenekler: {{name}}",
  "transcoding.capabilities.help":
    "Bu çalışanın ffmpeg'inin ve donanımının son bildiriminde raporladıkları.",
  "transcoding.capabilities.none": "Bu çalışan henüz yeteneklerini bildirmedi.",
  "transcoding.capabilities.unavailable":
    "Çalışan şu ffmpeg listelerini okuyamadı: {{listings}}",
  "transcoding.capabilities.build": "ffmpeg derlemesi",
  "transcoding.capabilities.licence": "Lisans",
  "transcoding.capabilities.compiler": "Derleyici",
  "transcoding.capabilities.libraries": "Kitaplıklar",
  "transcoding.capabilities.libraryBuiltLinked":
    "derlenen {{built}}, çalışan {{linked}}",
  "transcoding.capabilities.configuration": "Configure bayrakları ({{count}})",
  "transcoding.capabilities.videoEncoders": "Video kodlayıcıları",
  "transcoding.capabilities.videoEncodersEmpty":
    "Bu ffmpeg'de Scryer'ın kullandığı video kodlayıcılarından hiçbiri yok.",
  "transcoding.capabilities.hardware": "Donanım",
  "transcoding.capabilities.software": "Yazılım",
  "transcoding.capabilities.bitDepths": "Bit derinlikleri",
  "transcoding.capabilities.pixelFormats": "Piksel biçimleri",
  "transcoding.capabilities.profiles": "Profiller",
  "transcoding.capabilities.hardwareDevices": "Aygıt türleri",
  "transcoding.capabilities.gpus": "GPU'lar",
  "transcoding.capabilities.gpusEmpty": "GPU bulunamadı.",
  "transcoding.capabilities.driver": "Sürücü",
  "transcoding.capabilities.families": "Aileler",
  "transcoding.capabilities.encodersPassed": "Geçen kodlayıcılar",
  "transcoding.capabilities.decodersPassed": "Geçen kod çözücüler",
  "transcoding.capabilities.probes": "Donanım yoklamaları",
  "transcoding.capabilities.probesEmpty": "Hiçbir donanım yoklaması çalışmadı.",
  "transcoding.capabilities.probePassed": "Geçti",
  "transcoding.capabilities.probeFailed": "Başarısız",
  "transcoding.capabilities.probeKind.ENCODE": "Kodlama",
  "transcoding.capabilities.probeKind.DECODE": "Kod çözme",
  "transcoding.capabilities.probeFailure.DEVICE_MISSING": "Aygıt bulunamadı",
  "transcoding.capabilities.probeFailure.SPAWN_FAILED": "ffmpeg başlatılamadı",
  "transcoding.capabilities.probeFailure.EXITED_NON_ZERO":
    "ffmpeg hatayla çıktı",
  "transcoding.capabilities.probeFailure.TIMEOUT": "Zaman aşımı",
  "transcoding.capabilities.probeFailure.NO_OUTPUT":
    "ffmpeg hiçbir şey üretmedi",
  "transcoding.capabilities.probeFailure.UNKNOWN": "Bilinmeyen neden",
  "transcoding.capabilities.hwaccels": "Donanımla kod çözme yöntemleri",
  "transcoding.capabilities.listings": "ffmpeg listeleri",
  "transcoding.capabilities.decoders": "Kod çözücüler ({{count}})",
  "transcoding.capabilities.encoders": "Kodlayıcılar ({{count}})",
  "transcoding.capabilities.demuxers": "Ayrıştırıcılar ({{count}})",
  "transcoding.capabilities.muxers": "Birleştiriciler ({{count}})",
  "transcoding.capabilities.filters": "Filtreler ({{count}})",
  "transcoding.capabilities.bitstreamFilters":
    "Bit akışı filtreleri ({{count}})",
  "transcoding.capabilities.inputProtocols": "Giriş protokolleri ({{count}})",
  "transcoding.capabilities.outputProtocols": "Çıkış protokolleri ({{count}})",
  "transcoding.capabilities.licence.LGPL21_OR_LATER": "LGPL 2.1 veya üstü",
  "transcoding.capabilities.licence.LGPL3_OR_LATER": "LGPL 3 veya üstü",
  "transcoding.capabilities.licence.GPL2_OR_LATER": "GPL 2 veya üstü",
  "transcoding.capabilities.licence.GPL3_OR_LATER": "GPL 3 veya üstü",
  "transcoding.capabilities.licence.NONFREE":
    "Özgür değil: yeniden dağıtılamaz",
  "transcoding.capabilities.listing.DECODERS": "Kod çözücüler",
  "transcoding.capabilities.listing.ENCODERS": "Kodlayıcılar",
  "transcoding.capabilities.listing.ENCODER_HELP": "Kodlayıcı ayrıntıları",
  "transcoding.capabilities.listing.HWACCELS": "Donanımla kod çözme yöntemleri",
  "transcoding.capabilities.listing.DEMUXERS": "Ayrıştırıcılar",
  "transcoding.capabilities.listing.MUXERS": "Birleştiriciler",
  "transcoding.capabilities.listing.FILTERS": "Filtreler",
  "transcoding.capabilities.listing.BITSTREAM_FILTERS": "Bit akışı filtreleri",
  "transcoding.capabilities.listing.PROTOCOLS": "Protokoller",
  "transcoding.capabilities.listing.BUILD_CONF": "Derleme yapılandırması",
  "transcoding.capabilities.listing.UNKNOWN": "Bilinmeyen liste",
  "transcoding.capabilities.vendor.virtio": "Sanal GPU",
  "error.reason.INTEGRATION_PROXY_CONFIG_USED_BY_TRANSCODE_SSH_HOSTS":
    "SSH dönüştürme ana makinelerine bu proksi üzerinden erişiliyor.",
  "error.reason.INTEGRATION_PROXY_CONFIG_USED_BY_ENABLED_TRANSCODE_SSH_HOSTS":
    "Etkin SSH dönüştürme ana makinelerine bu proksi üzerinden erişiliyor.",
  "error.proxyUsedByTranscodeSshHostsNamed":
    "Şu SSH dönüştürme ana makinesine bu proksi üzerinden erişiliyor: {{name}}. Önce onun için başka bir proksi seçin veya onu kaldırın.",
  "error.proxyUsedByEnabledTranscodeSshHostsNamed":
    "Şu etkin SSH dönüştürme ana makinesine bu proksi üzerinden erişiliyor: {{name}}. Önce onu kapatın veya onun için başka bir proksi seçin.",
  "transcoding.refusal.mappingTooMany":
    "Bir çalışan veya SSH ana makinesi en fazla {{max}} depolama eşlemesi tutabilir.",
  "transcoding.refusal.mappingPathRequired":
    "Eşleme {{row}}, {{side}}: bir yol girin.",
  "transcoding.refusal.mappingPathTooLong":
    "Eşleme {{row}}, {{side}}: yol {{max}} karakterden uzun.",
  "transcoding.refusal.mappingPathNotAbsolute":
    "Eşleme {{row}}, {{side}}: bir sürücünün veya paylaşımın kökünden başlayan tam bir yol girin.",
  "transcoding.refusal.mappingPathInvalid":
    "Eşleme {{row}}, {{side}}: bu eşlenebilecek bir yol değil.",
  "transcoding.refusal.mappingDuplicate":
    "Eşleme {{row}}, başka bir eşlemenin zaten eşlediği bir Scryer yolunu eşliyor.",
  "transcoding.refusal.sshHostNameTaken":
    "Bu adda bir SSH ana makinesi zaten var.",
  "transcoding.refusal.sshHostNotFound": "Bu SSH ana makinesi artık yok.",
  "transcoding.refusal.sshHostLimitReached":
    "En fazla {{max}} SSH ana makinesi ekleyebilirsiniz.",
  "transcoding.refusal.sshHostProxyRequired":
    "Bu ana makineye erişilecek SSH tüneli proksisini seçin.",
  "transcoding.refusal.sshHostProxyNotFound": "Bu proksi artık yok.",
  "transcoding.refusal.sshHostProxyNotSshTunnel":
    "Bir SSH ana makinesine bir SSH tüneli proksisi üzerinden erişilir. Bir tane seçin.",
  "transcoding.refusal.sshHostProxyDisabled":
    "Bu ana makineyi açmadan önce proksiyi açın.",
  "transcoding.refusal.sshHostFfmpegPathInvalid":
    "ffmpeg gibi bir program adı veya en fazla {{max}} karakterlik tam bir yol girin.",
  "transcoding.refusal.sshHostScratchDirRequired":
    "Ana makinede kodlama çıktısı için bir klasör girin.",
  "transcoding.refusal.sshHostScratchDirInvalid":
    "Geçici klasör ana makinede en fazla {{max}} karakterlik tam bir yol olmalıdır.",
  "transcoding.refusal.sshHostProxyUnusable":
    "Bu ana makinenin proksisinde Scryer'ın bağlanmak için ihtiyaç duyduğu bir ayar eksik. Proksiyi denetleyin.",
  "transcoding.refusal.sshHostKeyMismatch":
    "Ana makinenin SSH anahtarı, proksisinde sabitlenen anahtarla eşleşmiyor.",
  "transcoding.refusal.sshHostConnectFailed":
    "Scryer ana makineye bağlanamadı.",
  "transcoding.refusal.sshHostAuthFailed":
    "Ana makine proksinin kullanıcısını ve anahtarını kabul etmedi.",
  "transcoding.refusal.sshHostExecRefused":
    "Ana makine komutu çalıştırmayı reddetti.",
  "transcoding.refusal.sshHostForwardRefused":
    "Ana makine bir bağlantı noktasını yönlendirmeyi reddetti.",
  "transcoding.refusal.sshHostForwardTimedOut":
    "Bağlantı noktası yönlendirmesi zamanında açılmadı.",
  "transcoding.refusal.sshHostChannelClosed":
    "Ana makine komutu bitmeden kapattı.",
  "transcoding.refusal.sshHostConnectionLost": "Ana makineyle bağlantı koptu.",
  "transcoding.refusal.sshHostFfmpegNotFound":
    "Yapılandırılan yolda ffmpeg bulunamadı.",
  "transcoding.refusal.sshHostFfmpegNotExecutable":
    "ffmpeg yolu var ancak çalıştırılamıyor.",
  "transcoding.refusal.sshHostFfmpegExited":
    "ffmpeg şu çıkış durumuyla sona erdi: {{status}}.",
  "transcoding.refusal.sshHostFfmpegSignalled":
    "ffmpeg şu sinyalle durduruldu: {{signal}}.",
  "transcoding.refusal.sshHostFfmpegNoVersion": "ffmpeg sürüm bildirmedi.",
  "transcoding.refusal.sshHostProbeOutputTooLarge":
    "Bir test komutu {{max}} bayttan fazla çıktı yazdı.",
  "transcoding.refusal.sshHostProbeTimedOut":
    "Test {{seconds}} saniye içinde bitmedi.",
  "transcoding.refusal.sshHostScratchDirMissing":
    "Geçici klasör ana makinede yok.",
  "transcoding.refusal.sshHostScratchDirNotWritable":
    "Scryer ana makinedeki geçici klasöre yazamıyor.",
  "transcoding.refusal.sshHostScratchDirUnsafe":
    "Geçici klasör % veya denetim karakterleri içermemelidir.",
  "transcoding.refusal.sshHostScratchDirUnverified":
    "Scryer ana makinedeki geçici klasörde dosya oluşturabildiğini doğrulayamadı.",
  "transcoding.refusal.sshHostFfmpegTooOld":
    "Ana makinenin ffmpeg'i dönüştürme için çok eski veya sürümü okunamıyor.",
  "transcoding.refusal.sshHostShellUnsupported":
    "Ana makinenin oturum kabuğu bir test komutunu temiz biçimde çalıştırmadı. Başlangıç dosyaları hiçbir şey yazdırmayan bir POSIX kabuğu olmalıdır.",
  "transcoding.refusal.sshHostOsUnsupported":
    "SSH ile dönüştürme yalnızca Linux ve diğer POSIX ana makinelerini destekler. Windows ana makineleri henüz desteklenmiyor.",
  "transcoding.refusal.sshHostRunSideWriteFailed":
    "Scryer ana makinenin ffmpeg'inin geri gönderdiği çıktıyı yazamadı, bu yüzden çalıştırma durduruldu.",
  "transcoding.refusal.sshHostRunDirUnusable":
    "İşin ana makinedeki çalıştırma klasörü açılamadı.",
  "transcoding.refusal.sshHostRunPidFileUnwritable":
    "Scryer çalıştırmanın ffmpeg'ini ana makinenin geçici klasörüne kaydedemedi, bu yüzden çalıştırma başlamadan durduruldu.",
  "transcoding.refusal.sshHostRunTimedOut":
    "Ana makinedeki bir komut zamanında bitmedi.",
  "transcoding.refusal.sshHostAnswerUnreadable":
    "Ana makinedeki bir komut Scryer'ın okuyamadığı bir yanıt verdi.",
  "transcoding.refusal.sshHostPriorRunUnverified":
    "Önceki bir çalıştırmanın kaydettiği kimlikle hâlâ bir süreç çalışıyor ve Scryer onun o çalıştırmanın ffmpeg'i olduğunu doğrulayamıyor. Süreç olduğu gibi bırakıldı ve o bitene kadar ana makinede hiçbir çalıştırma başlamaz.",
  "transcoding.refusal.sshHostPriorRunStuck":
    "Önceki bir çalıştırmanın ffmpeg'i ana makinede hâlâ çalışıyor ve durması söylendiğinde durmadı.",
  "transcoding.refusal.sshHostScratchLow":
    "Ana makinenin geçici klasöründe bir çalıştırmanın ihtiyacından daha az boş alan var. İş, alan açılana kadar bekler.",
  "transcoding.refusal.sshHostRunScratchFull":
    "Çalıştırma sırasında ana makinenin geçici klasöründe alan azaldı, bu yüzden çalıştırma durduruldu.",
  "transcoding.refusal.sshHostRunStalled":
    "Ana makinenin ffmpeg'i çok uzun süre ilerleme kaydetmedi, bu yüzden çalıştırma durduruldu.",
  "transcoding.refusal.sshHostForwardUnavailable":
    "Ana makine kaynağı SSH bağlantısı üzerinden okuyamadı.",
  "transcoding.refusal.sshHostMappedSourceDiffers":
    "Ana makinedeki eşlenmiş kaynak Scryer'ın tuttuğu dosyayla aynı değil, bu yüzden kaynak bunun yerine SSH bağlantısı üzerinden okundu.",
  "transcoding.refusal.sshHostMappedSourceUnreadable":
    "Eşlenmiş kaynak ana makinede okunamadı, bu yüzden kaynak bunun yerine SSH bağlantısı üzerinden okundu.",
  "transcoding.refusal.sshHostReadinessNotChecked":
    "Bu sonuç, hazırlık denetimleri var olmadan önce kaydedildi. Ana makineyi yeniden test edin.",
  "transcoding.mappings.open": "Depolama eşlemeleri",
  "transcoding.mappings.title": "Depolama eşlemeleri: {{name}}",
  "transcoding.mappings.help":
    "Bu makinede Scryer'ın medya depolaması bağlıysa, her klasörü Scryer'ın gördüğü şekliyle bu makinenin gördüğü aynı klasöre eşleyin. Kodlamalar dosyayı bağlantı üzerinden göndermek yerine oradan okur.",
  "transcoding.mappings.checkHelp":
    "Eşlenmiş bir dosyayı kullanmadan önce makine onun Scryer'daki dosyayla aynı olduğunu denetler. Farklıysa veya okunamıyorsa dosya bunun yerine bağlantı üzerinden gönderilir.",
  "transcoding.mappings.empty":
    "Depolama eşlemesi yok. Dosyalar bağlantı üzerinden gönderilir.",
  "transcoding.mappings.add": "Eşleme ekle",
  "transcoding.mappings.removeRow": "Eşlemeyi kaldır: {{row}}",
  "transcoding.mappings.scryerPath": "Scryer'daki yol",
  "transcoding.mappings.hostPath": "Bu makinedeki yol",
  "transcoding.mappings.path": "Yol",
  "transcoding.threads.open": "CPU iş parçacıkları",
  "transcoding.threads.openCount": "CPU iş parçacıkları: {{count}}",
  "transcoding.threads.title": "CPU iş parçacıkları: {{name}}",
  "transcoding.threads.help":
    "Bu makinenin bir kodlamaya kod çözme, filtreler ve yazılımla kodlama için kaç CPU iş parçacığı verdiği. SVT-AV1 paralelliğini iş parçacığı yerine düzeylerle ayarlar, bu yüzden onunla sayı yaklaşıktır.",
  "transcoding.threads.olderWorker":
    "Bu ayarı okuyamayacak kadar eski bir çalışan kodlamalarını bu ayar olmadan çalıştırır.",
  "transcoding.threads.automatic":
    "Otomatik: kodlamanın her bölümü bu makine için seçer",
  "transcoding.threads.count": "İş parçacığı sayısı belirle",
  "transcoding.threads.countLabel": "İş parçacıkları",
  "transcoding.refusal.threadsOutOfBounds":
    "1 ile {{max}} arasında bir iş parçacığı sayısı girin.",
  "transcoding.refusal.threadsCountMismatch":
    "Otomatik'i seçin veya tam sayı olarak bir iş parçacığı sayısı girin.",
  "transcoding.sshHosts.title": "SSH ana makineleri",
  "transcoding.sshHosts.help":
    "Scryer'ın ffmpeg çalıştırmak için bir SSH tüneli proksisi üzerinden eriştiği makine. Her ana makine, bir çalışan gibi, aynı anda bir kodlama çalıştırır.",
  "transcoding.sshHosts.add": "SSH ana makinesi ekle",
  "transcoding.sshHosts.edit": "SSH ana makinesini düzenle",
  "transcoding.sshHosts.empty": "Eklenmiş SSH ana makinesi yok.",
  "transcoding.sshHosts.noProxies":
    "Bir SSH ana makinesine bir SSH tüneli proksisi üzerinden erişilir ve henüz hiçbiri ayarlanmadı.",
  "transcoding.sshHosts.openProxies": "Proksileri ayarla",
  "transcoding.sshHosts.enabledFor": "Etkin: {{name}}",
  "transcoding.sshHosts.through": "Proksi: {{proxy}}",
  "transcoding.sshHosts.proxyMissing": "artık var olmayan bir proksi",
  "transcoding.sshHosts.proxyMissingHelp":
    "Bu ana makinenin kullandığı proksi artık yok. Ana makineyi düzenleyip başka bir tane seçin.",
  "transcoding.sshHosts.proxyOffHelp":
    "Bu ana makinenin proksisi kapalı, bu yüzden ana makine kullanılmıyor.",
  "transcoding.sshHosts.dialogHelp":
    "Scryer, proksinin kendi kullanıcısı, anahtarı ve sabitlenmiş ana makine anahtarıyla bağlanır.",
  "transcoding.sshHosts.proxy": "SSH tüneli proksisi",
  "transcoding.sshHosts.proxyPlaceholder": "Bir proksi seçin",
  "transcoding.sshHosts.proxyOffOption": "{{name}} (kapalı)",
  "transcoding.sshHosts.proxyHelp":
    "Yalnızca SSH tüneli proksileri listelenir.",
  "transcoding.sshHosts.ffmpegPath": "ffmpeg yolu",
  "transcoding.sshHosts.ffmpegPathHelp":
    "Ana makinenin PATH'indeki bir program adı veya tam bir yol. ffmpeg için boş bırakın.",
  "transcoding.sshHosts.scratchDir": "Geçici klasör",
  "transcoding.sshHosts.scratchDirHelp":
    "Ana makinede kodlamaların çıktılarını yazdığı klasör.",
  "transcoding.sshHosts.removeTitle": "Kaldırılsın mı: {{name}}?",
  "transcoding.sshHosts.removeHelp":
    "Ana makine ve depolama eşlemeleri bu listeden çıkar. Ana makinede hiçbir şey değişmez.",
  "transcoding.sshHosts.test": "Test et",
  "transcoding.sshHosts.capabilitiesHelp":
    "Bu ana makinenin ffmpeg'inin son testte bildirdikleri: derlemesi, listeleri ve kodlayıcı seçenekleri. SSH ana makinelerinde donanım yoklanmaz.",
  "transcoding.sshHosts.neverTested": "Henüz test edilmedi.",
  "transcoding.sshHosts.forwardUnavailable":
    "Geri döngü adresinde ({{address}}) yönlendirme açılamıyor, bu yüzden yalnızca kaynağı bu ana makinede eşlenmiş işleri çalıştırır. {{cause}}",
  "transcoding.sshHosts.forwardRefusedCause":
    "SSH sunucusu yönlendirmeyi reddetti: AllowTcpForwarding ayarının bu kullanıcı için uzak yönlendirmeye izin verdiğini denetleyin.",
  "transcoding.sshHosts.lastTestPassed":
    "Son test başarılı ({{time}}): {{version}}",
  "transcoding.sshHosts.lastTestFailed":
    "Son test başarısız ({{time}}): {{problem}}",
  "transcoding.sshHosts.scratchNotChecked": "Geçici klasör denetlenemedi.",
  "transcoding.sshHosts.readiness.title": "Hazırlık denetimleri",
  "transcoding.sshHosts.readiness.notChecked": "Denetlenmedi",
  "transcoding.sshHosts.readiness.connection": "Bağlantı",
  "transcoding.sshHosts.readiness.connected": "Bağlı",
  "transcoding.sshHosts.readiness.notConnected": "Bağlı değil",
  "transcoding.sshHosts.readiness.ffmpeg": "ffmpeg",
  "transcoding.sshHosts.readiness.ffmpegNotFound": "Bulunamadı",
  "transcoding.sshHosts.readiness.encodersListed":
    "Listelenen video kodlayıcıları: {{encoders}}",
  "transcoding.sshHosts.readiness.noEncodersListed":
    "Listelenen video kodlayıcısı yok.",
  "transcoding.sshHosts.readiness.listingsUnread":
    "Okunmayan listeler: {{listings}}",
  "transcoding.sshHosts.readiness.scratchSpace": "Geçici alandaki boş yer",
  "transcoding.sshHosts.readiness.scratchSpaceOk":
    "{{free}} boş, alt sınır {{floor}}",
  "transcoding.sshHosts.readiness.scratchSpaceLow":
    "{{free}} boş, alt sınırın ({{floor}}) altında",
  "transcoding.sshHosts.readiness.scratchSpaceUnread": "Okunamadı",
};

export default tr;

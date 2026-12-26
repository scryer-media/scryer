import { useCallback, useEffect, useState } from "react";
import { useNavigate, useSearchParams } from "react-router";
import { useAuth } from "@/lib/hooks/use-auth";
import { useLanguage } from "@/lib/hooks/use-language";
import { ScryerGraphqlProvider } from "@/lib/graphql/urql-provider";
import { SetupWizardContainer } from "@/components/setup/setup-wizard-container";
import { TvSetupContainer } from "@/components/setup/tv/tv-setup-container";
import { isTvShell } from "@/lib/utils/tv-setup";
import { useBackendRestarting } from "@/lib/hooks/use-backend-restarting";
import { BackendRestartOverlay } from "@/components/common/backend-restart-overlay";
import { SetupIntroLoading } from "@/components/setup/setup-intro";
import { Toaster } from "@/components/ui/sonner";
import { GlobalStatusContext } from "@/lib/context/global-status-context";
import { useGlobalStatusToast } from "@/lib/hooks/use-global-status-toast";

// Setup has no status line, so a status only shows as its toast.
const ignoreStatusLine = () => {};

export default function SetupPage() {
  const { serviceRestarting } = useBackendRestarting();
  const { user, loading: authLoading } = useAuth();
  const navigate = useNavigate();
  const [searchParams] = useSearchParams();

  useEffect(() => {
    if (!serviceRestarting && !authLoading && !user) {
      navigate("/login", { replace: true });
    }
  }, [authLoading, user, navigate, serviceRestarting]);

  // On a television the whole of setup is drawn for a remote, and shows its
  // own messages; the desktop's toasts are not mounted there.
  const onTv = isTvShell(window.navigator.userAgent);
  const [languageError, setLanguageError] = useState<string | null>(null);
  const clearLanguageError = useCallback(() => setLanguageError(null), []);
  const { uiLanguage, t } = useLanguage(
    searchParams,
    onTv ? { onError: setLanguageError } : undefined,
  );

  const isReentry = searchParams.get("reentry") === "1";
  // Shared components report through the app's status context; setup sits
  // outside the app shell, so it provides its own.
  const setGlobalStatus = useGlobalStatusToast(ignoreStatusLine);

  if (serviceRestarting) {
    return <BackendRestartOverlay />;
  }

  if (authLoading) {
    return <SetupIntroLoading />;
  }

  if (!user) return null;

  if (onTv) {
    return (
      <ScryerGraphqlProvider language={uiLanguage}>
        <TvSetupContainer
          language={uiLanguage}
          error={languageError}
          onErrorShown={clearLanguageError}
        />
      </ScryerGraphqlProvider>
    );
  }

  return (
    <ScryerGraphqlProvider language={uiLanguage}>
      <GlobalStatusContext.Provider value={setGlobalStatus}>
        {/* The app's frame slot, so the palette wallpapers show behind setup too. */}
        <div data-slot="root-app-frame" className="text-[var(--scry-body)]">
          <SetupWizardContainer t={t} isReentry={isReentry} />
        </div>
        <Toaster position="bottom-right" duration={10000} expand={false} />
      </GlobalStatusContext.Provider>
    </ScryerGraphqlProvider>
  );
}

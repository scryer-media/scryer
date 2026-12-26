import { useCallback, useEffect, useState } from "react";
import { useNavigate, useSearchParams } from "react-router";

import { BackendRestartOverlay } from "@/components/common/backend-restart-overlay";
import { SetupIntroLoading } from "@/components/setup/setup-intro";
import { TvApp } from "@/components/tv/tv-app";
import { ScryerGraphqlProvider } from "@/lib/graphql/urql-provider";
import { useAuth } from "@/lib/hooks/use-auth";
import { useBackendRestarting } from "@/lib/hooks/use-backend-restarting";
import { useLanguage } from "@/lib/hooks/use-language";
import { useSetupCheck } from "@/lib/hooks/use-setup-check";

/** The app as the TV shell shows it. Setup comes first when it is not done. */
export default function TvPage() {
  const { serviceRestarting } = useBackendRestarting();
  const { user, loading: authLoading } = useAuth();
  const navigate = useNavigate();
  const [searchParams] = useSearchParams();
  // The TV app shows its own messages, so a failure here is handed to it.
  const [languageError, setLanguageError] = useState<string | null>(null);
  const clearLanguageError = useCallback(() => setLanguageError(null), []);
  const { uiLanguage } = useLanguage(searchParams, {
    onError: setLanguageError,
  });

  useEffect(() => {
    if (!serviceRestarting && !authLoading && !user) {
      navigate("/login", { replace: true });
    }
  }, [authLoading, user, navigate, serviceRestarting]);

  const setupChecked = useSetupCheck(
    !serviceRestarting && !authLoading && user != null,
  );

  if (serviceRestarting) return <BackendRestartOverlay />;
  if (authLoading || (user && !setupChecked)) return <SetupIntroLoading />;
  if (!user) return null;

  return (
    <ScryerGraphqlProvider language={uiLanguage}>
      <TvApp
        user={user}
        language={uiLanguage}
        error={languageError}
        onErrorShown={clearLanguageError}
      />
    </ScryerGraphqlProvider>
  );
}

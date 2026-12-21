import { useEffect, useMemo, useState } from "react";
import { GraphiQL } from "graphiql";
import "graphiql/setup-workers/vite";
import "graphiql/style.css";
import "./api-explorer.css";
import { SquareTerminal } from "lucide-react";
import { ApiExplorerEditorFont } from "./api-explorer-editor-font";
import { ApiExplorerRenameTab } from "./api-explorer-rename-tab";
import { useTheme } from "next-themes";
import { useTranslate } from "@/lib/context/translate-context";
import { useRefreshInstanceFeatures } from "@/lib/context/instance-features-context";
import { SingleSelectField } from "@/components/ui/select";
import { PageHeader } from "@/components/common/page-header";
import { cn } from "@/lib/utils";
import { PANEL_CLASS } from "@/lib/utils/panel-styles";
import { ViewLoadingFallback } from "@/components/common/view-loading-fallback";
import { getAuthToken } from "@/lib/hooks/use-auth";
import { getAuthlessWebClientProof } from "@/lib/authless-web-client";
import { getRuntimeGraphqlUrl } from "@/lib/runtime-config";
import { scryerFetch } from "@/lib/graphql/urql-client";
import {
  createApiExplorerTransport,
  type ApiExplorerMode,
} from "@/lib/graphql/api-explorer-transport";

type ExplorerTransport = ReturnType<typeof createApiExplorerTransport>;

function Editor({ mode }: { mode: ApiExplorerMode }) {
  const { resolvedTheme } = useTheme();
  const refresh = useRefreshInstanceFeatures();
  const [transport, setTransport] = useState<ExplorerTransport | null>(null);
  // Preserve drafts across navigation and refresh, limited to this browser tab's session.
  const storage = useMemo(() => {
    try {
      return window.sessionStorage;
    } catch {
      // Retain in-memory editing when browser privacy policies block storage.
      const values = new Map<string, string>();
      return {
        get length() {
          return values.size;
        },
        getItem: (key: string) => values.get(key) ?? null,
        setItem: (key: string, value: string) => {
          values.set(key, value);
        },
        removeItem: (key: string) => {
          values.delete(key);
        },
        clear: () => values.clear(),
      };
    }
  }, []);
  useEffect(() => {
    const next = createApiExplorerTransport({
      mode,
      url: new URL(getRuntimeGraphqlUrl(), window.location.origin).toString(),
      fetch: scryerFetch,
      getToken: getAuthToken,
      getProof: getAuthlessWebClientProof,
      onUnavailable: () => {
        void refresh();
      },
    });
    setTransport(next);
    return () => next.dispose();
  }, [mode, refresh]);
  if (!transport) return <ViewLoadingFallback />;
  return (
    <GraphiQL
      fetcher={transport.fetcher}
      storage={storage}
      shouldPersistHeaders={false}
      showPersistHeadersSettings={false}
      forcedTheme={resolvedTheme === "dark" ? "dark" : "light"}
      defaultQuery={"query {\n  scryerVersion\n}"}
      defaultEditorToolsVisibility="variables"
    >
      <ApiExplorerEditorFont />
      <ApiExplorerRenameTab />
    </GraphiQL>
  );
}

export default function ApiExplorerContainer() {
  const t = useTranslate();
  const [mode, setMode] = useState<ApiExplorerMode>("api-key");
  return (
    <section
      className="scryer-api-explorer flex h-[calc(100dvh-5rem)] min-h-[32rem] flex-col px-4 py-5 sm:px-6 md:px-[30px] md:py-[26px]"
      aria-label={t("uiAttr.API_explorer")}
    >
      <PageHeader
        trail={[t("nav.group.system")]}
        icon={SquareTerminal}
        title={t("uiAttr.API_explorer")}
        description={
          <>
            {t(
              mode === "api-key"
                ? "apiExplorer.apiKeyHelp"
                : "apiExplorer.oauthHelp",
            )}{" "}
            {t("apiExplorer.sessionHelp")}
          </>
        }
        actions={
          <SingleSelectField
            id="api-explorer-access-mode"
            label={t("apiExplorer.accessMode")}
            value={mode}
            onValueChange={(value) => {
              if (value === "api-key" || value === "oauth") setMode(value);
            }}
            options={[
              { value: "api-key", label: t("apiExplorer.apiKey") },
              { value: "oauth", label: t("apiExplorer.oauth") },
            ]}
            className="flex-row items-center gap-2.5"
            labelClassName="whitespace-nowrap text-[var(--scry-muted)]"
            triggerClassName="w-44"
          />
        }
        className="mb-5"
      />
      <div className={cn(PANEL_CLASS, "min-h-0 flex-1")}>
        {/* Replace the transport on mode changes without remounting unsaved editor tabs. */}
        <Editor mode={mode} />
      </div>
    </section>
  );
}

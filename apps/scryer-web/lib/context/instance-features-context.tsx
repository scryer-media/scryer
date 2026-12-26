import * as React from "react";
import { useClient } from "urql";
import { instanceFeaturesQuery } from "@/lib/graphql/queries";
import { AUTH_SESSION_CHANGED_EVENT, getAuthToken } from "@/lib/hooks/use-auth";
import { getRuntimeBasePath } from "@/lib/runtime-config";
import { scheduleAfterFirstPaint } from "@/lib/utils/scheduling";
import { decodeJwtPayload } from "@/lib/utils/jwt";
import type { InstanceFeatures } from "@/lib/types/settings";

/**
 * Until the query resolves, experimental surfaces stay hidden and personalized
 * discovery is assumed on. Those are the shipped defaults, so nothing flashes
 * open on a fresh install and no false "personalized discovery is off" hint
 * appears on an instance that has it on. Hidden subsystems are the exception:
 * none is assumed hidden, so an instance that shows them all never sees one
 * drop out of the menus when a read is slow or fails.
 */
export const DEFAULT_INSTANCE_FEATURES: InstanceFeatures = {
  apiExplorerEnabled: false,
  experimentalFeaturesEnabled: false,
  personalizedDiscoveryEnabled: true,
  transcodingDisabledByEnvironment: false,
  disabledFacets: [],
  adultContentAllowed: false,
  hiddenSubsystems: [],
  viewableFacets: null,
};

type InstanceFeaturesContextValue = {
  instanceFeatures: InstanceFeatures;
  /** A read of the switches has finished, or failed and left the defaults. */
  instanceFeaturesLoaded: boolean;
  refresh: () => Promise<void>;
};

const InstanceFeaturesContext =
  React.createContext<InstanceFeaturesContextValue | null>(null);

function normalizeInstanceFeatures(
  features: Partial<InstanceFeatures> | null | undefined,
): InstanceFeatures {
  return {
    apiExplorerEnabled: features?.apiExplorerEnabled ?? false,
    experimentalFeaturesEnabled:
      features?.experimentalFeaturesEnabled ??
      DEFAULT_INSTANCE_FEATURES.experimentalFeaturesEnabled,
    personalizedDiscoveryEnabled:
      features?.personalizedDiscoveryEnabled ??
      DEFAULT_INSTANCE_FEATURES.personalizedDiscoveryEnabled,
    transcodingDisabledByEnvironment:
      features?.transcodingDisabledByEnvironment ?? false,
    disabledFacets: features?.disabledFacets ?? [],
    adultContentAllowed: features?.adultContentAllowed ?? false,
    hiddenSubsystems: features?.hiddenSubsystems ?? [],
    viewableFacets: features?.viewableFacets ?? null,
  };
}

function sessionIdentity(): string | null {
  const token = getAuthToken();
  const claims = token ? decodeJwtPayload(token) : null;
  return claims?.sub ? JSON.stringify([claims.iss, claims.sub]) : null;
}

export function InstanceFeaturesProvider({
  children,
}: {
  children: React.ReactNode;
}) {
  const client = useClient();
  const [instanceFeatures, setInstanceFeatures] =
    React.useState<InstanceFeatures>(DEFAULT_INSTANCE_FEATURES);
  const [instanceFeaturesLoaded, setInstanceFeaturesLoaded] =
    React.useState(false);
  const requestSequenceRef = React.useRef(0);
  const sessionIdentityRef = React.useRef<string | null>(null);

  const loadInstanceFeatures = React.useCallback(async () => {
    const requestId = requestSequenceRef.current + 1;
    requestSequenceRef.current = requestId;

    // The query needs a session. On the login surface with no token the
    // defaults are authoritative, and firing it there turns every auth-session
    // flap into a rejected-request storm.
    if (typeof window !== "undefined" && getAuthToken() === null) {
      const basePath = getRuntimeBasePath();
      const loginPath = basePath === "/" ? "/login" : `${basePath}/login`;
      if (window.location.pathname.startsWith(loginPath)) {
        setInstanceFeatures(DEFAULT_INSTANCE_FEATURES);
        setInstanceFeaturesLoaded(false);
        return;
      }
    }

    try {
      const { data, error } = await client
        .query<{ instanceFeatures?: Partial<InstanceFeatures> | null }>(
          instanceFeaturesQuery,
          {},
          { requestPolicy: "network-only" },
        )
        .toPromise();
      if (error) {
        throw error;
      }
      if (requestSequenceRef.current !== requestId) return;
      setInstanceFeatures(normalizeInstanceFeatures(data?.instanceFeatures));
      setInstanceFeaturesLoaded(true);
    } catch (error) {
      if (requestSequenceRef.current !== requestId) return;
      // A failed re-read keeps whatever the last successful read returned, so
      // a dropped connection or a restarting server does not hide lists and
      // other switched surfaces until the next successful read. Before any
      // read has succeeded the defaults stand as the answer, so pages waiting
      // on the switches may decide.
      setInstanceFeaturesLoaded(true);
      console.warn("Failed to load instance features", error);
    }
  }, [client]);

  const refresh = React.useCallback(
    () => loadInstanceFeatures(),
    [loadInstanceFeatures],
  );

  React.useEffect(() => {
    if (typeof window === "undefined") {
      void loadInstanceFeatures();
      return undefined;
    }

    sessionIdentityRef.current = sessionIdentity();
    const handleAuthSessionChanged = () => {
      const identity = sessionIdentity();
      // MFA refreshes the same user's session while a gated form is pending.
      // Keep that form mounted so its one-time mutation result can be shown.
      if (identity === null || identity !== sessionIdentityRef.current) {
        setInstanceFeatures(DEFAULT_INSTANCE_FEATURES);
        setInstanceFeaturesLoaded(false);
      }
      sessionIdentityRef.current = identity;
      void loadInstanceFeatures();
    };
    const handleFocus = () => {
      void loadInstanceFeatures();
    };

    window.addEventListener(
      AUTH_SESSION_CHANGED_EVENT,
      handleAuthSessionChanged,
    );
    window.addEventListener("focus", handleFocus);
    const cancelScheduledQuery = scheduleAfterFirstPaint(() => {
      void loadInstanceFeatures();
    });
    return () => {
      requestSequenceRef.current += 1;
      cancelScheduledQuery();
      window.removeEventListener("focus", handleFocus);
      window.removeEventListener(
        AUTH_SESSION_CHANGED_EVENT,
        handleAuthSessionChanged,
      );
    };
  }, [loadInstanceFeatures]);

  const value = React.useMemo<InstanceFeaturesContextValue>(
    () => ({ instanceFeatures, instanceFeaturesLoaded, refresh }),
    [instanceFeatures, instanceFeaturesLoaded, refresh],
  );

  return (
    <InstanceFeaturesContext.Provider value={value}>
      {children}
    </InstanceFeaturesContext.Provider>
  );
}

/**
 * Read the instance-wide switches.
 *
 * Outside the provider this returns the shipped defaults rather than throwing,
 * so isolated component tests and any surface rendered before the provider
 * mounts still behave as an install with experimental features off.
 */
export function useInstanceFeatures(): InstanceFeatures {
  return (
    React.useContext(InstanceFeaturesContext)?.instanceFeatures ??
    DEFAULT_INSTANCE_FEATURES
  );
}

/** Refresh the switches, for example right after an administrator saves them. */
export function useRefreshInstanceFeatures(): () => Promise<void> {
  const value = React.useContext(InstanceFeaturesContext);
  return React.useMemo(
    () => value?.refresh ?? (() => Promise.resolve()),
    [value],
  );
}

/** Whether surfaces that are still being finished should render. */
export function useExperimentalFeaturesEnabled(): boolean {
  return useInstanceFeatures().experimentalFeaturesEnabled;
}

/**
 * Whether the switches have been read. Until then the defaults stand in, so a
 * page that exists only behind a switch should wait on this before deciding
 * the page is unavailable. Outside the provider the defaults are the answer.
 */
export function useInstanceFeaturesLoaded(): boolean {
  return (
    React.useContext(InstanceFeaturesContext)?.instanceFeaturesLoaded ?? true
  );
}

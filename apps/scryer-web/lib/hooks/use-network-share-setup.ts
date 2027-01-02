import * as React from "react";
import { useClient } from "urql";

import { useTranslate } from "@/lib/context/translate-context";
import {
  hasGraphQlErrorReason,
  userFacingGraphQlErrorMessage,
} from "@/lib/graphql/error-message";
import {
  addNetworkShareMutation,
  listNetworkServerSharesMutation,
  localNetworkServersQuery,
} from "@/lib/graphql/network-shares";
import {
  GUEST_ACCOUNT,
  accountIsReady,
  chosenServer,
  parseServerAddress,
  serverLabel,
  shareInput,
  type ChosenServer,
  type FoundServer,
  type ShareAccount,
} from "@/lib/utils/network-share-setup";

export type AddedShare = {
  id: string;
  host: string;
  port: number;
  share: string;
  username: string;
  domain: string;
  requireEncryption: boolean;
  root: string;
};

export type ShareSetupStep = "server" | "account" | "share";

type Search =
  | { status: "searching" }
  | { status: "done"; servers: FoundServer[] }
  | { status: "failed" };

type Busy = "connect" | "add" | null;

/**
 * Adding a network share: search the network for servers, pick or type
 * one, sign in as a guest or with an account, pick a share. A server is
 * tried as a guest first, which sends no password; one that takes guests
 * goes straight to its shares.
 */
export function useNetworkShareSetup(onAdded: (share: AddedShare) => void) {
  const client = useClient();
  const t = useTranslate();
  const [step, setStep] = React.useState<ShareSetupStep>("server");
  const [search, setSearch] = React.useState<Search>({ status: "searching" });
  const [server, setServer] = React.useState<ChosenServer | null>(null);
  // The name a found server gave, shown in place of its address.
  const [givenName, setGivenName] = React.useState<string | null>(null);
  const [account, setAccount] = React.useState<ShareAccount>(GUEST_ACCOUNT);
  const [offered, setOffered] = React.useState<string[]>([]);
  const [share, setShare] = React.useState("");
  const [busy, setBusy] = React.useState<Busy>(null);
  const [error, setError] = React.useState<string | null>(null);
  // Only the newest search and the newest connection are listened to.
  const searchTicket = React.useRef(0);
  const workTicket = React.useRef(0);

  const findServers = React.useCallback(() => {
    const ticket = ++searchTicket.current;
    // What went wrong before says nothing about the new search.
    setError(null);
    setSearch({ status: "searching" });
    void client
      .query<{ localNetworkServers: FoundServer[] }>(
        localNetworkServersQuery,
        {},
        { requestPolicy: "network-only" },
      )
      .toPromise()
      .then((result) => {
        if (ticket !== searchTicket.current) return;
        if (result.error || !result.data) setSearch({ status: "failed" });
        else
          setSearch({
            status: "done",
            servers: result.data.localNetworkServers,
          });
      });
  }, [client]);

  React.useEffect(() => {
    findServers();
    return () => {
      searchTicket.current += 1;
      workTicket.current += 1;
    };
  }, [findServers]);

  const fail = React.useCallback(
    (cause: unknown) =>
      setError(
        userFacingGraphQlErrorMessage(cause, t("networkShares.failed"), t),
      ),
    [t],
  );

  /** Asks `target` for its shares as `as`, and moves to the step that follows. */
  const connect = React.useCallback(
    async (target: ChosenServer, as: ShareAccount, wanted: string) => {
      const ticket = ++workTicket.current;
      setBusy("connect");
      setError(null);
      const result = await client
        .mutation<{ listNetworkServerShares: string[] }>(
          listNetworkServerSharesMutation,
          { input: shareInput(target, as, "") },
        )
        .toPromise();
      if (ticket !== workTicket.current) return;
      setBusy(null);
      setServer(target);
      setAccount(as);
      if (result.error || !result.data) {
        const guestRefused =
          as.guest &&
          hasGraphQlErrorReason(
            result.error,
            "NETWORK_SHARE_SIGN_IN_REFUSED",
            "VALIDATION_ERROR",
          );
        if (guestRefused) {
          // The usual answer of a server that wants an account: ask for one.
          setAccount({ ...as, guest: false });
          setStep("account");
          return;
        }
        // Any other trouble is shown where the attempt was made.
        fail(result.error);
        if (!as.guest) setStep("account");
        return;
      }
      setOffered(result.data.listNetworkServerShares);
      setShare(wanted);
      setStep("share");
    },
    [client, fail],
  );

  const chooseFound = React.useCallback(
    (found: FoundServer) => {
      setGivenName(found.name);
      void connect(
        chosenServer(found),
        { ...GUEST_ACCOUNT, domain: found.domain ?? "" },
        "",
      );
    },
    [connect],
  );

  /** False when what was typed names no server. */
  const chooseTyped = React.useCallback(
    (typed: string): boolean => {
      const address = parseServerAddress(typed);
      if (!address) return false;
      setGivenName(null);
      void connect(
        { host: address.host, port: address.port },
        GUEST_ACCOUNT,
        address.share,
      );
      return true;
    },
    [connect],
  );

  const signIn = React.useCallback(() => {
    if (server && accountIsReady(account)) void connect(server, account, share);
  }, [account, connect, server, share]);

  const add = React.useCallback(
    async (name: string) => {
      if (!server || !name.trim()) return;
      const ticket = ++workTicket.current;
      setBusy("add");
      setError(null);
      const result = await client
        .mutation<{ addNetworkShare: AddedShare }>(addNetworkShareMutation, {
          input: shareInput(server, account, name),
        })
        .toPromise();
      if (ticket !== workTicket.current) return;
      setBusy(null);
      if (result.error || !result.data) fail(result.error);
      else onAdded(result.data.addNetworkShare);
    },
    [account, client, fail, onAdded, server],
  );

  /** One step back; from the first step there is nowhere to go. */
  const back = React.useCallback(() => {
    workTicket.current += 1;
    setBusy(null);
    setError(null);
    setStep((current) => {
      // A guest never saw the account step; it goes back to the servers.
      if (current === "share" && !account.guest) return "account";
      return "server";
    });
  }, [account.guest]);

  /** Signing in as a guest or with an account, after an attempt as the other. */
  const setGuest = React.useCallback((guest: boolean) => {
    setError(null);
    setAccount((current) => ({ ...current, guest }));
  }, []);

  const useAccount = React.useCallback(() => {
    setGuest(false);
    setStep("account");
  }, [setGuest]);

  return {
    step,
    search,
    findServers,
    server,
    serverName: givenName ?? (server ? serverLabel(server) : ""),
    account,
    setAccount,
    setGuest,
    offered,
    share,
    setShare,
    busy,
    error,
    chooseFound,
    chooseTyped,
    signIn,
    useAccount,
    add,
    back,
  };
}

export type NetworkShareSetup = ReturnType<typeof useNetworkShareSetup>;

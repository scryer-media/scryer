import * as React from "react";
import { History, X } from "lucide-react";
import { useLocation, useNavigate } from "react-router";
import { useClient } from "urql";

import { Choice, TvField, useLanding } from "@/components/setup/tv/tv-kit";
import { useTranslate } from "@/lib/context/translate-context";
import { facetById } from "@/lib/facets/registry";
import { useCatalogFacets } from "@/lib/facets/use-facets";
import { userFacingGraphQlErrorMessage } from "@/lib/graphql/error-message";
import { tvAddTitleMutation } from "@/lib/graphql/mutations";
import {
  searchMetadataMultiQuery,
  tvOwnedTitlesQuery,
  tvSearchTitlesQuery,
} from "@/lib/graphql/queries";
import type { MetadataTvdbSearchItem } from "@/lib/graphql/smg-queries";
import type { AuthUser } from "@/lib/hooks/use-auth";
import { metadataLanguageForUi } from "@/lib/i18n";
import type { Facet } from "@/lib/types";
import type { MetadataCatalogAddOptions } from "@/lib/hooks/use-global-search";
import { addTitleInput } from "@/lib/utils/add-title-input";
import { metadataResultIdentityKey } from "@/lib/utils/metadata-result-identity";
import { hasAnyPrivilegedLibraryAccess } from "@/lib/utils/permissions";
import { tvAddStep } from "@/lib/utils/tv-add";
import { tvTitlePath } from "@/lib/utils/tv-app";
import {
  parseTvRecentSearches,
  TV_SEARCH_LIMIT,
  TV_SEARCH_PATH,
  TV_SEARCH_REST_MS,
  tvOwnedKeys,
  tvOwnershipQuestion,
  tvRecentSearchesKey,
  tvSearchSections,
  tvSearchText,
  withTvRecentSearch,
  type TvOwnedTitle,
  type TvSearchSection,
} from "@/lib/utils/tv-search";

import { TvAdd } from "./tv-add";
import "./tv-browse.css";
import {
  Poster,
  PosterGhosts,
  ScreenState,
  useTvToast,
  type TvPosterTitle,
} from "./tv-parts";
import { TvCardRow, TvRows } from "./tv-rows";

type OwnedPoster = TvPosterTitle & { facet: Facet };

type Found = {
  /** The text these results answer. */
  text: string;
  library: OwnedPoster[];
  sections: TvSearchSection<MetadataTvdbSearchItem>[];
  /** The library answered; the search for new titles did not. */
  newFailed: boolean;
};

type Search =
  | { state: "idle" }
  | { state: "searching"; text: string }
  | { state: "failed"; text: string; message: string }
  | ({ state: "found" } & Found);

/**
 * What the screen showed when it was left, so BACK from a title returns to
 * the same results and poster without searching again. It lasts as long as
 * the page does.
 */
let kept: { typed: string; search: Search; focusId: string | null } | null =
  null;

/** A found title's place in the results; it names it in the history too. */
function foundId(facet: Facet, item: MetadataTvdbSearchItem): string {
  return `${facet}:${metadataResultIdentityKey(item) || item.name}`;
}

function asPoster(facet: Facet, item: MetadataTvdbSearchItem): TvPosterTitle {
  return {
    id: foundId(facet, item),
    name: item.name,
    year: item.year,
    posterUrl: item.posterUrl,
    backgroundUrl: null,
    createdAt: "",
    runtimeMinutes: item.runtimeMinutes,
    mediaResolution: null,
    mediaHdr: null,
    sizeBytes: null,
  };
}

/** This viewer's last searches, kept on the device and nowhere else. */
function useRecentSearches(userId: string) {
  const key = tvRecentSearchesKey(userId);
  const [recent, setRecent] = React.useState<string[]>(() => {
    try {
      return parseTvRecentSearches(window.localStorage.getItem(key));
    } catch {
      return [];
    }
  });
  const keep = (next: string[]) => {
    setRecent(next);
    try {
      if (next.length > 0) {
        window.localStorage.setItem(key, JSON.stringify(next));
      } else {
        window.localStorage.removeItem(key);
      }
    } catch {
      // Without storage the list lasts as long as the screen does.
    }
  };
  return {
    recent,
    remember: (text: string) => keep(withTvRecentSearch(recent, text)),
    forget: (text: string) => keep(recent.filter((held) => held !== text)),
  };
}

function RecentSearches({
  recent,
  onPick,
  onForget,
  onEmptied,
}: {
  recent: readonly string[];
  onPick: (text: string) => void;
  onForget: (text: string) => void;
  /** The last one was cleared, so the remote needs another place. */
  onEmptied: () => void;
}) {
  const t = useTranslate();
  const box = React.useRef<HTMLElement | null>(null);
  // Clearing a line leaves the remote on the line that took its place.
  const cleared = React.useRef<number | null>(null);
  React.useEffect(() => {
    const at = cleared.current;
    cleared.current = null;
    if (at == null) return;
    const left = Array.from(
      box.current?.querySelectorAll<HTMLElement>(".tva-recent-drop") ?? [],
    );
    left[Math.min(at, left.length - 1)]?.focus({ preventScroll: true });
  }, [recent]);
  return (
    <section ref={box} className="tva-recent">
      <h2>{t("tvApp.recentSearches")}</h2>
      {recent.map((text, index) => (
        <div key={text} className="tva-recent-row">
          <Choice
            className="tva-recent-text tva-focus"
            onClick={() => onPick(text)}
          >
            <History size={28} strokeWidth={1.8} aria-hidden="true" />
            <span>{text}</span>
          </Choice>
          <Choice
            className="tva-recent-drop tva-focus"
            aria-label={t("tvApp.removeRecentSearch", { text })}
            onClick={() => {
              cleared.current = index;
              if (recent.length === 1) onEmptied();
              onForget(text);
            }}
          >
            <X size={28} strokeWidth={2} aria-hidden="true" />
          </Choice>
        </div>
      ))}
    </section>
  );
}

/** Search the library and, for someone who may add, everything else. */
export function TvSearch({
  user,
  language,
}: {
  user: AuthUser;
  language: string;
}) {
  const t = useTranslate();
  const navigate = useNavigate();
  const location = useLocation();
  const client = useClient();
  const toast = useTvToast();
  const facets = useCatalogFacets();
  const mayAdd = hasAnyPrivilegedLibraryAccess(user);
  const { recent, remember, forget } = useRecentSearches(user.id);

  const [typed, setTyped] = React.useState(() => kept?.typed ?? "");
  const [search, setSearch] = React.useState<Search>(
    () => kept?.search ?? { state: "idle" },
  );
  const [focusId, setFocusId] = React.useState<string | null>(
    () => kept?.focusId ?? null,
  );
  React.useEffect(() => {
    kept = { typed, search, focusId };
  }, [typed, search, focusId]);

  // One search at a time; a newer one makes older answers stale.
  const asking = React.useRef(0);
  const shown = facets.facets;
  const run = React.useCallback(
    async (text: string) => {
      const ticket = ++asking.current;
      setSearch({ state: "searching", text });
      const libraryRead = client
        .query<{ titles?: { items: OwnedPoster[] } | null }>(
          tvSearchTitlesQuery,
          { query: text, limit: TV_SEARCH_LIMIT },
          { requestPolicy: "network-only" },
        )
        .toPromise();
      const foundRead = mayAdd
        ? client
            .query<{
              searchMetadataMulti?: Record<
                string,
                MetadataTvdbSearchItem[] | undefined
              > | null;
            }>(
              searchMetadataMultiQuery,
              {
                query: text,
                limit: TV_SEARCH_LIMIT,
                language: metadataLanguageForUi(language),
              },
              { requestPolicy: "network-only" },
            )
            .toPromise()
        : null;
      const [library, found] = await Promise.all([libraryRead, foundRead]);
      if (ticket !== asking.current) return;
      const visible = new Set(shown.map((facet) => facet.id));
      const held = (library.data?.titles?.items ?? []).filter((title) =>
        visible.has(title.facet),
      );
      // What the library holds is still worth showing when only the search
      // for new titles failed.
      if (!library.error && found?.error && held.length > 0) {
        setSearch({
          state: "found",
          text,
          library: held,
          sections: [],
          newFailed: true,
        });
        return;
      }
      const failure = library.error ?? found?.error;
      if (failure) {
        setSearch({
          state: "failed",
          text,
          message: userFacingGraphQlErrorMessage(
            failure,
            t("tvApp.loadFailed"),
            t,
          ),
        });
        return;
      }
      const multi = found?.data?.searchMetadataMulti ?? {};
      // SMG names its groups in the plural; the rows are keyed by kind.
      const byKind: Record<string, MetadataTvdbSearchItem[] | undefined> = {
        movie: multi.movies,
        series: multi.series,
        anime: multi.anime,
      };
      const question = tvOwnershipQuestion(byKind);
      let owned = new Set<string>();
      if (question.smg.length > 0 || question.tvdb.length > 0) {
        const answer = await client
          .query<{ bySmg: TvOwnedTitle[]; byTvdb: TvOwnedTitle[] }>(
            tvOwnedTitlesQuery,
            question,
            { requestPolicy: "network-only" },
          )
          .toPromise();
        if (ticket !== asking.current) return;
        // Without an answer nothing is hidden; adding a held title opens it.
        owned = tvOwnedKeys([
          ...(answer.data?.bySmg ?? []),
          ...(answer.data?.byTvdb ?? []),
        ]);
      }
      setSearch({
        state: "found",
        text,
        library: held,
        sections: tvSearchSections(byKind, shown, owned),
        newFailed: false,
      });
    },
    [client, language, mayAdd, shown, t],
  );

  // Typing searches once it rests; the keyboard's own key searches at once.
  const rest = React.useRef<number | null>(null);
  const cancelRest = () => {
    if (rest.current != null) window.clearTimeout(rest.current);
    rest.current = null;
  };
  React.useEffect(() => cancelRest, []);
  // A search the screen was left in the middle of goes out again.
  const unfinished = React.useRef(
    search.state === "searching" ? search.text : null,
  );
  React.useEffect(() => {
    if (unfinished.current != null) void run(unfinished.current);
    unfinished.current = null;
  }, [run]);

  const screen = React.useRef<HTMLDivElement | null>(null);
  const results = React.useRef<HTMLDivElement | null>(null);
  const landOnResults = React.useRef(false);
  const onType = (value: string) => {
    setTyped(value);
    landOnResults.current = false;
    const text = tvSearchText(value);
    if (!text) {
      cancelRest();
      asking.current += 1;
      setFocusId(null);
      setSearch({ state: "idle" });
      return;
    }
    // A space at the end asks for nothing new.
    if (search.state !== "idle" && search.text === text) return;
    // What the last text found is not an answer to this one.
    cancelRest();
    asking.current += 1;
    setFocusId(null);
    setSearch({ state: "searching", text });
    rest.current = window.setTimeout(() => {
      rest.current = null;
      void run(text);
    }, TV_SEARCH_REST_MS);
  };
  const moveToResults = () => {
    landOnResults.current = false;
    const active = document.activeElement;
    // Someone who went to the side menu meanwhile stays there.
    if (
      active instanceof HTMLElement &&
      active !== document.body &&
      !screen.current?.contains(active)
    ) {
      return;
    }
    results.current
      ?.querySelector<HTMLElement>("button[data-tvf]")
      ?.focus({ preventScroll: true });
  };
  const toField = () =>
    screen.current
      ?.querySelector<HTMLElement>(".tva-find-field [data-tvf]")
      ?.focus({ preventScroll: true });
  /** Search for a whole text at once and go to what it finds. */
  const searchNow = (text: string) => {
    toField();
    cancelRest();
    setTyped(text);
    landOnResults.current = true;
    void run(text);
  };
  const onEnter = () => {
    const text = tvSearchText(typed);
    if (!text) return;
    remember(text);
    if (search.state === "found" && search.text === text) {
      // After the field has closed and taken the remote back.
      window.requestAnimationFrame(moveToResults);
      return;
    }
    landOnResults.current = true;
    const asked = search.state === "searching" && rest.current == null;
    if (asked && search.text === text) return;
    cancelRest();
    void run(text);
  };
  React.useEffect(() => {
    if (search.state === "found" && landOnResults.current) moveToResults();
  }, [search]);

  // A chosen title is a step in the history, so BACK returns to the results.
  const pickId =
    typeof location.state?.tvPick === "string" ? location.state.tvPick : null;
  const addStep = tvAddStep(location.state?.tvAdd);
  const picked = React.useMemo(() => {
    if (!pickId || search.state !== "found") return null;
    for (const section of search.sections) {
      for (const item of section.items) {
        if (foundId(section.facet, item) === pickId) {
          return { facet: section.facet, item };
        }
      }
    }
    return null;
  }, [pickId, search]);

  const [adding, setAdding] = React.useState(false);
  const add = async (
    facet: Facet,
    item: MetadataTvdbSearchItem,
    options: MetadataCatalogAddOptions,
  ) => {
    if (adding) return;
    setAdding(true);
    const result = await client
      .mutation<{
        addTitle: {
          title: { id: string; name: string; facet: Facet };
          reusedExistingTitle: boolean;
        };
      }>(tvAddTitleMutation, {
        input: addTitleInput(item, facet, options),
      })
      .toPromise();
    setAdding(false);
    const added = result.data?.addTitle;
    if (result.error || !added) {
      toast({
        text: userFacingGraphQlErrorMessage(
          result.error,
          t("tvApp.addFailed"),
          t,
        ),
        bad: true,
      });
      return;
    }
    toast({
      text: t(
        added.reusedExistingTitle
          ? "tvApp.alreadyInLibrary"
          : "status.catalogAddSuccess",
        { name: added.title.name },
      ),
    });
    // The search is done with: the next visit starts with an empty field.
    setTyped("");
    setSearch({ state: "idle" });
    setFocusId(null);
    kept = { typed: "", search: { state: "idle" }, focusId: null };
    const view = facetById(added.title.facet)?.viewId;
    if (view) {
      navigate(tvTitlePath(view, added.title.id), { replace: true });
    } else {
      navigate(-1);
    }
  };

  useLanding(`search:${pickId ?? "results"}:${addStep ?? ""}`);

  if (picked) {
    return (
      <div className="tva-lib">
        <TvAdd
          key={pickId}
          pickId={pickId ?? ""}
          step={addStep}
          facet={picked.facet}
          item={picked.item}
          user={user}
          busy={adding}
          onAdd={(options) => void add(picked.facet, picked.item, options)}
        />
      </div>
    );
  }

  const nothing =
    search.state === "found" &&
    search.library.length === 0 &&
    search.sections.length === 0;
  return (
    <TvRows ref={screen} className="tva-lib">
      <h1 className="sr-only">{t("label.search")}</h1>
      <div className="tva-find-field">
        <TvField
          label={t(mayAdd ? "tvApp.searchPrompt" : "libraryGraph.inLibrary")}
          first={focusId == null}
          type="search"
          startOver
          value={typed}
          onChange={onType}
          onEnter={onEnter}
        />
      </div>
      {search.state === "idle" ? (
        recent.length > 0 ? (
          <RecentSearches
            recent={recent}
            onPick={(text) => {
              remember(text);
              searchNow(text);
            }}
            onForget={forget}
            onEmptied={toField}
          />
        ) : null
      ) : search.state === "failed" ? (
        <div className="tva-find-state">
          <ScreenState
            title={t("tvApp.loadFailed")}
            note={search.message}
            onRetry={() => searchNow(search.text)}
          />
        </div>
      ) : nothing ? (
        <div className="tva-find-state">
          <ScreenState title={t("status.nothingFound")} />
        </div>
      ) : search.state === "searching" ? (
        <div className="tva-results" role="status" aria-busy="true">
          <div className="tva-strip">
            <PosterGhosts count={8} />
          </div>
        </div>
      ) : (
        <div ref={results} className="tva-results">
          {search.library.length > 0 ? (
            <TvCardRow>
              <div className="tva-row-head">
                <h2>{t("libraryGraph.inLibrary")}</h2>
              </div>
              <div className="tva-strip" data-tvf-scroll="">
                {search.library.map((title) => {
                  const facet = facetById(title.facet);
                  return (
                    <Poster
                      key={title.id}
                      title={title}
                      icon={facet?.icon}
                      first={title.id === focusId}
                      onFocus={() => setFocusId(title.id)}
                      onOpen={() => {
                        if (!facet) return;
                        remember(search.text);
                        navigate(tvTitlePath(facet.viewId, title.id));
                      }}
                    />
                  );
                })}
              </div>
            </TvCardRow>
          ) : null}
          {search.newFailed ? (
            <div className="tva-row-head" role="status">
              <span>{t("tvApp.searchNewFailed")}</span>
            </div>
          ) : null}
          {search.sections.map((section) => {
            const definition = facetById(section.facet);
            return (
              <TvCardRow key={section.facet}>
                <div className="tva-row-head">
                  <h2>
                    {definition ? t(definition.navLabelKey) : section.facet}
                  </h2>
                  <span>{t("tvApp.searchNew")}</span>
                </div>
                <div className="tva-strip" data-tvf-scroll="">
                  {section.items.map((item) => {
                    const poster = asPoster(section.facet, item);
                    return (
                      <Poster
                        key={poster.id}
                        title={poster}
                        icon={definition?.icon}
                        first={poster.id === focusId}
                        onFocus={() => setFocusId(poster.id)}
                        onOpen={() => {
                          remember(search.text);
                          navigate(TV_SEARCH_PATH, {
                            state: { tvPick: poster.id },
                          });
                        }}
                      />
                    );
                  })}
                </div>
              </TvCardRow>
            );
          })}
        </div>
      )}
    </TvRows>
  );
}

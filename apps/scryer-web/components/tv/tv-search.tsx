import * as React from "react";
import { ArrowLeft, Plus } from "lucide-react";
import { useLocation, useNavigate } from "react-router";
import { useClient } from "urql";

import { TvButton, TvField, useLanding } from "@/components/setup/tv/tv-kit";
import { formatRuntimeFromMinutes } from "@/components/views/series-overview/helpers";
import { useTranslate } from "@/lib/context/translate-context";
import { defaultMonitorTypeForFacet } from "@/lib/facets/helpers";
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
import { addTitleInput } from "@/lib/utils/add-title-input";
import { metadataResultIdentityKey } from "@/lib/utils/metadata-result-identity";
import { hasAnyPrivilegedLibraryAccess } from "@/lib/utils/permissions";
import { selectPosterVariantUrl } from "@/lib/utils/poster-images";
import { tvTitlePath } from "@/lib/utils/tv-app";
import {
  TV_SEARCH_LIMIT,
  TV_SEARCH_PATH,
  TV_SEARCH_REST_MS,
  tvOwnedKeys,
  tvOwnershipQuestion,
  tvSearchSections,
  tvSearchText,
  type TvOwnedTitle,
  type TvSearchSection,
} from "@/lib/utils/tv-search";

import {
  Meta,
  Poster,
  PosterGhosts,
  ScreenState,
  useTvToast,
  type TvPosterTitle,
} from "./tv-parts";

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

/** One found title, large, with the one thing to do about it. */
function Pick({
  facet,
  item,
  busy,
  onAdd,
  onBack,
}: {
  facet: Facet;
  item: MetadataTvdbSearchItem;
  busy: boolean;
  onAdd: () => void;
  onBack: () => void;
}) {
  const t = useTranslate();
  const definition = facetById(facet);
  const poster = selectPosterVariantUrl(item.posterUrl, "w250") ?? null;
  return (
    <div className="tva-find-pick">
      <div className="tva-find-art">
        {poster ? <img src={poster} alt="" /> : <span>{item.name}</span>}
      </div>
      <div className="tva-find-text">
        <h1 className={`tva-name${item.name.length > 28 ? " is-long" : ""}`}>
          {item.name}
        </h1>
        <Meta
          facts={[
            item.year ? String(item.year) : null,
            formatRuntimeFromMinutes(item.runtimeMinutes),
          ]}
        />
        {item.overview ? <p className="tva-overview">{item.overview}</p> : null}
        <div className="tva-actions">
          <TvButton
            kind="primary"
            icon={Plus}
            first
            unavailable={busy}
            onClick={onAdd}
          >
            {t("tvApp.addTo", {
              library: definition ? t(definition.navLabelKey) : facet,
            })}
          </TvButton>
          <TvButton icon={ArrowLeft} onClick={onBack}>
            {t("label.back")}
          </TvButton>
        </div>
      </div>
    </div>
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
  const results = React.useRef<HTMLDivElement | null>(null);
  const landOnResults = React.useRef(false);
  const onType = (value: string) => {
    setTyped(value);
    setFocusId(null);
    cancelRest();
    const text = tvSearchText(value);
    if (!text) {
      asking.current += 1;
      setSearch({ state: "idle" });
      return;
    }
    rest.current = window.setTimeout(() => void run(text), TV_SEARCH_REST_MS);
  };
  const onEnter = () => {
    const text = tvSearchText(typed);
    if (!text) return;
    landOnResults.current = true;
    if (search.state === "found" && search.text === text) {
      moveToResults();
      return;
    }
    cancelRest();
    void run(text);
  };
  const moveToResults = () => {
    landOnResults.current = false;
    results.current
      ?.querySelector<HTMLElement>("button[data-tvf]")
      ?.focus({ preventScroll: true });
  };
  React.useEffect(() => {
    if (search.state === "found" && landOnResults.current) moveToResults();
  }, [search]);

  // A chosen title is a step in the history, so BACK returns to the results.
  const pickId =
    typeof location.state?.tvPick === "string" ? location.state.tvPick : null;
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
  const add = async (facet: Facet, item: MetadataTvdbSearchItem) => {
    if (adding) return;
    setAdding(true);
    const result = await client
      .mutation<{
        addTitle: {
          title: { id: string; name: string; facet: Facet };
          reusedExistingTitle: boolean;
        };
      }>(tvAddTitleMutation, {
        input: addTitleInput(item, facet, {
          seasonFolder: facet !== "MOVIE",
          monitorType: defaultMonitorTypeForFacet(facet),
        }),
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
    // The results no longer hold it; the next visit searches again.
    kept = { typed, search: { state: "idle" }, focusId: null };
    const view = facetById(added.title.facet)?.viewId;
    if (view) {
      navigate(tvTitlePath(view, added.title.id), { replace: true });
    } else {
      navigate(-1);
    }
  };

  useLanding(`search:${pickId ?? "results"}`);

  if (picked) {
    return (
      <div className="tva-lib">
        <Pick
          facet={picked.facet}
          item={picked.item}
          busy={adding}
          onAdd={() => void add(picked.facet, picked.item)}
          onBack={() => navigate(-1)}
        />
      </div>
    );
  }

  const nothing =
    search.state === "found" &&
    search.library.length === 0 &&
    search.sections.length === 0;
  return (
    <div className="tva-lib">
      <div className="tva-lib-head">
        <h1>{t("label.search")}</h1>
      </div>
      <div className="tva-find-field">
        <TvField
          label={t(mayAdd ? "tvApp.searchPrompt" : "libraryGraph.inLibrary")}
          first={focusId == null}
          type="search"
          value={typed}
          onChange={onType}
          onEnter={onEnter}
        />
      </div>
      {search.state === "failed" ? (
        <ScreenState
          title={t("tvApp.loadFailed")}
          note={search.message}
          onRetry={() => void run(search.text)}
        />
      ) : nothing ? (
        <ScreenState title={t("status.nothingFound")} />
      ) : (
        <div ref={results} className="tva-find-rows" data-tvf-scroll="">
          {search.state === "searching" ? (
            <div className="tva-strip" role="status" aria-busy="true">
              <PosterGhosts count={8} />
            </div>
          ) : null}
          {search.state === "found" && search.library.length > 0 ? (
            <section>
              <div className="tva-row-head">
                <h2>{t("libraryGraph.inLibrary")}</h2>
              </div>
              <div className="tva-strip">
                {search.library.map((title) => (
                  <Poster
                    key={title.id}
                    title={title}
                    first={title.id === focusId}
                    onFocus={() => setFocusId(title.id)}
                    onOpen={() => {
                      const view = facetById(title.facet)?.viewId;
                      if (view) navigate(tvTitlePath(view, title.id));
                    }}
                  />
                ))}
              </div>
            </section>
          ) : null}
          {search.state === "found" && search.newFailed ? (
            <div className="tva-row-head" role="status">
              <span>{t("tvApp.searchNewFailed")}</span>
            </div>
          ) : null}
          {search.state === "found"
            ? search.sections.map((section) => {
                const definition = facetById(section.facet);
                return (
                  <section key={section.facet}>
                    <div className="tva-row-head">
                      <h2>
                        {definition ? t(definition.navLabelKey) : section.facet}
                      </h2>
                      <span>{t("tvApp.searchNew")}</span>
                    </div>
                    <div className="tva-strip">
                      {section.items.map((item) => {
                        const poster = asPoster(section.facet, item);
                        return (
                          <Poster
                            key={poster.id}
                            title={poster}
                            first={poster.id === focusId}
                            onFocus={() => setFocusId(poster.id)}
                            onOpen={() =>
                              navigate(TV_SEARCH_PATH, {
                                state: { tvPick: poster.id },
                              })
                            }
                          />
                        );
                      })}
                    </div>
                  </section>
                );
              })
            : null}
        </div>
      )}
    </div>
  );
}

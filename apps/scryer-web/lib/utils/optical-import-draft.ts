/**
 * What was picked for a disc import so far. The server keeps it; the
 * functions here read it, and work out what an edit makes of it, so the
 * dialog shows an edit at once and sends none that changes nothing.
 */

import type {
  OpticalDraftOrigin,
  OpticalDraftTitle,
  OpticalDraftTitleInput,
  OpticalImportDraft,
} from "../graphql/optical.ts";
import type { OpticalEpisodeAssignments } from "./optical-mapping.ts";
import type { OpticalTitlePiecesInput } from "./optical-piece-types.ts";
import type { TitleSplit } from "./optical-pieces.ts";

export const EMPTY_OPTICAL_DRAFT: OpticalImportDraft = {
  titleId: null,
  titleName: null,
  titleFacet: null,
  qualityProfileId: null,
  titles: [],
  pieces: [],
};

/**
 * Whether something was picked for a library title the viewer may not see:
 * the server names no title then, though the draft is not empty.
 */
export function draftTargetHidden(draft: OpticalImportDraft): boolean {
  return (
    draft.titleId === null &&
    (draft.titles.length > 0 || draft.pieces.length > 0)
  );
}

/** The chosen titles with their episodes, whoever chose them. */
export function draftAssignments(
  draft: OpticalImportDraft,
): OpticalEpisodeAssignments {
  return new Map(
    draft.titles
      .filter(
        (title) => title.state === "CHOSEN" && title.episodeIds.length > 0,
      )
      .map((title) => [title.discTitleId, title.episodeIds]),
  );
}

/**
 * What the operator decided on each title: its episodes, or none for one
 * left out or taken off the import. A suggestion fills none of them.
 */
export function draftDecisions(
  draft: OpticalImportDraft,
): OpticalEpisodeAssignments {
  const decided = new Map<string, readonly string[]>();
  for (const { discTitleId, state, origin, episodeIds } of draft.titles) {
    switch (state) {
      case "CHOSEN":
        if (origin === "OPERATOR") decided.set(discTitleId, episodeIds);
        break;
      case "CLEARED":
      case "REMOVED":
        decided.set(discTitleId, []);
        break;
      case "UNDECIDED":
        break;
    }
  }
  return decided;
}

/** The chosen titles Scryer filled in. */
export function draftFilled(draft: OpticalImportDraft): Set<string> {
  return new Set(
    draft.titles
      .filter(
        (title) => title.state === "CHOSEN" && title.origin === "SUGGESTED",
      )
      .map((title) => title.discTitleId),
  );
}

/** The titles taken off the import. */
export function draftRemoved(draft: OpticalImportDraft): Set<string> {
  return new Set(
    draft.titles
      .filter((title) => title.state === "REMOVED")
      .map((title) => title.discTitleId),
  );
}

/** The titles asked for by name, to list where the disc's list leaves them out. */
export function draftAskedFor(draft: OpticalImportDraft): string[] {
  return draft.titles
    .filter((title) => title.askedFor && title.state !== "REMOVED")
    .map((title) => title.discTitleId);
}

/** The disc title picked as the film; null for none on purpose. */
export function draftFilm(
  draft: OpticalImportDraft,
): { titleId: string | null; origin: OpticalDraftOrigin } | null {
  const chosen = draft.titles.find((title) => title.state === "CHOSEN");
  if (chosen) return { titleId: chosen.discTitleId, origin: chosen.origin };
  return draft.titles.some((title) => title.state === "CLEARED")
    ? { titleId: null, origin: "OPERATOR" }
    : null;
}

/** The splits kept, by title id. */
export function draftSplits(
  draft: OpticalImportDraft,
): Map<string, TitleSplit> {
  return new Map(
    draft.pieces.map(({ discTitleId, firstChapters, lastChapter }) => [
      discTitleId,
      { firstChapters, lastChapter },
    ]),
  );
}

/** The chosen titles with their episodes as one text, to compare two choices. */
export function chosenTitlesKey(
  titles: Iterable<{ discTitleId: string; episodeIds: readonly string[] }>,
): string {
  return JSON.stringify(
    [...titles]
      .map(({ discTitleId, episodeIds }): [string, string[]] => [
        discTitleId,
        [...episodeIds].sort(),
      ])
      .sort(([a], [b]) => (a < b ? -1 : a > b ? 1 : 0)),
  );
}

/** Give a series' title its episodes, or leave it out when there are none. */
export function episodesEdit(
  discTitleId: string,
  episodeIds: readonly string[],
): OpticalDraftTitleInput {
  return episodeIds.length > 0
    ? { discTitleId, state: "CHOSEN", episodeIds: [...new Set(episodeIds)] }
    : { discTitleId, state: "CLEARED" };
}

/** Pick `discTitleId` as the film, or none of the titles. */
export function filmEdits(
  draft: OpticalImportDraft,
  discTitleId: string | null,
): OpticalDraftTitleInput[] {
  const others = draft.titles
    .filter(
      (title) =>
        title.discTitleId !== discTitleId &&
        (title.state === "CHOSEN" ||
          (discTitleId !== null && title.state === "CLEARED")),
    )
    .map((title): OpticalDraftTitleInput => ({
      discTitleId: title.discTitleId,
      state: discTitleId === null ? "CLEARED" : "UNDECIDED",
    }));
  return discTitleId === null
    ? others
    : [...others, { discTitleId, state: "CHOSEN" }];
}

/** Take a title off the import, with what its listed `parts` hold. */
export function removeEdits(
  draft: OpticalImportDraft,
  discTitleId: string,
  parts: readonly string[],
): OpticalDraftTitleInput[] {
  const held = draftAssignments(draft);
  return [
    { discTitleId, state: "REMOVED" },
    ...parts
      .filter((id) => id !== discTitleId && held.has(id))
      .map((id): OpticalDraftTitleInput => ({
        discTitleId: id,
        state: "UNDECIDED",
      })),
  ];
}

/** Put a title back on the import, with the title it is a part of. */
export function restoreEdits(
  draft: OpticalImportDraft,
  discTitleId: string,
  partOf: string,
): OpticalDraftTitleInput[] {
  const removed = draftRemoved(draft);
  return [...new Set([discTitleId, partOf])]
    .filter((id) => removed.has(id))
    .map((id) => ({ discTitleId: id, state: "UNDECIDED" }));
}

/** Ask for a title the disc's list leaves out; what it holds stays. */
export function askForEdit(
  draft: OpticalImportDraft,
  discTitleId: string,
): OpticalDraftTitleInput {
  const kept = draft.titles.find((title) => title.discTitleId === discTitleId);
  return kept && kept.state !== "REMOVED"
    ? {
        discTitleId,
        state: kept.state,
        episodeIds: kept.episodeIds,
        askedFor: true,
      }
    : { discTitleId, state: "UNDECIDED", askedFor: true };
}

/** Let go of titles, each as whoever chose it. */
export function undecideEdits(
  draft: OpticalImportDraft,
  discTitleIds: ReadonlySet<string>,
): Map<OpticalDraftOrigin, OpticalDraftTitleInput[]> {
  const edits = new Map<OpticalDraftOrigin, OpticalDraftTitleInput[]>();
  for (const { discTitleId, state, origin } of draft.titles) {
    if (state !== "CHOSEN" || !discTitleIds.has(discTitleId)) continue;
    const list = edits.get(origin) ?? [];
    list.push({ discTitleId, state: "UNDECIDED" });
    edits.set(origin, list);
  }
  return edits;
}

/**
 * What to save of the episodes `filled` in for the titles that take a
 * suggestion: those the draft does not have yet, after letting go of the
 * suggestions they replace. A suggestion that merely did not come this time
 * keeps what it gave before.
 */
export function suggestionEdits(
  draft: OpticalImportDraft,
  filled: OpticalEpisodeAssignments,
): OpticalDraftTitleInput[] {
  const held = draftAssignments(draft);
  const wanted = [...filled].filter(
    ([id, episodeIds]) => held.get(id)?.join() !== episodeIds.join(),
  );
  const claimed = new Set(wanted.flatMap(([, episodeIds]) => episodeIds));
  const replaced = [...draftFilled(draft)].filter(
    (id) =>
      !filled.has(id) &&
      (held.get(id) ?? []).some((episodeId) => claimed.has(episodeId)),
  );
  return [
    ...replaced.map((id): OpticalDraftTitleInput => ({
      discTitleId: id,
      state: "UNDECIDED",
    })),
    ...wanted.map(([id, episodeIds]): OpticalDraftTitleInput => ({
      discTitleId: id,
      state: "CHOSEN",
      episodeIds: [...episodeIds],
    })),
  ];
}

function sameTitle(a: OpticalDraftTitle, b: OpticalDraftTitle): boolean {
  return (
    a.state === b.state &&
    a.origin === b.origin &&
    a.askedFor === b.askedFor &&
    a.episodeIds.length === b.episodeIds.length &&
    a.episodeIds.every((id, index) => id === b.episodeIds[index])
  );
}

/**
 * `draft` after `edits`, as the server takes them: the operator's replace
 * what is there, a suggestion fills in only what the operator left open with
 * episodes no other title holds. `draft` itself when nothing changes.
 */
export function withTitleEdits(
  draft: OpticalImportDraft,
  origin: OpticalDraftOrigin,
  edits: readonly OpticalDraftTitleInput[],
): OpticalImportDraft {
  const before = new Map(
    draft.titles.map((title) => [title.discTitleId, title]),
  );
  const titles = new Map(before);
  const applied = (
    edit: OpticalDraftTitleInput,
    askedFor: boolean,
  ): OpticalDraftTitle => ({
    discTitleId: edit.discTitleId,
    state: edit.state,
    origin,
    askedFor,
    episodeIds: edit.episodeIds ?? [],
  });
  const askedBefore = (id: string) => before.get(id)?.askedFor ?? false;
  switch (origin) {
    case "OPERATOR": {
      for (const edit of edits) {
        titles.set(
          edit.discTitleId,
          applied(edit, edit.askedFor ?? askedBefore(edit.discTitleId)),
        );
      }
      const given = new Set(edits.flatMap((edit) => edit.episodeIds ?? []));
      for (const [id, title] of titles) {
        if (
          title.origin !== "SUGGESTED" ||
          !title.episodeIds.some((episodeId) => given.has(episodeId))
        ) {
          continue;
        }
        const episodeIds = title.episodeIds.filter((each) => !given.has(each));
        titles.set(id, {
          ...title,
          episodeIds,
          state: episodeIds.length > 0 ? title.state : "UNDECIDED",
        });
      }
      break;
    }
    case "SUGGESTED": {
      const taken = edits.filter((edit) => {
        const kept = before.get(edit.discTitleId);
        return (
          kept === undefined ||
          kept.state === "UNDECIDED" ||
          (kept.state === "CHOSEN" && kept.origin === "SUGGESTED")
        );
      });
      for (const { discTitleId } of taken) {
        const kept = titles.get(discTitleId);
        if (kept) {
          titles.set(discTitleId, {
            ...kept,
            state: "UNDECIDED",
            episodeIds: [],
          });
        }
      }
      const held = new Set(
        [...titles.values()].flatMap((title) => title.episodeIds),
      );
      for (const edit of taken) {
        const episodeIds = edit.episodeIds ?? [];
        if (episodeIds.some((id) => held.has(id))) continue;
        for (const id of episodeIds) held.add(id);
        titles.set(
          edit.discTitleId,
          applied(edit, askedBefore(edit.discTitleId)),
        );
      }
      break;
    }
  }
  const changed = [...titles.values()].some((title) => {
    const kept = before.get(title.discTitleId);
    return kept
      ? !sameTitle(kept, title)
      : title.state !== "UNDECIDED" || title.askedFor;
  });
  return changed ? { ...draft, titles: [...titles.values()] } : draft;
}

/**
 * `draft` for another library title or quality profile. Another title than
 * before, or than one the viewer may not see, lets go of the titles chosen or
 * left out: they were for that one.
 */
export function withTarget(
  draft: OpticalImportDraft,
  titleId: string,
  qualityProfileId: string | null,
): OpticalImportDraft {
  if (draft.titleId === titleId) {
    return draft.qualityProfileId === qualityProfileId
      ? draft
      : { ...draft, qualityProfileId };
  }
  return {
    ...draft,
    titleId,
    titleName: null,
    titleFacet: null,
    qualityProfileId,
    titles: draft.titles.map((title) =>
      title.state === "CHOSEN" || title.state === "CLEARED"
        ? { ...title, state: "UNDECIDED", origin: "OPERATOR", episodeIds: [] }
        : title,
    ),
  };
}

/** `draft` split as `pieces` says, in place of every split it has. */
export function withPieces(
  draft: OpticalImportDraft,
  pieces: readonly OpticalTitlePiecesInput[],
): OpticalImportDraft {
  const next = pieces.map(({ titleId, firstChapters, lastChapter }) => ({
    discTitleId: titleId,
    firstChapters,
    lastChapter,
  }));
  const key = (of: OpticalImportDraft["pieces"]) =>
    JSON.stringify(
      of
        .map(({ discTitleId, firstChapters, lastChapter }) => [
          discTitleId,
          firstChapters,
          lastChapter,
        ])
        .sort((a, b) => (String(a[0]) < String(b[0]) ? -1 : 1)),
    );
  return key(next) === key(draft.pieces) ? draft : { ...draft, pieces: next };
}

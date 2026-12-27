import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { useClient } from "urql";
import {
  answerOpticalImportMutation,
  editOpticalImportTitlesMutation,
  setOpticalImportPiecesMutation,
  setOpticalImportTargetMutation,
  type OpticalDraftOrigin,
  type OpticalDraftTitleInput,
  type OpticalImportAnswersInput,
  type OpticalImportDetail,
  type OpticalImportDraft,
} from "@/lib/graphql/optical";
import {
  EMPTY_OPTICAL_DRAFT,
  withPieces,
  withTarget,
  withTitleEdits,
} from "@/lib/utils/optical-import-draft";
import {
  OpticalDraftSaves,
  type OpticalDraftSave,
} from "@/lib/utils/optical-draft-saves";
import type { OpticalTitlePiecesInput } from "@/lib/utils/optical-piece-types";

/** The mutation that saves an edit, with its variables but the import. */
function mutationOf(save: OpticalDraftSave) {
  switch (save.kind) {
    case "target": {
      const { titleId, qualityProfileId } = save;
      return {
        document: setOpticalImportTargetMutation,
        variables: { titleId, qualityProfileId },
      };
    }
    case "titles": {
      const { origin, titles } = save;
      return {
        document: editOpticalImportTitlesMutation,
        variables: { origin, titles },
      };
    }
    case "pieces":
      return {
        document: setOpticalImportPiecesMutation,
        variables: { pieces: save.pieces },
      };
    case "answers":
      return {
        document: answerOpticalImportMutation,
        variables: { answers: save.answers },
      };
  }
}

export type OpticalImportDraftEditor = {
  draft: OpticalImportDraft;
  /** Take a read of the import, unless something was edited since it began. */
  adopt: (detail: OpticalImportDetail, stamp: number) => void;
  /** Marks when a read began, for `adopt`. */
  stamp: () => number;
  editTitles: (
    origin: OpticalDraftOrigin,
    titles: readonly OpticalDraftTitleInput[],
  ) => void;
  /** Pick the library title: only ever for one the operator sees. */
  setTarget: (titleId: string, qualityProfileId: string | null) => void;
  setPieces: (pieces: readonly OpticalTitlePiecesInput[]) => void;
  /** Save the answers; whether they were taken. */
  answer: (answers: OpticalImportAnswersInput) => Promise<boolean>;
  /** Settles once every edit made so far was answered. */
  settled: () => Promise<void>;
};

/**
 * What was picked for an import, as the server keeps it. An edit shows at
 * once and is sent after the ones before it; once the last is answered the
 * server's answer is what stands. An edit that changes nothing is not sent.
 */
export function useOpticalImportDraft({
  importId,
  onSaved,
  onRefused,
}: {
  importId: string;
  /** The import as the last edit left it. */
  onSaved: (detail: OpticalImportDetail) => void;
  /** An edit was refused: what the server has is to be read again. */
  onRefused: (error: unknown, save: OpticalDraftSave) => void;
}): OpticalImportDraftEditor {
  const client = useClient();
  const [draft, setDraft] = useState<OpticalImportDraft>(EMPTY_OPTICAL_DRAFT);
  const latest = useRef(draft);
  const edits = useRef(0);
  const saved = useRef(onSaved);
  const refused = useRef(onRefused);
  useEffect(() => {
    saved.current = onSaved;
    refused.current = onRefused;
  });

  const show = useCallback((next: OpticalImportDraft) => {
    latest.current = next;
    setDraft(next);
  }, []);

  // Made with the first edit; an import's editor lasts as long as its dialog.
  const queue = useRef<OpticalDraftSaves<OpticalImportDetail | null> | null>(
    null,
  );
  const saves = useCallback(
    () =>
      (queue.current ??= new OpticalDraftSaves<OpticalImportDetail | null>({
        send: async (save) => {
          const { document, variables } = mutationOf(save);
          const { data, error } = await client
            .mutation<Record<string, OpticalImportDetail | null>>(document, {
              importId,
              ...variables,
            })
            .toPromise();
          if (error) throw error;
          return Object.values(data ?? {}).find(Boolean) ?? null;
        },
        onSaved: (detail) => {
          if (!detail) return;
          show(detail.draft);
          saved.current(detail);
        },
        onRefused: (error, save) => refused.current(error, save),
      })),
    [client, importId, show],
  );

  const editor = useMemo<Omit<OpticalImportDraftEditor, "draft">>(() => {
    const save = (edit: OpticalDraftSave) => {
      edits.current += 1;
      return saves().add(edit);
    };
    /** Show and save an edit, unless it changes nothing. */
    const change = (next: OpticalImportDraft, edit: OpticalDraftSave) => {
      if (next === latest.current) return;
      show(next);
      void save(edit);
    };
    return {
      stamp: () => edits.current,
      adopt: (detail, stamp) => {
        if (saves().idle && stamp === edits.current) show(detail.draft);
      },
      editTitles: (origin, titles) =>
        change(withTitleEdits(latest.current, origin, titles), {
          kind: "titles",
          origin,
          titles,
        }),
      setTarget: (titleId, qualityProfileId) =>
        change(withTarget(latest.current, titleId, qualityProfileId), {
          kind: "target",
          titleId,
          qualityProfileId,
        }),
      setPieces: (pieces) =>
        change(withPieces(latest.current, pieces), { kind: "pieces", pieces }),
      answer: (answers) => save({ kind: "answers", answers }),
      settled: () => saves().settled(),
    };
  }, [saves, show]);
  return { draft, ...editor };
}

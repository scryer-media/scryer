/**
 * The edits of one import's draft on their way to the server: one at a time,
 * in the order they were made, so a library title is saved before the
 * episodes picked for it. Edits of the same kind that wait one after another
 * are sent as one.
 */

import type {
  OpticalDraftOrigin,
  OpticalDraftTitleInput,
  OpticalImportAnswersInput,
} from "../graphql/optical.ts";
import type { OpticalTitlePiecesInput } from "./optical-piece-types.ts";

export type OpticalDraftSave =
  | { kind: "target"; titleId: string; qualityProfileId: string | null }
  | {
      kind: "titles";
      origin: OpticalDraftOrigin;
      titles: readonly OpticalDraftTitleInput[];
    }
  | { kind: "pieces"; pieces: readonly OpticalTitlePiecesInput[] }
  | { kind: "answers"; answers: OpticalImportAnswersInput };

/** `next` with the save waiting right before it; null when both are needed. */
function merged(
  waiting: OpticalDraftSave,
  next: OpticalDraftSave,
): OpticalDraftSave | null {
  // One library title after another is two edits: the second lets go of what
  // was picked for the first.
  if (waiting.kind === "target" && next.kind === "target") {
    return waiting.titleId === next.titleId ? next : null;
  }
  if (waiting.kind !== next.kind) return null;
  if (waiting.kind !== "titles" || next.kind !== "titles") return next;
  if (waiting.origin !== next.origin) return null;
  const titles = new Map(
    waiting.titles.map((title) => [title.discTitleId, title]),
  );
  for (const title of next.titles) {
    const askedFor = title.askedFor ?? titles.get(title.discTitleId)?.askedFor;
    titles.set(
      title.discTitleId,
      askedFor === undefined ? title : { ...title, askedFor },
    );
  }
  return { ...next, titles: [...titles.values()] };
}

type Waiting = {
  save: OpticalDraftSave;
  done: Promise<boolean>;
  settle: (taken: boolean) => void;
};

export class OpticalDraftSaves<Saved> {
  private readonly waiting: Waiting[] = [];
  private sending: Waiting | null = null;
  private readonly send: (save: OpticalDraftSave) => Promise<Saved>;
  private readonly onSaved: (saved: Saved) => void;
  private readonly onRefused: (error: unknown, save: OpticalDraftSave) => void;

  constructor(options: {
    /** Send one edit; rejects when it was refused. */
    send: (save: OpticalDraftSave) => Promise<Saved>;
    /** What the last edit left, once nothing more is on its way. */
    onSaved: (saved: Saved) => void;
    onRefused: (error: unknown, save: OpticalDraftSave) => void;
  }) {
    this.send = options.send;
    this.onSaved = options.onSaved;
    this.onRefused = options.onRefused;
  }

  /** Whether nothing is sent or waits. */
  get idle(): boolean {
    return this.sending === null && this.waiting.length === 0;
  }

  /** Save an edit after those before it; whether the server took it. */
  add(save: OpticalDraftSave): Promise<boolean> {
    const last = this.waiting.at(-1);
    const both = last ? merged(last.save, save) : null;
    if (last && both) {
      last.save = both;
      return last.done;
    }
    let settle: Waiting["settle"] = () => {};
    const done = new Promise<boolean>((resolve) => {
      settle = resolve;
    });
    this.waiting.push({ save, done, settle });
    if (this.sending === null) void this.run();
    return done;
  }

  /** Settles once every edit made so far was answered. */
  async settled(): Promise<void> {
    await (this.waiting.at(-1) ?? this.sending)?.done;
  }

  private async run(): Promise<void> {
    for (;;) {
      const next = this.waiting.shift() ?? null;
      this.sending = next;
      if (next === null) return;
      let taken = true;
      try {
        const saved = await this.send(next.save);
        if (this.waiting.length === 0) {
          this.sending = null;
          this.onSaved(saved);
        }
      } catch (error) {
        taken = false;
        if (this.waiting.length === 0) this.sending = null;
        this.onRefused(error, next.save);
      }
      next.settle(taken);
      // An edit made while that one was told of has its own run.
      if (this.sending !== next) return;
    }
  }
}

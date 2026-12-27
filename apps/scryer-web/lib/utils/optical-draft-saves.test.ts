import assert from "node:assert/strict";
import test from "node:test";

import {
  OpticalDraftSaves,
  type OpticalDraftSave,
} from "./optical-draft-saves.ts";

type Sent = {
  save: OpticalDraftSave;
  take: (saved: string) => void;
  refuse: (error: unknown) => void;
};

function saves() {
  const sent: Sent[] = [];
  const saved: string[] = [];
  const refused: { error: unknown; save: OpticalDraftSave }[] = [];
  const queue = new OpticalDraftSaves<string>({
    send: (save) =>
      new Promise((take, refuse) => {
        sent.push({ save, take, refuse });
      }),
    onSaved: (each) => saved.push(each),
    onRefused: (error, save) => refused.push({ error, save }),
  });
  return { queue, sent, saved, refused };
}

const target = (titleId: string): OpticalDraftSave => ({
  kind: "target",
  titleId,
  qualityProfileId: null,
});
const titles = (
  origin: "OPERATOR" | "SUGGESTED",
  ...given: [string, string][]
): OpticalDraftSave => ({
  kind: "titles",
  origin,
  titles: given.map(([discTitleId, episodeId]) => ({
    discTitleId,
    state: "CHOSEN",
    episodeIds: [episodeId],
  })),
});

test("episodes are sent only once the library title before them was taken", async () => {
  const { queue, sent, saved } = saves();
  const first = queue.add(target("series-1"));
  const second = queue.add(titles("SUGGESTED", ["1", "e1"]));
  assert.deepEqual(
    sent.map(({ save }) => save.kind),
    ["target"],
  );
  sent[0].take("a");
  assert.equal(await first, true);
  assert.deepEqual(
    sent.map(({ save }) => save.kind),
    ["target", "titles"],
  );
  // An answer with more on its way is not what stands.
  assert.deepEqual(saved, []);
  assert.equal(queue.idle, false);
  sent[1].take("b");
  assert.equal(await second, true);
  assert.deepEqual(saved, ["b"]);
  assert.equal(queue.idle, true);
});

test("edits that wait are sent as one, each title as it was edited last", async () => {
  const { queue, sent } = saves();
  const first = queue.add(titles("OPERATOR", ["1", "e1"]));
  void queue.add(titles("OPERATOR", ["1", "e2"], ["2", "e3"]));
  void queue.add(titles("OPERATOR", ["2", "e4"]));
  sent[0].take("a");
  await first;
  assert.equal(sent.length, 2);
  assert.deepEqual(sent[1].save, titles("OPERATOR", ["1", "e2"], ["2", "e4"]));
});

test("edits are not joined over a library title or another's choice", async () => {
  const { queue, sent } = saves();
  const kinds = [
    target("series-1"),
    titles("SUGGESTED", ["1", "e1"]),
    titles("OPERATOR", ["1", "e2"]),
    target("series-2"),
    titles("OPERATOR", ["1", "e9"]),
    target("series-1"),
    target("series-2"),
  ];
  const done = kinds.map((save) => queue.add(save));
  for (const [index, each] of done.entries()) {
    sent[index].take("");
    await each;
  }
  assert.deepEqual(
    sent.map(({ save }) => save),
    kinds,
  );
});

test("a refused edit is told of, and the ones after it are still sent", async () => {
  const { queue, sent, saved, refused } = saves();
  const late = titles("SUGGESTED", ["1", "e1"]);
  const first = queue.add(late);
  const second = queue.add(target("series-2"));
  const settled = queue.settled();
  sent[0].refuse("refused");
  assert.equal(await first, false);
  assert.deepEqual(refused, [{ error: "refused", save: late }]);
  sent[1].take("b");
  assert.equal(await second, true);
  await settled;
  assert.deepEqual(saved, ["b"]);
});

test("an edit made while the last one is told of is sent too", async () => {
  const sent: OpticalDraftSave[] = [];
  let again: Promise<boolean> | null = null;
  const queue: OpticalDraftSaves<null> = new OpticalDraftSaves<null>({
    send: (save) => {
      sent.push(save);
      return Promise.resolve(null);
    },
    onSaved: () => {
      again ??= queue.add(target("series-2"));
    },
    onRefused: () => {},
  });
  await queue.add(target("series-1"));
  await again;
  assert.deepEqual(sent, [target("series-1"), target("series-2")]);
  assert.equal(queue.idle, true);
});

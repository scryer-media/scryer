import assert from "node:assert/strict";
import test from "node:test";

import en from "../i18n/locales/en.ts";
import {
  localFfmpegSwitch,
  localFfmpegSwitchVariables,
} from "./transcode-local-ffmpeg-switch.ts";

const installed = { installedVersion: "9.1-scryer.3" };
const notInstalled = { installedVersion: null };

test("the switch follows the saved setting and is off by default", () => {
  assert.deepEqual(
    localFfmpegSwitch({ enabled: false, available: true, ...installed }),
    {
      shown: true,
      checked: false,
      helpKey: "transcoding.managedFfmpeg.enabledHelp",
    },
  );
  assert.equal(
    localFfmpegSwitch({ enabled: true, available: true, ...installed })
      .checked,
    true,
  );
});

test("before an install the switch shows and says it waits for one", () => {
  assert.deepEqual(
    localFfmpegSwitch({ enabled: false, available: true, ...notInstalled }),
    {
      shown: true,
      checked: false,
      helpKey: "transcoding.managedFfmpeg.enabledHelpNotInstalled",
    },
  );
});

test("a small host hides the switch unless it is on", () => {
  assert.equal(
    localFfmpegSwitch({ enabled: false, available: false, ...installed })
      .shown,
    false,
  );
  assert.deepEqual(
    localFfmpegSwitch({ enabled: true, available: false, ...installed }),
    {
      shown: true,
      checked: true,
      helpKey: "transcoding.refusal.managedFfmpegHostTooSmall",
    },
  );
});

test("a change sends exactly the new state", () => {
  assert.deepEqual(localFfmpegSwitchVariables(true), { enabled: true });
  assert.deepEqual(localFfmpegSwitchVariables(false), { enabled: false });
});

test("every help line has English copy", () => {
  const dictionary = en as Record<string, string>;
  for (const state of [
    { enabled: false, available: true, ...installed },
    { enabled: false, available: true, ...notInstalled },
    { enabled: true, available: false, ...installed },
  ]) {
    const { helpKey } = localFfmpegSwitch(state);
    assert.ok(dictionary[helpKey], helpKey);
  }
});

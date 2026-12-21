import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import ts from "typescript";

type HookModule = {
  useTranscodingAvailable: () => boolean;
  useTranscodingDisabledByEnvironment: () => boolean;
};

// Runs the real hooks with the instance's switches stubbed.
function hooks(features: {
  experimentalFeaturesEnabled: boolean;
  transcodingDisabledByEnvironment: boolean;
  hiddenSubsystems?: string[];
}): HookModule {
  const modules: Record<string, unknown> = {
    "@/lib/context/instance-features-context": {
      useExperimentalFeaturesEnabled: () =>
        features.experimentalFeaturesEnabled,
      useInstanceFeatures: () => features,
    },
    "@/lib/subsystems/use-subsystems": {
      useSubsystemOffered: (subsystem: string) =>
        !(features.hiddenSubsystems ?? []).includes(subsystem),
    },
  };
  const code = ts.transpileModule(
    readFileSync(
      new URL("./use-transcoding-available.ts", import.meta.url),
      "utf8",
    ),
    {
      compilerOptions: {
        module: ts.ModuleKind.CommonJS,
        target: ts.ScriptTarget.ES2022,
      },
    },
  ).outputText;
  const module = { exports: {} as HookModule };
  new Function("require", "module", "exports", code)(
    (id: string) => {
      if (!(id in modules)) throw new Error(`unexpected import ${id}`);
      return modules[id];
    },
    module,
    module.exports,
  );
  return module.exports;
}

test("transcoding is offered unless the host turned it off, whatever the experimental switch says", () => {
  const cases: Array<[boolean, boolean, boolean]> = [
    [true, false, true],
    [true, true, false],
    [false, false, true],
    [false, true, false],
  ];
  for (const [experimental, disabled, available] of cases) {
    const module = hooks({
      experimentalFeaturesEnabled: experimental,
      transcodingDisabledByEnvironment: disabled,
    });
    assert.equal(
      module.useTranscodingAvailable(),
      available,
      `experimental=${experimental} disabled=${disabled}`,
    );
    assert.equal(module.useTranscodingDisabledByEnvironment(), disabled);
  }
});

test("transcoding is not offered while an administrator hid it, and the host's switch still reads on its own", () => {
  const hidden = hooks({
    experimentalFeaturesEnabled: false,
    transcodingDisabledByEnvironment: false,
    hiddenSubsystems: ["TRANSCODING"],
  });
  assert.equal(hidden.useTranscodingAvailable(), false);
  assert.equal(hidden.useTranscodingDisabledByEnvironment(), false);

  const otherHidden = hooks({
    experimentalFeaturesEnabled: false,
    transcodingDisabledByEnvironment: false,
    hiddenSubsystems: ["LISTS"],
  });
  assert.equal(otherHidden.useTranscodingAvailable(), true);
});

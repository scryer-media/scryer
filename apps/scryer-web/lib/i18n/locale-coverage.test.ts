import assert from "node:assert/strict";
import test from "node:test";
import cs from "./locales/cs.ts";
import da from "./locales/da.ts";
import el from "./locales/el.ts";
import fi from "./locales/fi.ts";
import hu from "./locales/hu.ts";
import nb from "./locales/nb.ts";
import pl from "./locales/pl.ts";
import ro from "./locales/ro.ts";
import sr from "./locales/sr.ts";
import sv from "./locales/sv.ts";
import tr from "./locales/tr.ts";
import uk from "./locales/uk.ts";
import de from "./locales/de.ts";
import en from "./locales/en.ts";
import es from "./locales/es.ts";
import fr from "./locales/fr.ts";
import it from "./locales/it.ts";
import ja from "./locales/ja.ts";
import ko from "./locales/ko.ts";
import nl from "./locales/nl.ts";
import pt_BR from "./locales/pt_BR.ts";
import ru from "./locales/ru.ts";
import zh_CN from "./locales/zh_CN.ts";
import zh_HK from "./locales/zh_HK.ts";
import zh_TW from "./locales/zh_TW.ts";
import type { LocaleDictionary } from "./types.ts";

/** Locales translated in full. Each must keep covering every English key. */
const COMPLETE_LOCALES: Record<string, LocaleDictionary> = {
  cs,
  de,
  es,
  fr,
  it,
  pt_BR,
  nl,
  ja,
  ko,
  ru,
  zh_CN,
  zh_HK,
  zh_TW,
  da,
  el,
  fi,
  hu,
  nb,
  pl,
  ro,
  sr,
  sv,
  tr,
  uk,
};

const PLURAL_SUFFIX = /\.(zero|one|two|few|many|other)$/;

const placeholders = (value: string) =>
  [...value.matchAll(/\{\{([^{}]+)\}\}/g)].map((match) => match[1]).sort();

for (const [name, dictionary] of Object.entries(COMPLETE_LOCALES)) {
  test(`${name} covers every English fallback key with a nonempty translation`, () => {
    const missing = Object.keys(en).filter((key) => !dictionary[key]?.trim());
    assert.deepEqual(
      missing,
      [],
      `${missing.length} ${name} translations missing`,
    );
  });

  test(`${name} translations preserve interpolation parameters`, () => {
    const mismatches = Object.keys(dictionary).filter((key) => {
      const actual = placeholders(dictionary[key]!);
      if (key in en) {
        return (
          JSON.stringify(placeholders(en[key]!)) !== JSON.stringify(actual)
        );
      }
      const base = en[key.replace(PLURAL_SUFFIX, "")];
      if (base === undefined) {
        return false;
      }
      // A plural form may leave out {{count}} when its wording implies it.
      const withoutCount = (names: string[]) =>
        JSON.stringify(names.filter((name) => name !== "count"));
      return withoutCount(placeholders(base)) !== withoutCount(actual);
    });
    assert.deepEqual(mismatches, []);
  });

  test(`${name} carries no keys that English no longer has`, () => {
    const stale = Object.keys(dictionary).filter(
      (key) =>
        !(key in en) &&
        !(PLURAL_SUFFIX.test(key) && key.replace(PLURAL_SUFFIX, "") in en),
    );
    assert.deepEqual(stale, []);
  });
}

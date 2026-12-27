/**
 * The library title a disc's volume label names. A label is upper case, joined
 * with underscores and padded with the season, the disc's number and its
 * region; what is left is searched for in the library and compared with the
 * names found. A match is only suggested: the operator picks the title.
 */

/** Words a label carries that are never part of the name. */
const LABEL_NOISE =
  /\b(?:(?:s|season|series|staffel|saison)\s?\d{1,2}(?:\s?(?:d|disc|disk|dvd|bd)\s?\d{1,2})?|(?:1st|2nd|3rd|\d{1,2}th|first|second|third|fourth|fifth|sixth|seventh|eighth|ninth|tenth) season|season (?:one|two|three|four|five|six|seven|eight|nine|ten)|(?:d|disc|disk|cd|dvd|bd|vol|volume)\s?(?:\d{1,3}|one|two|three|four)|side [ab]|(?:the )?complete (?:series|collection)|ntsc|pal|region\s?(?:\d|[abc]|free)|r[0-6]|dvd(?: ?video)?|video ts|blu ?ray|bdmv|bdrom|uhd|4k|ws|fs|widescreen|fullscreen|16x9|4x3)\b/g;

const YEAR = /^(?:19|20)\d{2}$/;

/** A name as its words, without case, accents and punctuation. */
function words(name: string): string[] {
  return name
    .normalize("NFKD")
    .replace(/\p{M}/gu, "")
    .toLowerCase()
    .replace(/['’`]/g, "")
    .replace(/&/g, " and ")
    .replace(/[^\p{L}\p{N}]+/gu, " ")
    .trim()
    .split(" ")
    .filter((word) => word !== "");
}

/** The name a disc's volume label carries; empty when it carries none. */
export function discLabelName(label: string | null): string {
  if (!label) return "";
  const spaced = words(label).join(" ");
  return spaced.replace(LABEL_NOISE, " ").replace(/\s+/g, " ").trim();
}

/** The most searches one label makes. */
const LABEL_SEARCHES = 3;

/**
 * What to search the library for, the whole name first, then with its last
 * words left off, since a label can say more than the title's name does.
 */
export function discLabelSearches(label: string | null): string[] {
  const name = discLabelName(label).split(" ");
  const searches: string[] = [];
  for (let kept = name.length; kept > 0; kept -= 1) {
    if (searches.length === LABEL_SEARCHES || kept < name.length / 2) break;
    const search = name.slice(0, kept).join(" ");
    if (search.length >= 2) searches.push(search);
  }
  return searches;
}

/** A library title as it is compared with a label. */
export type LabelledTitle = { id: string; name: string; year?: number | null };

const withoutArticle = (name: readonly string[]) =>
  name.length > 1 && name[0] === "the" ? name.slice(1) : name;

const startsWith = (name: readonly string[], start: readonly string[]) =>
  start.length > 0 && start.every((word, index) => name[index] === word);

/**
 * How well a title's name fits the label's: 3 the same name and year, 2 the
 * same name, 1 one name begins the other and is more than half of it, 0 not.
 */
function labelFit(label: readonly string[], title: LabelledTitle): number {
  const name = withoutArticle(words(title.name));
  const same = (other: readonly string[]) => other.join("") === name.join("");
  const year = label.at(-1) ?? "";
  if (label.length > 1 && YEAR.test(year)) {
    if (same(label.slice(0, -1)) && String(title.year ?? "") === year) return 3;
  }
  if (same(label)) return 2;
  const [short, long] =
    name.length < label.length ? [name, label] : [label, name];
  return startsWith(long, short) && short.length * 2 > long.length ? 1 : 0;
}

/**
 * The titles found for a label, the best fit first, and the one the label
 * names: null when none fits, or when two fit equally well.
 */
export function rankDiscLabelMatches<T extends LabelledTitle>(
  label: string | null,
  titles: readonly T[],
): { titles: T[]; best: T | null } {
  const name = withoutArticle(discLabelName(label).split(" ").filter(Boolean));
  const fits = titles
    .map((title) => ({ title, fit: labelFit(name, title) }))
    .sort((left, right) => right.fit - left.fit);
  const [first, second] = fits;
  return {
    titles: fits.map(({ title }) => title),
    best:
      first && first.fit > 0 && first.fit > (second?.fit ?? 0)
        ? first.title
        : null,
  };
}

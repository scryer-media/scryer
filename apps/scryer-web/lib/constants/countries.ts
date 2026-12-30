import type { SubtitleLanguage } from "@/lib/constants/subtitle-languages";

// The assigned ISO 3166-1 alpha-2 codes, the set the server accepts. The list
// is data because browsers can name a country code but cannot list the codes;
// every name shown comes from `Intl.DisplayNames`.
export const COUNTRY_CODES: readonly string[] = (
  "AD AE AF AG AI AL AM AO AQ AR AS AT AU AW AX AZ " +
  "BA BB BD BE BF BG BH BI BJ BL BM BN BO BQ BR BS " +
  "BT BV BW BY BZ CA CC CD CF CG CH CI CK CL CM CN " +
  "CO CR CU CV CW CX CY CZ DE DJ DK DM DO DZ EC EE " +
  "EG EH ER ES ET FI FJ FK FM FO FR GA GB GD GE GF " +
  "GG GH GI GL GM GN GP GQ GR GS GT GU GW GY HK HM " +
  "HN HR HT HU ID IE IL IM IN IO IQ IR IS IT JE JM " +
  "JO JP KE KG KH KI KM KN KP KR KW KY KZ LA LB LC " +
  "LI LK LR LS LT LU LV LY MA MC MD ME MF MG MH MK " +
  "ML MM MN MO MP MQ MR MS MT MU MV MW MX MY MZ NA " +
  "NC NE NF NG NI NL NO NP NR NU NZ OM PA PE PF PG " +
  "PH PK PL PM PN PR PS PT PW PY QA RE RO RS RU RW " +
  "SA SB SC SD SE SG SH SI SJ SK SL SM SN SO SR SS " +
  "ST SV SX SY SZ TC TD TF TG TH TJ TK TL TM TN TO " +
  "TR TT TV TW TZ UA UG UM US UY UZ VA VC VE VG VI " +
  "VN VU WF WS YE YT ZA ZM ZW"
).split(" ");

function regionNames(locale: string | undefined): Intl.DisplayNames | null {
  try {
    return new Intl.DisplayNames(locale ? [locale, "en"] : undefined, {
      type: "region",
    });
  } catch {
    return null;
  }
}

/** One country's name in `locale`, or its code when the browser has none. */
export function countryName(code: string, locale?: string): string {
  return regionNames(locale)?.of(code) ?? code;
}

/**
 * Every country as a picker option, named in `locale` and sorted the way that
 * language sorts. A code the browser cannot name shows as itself.
 */
export function countryOptions(locale: string): SubtitleLanguage[] {
  const names = regionNames(locale);
  let compare: (a: string, b: string) => number;
  try {
    compare = new Intl.Collator([locale, "en"]).compare;
  } catch {
    compare = (a, b) => a.localeCompare(b);
  }
  return COUNTRY_CODES.map((code) => {
    const name = names?.of(code) ?? code;
    return { code, name, nativeName: name };
  }).sort((a, b) => compare(a.name, b.name));
}

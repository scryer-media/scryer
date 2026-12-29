import type { OpticalReaderKind } from "../graphql/optical.ts";

/** The name shown for each reader. */
export const OPTICAL_READER_NAME_KEYS: Readonly<
  Record<OpticalReaderKind, string>
> = {
  DVD_CSS: "optical.reader.dvdcss",
  FREE_MKV: "optical.reader.freemkv",
  MAKE_MKV: "optical.reader.makemkv",
};

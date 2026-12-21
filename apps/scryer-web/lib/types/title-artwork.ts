/** The two kinds of artwork a title can pick, as the server names them. */
export type TitleArtworkKind = "POSTER" | "BACKGROUND";

/** One stored artwork a title can use, as the picker shows it. */
export type TitleArtworkOptionRecord = {
  /** Opaque; identifies the option to the server and in element ids only. */
  id: string;
  thumbnailUrl: string;
  /** Where the artwork comes from, such as `tvdb` or `tmdb`. */
  source: string;
  /** Language code of the text on the artwork; null when it has none. */
  language: string | null;
  width: number | null;
  height: number | null;
  /** The artwork Automatic resolves to right now. */
  automatic: boolean;
  /** The user's saved pick. */
  chosen: boolean;
  /** The image host refused it, so it cannot be picked. */
  unavailable: boolean;
  /** False when the metadata no longer lists it; only ever the chosen one. */
  listed: boolean;
};

/** Every artwork of one kind a title can use, best first. */
export type TitleArtworkPayloadRecord = {
  kind: TitleArtworkKind;
  options: TitleArtworkOptionRecord[];
  /** False while the title uses the automatic artwork. */
  hasChoice: boolean;
};

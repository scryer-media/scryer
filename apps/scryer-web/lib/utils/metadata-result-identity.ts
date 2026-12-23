/** The ids a metadata search result is told apart by. */
export type MetadataResultIds = {
  tvdbId: string;
  smgId?: number | null;
};

export function metadataResultTvdbId(result: MetadataResultIds): string {
  return String(result.tvdbId).trim();
}

export function metadataResultSmgId(result: MetadataResultIds): string {
  return result.smgId == null ? "" : String(result.smgId).trim();
}

/**
 * The key two search results are the same title under: the SMG title id when
 * SMG supplied one, else the TVDB id. Empty when the result has neither, which
 * a caller must treat as "unknown", never as equal to another empty key.
 */
export function metadataResultIdentityKey(result: MetadataResultIds): string {
  const smgId = metadataResultSmgId(result);
  if (smgId) return `smg:${smgId}`;
  const tvdbId = metadataResultTvdbId(result);
  return tvdbId ? `tvdb:${tvdbId}` : "";
}

/** Every key a library title may be filed under for this result. */
export function metadataResultCatalogLookupKeys(
  result: MetadataResultIds,
): string[] {
  const smgId = metadataResultSmgId(result);
  const tvdbId = metadataResultTvdbId(result);
  return [
    ...(smgId ? [`smg:${smgId}`] : []),
    ...(tvdbId ? [`tvdb:${tvdbId}`] : []),
  ];
}

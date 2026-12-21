/**
 * What a storage mappings read gave: the stored list, or a failure. A
 * response without the list is a failure, never an empty list, since saving
 * an empty list would replace what the machine has stored.
 */
export type StorageMappingsLoad<T> =
  { ok: true; mappings: T[] } | { ok: false; error: unknown };

export function storageMappingsLoad<T>(result: {
  data?: { transcodeStorageMappings?: T[] | null } | null;
  error?: unknown;
}): StorageMappingsLoad<T> {
  if (result.error) return { ok: false, error: result.error };
  const mappings = result.data?.transcodeStorageMappings;
  if (!Array.isArray(mappings)) return { ok: false, error: null };
  return { ok: true, mappings };
}

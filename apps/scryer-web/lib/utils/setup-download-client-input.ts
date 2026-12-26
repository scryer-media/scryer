import type { ConfigFieldDef, DownloadClientDraft } from "../types/index.ts";
import { buildDownloadClientSaveFields } from "./download-clients.ts";
import { buildDownloadClientConnectionTestInput } from "./settings-mutation-inputs.ts";

/// The create input the setup wizard sends: the same name, type and config a
/// Settings save builds from the same draft.
export function setupDownloadClientCreateInput(
  draft: DownloadClientDraft,
  fields: ConfigFieldDef[],
  hostless?: boolean,
) {
  const { name, clientType, config } = buildDownloadClientSaveFields(
    draft,
    fields,
    undefined,
    undefined,
    hostless,
  );
  return { name, clientType, config, isEnabled: true };
}

/// The connection test the setup wizard runs, on the config a save sends and
/// through the same input Settings builds for a new client.
export function setupDownloadClientTestInput(
  draft: DownloadClientDraft,
  fields: ConfigFieldDef[],
  hostless?: boolean,
) {
  const { clientType, config } = buildDownloadClientSaveFields(
    draft,
    fields,
    undefined,
    undefined,
    hostless,
  );
  return buildDownloadClientConnectionTestInput(null, clientType, config);
}

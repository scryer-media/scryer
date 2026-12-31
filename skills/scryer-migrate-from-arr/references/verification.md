# Verification checklist

All read-only. Compare with `summary.json`; one line per check: expected,
found, gap. First seven rows check the setup wizard's import (`SKILL.md`, step
e); run them right after it, whether agent or operator ran the import. Scan
rows need scan summaries; if operator ran the import in the web UI, use title
counts instead.

| Check | Scryer side | Arr side (`summary.json`) |
|---|---|---|
| Libraries and roots | `Libraries.graphql`: every arr root has a Scryer root | `rootFolders` |
| Titles | `TitleCounts.graphql` per facet | `titles.total` once the scans finish (Sonarr split by `anime`) |
| Titles with files matched | scan `summary.matched` + `summary.imported` | `titles.withFiles` |
| Unmatched files | scan `summary.unmatched` | 0 expected; list a sample to operator. A title held for a numbering choice counts all its files here and shows one pending import with reason `library_layout_choice_required` |
| Release metadata | scan `summary.arrFilesDirect`, `arrFilesFromHistory`, `arrFilesConflicted` | The first two counts cover files enriched directly and through linked history, including eligible existing files. The scan skips and counts conflicts, then sets monitored state on the titles the import brought in. |
| Monitored | `TitlesByExternalIds` on a sample of 50 ids, compare `monitored` on those the import brought in | same ids in `series.json` / `movie.json`; titles that were in Scryer before the import keep Scryer's state and are not compared |
| Download clients | `DownloadClientConfigs.graphql`: count and `isEnabled` | `downloadClients` |
| Indexers | `Indexers.graphql`: count and enabled | `indexers` |
| Quality profiles | `QualityProfileSettings.graphql`: every library has a profile | `qualityProfiles.names` |
| Custom formats | rule set exists, replay mismatches explained | `customFormats` |
| Delay profiles | `DelayProfiles.graphql` | `delayProfiles` |
| Naming | `MediaSettings.graphql` per scope | `config_naming.json` |
| Remote path mappings | `scryer-configure-acquisition`'s `ListDownloadClients.graphql`: each client's `remote_path_mappings` | `remotePathMappings` |
| Titles without files | `TitlesByExternalIds` on a sample of ids that have no files: every id is found | same ids in `series.json` / `movie.json`; `titles.withoutFiles` is how many there are |

Monitored-state sample check. It compares only titles created since the import
was finalized (`import-began.txt`, written in `built-in-import.md`; if the
operator ran the import, write the UTC time it started there). When most titles
were in Scryer before, sample ids of titles the import added instead of the
first 50, so that `compared` is not 0:

```sh
jq -r '[.[] | .tvdbId | tostring][:50]' snap/sonarr/series.json > ids.json
jq -n --slurpfile v ids.json '{source: "tvdb", values: $v[0]}' > tv.json
gql "$O/TitlesByExternalIds.graphql" tv.json > found.json
jq -n --arg began "$(cat import-began.txt)" --slurpfile v ids.json \
  --slurpfile s snap/sonarr/series.json --slurpfile f found.json '
  ($f[0].data.titlesByExternalIds | map(select(.createdAt[:19] >= $began) | {key: (.externalIds[] | select(.source == "tvdb") | .value), value: .monitored}) | from_entries) as $m
  | [$s[0][] | select((.tvdbId | tostring) as $id | ($v[0] | index($id)) and $m[$id] != null)]
  | {compared: length, mismatched: map(select($m[.tvdbId | tostring] != .monitored) | .title)}
  | {compared, mismatched: (.mismatched | length), sample: .mismatched[:5]}'
```

Finish with a short end-to-end test the operator approves: one manual search
for a title in Scryer, one grab, one import, operator watching in Scryer's web
UI. Side effect (it downloads): ask first, and only after arr's download
handling for that client is off (`cutover.md`).

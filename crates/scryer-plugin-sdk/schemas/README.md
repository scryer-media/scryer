# Scryer Plugin SDK Schemas

`plugin-sdk-v3.schema.json` is the committed JSON Schema bundle for the
SDK 3 ABI family.
It contains `$defs` for the descriptor, config fields, and each request/response
payload family used by indexer, download-client, notification, and subtitle plugins.
SDK 3 is the catalog-v3 compatibility reset line and keeps the string-in/string-out
Wasm export shape while allowing source-breaking Rust SDK payload updates.

The Rust SDK remains the source of truth for first-party plugins. These schemas are
for registry validation, fixture tooling, and non-Rust plugin authors.

SDK 3.1 adds `supported_query_facets` on indexer capabilities so providers can
advertise facet-scoped title/freetext search separately from ID search support.

SDK 3.2 adds first-class `path` and `tag` config field types and extends
download-client add requests with optional title slug, year, language, and
network metadata.

SDK 3.21 adds optional `release_date`, `runtime_minutes`, `studio`, `network`
and `content_status` to `PluginNotificationTitle` so media-server plugins can
enrich an item from the notification alone.

SDK 3.22 adds optional `quality_profile_name` to `PluginNotificationRequest`,
naming the added quality profile a grab, import, upgrade or file deletion
belongs to. It also adds optional `folder_access` (`read` or `read_write`) on
`path` config fields: a download-client plugin sets it to ask the host to open
the folder saved in that setting. A field without it opens nothing, and a host
older than 3.22 ignores it.

SDK 3.23 adds image subtitle generators (`generator_inputs`,
`image_subtitle_codecs`, and input `kind`, `image_codec`, `track`,
`codec_header_path`), plugin resources the host fetches and verifies by BLAKE3
(`generator_resources`, request `resources`), and the subtitle `cleanup`
operation (`supports_text_cleanup`). All fields are optional; older plugins and
hosts are unaffected.

SDK 3.10 also carries the `filtered_select` config field type, plus
`visible_when`, `required_when`, and `advanced` on config fields. Conditions are
a closed set of operators (`eq`, `ne`, `in`, `not_in`, `non_empty`) evaluated by
the host, so a plugin declares what a field depends on rather than running logic
in the form. All three are optional and default to the prior behaviour, so a
descriptor written against an earlier SDK keeps its exact meaning.

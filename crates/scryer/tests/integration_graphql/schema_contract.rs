use super::*;

#[tokio::test]
async fn graphql_get_returns_non_500() {
    let ctx = TestContext::new().await;
    let resp = ctx
        .http_client()
        .get(format!("{}/graphql", ctx.app_url))
        .send()
        .await
        .unwrap();
    // GET on a POST-only endpoint — should not crash
    assert_ne!(resp.status().as_u16(), 500);
}

// ---------------------------------------------------------------------------
// Introspection
// ---------------------------------------------------------------------------

#[tokio::test]
async fn graphql_introspection_query_type() {
    let ctx = TestContext::new().await;
    let body = gql(&ctx, "{ __schema { queryType { name } } }", json!({})).await;
    assert_eq!(body["data"]["__schema"]["queryType"]["name"], "QueryRoot");
}

#[tokio::test]
async fn graphql_introspection_mutation_type() {
    let ctx = TestContext::new().await;
    let body = gql(&ctx, "{ __schema { mutationType { name } } }", json!({})).await;
    assert_eq!(
        body["data"]["__schema"]["mutationType"]["name"],
        "MutationRoot"
    );
}

fn graphql_description_is_blank(value: &Value) -> bool {
    value
        .as_str()
        .is_none_or(|description| description.trim().is_empty())
}

fn graphql_description_contains_em_dash(value: &Value) -> bool {
    value
        .as_str()
        .is_some_and(|description| description.contains('\u{2014}'))
}

fn record_graphql_description(
    missing: &mut Vec<String>,
    em_dashes: &mut Vec<String>,
    path: String,
    description: &Value,
) {
    if graphql_description_is_blank(description) {
        missing.push(path);
    } else if graphql_description_contains_em_dash(description) {
        em_dashes.push(path);
    }
}

#[tokio::test]
async fn graphql_http_schema_is_fully_documented() {
    let ctx = TestContext::new().await;
    let body = gql(
        &ctx,
        r#"
        {
          __schema {
            queryType { name }
            mutationType { name }
            types {
              kind
              name
              description
              fields(includeDeprecated: true) {
                name
                description
                isDeprecated
                deprecationReason
                args(includeDeprecated: true) {
                  name
                  description
                  isDeprecated
                  deprecationReason
                  type {
                    kind
                    name
                    ofType {
                      kind
                      name
                      ofType {
                        kind
                        name
                        ofType { kind name }
                      }
                    }
                  }
                }
                type {
                  kind
                  name
                  ofType {
                    kind
                    name
                    ofType {
                      kind
                      name
                      ofType { kind name }
                    }
                  }
                }
              }
              interfaces { name }
              inputFields(includeDeprecated: true) {
                name
                description
                isDeprecated
                deprecationReason
                type {
                  kind
                  name
                  ofType {
                    kind
                    name
                    ofType {
                      kind
                      name
                      ofType { kind name }
                    }
                  }
                }
              }
              enumValues(includeDeprecated: true) {
                name
                description
                isDeprecated
                deprecationReason
              }
              possibleTypes { name }
            }
          }
        }
        "#,
        json!({}),
    )
    .await;
    assert_no_errors(&body);

    let schema = &body["data"]["__schema"];
    let query_root = schema["queryType"]["name"]
        .as_str()
        .expect("GraphQL query root name");
    let mutation_root = schema["mutationType"]["name"]
        .as_str()
        .expect("GraphQL mutation root name");
    let type_by_name: BTreeMap<&str, &Value> = schema["types"]
        .as_array()
        .expect("GraphQL schema types")
        .iter()
        .filter_map(|ty| ty["name"].as_str().map(|name| (name, ty)))
        .collect();

    let built_in_scalars = ["Boolean", "Float", "ID", "Int", "String"];
    let mut pending = vec![query_root.to_string(), mutation_root.to_string()];
    let mut visited = std::collections::BTreeSet::new();
    let mut missing = Vec::new();
    let mut em_dashes = Vec::new();

    while let Some(type_name) = pending.pop() {
        if type_name == "SubscriptionRoot" || type_name.starts_with("__") {
            continue;
        }
        if !visited.insert(type_name.clone()) {
            continue;
        }
        let ty = type_by_name
            .get(type_name.as_str())
            .unwrap_or_else(|| panic!("reachable GraphQL type {type_name} must exist"));
        let kind = ty["kind"].as_str().expect("GraphQL type kind");
        let is_root = type_name == query_root || type_name == mutation_root;
        let is_built_in_scalar = kind == "SCALAR" && built_in_scalars.contains(&type_name.as_str());

        if !is_root && !is_built_in_scalar {
            record_graphql_description(
                &mut missing,
                &mut em_dashes,
                format!("type {type_name}"),
                &ty["description"],
            );
        }

        match kind {
            "OBJECT" | "INTERFACE" => {
                for field in ty["fields"]
                    .as_array()
                    .unwrap_or_else(|| panic!("fields for GraphQL type {type_name}"))
                {
                    let field_name = field["name"].as_str().expect("GraphQL field name");
                    let field_path = format!("{type_name}.{field_name}");
                    record_graphql_description(
                        &mut missing,
                        &mut em_dashes,
                        field_path.clone(),
                        &field["description"],
                    );
                    if field["isDeprecated"].as_bool() == Some(true) {
                        record_graphql_description(
                            &mut missing,
                            &mut em_dashes,
                            format!("{field_path} deprecation reason"),
                            &field["deprecationReason"],
                        );
                    }
                    for argument in field["args"]
                        .as_array()
                        .unwrap_or_else(|| panic!("arguments for GraphQL field {field_path}"))
                    {
                        let argument_name =
                            argument["name"].as_str().expect("GraphQL argument name");
                        record_graphql_description(
                            &mut missing,
                            &mut em_dashes,
                            format!("{field_path}({argument_name}:)"),
                            &argument["description"],
                        );
                        if argument["isDeprecated"].as_bool() == Some(true) {
                            record_graphql_description(
                                &mut missing,
                                &mut em_dashes,
                                format!("{field_path}({argument_name}:) deprecation reason"),
                                &argument["deprecationReason"],
                            );
                        }
                        if let Some(argument_type) = graphql_type_leaf_name(&argument["type"])
                            && !built_in_scalars.contains(&argument_type)
                        {
                            pending.push(argument_type.to_string());
                        }
                    }
                    if let Some(field_type) = graphql_type_leaf_name(&field["type"])
                        && !built_in_scalars.contains(&field_type)
                    {
                        pending.push(field_type.to_string());
                    }
                }
                if let Some(implemented_types) = ty["interfaces"].as_array() {
                    for implemented_type in implemented_types {
                        pending.push(
                            implemented_type["name"]
                                .as_str()
                                .expect("GraphQL interface name")
                                .to_string(),
                        );
                    }
                }
                if kind == "INTERFACE" {
                    for possible_type in ty["possibleTypes"].as_array().unwrap_or_else(|| {
                        panic!("possible types for GraphQL interface {type_name}")
                    }) {
                        pending.push(
                            possible_type["name"]
                                .as_str()
                                .expect("GraphQL interface member name")
                                .to_string(),
                        );
                    }
                }
            }
            "INPUT_OBJECT" => {
                for field in ty["inputFields"]
                    .as_array()
                    .unwrap_or_else(|| panic!("input fields for GraphQL type {type_name}"))
                {
                    let field_name = field["name"].as_str().expect("GraphQL input field name");
                    record_graphql_description(
                        &mut missing,
                        &mut em_dashes,
                        format!("{type_name}.{field_name}"),
                        &field["description"],
                    );
                    if field["isDeprecated"].as_bool() == Some(true) {
                        record_graphql_description(
                            &mut missing,
                            &mut em_dashes,
                            format!("{type_name}.{field_name} deprecation reason"),
                            &field["deprecationReason"],
                        );
                    }
                    if let Some(field_type) = graphql_type_leaf_name(&field["type"])
                        && !built_in_scalars.contains(&field_type)
                    {
                        pending.push(field_type.to_string());
                    }
                }
            }
            "ENUM" => {
                for value in ty["enumValues"]
                    .as_array()
                    .unwrap_or_else(|| panic!("enum values for GraphQL type {type_name}"))
                {
                    let value_name = value["name"].as_str().expect("GraphQL enum value name");
                    let value_path = format!("{type_name}.{value_name}");
                    record_graphql_description(
                        &mut missing,
                        &mut em_dashes,
                        value_path.clone(),
                        &value["description"],
                    );
                    if value["isDeprecated"].as_bool() == Some(true) {
                        record_graphql_description(
                            &mut missing,
                            &mut em_dashes,
                            format!("{value_path} deprecation reason"),
                            &value["deprecationReason"],
                        );
                    }
                }
            }
            "UNION" => {
                for possible_type in ty["possibleTypes"]
                    .as_array()
                    .unwrap_or_else(|| panic!("possible types for GraphQL union {type_name}"))
                {
                    pending.push(
                        possible_type["name"]
                            .as_str()
                            .expect("GraphQL union member name")
                            .to_string(),
                    );
                }
            }
            "SCALAR" => {}
            unexpected => panic!("unsupported reachable GraphQL type kind {unexpected}"),
        }
    }

    missing.sort();
    em_dashes.sort();
    assert!(
        missing.is_empty() && em_dashes.is_empty(),
        "public HTTP GraphQL schema documentation is incomplete\nmissing descriptions ({}):\n{}\ndescriptions containing em dashes ({}):\n{}",
        missing.len(),
        missing.join("\n"),
        em_dashes.len(),
        em_dashes.join("\n"),
    );
}

#[tokio::test]
async fn private_account_schema_has_owner_queries_and_never_exposes_credentials() {
    let ctx = TestContext::new().await;
    let sdl = schema_sdl(&ctx);
    for field in [
        "myListAccounts",
        "myListSubscriptions",
        "startListAccountLink",
        "linkListAccountWithKey",
        "completeListAccountLink",
        "unlinkListAccount",
    ] {
        assert!(sdl.contains(field));
    }
    let type_body = |name: &str| {
        sdl.split(&format!("type {name} {{"))
            .nth(1)
            .unwrap()
            .split('}')
            .next()
            .unwrap()
            .to_string()
    };
    let payload = type_body("ListAccountPayload");
    for secret in [
        "accessToken",
        "refreshToken",
        "refreshHandle",
        "credential",
        "clientSecret",
        "appConfig",
    ] {
        assert!(!payload.contains(secret), "account schema exposes {secret}");
    }
    // A member's key goes in as an argument and is described, never returned.
    for name in ["ListAccountKeyLinkPayload", "ListMemberKeyPayload"] {
        let body = type_body(name);
        for line in body.lines().filter(|line| !line.trim().is_empty()) {
            let field = line.trim().split(':').next().unwrap_or_default();
            assert!(
                !["key", "apiKey", "token", "accessToken", "credential"].contains(&field),
                "{name} returns {field}"
            );
        }
    }
    let body = gql(
        &ctx,
        "{ myListAccounts { id provider externalUserId } myListSubscriptions { id } }",
        json!({}),
    )
    .await;
    assert_no_errors(&body);
    assert_eq!(body["data"]["myListAccounts"], json!([]));
    assert_eq!(body["data"]["myListSubscriptions"], json!([]));
}

#[tokio::test]
async fn graphql_introspection_schema_census_matches_contract_baseline() {
    let ctx = TestContext::new().await;
    let sdl = schema_sdl(&ctx);
    assert_eq!(
        scryer_interface::export_schema_sdl().expect("the schema is valid"),
        sdl
    );
    assert!(sdl.contains("type QueryRoot"));
    assert!(sdl.contains("type MutationRoot"));
    assert!(sdl.contains("type SubscriptionRoot"));
    assert!(sdl.contains("scalar Date"));
    assert!(sdl.contains("scalar DateTime"));
    assert!(sdl.contains("scalar Long"));
    assert!(sdl.contains("type TitleAliasPayload"));
    assert!(sdl.contains("taggedAliases: [TitleAliasPayload!]!"));

    let body = gql(
        &ctx,
        r#"
        {
          __schema {
            queryType { fields { name } }
            mutationType { fields { name } }
            subscriptionType { fields { name } }
            types { name kind }
          }
        }
        "#,
        json!({}),
    )
    .await;
    assert_no_errors(&body);

    let query_field_count = body["data"]["__schema"]["queryType"]["fields"]
        .as_array()
        .expect("query fields")
        .len();
    let mutation_field_count = body["data"]["__schema"]["mutationType"]["fields"]
        .as_array()
        .expect("mutation fields")
        .len();
    let subscription_field_count = body["data"]["__schema"]["subscriptionType"]["fields"]
        .as_array()
        .expect("subscription fields")
        .len();

    let public_types: Vec<&Value> = body["data"]["__schema"]["types"]
        .as_array()
        .expect("schema types")
        .iter()
        .filter(|ty| {
            ty["name"]
                .as_str()
                .is_some_and(|name| !name.starts_with("__"))
        })
        .collect();
    let kind_count = |kind: &str| -> usize {
        public_types
            .iter()
            .filter(|ty| ty["kind"].as_str() == Some(kind))
            .count()
    };
    let query_field_names: Vec<&str> = body["data"]["__schema"]["queryType"]["fields"]
        .as_array()
        .expect("query fields")
        .iter()
        .filter_map(|field| field["name"].as_str())
        .collect();
    let mutation_field_names: Vec<&str> = body["data"]["__schema"]["mutationType"]["fields"]
        .as_array()
        .expect("mutation fields")
        .iter()
        .filter_map(|field| field["name"].as_str())
        .collect();
    let public_type_names: Vec<&str> = public_types
        .iter()
        .filter_map(|ty| ty["name"].as_str())
        .collect();

    // cutover: the wanted/cutoff/search surface changed — the top-level
    // `wantedItems` became the derived Missing/Upgrades view, the unpaged
    // `cutoffUnmetTitles` query was dropped, the four per-item trigger mutations +
    // `resetWantedItem` were replaced by `triggerAcquisitionSearch` /
    // `cancelAcquisitionSearch` / `acquisitionSearchJob`, and the payloads gained
    // convergence/recency fields (with new enums + the job payload).
    // 0.17.0 re-pinned this census for the intentionally API-breaking release:
    // query fields moved 119 -> 121 with the added Query.episodeById /
    // Query.collectionById id-anchored lookups; the other counts are unchanged.
    // 0.17.0 API surface trim (root wave): removed 5 dead query roots
    // (discoverySyncStatus, libraryScanSession, mediaServerConnection,
    // outboundRateLimitSnapshot, upstreamSchedulerSnapshot), 1 dead mutation
    // (queueReplacementRelease), and the 5 exclusive snapshot payload OBJECT types.
    // Two of those have since been reinstated with real consumers, and the
    // counts below carry the reinstatement rather than the trim:
    // queueReplacementRelease (mutation) and libraryScanSession (query).
    // 0.17.0 API surface trim (field wave): removed dead output fields inside
    // consumed types plus 4 never-selected OBJECT types (DiscoverySyncRunPayload and the
    // ExternalImportLibrarySetting{Application,Evidence,Value}Payload trio); the trio's
    // exclusive enums (ExternalImportLibrarySetting{Confidence,Disposition,Key}) drop with
    // it. Root-field counts unchanged; OBJECT 259->255, ENUM 80->77, public types 498->491.
    // 0.17.0 semantic waves (slice 5): stringly String fields became real enums
    // (+12 ENUM), and QueueDownloadScopePayload / ProviderConfigFieldValue became unions
    // (+2 UNION with 6 scope + 5 config-value member OBJECT types, +11 OBJECT).
    // Root-field counts unchanged; ENUM 77->89, OBJECT 255->266, public types 491->516.
    // Library catalog filter options add one query and two payload OBJECT types;
    // external subtitle listing and blocklist lookup add two query roots and eight public types
    // (five OBJECT, two INPUT_OBJECT, and one ENUM support types).
    // Catalog bootstrap no longer exposes filesystem reachability as a blocking query.
    // User login suspension adds one mutation and its INPUT_OBJECT.
    // 2026-07-23 hotfix 0.17.1: server-side interactive release-search jobs
    // (start/cancel mutations + poll query) replace the single join-all
    // `searchReleases` round-trip for the UI so per-indexer results stream in.
    // Adds 1 query root, 2 mutation roots, 3 payload OBJECTs
    // (InteractiveReleaseSearch{,Indexer}Payload, CancelInteractiveReleaseSearchPayload)
    // and 2 ENUMs (state + indexer status): query 118->119, mutation 164->166,
    // OBJECT 273->276, ENUM 90->92, public types 527->532.
    // Async Prowlarr discovery adds one status query, one start mutation, and
    // one input object: query 119->120, mutation 166->167, public types 532->533.
    // The kind-neutral externalImportWarmupStatus supersedes
    // externalImportArrSourceWarmupStatus; deprecating the old field hides it
    // from default (includeDeprecated: false) introspection: query 120->119.
    // The direct-path previewManualImportPath query was removed in favor of
    // server-owned manual-import selections: query 119->118.
    // Server-owned manual-import selection and cancellable external-source
    // warmup add two mutation roots: mutation 167->169.
    // The current selection and classification contract adds six payload
    // objects and one enum: OBJECT 276->282, ENUM 92->93, public types 533->540.
    // Cached queue paging and revision sync add two payload objects and one
    // sort enum: OBJECT 282->284, ENUM 93->94, public types 540->543. The new
    // roots replace deprecated fields in default introspection, so root field
    // counts remain unchanged.
    // Explicit indexer download-client mapping adds one query root, one mutation
    // root, and three payload objects: query 118->119, mutation 169->170,
    // OBJECT 284->287, INPUT_OBJECT 153->154, public types 543->547.
    // Episode media availability adds one object and one enum: public types
    // 547->549, OBJECT 287->288, ENUM 94->95.
    // Restore the operator-selected replacement mutation: mutation 170->171.
    // Provider-level indexer/download-client compatibility adds one object so
    // unsaved indexer drafts can use the same server-derived routing contract.
    // Cached title credits add one payload object behind the new `Title.credits`
    // resolver; the field hangs off an existing type, so root counts are
    // unchanged: OBJECT 291->292, public types 560->561.
    // Plugin auto-update settings add one query root, one mutation root, one
    // payload object, and one input object: query 119->120, mutation 175->176,
    // OBJECT 292->293, INPUT_OBJECT 158->159, public types 561->563.
    // The season-scoped panel's `Collection.episodeRecordsTotal` hangs off an
    // existing type, so no census counts change.
    // Dashboard landing page adds the dashboardActivityStats and storageRoots
    // query roots plus their three payload objects
    // (DashboardActivityStatsPayload, ActivityWindowCountsPayload,
    // StorageRootUsagePayload): query 120->122, OBJECT 293->296,
    // public types 563->566.
    // Manual-imports dashboard panel adds PendingImportReasonClassValue beside
    // the free-text reason (plus createdAt/sizeBytes on the existing item
    // payload, which add no types), and recently-imported enrichment adds
    // libraryId/sizeBytes to TitleHistoryEventPayload: ENUM 99->100,
    // public types 566->567. Root-field counts unchanged.
    // Torrent seeding profiles add two query roots, five mutation roots, three
    // payload objects, four inputs, and two enums: query 119->121, mutation
    // 175->180, OBJECT 291->294, INPUT_OBJECT 158->162, ENUM 99->101, public
    // types 560->569.
    // Queue seeding progress adds six nullable fields on DownloadQueueItemPayload
    // and the enum behind one of them: ENUM 101->102, public types 569->570.
    // Root-field and OBJECT counts are unchanged — the fields are additive on an
    // existing type.
    // Post-import handoff adds one enum plus one field on the seeding-profile
    // payload and both of its inputs: ENUM 102->103, public types 570->571.
    // Root-field, OBJECT and INPUT_OBJECT counts are unchanged — the fields are
    // additive on existing types.
    // (Merged with release-0.18.17: both branches' additions above are
    // additive from the shared 119/175/291/158/99/560 base.)
    // Batched rename preview adds the mediaRenamePreviewBulk query root and its
    // input object, reusing the existing plan payload: query 124->125,
    // INPUT_OBJECT 163->164, public types 578->579.
    // Renaming as a background job adds the renameTitles mutation root, its
    // input object and payload, and a TITLE_RENAME value on the existing job
    // key enum: mutation 181->182, OBJECT 299->300, INPUT_OBJECT 164->165,
    // public types 579->581. ENUM is unchanged: the value joins an enum that
    // already exists.
    // Deprecating applyMediaRename and applyMediaRenameBulk in favour of that
    // job drops both from this count: introspection omits deprecated fields
    // unless asked for them, so the census measures live surface. The fields
    // and their input types are still served: mutation 182->180.
    // Minimum-seeder admission adds the setMinimumSeedersFloor mutation root
    // and its input object: mutation 180->181, INPUT_OBJECT 165->166, public
    // types 581->582. The threshold itself rides on existing types as
    // SeedingProfilePayload.minimumSeeders and
    // DefaultSeedingProfilePayload.minimumSeedersFloor, so OBJECT is unchanged.
    // Login-factor verification then adds five mutations for enrollment and
    // passkey/TOTP completion: mutation 181->186, public types 582->585,
    // OBJECT 300->301, and INPUT_OBJECT 166->168.
    // Temporary-password replacement adds one mutation and its input object:
    // mutation 186->187, INPUT_OBJECT 168->169, public types 585->586.
    // Durable indexer HTTP error history adds the indexerErrors and indexerError
    // query roots: query 127->129. The title-id work changes existing metadata
    // query inputs and payload fields only, so it adds no roots or named types.
    // OAuth client registrations add their create, update, and delete mutation
    // roots and six named types: mutation 187->190, public types 593->599.
    // API-key lifecycle adds two queries, two mutations, and five named types:
    // query 129->131, mutation 190->192, public types 599->604.
    // Application upgrade status adds one query root, one payload object, and
    // two enum types: query +1, OBJECT +1, ENUM +2, public types +3.
    // Starting an application upgrade adds one mutation root, its input, and
    // its acceptance payload. The status run fields reuse JobRunPayload and
    // APPLICATION_UPGRADE joins the existing JobKeyValue enum: mutation +1,
    // OBJECT +1, INPUT_OBJECT +1, public types +2.
    // Media-server playback links add one object behind existing title, episode,
    // and calendar payloads: OBJECT 314->315, public types 609->610.
    // Query, mutation, subscription, input-object, and enum counts are unchanged.
    // Manual-import video facts add one object: OBJECT 315->316, public types 610->611.
    // Live import activity adds one query, one mutation, one subscription, two
    // payload objects, and one phase enum: query 132->133, mutation 193->194,
    // subscription 13->14, OBJECT 316->318, ENUM 110->111, public types 611->614.
    // Local movie-entity detail adds one query. In the combined release schema,
    // its payload graph also makes one existing enum reachable: query 133->134,
    // ENUM 111->112, public types 614->615.
    // Plugin config preset overrides add one key/value payload object behind the
    // existing config option type: OBJECT 318->319, public types 615->616.
    // Account-security reauthentication adds three mutation roots without
    // changing the established factor-mutation payload contracts: mutation 194->197.
    // The lifecycle-rule authoring surface adds four query roots (list, get,
    // revisions, action catalog) and six mutation roots (create, matcher edit,
    // metadata edit, delete, validate, preview), with nine payload objects, six
    // inputs, and six enums: query 134->138, mutation 197->203, OBJECT 319->328,
    // INPUT_OBJECT 173->179, ENUM 112->118, public types 616->637.
    // The lifecycle evaluator adds four query roots (candidates,
    // evaluation runs, instance gates, exclusions) and five mutation roots
    // (rule mode, instance gates, exclude, remove exclusion, run now), with six
    // payload objects, three inputs, and one candidate-state enum:
    // query 138->142, mutation 203->208, OBJECT 328->334, INPUT_OBJECT
    // 179->182, ENUM 118->119, public types 637->647. LIFECYCLE_RULE_EVALUATION
    // joins the existing job key enum, so it adds no type.
    // The lifecycle action executor adds the lifecycleActionRuns query
    // root, the setMaintenanceRuleArming and runLifecycleActionHandlerNow
    // mutation roots, the action-run payload object, the arming input, and the
    // arming enum: query 142->143, mutation 208->210, OBJECT 334->335,
    // INPUT_OBJECT 182->183, ENUM 119->120, public types 647->650.
    // LIFECYCLE_ACTION_HANDLING joined the existing job key enum and has
    // since been removed; neither changes a count.
    // Media-server watch-signal sync adds no GraphQL surface of its own:
    // MEDIA_SERVER_SIGNAL_SYNC joins the existing job key enum, so every count
    // below is unchanged.
    //
    // ── The library-location feature line, merged in beside the lifecycle
    // line above. Its paragraphs below narrate that branch's own history, so
    // their running totals are the location branch's totals; the asserted
    // numbers at the bottom are the union of both branches over the shared
    // base (query 134 + 9 lifecycle + 7 location = 150; mutation 197 + 13 +
    // 5 = 215; OBJECT 319 + 16 + 50 = 385; INPUT_OBJECT 173 + 10 + 10 = 193;
    // ENUM 112 + 8 + 20 = 140; public types 616 + 34 + 80 = 730). ──
    //
    // Folder-match correction adds the changeTitleFolderPreview query root and
    // the applyTitleFolderChange mutation root, four payload objects (preview,
    // apply, title ref, displaced-title repair), two inputs, and three enums
    // (ownership state, resolution, outcome): query +1, mutation +1, OBJECT +4,
    // INPUT_OBJECT +2, ENUM +3, public types +9.
    // The stated baseline had also drifted one feature behind before this change
    // — an earlier query root, mutation root, payload object, input object, and
    // enum landed without updating these numbers — so the totals below absorb
    // that drift as well: query 134->136, mutation 197->199, OBJECT 319->324,
    // INPUT_OBJECT 173->176, ENUM 112->116, public types 616->628.
    // Root-move location operations add the locationOperationPreview and
    // locationOperation query roots and the startLocationOperation /
    // cancelLocationOperation / resumeLocationOperation mutation roots, with
    // seventeen payload objects (preview, plan counts, per-kind count, plan
    // section, plan item, selection classification, classification group,
    // classified title, free-space estimate, verification statement, plan
    // confirmation, operation, operation counters, title checkpoint, start,
    // cancel, resume), three inputs (destination, preview, start), and seven
    // enums (operation type, execution mode, operation state, title class, plan
    // item kind, checkpoint state, confirmation requirement): query 136->138,
    // mutation 199->202, OBJECT 324->341, INPUT_OBJECT 176->179, ENUM 116->123,
    // public types 628->655. The LOCATION_OPERATION job key joins the existing
    // JobKeyValue enum, so it adds no type.
    // The dedup/rename asset listing (T090, FR-091, US8.1/US8.4) adds the
    // locationOperationAssets query root and four payload objects (the listing,
    // one title's assets, one renamed asset, one deduplicated asset): query
    // 138->139, OBJECT 352->356, public types 673->677. The per-title state
    // reuses the existing LocationTitleCheckpointStateValue, so ENUM is
    // unchanged, and nothing is added to the operation payload itself: the
    // per-file identities live in the stored plan, which a progress poll has no
    // reason to load.
    // The two root-scoped workflows (T064, US4 and US5, FR-020 to FR-029) add
    // the locationRootChangePreview and locationRootConsolidationPreview query
    // roots, thirteen payload objects (root-change preview, consolidation
    // preview, title accounting, blocked title, root identity retention,
    // content inventory, content bucket, content entry, sampled paths,
    // retirement contract, retirement blocker, consolidation classification,
    // default-root transfer), four inputs (the two preview inputs and the two
    // start targets), and one enum for FR-027's three content classes:
    // query 139->141, OBJECT 356->369, INPUT_OBJECT 179->183, ENUM 131->132,
    // public types 678->696. No new mutation: both workflows confirm through
    // the existing startLocationOperation, whose input gained the two
    // root-scoped destination variants beside the selection it already carried.
    //
    // FR-020 is one settings action with two destinations, and the surface was
    // folded to match it: `locationRootChangePreview` and
    // `locationRootConsolidationPreview` became one `locationRootScopePreview`
    // (query 150->149), and the four inputs became two —
    // `LocationRootScopePreviewInput` and `LocationRootScopeTargetInput`
    // replace `LocationRootChangePreviewInput`,
    // `LocationRootConsolidationPreviewInput`, `LocationRootChangeTargetInput`
    // and `LocationRootConsolidationTargetInput` (INPUT_OBJECT 191->189,
    // public types 727->725). No object and no enum changed:
    // `LocationRootScopePreviewPayload` was already one payload for both
    // branches, and `StartLocationOperationInput` swapped its `rootChange` and
    // `rootConsolidation` fields for one `rootScope`.
    // OAuth-bound Jellyfin account linking (merged from main) adds one mutation
    // root and reuses the existing linked-account payload: mutation +1, and its
    // main-side census (OBJECT +1, INPUT_OBJECT +1) rides along.
    // ── 0.19.9 through 0.19.11, merged from the release line on top of the
    // totals above (the OAuth-bound Jellyfin link was already counted). ──
    // Multi-episode file deletion adds the deleteEpisodeFilesPreview query and
    // the deleteEpisodeFiles mutation, three payload objects, and two inputs:
    // query +1, mutation +1, OBJECT +3, INPUT_OBJECT +2, public types +5.
    // Advanced monitoring adds the season/series-movie selection payload pair,
    // its input pair, and the anime-movie metadata payload behind the existing
    // metadata series type: OBJECT +3, INPUT_OBJECT +2, public types +5.
    // Query, mutation, and subscription roots are unchanged; ADVANCED joins the
    // existing MonitorTypeValue enum.
    // Stored OAuth client kinds add one enum behind the existing registration
    // payload and create input: ENUM +1, public types +1.
    // Totals: query 149->150, mutation 219->220, OBJECT 381->387,
    // INPUT_OBJECT 194->198, ENUM 139->140, public types 726->737.
    // The srrdb filename recovery switch is an additive field on the existing
    // general settings payload and update input, so no census count moves.
    // The instance-wide feature switches add the actor-only `instanceFeatures`
    // query and its `InstanceFeaturesPayload`: query 150->151, OBJECT 387->388,
    // public types 737->738. The two switches themselves are additive fields on
    // the existing general settings payload and update input, so INPUT_OBJECT,
    // ENUM, mutation, and subscription counts are unchanged.
    // Admin-defined title tags add the `titleTagDefinitions` registry read,
    // which any authenticated caller may make because the tag picker and the
    // catalog filter both need the vocabulary: query 151->152.
    // Request rules add nine query roots: the three
    // authoring reads (`requestRuleSets`, `requestRuleSet`,
    // `requestRuleRevisions`), the instance gate, the two decision reads
    // (`requestRuleDecision`, `requestRuleDecisions`), the Rules Context
    // Reference document, the requester pre-flight, and `titleClaims`.
    // Query 151->160.
    // In-library pending-import candidates add
    // MetadataSearchItemPayload.existingTitleId and
    // ResolvePendingImportInput.attachToExistingTitle. Both hang off existing
    // types, so no census counts change.
    // Caps-driven routing categories add IndexerConfigPayload.capsCategories
    // and its IndexerCapsCategoryPayload element type: OBJECT 407->408,
    // public types 779->780. Root-field, input-object, and enum counts are
    // unchanged.
    // Title-aware rule-editor previews add the `ruleSet` read and tracked rule
    // packs add `trackedRulePacks`: query 161->163. Schema-2 lifecycle
    // sequences add the `lifecycleActionStepDescriptors` catalog read:
    // query 163->164.
    // Live transfer progress (0.20.0) adds four reads: the aggregate
    // `locationTransferSummary`, the paged `locationTransferPage` and
    // `locationTransferFiles`, and `locationTransferTitleDetail` for one
    // title's exception. Failed-move recovery adds
    // `locationOperationRetrySelection`, the prefilled Plan again selection.
    // Query 164->169.
    // Reinstate `libraryScanSession`, the by-id scan snapshot read: query
    // 169->170. The 0.17.0 root wave trimmed it as *dead*, not as a duplicate,
    // and it now has a consumer again - the web client resolves a session that
    // dropped out of `activeLibraryScans` by id, to learn whether it completed
    // or merely went invisible. Nothing else answers that: `activeLibraryScans`
    // takes no argument and lists only live sessions, and `libraryScanState` is
    // a push stream. Same shape as the `queueReplacementRelease` reinstatement.
    // Public lists add ten reads: the provider catalog, followed lists, one
    // list, its titles, its sync history, three previews, exclusions and
    // member policies. Query 174->184. Server-wide list provider settings add
    // one more read: 184->185. Keeping the jobs view current adds
    // `latestJobRuns`, the newest run per job in one read: 185->186.
    assert!(query_field_names.contains(&"latestJobRuns"));
    // Canonical list vocabulary adds one authenticated registry query.
    // Scheduled scripts add `validateScriptSchedule`, the schedule check and
    // next-run preview the script editor calls before saving: 191->192.
    assert!(query_field_names.contains(&"validateScriptSchedule"));
    // Rebased to the release tree: work that landed without moving this
    // census (installed plugin settings, download password retry, and others)
    // brings query fields to 195. Scheduled scripts as jobs add no root field;
    // they ride `jobs`, `jobRuns`, and `triggerJob` with a `customJobId`.
    // Request rules drop the instance gate and its read: 195->194.
    // Value-dependent indexer config fields add `pluginConfigFields`, the read
    // the indexer form repeats as trigger fields change: 194->195.
    assert!(query_field_names.contains(&"pluginConfigFields"));
    // Background restore adds `restoreStatus`, the read a caller polls while
    // the restore it started runs on its own: 195->196.
    assert!(query_field_names.contains(&"restoreStatus"));
    // Indexer clients add `indexerClients`, the administration list: 196->197.
    assert!(query_field_names.contains(&"indexerClients"));
    // Recycle-bin item history adds `recycledItemHistory`: 197->198.
    assert!(query_field_names.contains(&"recycledItemHistory"));
    // Folder-conflict resolution adds `pendingImportConflictTask`: 198->199.
    assert!(query_field_names.contains(&"pendingImportConflictTask"));
    // The library graph adds `libraryGraph`, a facet's stored similarity graph
    // pruned to what the viewer can see, and `discoveryNeighbors`, which
    // expands any graph node, owned or not: 199->201.
    assert!(query_field_names.contains(&"libraryGraph"));
    assert!(query_field_names.contains(&"discoveryNeighbors"));
    // Linking a media server account adds `mediaServerConnectionAccounts`,
    // the accounts a connection offers to link: 201->202.
    assert!(query_field_names.contains(&"mediaServerConnectionAccounts"));
    // A lifecycle rule declares its actions in its own source, so the two
    // action catalogs `lifecycleActionDescriptors` and
    // `lifecycleActionStepDescriptors` go: 202->200.
    assert!(!query_field_names.contains(&"lifecycleActionDescriptors"));
    assert!(!query_field_names.contains(&"lifecycleActionStepDescriptors"));
    // The rule builder reads its value and output contract per family from
    // `ruleBuilderSchema`: 200->201.
    assert!(query_field_names.contains(&"ruleBuilderSchema"));
    // Background grabs add the grabJobResult query root: query 201->202.
    // A failed transfer title's reason code and facts add
    // `locationTransferTitleOutcome` beside its detail read: 202->203.
    assert!(query_field_names.contains(&"locationTransferTitleOutcome"));
    // External rule imports report through `externalRuleImportStatus`:
    // 204->205.
    assert!(query_field_names.contains(&"externalRuleImportStatus"));
    // A film tracked both as a movie and as a series movie is looked up by
    // its TMDB id through `seriesMoviesTrackingFilm`: 205->206.
    assert!(query_field_names.contains(&"seriesMoviesTrackingFilm"));
    // The add dialog asks which series movies of the same film it can share a
    // file with through `filmLinkAddCandidates`, and bad-media review adds the
    // report queue and the recycle preview of a report, and manual import
    // asks whether each file is an upgrade through `manualImportVerdicts`:
    // 206->210.
    assert!(query_field_names.contains(&"filmLinkAddCandidates"));
    assert!(query_field_names.contains(&"mediaIssueRecyclePreview"));
    assert!(query_field_names.contains(&"mediaIssues"));
    assert!(query_field_names.contains(&"manualImportVerdicts"));
    // Switching a title's library numbering previews its moves through
    // `libraryNumberingSwitchPreview`: 210->211.
    assert!(query_field_names.contains(&"libraryNumberingSwitchPreview"));
    // Poster overlays add the settings overview, template validation, the
    // editor's live template preview and `overlayPass`, Plex collections
    // from lists add `plexCollectionLists`, and their posters
    // `previewPlexCollectionPoster`: 211->217.
    assert!(query_field_names.contains(&"previewOverlayTemplate"));
    assert!(query_field_names.contains(&"overlayPass"));
    assert!(query_field_names.contains(&"plexCollectionLists"));
    assert!(query_field_names.contains(&"previewPlexCollectionPoster"));
    // Each media-server connection has its own push switch, listed through
    // `posterPushTargets`: 217->218.
    assert!(query_field_names.contains(&"posterPushTargets"));
    // The template list carries names only; one template is read whole
    // through `overlayTemplate`: 218->219.
    assert!(query_field_names.contains(&"overlayTemplate"));
    // Catalog filter pickers list stored values through
    // `titleCatalogValueOptions`, and saved filters are read through
    // `mySavedFilters`, and the quality profile filter lists its choices
    // through `titleCatalogQualityProfileOptions`: 219->222.
    assert!(query_field_names.contains(&"titleCatalogValueOptions"));
    assert!(query_field_names.contains(&"mySavedFilters"));
    assert!(query_field_names.contains(&"titleCatalogQualityProfileOptions"));
    // Discover's filter pickers list stored values through
    // `discoveryValueOptions`: 222->223.
    assert!(query_field_names.contains(&"discoveryValueOptions"));
    // A library's added quality profiles are read through
    // `libraryAddedQualityProfiles`: 223->224.
    assert!(query_field_names.contains(&"libraryAddedQualityProfiles"));
    // A title manager confirms the delete preview before marking a file bad
    // through `mediaFileBadRecyclePreview`: 224->225.
    assert!(query_field_names.contains(&"mediaFileBadRecyclePreview"));
    // The request queue pages bad-media reports across the selected
    // libraries through `mediaIssueQueue`: 225->226.
    assert!(query_field_names.contains(&"mediaIssueQueue"));
    // Transcoding reads saved profiles, a quality profile's choice of one,
    // the pause switch and schedule, and the registered workers: 226->230.
    for name in [
        "transcodeProfiles",
        "qualityProfileTranscodings",
        "transcodeSettings",
        "transcodeWorkers",
    ] {
        assert!(query_field_names.contains(&name), "missing query {name}");
    }
    // The background services' status is read through `services`: 230->231.
    // Transcode jobs and their executors add a worker's capabilities and
    // parked jobs, the job list and one job, SSH hosts and a host's probe,
    // and storage mappings: 231->238.
    for name in [
        "transcodeWorkerCapabilities",
        "transcodeWorkerParkedJobs",
        "transcodeJobs",
        "transcodeJob",
        "transcodeSshHosts",
        "transcodeStorageMappings",
    ] {
        assert!(query_field_names.contains(&name), "missing query {name}");
    }
    // Poster overlay settings read their disk estimate through
    // `overlayDiskEstimate` and episode still progress through
    // `overlayEpisodeMasters`: 226->228.
    assert!(query_field_names.contains(&"overlayDiskEstimate"));
    assert!(query_field_names.contains(&"overlayEpisodeMasters"));
    // The overlay settings and collection posters read the server's input
    // limits through `overlayLimits`: 228->229.
    assert!(query_field_names.contains(&"overlayLimits"));
    // Merged with release 0.23.4: its three overlay queries on top of the
    // transcode queries, 238 + 3 = 241; later transcode queries made 243.
    // The transcode record reads through `transcodeJobRecord` and
    // `mediaFileTranscodeRecord`: 245.
    assert!(query_field_names.contains(&"transcodeJobRecord"));
    assert!(query_field_names.contains(&"mediaFileTranscodeRecord"));
    // Activity reads the transcodes no run shows yet through
    // `waitingTranscodeJobs`: 246.
    assert!(query_field_names.contains(&"waitingTranscodeJobs"));
    // The removal dialog reads what removing one download may do with its
    // files through `downloadRemovalOptions`: 247.
    assert!(query_field_names.contains(&"downloadRemovalOptions"));
    // Activity reads the failed runs nobody dismissed through
    // `failedJobRuns`: 248.
    assert!(query_field_names.contains(&"failedJobRuns"));
    // The overlay template list shows a picture of each saved template
    // through `overlayTemplateThumbnails`: 249.
    assert!(query_field_names.contains(&"overlayTemplateThumbnails"));
    // The Expert profile editor previews the ffmpeg command its arguments
    // run in through `transcodeCommandPreview`: 250.
    assert!(query_field_names.contains(&"transcodeCommandPreview"));
    // An SSH host runs Scryer's worker, which reports like any worker, so
    // `transcodeSshHostProbe` goes. Scryer's own worker reads through
    // `transcodeLocalWorker`, and profiles are offered what the machines
    // can encode through `transcodeProfileVideoChoices`: 251.
    assert!(query_field_names.contains(&"transcodeLocalWorker"));
    assert!(query_field_names.contains(&"transcodeProfileVideoChoices"));
    // Encoding in the Scryer process will not be built, so a profile names
    // no encoder and `transcodeProfileEncoders` goes: 250.
    // Starting a default template again reads the shipped one through
    // `overlayShippedTemplate`: 251.
    assert!(query_field_names.contains(&"overlayShippedTemplate"));
    // A profile's encode is compared with its source through
    // `transcodeComparison`: 252.
    assert!(query_field_names.contains(&"transcodeComparison"));
    // A title's poster and background are chosen among `titleArtwork`: 253.
    assert!(query_field_names.contains(&"titleArtwork"));
    // The script settings show which interpreters the host can run through
    // `scriptInterpreterAvailability`: 254.
    assert!(query_field_names.contains(&"scriptInterpreterAvailability"));
    // Subtitle language profiles, the missing-subtitles list and the manual
    // subtitle tools add `subtitleLanguageProfiles`,
    // `titleSubtitleLanguageProfile`, `subtitleMissingFiles`,
    // `subtitlePreview`, `subtitleShiftPreview` and `subtitleResyncPreview`:
    // 254->260.
    assert!(query_field_names.contains(&"subtitleMissingFiles"));
    // Permission groups, single sign-on and its confirmation add
    // `permissionGroups`, `permissionGroup`, `permissionGroupMembers`,
    // `singleSignOnSignIn`, `oidcSettings`, `oidcStepUpOffered` and
    // `singleSignOnSignOutUrl`: 260->267.
    assert!(query_field_names.contains(&"permissionGroups"));
    assert!(query_field_names.contains(&"oidcSettings"));
    // Making text subtitles from image subtitles adds `imageSubtitleSources`:
    // 267->268.
    assert!(query_field_names.contains(&"imageSubtitleSources"));
    // Image subtitle OCR and cleanup add `subtitleCleanupPreview`,
    // `subtitleOcrGenerators` and `subtitleGenerationAvailable`: 268->271.
    assert!(query_field_names.contains(&"subtitleCleanupPreview"));
    assert!(query_field_names.contains(&"subtitleOcrGenerators"));
    assert!(query_field_names.contains(&"subtitleGenerationAvailable"));
    // The media file page, its filter options and the preview of a chosen
    // files delete: 271->274.
    for name in [
        "libraryMediaFilesPage",
        "libraryMediaFileFilterOptions",
        "deleteMediaFilesPreview",
    ] {
        assert!(query_field_names.contains(&name), "missing query {name}");
    }
    // One item's rank components are read through
    // `discoveryItemRankComponents`: 274->275.
    assert!(query_field_names.contains(&"discoveryItemRankComponents"));
    // Optical disc import adds `opticalSettings` and `opticalDrives`:
    // 275->277.
    assert!(query_field_names.contains(&"opticalDrives"));
    // Reading optical imports adds `opticalImport`, `opticalImports` and
    // `opticalDiscTitles`: 277->280.
    assert!(query_field_names.contains(&"opticalImports"));
    // The operator's key files and one worker's disc reading add
    // `opticalKeyFiles` and `opticalWorker`: 280->282.
    assert!(query_field_names.contains(&"opticalKeyFiles"));
    assert!(query_field_names.contains(&"opticalWorker"));
    // An import's disc menu and previews add `opticalDiscMenu` and
    // `opticalPreviews`: 282->284.
    assert!(query_field_names.contains(&"opticalDiscMenu"));
    assert!(query_field_names.contains(&"opticalPreviews"));
    // Every worker's disc reading and an import's chosen titles add
    // `opticalWorkers` and `opticalImportTitles`: 284->286.
    assert!(query_field_names.contains(&"opticalWorkers"));
    assert!(query_field_names.contains(&"opticalImportTitles"));
    // TheDiscDB's episode suggestions for a disc add
    // `opticalEpisodeSuggestions`: 286->287.
    assert!(query_field_names.contains(&"opticalEpisodeSuggestions"));
    // Transcoding on this machine, with the ffmpeg and worker it installs,
    // adds `transcodeLocal`: 287->288.
    assert!(query_field_names.contains(&"transcodeLocal"));
    // Reading chosen disc titles adds `opticalCopyChoices` and
    // `opticalTitlesNotOffered`: 288->290.
    assert!(query_field_names.contains(&"opticalCopyChoices"));
    assert!(query_field_names.contains(&"opticalTitlesNotOffered"));
    // Whether each disc title can be previewed yet adds
    // `opticalPreviewAvailability`: 290->291.
    assert!(query_field_names.contains(&"opticalPreviewAvailability"));
    // What a start of an optical import would meet adds `opticalStartCheck`:
    // 291->292.
    assert!(query_field_names.contains(&"opticalStartCheck"));
    // The transcode queue at a glance adds `transcodeSummary`: 292->293.
    assert!(query_field_names.contains(&"transcodeSummary"));
    // The other films of a discovery title's collection add
    // `discoveryCollectionMembers`: 294->295.
    assert!(query_field_names.contains(&"discoveryCollectionMembers"));
    // The workers waiting to pair add `transcodeWorkerPairings`: 295->296.
    assert!(query_field_names.contains(&"transcodeWorkerPairings"));
    // The stored network shares: 296->297.
    assert!(query_field_names.contains(&"networkShares"));
    // The file servers found on the local network: 297->298.
    assert!(query_field_names.contains(&"localNetworkServers"));
    // Linking a Weaver download client adds `weaverLink` and
    // `weaverLinkAvailability`: 298->300.
    assert!(query_field_names.contains(&"weaverLink"));
    assert!(query_field_names.contains(&"weaverLinkAvailability"));
    // Pairing a device with the instance adds `pairedDevices`: 300->301.
    assert!(query_field_names.contains(&"pairedDevices"));
    // The stills a worker brings ahead of a disc's read add
    // `opticalEarlyPreviews`: 301->302.
    assert!(query_field_names.contains(&"opticalEarlyPreviews"));
    // What a discovery title shows beyond its item adds `discoveryTitleMedia`:
    // 302->303.
    assert!(query_field_names.contains(&"discoveryTitleMedia"));
    // The count of a lifecycle rule's candidates adds
    // `lifecycleCandidateCount`: 303->304.
    assert!(query_field_names.contains(&"lifecycleCandidateCount"));
    assert_eq!(
        query_field_count, 304,
        "query fields: {query_field_names:?}"
    );
    // First-class proxies add one mutation, resetProxyHostKey: SSH host keys
    // are pinned on trust-on-first-use, so a legitimate server rekey needs an
    // explicit operator-driven way to forget the pin. Every other proxy and
    // download-client change is additive fields on types that already
    // existed. 215->216.
    // Indexer search adds two mutations on the interactive-search
    // job: issueInteractiveReleaseCandidateToken and queueUnlinkedRelease.
    // 216->218.
    // Admin-defined title tags add four mutations: the per-title patch
    // (updateTitleTags) plus the three registry writes beside the delay
    // profiles (create/update/deleteTitleTagDefinition). 220->224.
    // Series-movie tags add a fifth, updateSeriesMovieTags, beside
    // setSeriesMovieMonitored: a series movie is a link row rather than a
    // title, so its tag patch takes link ids and cannot ride updateTitleTags.
    // 224->225.
    // Request rules add eleven mutations: six authoring roots (create, matcher
    // edit, metadata edit, mode, delete, validate), the author-side preview,
    // the instance gate, and the three administrator claim operations.
    // 220->231.
    // Title-aware rule-editor previews add `testRuleSet`; tracked rule packs
    // add install, update preview, update, settings, copy, and delete actions:
    // mutation 236->243.
    // Failed-move recovery adds `abandonLocationOperation`, the way out of a
    // stalled operation whose storage is not coming back: mutation 247->248.
    // Public lists add nine mutations: follow, edit, enable, sync one, sync
    // all, unfollow, add and remove an exclusion, and set a member's list
    // policy. 250->259. Changing a list provider's server-wide settings adds
    // one more: 259->260.
    // Reopening a dismissed request and saving one catalog layout add
    // `reopenMediaRequest` and `setMyCatalogView`: 265->267.
    // Rebased to the release tree, as with the query count above: 267->271.
    // Linking a list account with a key the member supplies adds
    // `linkListAccountWithKey`: 271->272.
    // Abandoning an account link the member walked away from adds
    // `cancelListAccountLink`: 272->273.
    // One lifecycle rule state mutation replaces the separate mode and
    // arming mutations, and enabling a request rule replaces its mode setter
    // while the request-rule instance gate setter goes: 275->273.
    // Keeping a title adds `createOperatorKeepClaim`: 273->274.
    // Keeping a title is a tag rule's job, so `createOperatorKeepClaim` goes:
    // 274->273.
    // Episode-level Fix Match adds `reassignEpisodeFile`, which moves one
    // imported file to other episodes of its title: 273->274.
    assert!(mutation_field_names.contains(&"reassignEpisodeFile"));
    // Background restore adds `startInspectRestoreBundle` and
    // `startApplyRestoreBundle`, which return as soon as the work is accepted;
    // the inline operations stay as compatibility wrappers: 274->276.
    assert!(mutation_field_names.contains(&"startInspectRestoreBundle"));
    assert!(mutation_field_names.contains(&"startApplyRestoreBundle"));
    // Indexer clients add create, update, rotate and revoke, and paged query
    // search adds `continueInteractiveReleaseSearch`: 276->281.
    for name in [
        "createIndexerClient",
        "updateIndexerClient",
        "rotateIndexerClientKey",
        "revokeIndexerClientKey",
        "continueInteractiveReleaseSearch",
    ] {
        assert!(
            mutation_field_names.contains(&name),
            "missing mutation {name}"
        );
    }
    // Dashboard layouts add `setMyDashboardLayout` and
    // `resetMyDashboardLayout`: 281->283.
    for name in ["setMyDashboardLayout", "resetMyDashboardLayout"] {
        assert!(
            mutation_field_names.contains(&name),
            "missing mutation {name}"
        );
    }
    // Folder creation adds one mutation: 283->284.
    assert!(mutation_field_names.contains(&"createFolder"));
    // The first-run authentication decision adds one mutation: 284->285.
    assert!(mutation_field_names.contains(&"completeInitialAuthentication"));
    // Restarting so a saved listening address takes effect adds one
    // mutation: 285->286.
    assert!(mutation_field_names.contains(&"restartForNetworkChange"));
    // Folder-conflict resolution adds `previewPendingImportConflicts` and
    // `resolvePendingImportConflicts`: 286->288.
    for name in [
        "previewPendingImportConflicts",
        "resolvePendingImportConflicts",
    ] {
        assert!(
            mutation_field_names.contains(&name),
            "missing mutation {name}"
        );
    }
    // Durable source imports add acceptance, status, retry, and explicit skip,
    // and drop the compatibility `executeExternalImport`: 288->291.
    for name in [
        "startExternalImportSources",
        "externalImportSourceStatus",
        "retryExternalImportSources",
        "skipExternalImportSource",
    ] {
        assert!(
            mutation_field_names.contains(&name),
            "missing mutation {name}"
        );
    }
    assert!(!mutation_field_names.contains(&"executeExternalImport"));
    // Queueing a saved standby release with conflict confirmation adds
    // `queueStandbyRelease`: 291->292.
    assert!(mutation_field_names.contains(&"queueStandbyRelease"));
    // The server-side Arr custom-format translator adds
    // `translateArrCustomFormats`: 292->293.
    assert!(mutation_field_names.contains(&"translateArrCustomFormats"));
    // Import-warning dismissal adds one mutation and one exact-identity
    // input: 293->294.
    assert!(mutation_field_names.contains(&"setTrackedDownloadImportDismissed"));
    // Ignoring pending imports in bulk adds `ignorePendingImports`, one call
    // for a selection instead of one per row: 294->295.
    assert!(mutation_field_names.contains(&"ignorePendingImports"));
    // Guided tours record what an account has seen with `recordMyUiTours`:
    // 295->296.
    assert!(mutation_field_names.contains(&"recordMyUiTours"));
    // Clearing the warnings a backup restore left on the plugin catalog adds
    // `dismissPluginRestoreWarnings`, which returns the existing catalog
    // status payload: 296->297.
    assert!(mutation_field_names.contains(&"dismissPluginRestoreWarnings"));
    // Background grabs add the startGrab mutation root: mutation 297->298.
    // External rule imports start with `startExternalRuleImport`: 298->299.
    assert!(mutation_field_names.contains(&"startExternalRuleImport"));
    // Each library can control its background hash backfill: 299->300.
    assert!(mutation_field_names.contains(&"setLibraryFullHashBackfill"));
    // Staging a request subject's metadata adds `stageMyRequestMetadata`:
    // 300->301.
    assert!(mutation_field_names.contains(&"stageMyRequestMetadata"));
    // Changing monitoring for a selection of episodes adds
    // `setEpisodesMonitored`, one call instead of one per episode: 301->302.
    assert!(mutation_field_names.contains(&"setEpisodesMonitored"));
    // Sharing one film file between a movie and a series movie adds
    // `linkSameFilmFiles` and `unlinkSameFilmFiles`, and bad-media reports are
    // submitted, approved, approved for recycle and rejected: 302->308.
    for name in [
        "linkSameFilmFiles",
        "unlinkSameFilmFiles",
        "submitMediaIssue",
        "approveMediaIssue",
        "approveMediaIssueRecycleSearch",
        "rejectMediaIssue",
    ] {
        assert!(
            mutation_field_names.contains(&name),
            "missing mutation {name}"
        );
    }
    // Library numbering adds two mutations: switchLibraryNumbering and the
    // pending layout choice, choosePendingImportLibraryNumbering. 308->310.
    for name in [
        "switchLibraryNumbering",
        "choosePendingImportLibraryNumbering",
    ] {
        assert!(
            mutation_field_names.contains(&name),
            "missing mutation {name}"
        );
    }
    // Poster overlays add six mutations: per-library enablement, render
    // settings, template save and delete, rebuild, and revert all. Plex
    // collections from lists add `setPlexCollectionList` and
    // `syncPlexCollections`, ordering them `movePlexCollectionList` and
    // `movePlexCollectionProvider`, their posters `setPlexCollectionPoster`,
    // and custom logos `uploadPlexCollectionLogo`: 310->322. Each
    // media-server connection's push switch adds `setPosterPushConnection`:
    // 322->323. Lifecycle deletion dates on posters are a poster overlay
    // setting, not a mutation of their own.
    assert!(mutation_field_names.contains(&"setPosterPushConnection"));
    assert!(!mutation_field_names.contains(&"setLifecycleRuleShowDeletionDateOnPosters"));
    // Saved filters add create, update, delete and set-default: 323->327.
    // More than one quality profile per title adds the library's add/change
    // and remove, the title's own choice and its clearing, moving a file to
    // another quality profile, and switching an added quality profile for
    // many titles: 327->333.
    // The toast history records, marks seen, removes and clears toasts:
    // 333->337.
    for name in [
        "createMySavedFilter",
        "updateMySavedFilter",
        "deleteMySavedFilter",
        "setMyDefaultSavedFilter",
        "setLibraryAddedQualityProfile",
        "removeLibraryAddedQualityProfile",
        "setTitleQualityProfileChoice",
        "clearTitleQualityProfileChoice",
        "moveMediaFileToQualityProfile",
        "setTitlesAddedQualityProfileEnabled",
        "recordToast",
        "markToastsSeen",
        "removeToast",
        "clearToastHistory",
    ] {
        assert!(
            mutation_field_names.contains(&name),
            "missing mutation {name}"
        );
    }
    // Transcoding adds profile create, update and delete, a quality profile's
    // choice, the settings update and four worker mutations, and toast
    // history's four mutations arrived without a census update: 333->346.
    for name in [
        "createTranscodeProfile",
        "updateTranscodeProfile",
        "deleteTranscodeProfile",
        "setQualityProfileTranscoding",
        "updateTranscodeSettings",
        "registerTranscodeWorker",
        "renameTranscodeWorker",
        "revokeTranscodeWorker",
        "removeTranscodeWorker",
    ] {
        assert!(
            mutation_field_names.contains(&name),
            "missing mutation {name}"
        );
    }
    // Run controls add `cancelJobRun`, `pauseJobRun` and `resumeJobRun`:
    // 346->349.
    // Transcode jobs and their executors add releasing a parked job,
    // queueing and cancelling a job, setting storage mappings, and creating,
    // updating, turning on or off, probing and removing an SSH host: 349->358.
    // Setting an executor's CPU threads adds `setTranscodeExecutorThreads`:
    // 358->359.
    for name in [
        "releaseTranscodeWorkerParkedJob",
        "queueTranscodeJob",
        "cancelTranscodeJob",
        "setTranscodeStorageMappings",
        "createTranscodeSshHost",
        "updateTranscodeSshHost",
        "setTranscodeSshHostEnabled",
        "removeTranscodeSshHost",
        "setTranscodeExecutorThreads",
        "resetTranscodeSshHostWorkerKey",
    ] {
        assert!(
            mutation_field_names.contains(&name),
            "missing mutation {name}"
        );
    }
    // Later transcode mutations made 363. Pausing and resuming a transcode
    // job no run shows yet add `pauseTranscodeJob` and `resumeTranscodeJob`:
    // 365.
    assert!(mutation_field_names.contains(&"pauseTranscodeJob"));
    assert!(mutation_field_names.contains(&"resumeTranscodeJob"));
    // Running an import that waits out its retry backoff now adds
    // `retryTrackedDownloadImport`: 366.
    assert!(mutation_field_names.contains(&"retryTrackedDownloadImport"));
    // Activity dismisses failed runs through `dismissFailedJobRuns`: 366->367.
    assert!(mutation_field_names.contains(&"dismissFailedJobRuns"));
    // Turning Scryer's own ffmpeg on or off adds
    // `setTranscodeLocalFfmpegEnabled`: 367->368. Deprecated since, and so
    // left out of default introspection with the managed ffmpeg's own
    // install, check, update and auto-update mutations (counted below).
    assert!(!mutation_field_names.contains(&"setTranscodeLocalFfmpegEnabled"));
    // Queueing a failed or cancelled transcode job again adds
    // `retryTranscodeJob`: 368->369.
    assert!(mutation_field_names.contains(&"retryTranscodeJob"));
    // Testing Expert arguments on a worker adds `testTranscodeArguments`:
    // 369->370.
    assert!(mutation_field_names.contains(&"testTranscodeArguments"));
    // Comparing a profile's encode with its source adds
    // `startTranscodeComparison`: 370->371.
    assert!(mutation_field_names.contains(&"startTranscodeComparison"));
    // Stopping a running comparison adds `cancelTranscodeComparison`:
    // 371->372.
    assert!(mutation_field_names.contains(&"cancelTranscodeComparison"));
    // Choosing a title's artwork and clearing the choice add
    // `setTitleArtwork` and `clearTitleArtworkChoice`: 372->374.
    assert!(mutation_field_names.contains(&"setTitleArtwork"));
    assert!(mutation_field_names.contains(&"clearTitleArtworkChoice"));
    // Stopping a test of Expert arguments adds
    // `cancelTranscodeArgumentsTest`: 374->375.
    assert!(mutation_field_names.contains(&"cancelTranscodeArgumentsTest"));
    // Subtitle language profiles add `createSubtitleLanguageProfile`,
    // `updateSubtitleLanguageProfile`, `deleteSubtitleLanguageProfile`,
    // `setLibrarySubtitleLanguageProfile` and
    // `setTitleSubtitleLanguageProfile`; the missing-subtitles list adds
    // `startSubtitleMissingSearch`; the manual tools add `uploadSubtitle`,
    // `applySubtitleShift` and `applySubtitleResync`: 375->384.
    assert!(mutation_field_names.contains(&"applySubtitleResync"));
    // Permission groups, API key permissions and single sign-on add eighteen
    // mutations: 384->402.
    assert!(mutation_field_names.contains(&"completeOidcSignIn"));
    // `startSubtitleGeneration`: 402->403.
    assert!(mutation_field_names.contains(&"startSubtitleGeneration"));
    // `applySubtitleCleanup`: 403->404.
    assert!(mutation_field_names.contains(&"applySubtitleCleanup"));
    // `deleteMediaFiles`: 404->405.
    assert!(mutation_field_names.contains(&"deleteMediaFiles"));
    // Optical disc import adds `updateOpticalSettings`, `inspectOpticalDisc`
    // and `startOpticalImport`: 405->408.
    assert!(mutation_field_names.contains(&"startOpticalImport"));
    // `cancelOpticalImport` and `ejectOpticalDisc`: 408->410.
    assert!(mutation_field_names.contains(&"ejectOpticalDisc"));
    // `setOpticalWorkerEnabled` and `removeOpticalKeyFile`: 410->412. Key
    // files are added through their own upload route, not GraphQL.
    assert!(mutation_field_names.contains(&"setOpticalWorkerEnabled"));
    assert!(!mutation_field_names.contains(&"addOpticalKeyFile"));
    // `requestOpticalPreview`: 412->413. Menu pictures and preview files
    // are served by their own routes, not GraphQL.
    assert!(mutation_field_names.contains(&"requestOpticalPreview"));
    // Confirming an import's titles and trying a title again add
    // `confirmOpticalImport` and `retryOpticalTitles`: 413->415.
    assert!(mutation_field_names.contains(&"confirmOpticalImport"));
    assert!(mutation_field_names.contains(&"retryOpticalTitles"));
    // Naming the reader of an import's next read adds
    // `selectOpticalReader`: 415->416.
    assert!(mutation_field_names.contains(&"selectOpticalReader"));
    // A ticket for a player to open one preview file adds
    // `requestOpticalPreviewTicket`: 416->417.
    assert!(mutation_field_names.contains(&"requestOpticalPreviewTicket"));
    // Transcoding on this machine adds its switch, update check, update and
    // auto-update mutations: 417->421.
    for name in [
        "setTranscodeLocalEnabled",
        "checkTranscodeLocalUpdate",
        "updateTranscodeLocal",
        "setTranscodeLocalAutoUpdate",
    ] {
        assert!(
            mutation_field_names.contains(&name),
            "missing mutation {name}"
        );
    }
    // Accepting a disc read a title waits on because it plays files the read
    // could not read whole adds `acceptOpticalRead`: 421->422.
    assert!(mutation_field_names.contains(&"acceptOpticalRead"));
    // Restarting Scryer's own transcode worker adds
    // `restartTranscodeLocalWorker`: 422->423.
    assert!(mutation_field_names.contains(&"restartTranscodeLocalWorker"));
    // Finding MakeMKV's own titles of a disc adds `scanOpticalTitles`:
    // 423->424.
    assert!(mutation_field_names.contains(&"scanOpticalTitles"));
    // The MakeMKV registration key adds `setOpticalMakemkvKey` and
    // `removeOpticalMakemkvKey`: 424->426. No query returns it.
    assert!(mutation_field_names.contains(&"setOpticalMakemkvKey"));
    assert!(mutation_field_names.contains(&"removeOpticalMakemkvKey"));
    // A transcode worker's own schedule adds `setTranscodeWorkerSchedule`:
    // 426->427.
    assert!(mutation_field_names.contains(&"setTranscodeWorkerSchedule"));
    // Changing what was answered ahead for an optical import adds
    // `answerOpticalImport`: 427->428.
    assert!(mutation_field_names.contains(&"answerOpticalImport"));
    // Deciding a waiting worker adds `approveTranscodeWorkerPairing` and
    // `denyTranscodeWorkerPairing`: 431->433.
    assert!(mutation_field_names.contains(&"approveTranscodeWorkerPairing"));
    assert!(mutation_field_names.contains(&"denyTranscodeWorkerPairing"));
    // Network shares add `checkNetworkShare`, `checkStoredNetworkShare`,
    // `listNetworkServerShares`, `addNetworkShare`,
    // `updateNetworkShareAccount` and `removeNetworkShare`: 433->439.
    for name in [
        "checkNetworkShare",
        "checkStoredNetworkShare",
        "listNetworkServerShares",
        "addNetworkShare",
        "updateNetworkShareAccount",
        "removeNetworkShare",
    ] {
        assert!(
            mutation_field_names.contains(&name),
            "missing mutation {name}"
        );
    }
    // Linking a Weaver download client adds `startWeaverLink` and
    // `unlinkWeaver`: 439->441.
    assert!(mutation_field_names.contains(&"startWeaverLink"));
    assert!(mutation_field_names.contains(&"unlinkWeaver"));
    // Pairing a device adds `showDevicePairing`, `closeDevicePairing`,
    // `pairDevice` and `removePairedDevice`: 441->445.
    assert!(mutation_field_names.contains(&"pairDevice"));
    // The five managed ffmpeg mutations those replace are deprecated:
    // 445->440.
    assert!(!mutation_field_names.contains(&"installTranscodeManagedFfmpeg"));
    // What is picked in an open optical import adds `setOpticalImportTarget`,
    // `editOpticalImportTitles` and `setOpticalImportPieces`: 440->443.
    for name in [
        "setOpticalImportTarget",
        "editOpticalImportTitles",
        "setOpticalImportPieces",
    ] {
        assert!(
            mutation_field_names.contains(&name),
            "missing mutation {name}"
        );
    }
    assert_eq!(
        mutation_field_count, 443,
        "mutation fields: {mutation_field_names:?}"
    );
    // Cross-library transfer (T082, FR-055/FR-056) surfaces destination-title
    // detection on the existing classified-title payload: five additive fields
    // and one new enum for the match outcome (unique, none, ambiguous,
    // same-name-without-identity), so ENUM 123->124 and public types 655->656.
    // No new object, input, query, or mutation.
    // Series↔anime facet conversion (T083, FR-057/FR-058) adds one field on the
    // same classified-title payload plus the conversion payload, its per-setting
    // payload, and the setting-disposition enum (becomes invalid, resets,
    // changes meaning): OBJECT 341->343, ENUM 124->125, public types 656->659.
    // The FR-060/FR-062 link and collection dispositions ride the existing plan
    // items behind new reason codes, so they add no type.
    // Merging into an existing destination title (T085, US7, FR-063 to FR-071)
    // adds the FR-071 preview summary on the existing preview payload and the
    // named candidates behind the ids-only ambiguous list. Nine payload objects
    // (merge preview, blocked record, destination-wins entry, table
    // disposition, role change, reserved-tag conflict, media-request repoint,
    // dropped category, ambiguous candidate) and five enums (disposition,
    // block reason, media role, role-change reason, post-merge work):
    // OBJECT 343->352, ENUM 125->130, public types 659->673. No new query,
    // mutation, or input: `merges` and `ambiguousDestinationCandidates` are
    // additive fields on payloads that already exist.
    // Retiring the direct root write (T093, FR-077/SC-009) deprecates the
    // TitleOptionsInput.rootFolderId input field. Deprecated input fields drop
    // out of default introspection the way deprecated output fields do, but
    // this census counts types and root fields only, so every count below is
    // unchanged.
    // Reaching the "files are already there" adoption engine (T052, US3,
    // FR-050 to FR-053) adds one enum, LocationExecutionModeInput, and an
    // optional `mode` field on each of the two existing location inputs:
    // ENUM 130->131, public types 677->678. The requestable enum is narrower
    // than the reported LocationExecutionModeValue on purpose: CATALOG_ONLY is
    // derived from a fileless selection (FR-076) and is never requestable.
    // Query, mutation, subscription, OBJECT, and INPUT_OBJECT counts are
    // unchanged: both fields join input objects that already exist.
    // Descoping the merge engine to "media file records and history, everything
    // else retires with the title" (FR-063 to FR-071) removes five merge payload
    // objects (table disposition, reserved-tag conflict, media-request repoint,
    // dropped category, destination-wins entry) and two merge enums (disposition,
    // post-merge work); folding US4's root change and US5's consolidation onto
    // one root-scoped planner replaces their two preview payloads with one
    // (`LocationRootScopePreviewPayload`): OBJECT 385->379, ENUM 140->138,
    // public types 730->722.
    // Folding the surface to match — one `locationRootScopePreview` query and
    // one `rootScope` start target in place of the change/consolidation pair —
    // then removes two inputs: `LocationRootScopePreviewInput` and
    // `LocationRootScopeTargetInput` replace the four
    // `LocationRootChange*`/`LocationRootConsolidation*` inputs, so
    // INPUT_OBJECT 193->191 and public types 722->720. Query fields drop by one
    // (150->149) with the second preview root; OBJECT and ENUM are unchanged.
    // Live transfer progress (0.20.0) adds three subscriptions that mirror the
    // summary, page, and files reads so Activity can follow a transfer without
    // polling: subscription 14->17.
    // Toast history's `toastHistory` subscription arrived without a census
    // update: 17->18.
    // Background service status adds `serviceEvents`: subscription 18->19.
    // Activity follows the transcodes no run shows yet through
    // `waitingTranscodeJobsChanged`: 19->20.
    // The transcoding settings follow Scryer's own worker through
    // `localTranscodeWorkerChanged`: 20->21.
    // The lists of transcode workers and SSH hosts follow
    // `transcodeWorkersChanged`: 21->22.
    // Optical imports announce their changes through
    // `opticalImportChanged`: 22->23.
    // The workers waiting to pair announce their changes through
    // `transcodeWorkerPairingsChanged`: 23->24.
    assert_eq!(subscription_field_count, 24);
    // Indexer search: the query subject on the interactive-search
    // job and the unlinked grab add the types below on top of the proxies
    // census. Combined with the location-surface fold above, the totals are
    // public types 720->724, OBJECT 379->380, INPUT_OBJECT 191->193, and
    // ENUM 138->139.
    // Admin-defined title tags add four objects (the definition, the rewrite
    // counts, and the mutation and deletion payloads that carry them) and three
    // inputs (create, update, and the per-title tag patch): OBJECT 388->392,
    // INPUT_OBJECT 198->201, public types 738->745. `TitleCatalogFilterInput.tags`
    // and the `updateTitleTags` result are additive on types that already
    // exist, and no enum joins the schema.
    // Series-movie tags and the lifecycle tag actions add one input,
    // UpdateSeriesMovieTagsInput: INPUT_OBJECT 201->202, public types 745->746.
    // Everything else in that work is additive on types that already exist -
    // `tags` on the series-movie link payload, the action spec and the action
    // input, `seriesMovieCount` on the tag definition, `seriesMovies` on the
    // rewrite counts, `requiresTags` on the action descriptor - and the two new
    // action kinds are values inside the existing LifecycleActionKind enum,
    // so OBJECT and ENUM are unchanged.
    // Request rules add fourteen objects (rule set, revision, detail, delete
    // payload, validation payload, reason, vote, decision, author preview,
    // requester pre-flight, instance gates, title claim, media-request lease,
    // and the request's submit-time metadata), eleven inputs (six authoring,
    // the preview pair, the gate, and the three claim operations), and six
    // enums (evaluation mode, decision outcome, vote, and the three lifecycle
    // claim enums): OBJECT 388->402, INPUT_OBJECT 198->209, ENUM 140->146,
    // public types 738->769. The additive fields on the existing media-request
    // payload and its three inputs add no type.
    // Provider config schemas add the field-condition payload (visibleWhen /
    // requiredWhen on a plugin config field) and its operator enum:
    // OBJECT 406->407, ENUM 146->147, public types 777->779. The `advanced`
    // flag is an additive field on the existing config-field payload.
    // Rule-editor scoring previews add seven payload objects and two inputs;
    // tracked rule packs add four payload objects and one input. Together they
    // move OBJECT 408->419, INPUT_OBJECT 213->216, and public types 780->794;
    // the additions introduce no enum or scalar types.
    // Native media analysis adds 25 payload objects, two disc-selection inputs,
    // and three enums for diagnostics and provenance: public types 794->824.
    // Four mutations list episode targets, inspect diagnostics, select disc
    // titles, and map episodes; query and subscription roots are unchanged.
    // Schema-2 lifecycle sequences add seven objects (the sequence, its
    // steps, descriptors, progress, checkpoints, and job receipts), three
    // input objects, and two enums for step kind and search condition:
    // public types 824->836, OBJECT 444->451, INPUT_OBJECT 218->221, and
    // ENUM 150->152.
    // Live transfer progress adds the snapshot, title, and file payloads
    // (`LocationTransferSnapshotPayload`, `LocationTransferTitlePayload`,
    // `LocationTransferFilePayload`); conflict resolution during transfers
    // adds the per-title `LocationTitleFoldersPayload` on the preview; and
    // failed-move recovery adds `LocationRetrySelectionPayload` with its
    // `LocationRetryTitlePayload` rows and `AbandonLocationOperationPayload`:
    // OBJECT 451->458, public types 836->843. Reason codes and the third
    // requestable mode are additive fields and enum values on types that
    // already existed, so INPUT_OBJECT and ENUM counts are unchanged.
    // Unified automatic-search semantics add the one-variant
    // `AcquisitionSearchIntentValue` enum, which names why a search was
    // started: ENUM 152->153, public types 843->844. Nothing else in the
    // schema moved with it - it is an additive enum on existing types.
    // Parsed stereoscopy adds one payload object and four enums for
    // presentation, layout, sampling, and encoding: public types 844->849.
    // The release-numbering bridge adds the `ReleaseNumberingValue` enum, which
    // names the episode order a title's releases are read in. It is surfaced as
    // an additive field on `TitleOptionsInput` and `TitlePayload`, both of which
    // already existed: ENUM 157->158, public types 849->850, and no change to
    // OBJECT or INPUT_OBJECT.
    // The library-scoped Manage Subtitles permission restructures the subtitle
    // search reply: `searchSubtitles` now returns `SubtitleSearchPayload`
    // (status, resolved language, available languages, results) instead of a
    // bare result list, so provider readiness is the server's answer rather
    // than something the client sniffs. That adds the payload object and the
    // `SubtitleSearchStatus` enum: OBJECT 459->460, ENUM 158->159, public types
    // 850->852. Root-field and INPUT_OBJECT counts are unchanged - the mutation
    // already existed, `SearchSubtitlesInput` only made `language` optional, and
    // MANAGE_SUBTITLES is a value on the existing `LibraryPermissionValue`.
    // Which import actions a download offers is now the server's answer rather
    // than something each surface re-derives, so `DownloadQueueItemPayload`
    // carries a `DownloadImportActionsPayload`: OBJECT 460->461, public types
    // 852->853. It is an additive field on a type that already existed, so no
    // other count moves.
    // The catalogue's file and attention filters add two fields to the existing
    // `TitleCatalogFilterInput`, four counts to the existing
    // `TitleCatalogFilterCountsPayload`, and the `TitleCatalogPresenceValue` enum
    // the first of them needs: ENUM 162->163 and public types 864->865. Both
    // other changes are additive fields on types that already existed, so no
    // OBJECT or INPUT_OBJECT count moves.
    // Explicit grab destinations add indexerGrabClients and downloadClientCategories,
    // queueIndexerSearchAssignment, two objects, and IndexerGrabSelectionInput.
    // Dashboard summary and recent imports add two queries, three objects, and
    // DashboardImportKindValue. Together: queries 170->174, mutations 248->249,
    // OBJECT 461->466, INPUT_OBJECT 221->222, ENUM 159->160, public types 853->860.
    for name in [
        "indexerGrabClients",
        "downloadClientCategories",
        "dashboardSummary",
        "dashboardRecentImports",
    ] {
        assert!(query_field_names.contains(&name), "missing query {name}");
    }
    assert!(mutation_field_names.contains(&"queueIndexerSearchAssignment"));
    for name in [
        "IndexerGrabClientPayload",
        "DownloadClientCategoriesPayload",
        "IndexerGrabSelectionInput",
        "DashboardSummaryPayload",
        "DashboardIndexerStatsPayload",
        "DashboardRecentImportPayload",
        "DashboardImportKindValue",
    ] {
        assert!(public_type_names.contains(&name), "missing type {name}");
    }
    // External intake adds one mutation, one input, one payload, and two enums.
    assert!(mutation_field_names.contains(&"submitExternalRelease"));
    for name in [
        "SubmitExternalReleaseInput",
        "ExternalReleasePayload",
        "ExternalReleaseProtocolValue",
        "ExternalReleaseStatusValue",
    ] {
        assert!(public_type_names.contains(&name), "missing type {name}");
    }
    // Public lists add ten queries and nine mutations with their payload,
    // input and enum types, and give media requests an origin: public types
    // 864->909, OBJECT 467->492, INPUT_OBJECT 223->230, ENUM 162->175.
    for name in [
        "listProviders",
        "listSubscriptions",
        "listSubscription",
        "listSubscriptionMemberships",
        "listSyncRuns",
        "listSubscriptionPreview",
        "listUrlPreview",
        "listSourcePreview",
        "listExclusions",
        "listMemberPolicies",
    ] {
        assert!(query_field_names.contains(&name), "missing query {name}");
    }
    for name in [
        "subscribeList",
        "updateListSubscription",
        "setListSubscriptionEnabled",
        "syncListSubscription",
        "syncAllLists",
        "unsubscribeList",
        "addListExclusion",
        "removeListExclusion",
        "setMemberListPolicy",
    ] {
        assert!(
            mutation_field_names.contains(&name),
            "missing mutation {name}"
        );
    }
    for name in [
        "ListProviderPayload",
        "ListSubscriptionPayload",
        "ListMembershipPagePayload",
        "ListSyncRunPayload",
        "ListPreviewPayload",
        "ListExclusionPayload",
        "MemberListPolicyPayload",
        "MediaRequestOriginPayload",
        "SubscribeListInput",
        "UpdateListSubscriptionInput",
        "ListSourceInput",
        "AddListExclusionInput",
        "ListScope",
        "ListMode",
        "ListOnLeave",
        "ListSyncState",
        "ListPolicy",
        "ListExclusionScope",
        "ListSyncRunOutcome",
        "ListMembershipState",
        "ListFilterKind",
        "ListAuthBadge",
        "ListSourceParamType",
        "ListNoteTone",
        "MediaRequestOriginKind",
    ] {
        assert!(public_type_names.contains(&name), "missing type {name}");
    }
    // Server-wide list provider settings add one query, one mutation, the
    // settings and field payloads and the change input; a title's public-list
    // provenance adds one payload on an additive title field: public types
    // 909->913, OBJECT 492->495, INPUT_OBJECT 230->231.
    assert!(query_field_names.contains(&"listProviderSettings"));
    assert!(mutation_field_names.contains(&"updateListProviderSettings"));
    for name in [
        "ListProviderSettingsPayload",
        "ListProviderSettingFieldPayload",
        "ListProviderSettingChangeInput",
        "TitleListMembershipPayload",
    ] {
        assert!(public_type_names.contains(&name), "missing type {name}");
    }
    // The rule tester's listing facts add one input and one payload, and the
    // media file's frozen listing adds one payload:
    // public types 913->916, OBJECT 495->497, INPUT_OBJECT 231->232.
    assert!(public_type_names.contains(&"RuleSetTestListingInput"));
    assert!(public_type_names.contains(&"RuleSetTestListingPayload"));
    assert!(public_type_names.contains(&"ReleaseListingPayload"));
    // The catalogue's file and attention filters add the
    // `TitleCatalogPresenceValue` enum on top: ENUM 175->176, public types
    // 916->917; their other changes are additive fields on existing types.
    assert!(public_type_names.contains(&"TitleCatalogPresenceValue"));
    // Moving recycle bin entries with a changed location reports the move and
    // its failures in two payloads: public types 917->919, OBJECT 497->499.
    assert!(public_type_names.contains(&"RecycleBinRelocationPayload"));
    assert!(public_type_names.contains(&"RecycleBinRelocationFailurePayload"));
    // Private account management adds six credential-free output objects.
    // Per-device catalog layouts add one payload, two inputs and two enums:
    // public types 925->930, OBJECT 505->506, INPUT_OBJECT 232->234,
    // ENUM 176->178.
    assert!(public_type_names.contains(&"UiCatalogViewSettingPayload"));
    assert!(public_type_names.contains(&"SetMyCatalogViewInput"));
    // Facet ratings and canonical vocabulary add three payload objects and
    // one rating-minimum input. Existing filter enums gain values, not types.
    assert!(query_field_names.contains(&"canonicalTagVocabulary"));
    for name in [
        "CanonicalTagVocabularyPayload",
        "CanonicalTagVocabularyEntryPayload",
        "ListRatingMinimumPayload",
        "ListRatingMinimumInput",
    ] {
        assert!(public_type_names.contains(&name), "missing type {name}");
    }
    // Scheduled scripts add the language, trigger, schedule kind and weekday
    // enums, the schedule input, and the stored-schedule and schedule-check
    // payloads: public types 934->941, OBJECT 509->511, INPUT_OBJECT 235->236,
    // ENUM 178->182.
    for name in [
        "ScriptLanguageValue",
        "ScriptTriggerValue",
        "ScriptScheduleKindValue",
        "ScheduleWeekdayValue",
        "ScriptScheduleInput",
        "ScriptSchedulePayload",
        "ScriptScheduleValidationPayload",
    ] {
        assert!(public_type_names.contains(&name), "missing type {name}");
    }
    // Rebased to the release tree: public types 941->954, OBJECT 511->516,
    // INPUT_OBJECT 236->239, ENUM 182->187. `CUSTOM_JOB` is a value on the
    // existing job-key enum and `customJobId` an additive field, so scheduled
    // scripts as jobs add no type.
    // Stringly-typed 0.21.15 fields became enums: public types 954->962,
    // ENUM 187->195. No object, input, or root field was added.
    for name in [
        "UserListAccountStatusValue",
        "ListAccountPollStatusValue",
        "PasskeyImpactValue",
        "ConfigValueSourceValue",
        "PasskeyRelyingPartySourceValue",
        "PublicUrlErrorCodeValue",
        "DownloadPasswordFailureCodeValue",
        "CanonicalTagCategoryValue",
    ] {
        assert!(public_type_names.contains(&name), "missing type {name}");
    }
    // Linking a list account with a key the member supplies adds the key
    // description on a provider and the link result: public types 962->964,
    // OBJECT 516->518.
    for name in ["ListMemberKeyPayload", "ListAccountKeyLinkPayload"] {
        assert!(public_type_names.contains(&name), "missing type {name}");
    }
    // Rename previews now expose the existing per-title naming context.
    assert!(public_type_names.contains(&"MediaRenameNamingContextPayload"));
    assert!(public_type_names.contains(&"MovieAvailabilityPayload"));
    for name in [
        "FileScoreEvaluationPayload",
        "FileScoreSelectionInput",
        "HistoryScoreComparisonPayload",
        "HistoryScoringPayload",
        "ScoreEvaluationEntryPayload",
    ] {
        assert!(public_type_names.contains(&name), "missing type {name}");
    }
    assert!(mutation_field_names.contains(&"refreshFileScores"));
    assert!(mutation_field_names.contains(&"cancelFileScoreRefresh"));
    // The lifecycle rule state enum replaces the evaluation mode enum and one
    // confirmation input replaces the mode and arming inputs; request rules drop
    // the instance-gate object, its input, and the mode input: public types
    // 971->967, OBJECT 524->523, INPUT_OBJECT 240->237.
    // Episode-level Fix Match adds its input and payload: public types
    // 967->969, OBJECT 523->524, INPUT_OBJECT 237->238.
    assert!(public_type_names.contains(&"ReassignEpisodeFileInput"));
    assert!(public_type_names.contains(&"ReassignEpisodeFilePayload"));
    // Value-dependent indexer config fields add their payload, a plugin sign-in
    // challenge adds its payload, and curated palettes add the palette enum:
    // public types 969->972, OBJECT 524->526, ENUM 195->196.
    for name in [
        "PluginDynamicConfigFieldsPayload",
        "PluginLoginChallengePayload",
        "UiPaletteValue",
    ] {
        assert!(public_type_names.contains(&name), "missing type {name}");
    }
    // Structured rule diagnostics share one object across release, request,
    // and lifecycle validation: public types 972->973, OBJECT 526->527.
    assert!(public_type_names.contains(&"RuleValidationDiagnosticPayload"));
    // Background restore adds the attempt it reports, `RestoreJobPayload`:
    // public types 973->974, OBJECT 527->528.
    assert!(public_type_names.contains(&"RestoreJobPayload"));
    // Indexer clients add their configuration and grant inputs, the client,
    // grant and issued-key payloads, and the protocol and request-outcome
    // enums; raw search adds the capability-source enum: public types
    // 974->982, OBJECT 528->531, INPUT_OBJECT 238->240, ENUM 196->199.
    for name in [
        "IndexerClientConfigurationInput",
        "IndexerClientGrantInput",
        "IndexerClientPayload",
        "IndexerClientGrantPayload",
        "IssuedIndexerClientKeyPayload",
        "IndexerClientProtocolValue",
        "IndexerClientRequestOutcomeValue",
        "IndexerCapsSourceValue",
    ] {
        assert!(public_type_names.contains(&name), "missing type {name}");
    }
    // Dashboard layouts add the breakpoint enum, the layout and item objects,
    // and their two inputs: public types 982->987, OBJECT 531->533,
    // INPUT_OBJECT 240->242, ENUM 199->200.
    for name in [
        "UiDashboardBreakpoint",
        "UiDashboardLayout",
        "UiDashboardLayoutItem",
        "UiDashboardLayoutItemInput",
        "SetMyDashboardLayoutInput",
    ] {
        assert!(public_type_names.contains(&name), "missing type {name}");
    }
    // Initial authentication adds its choice enum, input, and result payload.
    for name in [
        "InitialAuthenticationMode",
        "CompleteInitialAuthenticationInput",
        "InitialAuthenticationPayload",
    ] {
        assert!(public_type_names.contains(&name), "missing type {name}");
    }
    // Tagged alias metadata adds TitleAliasPayload: public types 990->991,
    // OBJECT 534->535.
    assert!(public_type_names.contains(&"TitleAliasPayload"));
    // Unroutable search results add InteractiveReleaseSearchUnroutableResultsPayload:
    // public types 991->992, OBJECT 535->536.
    assert!(public_type_names.contains(&"InteractiveReleaseSearchUnroutableResultsPayload"));
    // The listening address adds what pins it and the first-run network
    // choice: public types 992->994, ENUM 201->203. The stated baseline was
    // also one OBJECT behind the schema it ran against, so the totals absorb
    // that drift: public types 994->995, OBJECT 536->537.
    for name in ["BindPinValue", "InitialNetworkAccess"] {
        assert!(public_type_names.contains(&name), "missing type {name}");
    }
    // Watch-history sweep state on media-server connections adds
    // MediaServerWatchSignalSyncPayload: public types 995->996, OBJECT 537->538.
    assert!(public_type_names.contains(&"MediaServerWatchSignalSyncPayload"));
    // Paged discovery sections and the "browse by" cards add the browse card
    // payload and two enums (section sort and browse label family): public
    // types 996->999, OBJECT 538->539, ENUM 203->205. The section input fields,
    // the section on the items payload and the grid preferences are additive
    // fields on types that already existed.
    for name in [
        "DiscoveryBrowseLabelPayload",
        "DiscoveryBrowseLabelFamilyValue",
        "DiscoverySectionSortValue",
    ] {
        assert!(public_type_names.contains(&name), "missing type {name}");
    }
    // Folder-conflict resolution adds the pending-conflict task, preview, row
    // and rename payloads, two inputs and two enums: public types 999->1007,
    // OBJECT 539->543, INPUT_OBJECT 243->245, ENUM 205->207.
    for name in [
        "PendingImportConflictTaskPayload",
        "PendingImportConflictPreviewPayload",
        "PendingImportConflictInput",
        "PendingImportConflictPolicy",
    ] {
        assert!(public_type_names.contains(&name), "missing type {name}");
    }
    // Durable source imports add a job progress object and per-item receipt
    // object, and dropping `executeExternalImport` removes its result payload:
    // public types 1007->1008, OBJECT 543->544.
    for name in [
        "ExternalImportSourceJobPayload",
        "ExternalImportSourceItemPayload",
    ] {
        assert!(public_type_names.contains(&name), "missing type {name}");
    }
    assert!(!public_type_names.contains(&"ExternalImportResultPayload"));
    // Standby queueing adds its payload, the conflict identity input and the
    // choice enum: public types 1008->1011, OBJECT 544->545,
    // INPUT_OBJECT 245->246, ENUM 207->208.
    for name in [
        "QueueStandbyReleasePayload",
        "StandbyConflictIdentityInput",
        "StandbyQueueChoiceValue",
    ] {
        assert!(public_type_names.contains(&name), "missing type {name}");
    }
    // The library graph catalog view is a GRAPH value on the existing catalog
    // view mode enum, so every count below is unchanged.
    // The library graph read adds the graph, node, edge and cluster objects
    // and its input, and expanding a node adds the neighbours input: public
    // types 1007->1013, OBJECT 543->547, INPUT_OBJECT 245->247.
    for name in [
        "LibraryGraph",
        "LibraryGraphNode",
        "LibraryGraphEdge",
        "LibraryGraphCluster",
        "LibraryGraphInput",
        "DiscoveryNeighborsInput",
    ] {
        assert!(public_type_names.contains(&name), "missing type {name}");
    }
    // Neighbour groups wrap the expansion in a payload that carries the
    // gateway's neighbourhoods: public types 1017->1019, OBJECT 549->551.
    for name in ["DiscoveryNeighborsPayload", "DiscoveryNeighborGroup"] {
        assert!(public_type_names.contains(&name), "missing type {name}");
    }
    // Ranking-only audio language preferences add the per-release rank on a
    // decision and the priority enum: public types 1019->1021, OBJECT 551->552,
    // ENUM 209->210.
    assert!(public_type_names.contains(&"AudioLanguageRankPayload"));
    // The per-profile decision order replaces the library audio language
    // priority and the profile ranking mode: QualityDecisionGateValue and
    // ReleaseDecidingStepValue arrive as AudioLanguagePriorityValue and
    // QualityRankingModeValue leave, so every count is unchanged.
    for name in ["QualityDecisionGateValue", "ReleaseDecidingStepValue"] {
        assert!(public_type_names.contains(&name), "missing type {name}");
    }
    for name in ["AudioLanguagePriorityValue", "QualityRankingModeValue"] {
        assert!(!public_type_names.contains(&name), "retired type {name}");
    }
    // The Arr custom-format translator adds its result objects, its input and
    // score input, and its source, severity and status enums: public types
    // 1022->1032, OBJECT 552->557, INPUT_OBJECT 247->249, ENUM 211->214.
    for name in [
        "ArrCustomFormatTranslationPayload",
        "ArrCustomFormatPayload",
        "ArrCustomFormatDiagnosticPayload",
        "ArrCustomFormatSuggestedScorePayload",
        "ArrCustomFormatSpecificationPayload",
        "TranslateArrCustomFormatsInput",
        "ArrCustomFormatScoreInput",
        "ArrSourceApplication",
        "ArrDiagnosticSeverity",
        "ArrCustomFormatStatus",
    ] {
        assert!(public_type_names.contains(&name), "missing type {name}");
    }
    // The dismissal command's TrackedDownloadImportTrackingInput: +1.
    assert!(public_type_names.contains(&"TrackedDownloadImportTrackingInput"));
    // The media-server account list and the bulk pending-import ignore each
    // add result objects: MediaServerConnectionAccountPayload,
    // IgnorePendingImportsPayload and IgnorePendingImportFailurePayload.
    // Public types 1033->1036, OBJECT 557->560.
    for name in [
        "MediaServerConnectionAccountPayload",
        "IgnorePendingImportsPayload",
        "IgnorePendingImportFailurePayload",
    ] {
        assert!(public_type_names.contains(&name), "missing type {name}");
    }
    // The request list's order argument adds MediaRequestOrderValue:
    // public types 1036->1037, ENUM 214->215.
    assert!(public_type_names.contains(&"MediaRequestOrderValue"));
    // A lifecycle rule declares its actions in its own Rego source. The
    // stored action spec, both action catalogs and the four action inputs go
    // (LifecycleActionSpec, LifecycleActionDescriptor,
    // LifecycleActionStepDescriptor, LifecycleActionInput,
    // LifecycleActionSequenceInput, LifecycleActionStepInput,
    // LifecycleActionStepParametersInput), with the catalog-only enums
    // LifecycleActionSubject and LifecycleRiskClass. The source's
    // declaration and a title's decided actions arrive as
    // LifecycleDeclaredActions, LifecycleDecidedActions and the
    // LifecycleActionHead enum: public types 1037->1031, OBJECT 560->559,
    // INPUT_OBJECT 250->246, ENUM 215->214.
    for name in [
        "LifecycleDeclaredActions",
        "LifecycleDecidedActions",
        "LifecycleActionHead",
    ] {
        assert!(public_type_names.contains(&name), "missing type {name}");
    }
    for name in [
        "LifecycleActionSpec",
        "LifecycleActionDescriptor",
        "LifecycleActionStepDescriptor",
        "LifecycleActionInput",
        "LifecycleActionSequenceInput",
        "LifecycleActionStepInput",
        "LifecycleActionStepParametersInput",
        "LifecycleActionSubject",
        "LifecycleRiskClass",
    ] {
        assert!(
            !public_type_names.contains(&name),
            "type {name} should be gone"
        );
    }
    // The rule builder's per-family contract adds RuleBuilderSchema,
    // RuleBuilderOutput, RuleBuilderOutputRule and the enums
    // RuleBuilderValueKind and RuleBuilderOutputRuleKind: public types
    // 1031->1036, OBJECT 559->562, ENUM 214->216.
    for name in [
        "RuleBuilderSchema",
        "RuleBuilderOutput",
        "RuleBuilderOutputRule",
        "RuleBuilderValueKind",
        "RuleBuilderOutputRuleKind",
    ] {
        assert!(public_type_names.contains(&name), "missing type {name}");
    }
    // Guided tours add UiTourProgressPayload, RecordMyUiToursInput and
    // UiTourOutcomeValue: public types 1036->1039, OBJECT 562->563,
    // INPUT_OBJECT 246->247, ENUM 216->217.
    for name in [
        "UiTourProgressPayload",
        "RecordMyUiToursInput",
        "UiTourOutcomeValue",
    ] {
        assert!(public_type_names.contains(&name), "missing type {name}");
    }
    // Request rules that shape an approval add the RequestActionHead enum and
    // RequestDeclaredActions, RequestShaping, RequestShapedNumber,
    // RequestShapedText and RequestShapedTextList: public types 1039->1045,
    // OBJECT 563->568, ENUM 217->218.
    for name in [
        "RequestActionHead",
        "RequestDeclaredActions",
        "RequestShaping",
        "RequestShapedNumber",
        "RequestShapedText",
        "RequestShapedTextList",
    ] {
        assert!(public_type_names.contains(&name), "missing type {name}");
    }
    // A rule builder field's subject levels arrive as RuleBuilderSubject, and
    // a candidate held for a cross-level conflict names the other side in
    // LifecycleActionsConflict: public types 1045->1047, OBJECT 568->570.
    for name in ["RuleBuilderSubject", "LifecycleActionsConflict"] {
        assert!(public_type_names.contains(&name), "missing type {name}");
    }
    // Request rules have no evaluation mode, so RequestRuleEvaluationModeValue
    // is gone: public types 1047->1046, ENUM 218->217.
    assert!(!public_type_names.contains(&"RequestRuleEvaluationModeValue"));
    // A lifecycle rule's state says what enabling it allows, so
    // LifecycleEffectArming is gone: public types 1046->1045, ENUM 217->216.
    // Background grabs add StartGrabPayload and GrabJobResultPayload, and the
    // StartGrabInput, GrabIndexerSearchAssignmentInput and
    // GrabStandbyReleaseInput inputs: OBJECT 570->572, INPUT_OBJECT 247->250,
    // public types 1045->1050. RELEASE_GRAB joins the existing job key enum.
    // A failed transfer title's outcome adds
    // LocationTransferTitleOutcomePayload: OBJECT 572->573, public types
    // 1050->1051.
    assert!(public_type_names.contains(&"LocationTransferTitleOutcomePayload"));
    // External rule imports add the status, item, fact and counts payloads,
    // the ExternalRuleImportInput input, and the source, phase and item-state
    // enums: OBJECT 573->577, INPUT_OBJECT 250->251, ENUM 216->219, public
    // types 1051->1059. EXTERNAL_RULE_IMPORT joins the existing job key enum.
    for name in [
        "ExternalRuleImportStatusPayload",
        "ExternalRuleImportItemPayload",
        "ExternalRuleImportFactPayload",
        "ExternalRuleImportCountsPayload",
        "ExternalRuleImportInput",
        "ExternalRuleImportSource",
        "ExternalRuleImportPhase",
        "ExternalRuleImportItemState",
    ] {
        assert!(public_type_names.contains(&name), "missing type {name}");
    }
    // Request metadata staging adds StageMediaRequestMetadataInput and
    // StageMediaRequestMetadataPayload: OBJECT 577->578, INPUT_OBJECT
    // 252->253, public types 1060->1062.
    for name in [
        "StageMediaRequestMetadataInput",
        "StageMediaRequestMetadataPayload",
    ] {
        assert!(public_type_names.contains(&name), "missing type {name}");
    }
    // Import placements in title history add ImportFilePlacementPayload,
    // ImportLinkFallbackPayload, ImportPlacementValue and
    // ImportLinkFallbackCauseValue: OBJECT 578->580, ENUM 219->221, public
    // types 1062->1066.
    for name in [
        "ImportFilePlacementPayload",
        "ImportLinkFallbackPayload",
        "ImportPlacementValue",
        "ImportLinkFallbackCauseValue",
    ] {
        assert!(public_type_names.contains(&name), "missing type {name}");
    }
    // A film tracked both as a movie and as a series movie adds
    // SameFilmPairingPayload: OBJECT 580->581, public types 1066->1067.
    assert!(public_type_names.contains(&"SameFilmPairingPayload"));
    // Episode monitoring for a selection adds SetEpisodesMonitoredInput:
    // INPUT_OBJECT 253->254, public types 1067->1068.
    assert!(public_type_names.contains(&"SetEpisodesMonitoredInput"));
    // A shared film file adds six objects (the link, the add candidate, the
    // delete preview's pair, other side and removal, and the other title of a
    // multi-title delete), three inputs (link, unlink, and the other side a
    // delete removes), and two enums (link state and delete choice): OBJECT
    // 581->587, INPUT_OBJECT 254->257, ENUM 221->223, public types
    // 1068->1079.
    for name in [
        "FilmFileLinkPayload",
        "FilmLinkAddCandidatePayload",
        "LinkedFilmPreviewPayload",
        "LinkedFilmOtherPreviewPayload",
        "LinkedFilmOtherTitlePreviewPayload",
        "LinkedFilmRemovalPayload",
        "LinkSameFilmFilesInput",
        "UnlinkSameFilmFilesInput",
        "LinkedFilmOtherInput",
        "FilmFileLinkStateValue",
        "LinkedFilmChoiceValue",
    ] {
        assert!(public_type_names.contains(&name), "missing type {name}");
    }
    // Rule-picked seasons add RequestShapedNumberList: OBJECT +1, public
    // types 1092->1093.
    assert!(public_type_names.contains(&"RequestShapedNumberList"));
    // Library numbering adds LibraryNumberingValue, the switch and its
    // preview (SwitchLibraryNumberingInput, LibraryNumberingSwitchPreviewInput,
    // SwitchLibraryNumberingPayload) and the pending layout choice
    // (ChoosePendingImportLibraryNumberingInput): public types 1093->1098.
    for name in [
        "LibraryNumberingValue",
        "SwitchLibraryNumberingInput",
        "LibraryNumberingSwitchPreviewInput",
        "SwitchLibraryNumberingPayload",
        "ChoosePendingImportLibraryNumberingInput",
    ] {
        assert!(public_type_names.contains(&name), "missing type {name}");
    }
    // Poster overlays add ten payloads (overview, settings,
    // library, template, counts, validation, preview, the two sample-option
    // types, and the rebuild pass) and four inputs (library, settings,
    // template save, preview); Plex collections from lists add their list
    // payload; their posters add the design input and the preview payload:
    // public types 1098->1115, OBJECT 593->605, INPUT_OBJECT 263->268.
    assert!(public_type_names.contains(&"OverlayTemplatePreview"));
    assert!(public_type_names.contains(&"PreviewOverlayTemplateInput"));
    assert!(public_type_names.contains(&"OverlayPass"));
    assert!(public_type_names.contains(&"PlexCollectionList"));
    assert!(public_type_names.contains(&"PlexCollectionPosterInput"));
    assert!(public_type_names.contains(&"PlexCollectionPosterPreview"));
    // Per-connection poster push adds PosterPushTarget: public types
    // 1115->1116, OBJECT 605->606.
    assert!(public_type_names.contains(&"PosterPushTarget"));
    // Poster countdowns add PosterItemBadgeCounts, TitlePosterCountdownPayload
    // and PosterItemKind: public types 1116->1119, OBJECT 606->608, ENUM
    // 230->231. Tracked rule pack tag filters add
    // TrackedRulePackTagFilterInput, and a remembered catalog sort adds
    // UiCatalogSortInput and UiCatalogSortPayload: public types 1119->1122,
    // OBJECT 608->609, INPUT_OBJECT 268->270.
    // Countdowns drawn into Scryer's stored images take
    // TitlePosterCountdownPayload away again.
    for name in [
        "PosterItemBadgeCounts",
        "PosterItemKind",
        "TrackedRulePackTagFilterInput",
        "UiCatalogSortInput",
        "UiCatalogSortPayload",
    ] {
        assert!(public_type_names.contains(&name), "missing type {name}");
    }
    // Catalog conditions add five inputs and nine enums; saved filters add
    // SavedFilterPayload, SavedFilterScopeValue and three inputs: 1122->1141.
    for name in [
        "TitleCatalogRatingConditionInput",
        "TitleCatalogValueFieldValue",
        "SavedFilterPayload",
        "SavedFilterScopeValue",
        "CreateSavedFilterInput",
    ] {
        assert!(public_type_names.contains(&name), "missing type {name}");
    }
    // The quality profile filter lists its choices as
    // TitleCatalogQualityProfileOptionPayload, and Discover conditions add
    // DiscoveryValueConditionInput, DiscoveryTextConditionInput and their two
    // field enums: 1141->1146.
    for name in [
        "TitleCatalogQualityProfileOptionPayload",
        "DiscoveryValueConditionInput",
        "DiscoveryValueFieldValue",
        "DiscoveryTextConditionInput",
        "DiscoveryTextFieldValue",
    ] {
        assert!(public_type_names.contains(&name), "missing type {name}");
    }
    // Filters on Wanted, the calendar and history add WantedItemTypeValue,
    // CalendarEntryKindValue, CalendarFilterInput,
    // CalendarTextConditionInput and TitleHistoryEventTimeInput: 1146->1151.
    for name in [
        "WantedItemTypeValue",
        "CalendarEntryKindValue",
        "CalendarFilterInput",
        "CalendarTextConditionInput",
        "TitleHistoryEventTimeInput",
    ] {
        assert!(public_type_names.contains(&name), "missing type {name}");
    }
    // Discover's age and certification conditions add
    // DiscoveryNumberConditionInput and DiscoveryNumberFieldValue: 1151->1153.
    for name in ["DiscoveryNumberConditionInput", "DiscoveryNumberFieldValue"] {
        assert!(public_type_names.contains(&name), "missing type {name}");
    }
    // A media file's source adds MediaFileSourcePayload and
    // MediaFileSourceKindValue, poster countdowns add PosterCountdownStyle and
    // PosterCountdownStyleOption, transcoding adds 46 types, and toast
    // history's six types arrived without a census update: 1167->1223.
    for name in [
        "MediaFileSourcePayload",
        "MediaFileSourceKindValue",
        "TranscodeProfilePayload",
        "TranscodeSettingsPayload",
        "TranscodeWorkers",
        "TranscodeWorkerProblem",
        "RegisterTranscodeWorkerPayload",
    ] {
        assert!(public_type_names.contains(&name), "missing type {name}");
    }
    // Episode overlays add OverlayDiskEstimate, OverlayDiskUsage
    // and OverlayEpisodeMasters: 1175->1178.
    for name in [
        "OverlayDiskEstimate",
        "OverlayDiskUsage",
        "OverlayEpisodeMasters",
    ] {
        assert!(public_type_names.contains(&name), "missing type {name}");
    }
    // Episode templates add OverlayTemplateShape: 1178->1179.
    assert!(
        public_type_names.contains(&"OverlayTemplateShape"),
        "missing type OverlayTemplateShape"
    );
    // Overlay input limits add OverlayLimits: 1179->1180.
    assert!(
        public_type_names.contains(&"OverlayLimits"),
        "missing type OverlayLimits"
    );
    // Run controls, typed run progress, run history paging and background
    // services add four objects, two inputs and three enums: 1223->1232.
    // Transcode jobs and their executors add 21 objects, two inputs and 15
    // enums (listed with the OBJECT, INPUT_OBJECT and ENUM counts below):
    // 1232->1270. An SSH host's source forward condition replaces the
    // probe's forward check enum: one object in, one enum out, still 1270.
    // Merged with release 0.23.4: its five overlay types (1175->1180) on
    // top of the transcode branch's 1270: 1270 + 5 = 1275. Executor CPU
    // threads add TranscodeExecutorThreads, TranscodeExecutorThreadsInput and
    // TranscodeThreadsModeValue, and a rule's output choice adds
    // RuleBuilderOutputChoice: 1275 + 4 = 1279. Later transcode types made
    // 1283, and the transcode record adds nine objects and nine enums
    // (listed with the OBJECT and ENUM counts below): 1283 + 18 = 1301.
    // A tuning skip with its reason adds TranscodeRecordTuningSkip: 1302.
    // Countdowns drawn into Scryer's stored images remove
    // TitlePosterCountdownPayload: 1301.
    assert!(!public_type_names.contains(&"TitlePosterCountdownPayload"));
    // A transcode job no run shows yet adds WaitingTranscodeJob and
    // WaitingTranscodeJobPage (listed with the OBJECT count below): 1303.
    // A Blu-ray folder's titles in manual import add
    // ManualImportDiscFolderPayload and ManualImportDiscFolderTitlePayload
    // (listed with the OBJECT count below): 1305. Its audio and subtitle
    // tracks add ManualImportDiscAudioTrackPayload,
    // ManualImportDiscSubtitleTrackPayload, ManualImportDiscAudioCodecValue
    // and ManualImportDiscAudioLayoutValue (listed with the OBJECT and ENUM
    // counts below): 1309.
    // Removing a download with its files adds DownloadRemovalOptionsInput and
    // DownloadRemovalOptionsPayload, and running a waiting import now adds
    // RetryTrackedDownloadImportInput: 1312.
    // What a job works on adds JobSubject: 1313.
    // Pictures of the saved overlay templates add OverlayTemplateThumbnail
    // and OverlayTemplateThumbnailsInput: 1315.
    // An ffmpeg a transcode run stopped that has not ended adds
    // TranscodeLingeringFfmpeg: 1316.
    // Transcode profile kinds and Expert arguments remove the ffmpeg video
    // and audio settings objects and inputs (-4) and add TranscodeExpert,
    // TranscodeExpertInput, TranscodeProfileKindValue, TranscodeProfileUsage
    // and TranscodeProfileUser (+5): 1317.
    // The Expert command preview adds TranscodeCommandPreview and
    // TranscodeCommandSegment, and testing Expert arguments adds
    // TranscodeArgumentsTestPayload, TranscodeTestMachineInput and
    // TranscodeTestMachineKind: 1322.
    // An SSH host runs Scryer's worker, so its probe goes:
    // TranscodeSshHostProbe, TranscodeSshHostCondition and
    // TranscodeSshScratchCheckValue (listed with the OBJECT and ENUM counts
    // below): 1319. Scryer's own worker, the machines a profile is offered
    // and the profiles a quality profile uses arrived without a census
    // update: 1322. A profile names no encoder and has no rav1e settings:
    // Rav1ESettings, Rav1eSettingsInput, Rav1ETuneValue and
    // TranscodeEncoderValue go (listed with the counts below): 1318.
    // Starting a default overlay template again adds
    // OverlayShippedTemplate, and the interface style apart from its colours
    // adds UiStyleValue: 1320.
    // Comparing a profile's encode with its source adds
    // TranscodeComparisonPayload, TranscodeComparisonInput and
    // TranscodeComparisonState (listed with the counts below): 1323.
    // Choosing a title's artwork adds TitleArtworkPayload,
    // TitleArtworkOption, SetTitleArtworkInput, ClearTitleArtworkChoiceInput
    // and TitleArtworkKindValue, and the script interpreters the host can
    // run add ScriptInterpreterAvailabilityPayload,
    // ScriptInterpreterAvailability and ScriptInterpreterStatusValue: 1331.
    // Clearing the recycle bin when free space runs low adds
    // RecycleBinFreeSpaceClearingPayload, RecycleBinFreeSpaceClearingInput
    // and RecycleBinFreeSpaceUnitValue: 1334.
    // Subtitle language profiles, the missing-subtitles list, upgrades and
    // the manual subtitle tools add nine payloads, seven inputs and four
    // enums: 1354.
    // Permission groups, API key permissions and single sign-on add fifteen
    // payloads, nine inputs and two enums: 1380.
    // Image subtitle OCR and cleanup add SubtitleOcrGeneratorPayload,
    // ApplySubtitleCleanupInput and SubtitleOcrStateValue: 1383.
    // Making text subtitles from image subtitles adds
    // ImageSubtitleSourcePayload, StartSubtitleGenerationInput,
    // ImageSubtitleCodecValue and ImageSubtitleSourceKindValue: 1387.
    // The Wanted subtitles OCR filter adds SubtitleMissingOcrFilterValue:
    // 1388.
    // Hiding subsystems in the web app adds SubsystemValue: 1389.
    // Sending a single media-file delete to the recycle bin adds
    // MediaFileDisposalValue: 1390.
    // An interactive search's results per added quality profile add
    // InteractiveReleaseSearchProfileResultsPayload: 1391.
    // The media file page and the delete of chosen files add seven objects,
    // two inputs and three enums: 1403.
    // What a file delete does to monitoring adds two enums: 1405.
    // An installed rule pack rule's media types add
    // TrackedRulePackFacetScopeInput: 1406.
    // The title a discovery section is named after adds
    // DiscoverySectionSeedPayload: 1407.
    for name in [
        "LibraryMediaFileConnectionPayload",
        "LibraryMediaFileRowPayload",
        "LibraryMediaFileFilterOptionsPayload",
        "DeleteMediaFilesPreviewPayload",
        "DeleteMediaFilePreviewResultPayload",
        "DeleteMediaFilesPayload",
        "ExcludedMediaFilePayload",
        "DeleteMediaFilesPreviewInput",
        "DeleteMediaFilesInput",
        "MediaFileRoleValue",
        "LibraryMediaFileSortValue",
        "MediaFileDeletionExclusionValue",
        "AfterFileDeleteValue",
        "StopMonitoringDefaultValue",
    ] {
        assert!(public_type_names.contains(&name), "missing type {name}");
    }
    // A discovery item's top reason and rank components add
    // DiscoveryRankComponentPayload, DiscoveryRankComponentKindValue,
    // DiscoveryRankComponentSourceValue and DiscoveryTopReasonValue: 1410.
    // Typed anime settings add AnimeMediaTypeValue and AnimeStatusValue: 1412.
    // Typed job schedules add JobScheduleWindowPayload, JobHostClockPayload,
    // JobScheduleBasisValue and JobWaitReasonValue: 1416.
    // Typed request reasons add RequestReasonKindValue, RequestHoldReasonValue
    // and RequestFallbackValue: 1419.
    // ReleaseDecisionCodeValue: 1420.
    // Discovery dismissals and section seeds, counted from the schema file: 1426.
    // DiscoverySectionKindValue adds one more: 1530.
    // Optical disc import adds OpticalSettings, OpticalDrive,
    // UpdateOpticalSettingsInput, OpticalDriveState and OpticalDiscFormat:
    // 1431. Reading optical imports adds four objects (OpticalImport,
    // OpticalImportConnection, OpticalDiscTitleConnection,
    // OpticalReaderTried) and five enums (OpticalImportState,
    // OpticalReadPhase, OpticalSelectionPhase, OpticalReaderKind,
    // OpticalDiscType): 1440. Key files and worker reading add three objects
    // (OpticalKeyFile, OpticalWorker, OpticalWorkerReader) and two enums
    // (OpticalWorkerReading, OpticalReaderMissing): 1445. The disc menu and
    // previews add eleven objects, six enums and four inputs: 1466. An
    // import's chosen titles add OpticalImportTitle, OpticalImportTitleState
    // and OpticalSelectedTitleInput: 1469. A copying title's progress adds
    // OpticalImportTitleProgress: 1470. A preview file's ticket adds
    // OpticalPreviewTicket: 1471. A disc title made of one play item names
    // its playlist with ManualImportDiscTitlePartPayload: 1472. Episode
    // suggestions add OpticalEpisodeSuggestion,
    // OpticalEpisodeSuggestionConnection and OpticalEpisodeSuggestionStatus:
    // 1475. A transcode record names what its field samples found with
    // TranscodeRecordFields: 1476. The managed transcode worker adds
    // TranscodeManagedWorker: 1477. What a disc read ended with adds
    // OpticalReadCause, OpticalReadCauseKind, OpticalUploadStage,
    // OpticalUploadFaultKind, OpticalDiscRelease and OpticalEjectCode: 1483.
    // Reading chosen titles adds OpticalCopyChoices, OpticalTitleNotOffered,
    // OpticalCopyMode, OpticalTitleScan and OpticalTitleReason: 1488. Why
    // Scryer did not take a file adds OpticalUploadRefusal: 1489. A key file
    // without a record adds OpticalKeyFileState: 1490. Where a MakeMKV
    // registration comes from adds OpticalReaderRegistration: 1491. Whether a
    // disc's reader still reads it adds OpticalReaderPhase: 1492. Whether a
    // disc title can be previewed yet adds OpticalPreviewAvailability and
    // OpticalTitlePreviewAvailability: 1494. What a DVD's navigation warns
    // of adds MediaDvdNavigationWarningValue: 1495. A transcode worker's
    // schedule adds TranscodeWorkerSchedule, TranscodeWorkerScheduleInput and
    // TranscodeWorkerScheduleModeValue: 1498. Suggestions from a menu's text
    // add OpticalEpisodeSuggestionSource and OpticalMenuTextStatus: 1500. Where a
    // menu came from adds OpticalMenuOrigin and OpticalMenuFetch: 1502. Answers given
    // before a disc is read, the check of its start and the counts of its
    // titles add four objects, one input and two enums (listed with the
    // counts below): 1509. A disc read tried again adds OpticalReadAttempts
    // and OpticalReadFailure: 1511. How far a disc import has come adds
    // OpticalImportProgress, OpticalImportStageCount,
    // OpticalImportProgressState and OpticalTitleStage, and
    // OpticalImportTitleCount is gone: 1514. The transcode queue at a glance
    // adds five objects, TranscodeJobStage and TranscodeWaitingFor (listed
    // with the counts below): 1521. Where a read leaves its disc adds
    // OpticalDiscPlace and OpticalUploadReason: 1523. A disc title made of a
    // run of another title's chapters adds OpticalChapterRangePayload,
    // OpticalTitleChapterPayload, OpticalTitlePiecesInput, OpticalPieceOrigin,
    // OpticalChapterCut and OpticalSplitStatus: 1529.
    // A typed reason for a turned-off rule adds RuleDisabledReasonValue: 1531.
    // A title's trailers and where it can be watched add TitleTrailerPayload,
    // TitleTrailerSiteValue, TitleTrailerKindValue, TitleWatchProviderPayload
    // and TitleWatchAccessValue, and a discovery title's collection adds
    // DiscoveryCollectionMembersInput: 1537. How a worker's
    // work on a disc's menu went adds one object and three enums, the edge a
    // Java menu's button is at adds OpticalMenuEdge and what a page's still
    // shows OpticalMenuBackground: 1543. A menu page's frame is no preview of
    // its own, so OpticalBackgroundPreviewInput is gone: 1542. Whose build a
    // worker's ffmpeg is adds TranscodeWorkerFfmpegBuildValue: 1543.
    // How a worker's system failed at a disc adds OpticalIoFaultKind: 1544.
    // How far a menu fetch has come adds OpticalMenuFetchProgress and
    // OpticalMenuFetchPhase: 1546. The disc titles not offered come in pages
    // with OpticalTitleNotOfferedConnection: 1547. The shape a DVD's menu
    // page is shown in adds OpticalMenuPageAspect and OpticalMenuWideFit, and
    // why a button is not settled OpticalMenuDependsOn: 1550. Whether
    // flagged film got film's rate adds TranscodeRecordFilmRate,
    // TranscodeRecordFilmRateKind and TranscodeRecordFilmRateKept: 1553. What
    // the checks found of a disc read's titles adds four objects and six enums
    // (listed with the counts below): 1563.
    // TorrentTracker: 1563->1564. A worker waiting to pair adds
    // TranscodeWorkerPairing and TranscodeWorkerPlatformValue: 1566.
    // TranscodeWorkerLink, its state and its failure: 1569.
    // Network shares add `NetworkShare`, `NetworkShareCheck`,
    // `NetworkShareInput`, `NetworkShareAccountInput` and
    // `RemoveNetworkSharePayload`: 1569->1574.
    for name in [
        "NetworkShare",
        "NetworkShareCheck",
        "NetworkShareInput",
        "NetworkShareAccountInput",
        "RemoveNetworkSharePayload",
    ] {
        assert!(public_type_names.contains(&name), "missing type {name}");
    }
    // The search for file servers adds `LocalNetworkServer`: 1574->1575.
    assert!(public_type_names.contains(&"LocalNetworkServer"));
    // Linking a Weaver download client adds four payload objects (the link,
    // its problem, a started connection and a removed link) and the
    // availability and scope enums: 1575->1581.
    // Pairing a device adds three objects, one input and three enums, and the
    // folder browser StorageLocationKindValue: 1581->1589.
    // ImportSourceFaultValue: 1589->1590.
    // A share's check says how its connection is protected and why: 1590->1592.
    for name in [
        "StorageLocationKindValue",
        "ImportSourceFaultValue",
        "NetworkShareProtectionValue",
        "NetworkShareProtectionCauseValue",
    ] {
        assert!(public_type_names.contains(&name), "missing type {name}");
    }
    // Transcoding on this machine adds TranscodeLocal: 1592->1593.
    // What is done with a disc's titles adds OpticalPlannedWork: 1593->1594.
    // What is picked in an open optical import adds three objects, one input
    // and two enums: 1594->1600.
    // Stills ahead of a disc's read add four objects and two enums, and the
    // kind of the disc in a drive one: 1600->1607.
    // A page of subtitle language profiles adds SubtitleLanguageProfilePagePayload
    // and LibrarySubtitleLanguageProfilePayload: 1607->1609.
    for name in [
        "SubtitleLanguageProfilePagePayload",
        "LibrarySubtitleLanguageProfilePayload",
    ] {
        assert!(public_type_names.contains(&name), "missing type {name}");
    }
    // Why a re-sync left the timing alone adds SubtitleSyncSkipReasonValue:
    // 1609->1610.
    // Why a disc title is unsupported adds MediaUnsupportedTitleCauseValue:
    // 1610->1611.
    // What each delete choice removes adds MediaFilesDeletePreviewPayload:
    // 1611->1612.
    // What a discovery title shows beyond its item adds
    // DiscoveryTitleMediaPayload: 1612->1613.
    assert_eq!(
        public_types.len(),
        1613,
        "public types: {public_type_names:?}"
    );
    // Bad-media reports add MediaIssuePayload and
    // MediaIssueRecyclePreviewPayload: OBJECT 587->589. Manual-import
    // verdicts add ManualImportVerdictPayload and
    // ManualImportCurrentFilePayload (589->591), ManualImportVerdictRequestInput
    // and ManualImportVerdictValue; request rule reports add
    // RequestRuleReportSampleInput: public types 1088->1092.
    for name in [
        "ManualImportVerdictPayload",
        "ManualImportCurrentFilePayload",
        "ManualImportVerdictRequestInput",
        "ManualImportVerdictValue",
        "RequestRuleReportSampleInput",
    ] {
        assert!(public_type_names.contains(&name), "missing type {name}");
    }
    // Rule-picked seasons add RequestShapedNumberList: OBJECT 591->592.
    // The library numbering switch adds SwitchLibraryNumberingPayload:
    // OBJECT 592->593.
    // Saved filters add SavedFilterPayload: OBJECT 609->610, and the quality
    // profile filter adds TitleCatalogQualityProfileOptionPayload: 610->611.
    // More than one quality profile per title adds seven objects, four inputs
    // and two enums: OBJECT 611->618, INPUT_OBJECT 284->288, ENUM 246->248,
    // public types 1153->1166.
    for name in [
        "LibraryQualityProfilePayload",
        "TitleQualityProfilePayload",
        "QualityProfileAssignmentPayload",
        "MoveMediaFileToQualityProfilePayload",
        "LocationMergeQualityProfileBlockPayload",
        "BulkQualityProfileSwitchPayload",
        "BulkQualityProfileSwitchSkipPayload",
        "SetLibraryAddedQualityProfileInput",
        "SetTitleQualityProfileChoiceInput",
        "MoveMediaFileToQualityProfileInput",
        "SetTitlesAddedQualityProfileEnabledInput",
        "QualityProfilePlacementValue",
        "TitleQualityProfileOriginValue",
    ] {
        assert!(public_type_names.contains(&name), "missing type {name}");
    }
    // A media file's source adds one object, poster countdowns one, and
    // transcoding fourteen, and toast history's three arrived without a
    // census update: OBJECT 618->637.
    // Run controls, typed run progress, where a run executes and background
    // service status: OBJECT 637->641.
    // Transcode jobs and their executors: the job, its page, facts, notices
    // and subject; a run's queue position and source read; SSH hosts, a
    // host's probe and storage mappings; a worker's parked job and its
    // reported capabilities (ffmpeg listings, build, library versions,
    // codecs, video encoders, GPUs and hardware probes); and the declared
    // extent of a truncated container: OBJECT 641->662. An SSH host's
    // source forward condition adds TranscodeSshHostCondition: 662->663.
    for name in [
        "TranscodeJob",
        "TranscodeJobPage",
        "TranscodeJobFact",
        "TranscodeJobNotice",
        "TranscodeJobSubject",
        "JobRunQueuePayload",
        "JobRunSourceReadPayload",
        "TranscodeSshHost",
        "TranscodeStorageMapping",
        "TranscodeWorkerParkedJob",
        "TranscodeWorkerCapabilities",
        "TranscodeWorkerFfmpegCapabilities",
        "TranscodeWorkerFfmpegBuild",
        "TranscodeWorkerLibraryVersion",
        "TranscodeWorkerLibVersion",
        "TranscodeWorkerCodec",
        "TranscodeWorkerVideoEncoderDetail",
        "TranscodeWorkerGpuDevice",
        "TranscodeWorkerHardwareProbe",
        "MediaDeclaredExtentPayload",
    ] {
        assert!(public_type_names.contains(&name), "missing type {name}");
    }
    // Episode overlays add three objects: 622->625 on release 0.23.4, and
    // overlay input limits add one: 625->626. Merged: 663 + 4 = 667.
    // TranscodeExecutorThreads and RuleBuilderOutputChoice: 667 + 2 = 669.
    // The transcode record, its profile, quality, rate, choices, content
    // type, tuning change, encoder input and tool: 672->681 (later
    // transcode objects made 672). The tuning skip with its reason: 682.
    for name in [
        "TranscodeRecord",
        "TranscodeRecordProfile",
        "TranscodeRecordQuality",
        "TranscodeRecordRate",
        "TranscodeRecordChoices",
        "TranscodeRecordContent",
        "TranscodeRecordTuningChange",
        "TranscodeRecordTuningSkip",
        "TranscodeRecordInput",
        "TranscodeRecordTool",
    ] {
        assert!(public_type_names.contains(&name), "missing type {name}");
    }
    assert!(query_field_names.contains(&"transcodeJobRecord"));
    assert!(query_field_names.contains(&"mediaFileTranscodeRecord"));
    // TitlePosterCountdownPayload goes: 682->681.
    // A transcode job no run shows yet and its page add WaitingTranscodeJob
    // and WaitingTranscodeJobPage: 681->683.
    assert!(public_type_names.contains(&"WaitingTranscodeJob"));
    assert!(public_type_names.contains(&"WaitingTranscodeJobPage"));
    // A Blu-ray folder's titles in manual import: 683->685.
    assert!(public_type_names.contains(&"ManualImportDiscFolderPayload"));
    assert!(public_type_names.contains(&"ManualImportDiscFolderTitlePayload"));
    // Their audio and subtitle tracks: 685->687.
    assert!(public_type_names.contains(&"ManualImportDiscAudioTrackPayload"));
    assert!(public_type_names.contains(&"ManualImportDiscSubtitleTrackPayload"));
    // The removal dialog's options add DownloadRemovalOptionsPayload: 687->688.
    assert!(public_type_names.contains(&"DownloadRemovalOptionsPayload"));
    // What a job works on adds JobSubject: 688->689.
    assert!(public_type_names.contains(&"JobSubject"));
    // Saved overlay template pictures add OverlayTemplateThumbnail: 689->690.
    assert!(public_type_names.contains(&"OverlayTemplateThumbnail"));
    // An ffmpeg a transcode run stopped that has not ended added
    // TranscodeLingeringFfmpeg: 690->691. It went with the runs Scryer drove
    // in its own process: 691->690.
    // TranscodeExpert, TranscodeProfileUsage and TranscodeProfileUser in, the
    // ffmpeg video and audio settings out: 691->692.
    for name in [
        "TranscodeExpert",
        "TranscodeProfileUsage",
        "TranscodeProfileUser",
    ] {
        assert!(public_type_names.contains(&name), "missing type {name}");
    }
    // The command preview's TranscodeCommandPreview and
    // TranscodeCommandSegment, and TranscodeArgumentsTestPayload: 692->695.
    for name in [
        "TranscodeCommandPreview",
        "TranscodeCommandSegment",
        "TranscodeArgumentsTestPayload",
    ] {
        assert!(public_type_names.contains(&name), "missing type {name}");
    }
    // An SSH host runs Scryer's worker, which reports like any worker:
    // TranscodeSshHostProbe and TranscodeSshHostCondition go, 695->693.
    // Less TranscodeLingeringFfmpeg above: 692. Scryer's own worker
    // (TranscodeLocalWorker) and the machines a profile is offered
    // (TranscodeVideoChoices, TranscodeVideoFormatChoice and
    // TranscodeEncodingMachine) arrived without a census update: 696.
    for name in [
        "TranscodeLocalWorker",
        "TranscodeVideoChoices",
        "TranscodeVideoFormatChoice",
        "TranscodeEncodingMachine",
    ] {
        assert!(public_type_names.contains(&name), "missing type {name}");
    }
    // Rav1ESettings goes with the encoder in the Scryer process: 695.
    // Starting a default overlay template again adds OverlayShippedTemplate:
    // 696.
    assert!(public_type_names.contains(&"OverlayShippedTemplate"));
    // TranscodeComparisonPayload: 696->697.
    assert!(public_type_names.contains(&"TranscodeComparisonPayload"));
    // The artwork choice and the script interpreters add two objects each:
    // 697->701.
    // RecycleBinFreeSpaceClearingPayload: 701->702.
    // Permission groups, API key permissions and single sign-on: 711->726.
    // ImageSubtitleSourcePayload: 726->727.
    assert!(public_type_names.contains(&"ImageSubtitleSourcePayload"));
    // SubtitleOcrGeneratorPayload: 727->728.
    assert!(public_type_names.contains(&"SubtitleOcrGeneratorPayload"));
    // InteractiveReleaseSearchProfileResultsPayload: 728->729.
    assert!(public_type_names.contains(&"InteractiveReleaseSearchProfileResultsPayload"));
    // The media file page and the chosen files delete: 729->736.
    // DiscoveryRankComponentPayload: 736->737.
    assert!(public_type_names.contains(&"DiscoveryRankComponentPayload"));
    // The title a discovery section is named after: 736->737.
    // JobScheduleWindowPayload and JobHostClockPayload: 737->739.
    assert!(public_type_names.contains(&"JobScheduleWindowPayload"));
    assert!(public_type_names.contains(&"JobHostClockPayload"));
    // Discovery dismissals and section seeds, counted from the schema file:
    // 739->744.
    // OpticalSettings and OpticalDrive: 744->746.
    // The optical import objects: 746->750.
    assert!(public_type_names.contains(&"OpticalImport"));
    // OpticalKeyFile, OpticalWorker and OpticalWorkerReader: 750->753.
    assert!(public_type_names.contains(&"OpticalWorkerReader"));
    // The disc menu (OpticalDiscMenu, OpticalMenuPage, OpticalMenuButton,
    // OpticalMenuButtonRef, OpticalMenuTitleButtons, OpticalMenuPicture,
    // OpticalMenuRect, OpticalMenuTarget, OpticalMenuResolvedTarget) and
    // previews (OpticalPreview, OpticalPreviewFile): 753->764.
    assert!(public_type_names.contains(&"OpticalDiscMenu"));
    // OpticalImportTitle: 764->765.
    assert!(public_type_names.contains(&"OpticalImportTitle"));
    // OpticalImportTitleProgress: 765->766.
    assert!(public_type_names.contains(&"OpticalImportTitleProgress"));
    // OpticalPreviewTicket: 766->767.
    assert!(public_type_names.contains(&"OpticalPreviewTicket"));
    // ManualImportDiscTitlePartPayload: 767->768.
    assert!(public_type_names.contains(&"ManualImportDiscTitlePartPayload"));
    // OpticalEpisodeSuggestion and OpticalEpisodeSuggestionConnection:
    // 768->770.
    assert!(public_type_names.contains(&"OpticalEpisodeSuggestionConnection"));
    // TranscodeManagedWorker: 770->771.
    assert!(public_type_names.contains(&"TranscodeManagedWorker"));
    // OpticalReadCause, OpticalCopyChoices and OpticalTitleNotOffered:
    // 771->774.
    assert!(public_type_names.contains(&"OpticalReadCause"));
    // OpticalTitlePreviewAvailability: 774->775.
    // TranscodeWorkerSchedule: 775->776.
    assert!(public_type_names.contains(&"TranscodeWorkerSchedule"));
    // OpticalImportAnswers, OpticalStartWarning and OpticalStartCheck:
    // 776->779.
    // OpticalReadAttempts: 779->780.
    assert!(public_type_names.contains(&"OpticalReadAttempts"));
    // OpticalImportProgress and OpticalImportStageCount: 780->782.
    assert!(public_type_names.contains(&"OpticalImportProgress"));
    // TranscodeSummary, TranscodeJobCounts, TranscodeWaitingCount,
    // RunningTranscodeJob and TranscodeWorkerCounts: 782->787.
    assert!(public_type_names.contains(&"TranscodeSummary"));
    // OpticalChapterRangePayload and OpticalTitleChapterPayload: 787->789.
    assert!(public_type_names.contains(&"OpticalChapterRangePayload"));
    assert!(public_type_names.contains(&"OpticalTitleChapterPayload"));
    // TitleTrailerPayload and TitleWatchProviderPayload: 789->791.
    assert!(public_type_names.contains(&"TitleTrailerPayload"));
    assert!(public_type_names.contains(&"TitleWatchProviderPayload"));
    // OpticalMenuPagesOutcome: 791->792.
    assert!(public_type_names.contains(&"OpticalMenuPagesOutcome"));
    // OpticalMenuFetchProgress: 792->793.
    assert!(public_type_names.contains(&"OpticalMenuFetchProgress"));
    // OpticalTitleNotOfferedConnection: 793->794.
    assert!(public_type_names.contains(&"OpticalTitleNotOfferedConnection"));
    // TranscodeRecordFilmRate: 794->795.
    assert!(public_type_names.contains(&"TranscodeRecordFilmRate"));
    // OpticalTitleEvidence, OpticalReadCheckRan, OpticalTitleFault and
    // OpticalDescrambleCounts: 795->799.
    for name in [
        "OpticalTitleEvidence",
        "OpticalReadCheckRan",
        "OpticalTitleFault",
        "OpticalDescrambleCounts",
    ] {
        assert!(public_type_names.contains(&name), "missing {name}");
    }
    // TranscodeWorkerPairing: 799->800. TranscodeWorkerLink: 800->801.
    assert!(public_type_names.contains(&"TranscodeWorkerPairing"));
    // Network shares add three: 801->804.
    // LocalNetworkServer: 804->805.
    // The Weaver link payloads: 805->809.
    // TranscodeLocal: 812->813.
    assert!(public_type_names.contains(&"TranscodeLocal"));
    // OpticalImportDraft, OpticalDraftTitle, OpticalDraftTitlePieces:
    // 813->816.
    assert!(public_type_names.contains(&"OpticalImportDraft"));
    // OpticalEarlyPreviews, OpticalTitleEarlyPreviews, OpticalEarlyStill and
    // OpticalEarlyStillMissing: 816->820.
    assert!(public_type_names.contains(&"OpticalEarlyPreviews"));
    // SubtitleLanguageProfilePagePayload and
    // LibrarySubtitleLanguageProfilePayload: 820->822.
    // MediaFilesDeletePreviewPayload: 822->823.
    assert!(public_type_names.contains(&"MediaFilesDeletePreviewPayload"));
    // DiscoveryTitleMediaPayload: 823->824.
    assert!(public_type_names.contains(&"DiscoveryTitleMediaPayload"));
    assert_eq!(kind_count("OBJECT"), 824);
    // Library roots are no longer sent by path: UpdateLibraryPathsInput and
    // RootFolderInput are gone (-2). EpisodeSubtitleSearchInput arrived
    // without a census update (+1).
    // TrackedDownloadImportTrackingInput is the dismissal command's new input.
    assert!(public_type_names.contains(&"SetLibraryFullHashBackfillInput"));
    // Library numbering adds its switch, preview and pending-choice inputs:
    // INPUT_OBJECT 260->263, and poster overlays add five: 263->268.
    // Catalog conditions add five condition inputs, and saved filters add
    // their create, update and set-default inputs: 270->278. Discover adds its
    // value and text condition inputs: 278->280. Calendar and history
    // filters add three: 280->283. Discover's number conditions add one:
    // 283->284.
    // Transcoding adds eight inputs, and toast history's two arrived without
    // a census update: 288->298.
    // Run history filtering and paging: INPUT_OBJECT 298->300.
    // SSH host settings and storage mappings: INPUT_OBJECT 300->302.
    for name in [
        "TranscodeSshHostSettingsInput",
        "TranscodeStorageMappingInput",
    ] {
        assert!(public_type_names.contains(&name), "missing type {name}");
    }
    // TranscodeExecutorThreadsInput: 302->303.
    assert!(public_type_names.contains(&"TranscodeExecutorThreadsInput"));
    // DownloadRemovalOptionsInput and RetryTrackedDownloadImportInput:
    // 303->305.
    assert!(public_type_names.contains(&"DownloadRemovalOptionsInput"));
    assert!(public_type_names.contains(&"RetryTrackedDownloadImportInput"));
    // Saved overlay template pictures add OverlayTemplateThumbnailsInput:
    // 305->306.
    assert!(public_type_names.contains(&"OverlayTemplateThumbnailsInput"));
    // TranscodeExpertInput in, the ffmpeg video and audio settings inputs
    // out: 306->305.
    assert!(public_type_names.contains(&"TranscodeExpertInput"));
    // TranscodeTestMachineInput: 305->306.
    assert!(public_type_names.contains(&"TranscodeTestMachineInput"));
    // Rav1eSettingsInput goes with the encoder in the Scryer process: 305.
    // TranscodeComparisonInput: 305->306.
    assert!(public_type_names.contains(&"TranscodeComparisonInput"));
    // SetTitleArtworkInput and ClearTitleArtworkChoiceInput: 306->308.
    // RecycleBinFreeSpaceClearingInput: 308->309.
    // Permission groups, API key permissions and single sign-on: 316->325.
    // StartSubtitleGenerationInput: 325->326.
    assert!(public_type_names.contains(&"StartSubtitleGenerationInput"));
    // ApplySubtitleCleanupInput: 326->327.
    assert!(public_type_names.contains(&"ApplySubtitleCleanupInput"));
    // The chosen files delete and its preview: 327->329.
    // TrackedRulePackFacetScopeInput: 329->330.
    assert!(public_type_names.contains(&"TrackedRulePackFacetScopeInput"));
    // One discovery input, counted from the schema file: 330->331.
    // UpdateOpticalSettingsInput: 331->332. Asking for a disc preview adds
    // OpticalPreviewRequestInput, OpticalBackgroundPreviewInput,
    // OpticalTitlePreviewInput and OpticalClipPreviewInput: 332->336.
    // OpticalSelectedTitleInput: 336->337.
    // TranscodeWorkerScheduleInput: 337->338.
    assert!(public_type_names.contains(&"TranscodeWorkerScheduleInput"));
    // OpticalImportAnswersInput: 338->339.
    // OpticalTitlePiecesInput: 339->340.
    assert!(public_type_names.contains(&"OpticalTitlePiecesInput"));
    // DiscoveryCollectionMembersInput: 340->341.
    assert!(public_type_names.contains(&"DiscoveryCollectionMembersInput"));
    // OpticalBackgroundPreviewInput is gone: 341->340.
    assert!(!public_type_names.contains(&"OpticalBackgroundPreviewInput"));
    // NetworkShareInput and NetworkShareAccountInput: 340->342.
    // OpticalDraftTitleInput: 343->344.
    assert!(public_type_names.contains(&"OpticalDraftTitleInput"));
    assert_eq!(kind_count("INPUT_OBJECT"), 344);
    // The search walk intensity setting adds AcquisitionWalkIntensityValue:
    // ENUM 208->209.
    // Bad-media reports add three report enums and the two report rule
    // outcome enums, and manual-import verdicts add ManualImportVerdictValue:
    // ENUM 223->229.
    // Library numbering adds LibraryNumberingValue: ENUM 229->230.
    // Catalog conditions add nine field, operator and match enums, and saved
    // filters add SavedFilterScopeValue: ENUM 231->241. Discover adds its value
    // and text field enums: 241->243. Wanted item types and calendar entry
    // kinds: 243->245. Discover's number field enum: 245->246.
    // The storage capacity caveat adds StorageCapacityCaveatValue: ENUM
    // 248->249, public types 1166->1167.
    // A media file's source kind, the poster countdown style and transcoding's
    // 24 enums, and ToastTone arrived without a census update: ENUM 249->276.
    // Run progress units and background service keys and states: ENUM
    // 276->279.
    // Transcode jobs and their executors add the job state, the executor and
    // executor kind, a run's source read mode, an SSH host's forward and
    // scratch checks, a worker's media kinds, hardware families, video
    // encoders, ffmpeg licence and listings, GPU vendors and probe kinds and
    // failures, and the structure behind a declared extent: ENUM 279->294.
    // The probe's forward check gives way to the host's source forward:
    // TranscodeSshForwardCheckValue goes, 294->293.
    for name in [
        "TranscodeJobState",
        "TranscodeExecutor",
        "TranscodeExecutorKindValue",
        "JobRunSourceModeValue",
        "TranscodeWorkerMediaKind",
        "TranscodeWorkerHardwareFamily",
        "TranscodeWorkerVideoEncoder",
        "TranscodeWorkerFfmpegLicence",
        "TranscodeWorkerFfmpegListing",
        "TranscodeWorkerGpuVendor",
        "TranscodeWorkerProbeKind",
        "TranscodeWorkerProbeFailure",
        "MediaExtentStructureValue",
    ] {
        assert!(public_type_names.contains(&name), "missing type {name}");
    }
    // OverlayTemplateShape: 251->252 on release 0.23.4. Merged: 293 + 1 =
    // 294. TranscodeThreadsModeValue: 294->295.
    assert!(public_type_names.contains(&"TranscodeThreadsModeValue"));
    // The transcode record's quality kind, rate kind, preset source, HDR
    // outcome, bit depth, content type, arguments origin, executor and
    // ffmpeg distribution: 296->305 (a later transcode enum made 296).
    for name in [
        "TranscodeRecordQualityKind",
        "TranscodeRecordRateKind",
        "TranscodeRecordPresetSource",
        "TranscodeRecordHdr",
        "TranscodeRecordBitDepth",
        "TranscodeRecordContentType",
        "TranscodeRecordArgumentsOrigin",
        "TranscodeRecordExecutor",
        "TranscodeRecordFfmpegDistribution",
    ] {
        assert!(public_type_names.contains(&name), "missing type {name}");
    }
    // A Blu-ray folder title's audio codec and layout: 305->307.
    assert!(public_type_names.contains(&"ManualImportDiscAudioCodecValue"));
    assert!(public_type_names.contains(&"ManualImportDiscAudioLayoutValue"));
    // A transcode profile's kind: 307->308.
    assert!(public_type_names.contains(&"TranscodeProfileKindValue"));
    // TranscodeTestMachineKind: 308->309.
    assert!(public_type_names.contains(&"TranscodeTestMachineKind"));
    // The SSH host probe's scratch check goes with the probe: 309->308.
    // Rav1ETuneValue and TranscodeEncoderValue go with the encoder in the
    // Scryer process: 306.
    // The interface style apart from its colours: 307.
    assert!(public_type_names.contains(&"UiStyleValue"));
    // TranscodeComparisonState: 307->308.
    assert!(public_type_names.contains(&"TranscodeComparisonState"));
    // TitleArtworkKindValue and ScriptInterpreterStatusValue: 308->310.
    // RecycleBinFreeSpaceUnitValue: 310->311.
    // Permission groups and single sign-on: 315->317.
    // ImageSubtitleCodecValue and ImageSubtitleSourceKindValue: 317->319.
    assert!(public_type_names.contains(&"ImageSubtitleCodecValue"));
    assert!(public_type_names.contains(&"ImageSubtitleSourceKindValue"));
    // SubtitleOcrStateValue: 319->320.
    assert!(public_type_names.contains(&"SubtitleOcrStateValue"));
    // SubtitleMissingOcrFilterValue: 320->321.
    assert!(public_type_names.contains(&"SubtitleMissingOcrFilterValue"));
    // SubsystemValue: 321->322.
    assert!(public_type_names.contains(&"SubsystemValue"));
    // MediaFileDisposalValue: 322->323.
    // The media file page's role and sort, and why a file is left out of a
    // delete: 323->326.
    // What a file delete does to monitoring: 326->328.
    // DiscoveryRankComponentKindValue, DiscoveryRankComponentSourceValue and
    // DiscoveryTopReasonValue: 328->331.
    assert!(public_type_names.contains(&"DiscoveryTopReasonValue"));
    // AnimeMediaTypeValue and AnimeStatusValue: 331->333.
    assert!(public_type_names.contains(&"AnimeStatusValue"));
    // JobScheduleBasisValue and JobWaitReasonValue: 333->335.
    assert!(public_type_names.contains(&"JobScheduleBasisValue"));
    assert!(public_type_names.contains(&"JobWaitReasonValue"));
    // The request reason kind, hold reason and fallback: 335->338.
    assert!(public_type_names.contains(&"RequestReasonKindValue"));
    assert!(public_type_names.contains(&"RequestHoldReasonValue"));
    assert!(public_type_names.contains(&"RequestFallbackValue"));
    // ReleaseDecisionCodeValue: 338->339.
    assert!(public_type_names.contains(&"ReleaseDecisionCodeValue"));
    // OpticalDriveState and OpticalDiscFormat: 339->341.
    // The optical import enums: 341->346.
    // OpticalWorkerReading and OpticalReaderMissing: 346->348.
    // OpticalMenuStatus, OpticalMenuButtonState, OpticalMenuTargetKind,
    // OpticalMenuResolvedKind, OpticalPreviewKind and OpticalPreviewState:
    // 348->354. OpticalImportTitleState: 354->355.
    // OpticalEpisodeSuggestionStatus: 355->356. TranscodeRecordFields:
    // 356->357. OpticalDiscRelease, OpticalEjectCode, OpticalReadCauseKind,
    // OpticalUploadStage and OpticalUploadFaultKind: 357->362.
    // OpticalCopyMode, OpticalTitleScan and OpticalTitleReason: 362->365.
    // OpticalUploadRefusal and OpticalKeyFileState: 365->367.
    // OpticalReaderRegistration: 367->368. OpticalReaderPhase: 368->369.
    // OpticalPreviewAvailability: 369->370.
    // MediaDvdNavigationWarningValue: 370->371.
    // TranscodeWorkerScheduleModeValue: 371->372.
    // OpticalEpisodeSuggestionSource and OpticalMenuTextStatus: 372->374.
    // OpticalMenuOrigin and OpticalMenuFetch: 374->376.
    assert!(public_type_names.contains(&"OpticalMenuTextStatus"));
    assert!(public_type_names.contains(&"MediaDvdNavigationWarningValue"));
    assert!(public_type_names.contains(&"TranscodeWorkerScheduleModeValue"));
    // OpticalExistingFiles and OpticalStartWarningKind: 376->378.
    // OpticalReadFailure: 378->379.
    assert!(public_type_names.contains(&"OpticalReadFailure"));
    // OpticalImportProgressState and OpticalTitleStage: 379->381.
    assert!(public_type_names.contains(&"OpticalTitleStage"));
    // TranscodeJobStage and TranscodeWaitingFor: 381->383.
    assert!(public_type_names.contains(&"TranscodeJobStage"));
    assert!(public_type_names.contains(&"TranscodeWaitingFor"));
    // OpticalDiscPlace and OpticalUploadReason: 383->385.
    assert!(public_type_names.contains(&"OpticalUploadReason"));
    // OpticalPieceOrigin, OpticalChapterCut and OpticalSplitStatus: 385->388.
    assert!(public_type_names.contains(&"OpticalPieceOrigin"));
    assert!(public_type_names.contains(&"OpticalChapterCut"));
    assert!(public_type_names.contains(&"OpticalSplitStatus"));
    // DiscoverySectionKindValue: 388->389.
    assert!(public_type_names.contains(&"DiscoverySectionKindValue"));
    // A typed reason for a turned-off rule adds RuleDisabledReasonValue:
    // 389->390.
    assert!(public_type_names.contains(&"RuleDisabledReasonValue"));
    // TitleTrailerSiteValue, TitleTrailerKindValue and TitleWatchAccessValue:
    // 390->393.
    // OpticalMenuPagesState, OpticalMenuPagesStop, OpticalMenuPagesFault,
    // OpticalMenuEdge and OpticalMenuBackground: 393->398.
    assert!(public_type_names.contains(&"OpticalMenuPagesFault"));
    assert!(public_type_names.contains(&"OpticalMenuBackground"));
    // TranscodeWorkerFfmpegBuildValue: 398->399.
    assert!(public_type_names.contains(&"TranscodeWorkerFfmpegBuildValue"));
    // How a worker's system failed at a disc, OpticalIoFaultKind: 399->400.
    assert!(public_type_names.contains(&"OpticalIoFaultKind"));
    // What a menu fetch is at, OpticalMenuFetchPhase: 400->401.
    assert!(public_type_names.contains(&"OpticalMenuFetchPhase"));
    // OpticalMenuPageAspect, OpticalMenuWideFit and OpticalMenuDependsOn:
    // 401->404.
    assert!(public_type_names.contains(&"OpticalMenuPageAspect"));
    assert!(public_type_names.contains(&"OpticalMenuDependsOn"));
    // TranscodeRecordFilmRateKind and TranscodeRecordFilmRateKept: 404->406.
    assert!(public_type_names.contains(&"TranscodeRecordFilmRateKind"));
    assert!(public_type_names.contains(&"TranscodeRecordFilmRateKept"));
    // OpticalReadCheck, OpticalReadCheckOutcome, OpticalReadUndecided,
    // OpticalReread, OpticalSectorFault and OpticalTitleVerdict: 406->412.
    for name in [
        "OpticalReadCheck",
        "OpticalReadCheckOutcome",
        "OpticalReadUndecided",
        "OpticalReread",
        "OpticalSectorFault",
        "OpticalTitleVerdict",
    ] {
        assert!(public_type_names.contains(&name), "missing {name}");
    }
    // TorrentTracker: 412->413.
    assert!(public_type_names.contains(&"TorrentTracker"));
    // TranscodeWorkerPlatformValue: 413->414.
    // TranscodeWorkerLinkState and TranscodeWorkerLinkFailure: 414->416.
    assert!(public_type_names.contains(&"TranscodeWorkerPlatformValue"));
    // The Weaver link availability and scope: 416->418.
    // OpticalPlannedWork: 425->426.
    assert!(public_type_names.contains(&"OpticalPlannedWork"));
    // OpticalDraftTitleState and OpticalDraftOrigin: 426->428.
    assert!(public_type_names.contains(&"OpticalDraftOrigin"));
    // OpticalEarlyPreviewsState, OpticalEarlyPreviewCause and
    // OpticalDiscKind: 428->431.
    assert!(public_type_names.contains(&"OpticalDiscKind"));
    // SubtitleSyncSkipReasonValue: 431->432.
    assert!(public_type_names.contains(&"SubtitleSyncSkipReasonValue"));
    // MediaUnsupportedTitleCauseValue: 432->433.
    assert!(public_type_names.contains(&"MediaUnsupportedTitleCauseValue"));
    assert_eq!(kind_count("ENUM"), 433);
    assert_eq!(kind_count("SCALAR"), 10);
    assert_eq!(kind_count("UNION"), 2);
    assert!(mutation_field_names.contains(&"mediaFileDiscEpisodeTargets"));
    assert!(mutation_field_names.contains(&"diagnoseMediaFile"));
    assert!(mutation_field_names.contains(&"selectMediaFileDiscTitle"));
    assert!(mutation_field_names.contains(&"mapMediaFileDiscEpisodes"));
    assert!(query_field_names.contains(&"backupSettings"));
    assert!(query_field_names.contains(&"proxyConfigs"));
    assert!(query_field_names.contains(&"indexerDownloadClientMappingCatalog"));
    assert!(query_field_names.contains(&"externalImportSetupSecretDraft"));
    assert!(query_field_names.contains(&"externalImportSetupSecretDraftStatus"));
    assert!(query_field_names.contains(&"indexerErrors"));
    assert!(query_field_names.contains(&"indexerError"));
    assert!(query_field_names.contains(&"canCreateMyApiKeys"));
    assert!(query_field_names.contains(&"applicationUpgradeStatus"));
    assert!(query_field_names.contains(&"activeImportStreams"));
    assert!(query_field_names.contains(&"changeTitleFolderPreview"));
    assert!(mutation_field_names.contains(&"applyTitleFolderChange"));
    assert!(public_type_names.contains(&"ChangeTitleFolderPreviewPayload"));
    assert!(public_type_names.contains(&"ChangeTitleFolderPayload"));
    assert!(public_type_names.contains(&"DisplacedTitleRepairPayload"));
    assert!(query_field_names.contains(&"ruleSet"));
    assert!(query_field_names.contains(&"trackedRulePacks"));
    assert!(public_type_names.contains(&"LifecycleActionSequence"));
    assert!(mutation_field_names.contains(&"testRuleSet"));
    assert!(mutation_field_names.contains(&"installTrackedRulePack"));
    assert!(mutation_field_names.contains(&"previewTrackedRulePackUpdate"));
    assert!(mutation_field_names.contains(&"updateTrackedRulePack"));
    assert!(mutation_field_names.contains(&"setTrackedRulePackSettings"));
    assert!(mutation_field_names.contains(&"copyTrackedRulePackRule"));
    assert!(mutation_field_names.contains(&"uninstallTrackedRulePack"));
    assert!(public_type_names.contains(&"TestRuleSetInput"));
    assert!(public_type_names.contains(&"TrackedRulePackPriorityInput"));
    assert!(query_field_names.contains(&"locationOperationPreview"));
    assert!(query_field_names.contains(&"locationOperation"));
    assert!(query_field_names.contains(&"locationOperationAssets"));
    assert!(public_type_names.contains(&"LocationOperationAssetListingPayload"));
    assert!(public_type_names.contains(&"LocationOperationTitleAssetsPayload"));
    assert!(public_type_names.contains(&"LocationOperationRenamedAssetPayload"));
    assert!(public_type_names.contains(&"LocationOperationDeduplicatedAssetPayload"));
    assert!(mutation_field_names.contains(&"startLocationOperation"));
    assert!(mutation_field_names.contains(&"cancelLocationOperation"));
    assert!(mutation_field_names.contains(&"resumeLocationOperation"));
    assert!(public_type_names.contains(&"LocationOperationPreviewPayload"));
    assert!(public_type_names.contains(&"LocationOperationPayload"));
    assert!(public_type_names.contains(&"LocationTitleCheckpointPayload"));
    assert!(public_type_names.contains(&"StartLocationOperationInput"));
    assert!(public_type_names.contains(&"TitleLocationClassValue"));
    // US3: the requestable mode is its own enum, reachable from both location
    // inputs, and distinct from the reported LocationExecutionModeValue.
    assert!(public_type_names.contains(&"LocationExecutionModeInput"));
    assert!(public_type_names.contains(&"LocationExecutionModeValue"));
    // US4 and US5: FR-020's one settings action is one query with two
    // destinations, and one payload whose variant-only sections say which
    // destination the server planned.
    assert!(query_field_names.contains(&"locationRootScopePreview"));
    assert!(!query_field_names.contains(&"locationRootChangePreview"));
    assert!(!query_field_names.contains(&"locationRootConsolidationPreview"));
    assert!(public_type_names.contains(&"LocationRootScopePreviewPayload"));
    assert!(public_type_names.contains(&"LocationRootScopePreviewInput"));
    assert!(public_type_names.contains(&"LocationRootScopeTargetInput"));
    assert!(public_type_names.contains(&"LocationTitleAccountingPayload"));
    assert!(public_type_names.contains(&"LocationBlockedTitlePayload"));
    assert!(public_type_names.contains(&"LocationRootIdentityRetentionPayload"));
    assert!(public_type_names.contains(&"LocationRootContentInventoryPayload"));
    assert!(public_type_names.contains(&"LocationRootContentBucketPayload"));
    assert!(public_type_names.contains(&"LocationRootContentEntryPayload"));
    assert!(public_type_names.contains(&"LocationRootContentClassValue"));
    assert!(public_type_names.contains(&"LocationSampledPathsPayload"));
    assert!(public_type_names.contains(&"LocationRootRetirementContractPayload"));
    assert!(public_type_names.contains(&"LocationRootRetirementBlockerPayload"));
    assert!(public_type_names.contains(&"LocationConsolidationClassificationPayload"));
    assert!(public_type_names.contains(&"LocationDefaultRootTransferPayload"));
    assert!(mutation_field_names.contains(&"cancelActiveImport"));
    assert!(mutation_field_names.contains(&"startApplicationUpgrade"));
    assert!(mutation_field_names.contains(&"accountSecurityPasswordVerify"));
    assert!(mutation_field_names.contains(&"accountSecurityPasskeyStart"));
    assert!(mutation_field_names.contains(&"accountSecurityPasskeyComplete"));
    assert!(mutation_field_names.contains(&"linkCurrentOAuthJellyfinAccount"));
    assert!(query_field_names.contains(&"episode"));
    assert!(query_field_names.contains(&"titleCatalogFilterOptions"));
    assert!(!query_field_names.contains(&"catalogHasValidRoot"));
    // 0.17.0 dataloader/dual-mode workstream added the id-anchored lookups.
    assert!(query_field_names.contains(&"episodeById"));
    assert!(query_field_names.contains(&"collectionById"));
    assert!(!query_field_names.contains(&"episodeMediaFiles"));
    assert!(query_field_names.contains(&"runtimeInfo"));
    assert!(query_field_names.contains(&"cutoffUnmetTitlesPage"));
    assert!(query_field_names.contains(&"dashboardActivityStats"));
    assert!(query_field_names.contains(&"storageRoots"));
    assert!(public_type_names.contains(&"DashboardActivityStatsPayload"));
    assert!(public_type_names.contains(&"ActivityWindowCountsPayload"));
    assert!(public_type_names.contains(&"StorageRootUsagePayload"));
    assert!(public_type_names.contains(&"MediaServerPlaybackLinkPayload"));
    assert!(public_type_names.contains(&"PendingImportReasonClassValue"));
    assert!(mutation_field_names.contains(&"clearExternalImportSetupSecretDraft"));
    assert!(mutation_field_names.contains(&"createProxyConfig"));
    assert!(mutation_field_names.contains(&"setIndexerDownloadClientMapping"));
    assert!(query_field_names.contains(&"seedingProfiles"));
    assert!(mutation_field_names.contains(&"createSeedingProfile"));
    assert!(mutation_field_names.contains(&"setIndexerSeedingProfile"));
    assert!(public_type_names.contains(&"SeedingProfilePayload"));
    assert!(public_type_names.contains(&"IndexerDownloadClientMappingCatalogPayload"));
    assert!(mutation_field_names.contains(&"deleteProxyConfig"));
    assert!(mutation_field_names.contains(&"saveExternalImportSetupSecretDraft"));
    assert!(mutation_field_names.contains(&"beginManualImportSelection"));
    assert!(mutation_field_names.contains(&"cancelExternalImportArrSourceWarmup"));
    assert!(mutation_field_names.contains(&"setUserLoginEnabled"));
    assert!(mutation_field_names.contains(&"testProxyConfig"));
    assert!(mutation_field_names.contains(&"updateProxyConfig"));
    assert!(mutation_field_names.contains(&"updateBackupSettings"));
    assert!(public_type_names.contains(&"BackupSettingsPayload"));
    assert!(public_type_names.contains(&"CreateProxyConfigInput"));
    assert!(public_type_names.contains(&"DeleteProxyConfigPayload"));
    assert!(public_type_names.contains(&"ProxyConfigPayload"));
    assert!(public_type_names.contains(&"ProxyTestResultPayload"));
    assert!(public_type_names.contains(&"SaveExternalImportSetupSecretDraftInput"));
    assert!(public_type_names.contains(&"UpdateProxyConfigInput"));
    assert!(public_type_names.contains(&"ExternalImportSetupSecretDraftPayload"));
    assert!(public_type_names.contains(&"RuntimeInfoPayload"));
    assert!(public_type_names.contains(&"RuntimePathStyleValue"));
    assert!(public_type_names.contains(&"ApplicationUpgradeStatusPayload"));
    assert!(public_type_names.contains(&"ApplicationInstallationKindValue"));
    assert!(public_type_names.contains(&"ApplicationUpgradeOwnerValue"));
    assert!(public_type_names.contains(&"UpdateBackupSettingsInput"));
    assert!(public_type_names.contains(&"CutoffUnmetTitlesPagePayload"));
    // interactive-search job + convergence surface is present…
    assert!(query_field_names.contains(&"acquisitionSearchJob"));
    assert!(mutation_field_names.contains(&"triggerAcquisitionSearch"));
    assert!(mutation_field_names.contains(&"cancelAcquisitionSearch"));
    assert!(public_type_names.contains(&"AcquisitionSearchJobPayload"));
    assert!(public_type_names.contains(&"AcquisitionSearchJobStateValue"));
    assert!(public_type_names.contains(&"TriggerAcquisitionSearchInput"));
    assert!(public_type_names.contains(&"ConvergenceStateValue"));
    assert!(public_type_names.contains(&"RecencyLaneValue"));
    assert!(public_type_names.contains(&"WantedKindValue"));
    // 0.17.1 hotfix: streaming interactive release-search job surface.
    assert!(query_field_names.contains(&"interactiveReleaseSearch"));
    assert!(mutation_field_names.contains(&"startInteractiveReleaseSearch"));
    assert!(mutation_field_names.contains(&"cancelInteractiveReleaseSearch"));
    assert!(public_type_names.contains(&"InteractiveReleaseSearchPayload"));
    assert!(public_type_names.contains(&"InteractiveReleaseSearchIndexerPayload"));
    assert!(public_type_names.contains(&"CancelInteractiveReleaseSearchPayload"));
    assert!(public_type_names.contains(&"InteractiveReleaseSearchStateValue"));
    assert!(public_type_names.contains(&"InteractiveReleaseSearchIndexerStatusValue"));
    // …and the retired per-item trigger mutations / unpaged cutoff query / phase
    // enum are gone.
    assert!(!query_field_names.contains(&"cutoffUnmetTitles"));
    assert!(!mutation_field_names.contains(&"triggerTitleWantedSearch"));
    assert!(!mutation_field_names.contains(&"triggerSeasonWantedSearch"));
    assert!(!mutation_field_names.contains(&"triggerWantedSearch"));
    assert!(!mutation_field_names.contains(&"resetWantedItem"));
    assert!(!public_type_names.contains(&"WantedSearchPhaseValue"));
    assert!(!public_type_names.contains(&"TriggerTitleWantedSearchInput"));
    assert!(!public_type_names.contains(&"TriggerSeasonWantedSearchInput"));
    assert!(!public_type_names.contains(&"TriggerWantedSearchInput"));
    assert!(!public_type_names.contains(&"ResetWantedItemPayload"));

    // The lifecycle evaluator contract the web is built
    // against; these names are pinned, not incidental.
    assert!(query_field_names.contains(&"lifecycleCandidates"));
    assert!(query_field_names.contains(&"lifecycleEvaluationRuns"));
    assert!(query_field_names.contains(&"lifecycleInstanceGates"));
    assert!(query_field_names.contains(&"lifecycleExclusions"));
    assert!(mutation_field_names.contains(&"setLifecycleRuleState"));
    assert!(!mutation_field_names.contains(&"setMaintenanceRuleMode"));
    assert!(mutation_field_names.contains(&"setLifecycleInstanceGates"));
    assert!(mutation_field_names.contains(&"excludeLifecycleSubject"));
    assert!(mutation_field_names.contains(&"removeLifecycleExclusion"));
    assert!(mutation_field_names.contains(&"runLifecycleEvaluationNow"));
    assert!(public_type_names.contains(&"LifecycleCandidate"));
    assert!(public_type_names.contains(&"LifecycleCandidateState"));
    assert!(public_type_names.contains(&"LifecycleEvaluationRun"));
    assert!(public_type_names.contains(&"LifecycleInstanceGates"));
    assert!(public_type_names.contains(&"LifecycleExclusion"));
    assert!(public_type_names.contains(&"DeleteLifecycleExclusionPayload"));
    assert!(public_type_names.contains(&"LifecycleEvaluationTriggerPayload"));

    // The lifecycle action-executor contract the web binds to.
    assert!(query_field_names.contains(&"lifecycleActionRuns"));
    assert!(!mutation_field_names.contains(&"setMaintenanceRuleArming"));
    assert!(public_type_names.contains(&"LifecycleRuleState"));
    assert!(public_type_names.contains(&"LifecycleRuleArmingConfirmationInput"));
    assert!(!public_type_names.contains(&"LifecycleEvaluationMode"));
    assert!(mutation_field_names.contains(&"runLifecycleActionHandlerNow"));
    assert!(public_type_names.contains(&"LifecycleActionRun"));
    assert!(!public_type_names.contains(&"LifecycleEffectArming"));
    assert!(!public_type_names.contains(&"SetMaintenanceRuleArmingInput"));

    // 0.17.0 API surface trim (root wave): dead root fields and their
    // exclusive snapshot payload types are gone.
    assert!(!query_field_names.contains(&"discoverySyncStatus"));
    // ...except `libraryScanSession`, which the trim removed as unconsumed and
    // which is consumed again: it is the by-id fallback the scan toast uses
    // when a session leaves `activeLibraryScans`.
    assert!(query_field_names.contains(&"libraryScanSession"));
    assert!(!query_field_names.contains(&"mediaServerConnection"));
    assert!(!query_field_names.contains(&"outboundRateLimitSnapshot"));
    assert!(!query_field_names.contains(&"upstreamSchedulerSnapshot"));
    assert!(mutation_field_names.contains(&"queueReplacementRelease"));
    assert!(!public_type_names.contains(&"OutboundRateLimitSnapshotPayload"));
    assert!(!public_type_names.contains(&"OutboundHostRpsSnapshotEntryPayload"));
    assert!(!public_type_names.contains(&"OutboundDestinationCooldownSnapshotEntryPayload"));
    assert!(!public_type_names.contains(&"UpstreamSchedulerSnapshotPayload"));
    assert!(!public_type_names.contains(&"UpstreamSchedulerSnapshotEntryPayload"));

    // 0.17.0 API surface trim (field wave): never-selected reachable types are
    // gone. FinalizeExternalImportPayload.librarySettingApplications was the only anchor
    // for the external-import library-setting projection, so the trio payload types and
    // their exclusive enums drop with the field; DiscoverySyncRunPayload was only reachable
    // through the removed DiscoverySyncStatusPayload.recentRuns field.
    assert!(!public_type_names.contains(&"DiscoverySyncRunPayload"));
    assert!(!public_type_names.contains(&"ExternalImportLibrarySettingApplicationPayload"));
    assert!(!public_type_names.contains(&"ExternalImportLibrarySettingEvidencePayload"));
    assert!(!public_type_names.contains(&"ExternalImportLibrarySettingValuePayload"));
    assert!(!public_type_names.contains(&"ExternalImportLibrarySettingKey"));
    assert!(!public_type_names.contains(&"ExternalImportLibrarySettingConfidence"));
    assert!(!public_type_names.contains(&"ExternalImportLibrarySettingDisposition"));
}

/// US3/FR-076: a client may ask for a managed move, for adoption of files that
/// are already there, or for adoption of files the user moved, and may not ask
/// for the catalog-only fast path. That is a schema-level guarantee, not a
/// resolver check, so it is asserted against the published input enum.
#[tokio::test]
async fn graphql_introspection_location_mode_is_requestable_but_never_catalog_only() {
    let ctx = TestContext::new().await;
    let body = gql(
        &ctx,
        r#"
        {
          modeInput: __type(name: "LocationExecutionModeInput") {
            kind
            enumValues { name }
          }
          modeValue: __type(name: "LocationExecutionModeValue") {
            enumValues { name }
          }
          previewInput: __type(name: "LocationOperationPreviewInput") {
            inputFields { name type { kind name ofType { kind name } } }
          }
          startInput: __type(name: "StartLocationOperationInput") {
            inputFields { name type { kind name ofType { kind name } } }
          }
        }
        "#,
        json!({}),
    )
    .await;
    assert_no_errors(&body);

    assert_eq!(body["data"]["modeInput"]["kind"], "ENUM");
    let requestable = body["data"]["modeInput"]["enumValues"]
        .as_array()
        .expect("LocationExecutionModeInput should expose enumValues")
        .iter()
        .map(|value| value["name"].as_str().expect("enum value name"))
        .collect::<Vec<_>>();
    assert_eq!(
        requestable,
        vec!["MOVE_WITH_SCRYER", "USER_MOVED_FILES"],
        "only the two modes a caller may ask for: {body}"
    );

    // The reported enum keeps the derived value the input enum refuses.
    let reported = body["data"]["modeValue"]["enumValues"]
        .as_array()
        .expect("LocationExecutionModeValue should expose enumValues")
        .iter()
        .map(|value| value["name"].as_str().expect("enum value name"))
        .collect::<Vec<_>>();
    assert!(
        reported.contains(&"CATALOG_ONLY"),
        "the fileless fast path is still reported: {body}"
    );

    // Optional on both inputs: an existing client that never sends the field
    // keeps asking for the managed move it always asked for.
    for input_alias in ["previewInput", "startInput"] {
        let mode = body["data"][input_alias]["inputFields"]
            .as_array()
            .unwrap_or_else(|| panic!("{input_alias} should expose inputFields"))
            .iter()
            .find(|field| field["name"] == "mode")
            .unwrap_or_else(|| panic!("{input_alias}.mode should exist: {body}"));
        assert_eq!(mode["type"]["kind"], "ENUM", "{input_alias}.mode");
        assert_eq!(
            mode["type"]["name"], "LocationExecutionModeInput",
            "{input_alias}.mode"
        );
    }
}

#[tokio::test]
async fn graphql_introspection_external_import_finalize_settings_payload_is_trimmed() {
    // 0.17.0 API surface trim (field wave): the never-selected library-setting
    // projection on FinalizeExternalImportPayload was removed, so the trio payload types
    // and their exclusive enums no longer appear in the schema.
    let ctx = TestContext::new().await;
    let body = gql(
        &ctx,
        r#"
        {
          finalizePayload: __type(name: "FinalizeExternalImportPayload") {
            fields { name }
          }
          applicationPayload: __type(name: "ExternalImportLibrarySettingApplicationPayload") {
            name
          }
          valuePayload: __type(name: "ExternalImportLibrarySettingValuePayload") {
            name
          }
          settingKey: __type(name: "ExternalImportLibrarySettingKey") {
            name
          }
        }
        "#,
        json!({}),
    )
    .await;
    assert_no_errors(&body);

    let finalize_fields: Vec<&str> = body["data"]["finalizePayload"]["fields"]
        .as_array()
        .expect("fields")
        .iter()
        .filter_map(|field| field["name"].as_str())
        .collect();
    assert_eq!(
        finalize_fields,
        vec!["monitorWarmupSessionId", "finalizeSessionId", "progress"]
    );

    assert!(body["data"]["applicationPayload"].is_null());
    assert!(body["data"]["valuePayload"].is_null());
    assert!(body["data"]["settingKey"].is_null());
}

#[tokio::test]
async fn graphql_introspection_plugin_mutations_use_progress_api() {
    let ctx = TestContext::new().await;
    let body = gql(
        &ctx,
        r#"
        {
          queryRoot: __type(name: "QueryRoot") {
            fields {
              name
              args { name type { kind name ofType { kind name } } }
            }
          }
          mutationRoot: __type(name: "MutationRoot") {
            fields {
              name
              args {
                name
                type {
                  kind
                  name
                  ofType {
                    kind
                    name
                    ofType {
                      kind
                      name
                    }
                  }
                }
              }
            }
          }
          installPluginInput: __type(name: "InstallPluginInput") { name }
          uninstallPluginInput: __type(name: "UninstallPluginInput") { name }
          upgradePluginInput: __type(name: "UpgradePluginInput") { name }
        }
        "#,
        json!({}),
    )
    .await;
    assert_no_errors(&body);
    let fields = body["data"]["mutationRoot"]["fields"]
        .as_array()
        .expect("MutationRoot should expose fields");
    let names: Vec<&str> = fields.iter().filter_map(|f| f["name"].as_str()).collect();

    assert!(names.contains(&"refreshPluginCatalog"));
    assert!(names.contains(&"dismissPluginRestoreWarnings"));
    assert!(names.contains(&"beginInstallPlugin"));
    assert!(names.contains(&"beginUpgradePlugin"));
    assert!(names.contains(&"installManualPlugin"));
    assert!(names.contains(&"installUploadedPlugin"));
    assert!(!names.contains(&"refreshPluginRegistry"));
    assert!(!names.contains(&"installPlugin"));
    assert!(!names.contains(&"upgradePlugin"));
    assert!(body["data"]["installPluginInput"].is_null());
    assert!(body["data"]["uninstallPluginInput"].is_null());
    assert!(body["data"]["upgradePluginInput"].is_null());

    let plugin_id_arg = |field_name: &str| {
        fields
            .iter()
            .find(|field| field["name"] == field_name)
            .unwrap_or_else(|| panic!("{field_name} should exist"))["args"]
            .as_array()
            .expect("plugin mutation should expose args")
            .iter()
            .find(|arg| arg["name"] == "pluginId")
            .unwrap_or_else(|| panic!("{field_name}.pluginId should exist"))
            .clone()
    };
    for field_name in [
        "beginInstallPlugin",
        "uninstallPlugin",
        "beginUpgradePlugin",
    ] {
        let arg = plugin_id_arg(field_name);
        assert_eq!(arg["type"]["kind"], "NON_NULL", "{field_name}");
        assert_eq!(arg["type"]["ofType"]["name"], "ID", "{field_name}");
    }
}

#[tokio::test]
async fn graphql_introspection_media_request_actions_use_direct_request_id() {
    let ctx = TestContext::new().await;
    let body = gql(
        &ctx,
        r#"
        {
          queryRoot: __type(name: "QueryRoot") {
            fields {
              name
              args { name type { kind name ofType { kind name } } }
            }
          }
          mutationRoot: __type(name: "MutationRoot") {
            fields {
              name
              args {
                name
                type {
                  kind
                  name
                  ofType {
                    kind
                    name
                    ofType {
                      kind
                      name
                    }
                  }
                }
              }
            }
          }
          mediaRequestActionInput: __type(name: "MediaRequestActionInput") { name }
        }
        "#,
        json!({}),
    )
    .await;
    assert_no_errors(&body);
    assert!(body["data"]["mediaRequestActionInput"].is_null());

    let fields = body["data"]["mutationRoot"]["fields"]
        .as_array()
        .expect("MutationRoot should expose fields");
    let request_id_arg = |field_name: &str| {
        fields
            .iter()
            .find(|field| field["name"] == field_name)
            .unwrap_or_else(|| panic!("{field_name} should exist"))["args"]
            .as_array()
            .expect("media request mutation should expose args")
            .iter()
            .find(|arg| arg["name"] == "requestId")
            .unwrap_or_else(|| panic!("{field_name}.requestId should exist"))
            .clone()
    };
    for field_name in [
        "dismissMediaRequest",
        "reopenMediaRequest",
        "cancelMyMediaRequest",
    ] {
        let arg = request_id_arg(field_name);
        assert_eq!(arg["type"]["kind"], "NON_NULL", "{field_name}");
        assert_eq!(arg["type"]["ofType"]["name"], "ID", "{field_name}");
    }
}

#[tokio::test]
async fn graphql_introspection_media_request_inputs_use_id_fields() {
    let ctx = TestContext::new().await;
    let body = gql(
        &ctx,
        r#"
        {
          submitInput: __type(name: "SubmitMediaRequestInput") {
            inputFields { name type { kind name ofType { kind name } } }
          }
          approveInput: __type(name: "ApproveMediaRequestInput") {
            inputFields { name type { kind name ofType { kind name } } }
          }
          updateInput: __type(name: "UpdateMediaRequestInput") {
            inputFields { name type { kind name ofType { kind name } } }
          }
        }
        "#,
        json!({}),
    )
    .await;
    assert_no_errors(&body);

    let field = |type_alias: &str, name: &str| {
        body["data"][type_alias]["inputFields"]
            .as_array()
            .unwrap_or_else(|| panic!("{type_alias} should expose inputFields"))
            .iter()
            .find(|field| field["name"] == name)
            .unwrap_or_else(|| panic!("{type_alias}.{name} should exist"))
            .clone()
    };
    for (type_alias, name) in [
        ("submitInput", "libraryId"),
        ("approveInput", "requestId"),
        ("approveInput", "qualityProfileId"),
        ("updateInput", "requestId"),
        ("updateInput", "requestedQualityProfileId"),
    ] {
        let field = field(type_alias, name);
        assert_eq!(field["type"]["kind"], "NON_NULL", "{type_alias}.{name}");
        assert_eq!(field["type"]["ofType"]["name"], "ID", "{type_alias}.{name}");
    }
    let requested_quality_profile_id = field("submitInput", "requestedQualityProfileId");
    assert_eq!(
        requested_quality_profile_id["type"]["kind"], "SCALAR",
        "submitInput.requestedQualityProfileId"
    );
    assert_eq!(
        requested_quality_profile_id["type"]["name"], "ID",
        "submitInput.requestedQualityProfileId"
    );
}

#[tokio::test]
async fn graphql_introspection_media_requests_changed_uses_typed_payload() {
    let ctx = TestContext::new().await;
    let body = gql(
        &ctx,
        r#"
        {
          subscriptionRoot: __type(name: "SubscriptionRoot") {
            fields {
              name
              type {
                kind
                name
                ofType {
                  kind
                  name
                }
              }
            }
          }
          payload: __type(name: "MediaRequestChangedPayload") {
            fields {
              name
              type {
                kind
                name
                ofType {
                  kind
                  name
                }
              }
            }
          }
        }
        "#,
        json!({}),
    )
    .await;
    assert_no_errors(&body);

    let subscription_fields = body["data"]["subscriptionRoot"]["fields"]
        .as_array()
        .expect("SubscriptionRoot should expose fields");
    let media_requests_changed = subscription_fields
        .iter()
        .find(|field| field["name"] == "mediaRequestsChanged")
        .expect("mediaRequestsChanged should exist");
    assert_eq!(media_requests_changed["type"]["kind"], "NON_NULL");
    assert_eq!(
        media_requests_changed["type"]["ofType"]["name"],
        "MediaRequestChangedPayload"
    );

    let payload_fields = body["data"]["payload"]["fields"]
        .as_array()
        .expect("MediaRequestChangedPayload should expose fields");
    let field = |name: &str| {
        payload_fields
            .iter()
            .find(|field| field["name"] == name)
            .unwrap_or_else(|| panic!("MediaRequestChangedPayload.{name} should exist"))
    };
    for name in ["eventId", "requestId", "libraryId"] {
        let field = field(name);
        assert_eq!(field["type"]["kind"], "NON_NULL", "{name}");
        assert_eq!(field["type"]["ofType"]["name"], "ID", "{name}");
    }
    // 0.17.0 trim: the denormalized created/requested/approved id+name fields
    // were removed from MediaRequestChangedPayload (never selected by clients).
    let event_type = field("eventType");
    assert_eq!(event_type["type"]["kind"], "NON_NULL");
    assert_eq!(event_type["type"]["ofType"]["name"], "DomainEventTypeValue");
}

#[tokio::test]
async fn graphql_introspection_provider_catalog_changed_uses_family_enum() {
    let ctx = TestContext::new().await;
    let body = gql(
        &ctx,
        r#"
        {
          subscriptionRoot: __type(name: "SubscriptionRoot") {
            fields {
              name
              type {
                kind
                name
                ofType {
                  kind
                  name
                  ofType {
                    kind
                    name
                    ofType {
                      kind
                      name
                    }
                  }
                }
              }
            }
          }
        }
        "#,
        json!({}),
    )
    .await;
    assert_no_errors(&body);

    let subscription_fields = body["data"]["subscriptionRoot"]["fields"]
        .as_array()
        .expect("SubscriptionRoot should expose fields");
    let provider_catalog_changed = subscription_fields
        .iter()
        .find(|field| field["name"] == "providerCatalogChanged")
        .expect("providerCatalogChanged should exist");
    assert_eq!(provider_catalog_changed["type"]["kind"], "NON_NULL");
    assert_eq!(provider_catalog_changed["type"]["ofType"]["kind"], "LIST");
    assert_eq!(
        provider_catalog_changed["type"]["ofType"]["ofType"]["kind"],
        "NON_NULL"
    );
    assert_eq!(
        provider_catalog_changed["type"]["ofType"]["ofType"]["ofType"]["name"],
        "ProviderCatalogFamilyValue"
    );
}

#[tokio::test]
async fn graphql_introspection_plugin_install_progress_uses_plugin_id() {
    let ctx = TestContext::new().await;
    let body = gql(
        &ctx,
        r#"
        {
          subscriptionRoot: __type(name: "SubscriptionRoot") {
            fields {
              name
              args { name type { kind name ofType { kind name } } }
            }
          }
        }
        "#,
        json!({}),
    )
    .await;
    assert_no_errors(&body);

    let subscription_fields = body["data"]["subscriptionRoot"]["fields"]
        .as_array()
        .expect("SubscriptionRoot should expose fields");
    let plugin_install_progress = subscription_fields
        .iter()
        .find(|field| field["name"] == "pluginInstallProgress")
        .expect("pluginInstallProgress should exist");
    let plugin_id = plugin_install_progress["args"]
        .as_array()
        .expect("pluginInstallProgress should expose args")
        .iter()
        .find(|arg| arg["name"] == "pluginId")
        .expect("pluginId should exist");
    assert_eq!(plugin_id["type"]["kind"], "NON_NULL");
    assert_eq!(plugin_id["type"]["ofType"]["name"], "ID");
}

#[tokio::test]
async fn graphql_introspection_delete_previews_use_direct_ids() {
    let ctx = TestContext::new().await;
    let body = gql(
        &ctx,
        r#"
        {
          queryRoot: __type(name: "QueryRoot") {
            fields {
              name
              args {
                name
                type {
                  kind
                  name
                  ofType {
                    kind
                    name
                  }
                }
              }
            }
          }
          deleteTitlePreviewInput: __type(name: "DeleteTitlePreviewInput") { name }
          deleteMediaFilePreviewInput: __type(name: "DeleteMediaFilePreviewInput") { name }
          deleteExternalSubtitlePreviewInput: __type(name: "DeleteExternalSubtitlePreviewInput") { name }
        }
        "#,
        json!({}),
    )
    .await;
    assert_no_errors(&body);
    assert!(body["data"]["deleteTitlePreviewInput"].is_null());
    assert!(body["data"]["deleteMediaFilePreviewInput"].is_null());
    assert!(body["data"]["deleteExternalSubtitlePreviewInput"].is_null());

    let fields = body["data"]["queryRoot"]["fields"]
        .as_array()
        .expect("QueryRoot should expose fields");
    let id_arg = |field_name: &str, arg_name: &str| {
        fields
            .iter()
            .find(|field| field["name"] == field_name)
            .unwrap_or_else(|| panic!("{field_name} should exist"))["args"]
            .as_array()
            .expect("preview query should expose args")
            .iter()
            .find(|arg| arg["name"] == arg_name)
            .unwrap_or_else(|| panic!("{field_name}.{arg_name} should exist"))
            .clone()
    };
    for (field_name, arg_name) in [
        ("deleteTitlePreview", "titleId"),
        ("deleteMediaFilePreview", "fileId"),
        ("deleteExternalSubtitlePreview", "externalSubtitleId"),
    ] {
        let arg = id_arg(field_name, arg_name);
        assert_eq!(arg["type"]["kind"], "NON_NULL", "{field_name}");
        assert_eq!(arg["type"]["ofType"]["name"], "ID", "{field_name}");
    }
}

#[tokio::test]
async fn graphql_introspection_uninstall_plugin_uses_payload_result() {
    let ctx = TestContext::new().await;
    let body = gql(
        &ctx,
        r#"
        {
          mutationRoot: __type(name: "MutationRoot") {
            fields {
              name
	              type {
	                kind
	                name
	                ofType {
	                  kind
	                  name
	                }
	              }
	            }
          }
          uninstallPayload: __type(name: "UninstallPluginPayload") {
            fields { name }
          }
        }
        "#,
        json!({}),
    )
    .await;
    assert_no_errors(&body);

    let mutation_fields = body["data"]["mutationRoot"]["fields"]
        .as_array()
        .expect("MutationRoot should expose fields");
    let uninstall = mutation_fields
        .iter()
        .find(|field| field["name"] == "uninstallPlugin")
        .expect("uninstallPlugin should exist");
    assert_eq!(
        uninstall["type"]["ofType"]["name"],
        "UninstallPluginPayload"
    );

    let payload_fields: Vec<&str> = body["data"]["uninstallPayload"]["fields"]
        .as_array()
        .expect("UninstallPluginPayload should expose fields")
        .iter()
        .filter_map(|field| field["name"].as_str())
        .collect();
    assert_eq!(payload_fields, vec!["pluginId"]);
}

#[tokio::test]
async fn graphql_introspection_query_root_uses_semantic_search_and_browse_fields() {
    let ctx = TestContext::new().await;
    let body = gql(
        &ctx,
        r#"{ __type(name: "QueryRoot") { fields { name } } }"#,
        json!({}),
    )
    .await;
    let fields = body["data"]["__type"]["fields"]
        .as_array()
        .expect("should have fields");
    let names: Vec<&str> = fields.iter().filter_map(|f| f["name"].as_str()).collect();

    assert!(names.contains(&"searchReleases"));
    assert!(!names.contains(&"searchIndexers"));
    assert!(!names.contains(&"searchIndexersEpisode"));
    assert!(!names.contains(&"searchIndexersForTitle"));
    assert!(!names.contains(&"searchIndexersForEpisode"));
    assert!(!names.contains(&"titleCollections"));
    assert!(!names.contains(&"collectionEpisodes"));
    assert!(!names.contains(&"titleMediaFiles"));
    assert!(names.contains(&"wantedItem"));
    assert!(!names.contains(&"pendingRelease"));
    assert!(names.contains(&"titleHistory"));
    assert!(!names.contains(&"titleEvents"));
    assert!(!names.contains(&"episodeHistory"));
    // Reinstated: the by-id scan snapshot read the scan toast falls back to.
    assert!(names.contains(&"libraryScanSession"));
    assert!(!names.contains(&"domainEvents"));
    assert!(names.contains(&"downloadHistory"));
}

#[tokio::test]
async fn graphql_introspection_pending_releases_uses_page_payload() {
    let ctx = TestContext::new().await;
    let body = gql(
        &ctx,
        r#"
        {
          queryRoot: __type(name: "QueryRoot") {
            fields {
              name
              args {
                name
                type {
                  kind
                  name
                  ofType {
                    kind
                    name
                    ofType {
                      kind
                      name
                    }
                  }
                }
              }
              type {
                kind
                name
                ofType {
                  kind
                  name
                }
              }
            }
          }
          page: __type(name: "PendingReleasesPayload") {
            fields {
              name
              type {
                kind
                name
                ofType {
                  kind
                  name
                }
              }
            }
          }
          filter: __type(name: "PendingReleaseFilterInput") {
            inputFields {
              name
              type {
                kind
                name
                ofType {
                  kind
                  name
                  ofType {
                    kind
                    name
                    ofType {
                      kind
                      name
                    }
                  }
                }
              }
            }
          }
        }
        "#,
        json!({}),
    )
    .await;
    assert_no_errors(&body);

    let query_fields = body["data"]["queryRoot"]["fields"]
        .as_array()
        .expect("QueryRoot should expose fields");
    let pending_releases = query_fields
        .iter()
        .find(|field| field["name"] == "pendingReleases")
        .expect("pendingReleases should exist");
    assert_eq!(pending_releases["type"]["kind"], "NON_NULL");
    assert_eq!(
        pending_releases["type"]["ofType"]["name"],
        "PendingReleasesPayload"
    );

    let pending_arg = |name: &str| {
        pending_releases["args"]
            .as_array()
            .expect("pendingReleases should expose args")
            .iter()
            .find(|arg| arg["name"] == name)
            .unwrap_or_else(|| panic!("pendingReleases.{name} arg should exist"))
            .clone()
    };
    let filter_arg = pending_arg("filter");
    assert_eq!(filter_arg["type"]["kind"], "INPUT_OBJECT");
    assert_eq!(filter_arg["type"]["name"], "PendingReleaseFilterInput");
    for arg_name in ["limit", "offset"] {
        let arg = pending_arg(arg_name);
        assert_eq!(arg["type"]["kind"], "NON_NULL", "{arg_name}");
        assert_eq!(arg["type"]["ofType"]["name"], "Int", "{arg_name}");
    }

    let page_fields = body["data"]["page"]["fields"]
        .as_array()
        .expect("PendingReleasesPayload should expose fields");
    let page_field = |name: &str| {
        page_fields
            .iter()
            .find(|field| field["name"] == name)
            .unwrap_or_else(|| panic!("PendingReleasesPayload.{name} should exist"))
    };
    assert_eq!(page_field("items")["type"]["kind"], "NON_NULL");
    assert_eq!(page_field("hasMore")["type"]["ofType"]["name"], "Boolean");
    assert_eq!(page_field("totalCount")["type"]["ofType"]["name"], "Int");

    let filter_fields = body["data"]["filter"]["inputFields"]
        .as_array()
        .expect("PendingReleaseFilterInput should expose fields");
    let filter_field = |name: &str| {
        filter_fields
            .iter()
            .find(|field| field["name"] == name)
            .unwrap_or_else(|| panic!("PendingReleaseFilterInput.{name} should exist"))
    };
    for name in ["titleId", "wantedItemId"] {
        assert_eq!(filter_field(name)["type"]["kind"], "SCALAR", "{name}");
        assert_eq!(filter_field(name)["type"]["name"], "ID", "{name}");
    }
    let statuses = filter_field("statuses");
    assert_eq!(statuses["type"]["kind"], "LIST");
    assert_eq!(statuses["type"]["ofType"]["kind"], "NON_NULL");
    assert_eq!(
        statuses["type"]["ofType"]["ofType"]["name"],
        "PendingReleaseStatusValue"
    );
}

#[tokio::test]
async fn graphql_introspection_search_metadata_uses_media_facet_enum() {
    let ctx = TestContext::new().await;
    let body = gql(
        &ctx,
        r#"
        {
          queryRoot: __type(name: "QueryRoot") {
            fields {
              name
	              args {
	                name
	                type {
	                  kind
	                  name
	                  ofType {
	                    kind
	                    name
	                    ofType {
	                      kind
	                      name
	                    }
	                  }
	                }
	              }
            }
          }
          metadataMovieInput: __type(name: "MetadataMovieInput") {
            inputFields {
              name
              type {
                kind
                name
                ofType {
                  kind
                  name
                }
              }
            }
          }
          metadataSeriesInput: __type(name: "MetadataSeriesInput") {
            inputFields {
              name
              type {
                kind
                name
                ofType {
                  kind
                  name
                }
              }
            }
          }
        }
        "#,
        json!({}),
    )
    .await;
    assert_no_errors(&body);

    let fields = body["data"]["queryRoot"]["fields"]
        .as_array()
        .expect("QueryRoot should expose fields");
    let search_metadata = fields
        .iter()
        .find(|field| field["name"] == "searchMetadata")
        .expect("searchMetadata should exist");
    let args = search_metadata["args"]
        .as_array()
        .expect("searchMetadata should expose args");
    let type_arg = args
        .iter()
        .find(|arg| arg["name"] == "type")
        .expect("searchMetadata.type should exist");
    assert_eq!(type_arg["type"]["kind"], "NON_NULL");
    assert_eq!(type_arg["type"]["ofType"]["name"], "MediaFacetValue");

    for (field_name, input_name) in [
        ("metadataMovie", "MetadataMovieInput"),
        ("metadataSeries", "MetadataSeriesInput"),
    ] {
        let field = fields
            .iter()
            .find(|field| field["name"] == field_name)
            .expect("metadata lookup field should exist");
        let args = field["args"]
            .as_array()
            .expect("metadata lookup should expose args");
        assert_eq!(args.len(), 1);
        assert_eq!(args[0]["name"], "input");
        assert_eq!(args[0]["type"]["kind"], "NON_NULL");
        assert_eq!(args[0]["type"]["ofType"]["name"], input_name);
    }

    let movie_input_fields = body["data"]["metadataMovieInput"]["inputFields"]
        .as_array()
        .expect("MetadataMovieInput should expose fields");
    assert_eq!(
        movie_input_fields
            .iter()
            .filter_map(|field| field["name"].as_str())
            .collect::<Vec<_>>(),
        vec!["tvdbId", "smgId", "tmdbId", "imdbId", "language"]
    );
    for (field, scalar) in [
        (&movie_input_fields[0], "String"),
        (&movie_input_fields[1], "Int"),
        (&movie_input_fields[2], "Int"),
        (&movie_input_fields[3], "String"),
    ] {
        assert_eq!(field["type"]["kind"], "SCALAR");
        assert_eq!(field["type"]["name"], scalar);
    }

    let series_input_fields = body["data"]["metadataSeriesInput"]["inputFields"]
        .as_array()
        .expect("MetadataSeriesInput should expose fields");
    assert_eq!(
        series_input_fields
            .iter()
            .filter_map(|field| field["name"].as_str())
            .collect::<Vec<_>>(),
        vec![
            "tvdbId",
            "smgId",
            "tmdbId",
            "imdbId",
            "includeEpisodes",
            "language"
        ]
    );
    for (field, scalar) in [
        (&series_input_fields[0], "String"),
        (&series_input_fields[1], "Int"),
        (&series_input_fields[2], "Int"),
        (&series_input_fields[3], "String"),
    ] {
        assert_eq!(field["type"]["kind"], "SCALAR");
        assert_eq!(field["type"]["name"], scalar);
    }
}

#[tokio::test]
async fn graphql_introspection_begin_manual_import_selection_uses_input_object() {
    let ctx = TestContext::new().await;
    let body = gql(
        &ctx,
        r#"
        {
	          mutationRoot: __type(name: "MutationRoot") {
	            fields {
	              name
	              args {
	                name
	                type {
	                  kind
	                  name
	                  ofType {
	                    kind
	                    name
	                    ofType {
	                      kind
	                      name
	                    }
	                  }
	                }
	              }
	            }
	          }
          beginManualImportSelectionInput: __type(name: "BeginManualImportSelectionInput") {
            inputFields {
              name
              type {
                kind
                name
                ofType {
                  kind
                  name
                }
              }
            }
          }
          manualImportFilePreview: __type(name: "ManualImportFilePreviewPayload") {
            fields { name type { kind name } }
          }
          manualImportVideoFacts: __type(name: "ManualImportVideoFactsPayload") {
            fields { name }
          }
          manualImportDiscFolder: __type(name: "ManualImportDiscFolderPayload") {
            fields { name }
          }
          manualImportDiscFolderTitle: __type(name: "ManualImportDiscFolderTitlePayload") {
            fields { name }
          }
        }
        "#,
        json!({}),
    )
    .await;
    assert_no_errors(&body);

    let fields = body["data"]["mutationRoot"]["fields"]
        .as_array()
        .expect("MutationRoot should expose fields");
    let begin_manual_import_selection = fields
        .iter()
        .find(|field| field["name"] == "beginManualImportSelection")
        .expect("beginManualImportSelection should exist");
    let args = begin_manual_import_selection["args"]
        .as_array()
        .expect("beginManualImportSelection should expose args");
    assert_eq!(args.len(), 1);
    assert_eq!(args[0]["name"], "input");
    assert_eq!(args[0]["type"]["kind"], "NON_NULL");
    assert_eq!(
        args[0]["type"]["ofType"]["name"],
        "BeginManualImportSelectionInput"
    );

    let input_fields = body["data"]["beginManualImportSelectionInput"]["inputFields"]
        .as_array()
        .expect("BeginManualImportSelectionInput should expose input fields");
    let input_field = |name: &str| {
        input_fields
            .iter()
            .find(|field| field["name"] == name)
            .expect("input field should exist")
    };
    let client_id = input_field("clientId");
    assert_eq!(client_id["type"]["kind"], "NON_NULL");
    assert_eq!(client_id["type"]["ofType"]["name"], "ID");

    let download_client_item_id = input_field("downloadClientItemId");
    assert_eq!(download_client_item_id["type"]["kind"], "NON_NULL");
    assert_eq!(download_client_item_id["type"]["ofType"]["name"], "String");

    let title_id = input_field("titleId");
    assert_eq!(title_id["type"]["kind"], "NON_NULL");
    assert_eq!(title_id["type"]["ofType"]["name"], "ID");

    let preview_fields = body["data"]["manualImportFilePreview"]["fields"]
        .as_array()
        .expect("ManualImportFilePreviewPayload should expose fields");
    let video_facts = preview_fields
        .iter()
        .find(|field| field["name"] == "videoFacts")
        .expect("manual import preview should expose video facts");
    assert_eq!(video_facts["type"]["kind"], "OBJECT");
    assert_eq!(video_facts["type"]["name"], "ManualImportVideoFactsPayload");

    let fact_field_names = body["data"]["manualImportVideoFacts"]["fields"]
        .as_array()
        .expect("ManualImportVideoFactsPayload should expose fields")
        .iter()
        .filter_map(|field| field["name"].as_str())
        .collect::<Vec<_>>();
    assert_eq!(
        fact_field_names,
        vec![
            "containerFormat",
            "videoCodec",
            "audioCodec",
            "videoWidth",
            "videoHeight",
            "durationSeconds",
            "disc",
            "report",
        ]
    );

    let extract_archives = input_field("extractArchives");
    assert_eq!(extract_archives["type"]["kind"], "SCALAR");
    assert_eq!(extract_archives["type"]["name"], "Boolean");

    let disc_folder = preview_fields
        .iter()
        .find(|field| field["name"] == "discFolder")
        .expect("manual import preview should expose a Blu-ray folder's titles");
    assert_eq!(disc_folder["type"]["kind"], "OBJECT");
    assert_eq!(disc_folder["type"]["name"], "ManualImportDiscFolderPayload");
    let names = |alias: &str| {
        body["data"][alias]["fields"]
            .as_array()
            .unwrap_or_else(|| panic!("{alias} should expose fields"))
            .iter()
            .filter_map(|field| field["name"].as_str())
            .collect::<Vec<_>>()
    };
    assert_eq!(
        names("manualImportDiscFolder"),
        vec!["holdReasonCode", "automaticTitleId", "titleCount", "titles"]
    );
    assert_eq!(
        names("manualImportDiscFolderTitle"),
        vec![
            "id",
            "durationSeconds",
            "chapterCount",
            "clipCount",
            "angleCount",
            "audioTracks",
            "subtitleTracks",
            "dolbyVision",
            "sameClipsAs",
            "sameClipsCopiedTitleId",
            "partOf",
            "partCount",
            "playAll",
            "possiblePlayAll",
            "pieceOrigin",
            "unusedChapters",
            "chapters",
            "splitStatus",
        ]
    );
}

#[tokio::test]
async fn graphql_introspection_title_history_filter_uses_event_type_enum() {
    let ctx = TestContext::new().await;
    let body = gql(
        &ctx,
        r#"
        {
          filterInput: __type(name: "TitleHistoryFilterInput") {
            inputFields {
              name
              type {
                kind
                name
                ofType {
                  kind
                  name
                  ofType {
                    kind
                    name
                  }
                }
              }
            }
          }
          eventType: __type(name: "TitleHistoryEventTypeValue") {
            enumValues { name }
          }
        }
        "#,
        json!({}),
    )
    .await;
    assert_no_errors(&body);

    let fields = body["data"]["filterInput"]["inputFields"]
        .as_array()
        .expect("TitleHistoryFilterInput should expose input fields");
    let event_types = fields
        .iter()
        .find(|field| field["name"] == "eventTypes")
        .expect("eventTypes input should exist");
    assert_eq!(event_types["type"]["kind"], "LIST");
    assert_eq!(
        event_types["type"]["ofType"]["ofType"]["name"],
        "TitleHistoryEventTypeValue"
    );
    let id_list_input = |name: &str| {
        fields
            .iter()
            .find(|field| field["name"] == name)
            .unwrap_or_else(|| panic!("{name} input should exist"))
    };
    for name in ["titleIds", "libraryIds"] {
        let field = id_list_input(name);
        assert_eq!(field["type"]["kind"], "LIST", "{name}");
        assert_eq!(field["type"]["ofType"]["kind"], "NON_NULL", "{name}");
        assert_eq!(field["type"]["ofType"]["ofType"]["name"], "ID", "{name}");
    }
    let episode_id = id_list_input("episodeId");
    assert_eq!(episode_id["type"]["kind"], "SCALAR");
    assert_eq!(episode_id["type"]["name"], "ID");
    let collection_id = id_list_input("collectionId");
    assert_eq!(collection_id["type"]["kind"], "SCALAR");
    assert_eq!(collection_id["type"]["name"], "ID");
    let event_time = id_list_input("eventTime");
    assert_eq!(event_time["type"]["kind"], "INPUT_OBJECT");
    assert_eq!(event_time["type"]["name"], "TitleHistoryEventTimeInput");
    for name in ["actorKinds", "excludeActorKinds"] {
        let field = id_list_input(name);
        assert_eq!(field["type"]["kind"], "LIST", "{name}");
        assert_eq!(
            field["type"]["ofType"]["ofType"]["name"], "ActorKindValue",
            "{name}"
        );
    }

    let names: Vec<&str> = body["data"]["eventType"]["enumValues"]
        .as_array()
        .expect("TitleHistoryEventTypeValue should expose enum values")
        .iter()
        .filter_map(|value| value["name"].as_str())
        .collect();
    assert!(names.contains(&"DOWNLOAD_FAILED"));
    assert!(names.contains(&"DOWNLOAD_IGNORED"));
    assert!(names.contains(&"REMATCHED"));
}

#[tokio::test]
async fn graphql_introspection_recycle_bin_uses_id_and_payload_results() {
    let ctx = TestContext::new().await;
    let body = gql(
        &ctx,
        r#"
        {
          recycledItem: __type(name: "RecycledItemPayload") {
            fields {
              name
              type {
                kind
                name
                ofType {
                  kind
                  name
                }
              }
            }
          }
          mutationRoot: __type(name: "MutationRoot") {
            fields {
              name
              args {
                name
                type {
                  kind
                  name
                  ofType {
                    kind
                    name
                    ofType {
                      kind
                      name
                    }
                  }
                }
              }
              type {
                kind
                name
                ofType {
                  kind
                  name
                }
              }
            }
          }
          restorePayload: __type(name: "RestoreRecycledItemPayload") {
            fields {
              name
              type {
                kind
                name
                ofType {
                  kind
                  name
                }
              }
            }
          }
          restoreBatchPayload: __type(name: "RestoreRecycledItemsPayload") {
            fields {
              name
              type {
                kind
                name
                ofType {
                  kind
                  name
                }
              }
            }
          }
          deletePayload: __type(name: "DeleteRecycledItemPayload") {
            fields {
              name
              type {
                kind
                name
                ofType {
                  kind
                  name
                }
              }
            }
          }
          deleteBatchPayload: __type(name: "DeleteRecycledItemsPayload") {
            fields {
              name
              type {
                kind
                name
                ofType {
                  kind
                  name
                }
              }
            }
          }
          emptyPayload: __type(name: "EmptyRecycleBinPayload") {
            fields {
              name
              type {
                kind
                name
                ofType {
                  kind
                  name
                }
              }
            }
          }
        }
        "#,
        json!({}),
    )
    .await;
    assert_no_errors(&body);

    let recycled_fields = body["data"]["recycledItem"]["fields"]
        .as_array()
        .expect("RecycledItemPayload should expose fields");
    let recycled_field = |name: &str| {
        recycled_fields
            .iter()
            .find(|field| field["name"] == name)
            .expect("recycled item field should exist")
    };
    assert_eq!(recycled_field("id")["type"]["kind"], "NON_NULL");
    assert_eq!(recycled_field("id")["type"]["ofType"]["name"], "ID");
    assert_eq!(recycled_field("libraryId")["type"]["kind"], "NON_NULL");
    assert_eq!(recycled_field("libraryId")["type"]["ofType"]["name"], "ID");
    assert_eq!(recycled_field("titleId")["type"]["name"], "ID");
    assert_eq!(recycled_field("titleName")["type"]["name"], "String");

    let mutation_fields = body["data"]["mutationRoot"]["fields"]
        .as_array()
        .expect("MutationRoot should expose fields");
    let mutation = |name: &str| {
        mutation_fields
            .iter()
            .find(|field| field["name"] == name)
            .expect("mutation field should exist")
    };
    let restore = mutation("restoreRecycledItem");
    assert_eq!(
        restore["type"]["ofType"]["name"],
        "RestoreRecycledItemPayload"
    );
    let restore_id_arg = restore["args"]
        .as_array()
        .unwrap()
        .iter()
        .find(|arg| arg["name"] == "id")
        .expect("restore id arg should exist");
    assert_eq!(restore_id_arg["type"]["kind"], "NON_NULL");
    assert_eq!(restore_id_arg["type"]["ofType"]["name"], "ID");

    let restore_batch = mutation("restoreRecycledItems");
    assert_eq!(
        restore_batch["type"]["ofType"]["name"],
        "RestoreRecycledItemsPayload"
    );
    let restore_batch_input = restore_batch["args"]
        .as_array()
        .unwrap()
        .iter()
        .find(|arg| arg["name"] == "input")
        .expect("batch restore input should exist");
    assert_eq!(restore_batch_input["type"]["kind"], "NON_NULL");
    assert_eq!(
        restore_batch_input["type"]["ofType"]["name"],
        "RestoreRecycledItemsInput"
    );

    let delete = mutation("deleteRecycledItem");
    assert_eq!(
        delete["type"]["ofType"]["name"],
        "DeleteRecycledItemPayload"
    );
    let delete_batch = mutation("deleteRecycledItems");
    assert_eq!(
        delete_batch["type"]["ofType"]["name"],
        "DeleteRecycledItemsPayload"
    );
    let delete_batch_input = delete_batch["args"]
        .as_array()
        .unwrap()
        .iter()
        .find(|arg| arg["name"] == "input")
        .expect("batch delete input should exist");
    assert_eq!(delete_batch_input["type"]["kind"], "NON_NULL");
    assert_eq!(
        delete_batch_input["type"]["ofType"]["name"],
        "DeleteRecycledItemsInput"
    );
    let empty = mutation("emptyRecycleBin");
    assert_eq!(empty["type"]["ofType"]["name"], "EmptyRecycleBinPayload");

    let restore_payload_fields = body["data"]["restorePayload"]["fields"]
        .as_array()
        .expect("RestoreRecycledItemPayload should expose fields");
    let restore_id = restore_payload_fields
        .iter()
        .find(|field| field["name"] == "id")
        .expect("restore payload id field should exist");
    assert_eq!(restore_id["type"]["ofType"]["name"], "ID");
    let restore_job_run = restore_payload_fields
        .iter()
        .find(|field| field["name"] == "jobRun")
        .expect("restore payload job run field should exist");
    assert_eq!(restore_job_run["type"]["kind"], "NON_NULL");
    assert_eq!(restore_job_run["type"]["ofType"]["name"], "JobRunPayload");

    for (payload_name, payload) in [
        (
            "RestoreRecycledItemsPayload",
            &body["data"]["restoreBatchPayload"],
        ),
        (
            "DeleteRecycledItemsPayload",
            &body["data"]["deleteBatchPayload"],
        ),
    ] {
        let fields = payload["fields"]
            .as_array()
            .unwrap_or_else(|| panic!("{payload_name} should expose fields"));
        let ids = fields
            .iter()
            .find(|field| field["name"] == "ids")
            .expect("batch payload ids should exist");
        assert_eq!(ids["type"]["kind"], "NON_NULL");
        assert_eq!(ids["type"]["ofType"]["kind"], "LIST");
        let job_run = fields
            .iter()
            .find(|field| field["name"] == "jobRun")
            .expect("batch payload job run should exist");
        assert_eq!(job_run["type"]["kind"], "NON_NULL");
        assert_eq!(job_run["type"]["ofType"]["name"], "JobRunPayload");
    }

    let delete_payload_fields = body["data"]["deletePayload"]["fields"]
        .as_array()
        .expect("DeleteRecycledItemPayload should expose fields");
    let delete_id = delete_payload_fields
        .iter()
        .find(|field| field["name"] == "id")
        .expect("delete payload id field should exist");
    assert_eq!(delete_id["type"]["ofType"]["name"], "ID");

    // Emptying a bin is a tracked background job now, exactly like the batch
    // restore and batch delete above: the mutation hands back the job run to
    // follow rather than a `purgedCount` it would have to block to know. The
    // payload is the job handle and nothing else, so callers cannot read a
    // count that is only true at submit time.
    let empty_payload_fields = body["data"]["emptyPayload"]["fields"]
        .as_array()
        .expect("EmptyRecycleBinPayload should expose fields");
    let empty_payload_names: Vec<&str> = empty_payload_fields
        .iter()
        .filter_map(|field| field["name"].as_str())
        .collect();
    assert_eq!(empty_payload_names, vec!["jobRun"]);
    let empty_job_run = empty_payload_fields
        .iter()
        .find(|field| field["name"] == "jobRun")
        .expect("empty payload job run should exist");
    assert_eq!(empty_job_run["type"]["kind"], "NON_NULL");
    assert_eq!(empty_job_run["type"]["ofType"]["name"], "JobRunPayload");
}

#[tokio::test]
async fn graphql_introspection_notification_mutations_use_id_and_payload_results() {
    let ctx = TestContext::new().await;
    let body = gql(
        &ctx,
        r#"
        {
          mutationRoot: __type(name: "MutationRoot") {
            fields {
              name
              args {
                name
                type {
                  kind
                  name
                  ofType {
                    kind
                    name
                  }
                }
              }
              type {
                kind
                name
                ofType {
                  kind
                  name
                }
              }
            }
          }
          deleteChannelPayload: __type(name: "DeleteNotificationChannelPayload") {
            fields {
              name
              type {
                kind
                name
                ofType {
                  kind
                  name
                }
              }
            }
          }
          testChannelPayload: __type(name: "NotificationChannelTestPayload") {
            fields {
              name
              type {
                kind
                name
                ofType {
                  kind
                  name
                }
              }
            }
          }
          deleteSubscriptionPayload: __type(name: "DeleteNotificationSubscriptionPayload") {
            fields {
              name
              type {
                kind
                name
                ofType {
                  kind
                  name
                }
              }
            }
          }
          channelPayload: __type(name: "NotificationChannelPayload") {
            fields { name type { kind name ofType { kind name } } }
          }
          subscriptionPayload: __type(name: "NotificationSubscriptionPayload") {
            fields { name type { kind name ofType { kind name } } }
          }
          targetPayload: __type(name: "NotificationTargetPayload") {
            fields { name type { kind name ofType { kind name } } }
          }
          createChannelInput: __type(name: "CreateNotificationChannelInput") {
            inputFields { name type { kind name ofType { kind name } } }
          }
          updateChannelInput: __type(name: "UpdateNotificationChannelInput") {
            inputFields { name type { kind name ofType { kind name } } }
          }
          createSubscriptionInput: __type(name: "CreateNotificationSubscriptionInput") {
            inputFields { name type { kind name ofType { kind name } } }
          }
          updateSubscriptionInput: __type(name: "UpdateNotificationSubscriptionInput") {
            inputFields { name type { kind name ofType { kind name } } }
          }
        }
        "#,
        json!({}),
    )
    .await;
    assert_no_errors(&body);

    let mutation_fields = body["data"]["mutationRoot"]["fields"]
        .as_array()
        .expect("MutationRoot should expose fields");
    let mutation = |name: &str| {
        mutation_fields
            .iter()
            .find(|field| field["name"] == name)
            .expect("mutation field should exist")
    };

    fn id_arg(field: &Value) -> &Value {
        field["args"]
            .as_array()
            .expect("mutation should expose args")
            .iter()
            .find(|arg| arg["name"] == "id")
            .expect("id arg should exist")
    }

    let delete_channel = mutation("deleteNotificationChannel");
    assert_eq!(
        delete_channel["type"]["ofType"]["name"],
        "DeleteNotificationChannelPayload"
    );
    assert_eq!(id_arg(delete_channel)["type"]["kind"], "NON_NULL");
    assert_eq!(id_arg(delete_channel)["type"]["ofType"]["name"], "ID");

    let test_channel = mutation("testNotificationChannel");
    assert_eq!(
        test_channel["type"]["ofType"]["name"],
        "NotificationChannelTestPayload"
    );
    assert_eq!(id_arg(test_channel)["type"]["kind"], "NON_NULL");
    assert_eq!(id_arg(test_channel)["type"]["ofType"]["name"], "ID");

    let delete_subscription = mutation("deleteNotificationSubscription");
    assert_eq!(
        delete_subscription["type"]["ofType"]["name"],
        "DeleteNotificationSubscriptionPayload"
    );
    assert_eq!(id_arg(delete_subscription)["type"]["kind"], "NON_NULL");
    assert_eq!(id_arg(delete_subscription)["type"]["ofType"]["name"], "ID");

    let delete_channel_fields = body["data"]["deleteChannelPayload"]["fields"]
        .as_array()
        .expect("DeleteNotificationChannelPayload should expose fields");
    let delete_channel_id = delete_channel_fields
        .iter()
        .find(|field| field["name"] == "id")
        .expect("delete channel payload id field should exist");
    assert_eq!(delete_channel_id["type"]["ofType"]["name"], "ID");

    let test_channel_names: Vec<&str> = body["data"]["testChannelPayload"]["fields"]
        .as_array()
        .expect("NotificationChannelTestPayload should expose fields")
        .iter()
        .filter_map(|field| field["name"].as_str())
        .collect();
    assert_eq!(
        test_channel_names,
        vec!["id", "status", "message", "retryAfterSeconds"]
    );

    let delete_subscription_fields = body["data"]["deleteSubscriptionPayload"]["fields"]
        .as_array()
        .expect("DeleteNotificationSubscriptionPayload should expose fields");
    let delete_subscription_id = delete_subscription_fields
        .iter()
        .find(|field| field["name"] == "id")
        .expect("delete subscription payload id field should exist");
    assert_eq!(delete_subscription_id["type"]["ofType"]["name"], "ID");

    let output_field = |type_alias: &str, field_name: &str| {
        body["data"][type_alias]["fields"]
            .as_array()
            .unwrap_or_else(|| panic!("{type_alias} should expose fields"))
            .iter()
            .find(|field| field["name"] == field_name)
            .unwrap_or_else(|| panic!("{type_alias}.{field_name} should exist"))
            .clone()
    };
    let input_field = |type_alias: &str, field_name: &str| {
        body["data"][type_alias]["inputFields"]
            .as_array()
            .unwrap_or_else(|| panic!("{type_alias} should expose input fields"))
            .iter()
            .find(|field| field["name"] == field_name)
            .unwrap_or_else(|| panic!("{type_alias}.{field_name} should exist"))
            .clone()
    };
    let assert_non_null_id = |field: Value, label: &str| {
        assert_eq!(field["type"]["kind"], "NON_NULL", "{label}");
        assert_eq!(field["type"]["ofType"]["name"], "ID", "{label}");
    };
    let assert_optional_id = |field: Value, label: &str| {
        assert_eq!(field["type"]["kind"], "SCALAR", "{label}");
        assert_eq!(field["type"]["name"], "ID", "{label}");
    };
    for (type_alias, field_name) in [
        ("channelPayload", "id"),
        ("subscriptionPayload", "id"),
        ("subscriptionPayload", "targetId"),
        ("targetPayload", "id"),
    ] {
        assert_non_null_id(
            output_field(type_alias, field_name),
            &format!("{type_alias}.{field_name}"),
        );
    }
    for (type_alias, field_name) in [
        ("channelPayload", "mediaServerConnectionId"),
        ("subscriptionPayload", "channelId"),
        ("targetPayload", "mediaServerConnectionId"),
    ] {
        assert_optional_id(
            output_field(type_alias, field_name),
            &format!("{type_alias}.{field_name}"),
        );
    }
    for (type_alias, field_name) in [
        ("updateChannelInput", "id"),
        ("updateSubscriptionInput", "id"),
    ] {
        assert_non_null_id(
            input_field(type_alias, field_name),
            &format!("{type_alias}.{field_name}"),
        );
    }
    for (type_alias, field_name) in [
        ("createChannelInput", "mediaServerConnectionId"),
        ("updateChannelInput", "mediaServerConnectionId"),
        ("createSubscriptionInput", "channelId"),
        ("createSubscriptionInput", "targetId"),
        ("updateSubscriptionInput", "targetId"),
    ] {
        assert_optional_id(
            input_field(type_alias, field_name),
            &format!("{type_alias}.{field_name}"),
        );
    }
}

#[tokio::test]
async fn graphql_introspection_provider_tests_use_validation_payload() {
    let ctx = TestContext::new().await;
    let body = gql(
        &ctx,
        r#"
        {
          mutationRoot: __type(name: "MutationRoot") {
            fields {
              name
              args {
                name
                type {
                  kind
                  name
                  ofType {
                    kind
                    name
                  }
                }
              }
              type {
                kind
                name
                ofType {
                  kind
                  name
                }
              }
            }
          }
          providerValidation: __type(name: "ProviderValidationPayload") {
            fields { name }
          }
          testMediaServerConnectionInput: __type(name: "TestMediaServerConnectionInput") {
            inputFields {
              name
              type {
                kind
                name
                ofType {
                  kind
                  name
                }
              }
            }
          }
        }
        "#,
        json!({}),
    )
    .await;
    assert_no_errors(&body);

    let mutation_fields = body["data"]["mutationRoot"]["fields"]
        .as_array()
        .expect("MutationRoot should expose fields");
    let mutation = |name: &str| {
        mutation_fields
            .iter()
            .find(|field| field["name"] == name)
            .expect("mutation field should exist")
    };

    for name in [
        "testIndexerConnection",
        "testDownloadClientConnection",
        "testSubtitleProviderConnection",
        "testMediaServerConnection",
    ] {
        assert_eq!(
            mutation(name)["type"]["ofType"]["name"],
            "ProviderValidationPayload",
            "{name} should return ProviderValidationPayload"
        );
    }

    let media_server_test = mutation("testMediaServerConnection");
    let media_server_args = media_server_test["args"]
        .as_array()
        .expect("testMediaServerConnection should expose args");
    assert_eq!(media_server_args.len(), 1);
    assert_eq!(media_server_args[0]["name"], "input");
    assert_eq!(media_server_args[0]["type"]["kind"], "NON_NULL");
    assert_eq!(
        media_server_args[0]["type"]["ofType"]["name"],
        "TestMediaServerConnectionInput"
    );

    let media_server_input_fields = body["data"]["testMediaServerConnectionInput"]["inputFields"]
        .as_array()
        .expect("TestMediaServerConnectionInput should expose input fields");
    let id_field = media_server_input_fields
        .iter()
        .find(|field| field["name"] == "id")
        .expect("id field should exist");
    assert_eq!(id_field["type"]["kind"], "NON_NULL");
    assert_eq!(id_field["type"]["ofType"]["name"], "ID");
    let plex_auth_token_field = media_server_input_fields
        .iter()
        .find(|field| field["name"] == "plexAuthToken")
        .expect("plexAuthToken field should exist");
    assert_eq!(plex_auth_token_field["type"]["name"], "String");

    let payload_fields: Vec<&str> = body["data"]["providerValidation"]["fields"]
        .as_array()
        .expect("ProviderValidationPayload should expose fields")
        .iter()
        .filter_map(|field| field["name"].as_str())
        .collect();
    assert_eq!(
        payload_fields,
        vec!["status", "message", "retryAfterSeconds"]
    );
}

#[tokio::test]
async fn graphql_introspection_provider_configs_use_typed_config_values() {
    let ctx = TestContext::new().await;
    let body = gql(
        &ctx,
        r#"
        {
          configValuePayload: __type(name: "ProviderConfigValuePayload") {
            fields { name type { kind name ofType { kind name ofType { kind name ofType { kind name } } } } }
          }
          configFieldValue: __type(name: "ProviderConfigFieldValue") {
            possibleTypes { name }
          }
          configValueInput: __type(name: "ProviderConfigValueInput") {
            inputFields { name type { kind name ofType { kind name ofType { kind name ofType { kind name } } } } }
          }
          indexerPayload: __type(name: "IndexerConfigPayload") {
            fields { name type { kind name ofType { kind name ofType { kind name ofType { kind name } } } } }
          }
          downloadClientPayload: __type(name: "DownloadClientConfigPayload") {
            fields { name type { kind name ofType { kind name ofType { kind name ofType { kind name } } } } }
          }
          indexerSyncPayload: __type(name: "IndexerConfigSyncPayload") {
            fields { name type { kind name ofType { kind name ofType { kind name ofType { kind name } } } } }
          }
          notificationChannelPayload: __type(name: "NotificationChannelPayload") {
            fields { name type { kind name ofType { kind name ofType { kind name ofType { kind name } } } } }
          }
          createIndexerInput: __type(name: "CreateIndexerConfigInput") {
            inputFields { name type { kind name ofType { kind name ofType { kind name ofType { kind name } } } } }
          }
          updateIndexerInput: __type(name: "UpdateIndexerConfigInput") {
            inputFields { name type { kind name ofType { kind name ofType { kind name ofType { kind name } } } } }
          }
          indexerMappingCatalog: __type(name: "IndexerDownloadClientMappingCatalogPayload") {
            fields { name }
          }
          indexerProviderCompatibility: __type(name: "IndexerDownloadClientProviderCompatibilityPayload") {
            fields { name }
          }
          testIndexerInput: __type(name: "TestIndexerConnectionInput") {
            inputFields { name type { kind name ofType { kind name ofType { kind name ofType { kind name } } } } }
          }
          createDownloadClientInput: __type(name: "CreateDownloadClientConfigInput") {
            inputFields { name }
          }
          updateDownloadClientInput: __type(name: "UpdateDownloadClientConfigInput") {
            inputFields { name type { kind name ofType { kind name ofType { kind name ofType { kind name } } } } }
          }
          reorderDownloadClientInput: __type(name: "ReorderDownloadClientConfigsInput") {
            inputFields { name type { kind name ofType { kind name ofType { kind name ofType { kind name } } } } }
          }
          reorderDownloadClientPayload: __type(name: "ReorderDownloadClientConfigsPayload") {
            fields { name type { kind name ofType { kind name ofType { kind name ofType { kind name } } } } }
          }
          testDownloadClientInput: __type(name: "TestDownloadClientConnectionInput") {
            inputFields { name type { kind name ofType { kind name } } }
          }
          createSubtitleProviderInput: __type(name: "CreateSubtitleProviderConfigInput") {
            inputFields { name }
          }
          updateSubtitleProviderInput: __type(name: "UpdateSubtitleProviderConfigInput") {
            inputFields { name type { kind name ofType { kind name ofType { kind name ofType { kind name } } } } }
          }
          testSubtitleProviderInput: __type(name: "TestSubtitleProviderConnectionInput") {
            inputFields { name }
          }
          createNotificationChannelInput: __type(name: "CreateNotificationChannelInput") {
            inputFields { name }
          }
          updateNotificationChannelInput: __type(name: "UpdateNotificationChannelInput") {
            inputFields { name }
          }
        }
        "#,
        json!({}),
    )
    .await;
    assert_no_errors(&body);

    let field_names = |type_alias: &str, field_key: &str| -> Vec<&str> {
        body["data"][type_alias][field_key]
            .as_array()
            .expect("type should expose fields")
            .iter()
            .filter_map(|field| field["name"].as_str())
            .collect()
    };

    assert_eq!(
        field_names("configValuePayload", "fields"),
        vec![
            "key",
            "label",
            "fieldType",
            "required",
            "defaultValue",
            "valueSource",
            "role",
            "hostBinding",
            "options",
            "helpText",
            "value"
        ]
    );
    assert_eq!(
        body["data"]["configFieldValue"]["possibleTypes"]
            .as_array()
            .expect("ProviderConfigFieldValue should expose possible types")
            .iter()
            .filter_map(|field| field["name"].as_str())
            .collect::<Vec<_>>(),
        vec![
            "StringConfigValuePayload",
            "BoolConfigValuePayload",
            "IntConfigValuePayload",
            "FloatConfigValuePayload",
            "SecretConfigValuePayload"
        ]
    );
    assert_eq!(
        field_names("configValueInput", "inputFields"),
        vec![
            "key",
            "stringValue",
            "boolValue",
            "intValue",
            "floatValue",
            "secretValue",
            "clearSecret"
        ]
    );

    let output_field = |type_alias: &str, field_name: &str| {
        body["data"][type_alias]["fields"]
            .as_array()
            .unwrap_or_else(|| panic!("{type_alias} should expose fields"))
            .iter()
            .find(|field| field["name"] == field_name)
            .unwrap_or_else(|| panic!("{type_alias}.{field_name} should exist"))
            .clone()
    };
    let input_field = |type_alias: &str, field_name: &str| {
        body["data"][type_alias]["inputFields"]
            .as_array()
            .unwrap_or_else(|| panic!("{type_alias} should expose input fields"))
            .iter()
            .find(|field| field["name"] == field_name)
            .unwrap_or_else(|| panic!("{type_alias}.{field_name} should exist"))
            .clone()
    };
    let assert_non_null_id = |field: Value, label: &str| {
        assert_eq!(field["type"]["kind"], "NON_NULL", "{label}");
        assert_eq!(field["type"]["ofType"]["name"], "ID", "{label}");
    };
    let assert_optional_id = |field: Value, label: &str| {
        assert_eq!(field["type"]["kind"], "SCALAR", "{label}");
        assert_eq!(field["type"]["name"], "ID", "{label}");
    };
    let assert_non_null_id_list = |field: Value, label: &str| {
        assert_eq!(field["type"]["kind"], "NON_NULL", "{label}");
        assert_eq!(field["type"]["ofType"]["kind"], "LIST", "{label}");
        assert_eq!(
            field["type"]["ofType"]["ofType"]["kind"], "NON_NULL",
            "{label}"
        );
        assert_eq!(
            field["type"]["ofType"]["ofType"]["ofType"]["name"], "ID",
            "{label}"
        );
    };
    let assert_non_null_string_list = |field: Value, label: &str| {
        assert_eq!(field["type"]["kind"], "NON_NULL", "{label}");
        assert_eq!(field["type"]["ofType"]["kind"], "LIST", "{label}");
        assert_eq!(
            field["type"]["ofType"]["ofType"]["kind"], "NON_NULL",
            "{label}"
        );
        assert_eq!(
            field["type"]["ofType"]["ofType"]["ofType"]["name"], "String",
            "{label}"
        );
    };
    let assert_optional_string = |field: Value, label: &str| {
        assert_eq!(field["type"]["kind"], "SCALAR", "{label}");
        assert_eq!(field["type"]["name"], "String", "{label}");
    };
    let assert_optional_bool = |field: Value, label: &str| {
        assert_eq!(field["type"]["kind"], "SCALAR", "{label}");
        assert_eq!(field["type"]["name"], "Boolean", "{label}");
    };

    assert_optional_string(
        input_field("configValueInput", "secretValue"),
        "ProviderConfigValueInput.secretValue",
    );
    assert_optional_bool(
        input_field("configValueInput", "clearSecret"),
        "ProviderConfigValueInput.clearSecret",
    );
    let value = output_field("configValuePayload", "value");
    assert_eq!(
        value["type"]["kind"], "UNION",
        "ProviderConfigValuePayload.value"
    );
    assert_eq!(
        value["type"]["name"], "ProviderConfigFieldValue",
        "ProviderConfigValuePayload.value"
    );
    let field_type = output_field("configValuePayload", "fieldType");
    assert_eq!(
        field_type["type"]["name"], "PluginConfigFieldTypeValue",
        "ProviderConfigValuePayload.fieldType"
    );
    let value_source = output_field("configValuePayload", "valueSource");
    assert_eq!(
        value_source["type"]["name"], "PluginConfigValueSourceValue",
        "ProviderConfigValuePayload.valueSource"
    );
    let options = output_field("configValuePayload", "options");
    assert_eq!(
        options["type"]["kind"], "NON_NULL",
        "ProviderConfigValuePayload.options"
    );
    assert_eq!(
        options["type"]["ofType"]["kind"], "LIST",
        "ProviderConfigValuePayload.options"
    );
    assert_eq!(
        options["type"]["ofType"]["ofType"]["ofType"]["name"], "PluginConfigFieldOptionPayload",
        "ProviderConfigValuePayload.options"
    );

    assert_non_null_id(
        output_field("indexerPayload", "id"),
        "IndexerConfigPayload.id",
    );
    assert_optional_id(
        output_field("indexerPayload", "managedParentConfigId"),
        "IndexerConfigPayload.managedParentConfigId",
    );
    assert_optional_id(
        output_field("indexerPayload", "downloadClientId"),
        "IndexerConfigPayload.downloadClientId",
    );
    assert_non_null_id(
        output_field("downloadClientPayload", "id"),
        "DownloadClientConfigPayload.id",
    );
    for type_alias in [
        "indexerPayload",
        "downloadClientPayload",
        "notificationChannelPayload",
    ] {
        assert_non_null_string_list(
            output_field(type_alias, "storedSecretKeys"),
            &format!("{type_alias}.storedSecretKeys"),
        );
    }
    for field_name in ["parentConfigId", "createdIds", "updatedIds", "deletedIds"] {
        let field = output_field("indexerSyncPayload", field_name);
        if field_name == "parentConfigId" {
            assert_non_null_id(field, "IndexerConfigSyncPayload.parentConfigId");
        } else {
            assert_non_null_id_list(field, field_name);
        }
    }
    assert_non_null_id(
        input_field("updateIndexerInput", "id"),
        "UpdateIndexerConfigInput.id",
    );
    assert_optional_id(
        input_field("createIndexerInput", "downloadClientId"),
        "CreateIndexerConfigInput.downloadClientId",
    );
    assert_optional_id(
        input_field("updateIndexerInput", "downloadClientId"),
        "UpdateIndexerConfigInput.downloadClientId",
    );
    assert_eq!(
        field_names("indexerMappingCatalog", "fields"),
        vec!["clients", "indexers", "providerCompatibility"]
    );
    assert_eq!(
        field_names("indexerProviderCompatibility", "fields"),
        vec![
            "providerType",
            "protocolFamilies",
            "supportsMapping",
            "compatibleClientIds"
        ]
    );
    assert_optional_id(
        input_field("testIndexerInput", "indexerId"),
        "TestIndexerConnectionInput.indexerId",
    );
    assert_non_null_id(
        input_field("updateDownloadClientInput", "id"),
        "UpdateDownloadClientConfigInput.id",
    );
    assert_optional_id(
        input_field("testDownloadClientInput", "id"),
        "TestDownloadClientConnectionInput.id",
    );
    let disabled_until = input_field("updateSubtitleProviderInput", "disabledUntil");
    assert_eq!(
        disabled_until["type"]["kind"], "SCALAR",
        "UpdateSubtitleProviderConfigInput.disabledUntil"
    );
    assert_eq!(
        disabled_until["type"]["name"], "DateTime",
        "UpdateSubtitleProviderConfigInput.disabledUntil"
    );
    assert_non_null_id_list(
        input_field("reorderDownloadClientInput", "ids"),
        "ReorderDownloadClientConfigsInput.ids",
    );
    assert_non_null_id_list(
        output_field("reorderDownloadClientPayload", "ids"),
        "ReorderDownloadClientConfigsPayload.ids",
    );

    for type_alias in [
        "indexerPayload",
        "downloadClientPayload",
        "notificationChannelPayload",
    ] {
        let fields = field_names(type_alias, "fields");
        assert!(fields.contains(&"config"));
        assert!(!fields.contains(&"configJson"));
    }

    for type_alias in [
        "createIndexerInput",
        "updateIndexerInput",
        "testIndexerInput",
        "createDownloadClientInput",
        "updateDownloadClientInput",
        "testDownloadClientInput",
        "createSubtitleProviderInput",
        "updateSubtitleProviderInput",
        "testSubtitleProviderInput",
        "createNotificationChannelInput",
        "updateNotificationChannelInput",
    ] {
        let fields = field_names(type_alias, "inputFields");
        assert!(fields.contains(&"config"));
        assert!(!fields.contains(&"configJson"));
    }
}

#[tokio::test]
async fn graphql_introspection_config_deletes_use_id_and_payload_results() {
    let ctx = TestContext::new().await;
    let body = gql(
        &ctx,
        r#"
        {
          mutationRoot: __type(name: "MutationRoot") {
            fields {
              name
              args {
                name
                type {
                  kind
                  name
                  ofType {
                    kind
                    name
                  }
                }
              }
              type {
                kind
                name
                ofType {
                  kind
                  name
                }
              }
            }
          }
          deleteIndexerInput: __type(name: "DeleteIndexerConfigInput") { name }
          deleteDownloadClientInput: __type(name: "DeleteDownloadClientConfigInput") { name }
          deleteSubtitleProviderInput: __type(name: "DeleteSubtitleProviderConfigInput") { name }
          deleteIndexerPayload: __type(name: "DeleteIndexerConfigPayload") {
            fields { name }
          }
          deleteDownloadClientPayload: __type(name: "DeleteDownloadClientConfigPayload") {
            fields { name }
          }
          deleteSubtitleProviderPayload: __type(name: "DeleteSubtitleProviderConfigPayload") {
            fields { name }
          }
        }
        "#,
        json!({}),
    )
    .await;
    assert_no_errors(&body);

    assert!(body["data"]["deleteIndexerInput"].is_null());
    assert!(body["data"]["deleteDownloadClientInput"].is_null());
    assert!(body["data"]["deleteSubtitleProviderInput"].is_null());

    let mutation_fields = body["data"]["mutationRoot"]["fields"]
        .as_array()
        .expect("MutationRoot should expose fields");
    let mutation = |name: &str| {
        mutation_fields
            .iter()
            .find(|field| field["name"] == name)
            .expect("mutation field should exist")
    };
    fn id_arg(field: &Value) -> &Value {
        field["args"]
            .as_array()
            .expect("mutation should expose args")
            .iter()
            .find(|arg| arg["name"] == "id")
            .expect("id arg should exist")
    }

    for (name, payload_name) in [
        ("deleteIndexerConfig", "DeleteIndexerConfigPayload"),
        (
            "deleteDownloadClientConfig",
            "DeleteDownloadClientConfigPayload",
        ),
        (
            "deleteSubtitleProviderConfig",
            "DeleteSubtitleProviderConfigPayload",
        ),
    ] {
        let mutation = mutation(name);
        assert_eq!(mutation["type"]["ofType"]["name"], payload_name);
        assert_eq!(id_arg(mutation)["type"]["kind"], "NON_NULL");
        assert_eq!(id_arg(mutation)["type"]["ofType"]["name"], "ID");
    }

    for (payload, expected_fields) in [
        ("deleteIndexerPayload", vec!["id"]),
        (
            "deleteDownloadClientPayload",
            vec!["id", "clearedIndexerMappingCount"],
        ),
        ("deleteSubtitleProviderPayload", vec!["id"]),
    ] {
        let field_names: Vec<&str> = body["data"][payload]["fields"]
            .as_array()
            .expect("delete payload should expose fields")
            .iter()
            .filter_map(|field| field["name"].as_str())
            .collect();
        assert_eq!(field_names, expected_fields);
    }
}

#[tokio::test]
async fn graphql_introspection_media_server_delete_uses_id_and_payload_result() {
    let ctx = TestContext::new().await;
    let body = gql(
        &ctx,
        r#"
        {
          queryRoot: __type(name: "QueryRoot") {
            fields {
              name
              args { name type { kind name ofType { kind name } } }
            }
          }
          mutationRoot: __type(name: "MutationRoot") {
            fields {
              name
              args {
                name
                type {
                  kind
                  name
                  ofType {
                    kind
                    name
                  }
                }
              }
              type {
                kind
                name
                ofType {
                  kind
                  name
                }
              }
            }
          }
          deletePayload: __type(name: "DeleteMediaServerConnectionPayload") {
            fields { name }
          }
          mediaServerConnection: __type(name: "MediaServerConnectionPayload") {
            fields { name type { kind name ofType { kind name } } }
          }
          defaultLibraryGrant: __type(name: "MediaServerDefaultLibraryGrantPayload") {
            fields { name type { kind name ofType { kind name } } }
          }
          defaultLibraryGrantInput: __type(name: "MediaServerDefaultLibraryGrantInput") {
            inputFields { name type { kind name ofType { kind name } } }
          }
          updateMediaServerConnectionInput: __type(name: "UpdateMediaServerConnectionInput") {
            inputFields { name type { kind name ofType { kind name } } }
          }
          mediaServerUserGroup: __type(name: "MediaServerUserGroupPayload") {
            fields { name type { kind name ofType { kind name } } }
          }
        }
        "#,
        json!({}),
    )
    .await;
    assert_no_errors(&body);

    let mutation_fields = body["data"]["mutationRoot"]["fields"]
        .as_array()
        .expect("MutationRoot should expose fields");
    let delete = mutation_fields
        .iter()
        .find(|field| field["name"] == "deleteMediaServerConnection")
        .expect("deleteMediaServerConnection should exist");
    assert_eq!(
        delete["type"]["ofType"]["name"],
        "DeleteMediaServerConnectionPayload"
    );
    let id_arg = delete["args"]
        .as_array()
        .expect("deleteMediaServerConnection should expose args")
        .iter()
        .find(|arg| arg["name"] == "id")
        .expect("id arg should exist");
    assert_eq!(id_arg["type"]["kind"], "NON_NULL");
    assert_eq!(id_arg["type"]["ofType"]["name"], "ID");

    let query_fields = body["data"]["queryRoot"]["fields"]
        .as_array()
        .expect("QueryRoot should expose fields");
    let query_arg = |field_name: &str, arg_name: &str| {
        query_fields
            .iter()
            .find(|field| field["name"] == field_name)
            .expect("query field should exist")["args"]
            .as_array()
            .expect("query field should expose args")
            .iter()
            .find(|arg| arg["name"] == arg_name)
            .expect("query arg should exist")
            .clone()
    };
    // mediaServerConnection (singular) removed in the 0.17.0 root-wave trim;
    // the plural mediaServerConnections + MediaServerConnectionPayload type stay.
    let field_name = "jellyfinServerUsers";
    let arg = query_arg(field_name, "connectionId");
    assert_eq!(arg["type"]["kind"], "NON_NULL", "{field_name}");
    assert_eq!(arg["type"]["ofType"]["name"], "ID", "{field_name}");

    let output_field = |type_alias: &str, field_name: &str| {
        body["data"][type_alias]["fields"]
            .as_array()
            .unwrap_or_else(|| panic!("{type_alias} should expose fields"))
            .iter()
            .find(|field| field["name"] == field_name)
            .unwrap_or_else(|| panic!("{type_alias}.{field_name} should exist"))
            .clone()
    };
    let input_field = |type_alias: &str, field_name: &str| {
        body["data"][type_alias]["inputFields"]
            .as_array()
            .unwrap_or_else(|| panic!("{type_alias} should expose input fields"))
            .iter()
            .find(|field| field["name"] == field_name)
            .unwrap_or_else(|| panic!("{type_alias}.{field_name} should exist"))
            .clone()
    };
    for (type_alias, field_name) in [
        ("mediaServerConnection", "id"),
        ("defaultLibraryGrant", "libraryId"),
        ("mediaServerUserGroup", "connectionId"),
    ] {
        let field = output_field(type_alias, field_name);
        assert_eq!(
            field["type"]["kind"], "NON_NULL",
            "{type_alias}.{field_name}"
        );
        assert_eq!(
            field["type"]["ofType"]["name"], "ID",
            "{type_alias}.{field_name}"
        );
    }
    for field_name in ["createdAt", "updatedAt"] {
        let field = output_field("mediaServerConnection", field_name);
        assert_eq!(field["type"]["kind"], "NON_NULL", "{field_name}");
        assert_eq!(field["type"]["ofType"]["name"], "DateTime", "{field_name}");
    }
    for (type_alias, field_name) in [
        ("defaultLibraryGrantInput", "libraryId"),
        ("updateMediaServerConnectionInput", "id"),
    ] {
        let field = input_field(type_alias, field_name);
        assert_eq!(
            field["type"]["kind"], "NON_NULL",
            "{type_alias}.{field_name}"
        );
        assert_eq!(
            field["type"]["ofType"]["name"], "ID",
            "{type_alias}.{field_name}"
        );
    }

    let payload_fields: Vec<&str> = body["data"]["deletePayload"]["fields"]
        .as_array()
        .expect("DeleteMediaServerConnectionPayload should expose fields")
        .iter()
        .filter_map(|field| field["name"].as_str())
        .collect();
    assert_eq!(payload_fields, vec!["id"]);
}

#[tokio::test]
async fn graphql_introspection_library_delete_uses_id_and_payload_result() {
    let ctx = TestContext::new().await;
    let body = gql(
        &ctx,
        r#"
        {
          mutationRoot: __type(name: "MutationRoot") {
            fields {
              name
              args {
                name
                type {
                  kind
                  name
                  ofType {
                    kind
                    name
                  }
                }
              }
              type {
                kind
                name
                ofType {
                  kind
                  name
                }
              }
            }
          }
          deleteInput: __type(name: "DeleteLibraryInput") { name }
          deletePayload: __type(name: "DeleteLibraryPayload") {
            fields { name }
          }
        }
        "#,
        json!({}),
    )
    .await;
    assert_no_errors(&body);

    assert!(body["data"]["deleteInput"].is_null());

    let mutation_fields = body["data"]["mutationRoot"]["fields"]
        .as_array()
        .expect("MutationRoot should expose fields");
    let delete = mutation_fields
        .iter()
        .find(|field| field["name"] == "deleteLibrary")
        .expect("deleteLibrary should exist");
    assert_eq!(delete["type"]["ofType"]["name"], "DeleteLibraryPayload");
    let id_arg = delete["args"]
        .as_array()
        .expect("deleteLibrary should expose args")
        .iter()
        .find(|arg| arg["name"] == "id")
        .expect("id arg should exist");
    assert_eq!(id_arg["type"]["kind"], "NON_NULL");
    assert_eq!(id_arg["type"]["ofType"]["name"], "ID");

    let payload_fields: Vec<&str> = body["data"]["deletePayload"]["fields"]
        .as_array()
        .expect("DeleteLibraryPayload should expose fields")
        .iter()
        .filter_map(|field| field["name"].as_str())
        .collect();
    assert_eq!(payload_fields, vec!["id", "jobRun"]);
}

#[tokio::test]
async fn graphql_introspection_media_file_delete_uses_payload_result() {
    let ctx = TestContext::new().await;
    let body = gql(
        &ctx,
        r#"
        {
          mutationRoot: __type(name: "MutationRoot") {
            fields {
              name
              args {
                name
                type {
                  kind
                  name
                  ofType {
                    kind
                    name
                  }
                }
              }
              type {
                kind
                name
                ofType {
                  kind
                  name
                }
              }
            }
          }
          deleteInput: __type(name: "DeleteMediaFileInput") {
            inputFields { name }
          }
          deletePayload: __type(name: "DeleteMediaFilePayload") {
            fields { name }
          }
        }
        "#,
        json!({}),
    )
    .await;
    assert_no_errors(&body);

    let input_fields: Vec<&str> = body["data"]["deleteInput"]["inputFields"]
        .as_array()
        .expect("DeleteMediaFileInput should remain an input object")
        .iter()
        .filter_map(|field| field["name"].as_str())
        .collect();
    assert_eq!(
        input_fields,
        vec![
            "fileId",
            "deleteFromDisk",
            "previewFingerprint",
            "typedConfirmation",
            "linkedFilmChoice",
            "linkedFilmOthers",
            "disposal",
            "stopMonitoring"
        ]
    );

    let mutation_fields = body["data"]["mutationRoot"]["fields"]
        .as_array()
        .expect("MutationRoot should expose fields");
    let delete = mutation_fields
        .iter()
        .find(|field| field["name"] == "deleteMediaFile")
        .expect("deleteMediaFile should exist");
    assert_eq!(delete["type"]["ofType"]["name"], "DeleteMediaFilePayload");

    let payload_fields: Vec<&str> = body["data"]["deletePayload"]["fields"]
        .as_array()
        .expect("DeleteMediaFilePayload should expose fields")
        .iter()
        .filter_map(|field| field["name"].as_str())
        .collect();
    assert_eq!(payload_fields, vec!["id", "jobRun"]);
}

#[tokio::test]
async fn graphql_introspection_title_delete_uses_payload_result() {
    let ctx = TestContext::new().await;
    let body = gql(
        &ctx,
        r#"
        {
          mutationRoot: __type(name: "MutationRoot") {
            fields {
              name
              args {
                name
                type {
                  kind
                  name
                  ofType {
                    kind
                    name
                  }
                }
              }
              type {
                kind
                name
                ofType {
                  kind
                  name
                }
              }
            }
          }
          deleteInput: __type(name: "DeleteTitleInput") {
            inputFields { name }
          }
          deletePayload: __type(name: "DeleteTitlePayload") {
            fields { name }
          }
        }
        "#,
        json!({}),
    )
    .await;
    assert_no_errors(&body);

    let input_fields: Vec<&str> = body["data"]["deleteInput"]["inputFields"]
        .as_array()
        .expect("DeleteTitleInput should remain an input object")
        .iter()
        .filter_map(|field| field["name"].as_str())
        .collect();
    assert_eq!(
        input_fields,
        vec![
            "titleId",
            "deleteFilesOnDisk",
            "previewFingerprint",
            "typedConfirmation",
            "linkedFilmChoice",
            "linkedFilmOthers"
        ]
    );

    let mutation_fields = body["data"]["mutationRoot"]["fields"]
        .as_array()
        .expect("MutationRoot should expose fields");
    let delete = mutation_fields
        .iter()
        .find(|field| field["name"] == "deleteTitle")
        .expect("deleteTitle should exist");
    assert_eq!(delete["type"]["ofType"]["name"], "DeleteTitlePayload");

    let payload_fields: Vec<&str> = body["data"]["deletePayload"]["fields"]
        .as_array()
        .expect("DeleteTitlePayload should expose fields")
        .iter()
        .filter_map(|field| field["name"].as_str())
        .collect();
    assert_eq!(payload_fields, vec!["id"]);
}

#[tokio::test]
async fn graphql_introspection_release_blocklist_clear_uses_id_and_payload_result() {
    let ctx = TestContext::new().await;
    let body = gql(
        &ctx,
        r#"
        {
          mutationRoot: __type(name: "MutationRoot") {
            fields {
              name
              args {
                name
                type {
                  kind
                  name
                  ofType {
                    kind
                    name
                  }
                }
              }
              type {
                kind
                name
                ofType {
                  kind
                  name
                }
              }
            }
          }
          clearInput: __type(name: "ClearTitleReleaseBlocklistEntryInput") { name }
          clearPayload: __type(name: "ClearTitleReleaseBlocklistEntryPayload") {
            fields { name }
          }
        }
        "#,
        json!({}),
    )
    .await;
    assert_no_errors(&body);

    assert!(body["data"]["clearInput"].is_null());

    let mutation_fields = body["data"]["mutationRoot"]["fields"]
        .as_array()
        .expect("MutationRoot should expose fields");
    let clear = mutation_fields
        .iter()
        .find(|field| field["name"] == "clearTitleReleaseBlocklistEntry")
        .expect("clearTitleReleaseBlocklistEntry should exist");
    assert_eq!(
        clear["type"]["ofType"]["name"],
        "ClearTitleReleaseBlocklistEntryPayload"
    );
    let id_arg = clear["args"]
        .as_array()
        .expect("clearTitleReleaseBlocklistEntry should expose args")
        .iter()
        .find(|arg| arg["name"] == "id")
        .expect("id arg should exist");
    assert_eq!(id_arg["type"]["kind"], "NON_NULL");
    assert_eq!(id_arg["type"]["ofType"]["name"], "ID");

    let payload_fields: Vec<&str> = body["data"]["clearPayload"]["fields"]
        .as_array()
        .expect("ClearTitleReleaseBlocklistEntryPayload should expose fields")
        .iter()
        .filter_map(|field| field["name"].as_str())
        .collect();
    assert_eq!(payload_fields, vec!["id"]);
}

#[tokio::test]
async fn graphql_introspection_wanted_and_pending_actions_use_id_and_payload_results() {
    let ctx = TestContext::new().await;
    let body = gql(
        &ctx,
        r#"
        {
          mutationRoot: __type(name: "MutationRoot") {
            fields {
              name
              args {
                name
                type {
                  kind
                  name
                  ofType {
                    kind
                    name
                  }
                }
              }
              type {
                kind
                name
                ofType {
                  kind
                  name
                }
              }
            }
          }
          wantedInput: __type(name: "WantedItemIdInput") { name }
          pendingInput: __type(name: "PendingReleaseActionInput") { name }
          pausePayload: __type(name: "PauseWantedItemPayload") { fields { name } }
          resumePayload: __type(name: "ResumeWantedItemPayload") { fields { name } }
          resetPayload: __type(name: "ResetWantedItemPayload") { name }
          forceGrabPayload: __type(name: "ForceGrabPendingReleasePayload") { fields { name } }
          dismissPayload: __type(name: "DismissPendingReleasePayload") { fields { name } }
        }
        "#,
        json!({}),
    )
    .await;
    assert_no_errors(&body);

    assert!(body["data"]["wantedInput"].is_null());
    assert!(body["data"]["pendingInput"].is_null());

    let mutation_fields = body["data"]["mutationRoot"]["fields"]
        .as_array()
        .expect("MutationRoot should expose fields");
    let mutation = |name: &str| {
        mutation_fields
            .iter()
            .find(|field| field["name"] == name)
            .expect("mutation field should exist")
    };
    fn id_arg(field: &Value) -> &Value {
        field["args"]
            .as_array()
            .expect("mutation should expose args")
            .iter()
            .find(|arg| arg["name"] == "id")
            .expect("id arg should exist")
    }

    for (name, payload_name) in [
        ("pauseWantedItem", "PauseWantedItemPayload"),
        ("resumeWantedItem", "ResumeWantedItemPayload"),
        ("forceGrabPendingRelease", "ForceGrabPendingReleasePayload"),
        ("dismissPendingRelease", "DismissPendingReleasePayload"),
    ] {
        let field = mutation(name);
        assert_eq!(field["type"]["ofType"]["name"], payload_name);
        assert_eq!(id_arg(field)["type"]["kind"], "NON_NULL");
        assert_eq!(id_arg(field)["type"]["ofType"]["name"], "ID");
    }

    // cutover: `resetWantedItem` and its payload were removed — the
    // interactive search job (`triggerAcquisitionSearch`) owns re-search now.
    assert!(body["data"]["resetPayload"].is_null());
    assert!(
        !mutation_fields
            .iter()
            .any(|field| field["name"] == "resetWantedItem")
    );

    for (payload, flag) in [
        ("pausePayload", ""),
        ("resumePayload", ""),
        ("forceGrabPayload", "grabbed"),
        ("dismissPayload", ""),
    ] {
        let field_names: Vec<&str> = body["data"][payload]["fields"]
            .as_array()
            .expect("action payload should expose fields")
            .iter()
            .filter_map(|field| field["name"].as_str())
            .collect();
        let expected = if flag.is_empty() {
            vec!["id"]
        } else {
            vec!["id", flag]
        };
        assert_eq!(field_names, expected);
    }
}

#[tokio::test]
async fn graphql_introspection_rule_set_delete_uses_id_and_payload_result() {
    let ctx = TestContext::new().await;
    let body = gql(
        &ctx,
        r#"
        {
          mutationRoot: __type(name: "MutationRoot") {
            fields {
              name
              args {
                name
                type {
                  kind
                  name
                  ofType {
                    kind
                    name
                  }
                }
              }
              type {
                kind
                name
                ofType {
                  kind
                  name
                }
              }
            }
          }
          deletePayload: __type(name: "DeleteRuleSetPayload") {
            fields { name }
          }
          updateInput: __type(name: "UpdateRuleSetInput") {
            inputFields { name type { kind name ofType { kind name } } }
          }
          toggleInput: __type(name: "ToggleRuleSetInput") {
            inputFields { name type { kind name ofType { kind name } } }
          }
          validateInput: __type(name: "ValidateRuleSetInput") {
            inputFields { name type { kind name ofType { kind name } } }
          }
          requiredAudioInput: __type(name: "SetTitleRequiredAudioInput") {
            inputFields { name type { kind name ofType { kind name } } }
          }
        }
        "#,
        json!({}),
    )
    .await;
    assert_no_errors(&body);

    let mutation_fields = body["data"]["mutationRoot"]["fields"]
        .as_array()
        .expect("MutationRoot should expose fields");
    let delete = mutation_fields
        .iter()
        .find(|field| field["name"] == "deleteRuleSet")
        .expect("deleteRuleSet should exist");
    assert_eq!(delete["type"]["ofType"]["name"], "DeleteRuleSetPayload");
    let id_arg = delete["args"]
        .as_array()
        .expect("deleteRuleSet should expose args")
        .iter()
        .find(|arg| arg["name"] == "id")
        .expect("id arg should exist");
    assert_eq!(id_arg["type"]["kind"], "NON_NULL");
    assert_eq!(id_arg["type"]["ofType"]["name"], "ID");

    let payload_fields: Vec<&str> = body["data"]["deletePayload"]["fields"]
        .as_array()
        .expect("DeleteRuleSetPayload should expose fields")
        .iter()
        .filter_map(|field| field["name"].as_str())
        .collect();
    assert_eq!(payload_fields, vec!["id"]);

    let input_field = |type_alias: &str, name: &str| {
        body["data"][type_alias]["inputFields"]
            .as_array()
            .unwrap_or_else(|| panic!("{type_alias} should expose input fields"))
            .iter()
            .find(|field| field["name"] == name)
            .unwrap_or_else(|| panic!("{type_alias}.{name} should exist"))
            .clone()
    };
    for (type_alias, name) in [
        ("updateInput", "id"),
        ("toggleInput", "id"),
        ("requiredAudioInput", "titleId"),
    ] {
        let field = input_field(type_alias, name);
        assert_eq!(field["type"]["kind"], "NON_NULL", "{type_alias}.{name}");
        assert_eq!(field["type"]["ofType"]["name"], "ID", "{type_alias}.{name}");
    }
    let rule_set_id = input_field("validateInput", "ruleSetId");
    assert_eq!(rule_set_id["type"]["kind"], "SCALAR");
    assert_eq!(rule_set_id["type"]["name"], "ID");
}

#[tokio::test]
async fn graphql_introspection_plugin_and_post_processing_ids_use_id_fields() {
    let ctx = TestContext::new().await;
    let body = gql(
        &ctx,
        r#"
        {
          registryPlugin: __type(name: "RegistryPluginPayload") {
            fields { name type { kind name ofType { kind name } } }
          }
          pluginInstallation: __type(name: "PluginInstallationPayload") {
            fields { name type { kind name ofType { kind name } } }
          }
          pluginInstallProgress: __type(name: "PluginInstallProgressPayload") {
            fields { name type { kind name ofType { kind name } } }
          }
          togglePluginInput: __type(name: "TogglePluginInput") {
            inputFields { name type { kind name ofType { kind name } } }
          }
          updatePostProcessingScriptInput: __type(name: "UpdatePostProcessingScriptInput") {
            inputFields { name type { kind name ofType { kind name } } }
          }
        }
        "#,
        json!({}),
    )
    .await;
    assert_no_errors(&body);

    let output_field = |type_alias: &str, name: &str| {
        body["data"][type_alias]["fields"]
            .as_array()
            .unwrap_or_else(|| panic!("{type_alias} should expose fields"))
            .iter()
            .find(|field| field["name"] == name)
            .unwrap_or_else(|| panic!("{type_alias}.{name} should exist"))
            .clone()
    };
    let input_field = |type_alias: &str, name: &str| {
        body["data"][type_alias]["inputFields"]
            .as_array()
            .unwrap_or_else(|| panic!("{type_alias} should expose input fields"))
            .iter()
            .find(|field| field["name"] == name)
            .unwrap_or_else(|| panic!("{type_alias}.{name} should exist"))
            .clone()
    };
    let assert_non_null_id = |field: serde_json::Value, label: &str| {
        assert_eq!(field["type"]["kind"], "NON_NULL", "{label}");
        assert_eq!(field["type"]["ofType"]["name"], "ID", "{label}");
    };

    for (type_alias, name) in [
        ("registryPlugin", "id"),
        ("pluginInstallation", "id"),
        ("pluginInstallation", "pluginId"),
        ("pluginInstallProgress", "pluginId"),
    ] {
        assert_non_null_id(
            output_field(type_alias, name),
            &format!("{type_alias}.{name}"),
        );
    }
    for (type_alias, name) in [
        ("togglePluginInput", "pluginId"),
        ("updatePostProcessingScriptInput", "id"),
    ] {
        assert_non_null_id(
            input_field(type_alias, name),
            &format!("{type_alias}.{name}"),
        );
    }
}

#[tokio::test]
async fn graphql_introspection_backup_actions_use_inputs_and_payload_results() {
    let ctx = TestContext::new().await;
    let body = gql(
        &ctx,
        r#"
        {
          mutationRoot: __type(name: "MutationRoot") {
            fields {
              name
              args {
                name
                type {
                  kind
                  name
                  ofType {
                    kind
                    name
                  }
                }
              }
              type {
                kind
                name
                ofType {
                  kind
                  name
                }
              }
            }
          }
          createInput: __type(name: "CreateBackupInput") {
            inputFields { name type { kind name ofType { kind name } } }
          }
          prepareInput: __type(name: "PrepareBackupDownloadInput") {
            inputFields { name type { kind name ofType { kind name } } }
          }
          deleteInput: __type(name: "DeleteBackupInput") {
            inputFields { name type { kind name ofType { kind name } } }
          }
          deletePayload: __type(name: "DeleteBackupPayload") {
            fields { name }
          }
        }
        "#,
        json!({}),
    )
    .await;
    assert_no_errors(&body);

    let mutation_fields = body["data"]["mutationRoot"]["fields"]
        .as_array()
        .expect("MutationRoot should expose fields");
    let mutation = |name: &str| {
        mutation_fields
            .iter()
            .find(|field| field["name"] == name)
            .expect("mutation should exist")
    };
    let assert_input_arg = |mutation_name: &str, input_type: &str| {
        let args = mutation(mutation_name)["args"]
            .as_array()
            .expect("mutation should expose args");
        assert_eq!(args.len(), 1);
        assert_eq!(args[0]["name"], "input");
        assert_eq!(args[0]["type"]["kind"], "NON_NULL");
        assert_eq!(args[0]["type"]["ofType"]["name"], input_type);
    };
    assert_input_arg("createBackup", "CreateBackupInput");
    assert_input_arg("prepareBackupDownload", "PrepareBackupDownloadInput");
    assert_input_arg("deleteBackup", "DeleteBackupInput");

    let delete = mutation("deleteBackup");
    assert_eq!(delete["type"]["ofType"]["name"], "DeleteBackupPayload");

    let create_input_password = body["data"]["createInput"]["inputFields"]
        .as_array()
        .expect("CreateBackupInput should expose fields")
        .iter()
        .find(|field| field["name"] == "password")
        .expect("password field should exist");
    assert_eq!(create_input_password["type"]["kind"], "NON_NULL");
    assert_eq!(create_input_password["type"]["ofType"]["name"], "String");
    for (type_name, field_name) in [("prepareInput", "filename"), ("deleteInput", "filename")] {
        let filename_field = body["data"][type_name]["inputFields"]
            .as_array()
            .expect("backup filename input should expose fields")
            .iter()
            .find(|field| field["name"] == field_name)
            .expect("filename field should exist");
        assert_eq!(filename_field["type"]["kind"], "NON_NULL");
        assert_eq!(filename_field["type"]["ofType"]["name"], "String");
    }

    let payload_fields: Vec<&str> = body["data"]["deletePayload"]["fields"]
        .as_array()
        .expect("DeleteBackupPayload should expose fields")
        .iter()
        .filter_map(|field| field["name"].as_str())
        .collect();
    assert_eq!(payload_fields, vec!["filename", "deleted"]);
}

#[tokio::test]
async fn graphql_introspection_subtitle_actions_use_payload_results() {
    let ctx = TestContext::new().await;
    let body = gql(
        &ctx,
        r#"
        {
          mutationRoot: __type(name: "MutationRoot") {
            fields {
              name
              type {
                kind
                name
                ofType {
                  kind
                  name
                }
              }
            }
          }
          searchInput: __type(name: "SearchSubtitlesInput") {
            inputFields { name type { kind name ofType { kind name } } }
          }
          searchPayload: __type(name: "SubtitleSearchPayload") {
            fields { name type { kind name ofType { kind name } } }
          }
          searchResult: __type(name: "SubtitleSearchResult") {
            fields { name type { kind name ofType { kind name } } }
          }
          searchStatus: __type(name: "SubtitleSearchStatus") {
            kind
            enumValues { name }
          }
          downloadInput: __type(name: "DownloadSubtitleInput") {
            inputFields { name type { kind name ofType { kind name } } }
          }
          deleteInput: __type(name: "DeleteExternalSubtitleInput") {
            inputFields { name type { kind name ofType { kind name } } }
          }
          blocklistInput: __type(name: "BlocklistExternalSubtitleInput") {
            inputFields { name type { kind name ofType { kind name } } }
          }
          updateProviderInput: __type(name: "UpdateSubtitleProviderConfigInput") {
            inputFields { name type { kind name ofType { kind name } } }
          }
          testProviderInput: __type(name: "TestSubtitleProviderConnectionInput") {
            inputFields { name type { kind name ofType { kind name } } }
          }
          downloadPayload: __type(name: "DownloadSubtitlePayload") {
            fields { name type { kind name ofType { kind name } } }
          }
          deletePayload: __type(name: "DeleteExternalSubtitlePayload") {
            fields { name type { kind name ofType { kind name } } }
          }
          blocklistPayload: __type(name: "BlocklistExternalSubtitlePayload") {
            fields { name type { kind name ofType { kind name } } }
          }
          subtitleProviderConfig: __type(name: "SubtitleProviderConfigPayload") {
            fields { name type { kind name ofType { kind name } } }
          }
          externalSubtitlePayload: __type(name: "ExternalSubtitlePayload") {
            fields { name type { kind name ofType { kind name } } }
          }
          externalSubtitleBlocklistEntryPayload: __type(name: "ExternalSubtitleBlocklistEntryPayload") {
            fields { name type { kind name ofType { kind name } } }
          }
        }
        "#,
        json!({}),
    )
    .await;
    assert_no_errors(&body);

    let mutation_fields = body["data"]["mutationRoot"]["fields"]
        .as_array()
        .expect("MutationRoot should expose fields");
    let mutation = |name: &str| {
        mutation_fields
            .iter()
            .find(|field| field["name"] == name)
            .expect("mutation field should exist")
    };
    let input_field = |type_alias: &str, field_name: &str| {
        body["data"][type_alias]["inputFields"]
            .as_array()
            .unwrap_or_else(|| panic!("{type_alias} should expose input fields"))
            .iter()
            .find(|field| field["name"] == field_name)
            .unwrap_or_else(|| panic!("{type_alias}.{field_name} should exist"))
            .clone()
    };
    let assert_input_non_null = |type_alias: &str, field_name: &str, scalar_name: &str| {
        let field = input_field(type_alias, field_name);
        assert_eq!(
            field["type"]["kind"], "NON_NULL",
            "{type_alias}.{field_name}"
        );
        assert_eq!(
            field["type"]["ofType"]["name"], scalar_name,
            "{type_alias}.{field_name}"
        );
    };
    let assert_input_optional = |type_alias: &str, field_name: &str, scalar_name: &str| {
        let field = input_field(type_alias, field_name);
        assert_eq!(field["type"]["kind"], "SCALAR", "{type_alias}.{field_name}");
        assert_eq!(
            field["type"]["name"], scalar_name,
            "{type_alias}.{field_name}"
        );
    };
    let payload_field = |type_alias: &str, field_name: &str| {
        body["data"][type_alias]["fields"]
            .as_array()
            .unwrap_or_else(|| panic!("{type_alias} should expose fields"))
            .iter()
            .find(|field| field["name"] == field_name)
            .unwrap_or_else(|| panic!("{type_alias}.{field_name} should exist"))
            .clone()
    };
    let assert_payload_non_null = |type_alias: &str, field_name: &str, scalar_name: &str| {
        let field = payload_field(type_alias, field_name);
        assert_eq!(
            field["type"]["kind"], "NON_NULL",
            "{type_alias}.{field_name}"
        );
        assert_eq!(
            field["type"]["ofType"]["name"], scalar_name,
            "{type_alias}.{field_name}"
        );
    };
    let assert_payload_optional = |type_alias: &str, field_name: &str, scalar_name: &str| {
        let field = payload_field(type_alias, field_name);
        assert_eq!(field["type"]["kind"], "SCALAR", "{type_alias}.{field_name}");
        assert_eq!(
            field["type"]["name"], scalar_name,
            "{type_alias}.{field_name}"
        );
    };

    assert_input_non_null("searchInput", "mediaFileId", "ID");
    // Optional: the server resolves the administrator's preferred language when
    // the caller does not name one, so the modal opens with a single call.
    assert_input_optional("searchInput", "language", "String");
    assert_payload_non_null("searchResult", "score", "Int");
    assert_payload_non_null("searchResult", "scorePercent", "Int");

    // `searchSubtitles` answers with a status-bearing payload, not a bare list.
    assert_eq!(
        mutation("searchSubtitles")["type"]["ofType"]["name"],
        "SubtitleSearchPayload"
    );
    let search_payload_fields: Vec<&str> = body["data"]["searchPayload"]["fields"]
        .as_array()
        .expect("SubtitleSearchPayload should expose fields")
        .iter()
        .filter_map(|field| field["name"].as_str())
        .collect();
    assert_eq!(
        search_payload_fields,
        vec!["status", "language", "availableLanguages", "results"]
    );
    assert_payload_non_null("searchPayload", "language", "String");
    let search_status = payload_field("searchPayload", "status");
    assert_eq!(search_status["type"]["kind"], "NON_NULL");
    assert_eq!(
        search_status["type"]["ofType"]["name"],
        "SubtitleSearchStatus"
    );
    assert_eq!(body["data"]["searchStatus"]["kind"], "ENUM");
    let status_values: Vec<&str> = body["data"]["searchStatus"]["enumValues"]
        .as_array()
        .expect("SubtitleSearchStatus should expose values")
        .iter()
        .filter_map(|value| value["name"].as_str())
        .collect();
    assert_eq!(
        status_values,
        vec!["READY", "NO_PROVIDERS", "PROVIDER_UNAVAILABLE", "DISABLED"]
    );
    assert_input_non_null("downloadInput", "mediaFileId", "ID");
    assert_input_non_null("downloadInput", "providerFileId", "String");
    assert_input_non_null("downloadInput", "language", "String");
    assert_input_non_null("deleteInput", "externalSubtitleId", "ID");
    assert_input_non_null("blocklistInput", "externalSubtitleId", "ID");
    assert_input_non_null("updateProviderInput", "id", "ID");
    assert_input_optional("testProviderInput", "id", "ID");

    for (name, payload_name) in [
        ("downloadSubtitle", "DownloadSubtitlePayload"),
        ("deleteExternalSubtitle", "DeleteExternalSubtitlePayload"),
        (
            "blocklistExternalSubtitle",
            "BlocklistExternalSubtitlePayload",
        ),
    ] {
        assert_eq!(mutation(name)["type"]["ofType"]["name"], payload_name);
    }

    let download_fields: Vec<&str> = body["data"]["downloadPayload"]["fields"]
        .as_array()
        .expect("DownloadSubtitlePayload should expose fields")
        .iter()
        .filter_map(|field| field["name"].as_str())
        .collect();
    assert_eq!(
        download_fields,
        vec!["mediaFileId", "providerFileId", "downloaded"]
    );
    assert_payload_non_null("downloadPayload", "mediaFileId", "ID");
    assert_payload_non_null("downloadPayload", "providerFileId", "String");
    assert_payload_non_null("downloadPayload", "downloaded", "Boolean");

    let delete_fields: Vec<&str> = body["data"]["deletePayload"]["fields"]
        .as_array()
        .expect("DeleteExternalSubtitlePayload should expose fields")
        .iter()
        .filter_map(|field| field["name"].as_str())
        .collect();
    assert_eq!(delete_fields, vec!["id", "deleted"]);
    assert_payload_non_null("deletePayload", "id", "ID");
    assert_payload_non_null("deletePayload", "deleted", "Boolean");

    let blocklist_fields: Vec<&str> = body["data"]["blocklistPayload"]["fields"]
        .as_array()
        .expect("BlocklistExternalSubtitlePayload should expose fields")
        .iter()
        .filter_map(|field| field["name"].as_str())
        .collect();
    assert_eq!(blocklist_fields, vec!["id", "blocklisted"]);
    assert_payload_non_null("blocklistPayload", "id", "ID");
    assert_payload_non_null("blocklistPayload", "blocklisted", "Boolean");

    assert_payload_non_null("subtitleProviderConfig", "id", "ID");

    for field_name in ["id", "mediaFileId", "titleId"] {
        assert_payload_non_null("externalSubtitlePayload", field_name, "ID");
    }
    assert_payload_optional("externalSubtitlePayload", "episodeId", "ID");
    assert_payload_optional("externalSubtitlePayload", "providerFileId", "String");
    assert_payload_optional("externalSubtitlePayload", "score", "Int");
    assert_payload_optional("externalSubtitlePayload", "scorePercent", "Int");

    for field_name in ["id", "mediaFileId"] {
        assert_payload_non_null("externalSubtitleBlocklistEntryPayload", field_name, "ID");
    }
    assert_payload_non_null(
        "externalSubtitleBlocklistEntryPayload",
        "providerFileId",
        "String",
    );
}

#[tokio::test]
async fn graphql_introspection_title_acquisition_inputs_use_id_fields() {
    let ctx = TestContext::new().await;
    let body = gql(
        &ctx,
        r#"
        {
          searchReleases: __type(name: "SearchReleasesInput") { inputFields { name type { ...TypeRef } } }
          queueDownload: __type(name: "QueueDownloadInput") { inputFields { name type { ...TypeRef } } }
          queueBestRelease: __type(name: "QueueBestReleaseInput") { inputFields { name type { ...TypeRef } } }
          queueDownloadScope: __type(name: "QueueDownloadScopeInput") { inputFields { name type { ...TypeRef } } }
          retryImport: __type(name: "RetryImportInput") { inputFields { name type { ...TypeRef } } }
          ignoreTrackedDownload: __type(name: "IgnoreTrackedDownloadInput") { inputFields { name type { ...TypeRef } } }
          markTrackedDownloadFailed: __type(name: "MarkTrackedDownloadFailedInput") { inputFields { name type { ...TypeRef } } }
          retryTrackedDownloadImport: __type(name: "RetryTrackedDownloadImportInput") { inputFields { name type { ...TypeRef } } }
          assignTrackedDownloadTitle: __type(name: "AssignTrackedDownloadTitleInput") { inputFields { name type { ...TypeRef } } }
          resolvePendingImport: __type(name: "ResolvePendingImportInput") { inputFields { name type { ...TypeRef } } }
          bindPendingImport: __type(name: "BindPendingImportInput") { inputFields { name type { ...TypeRef } } }
          triggerAcquisitionSearch: __type(name: "TriggerAcquisitionSearchInput") { inputFields { name type { ...TypeRef } } }
          triggerWantedSearch: __type(name: "TriggerWantedSearchInput") { name }
          triggerTitleWantedSearch: __type(name: "TriggerTitleWantedSearchInput") { name }
          triggerSeasonWantedSearch: __type(name: "TriggerSeasonWantedSearchInput") { name }
          deleteTitle: __type(name: "DeleteTitleInput") { inputFields { name type { ...TypeRef } } }
          deleteTitlesItem: __type(name: "DeleteTitlesItemInput") { inputFields { name type { ...TypeRef } } }
          deleteTitlesPreview: __type(name: "DeleteTitlesPreviewInput") { inputFields { name type { ...TypeRef } } }
          deleteEpisodeFiles: __type(name: "DeleteEpisodeFilesInput") { inputFields { name type { ...TypeRef } } }
          deleteEpisodeFilesPreview: __type(name: "DeleteEpisodeFilesPreviewInput") { inputFields { name type { ...TypeRef } } }
          setTitleMonitored: __type(name: "SetTitleMonitoredInput") { inputFields { name type { ...TypeRef } } }
          updateTitle: __type(name: "UpdateTitleInput") { inputFields { name type { ...TypeRef } } }
          setPrimaryMovieFile: __type(name: "SetPrimaryMovieFileInput") { inputFields { name type { ...TypeRef } } }
          fixTitleMatch: __type(name: "FixTitleMatchInput") { inputFields { name type { ...TypeRef } } }
          setCollectionMonitored: __type(name: "SetCollectionMonitoredInput") { inputFields { name type { ...TypeRef } } }
          setEpisodeMonitored: __type(name: "SetEpisodeMonitoredInput") { inputFields { name type { ...TypeRef } } }
          setEpisodesMonitored: __type(name: "SetEpisodesMonitoredInput") { inputFields { name type { ...TypeRef } } }
          setSeriesMovieMonitored: __type(name: "SetSeriesMovieMonitoredInput") { inputFields { name type { ...TypeRef } } }
          deleteMediaFile: __type(name: "DeleteMediaFileInput") { inputFields { name type { ...TypeRef } } }
          reassignEpisodeFile: __type(name: "ReassignEpisodeFileInput") { inputFields { name type { ...TypeRef } } }
          manualImportCandidateMapping: __type(name: "ManualImportCandidateMappingInput") { inputFields(includeDeprecated: true) { name type { ...TypeRef } } }
          beginManualImportSelection: __type(name: "BeginManualImportSelectionInput") { inputFields { name type { ...TypeRef } } }
          queueManualImport: __type(name: "QueueManualImportInput") { inputFields { name type { ...TypeRef } } }
          pauseDownload: __type(name: "PauseDownloadInput") { inputFields { name type { ...TypeRef } } }
          resumeDownload: __type(name: "ResumeDownloadInput") { inputFields { name type { ...TypeRef } } }
          deleteDownload: __type(name: "DeleteDownloadInput") { inputFields { name type { ...TypeRef } } }
          mediaRenamePreview: __type(name: "MediaRenamePreviewInput") { inputFields { name type { ...TypeRef } } }
          mediaRenameApply: __type(name: "MediaRenameApplyInput") { inputFields { name type { ...TypeRef } } }
        }

        fragment TypeRef on __Type {
          kind
          name
          ofType {
            kind
            name
            ofType {
              kind
              name
              ofType {
                kind
                name
              }
            }
          }
        }
        "#,
        json!({}),
    )
    .await;
    assert_no_errors(&body);

    let input_field = |input_alias: &str, field_name: &str| {
        body["data"][input_alias]["inputFields"]
            .as_array()
            .unwrap_or_else(|| panic!("{input_alias} should expose input fields"))
            .iter()
            .find(|field| field["name"] == field_name)
            .unwrap_or_else(|| panic!("{input_alias}.{field_name} should exist"))
            .clone()
    };
    let assert_non_null_id = |input_alias: &str, field_name: &str| {
        let field = input_field(input_alias, field_name);
        assert_eq!(
            field["type"]["kind"], "NON_NULL",
            "{input_alias}.{field_name}"
        );
        assert_eq!(
            field["type"]["ofType"]["name"], "ID",
            "{input_alias}.{field_name}"
        );
    };
    let assert_nullable_id = |input_alias: &str, field_name: &str| {
        let field = input_field(input_alias, field_name);
        assert_eq!(
            field["type"]["kind"], "SCALAR",
            "{input_alias}.{field_name}"
        );
        assert_eq!(field["type"]["name"], "ID", "{input_alias}.{field_name}");
    };
    let assert_non_null_id_list = |input_alias: &str, field_name: &str| {
        let field = input_field(input_alias, field_name);
        assert_eq!(
            field["type"]["kind"], "NON_NULL",
            "{input_alias}.{field_name}"
        );
        assert_eq!(
            field["type"]["ofType"]["kind"], "LIST",
            "{input_alias}.{field_name}"
        );
        assert_eq!(
            field["type"]["ofType"]["ofType"]["kind"], "NON_NULL",
            "{input_alias}.{field_name}"
        );
        assert_eq!(
            field["type"]["ofType"]["ofType"]["ofType"]["name"], "ID",
            "{input_alias}.{field_name}"
        );
    };
    let assert_nullable_id_list = |input_alias: &str, field_name: &str| {
        let field = input_field(input_alias, field_name);
        assert_eq!(field["type"]["kind"], "LIST", "{input_alias}.{field_name}");
        assert_eq!(
            field["type"]["ofType"]["kind"], "NON_NULL",
            "{input_alias}.{field_name}"
        );
        assert_eq!(
            field["type"]["ofType"]["ofType"]["name"], "ID",
            "{input_alias}.{field_name}"
        );
    };

    for (input_alias, field_name) in [
        ("queueDownload", "titleId"),
        ("queueBestRelease", "titleId"),
        ("retryImport", "importId"),
        ("assignTrackedDownloadTitle", "titleId"),
        ("resolvePendingImport", "pendingImportId"),
        ("bindPendingImport", "pendingImportId"),
        ("deleteTitle", "titleId"),
        ("deleteTitlesItem", "titleId"),
        ("setTitleMonitored", "titleId"),
        ("updateTitle", "titleId"),
        ("setPrimaryMovieFile", "titleId"),
        ("setPrimaryMovieFile", "fileId"),
        ("fixTitleMatch", "titleId"),
        ("setCollectionMonitored", "collectionId"),
        ("setEpisodeMonitored", "episodeId"),
        ("setSeriesMovieMonitored", "seriesMovieLinkId"),
        ("deleteMediaFile", "fileId"),
        ("reassignEpisodeFile", "fileId"),
        ("deleteEpisodeFiles", "titleId"),
        ("deleteEpisodeFilesPreview", "titleId"),
        ("beginManualImportSelection", "clientId"),
        ("beginManualImportSelection", "titleId"),
        ("queueManualImport", "selectionId"),
        ("mediaRenameApply", "titleId"),
    ] {
        assert_non_null_id(input_alias, field_name);
    }

    for (input_alias, field_name) in [
        // Nullable: a search names either a title or a query.
        ("searchReleases", "titleId"),
        ("searchReleases", "seriesMovieLinkId"),
        ("pauseDownload", "clientId"),
        ("resumeDownload", "clientId"),
        ("deleteDownload", "clientId"),
        ("ignoreTrackedDownload", "clientId"),
        ("markTrackedDownloadFailed", "clientId"),
        ("retryTrackedDownloadImport", "clientId"),
        ("assignTrackedDownloadTitle", "clientId"),
        ("bindPendingImport", "collectionId"),
        ("manualImportCandidateMapping", "episodeId"),
        ("manualImportCandidateMapping", "seriesMovieLinkId"),
        // Nullable: without it the file's first episode is used.
        ("setPrimaryMovieFile", "episodeId"),
        ("mediaRenamePreview", "titleId"),
        ("queueDownloadScope", "episode"),
        ("queueDownloadScope", "seriesMovie"),
        ("queueDownloadScope", "collection"),
    ] {
        assert_nullable_id(input_alias, field_name);
    }

    assert_non_null_id_list("deleteTitlesPreview", "titleIds");
    assert_non_null_id_list("setEpisodesMonitored", "episodeIds");
    assert_non_null_id_list("deleteEpisodeFiles", "episodeIds");
    assert_non_null_id_list("deleteEpisodeFilesPreview", "episodeIds");
    assert_non_null_id_list("bindPendingImport", "episodeIds");
    assert_non_null_id_list("reassignEpisodeFile", "episodeIds");
    assert_non_null_id_list("manualImportCandidateMapping", "episodeIds");
    assert_nullable_id_list("queueDownloadScope", "episodeSet");

    // The interactive search job input replaces the per-item trigger
    // inputs; its scoping ids are all optional.
    assert_nullable_id("triggerAcquisitionSearch", "titleId");
    assert_nullable_id("triggerAcquisitionSearch", "wantedItemId");
    assert_nullable_id_list("triggerAcquisitionSearch", "libraryIds");
    assert!(body["data"]["triggerWantedSearch"].is_null());
    assert!(body["data"]["triggerTitleWantedSearch"].is_null());
    assert!(body["data"]["triggerSeasonWantedSearch"].is_null());
}

#[tokio::test]
async fn graphql_introspection_external_import_finalize_uses_payload_results() {
    let ctx = TestContext::new().await;
    let body = gql(
        &ctx,
        r#"
        {
          mutationRoot: __type(name: "MutationRoot") {
            fields {
              name
              args {
                name
                type {
                  kind
                  name
                  ofType {
                    kind
                    name
                  }
                }
              }
              type {
                kind
                name
                ofType {
                  kind
                  name
                }
              }
            }
          }
          cancelInput: __type(name: "CancelExternalImportMonitorWarmupInput") { name }
          sourceWarmupInput: __type(name: "StartExternalImportArrSourceWarmupInput") {
            inputFields {
              name
              type {
                kind
                name
                ofType {
                  kind
                  name
                }
              }
            }
          }
          cancelPayload: __type(name: "CancelExternalImportMonitorWarmupPayload") {
            fields { name }
          }
          finalizePayload: __type(name: "FinalizeExternalImportPayload") {
            fields { name }
          }
        }
        "#,
        json!({}),
    )
    .await;
    assert_no_errors(&body);

    assert!(body["data"]["cancelInput"].is_null());

    let mutation_fields = body["data"]["mutationRoot"]["fields"]
        .as_array()
        .expect("MutationRoot should expose fields");
    let mutation = |name: &str| {
        mutation_fields
            .iter()
            .find(|field| field["name"] == name)
            .expect("mutation field should exist")
    };
    let mutation_arg = |field_name: &str, arg_name: &str| {
        mutation(field_name)["args"]
            .as_array()
            .unwrap_or_else(|| panic!("{field_name} should expose args"))
            .iter()
            .find(|arg| arg["name"] == arg_name)
            .unwrap_or_else(|| panic!("{field_name}.{arg_name} should exist"))
            .clone()
    };

    let start = mutation("startExternalImportArrSourceWarmup");
    assert_eq!(
        start["type"]["ofType"]["name"],
        "ExternalImportMonitorWarmupProgressPayload"
    );
    let start_input_arg = mutation_arg("startExternalImportArrSourceWarmup", "input");
    assert_eq!(start_input_arg["type"]["kind"], "NON_NULL");
    assert_eq!(
        start_input_arg["type"]["ofType"]["name"],
        "StartExternalImportArrSourceWarmupInput"
    );

    let cancel = mutation("cancelExternalImportArrSourceWarmup");
    assert_eq!(
        cancel["type"]["ofType"]["name"],
        "CancelExternalImportMonitorWarmupPayload"
    );
    let session_id_arg = mutation_arg("cancelExternalImportArrSourceWarmup", "sessionId");
    assert_eq!(session_id_arg["type"]["kind"], "NON_NULL");
    assert_eq!(session_id_arg["type"]["ofType"]["name"], "ID");

    let finalize = mutation("finalizeExternalImport");
    assert_eq!(
        finalize["type"]["ofType"]["name"],
        "FinalizeExternalImportPayload"
    );
    let finalize_input_arg = mutation_arg("finalizeExternalImport", "input");
    assert_eq!(finalize_input_arg["type"]["kind"], "NON_NULL");
    assert_eq!(
        finalize_input_arg["type"]["ofType"]["name"],
        "FinalizeExternalImportInput"
    );

    let source_warmup_fields = body["data"]["sourceWarmupInput"]["inputFields"]
        .as_array()
        .expect("StartExternalImportArrSourceWarmupInput should expose fields");
    let source_warmup_field = |name: &str| {
        source_warmup_fields
            .iter()
            .find(|field| field["name"] == name)
            .unwrap_or_else(|| {
                panic!("StartExternalImportArrSourceWarmupInput.{name} should exist")
            })
            .clone()
    };
    let kind = source_warmup_field("kind");
    assert_eq!(kind["type"]["kind"], "NON_NULL");
    assert_eq!(kind["type"]["ofType"]["name"], "ExternalArrSourceKind");
    let connection = source_warmup_field("connection");
    assert_eq!(connection["type"]["kind"], "NON_NULL");
    assert_eq!(
        connection["type"]["ofType"]["name"],
        "ExternalImportConnectionInput"
    );

    let cancel_fields: Vec<&str> = body["data"]["cancelPayload"]["fields"]
        .as_array()
        .expect("CancelExternalImportMonitorWarmupPayload should expose fields")
        .iter()
        .filter_map(|field| field["name"].as_str())
        .collect();
    assert_eq!(cancel_fields, vec!["sessionId", "canceled"]);

    let finalize_fields: Vec<&str> = body["data"]["finalizePayload"]["fields"]
        .as_array()
        .expect("FinalizeExternalImportPayload should expose fields")
        .iter()
        .filter_map(|field| field["name"].as_str())
        .collect();
    assert_eq!(
        finalize_fields,
        vec!["monitorWarmupSessionId", "finalizeSessionId", "progress"]
    );
}

fn graphql_type_leaf_name(type_value: &Value) -> Option<&str> {
    let mut current = type_value;
    loop {
        if let Some(name) = current["name"].as_str() {
            return Some(name);
        }
        current = &current["ofType"];
        if current.is_null() {
            return None;
        }
    }
}

fn introspection_names(body: &Value, type_alias: &str, field_key: &str) -> Vec<String> {
    body["data"][type_alias][field_key]
        .as_array()
        .unwrap_or_else(|| panic!("{type_alias} should expose {field_key}"))
        .iter()
        .filter_map(|field| field["name"].as_str().map(str::to_string))
        .collect()
}

fn introspection_entry<'a>(
    body: &'a Value,
    type_alias: &str,
    field_key: &str,
    name: &str,
) -> &'a Value {
    body["data"][type_alias][field_key]
        .as_array()
        .unwrap_or_else(|| panic!("{type_alias} should expose {field_key}"))
        .iter()
        .find(|field| field["name"] == name)
        .unwrap_or_else(|| panic!("{type_alias}.{name} should exist"))
}

#[tokio::test]
async fn graphql_introspection_external_import_secret_draft_api_is_typed() {
    let ctx = TestContext::new().await;
    let body = gql(
        &ctx,
        r#"
        {
          queryRoot: __type(name: "QueryRoot") {
            fields { name }
          }
          mutationRoot: __type(name: "MutationRoot") {
            fields {
              name
              args {
                name
                type {
                  kind
                  name
                  ofType {
                    kind
                    name
                    ofType {
                      kind
                      name
                    }
                  }
                }
              }
            }
          }
          saveInput: __type(name: "SaveExternalImportSetupSecretDraftInput") {
            inputFields {
              name
              type {
                kind
                name
                ofType {
                  kind
                  name
                  ofType {
                    kind
                    name
                    ofType {
                      kind
                      name
                    }
                  }
                }
              }
            }
          }
          instanceInput: __type(name: "ExternalImportSetupInstanceApiKeyInput") {
            inputFields { name }
          }
          draftPayload: __type(name: "ExternalImportSetupSecretDraftPayload") {
            fields { name }
          }
          statusPayload: __type(name: "ExternalImportSetupSecretDraftStatusPayload") {
            fields { name }
          }
          savePayload: __type(name: "SaveExternalImportSetupSecretDraftPayload") {
            fields { name }
          }
          clearPayload: __type(name: "ClearExternalImportSetupSecretDraftPayload") {
            fields { name }
          }
          instancePayload: __type(name: "ExternalImportSetupInstanceApiKeyPayload") {
            fields { name }
          }
          apiKeyOverridePayload: __type(name: "ExternalImportSetupApiKeyOverridePayload") {
            fields { name }
          }
          passwordOverridePayload: __type(name: "ExternalImportSetupPasswordOverridePayload") {
            fields { name }
          }
        }
        "#,
        json!({}),
    )
    .await;
    assert_no_errors(&body);

    let query_names = introspection_names(&body, "queryRoot", "fields");
    assert!(query_names.contains(&"externalImportSetupSecretDraft".to_string()));
    assert!(query_names.contains(&"externalImportSetupSecretDraftStatus".to_string()));

    let mutation_names = introspection_names(&body, "mutationRoot", "fields");
    assert!(mutation_names.contains(&"saveExternalImportSetupSecretDraft".to_string()));
    assert!(mutation_names.contains(&"clearExternalImportSetupSecretDraft".to_string()));

    let save_mutation = introspection_entry(
        &body,
        "mutationRoot",
        "fields",
        "saveExternalImportSetupSecretDraft",
    );
    let save_input_arg = save_mutation["args"]
        .as_array()
        .expect("save mutation args")
        .iter()
        .find(|arg| arg["name"] == "input")
        .expect("save input arg");
    assert_eq!(
        graphql_type_leaf_name(&save_input_arg["type"]),
        Some("SaveExternalImportSetupSecretDraftInput")
    );

    let clear_mutation = introspection_entry(
        &body,
        "mutationRoot",
        "fields",
        "clearExternalImportSetupSecretDraft",
    );
    assert!(
        clear_mutation["args"]
            .as_array()
            .expect("clear mutation args")
            .is_empty()
    );

    assert_eq!(
        introspection_names(&body, "saveInput", "inputFields"),
        vec![
            "instanceApiKeys",
            "downloadClientApiKeyOverrides",
            "downloadClientPasswordOverrides",
            "indexerApiKeyOverrides",
        ]
    );
    for (field_name, expected_item_type) in [
        ("instanceApiKeys", "ExternalImportSetupInstanceApiKeyInput"),
        (
            "downloadClientApiKeyOverrides",
            "DownloadClientApiKeyOverrideInput",
        ),
        (
            "downloadClientPasswordOverrides",
            "DownloadClientPasswordOverrideInput",
        ),
        ("indexerApiKeyOverrides", "IndexerApiKeyOverrideInput"),
    ] {
        let field = introspection_entry(&body, "saveInput", "inputFields", field_name);
        assert_eq!(field["type"]["kind"], "NON_NULL", "{field}");
        assert_eq!(field["type"]["ofType"]["kind"], "LIST", "{field}");
        assert_eq!(
            graphql_type_leaf_name(&field["type"]),
            Some(expected_item_type)
        );
    }

    assert_eq!(
        introspection_names(&body, "instanceInput", "inputFields"),
        vec!["instanceId", "kind", "apiKey"]
    );
    assert_eq!(
        introspection_names(&body, "draftPayload", "fields"),
        vec![
            "instanceApiKeys",
            "downloadClientApiKeyOverrides",
            "downloadClientPasswordOverrides",
            "indexerApiKeyOverrides",
            "updatedAt",
        ]
    );
    assert_eq!(
        introspection_names(&body, "statusPayload", "fields"),
        vec!["hasDraft", "ownedByCurrentUser", "updatedAt"]
    );
    assert_eq!(
        introspection_names(&body, "savePayload", "fields"),
        vec!["overwroteAnotherUserDraft", "updatedAt"]
    );
    assert_eq!(
        introspection_names(&body, "clearPayload", "fields"),
        vec!["cleared"]
    );
    assert_eq!(
        introspection_names(&body, "instancePayload", "fields"),
        vec!["instanceId", "kind", "apiKey"]
    );
    assert_eq!(
        introspection_names(&body, "apiKeyOverridePayload", "fields"),
        vec!["dedupKey", "apiKey"]
    );
    assert_eq!(
        introspection_names(&body, "passwordOverridePayload", "fields"),
        vec!["dedupKey", "password"]
    );

    for type_alias in [
        "saveInput",
        "instanceInput",
        "draftPayload",
        "statusPayload",
        "savePayload",
        "clearPayload",
        "instancePayload",
        "apiKeyOverridePayload",
        "passwordOverridePayload",
    ] {
        let names = if body["data"][type_alias]["inputFields"].is_array() {
            introspection_names(&body, type_alias, "inputFields")
        } else {
            introspection_names(&body, type_alias, "fields")
        };
        for name in names {
            assert_ne!(
                name, "draftJson",
                "{type_alias} should not expose draftJson"
            );
            assert!(
                !name.to_ascii_lowercase().contains("json"),
                "{type_alias}.{name} should not expose opaque JSON fields"
            );
        }
    }
}

#[tokio::test]
async fn graphql_introspection_external_import_does_not_project_api_keys() {
    let ctx = TestContext::new().await;
    let body = gql(
        &ctx,
        r#"
        {
          downloadClient: __type(name: "ExternalImportDownloadClientPayload") {
            fields {
              name
              type {
                kind
                name
                ofType {
                  kind
                  name
                  ofType {
                    kind
                    name
                    ofType {
                      kind
                      name
                    }
                  }
                }
              }
            }
          }
          indexer: __type(name: "ExternalImportIndexerPayload") {
            fields {
              name
              type {
                kind
                name
                ofType {
                  kind
                  name
                  ofType {
                    kind
                    name
                    ofType {
                      kind
                      name
                    }
                  }
                }
              }
            }
          }
        }
        "#,
        json!({}),
    )
    .await;
    assert_no_errors(&body);

    let fields = |type_alias: &str| {
        body["data"][type_alias]["fields"]
            .as_array()
            .unwrap_or_else(|| panic!("{type_alias} should expose fields"))
    };
    let field = |type_alias: &str, name: &str| {
        fields(type_alias)
            .iter()
            .find(|field| field["name"] == name)
            .unwrap_or_else(|| panic!("{type_alias}.{name} should exist"))
            .clone()
    };
    for type_alias in ["downloadClient", "indexer"] {
        let names: Vec<&str> = fields(type_alias)
            .iter()
            .filter_map(|field| field["name"].as_str())
            .collect();
        assert!(
            !names.contains(&"apiKey"),
            "{type_alias} should not project API keys"
        );
        let api_key_present = field(type_alias, "apiKeyPresent");
        assert_eq!(
            api_key_present["type"]["kind"], "NON_NULL",
            "{type_alias}.apiKeyPresent"
        );
        assert_eq!(
            api_key_present["type"]["ofType"]["name"], "Boolean",
            "{type_alias}.apiKeyPresent"
        );
        let source_keys = field(type_alias, "sourceKeys");
        assert_eq!(
            source_keys["type"]["kind"], "NON_NULL",
            "{type_alias}.sourceKeys"
        );
        assert_eq!(
            source_keys["type"]["ofType"]["kind"], "LIST",
            "{type_alias}.sourceKeys"
        );
        assert_eq!(
            source_keys["type"]["ofType"]["ofType"]["kind"], "NON_NULL",
            "{type_alias}.sourceKeys"
        );
        assert_eq!(
            source_keys["type"]["ofType"]["ofType"]["ofType"]["name"], "String",
            "{type_alias}.sourceKeys"
        );
    }
}

#[tokio::test]
async fn graphql_introspection_external_import_warmup_uses_session_ids() {
    let ctx = TestContext::new().await;
    let body = gql(
        &ctx,
        r#"
        {
          queryRoot: __type(name: "QueryRoot") {
            fields(includeDeprecated: true) {
              name
              args {
                name
                type {
                  kind
                  name
                  ofType {
                    kind
                    name
                    ofType {
                      kind
                      name
                      ofType {
                        kind
                        name
                      }
                    }
                  }
                }
              }
            }
          }
          subscriptionRoot: __type(name: "SubscriptionRoot") {
            fields { name args { name type { kind name ofType { kind name } } } }
          }
          previewInput: __type(name: "PreviewExternalImportInput") {
            inputFields {
              name
              type {
                kind
                name
                ofType {
                  kind
                  name
                  ofType {
                    kind
                    name
                    ofType {
                      kind
                      name
                    }
                  }
                }
              }
            }
          }
          executeInput: __type(name: "ExecuteExternalImportInput") {
            inputFields {
              name
              type {
                kind
                name
                ofType {
                  kind
                  name
                  ofType {
                    kind
                    name
                    ofType {
                      kind
                      name
                    }
                  }
                }
              }
            }
          }
          finalizeInput: __type(name: "FinalizeExternalImportInput") {
            inputFields {
              name
              type {
                kind
                name
                ofType {
                  kind
                  name
                  ofType {
                    kind
                    name
                    ofType {
                      kind
                      name
                    }
                  }
                }
              }
            }
          }
          aggregateProgressInput: __type(name: "ExternalImportAggregateWarmupProgressInput") {
            inputFields {
              name
              type {
                kind
                name
                ofType {
                  kind
                  name
                  ofType {
                    kind
                    name
                    ofType {
                      kind
                      name
                    }
                  }
                }
              }
            }
          }
          mappingInput: __type(name: "ExternalImportSourceLibraryMappingInput") {
            inputFields {
              name
              type {
                kind
                name
                ofType {
                  kind
                  name
                  ofType {
                    kind
                    name
                    ofType {
                      kind
                      name
                    }
                  }
                }
              }
            }
          }
          progressPayload: __type(name: "ExternalImportMonitorWarmupProgressPayload") {
            fields { name type { kind name ofType { kind name } } }
          }
          aggregateProgressPayload: __type(name: "ExternalImportAggregateWarmupProgressPayload") {
            fields { name type { kind name ofType { kind name } } }
          }
        }
        "#,
        json!({}),
    )
    .await;
    assert_no_errors(&body);

    let root_arg = |root_alias: &str, field_name: &str, arg_name: &str| {
        body["data"][root_alias]["fields"]
            .as_array()
            .unwrap_or_else(|| panic!("{root_alias} should expose fields"))
            .iter()
            .find(|field| field["name"] == field_name)
            .unwrap_or_else(|| panic!("{field_name} should exist"))["args"]
            .as_array()
            .expect("field should expose args")
            .iter()
            .find(|arg| arg["name"] == arg_name)
            .unwrap_or_else(|| panic!("{field_name}.{arg_name} should exist"))
            .clone()
    };
    let root_has_field = |root_alias: &str, field_name: &str| {
        body["data"][root_alias]["fields"]
            .as_array()
            .unwrap_or_else(|| panic!("{root_alias} should expose fields"))
            .iter()
            .any(|field| field["name"] == field_name)
    };
    assert!(
        !root_has_field("queryRoot", "externalImportMonitorWarmupStatus"),
        "legacy externalImportMonitorWarmupStatus query should not exist"
    );
    // externalImportArrSourceWarmupStatus is deprecated (superseded by the
    // kind-neutral externalImportWarmupStatus) but must keep its contract
    // until removal — hence includeDeprecated: true on the queryRoot fields.
    for (root_alias, field_name) in [
        ("queryRoot", "externalImportArrSourceWarmupStatus"),
        ("queryRoot", "externalImportWarmupStatus"),
        ("subscriptionRoot", "externalImportMonitorWarmupProgress"),
    ] {
        let arg = root_arg(root_alias, field_name, "sessionId");
        assert_eq!(arg["type"]["kind"], "NON_NULL", "{field_name}");
        assert_eq!(arg["type"]["ofType"]["name"], "ID", "{field_name}");
    }

    let aggregate_arg = root_arg(
        "queryRoot",
        "externalImportAggregateWarmupProgress",
        "input",
    );
    assert_eq!(aggregate_arg["type"]["kind"], "NON_NULL");
    assert_eq!(
        aggregate_arg["type"]["ofType"]["name"],
        "ExternalImportAggregateWarmupProgressInput"
    );

    let input_field = |type_alias: &str, field_name: &str| {
        body["data"][type_alias]["inputFields"]
            .as_array()
            .unwrap_or_else(|| panic!("{type_alias} should expose input fields"))
            .iter()
            .find(|field| field["name"] == field_name)
            .unwrap_or_else(|| panic!("{type_alias}.{field_name} should exist"))
            .clone()
    };
    let assert_non_null_id = |field: Value, label: &str| {
        assert_eq!(field["type"]["kind"], "NON_NULL", "{label}");
        assert_eq!(field["type"]["ofType"]["name"], "ID", "{label}");
    };
    let assert_non_null_string = |field: Value, label: &str| {
        assert_eq!(field["type"]["kind"], "NON_NULL", "{label}");
        assert_eq!(field["type"]["ofType"]["name"], "String", "{label}");
    };
    let assert_non_null_named = |field: Value, label: &str, name: &str| {
        assert_eq!(field["type"]["kind"], "NON_NULL", "{label}");
        assert_eq!(field["type"]["ofType"]["name"], name, "{label}");
    };
    let assert_non_null_list = |field: Value, label: &str, item_name: &str| {
        assert_eq!(field["type"]["kind"], "NON_NULL", "{label}");
        assert_eq!(field["type"]["ofType"]["kind"], "LIST", "{label}");
        assert_eq!(
            field["type"]["ofType"]["ofType"]["kind"], "NON_NULL",
            "{label}"
        );
        assert_eq!(
            field["type"]["ofType"]["ofType"]["ofType"]["name"], item_name,
            "{label}"
        );
    };
    // Nullable (manual-root) fields surface the named type directly, not wrapped
    // in NON_NULL.
    let assert_nullable_named = |field: Value, label: &str, kind: &str, name: &str| {
        assert_eq!(field["type"]["kind"], kind, "{label}");
        assert_eq!(field["type"]["name"], name, "{label}");
    };

    for type_alias in [
        "previewInput",
        "executeInput",
        "finalizeInput",
        "aggregateProgressInput",
    ] {
        assert_non_null_list(
            input_field(type_alias, "sourceWarmupSessionIds"),
            &format!("{type_alias}.sourceWarmupSessionIds"),
            "ID",
        );
    }
    assert_non_null_list(
        input_field("finalizeInput", "mappings"),
        "finalizeInput.mappings",
        "ExternalImportSourceLibraryMappingInput",
    );

    // Manual-root support: these three are nullable (absent for a manually
    // added root that no warmup surfaced).
    assert_nullable_named(
        input_field("mappingInput", "sourceWarmupSessionId"),
        "mappingInput.sourceWarmupSessionId",
        "SCALAR",
        "ID",
    );
    assert_nullable_named(
        input_field("mappingInput", "sourceKey"),
        "mappingInput.sourceKey",
        "SCALAR",
        "String",
    );
    assert_nullable_named(
        input_field("mappingInput", "kind"),
        "mappingInput.kind",
        "ENUM",
        "ExternalArrSourceKind",
    );
    assert_non_null_string(
        input_field("mappingInput", "arrRootPath"),
        "mappingInput.arrRootPath",
    );
    assert_non_null_string(
        input_field("mappingInput", "scryerRootPath"),
        "mappingInput.scryerRootPath",
    );
    assert_non_null_id(
        input_field("mappingInput", "libraryId"),
        "mappingInput.libraryId",
    );
    assert_non_null_named(
        input_field("mappingInput", "facet"),
        "mappingInput.facet",
        "MediaFacetValue",
    );

    let payload_field = body["data"]["progressPayload"]["fields"]
        .as_array()
        .expect("ExternalImportMonitorWarmupProgressPayload should expose fields")
        .iter()
        .find(|field| field["name"] == "sessionId")
        .expect("sessionId should exist");
    assert_eq!(payload_field["type"]["kind"], "NON_NULL");
    assert_eq!(payload_field["type"]["ofType"]["name"], "ID");

    let aggregate_payload_fields: Vec<&str> = body["data"]["aggregateProgressPayload"]["fields"]
        .as_array()
        .expect("ExternalImportAggregateWarmupProgressPayload should expose fields")
        .iter()
        .filter_map(|field| field["name"].as_str())
        .collect();
    assert_eq!(
        aggregate_payload_fields,
        vec![
            "status",
            "titlesTotalKnown",
            "titlesFetched",
            "titlesTotal",
            "errorMessage"
        ]
    );
}

#[tokio::test]
async fn graphql_introspection_account_setup_and_settings_actions_use_semantic_payloads() {
    let ctx = TestContext::new().await;
    let body = gql(
        &ctx,
        r#"
        {
          mutationRoot: __type(name: "MutationRoot") {
            fields {
              name
              args {
                name
                type {
                  kind
                  name
                  ofType {
                    kind
                    name
                  }
                }
              }
              type {
                kind
                name
                ofType {
                  kind
                  name
                }
              }
            }
          }
          deleteQualityProfileInput: __type(name: "DeleteQualityProfileInput") { name }
          deleteDelayProfileInput: __type(name: "DeleteDelayProfileInput") { name }
          deleteUserInput: __type(name: "DeleteUserInput") { name }
          resetUserMfaInput: __type(name: "ResetUserMfaInput") { name }
          unlinkExternalAccountInput: __type(name: "UnlinkExternalAccountInput") { name }
          titleIdInput: __type(name: "TitleIdInput") { name }
          cancelLibraryScanInput: __type(name: "CancelLibraryScanInput") { name }
          ignorePendingImportInput: __type(name: "IgnorePendingImportInput") { name }
          loginWithPlexInput: __type(name: "LoginWithPlexInput") {
            inputFields { name type { kind name ofType { kind name } } }
          }
          loginWithJellyfinInput: __type(name: "LoginWithJellyfinInput") {
            inputFields { name type { kind name ofType { kind name } } }
          }
          linkPlexAccountInput: __type(name: "LinkPlexAccountInput") {
            inputFields { name type { kind name ofType { kind name } } }
          }
          linkJellyfinAccountInput: __type(name: "LinkJellyfinAccountInput") {
            inputFields { name type { kind name ofType { kind name } } }
          }
          createExternalAccountInviteInput: __type(name: "CreateExternalAccountInviteInput") {
            inputFields { name type { kind name ofType { kind name } } }
          }
          setUserPasswordInput: __type(name: "SetUserPasswordInput") {
            inputFields { name type { kind name ofType { kind name } } }
          }
          setUserAppPermissionsInput: __type(name: "SetUserAppPermissionsInput") {
            inputFields { name type { kind name ofType { kind name } } }
          }
          libraryPermissionGrantInput: __type(name: "LibraryPermissionGrantInput") {
            inputFields { name type { kind name ofType { kind name } } }
          }
          setUserLibraryPermissionsInput: __type(name: "SetUserLibraryPermissionsInput") {
            inputFields { name type { kind name ofType { kind name } } }
          }
          updateLibraryInput: __type(name: "UpdateLibraryInput") {
            inputFields { name type { kind name ofType { kind name } } }
          }
          externalAuthRuntimeConnection: __type(name: "ExternalAuthRuntimeConnectionPayload") {
            fields { name type { kind name ofType { kind name } } }
          }
          scanLibraryInput: __type(name: "ScanLibraryInput") {
            inputFields {
              name
              type {
                kind
                name
                ofType {
                  kind
                  name
                }
              }
            }
          }
          rehydrateAllMetadataInput: __type(name: "RehydrateAllMetadataInput") {
            inputFields {
              name
              type {
                kind
                name
                ofType {
                  kind
                  name
                }
              }
            }
          }
          deleteMyPasskeyPayload: __type(name: "DeleteMyPasskeyPayload") { fields { name } }
          revokeMyOauthAppPayload: __type(name: "RevokeMyOauthAppPayload") { fields { name } }
          deleteUserPayload: __type(name: "DeleteUserPayload") { fields { name } }
          unlinkExternalAccountPayload: __type(name: "UnlinkExternalAccountPayload") { fields { name } }
          clearTitleImageCachePayload: __type(name: "ClearTitleImageCachePayload") { fields { name } }
          completeSetupPayload: __type(name: "CompleteSetupPayload") { fields { name } }
          reorderDownloadClientConfigsPayload: __type(name: "ReorderDownloadClientConfigsPayload") { fields { name } }
          setTitleRequiredAudioPayload: __type(name: "SetTitleRequiredAudioPayload") { fields { name } }
          rehydrateAllMetadataPayload: __type(name: "RehydrateAllMetadataPayload") { fields { name } }
          deletePostProcessingScriptPayload: __type(name: "DeletePostProcessingScriptPayload") { fields { name } }
          triggerTitleMismatchRecoverySearchPayload: __type(name: "TriggerTitleMismatchRecoverySearchPayload") { fields { name } }
        }
        "#,
        json!({}),
    )
    .await;
    assert_no_errors(&body);

    for removed_input in [
        "deleteQualityProfileInput",
        "deleteDelayProfileInput",
        "deleteUserInput",
        "resetUserMfaInput",
        "unlinkExternalAccountInput",
        "titleIdInput",
        "cancelLibraryScanInput",
        "ignorePendingImportInput",
    ] {
        assert!(
            body["data"][removed_input].is_null(),
            "{removed_input} should be removed from the schema"
        );
    }

    let auth_input_field = |type_alias: &str, field_name: &str| {
        body["data"][type_alias]["inputFields"]
            .as_array()
            .unwrap_or_else(|| panic!("{type_alias} should expose input fields"))
            .iter()
            .find(|field| field["name"] == field_name)
            .unwrap_or_else(|| panic!("{type_alias}.{field_name} should exist"))
            .clone()
    };
    for (type_alias, field_name) in [
        ("loginWithPlexInput", "connectionId"),
        ("loginWithJellyfinInput", "connectionId"),
        ("linkPlexAccountInput", "connectionId"),
        ("linkJellyfinAccountInput", "connectionId"),
        ("createExternalAccountInviteInput", "userId"),
        ("createExternalAccountInviteInput", "connectionId"),
        ("setUserPasswordInput", "userId"),
        ("setUserAppPermissionsInput", "userId"),
        ("libraryPermissionGrantInput", "libraryId"),
        ("setUserLibraryPermissionsInput", "userId"),
        ("updateLibraryInput", "libraryId"),
    ] {
        let field = auth_input_field(type_alias, field_name);
        assert_eq!(
            field["type"]["kind"], "NON_NULL",
            "{type_alias}.{field_name}"
        );
        assert_eq!(
            field["type"]["ofType"]["name"], "ID",
            "{type_alias}.{field_name}"
        );
    }
    let runtime_connection_id = body["data"]["externalAuthRuntimeConnection"]["fields"]
        .as_array()
        .expect("ExternalAuthRuntimeConnectionPayload should expose fields")
        .iter()
        .find(|field| field["name"] == "id")
        .expect("ExternalAuthRuntimeConnectionPayload.id should exist");
    assert_eq!(runtime_connection_id["type"]["kind"], "NON_NULL");
    assert_eq!(runtime_connection_id["type"]["ofType"]["name"], "ID");

    let mutation_fields = body["data"]["mutationRoot"]["fields"]
        .as_array()
        .expect("MutationRoot should expose fields");
    let mutation = |name: &str| {
        mutation_fields
            .iter()
            .find(|field| field["name"] == name)
            .expect("mutation field should exist")
    };
    let assert_id_arg = |mutation_name: &str, arg_name: &str| {
        let field = mutation(mutation_name);
        let arg = field["args"]
            .as_array()
            .expect("mutation should expose args")
            .iter()
            .find(|arg| arg["name"] == arg_name)
            .expect("ID arg should exist");
        assert_eq!(arg["type"]["kind"], "NON_NULL");
        assert_eq!(arg["type"]["ofType"]["name"], "ID");
    };
    for (mutation_name, arg_name) in [
        ("deleteMyPasskey", "id"),
        ("revokeMyOauthApp", "grantId"),
        ("deleteUser", "id"),
        ("resetUserMfa", "id"),
        ("unlinkExternalAccount", "linkedAccountId"),
        ("deleteDelayProfile", "id"),
        ("deleteQualityProfile", "id"),
        ("deletePostProcessingScript", "id"),
        ("togglePostProcessingScript", "id"),
        ("scanTitleLibrary", "titleId"),
        ("cancelLibraryScan", "sessionId"),
        ("ignorePendingImport", "pendingImportId"),
        ("triggerTitleMismatchRecoverySearch", "titleId"),
    ] {
        assert_id_arg(mutation_name, arg_name);
    }

    let scan_library_args = mutation("scanLibrary")["args"]
        .as_array()
        .expect("scanLibrary should expose args");
    assert_eq!(scan_library_args.len(), 1);
    assert_eq!(scan_library_args[0]["name"], "input");
    assert_eq!(scan_library_args[0]["type"]["kind"], "NON_NULL");
    assert_eq!(
        scan_library_args[0]["type"]["ofType"]["name"],
        "ScanLibraryInput"
    );

    let scan_input_fields = body["data"]["scanLibraryInput"]["inputFields"]
        .as_array()
        .expect("ScanLibraryInput should expose input fields");
    let scan_input_field = |name: &str| {
        scan_input_fields
            .iter()
            .find(|field| field["name"] == name)
            .expect("ScanLibraryInput field should exist")
    };
    let library_id = scan_input_field("libraryId");
    assert_eq!(library_id["type"]["kind"], "NON_NULL");
    assert_eq!(library_id["type"]["ofType"]["name"], "ID");
    let import_warmup_session_id = scan_input_field("importWarmupSessionId");
    assert_eq!(import_warmup_session_id["type"]["name"], "ID");

    let rehydrate_args = mutation("rehydrateAllMetadata")["args"]
        .as_array()
        .expect("rehydrateAllMetadata should expose args");
    assert_eq!(rehydrate_args.len(), 1);
    assert_eq!(rehydrate_args[0]["name"], "input");
    assert_eq!(rehydrate_args[0]["type"]["kind"], "NON_NULL");
    assert_eq!(
        rehydrate_args[0]["type"]["ofType"]["name"],
        "RehydrateAllMetadataInput"
    );

    let rehydrate_input_fields = body["data"]["rehydrateAllMetadataInput"]["inputFields"]
        .as_array()
        .expect("RehydrateAllMetadataInput should expose input fields");
    assert_eq!(rehydrate_input_fields.len(), 1);
    assert_eq!(rehydrate_input_fields[0]["name"], "language");
    assert_eq!(rehydrate_input_fields[0]["type"]["kind"], "NON_NULL");
    assert_eq!(
        rehydrate_input_fields[0]["type"]["ofType"]["name"],
        "String"
    );

    for (mutation_name, payload_name) in [
        ("webauthnRegisterComplete", "PasskeySummaryPayload"),
        ("totpEnrollmentComplete", "TotpEnrollmentCompletePayload"),
        ("totpDisable", "TotpStatusPayload"),
        (
            "totpRegenerateRecoveryCodes",
            "TotpEnrollmentCompletePayload",
        ),
        ("deleteMyPasskey", "DeleteMyPasskeyPayload"),
        ("revokeMyOauthApp", "RevokeMyOauthAppPayload"),
        ("deleteUser", "DeleteUserPayload"),
        ("unlinkExternalAccount", "UnlinkExternalAccountPayload"),
        ("clearTitleImageCache", "ClearTitleImageCachePayload"),
        ("completeSetup", "CompleteSetupPayload"),
        (
            "reorderDownloadClientConfigs",
            "ReorderDownloadClientConfigsPayload",
        ),
        ("setTitleRequiredAudio", "SetTitleRequiredAudioPayload"),
        ("rehydrateAllMetadata", "RehydrateAllMetadataPayload"),
        (
            "deletePostProcessingScript",
            "DeletePostProcessingScriptPayload",
        ),
        (
            "triggerTitleMismatchRecoverySearch",
            "TriggerTitleMismatchRecoverySearchPayload",
        ),
    ] {
        assert_eq!(
            mutation(mutation_name)["type"]["ofType"]["name"],
            payload_name
        );
    }

    let payload_fields = |type_alias: &str| -> Vec<&str> {
        body["data"][type_alias]["fields"]
            .as_array()
            .expect("payload should expose fields")
            .iter()
            .filter_map(|field| field["name"].as_str())
            .collect()
    };

    assert_eq!(payload_fields("deleteMyPasskeyPayload"), vec!["id"]);
    assert_eq!(
        payload_fields("revokeMyOauthAppPayload"),
        vec!["grantId", "revoked"]
    );
    assert_eq!(payload_fields("deleteUserPayload"), vec!["id"]);
    assert_eq!(
        payload_fields("unlinkExternalAccountPayload"),
        vec!["linkedAccountId"]
    );
    assert_eq!(
        payload_fields("clearTitleImageCachePayload"),
        vec!["requestedAt"]
    );
    assert_eq!(payload_fields("completeSetupPayload"), vec!["completed"]);
    assert_eq!(
        payload_fields("reorderDownloadClientConfigsPayload"),
        vec!["ids"]
    );
    assert_eq!(
        payload_fields("setTitleRequiredAudioPayload"),
        vec!["titleId", "facet", "languages", "updated"]
    );
    assert_eq!(
        payload_fields("rehydrateAllMetadataPayload"),
        vec!["language", "titlesCleared"]
    );
    assert_eq!(
        payload_fields("deletePostProcessingScriptPayload"),
        vec!["id"]
    );
    assert_eq!(
        payload_fields("triggerTitleMismatchRecoverySearchPayload"),
        vec!["titleId", "queuedCount"]
    );
}

#[tokio::test]
async fn graphql_introspection_exposes_series_movie_search_input_on_search_releases() {
    let ctx = TestContext::new().await;
    let body = gql(
        &ctx,
        r#"
        {
          searchReleasesInput: __type(name: "SearchReleasesInput") {
            inputFields { name }
          }
        }
        "#,
        json!({}),
    )
    .await;
    assert_no_errors(&body);

    let fields = body["data"]["searchReleasesInput"]["inputFields"]
        .as_array()
        .expect("should have input fields");
    let names: Vec<&str> = fields.iter().filter_map(|f| f["name"].as_str()).collect();

    assert!(names.contains(&"titleId"));
    assert!(names.contains(&"seriesMovieLinkId"));
    assert!(names.contains(&"season"));
    assert!(names.contains(&"episode"));
}

#[tokio::test]
async fn graphql_search_releases_rejects_series_movie_and_episode_inputs_together() {
    let ctx = TestContext::new().await;
    let body = gql(
        &ctx,
        r#"
        query SearchReleases($input: SearchReleasesInput!) {
          searchReleases(input: $input) { title }
        }
        "#,
        json!({
            "input": {
                "titleId": "title-1",
                "seriesMovieLinkId": "series-movie-link-1",
                "season": "1",
                "episode": "1"
            }
        }),
    )
    .await;

    let errors = body["errors"].as_array().expect("expected graphql errors");
    let message = errors[0]["message"]
        .as_str()
        .expect("expected graphql error message");
    assert!(message.contains("series movie searches cannot include season or episode"));
}

#[tokio::test]
async fn graphql_introspection_interactive_release_search_uses_payloads() {
    // 0.17.1 hotfix: the streaming interactive release-search job reuses
    // SearchReleasesInput on start, id-anchored poll/cancel, and dedicated
    // payload types with the state / per-indexer-status enums.
    let ctx = TestContext::new().await;
    let body = gql(
        &ctx,
        r#"
        {
          mutationRoot: __type(name: "MutationRoot") {
            fields {
              name
              args { name type { kind name ofType { kind name } } }
              type { kind name ofType { kind name } }
            }
          }
          queryRoot: __type(name: "QueryRoot") {
            fields {
              name
              args { name type { kind name ofType { kind name } } }
              type { kind name ofType { kind name } }
            }
          }
          stateValue: __type(name: "InteractiveReleaseSearchStateValue") {
            enumValues { name }
          }
          indexerStatusValue: __type(name: "InteractiveReleaseSearchIndexerStatusValue") {
            enumValues { name }
          }
        }
        "#,
        json!({}),
    )
    .await;
    assert_no_errors(&body);

    let field = |root: &str, name: &str| -> Value {
        body["data"][root]["fields"]
            .as_array()
            .expect("root fields")
            .iter()
            .find(|field| field["name"] == name)
            .unwrap_or_else(|| panic!("missing field {name}"))
            .clone()
    };

    let start = field("mutationRoot", "startInteractiveReleaseSearch");
    assert_eq!(start["args"][0]["name"], "input");
    assert_eq!(start["args"][0]["type"]["kind"], "NON_NULL");
    assert_eq!(
        start["args"][0]["type"]["ofType"]["name"],
        "SearchReleasesInput"
    );
    assert_eq!(start["type"]["kind"], "NON_NULL");
    assert_eq!(
        start["type"]["ofType"]["name"],
        "InteractiveReleaseSearchPayload"
    );

    let cancel = field("mutationRoot", "cancelInteractiveReleaseSearch");
    assert_eq!(cancel["args"][0]["name"], "id");
    assert_eq!(cancel["args"][0]["type"]["kind"], "NON_NULL");
    assert_eq!(cancel["args"][0]["type"]["ofType"]["name"], "ID");
    assert_eq!(cancel["type"]["kind"], "NON_NULL");
    assert_eq!(
        cancel["type"]["ofType"]["name"],
        "CancelInteractiveReleaseSearchPayload"
    );

    let poll = field("queryRoot", "interactiveReleaseSearch");
    assert_eq!(poll["args"][0]["name"], "id");
    assert_eq!(poll["args"][0]["type"]["kind"], "NON_NULL");
    assert_eq!(poll["args"][0]["type"]["ofType"]["name"], "ID");
    // Nullable payload: unknown/evicted/foreign job ids resolve to null.
    assert_eq!(poll["type"]["kind"], "OBJECT");
    assert_eq!(poll["type"]["name"], "InteractiveReleaseSearchPayload");

    let enum_values = |key: &str| -> Vec<&str> {
        body["data"][key]["enumValues"]
            .as_array()
            .expect("enum values")
            .iter()
            .filter_map(|value| value["name"].as_str())
            .collect()
    };
    assert_eq!(
        enum_values("stateValue"),
        vec!["RUNNING", "COMPLETED", "CANCELLED"]
    );
    assert_eq!(
        enum_values("indexerStatusValue"),
        vec!["PENDING", "SEARCHING", "COMPLETED", "FAILED", "SKIPPED"]
    );
}

#[tokio::test]
async fn graphql_introspection_exposes_typed_settings_fields() {
    let ctx = TestContext::new().await;
    let body = gql(
        &ctx,
        r#"
        {
          queryRoot: __type(name: "QueryRoot") {
            fields { name }
          }
          mutationRoot: __type(name: "MutationRoot") {
            fields { name }
          }
          subtitleSettings: __type(name: "SubtitleSettingsPayload") {
            fields { name }
          }
          acquisitionSettings: __type(name: "AcquisitionSettingsPayload") {
            fields { name }
          }
          generalSettings: __type(name: "GeneralSettingsPayload") {
            fields { name }
          }
          mediaSettings: __type(name: "MediaSettingsPayload") {
            fields { name }
          }
          librarySettings: __type(name: "LibrarySettingsPayload") {
            fields { name type { kind name ofType { kind name ofType { kind name ofType { kind name } } } } }
          }
          librarySettingsInput: __type(name: "LibrarySettingsInput") {
            inputFields { name type { kind name ofType { kind name ofType { kind name ofType { kind name } } } } }
          }
          libraryPaths: __type(name: "LibraryPathsPayload") {
            fields { name }
          }
          serviceSettings: __type(name: "ServiceSettingsPayload") {
            fields { name }
          }
          qualityProfileSettings: __type(name: "QualityProfileSettingsPayload") {
            fields { name type { kind name ofType { kind name ofType { kind name ofType { kind name } } } } }
          }
          qualityProfile: __type(name: "QualityProfilePayload") {
            fields { name type { kind name ofType { kind name ofType { kind name ofType { kind name } } } } }
          }
          qualityProfileSelection: __type(name: "QualityProfileSelectionPayload") {
            fields { name type { kind name ofType { kind name ofType { kind name ofType { kind name } } } } }
          }
          delayProfile: __type(name: "DelayProfilePayload") {
            fields { name type { kind name ofType { kind name ofType { kind name ofType { kind name } } } } }
          }
          qualityProfileCriteriaPayload: __type(name: "QualityProfileCriteriaPayload") {
            fields { name }
          }
          qualityProfileCriteriaInput: __type(name: "QualityProfileCriteriaInput") {
            inputFields { name }
          }
          qualityProfileInput: __type(name: "QualityProfileInput") {
            inputFields { name type { kind name ofType { kind name ofType { kind name ofType { kind name } } } } }
          }
          qualityProfileSelectionInput: __type(name: "QualityProfileSelectionInput") {
            inputFields { name type { kind name ofType { kind name ofType { kind name ofType { kind name } } } } }
          }
          saveQualityProfileSettingsInput: __type(name: "SaveQualityProfileSettingsInput") {
            inputFields { name type { kind name ofType { kind name ofType { kind name ofType { kind name } } } } }
          }
          delayProfileInput: __type(name: "DelayProfileInput") {
            inputFields { name type { kind name ofType { kind name ofType { kind name ofType { kind name } } } } }
          }
          updateSubtitleSettingsInput: __type(name: "UpdateSubtitleSettingsInput") {
            inputFields { name }
          }
          updateGeneralSettingsInput: __type(name: "UpdateGeneralSettingsInput") {
            inputFields { name }
          }
        }
        "#,
        json!({}),
    )
    .await;
    assert_no_errors(&body);

    let query_fields = body["data"]["queryRoot"]["fields"]
        .as_array()
        .expect("QueryRoot should expose fields");
    let query_names: Vec<&str> = query_fields
        .iter()
        .filter_map(|field| field["name"].as_str())
        .collect();
    assert!(query_names.contains(&"subtitleSettings"));
    assert!(query_names.contains(&"acquisitionSettings"));
    assert!(query_names.contains(&"generalSettings"));
    assert!(query_names.contains(&"mediaSettings"));
    assert!(query_names.contains(&"libraryPaths"));
    assert!(query_names.contains(&"serviceSettings"));
    assert!(query_names.contains(&"qualityProfileSettings"));
    assert!(query_names.contains(&"downloadClientRouting"));
    assert!(query_names.contains(&"indexerRouting"));
    assert!(!query_names.contains(&"convenienceSettings"));
    assert!(!query_names.contains(&"adminSettings"));

    let mutation_fields = body["data"]["mutationRoot"]["fields"]
        .as_array()
        .expect("MutationRoot should expose fields");
    let mutation_names: Vec<&str> = mutation_fields
        .iter()
        .filter_map(|field| field["name"].as_str())
        .collect();
    assert!(mutation_names.contains(&"updateSubtitleSettings"));
    assert!(mutation_names.contains(&"updateAcquisitionSettings"));
    assert!(mutation_names.contains(&"updateGeneralSettings"));
    assert!(mutation_names.contains(&"updateMediaSettings"));
    assert!(!mutation_names.contains(&"updateLibraryPaths"));
    assert!(mutation_names.contains(&"updateServiceSettings"));
    assert!(mutation_names.contains(&"saveQualityProfileSettings"));
    assert!(mutation_names.contains(&"updateDownloadClientRouting"));
    assert!(mutation_names.contains(&"updateIndexerRouting"));
    assert!(!mutation_names.contains(&"updateQualityProfileFacetPersona"));
    assert!(!mutation_names.contains(&"saveAdminSettings"));

    let subtitle_fields = body["data"]["subtitleSettings"]["fields"]
        .as_array()
        .expect("SubtitleSettingsPayload should expose fields");
    let subtitle_names: Vec<&str> = subtitle_fields
        .iter()
        .filter_map(|field| field["name"].as_str())
        .collect();
    assert!(subtitle_names.contains(&"languages"));
    assert!(!subtitle_names.contains(&"openSubtitlesUsername"));
    assert!(!subtitle_names.contains(&"hasOpenSubtitlesApiKey"));
    assert!(!subtitle_names.contains(&"hasOpenSubtitlesPassword"));

    let subtitle_input_fields = body["data"]["updateSubtitleSettingsInput"]["inputFields"]
        .as_array()
        .expect("UpdateSubtitleSettingsInput should expose input fields");
    let subtitle_input_names: Vec<&str> = subtitle_input_fields
        .iter()
        .filter_map(|field| field["name"].as_str())
        .collect();
    assert!(!subtitle_input_names.contains(&"openSubtitlesUsername"));
    assert!(!subtitle_input_names.contains(&"openSubtitlesPassword"));
    assert!(!subtitle_input_names.contains(&"openSubtitlesApiKey"));

    let acquisition_fields = body["data"]["acquisitionSettings"]["fields"]
        .as_array()
        .expect("AcquisitionSettingsPayload should expose fields");
    let acquisition_names: Vec<&str> = acquisition_fields
        .iter()
        .filter_map(|field| field["name"].as_str())
        .collect();
    assert!(acquisition_names.contains(&"pollIntervalSeconds"));
    assert!(acquisition_names.contains(&"walkIntervalSeconds"));
    // The wanted-scheduler cadence knobs (syncIntervalSeconds/batchSize)
    // were replaced by the convergence-cursor knobs.
    assert!(acquisition_names.contains(&"longTailBackfillMaxScopesPerCycle"));
    assert!(acquisition_names.contains(&"longTailReconvergeDays"));
    assert!(!acquisition_names.contains(&"batchSize"));
    assert!(!acquisition_names.contains(&"syncIntervalSeconds"));

    let general_fields = body["data"]["generalSettings"]["fields"]
        .as_array()
        .expect("GeneralSettingsPayload should expose fields");
    let general_names: Vec<&str> = general_fields
        .iter()
        .filter_map(|field| field["name"].as_str())
        .collect();
    assert!(general_names.contains(&"keepHistoryForever"));
    assert!(general_names.contains(&"historyRetentionDays"));
    assert!(general_names.contains(&"experimentalFeaturesEnabled"));
    assert!(general_names.contains(&"apiExplorerEnabled"));
    assert!(general_names.contains(&"personalizedDiscoveryEnabled"));
    assert!(general_names.contains(&"srrdbFilenameRecoveryEnabled"));
    assert!(general_names.contains(&"thediscdbLookupEnabled"));
    assert!(general_names.contains(&"adultContentAllowed"));
    assert!(general_names.contains(&"localNetworkAnnounceEnabled"));

    let media_fields = body["data"]["mediaSettings"]["fields"]
        .as_array()
        .expect("MediaSettingsPayload should expose fields");
    let media_names: Vec<&str> = media_fields
        .iter()
        .filter_map(|field| field["name"].as_str())
        .collect();
    assert!(media_names.contains(&"libraryPath"));
    assert!(media_names.contains(&"rootFolders"));
    assert!(media_names.contains(&"requiredAudioLanguages"));
    assert!(media_names.contains(&"renameTemplate"));

    let library_fields = body["data"]["libraryPaths"]["fields"]
        .as_array()
        .expect("LibraryPathsPayload should expose fields");
    let library_names: Vec<&str> = library_fields
        .iter()
        .filter_map(|field| field["name"].as_str())
        .collect();
    assert!(library_names.contains(&"moviePath"));
    assert!(library_names.contains(&"seriesPath"));
    assert!(library_names.contains(&"animePath"));

    let service_fields = body["data"]["serviceSettings"]["fields"]
        .as_array()
        .expect("ServiceSettingsPayload should expose fields");
    let service_names: Vec<&str> = service_fields
        .iter()
        .filter_map(|field| field["name"].as_str())
        .collect();
    assert!(service_names.contains(&"tlsCertPath"));
    assert!(service_names.contains(&"tlsKeyPath"));

    let settings_output_field = |type_alias: &str, field_name: &str| {
        body["data"][type_alias]["fields"]
            .as_array()
            .unwrap_or_else(|| panic!("{type_alias} should expose fields"))
            .iter()
            .find(|field| field["name"] == field_name)
            .unwrap_or_else(|| panic!("{type_alias}.{field_name} should exist"))
            .clone()
    };
    let settings_input_field = |type_alias: &str, field_name: &str| {
        body["data"][type_alias]["inputFields"]
            .as_array()
            .unwrap_or_else(|| panic!("{type_alias} should expose input fields"))
            .iter()
            .find(|field| field["name"] == field_name)
            .unwrap_or_else(|| panic!("{type_alias}.{field_name} should exist"))
            .clone()
    };
    let assert_settings_non_null_id = |field: Value, label: &str| {
        assert_eq!(field["type"]["kind"], "NON_NULL", "{label}");
        assert_eq!(field["type"]["ofType"]["name"], "ID", "{label}");
    };
    let assert_settings_optional_id = |field: Value, label: &str| {
        assert_eq!(field["type"]["kind"], "SCALAR", "{label}");
        assert_eq!(field["type"]["name"], "ID", "{label}");
    };
    let assert_settings_non_null_boolean = |field: Value, label: &str| {
        assert_eq!(field["type"]["kind"], "NON_NULL", "{label}");
        assert_eq!(field["type"]["ofType"]["name"], "Boolean", "{label}");
    };
    let assert_settings_optional_boolean = |field: Value, label: &str| {
        assert_eq!(field["type"]["kind"], "SCALAR", "{label}");
        assert_eq!(field["type"]["name"], "Boolean", "{label}");
    };
    let assert_settings_non_null_id_list = |field: Value, label: &str| {
        assert_eq!(field["type"]["kind"], "NON_NULL", "{label}");
        assert_eq!(field["type"]["ofType"]["kind"], "LIST", "{label}");
        assert_eq!(
            field["type"]["ofType"]["ofType"]["kind"], "NON_NULL",
            "{label}"
        );
        assert_eq!(
            field["type"]["ofType"]["ofType"]["ofType"]["name"], "ID",
            "{label}"
        );
    };
    let assert_settings_optional_id_list = |field: Value, label: &str| {
        assert_eq!(field["type"]["kind"], "LIST", "{label}");
        assert_eq!(field["type"]["ofType"]["kind"], "NON_NULL", "{label}");
        assert_eq!(field["type"]["ofType"]["ofType"]["name"], "ID", "{label}");
    };

    assert_settings_non_null_id(
        settings_output_field("delayProfile", "id"),
        "DelayProfile.id",
    );
    assert_settings_non_null_id(
        settings_input_field("delayProfileInput", "id"),
        "DelayProfileInput.id",
    );
    for field_name in ["enableUsenet", "enableTorrent", "bypassIfHighestQuality"] {
        assert_settings_optional_boolean(
            settings_input_field("delayProfileInput", field_name),
            &format!("DelayProfileInput.{field_name}"),
        );
        assert_settings_non_null_boolean(
            settings_output_field("delayProfile", field_name),
            &format!("DelayProfilePayload.{field_name}"),
        );
    }
    assert_settings_non_null_id_list(
        settings_output_field("delayProfile", "libraryIds"),
        "DelayProfilePayload.libraryIds",
    );
    assert_settings_optional_id_list(
        settings_input_field("delayProfileInput", "libraryIds"),
        "DelayProfileInput.libraryIds",
    );
    assert_settings_non_null_id(
        settings_output_field("qualityProfile", "id"),
        "QualityProfilePayload.id",
    );
    assert_settings_non_null_id(
        settings_input_field("qualityProfileInput", "id"),
        "QualityProfileInput.id",
    );
    assert_settings_non_null_id(
        settings_output_field("qualityProfileSettings", "globalProfileId"),
        "QualityProfileSettingsPayload.globalProfileId",
    );
    assert_settings_optional_id(
        settings_output_field("qualityProfileSelection", "overrideProfileId"),
        "QualityProfileSelectionPayload.overrideProfileId",
    );
    assert_settings_non_null_id(
        settings_output_field("qualityProfileSelection", "effectiveProfileId"),
        "QualityProfileSelectionPayload.effectiveProfileId",
    );
    assert_settings_optional_id(
        settings_input_field("qualityProfileSelectionInput", "profileId"),
        "QualityProfileSelectionInput.profileId",
    );
    assert_settings_optional_id(
        settings_input_field("saveQualityProfileSettingsInput", "globalProfileId"),
        "SaveQualityProfileSettingsInput.globalProfileId",
    );
    assert_settings_optional_id(
        settings_output_field("librarySettings", "qualityProfileIdOverride"),
        "LibrarySettingsPayload.qualityProfileIdOverride",
    );
    assert_settings_non_null_id(
        settings_output_field("librarySettings", "qualityProfileId"),
        "LibrarySettingsPayload.qualityProfileId",
    );
    assert_settings_optional_id_list(
        settings_output_field("librarySettings", "requestQualityProfileIdsOverride"),
        "LibrarySettingsPayload.requestQualityProfileIdsOverride",
    );
    assert_settings_non_null_id_list(
        settings_output_field("librarySettings", "requestQualityProfileIds"),
        "LibrarySettingsPayload.requestQualityProfileIds",
    );
    assert_settings_non_null_id(
        settings_output_field("librarySettings", "requestQualityProfileDefaultId"),
        "LibrarySettingsPayload.requestQualityProfileDefaultId",
    );
    assert_settings_optional_id(
        settings_input_field("librarySettingsInput", "qualityProfileId"),
        "LibrarySettingsInput.qualityProfileId",
    );
    assert_settings_optional_id_list(
        settings_input_field("librarySettingsInput", "requestQualityProfileIds"),
        "LibrarySettingsInput.requestQualityProfileIds",
    );

    let quality_profile_settings_fields = body["data"]["qualityProfileSettings"]["fields"]
        .as_array()
        .expect("QualityProfileSettingsPayload should expose fields");
    let quality_profile_settings_names: Vec<&str> = quality_profile_settings_fields
        .iter()
        .filter_map(|field| field["name"].as_str())
        .collect();
    assert!(quality_profile_settings_names.contains(&"globalScoringPersona"));
    assert!(quality_profile_settings_names.contains(&"categoryPersonaSelections"));

    let criteria_payload_fields = body["data"]["qualityProfileCriteriaPayload"]["fields"]
        .as_array()
        .expect("QualityProfileCriteriaPayload should expose fields");
    let criteria_payload_names: Vec<&str> = criteria_payload_fields
        .iter()
        .filter_map(|field| field["name"].as_str())
        .collect();
    assert!(!criteria_payload_names.contains(&"requiredAudioLanguages"));
    assert!(!criteria_payload_names.contains(&"scoringPersona"));
    assert!(!criteria_payload_names.contains(&"facetPersonaOverrides"));
    assert!(!criteria_payload_names.contains(&"atmosPreferred"));

    let criteria_input_fields = body["data"]["qualityProfileCriteriaInput"]["inputFields"]
        .as_array()
        .expect("QualityProfileCriteriaInput should expose inputFields");
    let criteria_input_names: Vec<&str> = criteria_input_fields
        .iter()
        .filter_map(|field| field["name"].as_str())
        .collect();
    assert!(!criteria_input_names.contains(&"requiredAudioLanguages"));
    assert!(!criteria_input_names.contains(&"scoringPersona"));
    assert!(!criteria_input_names.contains(&"facetPersonaOverrides"));
    assert!(!criteria_input_names.contains(&"atmosPreferred"));

    let general_input_fields = body["data"]["updateGeneralSettingsInput"]["inputFields"]
        .as_array()
        .expect("UpdateGeneralSettingsInput should expose inputFields");
    let general_input_names: Vec<&str> = general_input_fields
        .iter()
        .filter_map(|field| field["name"].as_str())
        .collect();
    assert!(general_input_names.contains(&"keepHistoryForever"));
    assert!(general_input_names.contains(&"historyRetentionDays"));
    assert!(general_input_names.contains(&"experimentalFeaturesEnabled"));
    assert!(general_input_names.contains(&"apiExplorerEnabled"));
    assert!(general_input_names.contains(&"personalizedDiscoveryEnabled"));
    assert!(general_input_names.contains(&"srrdbFilenameRecoveryEnabled"));
    assert!(general_input_names.contains(&"thediscdbLookupEnabled"));
    assert!(general_input_names.contains(&"adultContentAllowed"));
    assert!(general_input_names.contains(&"localNetworkAnnounceEnabled"));
}

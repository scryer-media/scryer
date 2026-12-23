use super::*;

const ADD: &str = r#"
    mutation AddNetworkShare($input: NetworkShareInput!) {
      addNetworkShare(input: $input) { id root }
    }
"#;

const LIST: &str = "query NetworkShares { networkShares { id host share root } }";

fn reason(body: &Value) -> Option<&str> {
    body["errors"][0]["extensions"]["reason"].as_str()
}

/// A server that takes each connection and closes it without a word, so a
/// dial to it fails the same way on every run. Returns its port.
async fn silent_server() -> u16 {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind a loopback port");
    let port = listener.local_addr().expect("local address").port();
    tokio::spawn(async move {
        while let Ok((connection, _)) = listener.accept().await {
            drop(connection);
        }
    });
    port
}

#[tokio::test]
async fn a_share_that_cannot_be_used_is_refused_by_its_reason_and_not_stored() {
    let ctx = TestContext::new().await;

    let bad_host = gql(
        &ctx,
        ADD,
        json!({ "input": { "host": "not a host", "share": "Media" } }),
    )
    .await;
    assert_eq!(
        reason(&bad_host),
        Some("NETWORK_SHARE_HOST_INVALID"),
        "{bad_host}"
    );

    let bad_name = gql(
        &ctx,
        ADD,
        json!({ "input": { "host": "nas.test", "share": "a/b" } }),
    )
    .await;
    assert_eq!(
        reason(&bad_name),
        Some("NETWORK_SHARE_NAME_INVALID"),
        "{bad_name}"
    );

    let bad_port = gql(
        &ctx,
        ADD,
        json!({ "input": { "host": "nas.test", "share": "Media", "port": 70000 } }),
    )
    .await;
    assert_eq!(
        reason(&bad_port),
        Some("NETWORK_SHARE_PORT_INVALID"),
        "{bad_port}"
    );

    let port = silent_server().await;
    let silent = gql(
        &ctx,
        ADD,
        json!({ "input": {
            "host": "127.0.0.1",
            "port": port,
            "share": "Media",
            "username": "synthetic-user",
            "password": "synthetic-password",
        } }),
    )
    .await;
    assert_eq!(
        reason(&silent),
        Some("NETWORK_SHARE_CONNECTION_LOST"),
        "{silent}"
    );
    assert!(
        !silent.to_string().contains("synthetic-password"),
        "a refusal never repeats the password"
    );

    let listed = gql(&ctx, LIST, json!({})).await;
    assert_no_errors(&listed);
    assert_eq!(listed["data"]["networkShares"], json!([]));

    let missing = gql(
        &ctx,
        "mutation { removeNetworkShare(id: \"no-such-share\") { id } }",
        json!({}),
    )
    .await;
    assert_eq!(
        reason(&missing),
        Some("NETWORK_SHARE_NOT_FOUND"),
        "{missing}"
    );
    assert_eq!(missing["errors"][0]["extensions"]["code"], "NOT_FOUND");
}

#[tokio::test]
async fn network_shares_need_the_system_settings_permission() {
    let ctx = TestContext::new().await;
    let admin = ctx.app.find_or_create_default_user().await.unwrap();
    let viewer = ctx
        .app
        .create_user(
            &admin,
            "network_shares_viewer".to_string(),
            "viewer-pass1".to_string(),
            AppPermissionMask::NONE,
            vec![],
        )
        .await
        .expect("create a user without the permission");
    let token = ctx
        .app
        .issue_access_token(&viewer)
        .await
        .expect("issue viewer token");

    let listed = gql_with_token(&ctx, LIST, json!({}), &token).await;
    assert_graphql_field_denied(&listed, "networkShares");

    // Searching the network is refused before any search starts.
    let searched = gql_with_token(
        &ctx,
        "query { localNetworkServers { name address } }",
        json!({}),
        &token,
    )
    .await;
    assert_graphql_field_denied(&searched, "localNetworkServers");

    let added = gql_with_token(
        &ctx,
        ADD,
        json!({ "input": { "host": "nas.test", "share": "Media" } }),
        &token,
    )
    .await;
    assert_graphql_field_denied(&added, "addNetworkShare");

    let removed = gql_with_token(
        &ctx,
        "mutation { removeNetworkShare(id: \"any\") { id } }",
        json!({}),
        &token,
    )
    .await;
    assert_graphql_field_denied(&removed, "removeNetworkShare");
}

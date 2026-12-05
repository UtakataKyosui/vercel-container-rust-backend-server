use app::models::{McpToken, User};
use laravel::testing::prelude::*;

#[laravel::test]
async fn users_can_issue_list_and_revoke_mcp_tokens(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    app.get("/mcp-tokens").await.assert_redirect_to("/login");

    let issued = app
        .post("/mcp-tokens")
        .acting_as(&owner)
        .form([("name", "Claude Code")])
        .await;
    issued.assert_redirect_to("/mcp-tokens");

    let page = app
        .get("/mcp-tokens")
        .acting_as(&owner)
        .with_cookies_from(&issued)
        .await;
    let page = page.assert_inertia();
    page.component("McpTokens/Index").equals("tokens.0.name", "Claude Code");
    let token = page
        .prop("newToken")
        .and_then(|token| token.as_str())
        .expect("new token")
        .to_owned();
    assert!(token.starts_with("mcp_"));
    assert!(page.prop("tokens.0.token_hash").is_none());

    let stored = McpToken::query()
        .filter(McpToken::user_id.eq(owner.id))
        .first_or_fail()
        .await?;
    assert_eq!(stored.token_hash, McpToken::hash(&token));
    assert_ne!(stored.token_hash, token);

    app.delete(format!("/mcp-tokens/{}", stored.id))
        .acting_as(&owner)
        .await
        .assert_redirect_to("/mcp-tokens");
    app.get("/mcp-tokens")
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("tokens", json!([]));

    Ok(())
}

#[laravel::test]
async fn mcp_tokens_are_scoped_to_their_owner(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let other = User::factory().create().await?;

    app.post("/mcp-tokens")
        .acting_as(&owner)
        .form([("name", "   ")])
        .await
        .assert_invalid(&["name"]);
    app.post("/mcp-tokens")
        .acting_as(&owner)
        .form([("name", "Cursor")])
        .await
        .assert_redirect_to("/mcp-tokens");
    let token = McpToken::query()
        .filter(McpToken::user_id.eq(owner.id))
        .first_or_fail()
        .await?;

    app.get("/mcp-tokens")
        .acting_as(&other)
        .await
        .assert_inertia()
        .equals("tokens", json!([]));
    app.delete(format!("/mcp-tokens/{}", token.id))
        .acting_as(&other)
        .await
        .assert_not_found();
    assert!(McpToken::query().filter(McpToken::id.eq(token.id)).exists().await?);

    Ok(())
}

#[test]
fn token_hash_is_lowercase_sha256_hex() {
    assert_eq!(
        McpToken::hash("abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
}

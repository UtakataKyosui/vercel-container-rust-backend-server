use laravel::axum::body::Body;
use laravel::axum::extract::Request;
use laravel::axum::http::{HeaderMap, StatusCode, header};
use laravel::axum::response::{IntoResponse, Response};
use laravel::context::Context;
use laravel::model::update;

use crate::mcp::{self, McpUser};
use crate::models::McpToken;

/// The MCP endpoint. Clients authenticate with a token issued on the MCP token page.
pub async fn store(mut request: Request) -> laravel::Result<Response> {
    let Some(user_id) = authenticate(request.headers()).await? else {
        return Ok((StatusCode::UNAUTHORIZED, [(header::WWW_AUTHENTICATE, "Bearer")]).into_response());
    };
    let context = Context::current().expect("handlers run in the request context");
    request.extensions_mut().insert(McpUser::new(user_id, context));

    Ok(mcp::service().handle(request).await.map(Body::new))
}

async fn authenticate(headers: &HeaderMap) -> laravel::Result<Option<u64>> {
    let Some(token) = bearer_token(headers) else {
        return Ok(None);
    };
    let Some(mut token) = McpToken::query()
        .filter(McpToken::token_hash.eq(McpToken::hash(token)))
        .first()
        .await?
    else {
        return Ok(None);
    };
    update!(token {
        last_used_at: Some(laravel::now())
    })
    .await?;

    Ok(Some(token.user_id))
}

fn bearer_token(headers: &HeaderMap) -> Option<&str> {
    let (scheme, token) = headers.get(header::AUTHORIZATION)?.to_str().ok()?.split_once(' ')?;
    let token = token.trim();
    (scheme.eq_ignore_ascii_case("bearer") && !token.is_empty()).then_some(token)
}

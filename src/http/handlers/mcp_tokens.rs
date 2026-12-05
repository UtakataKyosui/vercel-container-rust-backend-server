use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::url;

use crate::models::{McpToken, User};

#[laravel::input]
#[validate(authenticated)]
pub struct McpTokenForm {
    #[validate(required, max_length(100))]
    name: String,
}

pub async fn index(Authenticated(user): Authenticated<User>, session: Session) -> laravel::Result<Page> {
    let tokens = McpToken::query()
        .filter(McpToken::user_id.eq(user.id))
        .order_by(McpToken::id.desc())
        .get()
        .await?;
    let new_token = session.get::<String>("mcp_token");

    Ok(inertia::render(
        "McpTokens/Index",
        props! {
            tokens,
            newToken => new_token,
            mcpUrl => url::to("/api/mcp"),
        },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<McpTokenForm>,
) -> laravel::Result<Redirect> {
    let token = McpToken::generate();
    create!(McpToken {
        user_id: user.id,
        name: form.name,
        token_hash: McpToken::hash(&token),
    })
    .await?;

    Ok(redirect!(index).with("mcp_token", token))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, Params(id): Params<u64>) -> laravel::Result<Redirect> {
    let removed = McpToken::query()
        .filter(McpToken::id.eq(id) & McpToken::user_id.eq(user.id))
        .delete()
        .await?;
    if removed == 0 {
        return Err(laravel::abort(404));
    }

    Ok(redirect!(index).with("status", "トークンを無効にしました。"))
}

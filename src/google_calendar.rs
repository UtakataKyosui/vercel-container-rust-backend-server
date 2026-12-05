use laravel::auth::social::{Provider, Token};
use laravel::http::client;
use laravel::model::update;
use laravel::time::{Dates, SignedDuration, ToSpan};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::models::{RequiredItem, SocialAccount, Task};

pub const SCOPE: &str = "https://www.googleapis.com/auth/calendar.events";
const EVENTS_URL: &str = "https://www.googleapis.com/calendar/v3/calendars/primary/events";
const TOKEN_URL: &str = "https://oauth2.googleapis.com/token";

pub enum Outcome {
    Saved,
    Unscheduled,
    /// Calendar access was never granted or has been revoked, so the user must connect again.
    Disconnected,
}

#[derive(Deserialize)]
struct SavedEvent {
    id: String,
}

#[derive(Deserialize)]
struct RefreshedToken {
    access_token: String,
    expires_in: Option<i64>,
}

pub fn is_granted(token: &Token) -> bool {
    token.refresh.is_some() && token.scopes.iter().any(|scope| scope == SCOPE)
}

/// Creates the task's event on the user's primary calendar, or updates the one it already has.
pub async fn save_event(account: &mut SocialAccount, task: &mut Task) -> laravel::Result<Outcome> {
    let (Some(starts_at), Some(ends_at)) = (task.starts_at, task.ends_at) else {
        return Ok(Outcome::Unscheduled);
    };
    let Some(mut access) = access_token(account, false).await? else {
        return Ok(Outcome::Disconnected);
    };

    let body = json!({
        "summary": task.title,
        "description": description(&task.required_items().await?, &task.prerequisites().await?),
        "start": { "dateTime": starts_at.to_string() },
        "end": { "dateTime": ends_at.to_string() },
        // An event the user deleted stays cancelled unless we confirm it again...
        "status": "confirmed",
    });

    let event_id = task.google_event_id.as_deref();
    let mut response = send(event_id, &access, &body).await?;
    // Google can revoke an access token before it expires, so retry once with a fresh one...
    if response.status() == 401 {
        let Some(fresh) = access_token(account, true).await? else {
            return Ok(Outcome::Disconnected);
        };
        access = fresh;
        response = send(event_id, &access, &body).await?;
    }
    if event_id.is_some() && (response.status() == 404 || response.status() == 410) {
        response = send(None, &access, &body).await?;
    }
    if response.status() == 401 || is_missing_permission(&response) {
        account.disconnect_calendar().await?;
        return Ok(Outcome::Disconnected);
    }

    let event: SavedEvent = response.ensure_successful()?.json()?;
    if task.google_event_id.as_deref() != Some(event.id.as_str()) {
        update!(task {
            google_event_id: event.id
        })
        .await?;
    }
    Ok(Outcome::Saved)
}

pub fn description(items: &[RequiredItem], prerequisites: &[Task]) -> String {
    let mut lines = Vec::new();

    if !items.is_empty() {
        lines.push("必要なもの".to_owned());
        for item in items {
            let mut notes = vec![if item.prepared { "準備済み" } else { "未準備" }.to_owned()];
            if let Some(stock) = item.stock.filter(|_| item.is_short()) {
                notes.push(format!("在庫不足: 在庫 {stock}"));
            }
            lines.push(format!("- {} ×{}（{}）", item.name, item.quantity, notes.join("・")));
        }
    }

    if !prerequisites.is_empty() {
        if !lines.is_empty() {
            lines.push(String::new());
        }
        lines.push("先に済ませるタスク".to_owned());
        for prerequisite in prerequisites {
            let state = if prerequisite.completed { "完了" } else { "未完了" };
            lines.push(format!("- {}（{state}）", prerequisite.title));
        }
    }

    lines.join("\n")
}

async fn send(event_id: Option<&str>, access: &str, body: &Value) -> laravel::Result<client::Response> {
    let request = match event_id {
        Some(id) => client::patch(format!("{EVENTS_URL}/{id}")),
        None => client::post(EVENTS_URL),
    };
    Ok(request.token(access).json(body).await?)
}

/// A 403 also covers rate limits, which must not drop the user's access...
fn is_missing_permission(response: &client::Response) -> bool {
    response.status() == 403
        && response.json::<Value>().is_ok_and(|body| {
            body["error"]["errors"]
                .as_array()
                .is_some_and(|errors| errors.iter().any(|error| error["reason"] == "insufficientPermissions"))
        })
}

async fn access_token(account: &mut SocialAccount, refresh: bool) -> laravel::Result<Option<String>> {
    let Some(token) = account.token.as_deref().filter(|token| is_granted(token)).cloned() else {
        return Ok(None);
    };
    if !refresh
        && !token
            .expires_at
            .is_some_and(|expires_at| expires_at.minus(1.minute()).is_past())
    {
        return Ok(Some(token.access));
    }

    let config = laravel::config();
    let Some(credentials) = config.social.client(Provider::GOOGLE.as_str()) else {
        return Ok(None);
    };
    let refresh = token.refresh.clone().unwrap_or_default();
    let response = client::post(TOKEN_URL)
        .form([
            ("grant_type", "refresh_token"),
            ("refresh_token", refresh.as_str()),
            ("client_id", credentials.client_id.as_str()),
            ("client_secret", credentials.client_secret.as_str()),
        ])
        .await?;
    if response.client_error()
        && response
            .json::<Value>()
            .is_ok_and(|body| body["error"] == "invalid_grant")
    {
        account.disconnect_calendar().await?;
        return Ok(None);
    }

    let refreshed: RefreshedToken = response.ensure_successful()?.json()?;
    let expires_at = refreshed.expires_in.and_then(|seconds| {
        laravel::now()
            .timestamp()
            .checked_add(SignedDuration::from_secs(seconds))
            .ok()
    });
    // Google omits the refresh token from refresh responses, so the stored one stays valid...
    let token = Token {
        access: refreshed.access_token,
        expires_at,
        ..token
    };
    update!(account { token: token.clone() }).await?;
    Ok(Some(token.access))
}

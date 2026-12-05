//! The MCP server that lets AI clients read and edit a user's tasks and items.
//!
//! `handlers::mcp` authenticates the bearer token and hands the request to [`service`]. Tools
//! run on rmcp's own tasks, so each one re-enters the request's Laravel context through
//! [`McpUser::run`] before touching models.

mod input;
mod items;
mod tasks;

use std::sync::{Arc, LazyLock};

use laravel::axum::http::request::Parts;
use laravel::context::Context;
use rmcp::handler::server::common::{AsRequestContext, FromContextPart};
use rmcp::handler::server::router::tool::ToolRouter;
use rmcp::model::{Implementation, ServerCapabilities, ServerConfig};
use rmcp::transport::streamable_http_server::session::never::NeverSessionManager;
use rmcp::transport::streamable_http_server::{StreamableHttpServerConfig, StreamableHttpService};
use rmcp::{ErrorData, ServerHandler, tool_handler};

use crate::google_drive;

const INSTRUCTIONS: &str = "Tasks and items (belongings/supplies) of the user who owns the access token. \
All timestamps are UTC (RFC 3339). Item changes are synced to Google Drive when the user has connected it. \
Google Calendar events are NOT updated: edit a registered task in the web app to re-register it.";

pub type Service = StreamableHttpService<TaskItems, NeverSessionManager>;

/// Stateless and JSON-only: every POST is answered on its own, so any instance can serve it.
pub fn service() -> &'static Service {
    static SERVICE: LazyLock<Service> = LazyLock::new(|| {
        let mut config = StreamableHttpServerConfig::default()
            // The bearer token already proves the caller, and the public host varies per deployment...
            .disable_allowed_hosts();
        config.legacy_session_mode = false;
        config.json_response = true;
        config.sse_keep_alive = None;

        StreamableHttpService::new(
            || Ok(TaskItems::new()),
            Arc::new(NeverSessionManager::default()),
            config,
        )
    });

    &SERVICE
}

/// The authenticated user, passed from the HTTP handler to the tools in the request extensions.
#[derive(Clone)]
pub struct McpUser {
    pub id: u64,
    context: Context,
}

impl McpUser {
    pub fn new(id: u64, context: Context) -> Self {
        Self { id, context }
    }

    async fn run<T>(&self, work: impl Future<Output = T>) -> T {
        self.context.clone().scope(work).await
    }
}

impl<C: AsRequestContext> FromContextPart<C> for McpUser {
    fn from_context_part(context: &mut C) -> Result<Self, ErrorData> {
        context
            .as_request_context()
            .extensions
            .get::<Parts>()
            .and_then(|parts| parts.extensions.get::<McpUser>())
            .cloned()
            .ok_or_else(|| ErrorData::internal_error("the request is not authenticated", None))
    }
}

#[derive(Clone)]
pub struct TaskItems {
    tool_router: ToolRouter<Self>,
}

impl TaskItems {
    fn new() -> Self {
        Self {
            tool_router: Self::task_tools() + Self::item_tools(),
        }
    }
}

#[tool_handler(router = self.tool_router)]
impl ServerHandler for TaskItems {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new("task-items", env!("CARGO_PKG_VERSION")))
            .with_instructions(INSTRUCTIONS)
    }
}

/// A message for the client. Unexpected failures are logged and hidden behind a generic message.
type ToolError = String;

fn not_found(kind: &str, id: u64) -> ToolError {
    format!("{kind} {id} not found")
}

fn internal(error: laravel::Error) -> ToolError {
    tracing::error!(%error, "MCP tool failed");
    "internal error".to_string()
}

async fn sync_drive(user_id: u64, item_ids: &[u64]) {
    if item_ids.is_empty() || !google_drive::enabled() {
        return;
    }
    if let Err(error) = google_drive::sync(user_id, Some(item_ids)).await {
        tracing::warn!(user_id, %error, "could not sync MCP item changes to Google Drive");
    }
}

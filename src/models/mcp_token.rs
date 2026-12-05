use laravel::model::model;
use laravel::str;
use laravel::time::Timestamp;
use sha2::{Digest, Sha256};

/// A bearer token for the remote MCP server; only its SHA-256 digest is stored.
#[model]
pub struct McpToken {
    pub id: u64,
    #[serde(skip)]
    pub user_id: u64,
    pub name: String,
    #[serde(skip)]
    pub token_hash: String,
    pub last_used_at: Option<Timestamp>,
    pub created_at: Timestamp,
    #[serde(skip)]
    pub updated_at: Timestamp,
}

impl McpToken {
    pub fn generate() -> String {
        format!("mcp_{}", str::random(40))
    }

    /// Must match `hashToken` in `mcp-server/auth.go`...
    pub fn hash(token: &str) -> String {
        Sha256::digest(token.as_bytes())
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect()
    }
}

use app::models::{Item, McpToken, Task, TaskItem, User};
use laravel::model::create;
use laravel::testing::TestRequest;
use laravel::testing::prelude::*;
use serde_json::Value;

const TOKEN: &str = "mcp_test-token";

async fn issue_token(user: &User) -> laravel::Result<()> {
    create!(McpToken {
        user_id: user.id,
        name: "test",
        token_hash: McpToken::hash(TOKEN),
    })
    .await?;
    Ok(())
}

fn call(app: &Application, tool: &str, arguments: Value) -> TestRequest {
    rpc(app, "tools/call", json!({ "name": tool, "arguments": arguments }))
}

fn rpc(app: &Application, method: &str, params: Value) -> TestRequest {
    app.post("/api/mcp")
        .token(TOKEN)
        .header("accept", "application/json, text/event-stream")
        .header("mcp-protocol-version", "2025-06-18")
        .header("content-type", "application/json")
        .body(json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": params }).to_string())
}

#[laravel::test]
async fn requests_without_a_valid_token_are_rejected(app: Application) -> laravel::Result<()> {
    app.post("/api/mcp")
        .json(json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/list" }))
        .await
        .assert_unauthorized()
        .assert_header("www-authenticate", "Bearer");
    rpc(&app, "tools/list", json!({})).await.assert_unauthorized();

    Ok(())
}

#[laravel::test]
async fn tools_manage_the_token_owners_tasks(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let other = User::factory().create().await?;
    issue_token(&owner).await?;
    let foreign = create!(Task {
        user_id: other.id,
        title: "他人のタスク"
    })
    .await?;

    rpc(&app, "tools/list", json!({}))
        .await
        .assert_ok()
        .assert_json_count_at("result.tools", 10);

    call(
        &app,
        "create_task",
        json!({
            "title": "  資料を印刷  ",
            "starts_at": "2026-12-10T09:00:00+09:00",
            "ends_at": "2026-12-10T10:00:00+09:00",
        }),
    )
    .await
    .assert_ok()
    .assert_json_path("result.structuredContent.title", "資料を印刷")
    .assert_json_path("result.structuredContent.starts_at", "2026-12-10T00:00:00Z");

    call(&app, "list_tasks", json!({}))
        .await
        .assert_json_count_at("result.structuredContent.tasks", 1)
        .assert_json_path("result.structuredContent.tasks.0.title", "資料を印刷");

    call(&app, "get_task", json!({ "id": foreign.id }))
        .await
        .assert_json_path("result.isError", true)
        .assert_json_path("result.content.0.text", format!("task {} not found", foreign.id));
    call(
        &app,
        "create_task",
        json!({ "title": "x", "starts_at": "2026-12-10T09:00:00+09:00" }),
    )
    .await
    .assert_json_path("result.isError", true);

    let token = McpToken::query()
        .filter(McpToken::user_id.eq(owner.id))
        .first_or_fail()
        .await?;
    assert!(token.last_used_at.is_some());

    Ok(())
}

#[laravel::test]
async fn completing_a_task_consumes_stock_like_the_web_app(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    issue_token(&owner).await?;
    let task = create!(Task {
        user_id: owner.id,
        title: "発送"
    })
    .await?;
    let item = create!(Item {
        user_id: owner.id,
        name: "封筒",
        stock: Some(1),
    })
    .await?;
    create!(TaskItem {
        task_id: task.id,
        item_id: item.id,
        quantity: 2,
        prepared: true,
    })
    .await?;

    call(&app, "update_task", json!({ "id": task.id, "completed": true }))
        .await
        .assert_json_path("result.isError", true)
        .assert_json_path_where("result.content.0.text", |text: String| {
            text.contains("在庫が不足しています")
        });

    call(&app, "update_item", json!({ "id": item.id, "stock": 5 }))
        .await
        .assert_json_path("result.structuredContent.stock", 5);
    call(&app, "update_task", json!({ "id": task.id, "completed": true }))
        .await
        .assert_json_path("result.structuredContent.completed", true);
    call(&app, "get_item", json!({ "id": item.id }))
        .await
        .assert_json_path("result.structuredContent.stock", 3);

    call(&app, "update_task", json!({ "id": task.id, "completed": false }))
        .await
        .assert_json_path("result.structuredContent.completed", false);
    call(&app, "get_item", json!({ "id": item.id }))
        .await
        .assert_json_path("result.structuredContent.stock", 5);

    call(&app, "delete_item", json!({ "id": item.id }))
        .await
        .assert_json_path("result.structuredContent.deleted", true);
    call(&app, "list_items", json!({}))
        .await
        .assert_json_count_at("result.structuredContent.items", 0);

    Ok(())
}

#[laravel::test]
async fn clients_can_handshake_from_a_public_host(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    issue_token(&owner).await?;

    rpc(
        &app,
        "initialize",
        json!({
            "protocolVersion": "2025-06-18",
            "capabilities": {},
            "clientInfo": { "name": "test", "version": "1.0.0" },
        }),
    )
    .header("host", "tasks.example.com")
    .await
    .assert_ok()
    .assert_json_path("result.serverInfo.name", "task-items");

    app.post("/api/mcp")
        .token(TOKEN)
        .header("accept", "application/json, text/event-stream")
        .header("mcp-protocol-version", "2025-06-18")
        .header("content-type", "application/json")
        .body(json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }).to_string())
        .await
        .assert_status(202);

    app.get("/api/mcp")
        .token(TOKEN)
        .header("accept", "text/event-stream")
        .await
        .assert_status(405);

    Ok(())
}

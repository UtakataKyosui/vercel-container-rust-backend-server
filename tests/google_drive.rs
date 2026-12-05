use app::models::{GoogleDriveConnection, Item, ItemImage, SocialAccount, Task, TaskItem, User};
use laravel::auth::social::{self, Provider};
use laravel::http::Method;
use laravel::http::client::{self, Request};
use laravel::model::create;
use laravel::testing::prelude::*;

const PROVIDER: &str = "google-drive";
const CALLBACK: &str = "/auth/google-drive/callback";
const SCOPE: &str = "https://www.googleapis.com/auth/drive.file";

fn app_with_drive() -> Application {
    app::testing::configure()
        .with_envs([
            ("GOOGLE_DRIVE_CLIENT_ID", "test-client.apps.googleusercontent.com"),
            ("GOOGLE_DRIVE_CLIENT_SECRET", "test-placeholder"),
        ])
        .create()
}

#[laravel::test(app = app_with_drive)]
async fn the_drive_consent_redirect_requests_file_access_for_the_signed_in_google_account(
    app: Application,
) -> laravel::Result<()> {
    let owner = google_user().await?;
    let response = app.get("/auth/google-drive/redirect").acting_as(&owner).await;
    let location = response.header("location").expect("Drive OAuth redirect");
    let url = client::reqwest::Url::parse(location).expect("Google authorization URL");
    let parameters: std::collections::HashMap<_, _> = url.query_pairs().collect();

    assert_eq!(url.host_str(), Some("accounts.google.com"));
    assert_eq!(parameters["login_hint"], "owner-google-id");
    assert_eq!(parameters["access_type"], "offline");
    assert_eq!(parameters["scope"], format!("openid {SCOPE}"));
    assert!(parameters["redirect_uri"].ends_with(CALLBACK));
    Ok(())
}

#[laravel::test(app = app_with_drive)]
async fn connecting_creates_a_folder_and_uploads_only_the_owners_items(app: Application) -> laravel::Result<()> {
    let owner = google_user().await?;
    let other = User::factory().create().await?;
    let photo = b"existing jpeg bytes".to_vec();
    let item = create!(Item {
        user_id: owner.id,
        name: "封筒",
        stock: 12,
        image_version: 1,
    })
    .await?;
    create!(ItemImage {
        item_id: item.id,
        content_type: "image/jpeg",
        data: photo.clone(),
    })
    .await?;
    create!(Item {
        user_id: other.id,
        name: "Another user's item",
    })
    .await?;
    let _oauth = social::fake().with(PROVIDER, profile("owner-google-id"));
    let http = client::fake()
        .with("oauth2.googleapis.com/token", json!({ "access_token": "drive-access" }))
        .with("www.googleapis.com/drive/v3/files*", |request: &Request| {
            if request.method() == Method::POST {
                assert_eq!(request.data()["name"], "タスク管理 - アイテム");
                assert_eq!(request.data()["mimeType"], "application/vnd.google-apps.folder");
                json!({ "id": "items-folder" })
            } else {
                json!({ "files": [] })
            }
        })
        .with("www.googleapis.com/upload/drive/v3/files*", json!({ "id": "new-file" }))
        .prevent_stray_requests();

    app.get(CALLBACK).await.assert_redirect_to("/login");
    app.get(CALLBACK).acting_as(&owner).await.assert_redirect_to("/items");
    app.get("/items")
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("driveConnected", true);
    let connection = GoogleDriveConnection::first_where(GoogleDriveConnection::user_id.eq(owner.id))
        .await?
        .expect("saved connection");
    assert_eq!(connection.refresh_token.as_str(), "drive-refresh");
    app.assert_database_missing("google_drive_connections", json!({ "refresh_token": "drive-refresh" }))
        .await;

    http.assert_sent_count(6);
    http.assert_sent(|request| request.data()["refresh_token"] == "drive-refresh");
    http.assert_sent(|request| {
        body_has(request, &format!("item-{}.jpg", item.id))
            && body_has(request, "image/jpeg")
            && request.body().windows(photo.len()).any(|bytes| bytes == photo)
    });
    http.assert_sent(|request| {
        body_has(request, &format!("item-{}.json", item.id))
            && body_has(request, "\"stock\": 12")
            && body_has(request, "封筒")
            && body_has(request, "\"parents\":[\"items-folder\"]")
            && request.has_header("authorization", "Bearer drive-access")
    });
    http.assert_not_sent(|request| body_has(request, "Another user's item"));

    Ok(())
}

#[laravel::test(app = app_with_drive)]
async fn another_google_account_cannot_be_connected(app: Application) -> laravel::Result<()> {
    let owner = google_user().await?;
    let _oauth = social::fake().with(PROVIDER, profile("someone-else"));
    let http = client::fake().prevent_stray_requests();

    app.get(CALLBACK).acting_as(&owner).await.assert_redirect_to("/items");

    assert!(!GoogleDriveConnection::query().exists().await?);
    http.assert_nothing_sent();
    Ok(())
}

#[laravel::test(app = app_with_drive)]
async fn editing_an_item_updates_the_existing_drive_file_and_trashes_a_removed_image(
    app: Application,
) -> laravel::Result<()> {
    let owner = google_user().await?;
    let item = create!(Item {
        user_id: owner.id,
        name: "Old name",
        image_version: 1
    })
    .await?;
    create!(ItemImage {
        item_id: item.id,
        content_type: "image/jpeg",
        data: vec![1_u8, 2]
    })
    .await?;
    create!(GoogleDriveConnection {
        user_id: owner.id,
        refresh_token: "drive-refresh"
    })
    .await?;
    let http = client::fake()
        .with("oauth2.googleapis.com/token", json!({ "access_token": "drive-access" }))
        .with("www.googleapis.com/drive/v3/files/image-id", 200)
        .with(
            "www.googleapis.com/drive/v3/files*workspaceFolder*",
            json!({ "files": [{ "id": "items-folder" }] }),
        )
        .with(
            "www.googleapis.com/drive/v3/files*",
            json!({ "files": [
            { "id": "json-id", "appProperties": { "itemFile": format!("item-{}.json", item.id) } },
            { "id": "image-id", "appProperties": { "itemFile": format!("item-{}.jpg", item.id) } },
        ] }),
        )
        .with("www.googleapis.com/upload/drive/v3/files/json-id*", 200)
        .prevent_stray_requests();

    app.put(format!("/items/{}", item.id))
        .acting_as(&owner)
        .form([("name", "New name"), ("remove_image", "true")])
        .await
        .assert_redirect_to("/items");

    http.assert_sent_count(5);
    http.assert_sent(|request| {
        request.method() == Method::PATCH
            && request.url().contains("/upload/drive/v3/files/json-id")
            && body_has(request, "New name")
            && body_has(request, "\"image\": null")
    });
    http.assert_sent(|request| {
        request.method() == Method::PATCH
            && request.url().ends_with("/files/image-id")
            && request.data()["trashed"] == true
    });
    Ok(())
}

#[laravel::test(app = app_with_drive)]
async fn a_drive_failure_preserves_the_item_and_reports_the_failure(app: Application) -> laravel::Result<()> {
    let owner = google_user().await?;
    create!(GoogleDriveConnection {
        user_id: owner.id,
        refresh_token: "drive-refresh"
    })
    .await?;
    let http = client::fake()
        .with("oauth2.googleapis.com/token", 503)
        .prevent_stray_requests();

    let saved = app.post("/items").acting_as(&owner).form([("name", "封筒")]).await;
    saved.assert_redirect_to("/items");
    app.get("/items")
        .with_cookies_from(&saved)
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("items.0.name", "封筒")
        .equals(
            "driveStatus",
            "アプリに保存しましたが、Google Drive に同期できませんでした。アイテム画面から再試行してください。",
        );
    http.assert_sent_count(1);
    drop(http);

    let http = client::fake()
        .with("oauth2.googleapis.com/token", json!({ "access_token": "drive-access" }))
        .with(
            "www.googleapis.com/drive/v3/files*workspaceFolder*",
            json!({ "files": [{ "id": "items-folder" }] }),
        )
        .with("www.googleapis.com/drive/v3/files*", json!({ "files": [] }))
        .with("www.googleapis.com/upload/drive/v3/files*", 200)
        .prevent_stray_requests();
    app.put("/items/google-drive")
        .acting_as(&owner)
        .await
        .assert_redirect_to("/items");
    http.assert_sent(|request| request.method() == Method::POST && body_has(request, "封筒"));
    Ok(())
}

#[laravel::test(app = app_with_drive)]
async fn task_completion_and_reopening_sync_the_new_stock(app: Application) -> laravel::Result<()> {
    let owner = google_user().await?;
    let task = create!(Task {
        user_id: owner.id,
        title: "発送"
    })
    .await?;
    let item = create!(Item {
        user_id: owner.id,
        name: "封筒",
        stock: 10
    })
    .await?;
    create!(TaskItem {
        task_id: task.id,
        item_id: item.id,
        quantity: 3,
        prepared: true
    })
    .await?;
    create!(GoogleDriveConnection {
        user_id: owner.id,
        refresh_token: "drive-refresh"
    })
    .await?;
    let http = client::fake()
        .with("oauth2.googleapis.com/token", json!({ "access_token": "drive-access" }))
        .with(
            "www.googleapis.com/drive/v3/files*workspaceFolder*",
            json!({ "files": [{ "id": "items-folder" }] }),
        )
        .with(
            "www.googleapis.com/drive/v3/files*",
            json!({ "files": [
            { "id": "json-id", "appProperties": { "itemFile": format!("item-{}.json", item.id) } },
        ] }),
        )
        .with("www.googleapis.com/upload/drive/v3/files/json-id*", 200)
        .prevent_stray_requests();
    let route = format!("/tasks/{}/completion", task.id);

    app.put(&route).acting_as(&owner).await.assert_redirect_to("/tasks");
    app.delete(&route).acting_as(&owner).await.assert_redirect_to("/tasks");

    http.assert_sent(|request| request.method() == Method::PATCH && body_has(request, "\"stock\": 7"));
    http.assert_sent(|request| request.method() == Method::PATCH && body_has(request, "\"stock\": 10"));
    Ok(())
}

async fn google_user() -> laravel::Result<User> {
    let user = User::factory().create().await?;
    create!(SocialAccount {
        user_id: user.id,
        provider: Provider::GOOGLE,
        provider_id: "owner-google-id"
    })
    .await?;
    Ok(user)
}

fn profile(google_id: &str) -> social::User {
    let mut user: social::User = social::User::fake(google_id).into();
    user.token.refresh = Some("drive-refresh".into());
    user.token.scopes = vec![SCOPE.into()];
    user
}

fn body_has(request: &Request, text: &str) -> bool {
    request.body().windows(text.len()).any(|bytes| bytes == text.as_bytes())
}

use std::collections::HashMap;

use laravel::auth::social::{self, Driver, Profile, Provider, Tokens};
use laravel::config::social::Credentials;
use laravel::db;
use laravel::http::client;
use laravel::prelude::*;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::models::{GoogleDriveConnection, Item, ItemImage, SocialAccount};

pub const PROVIDER: &str = "google-drive";
pub const SCOPE: &str = "https://www.googleapis.com/auth/drive.file";
const TOKEN_URL: &str = "https://oauth2.googleapis.com/token";
const FILES_URL: &str = "https://www.googleapis.com/drive/v3/files";
const UPLOAD_URL: &str = "https://www.googleapis.com/upload/drive/v3/files";
const FOLDER_TYPE: &str = "application/vnd.google-apps.folder";
const FOLDER_NAME: &str = "タスク管理 - アイテム";

pub struct OAuth;

impl Driver for OAuth {
    fn authorize_url(&self) -> String {
        "https://accounts.google.com/o/oauth2/v2/auth".into()
    }

    fn token_url(&self) -> String {
        TOKEN_URL.into()
    }

    fn scopes(&self) -> &[&str] {
        &["openid", SCOPE]
    }

    async fn user(&self, tokens: &Tokens<'_>) -> Result<Profile, social::Error> {
        tokens
            .user_info("https://openidconnect.googleapis.com/v1/userinfo")
            .await
    }
}

pub fn enabled() -> bool {
    laravel::config().social.client(PROVIDER).is_some()
}

pub async fn google_account(user_id: u64) -> laravel::Result<Option<SocialAccount>> {
    SocialAccount::first_where(SocialAccount::user_id.eq(user_id) & SocialAccount::provider.eq(Provider::GOOGLE)).await
}

pub async fn connected(user_id: u64) -> laravel::Result<bool> {
    GoogleDriveConnection::query()
        .filter(GoogleDriveConnection::user_id.eq(user_id))
        .exists()
        .await
}

pub async fn sync_changes(user_id: u64, ids: &[u64], redirect: Redirect) -> Redirect {
    if ids.is_empty() || !enabled() {
        return redirect;
    }
    if let Err(error) = sync(user_id, Some(ids)).await {
        tracing::warn!(user_id, %error, "could not sync item changes to Google Drive");
        return redirect.with(
            "drive_status",
            "アプリに保存しましたが、Google Drive に同期できませんでした。アイテム画面から再試行してください。",
        );
    }
    redirect
}

pub async fn sync(user_id: u64, ids: Option<&[u64]>) -> laravel::Result<bool> {
    let config = laravel::config();
    let Some(credentials) = config.social.client(PROVIDER) else {
        return Ok(false);
    };

    db::transaction(async |_| {
        // Read the items after acquiring the lock so overlapping syncs write the latest state.
        let connection = GoogleDriveConnection::query()
            .filter(GoogleDriveConnection::user_id.eq(user_id))
            .lock_for_update()
            .first()
            .await?;
        let Some(connection) = connection else {
            return Ok(false);
        };

        let drive = Drive::new(credentials, &connection.refresh_token).await?;
        let folder = drive.folder(user_id).await?;
        let mut items = Item::query().filter(Item::user_id.eq(user_id));
        if let Some(ids) = ids {
            items = items.filter(Item::id.is_in(ids));
        }
        let files = drive.list(format!("'{folder}' in parents and trashed = false")).await?;
        let files: HashMap<_, _> = files
            .iter()
            .filter_map(|file| file.app_properties.get("itemFile").map(|key| (key.as_str(), file)))
            .collect();

        for item in items.order_by(Item::id.asc()).get().await? {
            drive.sync_item(&folder, &files, item).await?;
        }

        Ok(true)
    })
    .await
}

struct Drive {
    access_token: String,
}

#[derive(Deserialize)]
struct AccessToken {
    access_token: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct File {
    id: String,
    #[serde(default)]
    app_properties: HashMap<String, String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct FilePage {
    #[serde(default)]
    files: Vec<File>,
    next_page_token: Option<String>,
}

impl Drive {
    async fn new(credentials: &Credentials, refresh_token: &str) -> laravel::Result<Self> {
        let token: AccessToken = client::post(TOKEN_URL)
            .timeout(10.seconds())
            .form([
                ("client_id", credentials.client_id.as_str()),
                ("client_secret", credentials.client_secret.as_str()),
                ("grant_type", "refresh_token"),
                ("refresh_token", refresh_token),
            ])
            .ensure_successful()
            .send()
            .await?
            .json()?;
        Ok(Self {
            access_token: token.access_token,
        })
    }

    async fn folder(&self, user_id: u64) -> laravel::Result<String> {
        let marker = format!("items-{user_id}");
        let folders = self
            .list(format!(
                "mimeType = '{FOLDER_TYPE}' and 'me' in owners and trashed = false and \
                 appProperties has {{ key='workspaceFolder' and value='{marker}' }}"
            ))
            .await?;
        if let Some(folder) = folders.into_iter().next() {
            return Ok(folder.id);
        }

        let folder: File = client::post(FILES_URL)
            .token(&self.access_token)
            .timeout(10.seconds())
            .query([("fields", "id")])
            .json(json!({
                "name": FOLDER_NAME,
                "mimeType": FOLDER_TYPE,
                "appProperties": { "workspaceFolder": marker },
            }))
            .ensure_successful()
            .send()
            .await?
            .json()?;
        Ok(folder.id)
    }

    async fn list(&self, query: String) -> laravel::Result<Vec<File>> {
        let mut files = Vec::new();
        let mut page_token = None;
        loop {
            let mut request = client::get(FILES_URL)
                .token(&self.access_token)
                .timeout(10.seconds())
                .query([
                    ("q", query.as_str()),
                    ("fields", "nextPageToken,files(id,appProperties)"),
                    ("orderBy", "createdTime"),
                    ("pageSize", "100"),
                ]);
            if let Some(token) = &page_token {
                request = request.query([("pageToken", token)]);
            }
            let page: FilePage = request.ensure_successful().send().await?.json()?;
            files.extend(page.files);
            page_token = page.next_page_token;
            if page_token.is_none() {
                return Ok(files);
            }
        }
    }

    async fn sync_item(&self, folder: &str, files: &HashMap<&str, &File>, item: Item) -> laravel::Result<()> {
        let image_name = format!("item-{}.jpg", item.id);
        let image_file = files.get(image_name.as_str()).copied();
        let image = if item.image_version.is_some() {
            Some(
                ItemImage::query()
                    .filter(ItemImage::item_id.eq(item.id))
                    .first_or_fail()
                    .await?,
            )
        } else {
            None
        };

        if let Some(image) = &image {
            self.upload(folder, image_file, &image_name, &image.content_type, &image.data)
                .await?;
        }

        let data_name = format!("item-{}.json", item.id);
        let data = serde_json::to_vec_pretty(&json!({
            "id": item.id,
            "name": item.name,
            "description": item.description,
            "category": item.category,
            "stock": item.stock,
            "image": image.as_ref().map(|_| &image_name),
        }))?;
        self.upload(
            folder,
            files.get(data_name.as_str()).copied(),
            &data_name,
            "application/json",
            &data,
        )
        .await?;

        if let (None, Some(previous)) = (image, image_file) {
            client::patch(format!("{FILES_URL}/{}", previous.id))
                .token(&self.access_token)
                .timeout(10.seconds())
                .json(json!({ "trashed": true }))
                .ensure_successful()
                .send()
                .await?;
        }

        Ok(())
    }

    async fn upload(
        &self,
        folder: &str,
        existing: Option<&File>,
        name: &str,
        mime_type: &str,
        data: &[u8],
    ) -> laravel::Result<()> {
        let mut metadata = json!({ "name": name, "mimeType": mime_type });
        let request = match existing {
            Some(file) => client::patch(format!("{UPLOAD_URL}/{}", file.id)),
            None => {
                metadata["parents"] = json!([folder]);
                metadata["appProperties"] = json!({ "itemFile": name });
                client::post(UPLOAD_URL)
            }
        };
        let (body, content_type) = multipart(metadata, mime_type, data);

        request
            .token(&self.access_token)
            .timeout(10.seconds())
            .query([("uploadType", "multipart"), ("fields", "id")])
            .body(body, content_type)
            .ensure_successful()
            .send()
            .await?;
        Ok(())
    }
}

fn multipart(metadata: Value, mime_type: &str, data: &[u8]) -> (Vec<u8>, String) {
    let boundary = laravel::str::random(40);
    let mut body = format!(
        "--{boundary}\r\nContent-Type: application/json; charset=UTF-8\r\n\r\n{metadata}\r\n\
         --{boundary}\r\nContent-Type: {mime_type}\r\n\r\n"
    )
    .into_bytes();
    body.extend_from_slice(data);
    body.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());
    (body, format!("multipart/related; boundary={boundary}"))
}

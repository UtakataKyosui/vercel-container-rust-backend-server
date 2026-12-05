use laravel::crypt::Encrypted;
use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct GoogleDriveConnection {
    pub id: u64,
    pub user_id: u64,
    #[serde(skip)]
    pub refresh_token: Encrypted<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

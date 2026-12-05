use laravel::model::model;
use laravel::time::Timestamp;

/// Image bytes live apart from `items` so listing items never loads them.
#[model]
pub struct ItemImage {
    pub id: u64,
    pub item_id: u64,
    pub content_type: String,
    pub data: Vec<u8>,
    #[serde(skip)]
    pub created_at: Timestamp,
    #[serde(skip)]
    pub updated_at: Timestamp,
}

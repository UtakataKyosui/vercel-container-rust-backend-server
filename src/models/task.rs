use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct Task {
    pub id: u64,
    #[serde(skip)]
    pub user_id: u64,
    pub title: String,
    #[default]
    pub completed: bool,
    #[serde(skip)]
    pub created_at: Timestamp,
    #[serde(skip)]
    pub updated_at: Timestamp,
}

impl Task {
    pub async fn find_for_user(user_id: u64, id: u64) -> laravel::Result<Self> {
        Self::query()
            .filter(Self::user_id.eq(user_id) & Self::id.eq(id))
            .first_or_fail()
            .await
    }
}

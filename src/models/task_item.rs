use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct TaskItem {
    pub id: u64,
    pub task_id: u64,
    pub item_id: u64,
    #[default]
    pub prepared: bool,
    #[default]
    pub quantity: i32,
    #[serde(skip)]
    pub created_at: Timestamp,
    #[serde(skip)]
    pub updated_at: Timestamp,
}

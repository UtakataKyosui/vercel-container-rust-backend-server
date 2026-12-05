use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct TaskPrerequisite {
    pub id: u64,
    pub task_id: u64,
    pub prerequisite_id: u64,
    #[serde(skip)]
    pub created_at: Timestamp,
    #[serde(skip)]
    pub updated_at: Timestamp,
}

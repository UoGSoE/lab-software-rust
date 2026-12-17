use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::User;

/// A poor man's activity log: who did something noteworthy, and what.
#[model]
pub struct ActivityLog {
    pub id: u64,
    pub user_id: Option<u64>,
    pub message: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<Option<User>>,
}

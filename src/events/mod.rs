use laravel::event::Event;

use crate::models::User;

/// Something an admin will one day want to ask "who did that?" about. Recorded in the activity log.
#[derive(Event)]
pub struct SomethingNoteworthyHappened {
    pub user_id: Option<u64>,
    pub message: String,
}

impl SomethingNoteworthyHappened {
    pub fn by(user: &User, message: impl Into<String>) -> Self {
        Self {
            user_id: Some(user.id),
            message: message.into(),
        }
    }
}

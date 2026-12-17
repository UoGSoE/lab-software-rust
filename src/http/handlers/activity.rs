use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::models::{ActivityLog, User};

#[laravel::query]
#[derive(Serialize)]
pub struct ActivityFilters {
    #[default]
    #[validate(max_length(100))]
    search: String,
    user: Option<u64>,
}

pub async fn index(Query(filters): Query<ActivityFilters>) -> laravel::Result<Page> {
    let mut logs = ActivityLog::query()
        .with(ActivityLog::user)
        .order_by(ActivityLog::id.desc());

    if !filters.search.trim().is_empty() {
        logs = logs.filter(ActivityLog::message.contains(filters.search.trim()));
    }
    if let Some(user_id) = filters.user {
        logs = logs.filter(ActivityLog::user_id.eq(user_id));
    }

    let logs = logs.paginate(50).await?.with_query_string().map(LogRow::from);
    let people_in_the_log = laravel::db::table("activity_logs").select(["user_id"]);
    let people: Vec<Person> = User::query()
        .filter(User::id.is_in(people_in_the_log))
        .order_by(User::surname.asc())
        .order_by(User::forenames.asc())
        .get()
        .await?
        .into_iter()
        .map(|user| Person {
            id: user.id,
            name: user.full_name(),
        })
        .collect();

    Ok(inertia::render("Activity/Index", props! { logs, people, filters }))
}

#[derive(Serialize)]
struct Person {
    id: u64,
    name: String,
}

#[derive(Serialize)]
struct LogRow {
    id: u64,
    who: Option<String>,
    message: String,
    created_at: Timestamp,
}

impl From<ActivityLog> for LogRow {
    fn from(log: ActivityLog) -> Self {
        Self {
            id: log.id,
            who: log.user.as_ref().map(User::full_name),
            message: log.message,
            created_at: log.created_at,
        }
    }
}

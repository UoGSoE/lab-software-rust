use laravel::event::{Event, listener};
use laravel::model::create;

use crate::events::SomethingNoteworthyHappened;
use crate::models::ActivityLog;

#[listener]
pub async fn record_activity(event: Event<SomethingNoteworthyHappened>) -> laravel::Result<()> {
    create!(ActivityLog {
        user_id: event.user_id,
        message: event.message.clone(),
    })
    .await?;

    Ok(())
}

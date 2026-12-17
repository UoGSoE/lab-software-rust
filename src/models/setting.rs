use laravel::model::{create, model};
use laravel::time::Timestamp;
use laravel::time::civil::Date;

/// The app's settings. There is only ever one row.
#[model]
pub struct Setting {
    pub id: u64,
    pub requests_open_on: Option<Date>,
    pub requests_close_on: Option<Date>,
    #[default]
    pub reminder_days: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Setting {
    pub async fn current() -> laravel::Result<Setting> {
        if let Some(setting) = Setting::query().first().await? {
            return Ok(setting);
        }

        create!(Setting { reminder_days: 7 }).await
    }

    /// Whether staff may sign off and request software on this day. Both dates are included.
    pub fn requests_are_open_on(&self, day: Date) -> bool {
        match (self.requests_open_on, self.requests_close_on) {
            (Some(opens), Some(closes)) => opens <= day && day <= closes,
            _ => false,
        }
    }

    /// Today's date in the UK. Laravel's clock runs in UTC, which is an hour behind in summer.
    pub fn today() -> laravel::Result<Date> {
        Ok(laravel::now().in_tz("Europe/London")?.date())
    }
}

// Each test file uses its own subset of these helpers.
#![allow(dead_code)]

use app::models::Setting;
use laravel::model::create;
use laravel::prelude::ToSpan;

/// Opens software requests from yesterday until tomorrow, so staff can sign off and change software.
pub async fn open_software_requests() -> laravel::Result<Setting> {
    requests_open_between(-1, 1).await
}

/// Sets the request period relative to today: `requests_open_between(-5, 0)` closes at the end of today.
pub async fn requests_open_between(opens_in_days: i32, closes_in_days: i32) -> laravel::Result<Setting> {
    let today = Setting::today()?;

    create!(Setting {
        requests_open_on: today.checked_add(opens_in_days.days())?,
        requests_close_on: today.checked_add(closes_in_days.days())?,
        reminder_days: 7,
    })
    .await
}

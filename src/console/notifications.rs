use laravel::console::{Console, command};
use laravel::mail;
use laravel::prelude::*;

use crate::mail::{SystemClosing, SystemOpen};
use crate::models::{AcademicSession, Course, Setting, User};

/// Spreads a batch of emails over half an hour so the mail server isn't hit all at once.
fn stagger(position: usize) -> laravel::time::Span {
    let minutes = i64::try_from(position % 30).unwrap_or(0) + 1;

    minutes.minutes()
}

/// Email everyone on the day software requests open.
#[command("labsoftware:notify-system-open")]
pub async fn notify_system_open(console: &mut Console) -> laravel::Result<()> {
    let setting = Setting::current().await?;

    if setting.requests_open_on != Some(Setting::today()?) {
        console.info("Software requests don't open today.");

        return Ok(());
    }

    let users = User::query().order_by(User::id.asc()).get().await?;

    for (position, user) in users.iter().enumerate() {
        mail::to(user)
            .queue(SystemOpen::for_user(user).await?)
            .delay(stagger(position))
            .await?;
    }

    console.success(format!("Queued {} emails.", users.len()));

    Ok(())
}

/// Remind staff who haven't signed anything off that requests close soon.
#[command("labsoftware:notify-closing-deadline")]
pub async fn notify_closing_deadline(console: &mut Console) -> laravel::Result<()> {
    let setting = Setting::current().await?;
    let Some(closes_on) = setting.requests_close_on else {
        console.info("No closing date is set.");

        return Ok(());
    };

    if closes_on.checked_sub(setting.reminder_days.days())? != Setting::today()? {
        console.info("Today isn't the day for closing reminders.");

        return Ok(());
    }

    let current = AcademicSession::current().await?;
    let users = User::query()
        .filter(User::is_admin.eq(false))
        .doesnt_have_where(User::courses, Course::academic_session_id.eq(current.id))
        .order_by(User::id.asc())
        .get()
        .await?;

    for (position, user) in users.iter().enumerate() {
        mail::to(user)
            .queue(SystemClosing::new(closes_on))
            .delay(stagger(position))
            .await?;
    }

    console.success(format!("Queued {} emails.", users.len()));

    Ok(())
}

mod import;
mod inspire;
mod notifications;

use laravel::schedule::{self, Schedule};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    // The scheduler runs in UTC, so these go out at 08:45 and 08:48 UK time in summer.
    schedule.command("labsoftware:notify-system-open").daily_at("07:45");
    schedule
        .command("labsoftware:notify-closing-deadline")
        .daily_at("07:48");
}

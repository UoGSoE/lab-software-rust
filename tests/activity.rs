mod common;

use app::events::SomethingNoteworthyHappened;
use app::http::handlers::{academic_sessions, activity, college_wide, settings, software_removals};
use app::models::{AcademicSession, ActivityLog, Course, Software, User};
use laravel::event;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn noteworthy_events_are_recorded_in_the_activity_log(_app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    SomethingNoteworthyHappened::by(&admin, "Did something brave.")
        .dispatch()
        .await?;

    let log = ActivityLog::query().first().await?.expect("the event was recorded");
    assert_eq!(log.user_id, Some(admin.id));
    assert_eq!(log.message, "Did something brave.");

    Ok(())
}

#[laravel::test]
async fn admin_actions_are_noteworthy(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let current = create!(AcademicSession::factory() { name: "2027-2028", is_default: true }).await?;
    common::open_software_requests().await?;
    let matlab = create!(Software::factory() { name: "Matlab", course_id: None })
        .recycle(&current)
        .await?;
    let events = event::fake();

    app.put(route!(settings::update_request_period)?)
        .acting_as(&admin)
        .form([
            ("requests_open_on", "2028-01-10"),
            ("requests_close_on", "2028-01-24"),
            ("reminder_days", "7"),
        ])
        .await
        .assert_redirect();
    app.post(route!(software_removals::store, &matlab)?)
        .acting_as(&admin)
        .await
        .assert_redirect();
    app.delete(route!(software_removals::destroy, &matlab)?)
        .acting_as(&admin)
        .await
        .assert_redirect();
    app.post(route!(college_wide::store)?)
        .acting_as(&admin)
        .form([("name", "Python")])
        .await
        .assert_redirect();
    app.post(route!(academic_sessions::store)?)
        .acting_as(&admin)
        .form([("name", "2028-2029")])
        .await
        .assert_redirect();

    let messages: Vec<String> = events
        .dispatched::<SomethingNoteworthyHappened>()
        .iter()
        .inspect(|event| assert_eq!(event.user_id, Some(admin.id)))
        .map(|event| event.message.clone())
        .collect();
    assert_eq!(
        messages,
        [
            "Set software requests to open on 10 January 2028 and close on 24 January 2028, with reminders 7 days before closing.",
            "Marked the college-wide software Matlab for removal.",
            "Kept the college-wide software Matlab after all.",
            "Added Python to the college-wide software.",
            "Started 2028-2029, copying the courses and software from 2027-2028.",
        ]
    );

    Ok(())
}

#[laravel::test]
async fn academics_everyday_changes_are_not_logged(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let current = AcademicSession::factory().current().create().await?;
    common::open_software_requests().await?;
    let course = create!(Course::factory() { academic_session: &current }).await?;
    let software = create!(Software::factory() { course: &course })
        .recycle(&current)
        .await?;
    let events = event::fake();

    app.post(route!(software_removals::store, &software)?)
        .acting_as(&user)
        .await
        .assert_redirect();

    events.assert_not_dispatched::<SomethingNoteworthyHappened>();

    Ok(())
}

#[laravel::test]
async fn admins_can_search_and_filter_the_activity_log(app: Application) -> laravel::Result<()> {
    let admin = create!(User::factory() { surname: "User", forenames: "Admin", is_admin: true }).await?;
    let other = User::factory().admin().create().await?;
    SomethingNoteworthyHappened::by(&admin, "Added Matlab to the college-wide software.")
        .dispatch()
        .await?;
    SomethingNoteworthyHappened::by(&other, "Added Python to the college-wide software.")
        .dispatch()
        .await?;
    SomethingNoteworthyHappened::by(&admin, "Started 2028-2029.")
        .dispatch()
        .await?;

    app.get(route!(activity::index)?)
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("Activity/Index")
        .has_count("logs.data", 3)
        .equals("logs.data.0.message", "Started 2028-2029.")
        .equals("logs.data.0.who", "Admin User")
        .has_count("people", 2);

    app.get("/activity?search=matlab")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("logs.data", 1)
        .equals("logs.data.0.message", "Added Matlab to the college-wide software.");

    app.get(format!("/activity?user={}", other.id))
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("logs.data", 1)
        .equals("logs.data.0.message", "Added Python to the college-wide software.");

    Ok(())
}

#[laravel::test]
async fn only_admins_can_see_the_activity_log(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get(route!(activity::index)?)
        .acting_as(&user)
        .await
        .assert_forbidden();

    Ok(())
}

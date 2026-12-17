use app::http::handlers::schools;
use app::models::{AcademicSession, School, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn only_admins_can_see_the_settings(app: Application) -> laravel::Result<()> {
    let staff = User::factory().create().await?;
    AcademicSession::factory().current().create().await?;

    app.get("/settings").await.assert_redirect_to("/login");
    app.get("/settings").acting_as(&staff).await.assert_forbidden();

    app.put("/settings/request-period")
        .acting_as(&staff)
        .form([
            ("requests_open_on", "2027-04-08"),
            ("requests_close_on", "2027-04-25"),
            ("reminder_days", "7"),
        ])
        .await
        .assert_forbidden();

    app.post(route!(schools::store)?)
        .acting_as(&staff)
        .form([("name", "Music"), ("course_prefix", "MUS")])
        .await
        .assert_forbidden();

    app.assert_database_count("schools", 0).await;

    Ok(())
}

#[laravel::test]
async fn admins_see_the_schools_and_academic_sessions(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    create!(AcademicSession::factory() { name: "2026-2027", is_default: true }).await?;
    create!(AcademicSession::factory() { name: "2025-2026" }).await?;
    create!(School::factory() { name: "Physics", course_prefix: "PHAS" }).await?;
    create!(School::factory() { name: "Engineering", course_prefix: "ENG" }).await?;

    app.get("/settings")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("Settings/Index")
        .equals("schools.0.name", "Engineering")
        .equals("schools.1.name", "Physics")
        .equals("academicSessions.0.name", "2026-2027")
        .equals("academicSessions.0.is_default", true)
        .equals("academicSessions.1.name", "2025-2026")
        .equals("requestPeriod.requests_open_on", json!(null));

    Ok(())
}

#[laravel::test]
async fn admins_can_set_the_software_request_period(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    AcademicSession::factory().current().create().await?;

    app.put("/settings/request-period")
        .acting_as(&admin)
        .from("/settings")
        .form([
            ("requests_open_on", "2027-04-08"),
            ("requests_close_on", "2027-04-25"),
            ("reminder_days", "3"),
        ])
        .await
        .assert_redirect_back_without_errors();

    app.assert_database_has(
        "settings",
        json!({ "requests_open_on": "2027-04-08", "requests_close_on": "2027-04-25", "reminder_days": 3 }),
    )
    .await;
    app.assert_database_count("settings", 1).await;

    app.get("/settings")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("requestPeriod.requests_open_on", "2027-04-08")
        .equals("requestPeriod.reminder_days", 3);

    Ok(())
}

#[laravel::test]
async fn the_request_period_cannot_close_before_it_opens(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    AcademicSession::factory().current().create().await?;

    app.put("/settings/request-period")
        .acting_as(&admin)
        .from("/settings")
        .form([
            ("requests_open_on", "2027-04-25"),
            ("requests_close_on", "2027-04-08"),
            ("reminder_days", "-1"),
        ])
        .await
        .assert_redirect_back_with_errors(&["requests_close_on", "reminder_days"]);

    Ok(())
}

#[laravel::test]
async fn admins_can_add_a_school(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.post(route!(schools::store)?)
        .acting_as(&admin)
        .from("/settings")
        .form([("name", "Music"), ("course_prefix", "mus")])
        .await
        .assert_redirect_back_without_errors();

    app.assert_database_has("schools", json!({ "name": "Music", "course_prefix": "MUS" }))
        .await;

    Ok(())
}

#[laravel::test]
async fn school_names_and_prefixes_must_be_unique(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let physics = create!(School::factory() { name: "Physics", course_prefix: "PHAS" }).await?;
    create!(School::factory() { name: "Engineering", course_prefix: "ENG" }).await?;

    app.post(route!(schools::store)?)
        .acting_as(&admin)
        .from("/settings")
        .form([("name", "Physics"), ("course_prefix", "phas")])
        .await
        .assert_redirect_back_with_errors(&["name", "course_prefix"]);

    app.put(route!(schools::update, &physics)?)
        .acting_as(&admin)
        .from("/settings")
        .form([("name", "Physics"), ("course_prefix", "ENG")])
        .await
        .assert_redirect_back_with_errors(&["course_prefix"]);

    app.put(route!(schools::update, &physics)?)
        .acting_as(&admin)
        .from("/settings")
        .form([("name", "Physics and Astronomy"), ("course_prefix", "phas")])
        .await
        .assert_redirect_back_without_errors();

    app.assert_database_has(
        "schools",
        json!({ "id": physics.id, "name": "Physics and Astronomy", "course_prefix": "PHAS" }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn admins_can_remove_a_school(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let music = School::factory().create().await?;
    let physics = School::factory().create().await?;

    app.delete(route!(schools::destroy, &music)?)
        .acting_as(&admin)
        .await
        .assert_redirect();

    app.assert_database_missing("schools", json!({ "id": music.id })).await;
    app.assert_database_has("schools", json!({ "id": physics.id })).await;

    Ok(())
}

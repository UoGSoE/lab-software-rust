mod common;

use app::http::handlers::{course_sign_offs, software, software_removals};
use app::models::{AcademicSession, Course, Software, User};
use laravel::model::create;
use laravel::testing::prelude::*;

async fn course_with_software(session: &AcademicSession) -> laravel::Result<(Course, Software)> {
    let course = create!(Course::factory() { code: "ENG1001", academic_session: session }).await?;
    let software = create!(Software::factory() { course: &course })
        .recycle(session)
        .await?;

    Ok((course, software))
}

#[laravel::test]
async fn staff_cannot_change_anything_while_requests_are_closed(app: Application) -> laravel::Result<()> {
    let staff = User::factory().create().await?;
    let current = AcademicSession::factory().current().create().await?;
    let (course, installed) = course_with_software(&current).await?;

    app.get("/")
        .acting_as(&staff)
        .await
        .assert_inertia()
        .equals("canEdit", false);

    app.post(route!(course_sign_offs::store, &course)?)
        .acting_as(&staff)
        .await
        .assert_forbidden();

    app.post(route!(software::store)?)
        .acting_as(&staff)
        .form([("name", "Matlab"), ("course_code", "ENG1001")])
        .await
        .assert_forbidden();

    app.put(route!(software::update, &installed)?)
        .acting_as(&staff)
        .form([("name", "Matlab"), ("course_code", "ENG1001")])
        .await
        .assert_forbidden();

    app.post(route!(software_removals::store, &installed)?)
        .acting_as(&staff)
        .await
        .assert_forbidden();

    app.assert_database_count("course_user", 0).await;
    app.assert_database_count("software", 1).await;

    Ok(())
}

#[laravel::test]
async fn requests_close_once_the_closing_date_has_passed(app: Application) -> laravel::Result<()> {
    let staff = User::factory().create().await?;
    let current = AcademicSession::factory().current().create().await?;
    let (course, _) = course_with_software(&current).await?;
    common::requests_open_between(-10, -1).await?;

    app.get("/")
        .acting_as(&staff)
        .await
        .assert_inertia()
        .equals("canEdit", false);

    app.post(route!(course_sign_offs::store, &course)?)
        .acting_as(&staff)
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn requests_are_open_on_the_closing_day_itself(app: Application) -> laravel::Result<()> {
    let staff = User::factory().create().await?;
    let current = AcademicSession::factory().current().create().await?;
    let (course, _) = course_with_software(&current).await?;
    common::requests_open_between(-10, 0).await?;

    app.get("/")
        .acting_as(&staff)
        .await
        .assert_inertia()
        .equals("canEdit", true);

    app.post(route!(course_sign_offs::store, &course)?)
        .acting_as(&staff)
        .await
        .assert_redirect();

    app.assert_database_count("course_user", 1).await;

    Ok(())
}

#[laravel::test]
async fn requests_are_open_on_the_opening_day_itself(app: Application) -> laravel::Result<()> {
    let staff = User::factory().create().await?;
    let current = AcademicSession::factory().current().create().await?;
    let (course, _) = course_with_software(&current).await?;
    common::requests_open_between(0, 10).await?;

    app.post(route!(course_sign_offs::store, &course)?)
        .acting_as(&staff)
        .await
        .assert_redirect();

    app.assert_database_count("course_user", 1).await;

    Ok(())
}

#[laravel::test]
async fn admins_can_change_things_while_requests_are_closed(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let current = AcademicSession::factory().current().create().await?;
    let (course, installed) = course_with_software(&current).await?;

    app.get("/")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("canEdit", true);

    app.post(route!(course_sign_offs::store, &course)?)
        .acting_as(&admin)
        .await
        .assert_redirect();

    app.post(route!(software_removals::store, &installed)?)
        .acting_as(&admin)
        .await
        .assert_redirect();

    app.assert_database_count("course_user", 1).await;

    Ok(())
}

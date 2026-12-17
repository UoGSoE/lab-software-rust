mod common;

use app::http::handlers::course_sign_offs;
use app::models::{AcademicSession, Course, School, Software, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_home_page_lists_courses_from_the_current_academic_session(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let current = AcademicSession::factory().current().create().await?;
    let previous = AcademicSession::factory().create().await?;
    add_course(&current, "ENG1001", "Matlab").await?;
    add_course(&previous, "ENG2002", "Matlab").await?;

    app.get("/")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Courses/Index")
        .equals("academicSession", current.name.clone())
        .has_count("courses.data", 1)
        .equals("courses.data.0.code", "ENG1001");

    Ok(())
}

#[laravel::test]
async fn admins_see_the_academic_session_stored_in_their_session(app: Application) -> laravel::Result<()> {
    let user = User::factory().admin().create().await?;
    let current = AcademicSession::factory().current().create().await?;
    let previous = AcademicSession::factory().create().await?;
    add_course(&current, "ENG1001", "Matlab").await?;
    add_course(&previous, "ENG2002", "Matlab").await?;

    app.get("/")
        .acting_as(&user)
        .with_session(json!({ "academic_session_id": previous.id }))
        .await
        .assert_inertia()
        .has_count("courses.data", 1)
        .equals("courses.data.0.code", "ENG2002");

    Ok(())
}

#[laravel::test]
async fn courses_can_be_filtered_by_school_prefix_and_course_code(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let current = AcademicSession::factory().current().create().await?;
    add_course(&current, "ENG1001", "Matlab").await?;
    add_course(&current, "ENG5123", "Matlab").await?;
    add_course(&current, "PHAS1001", "Matlab").await?;

    app.get("/?school=ENG")
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("courses.data", 2);

    app.get("/?school=ENG&course=512")
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("courses.data", 1)
        .equals("courses.data.0.code", "ENG5123");

    Ok(())
}

#[laravel::test]
async fn the_software_filter_matches_courses_and_only_shows_matching_software(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let current = AcademicSession::factory().current().create().await?;
    let course = add_course(&current, "ENG1001", "Matlab").await?;
    create!(Software::factory() { name: "AutoCAD", course: &course })
        .recycle(&current)
        .await?;
    add_course(&current, "PHAS1001", "Python").await?;

    app.get("/?software=matlab")
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("courses.data", 1)
        .has_count("courses.data.0.software", 1)
        .equals("courses.data.0.software.0.name", "Matlab");

    Ok(())
}

#[laravel::test]
async fn courses_without_any_software_are_not_listed(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let current = AcademicSession::factory().current().create().await?;
    create!(Course::factory() { code: "ENG1001", academic_session: &current }).await?;

    app.get("/")
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("courses.data", 0);

    Ok(())
}

#[laravel::test]
async fn the_home_page_lists_the_schools_for_the_filter(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    AcademicSession::factory().current().create().await?;
    create!(School {
        name: "Physics",
        course_prefix: "PHAS"
    })
    .await?;
    create!(School {
        name: "Engineering",
        course_prefix: "ENG"
    })
    .await?;

    app.get("/")
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("schools", 2)
        .equals("schools.0.name", "Engineering");

    Ok(())
}

async fn add_course(session: &AcademicSession, code: &str, software: &str) -> laravel::Result<Course> {
    let course = create!(Course::factory() { code, academic_session: session }).await?;

    create!(Software::factory() { name: software, course: &course })
        .recycle(session)
        .await?;

    Ok(course)
}

#[laravel::test]
async fn guests_are_sent_to_the_login_page(app: Application) -> laravel::Result<()> {
    AcademicSession::factory().current().create().await?;

    app.get("/").await.assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn courses_show_whether_the_user_has_signed_them_off(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let current = AcademicSession::factory().current().create().await?;
    common::open_software_requests().await?;
    let signed_off = add_course(&current, "ENG1001", "Matlab").await?;
    add_course(&current, "ENG2002", "Matlab").await?;
    let other_course = add_course(&current, "ENG3003", "Matlab").await?;
    let someone_else = User::factory().create().await?;
    signed_off.users().attach(&user).await?;
    other_course.users().attach(&someone_else).await?;

    app.get("/")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("courses.data.0.signed_off", true)
        .equals("courses.data.1.signed_off", false)
        .equals("courses.data.2.signed_off", false);

    Ok(())
}

#[laravel::test]
async fn staff_can_sign_off_a_course(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let current = AcademicSession::factory().current().create().await?;
    common::open_software_requests().await?;
    let course = add_course(&current, "ENG1001", "Matlab").await?;

    app.post(route!(course_sign_offs::store, &course)?)
        .acting_as(&user)
        .from("/")
        .follow_redirects()
        .await
        .assert_inertia()
        .flash(
            "flux:toast",
            json!({ "text": "ENG1001 signed off!", "variant": "success" }),
        )
        .equals("courses.data.0.signed_off", true);

    app.assert_database_has("course_user", json!({ "course_id": course.id, "user_id": user.id }))
        .await;

    Ok(())
}

#[laravel::test]
async fn signing_off_twice_only_records_it_once(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let current = AcademicSession::factory().current().create().await?;
    common::open_software_requests().await?;
    let course = add_course(&current, "ENG1001", "Matlab").await?;

    for _ in 0..2 {
        app.post(route!(course_sign_offs::store, &course)?)
            .acting_as(&user)
            .await
            .assert_redirect();
    }

    app.assert_database_count("course_user", 1).await;

    Ok(())
}

#[laravel::test]
async fn courses_from_another_academic_session_cannot_be_signed_off(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    AcademicSession::factory().current().create().await?;
    common::open_software_requests().await?;
    let previous = AcademicSession::factory().create().await?;
    let old_course = add_course(&previous, "ENG1001", "Matlab").await?;

    app.post(route!(course_sign_offs::store, &old_course)?)
        .acting_as(&user)
        .await
        .assert_not_found();

    app.assert_database_count("course_user", 0).await;

    Ok(())
}

#[laravel::test]
async fn guests_cannot_sign_off_courses(app: Application) -> laravel::Result<()> {
    let current = AcademicSession::factory().current().create().await?;
    let course = add_course(&current, "ENG1001", "Matlab").await?;

    app.post(route!(course_sign_offs::store, &course)?)
        .await
        .assert_redirect_to("/login");

    app.assert_database_count("course_user", 0).await;

    Ok(())
}

#[laravel::test]
async fn the_course_list_only_sends_the_fields_the_page_shows(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let current = AcademicSession::factory().current().create().await?;
    add_course(&current, "ENG1001", "Matlab").await?;

    app.get("/")
        .acting_as(&user)
        .await
        .assert_inertia()
        .first("courses.data", |course| {
            course
                .has("id")
                .equals("code", "ENG1001")
                .has("title")
                .equals("signed_off", false)
                .first("software", |software| {
                    software
                        .has("id")
                        .equals("name", "Matlab")
                        .has("version")
                        .has("os")
                        .has("lab")
                        .has("config")
                        .has("notes")
                        .has("is_free")
                        .has("removed_at")
                })
        });

    Ok(())
}

#[laravel::test]
async fn staff_always_see_the_current_academic_session(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let current = AcademicSession::factory().current().create().await?;
    let previous = AcademicSession::factory().create().await?;
    add_course(&current, "ENG1001", "Matlab").await?;
    add_course(&previous, "ENG2002", "Matlab").await?;

    app.get("/")
        .acting_as(&user)
        .with_session(json!({ "academic_session_id": previous.id }))
        .await
        .assert_inertia()
        .has_count("courses.data", 1)
        .equals("courses.data.0.code", "ENG1001");

    Ok(())
}

#[laravel::test]
async fn admins_can_switch_to_a_past_year_to_look_at_it(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let current = create!(AcademicSession::factory() { name: "2026-2027", is_default: true }).await?;
    let previous = create!(AcademicSession::factory() { name: "2025-2026" }).await?;
    common::open_software_requests().await?;
    add_course(&previous, "ENG2002", "Matlab").await?;

    app.post(format!("/academic-sessions/{}/switch", previous.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/")
        .assert_session_has("academic_session_id", previous.id);

    app.get("/")
        .acting_as(&admin)
        .with_session(json!({ "academic_session_id": previous.id }))
        .await
        .assert_inertia()
        .equals("academicSession", "2025-2026")
        .equals("isPastYear", true)
        .equals("canEdit", false)
        .equals("academicSessions.0.name", "2026-2027")
        .equals("academicSessions.1.name", "2025-2026");

    app.get("/")
        .acting_as(&admin)
        .with_session(json!({ "academic_session_id": current.id }))
        .await
        .assert_inertia()
        .equals("isPastYear", false)
        .equals("canEdit", true);

    Ok(())
}

#[laravel::test]
async fn staff_cannot_switch_years_and_are_not_offered_them(app: Application) -> laravel::Result<()> {
    let staff = User::factory().create().await?;
    AcademicSession::factory().current().create().await?;
    let previous = create!(AcademicSession::factory() { name: "2020-2021" }).await?;

    app.post(format!("/academic-sessions/{}/switch", previous.id))
        .acting_as(&staff)
        .await
        .assert_forbidden();

    app.get("/")
        .acting_as(&staff)
        .await
        .assert_inertia()
        .has_count("academicSessions", 0)
        .equals("isPastYear", false);

    Ok(())
}

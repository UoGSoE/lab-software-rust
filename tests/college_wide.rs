mod common;

use app::http::handlers::{college_wide, software, software_removals};
use app::models::{AcademicSession, Course, Software, User};
use laravel::model::create;
use laravel::testing::prelude::*;

async fn college_wide_in(session: &AcademicSession, name: &str) -> laravel::Result<Software> {
    create!(Software::factory() { name, course_id: None })
        .recycle(session)
        .await
}

fn form(name: &str) -> Vec<(&str, &str)> {
    vec![
        ("name", name),
        ("version", "R2026b"),
        ("os[]", "Windows"),
        ("os[]", "Linux"),
    ]
}

#[laravel::test]
async fn everyone_can_see_this_years_college_wide_software(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let current = AcademicSession::factory().current().create().await?;
    let previous = AcademicSession::factory().create().await?;
    college_wide_in(&current, "Matlab").await?;
    college_wide_in(&previous, "Old Matlab").await?;
    let course = create!(Course::factory() { code: "ENG1001", academic_session: &current }).await?;
    create!(Software::factory() { name: "StarCCM+", course: &course })
        .recycle(&current)
        .await?;

    app.get(route!(college_wide::index)?)
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("CollegeWide/Index")
        .equals("academicSession", current.name.clone())
        .equals("canEdit", false)
        .has_count("software", 1)
        .equals("software.0.name", "Matlab");

    Ok(())
}

#[laravel::test]
async fn staff_cannot_change_college_wide_software(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let current = AcademicSession::factory().current().create().await?;
    common::open_software_requests().await?;
    let matlab = college_wide_in(&current, "Matlab").await?;

    app.post(route!(college_wide::store)?)
        .acting_as(&user)
        .form(form("Python"))
        .await
        .assert_forbidden();
    app.put(route!(college_wide::update, &matlab)?)
        .acting_as(&user)
        .form(form("Python"))
        .await
        .assert_forbidden();
    app.post(route!(software_removals::store, &matlab)?)
        .acting_as(&user)
        .await
        .assert_forbidden();
    app.delete(route!(software_removals::destroy, &matlab)?)
        .acting_as(&user)
        .await
        .assert_forbidden();
    app.put(route!(software::update, &matlab)?)
        .acting_as(&user)
        .form([("name", "Python"), ("course_code", "ENG1001")])
        .await
        .assert_not_found();

    let unchanged = Software::find(matlab.id).await?.expect("still there");
    assert_eq!(unchanged.name, "Matlab");
    assert!(unchanged.removed_at.is_none());
    assert!(unchanged.course_id.is_none());

    Ok(())
}

#[laravel::test]
async fn admins_can_add_and_change_college_wide_software(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let current = AcademicSession::factory().current().create().await?;

    app.get(route!(college_wide::index)?)
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("canEdit", true);

    app.post(route!(college_wide::store)?)
        .acting_as(&admin)
        .from("/college-wide")
        .form(form("Matlab"))
        .await
        .assert_redirect_back_without_errors();

    let added = Software::first_where(Software::name.eq("Matlab"))
        .await?
        .expect("software was saved");
    assert!(added.course_id.is_none());
    assert_eq!(added.academic_session_id, current.id);
    assert_eq!(added.created_by, admin.id);

    app.put(route!(college_wide::update, &added)?)
        .acting_as(&admin)
        .from("/college-wide")
        .form(form("MATLAB"))
        .await
        .assert_redirect_back_without_errors();

    let changed = Software::find(added.id).await?.expect("still there");
    assert_eq!(changed.name, "MATLAB");
    assert!(changed.course_id.is_none());

    app.post(route!(college_wide::store)?)
        .acting_as(&admin)
        .from("/college-wide")
        .form([("name", "")])
        .await
        .assert_redirect_back_with_errors(&["name"]);

    Ok(())
}

#[laravel::test]
async fn course_software_cannot_be_changed_through_the_college_wide_form(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let current = AcademicSession::factory().current().create().await?;
    let course = create!(Course::factory() { academic_session: &current }).await?;
    let course_software = create!(Software::factory() { course: &course })
        .recycle(&current)
        .await?;

    app.put(route!(college_wide::update, &course_software)?)
        .acting_as(&admin)
        .form(form("Matlab"))
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn admins_can_mark_college_wide_software_for_removal(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let current = AcademicSession::factory().current().create().await?;
    let matlab = college_wide_in(&current, "Matlab").await?;

    app.post(route!(software_removals::store, &matlab)?)
        .acting_as(&admin)
        .await
        .assert_redirect();
    let marked = Software::find(matlab.id).await?.expect("still there");
    assert!(marked.removed_at.is_some());
    assert_eq!(marked.removed_by, Some(admin.id));

    app.delete(route!(software_removals::destroy, &matlab)?)
        .acting_as(&admin)
        .await
        .assert_redirect();
    assert!(
        Software::find(matlab.id)
            .await?
            .expect("still there")
            .removed_at
            .is_none()
    );

    Ok(())
}

#[laravel::test]
async fn past_years_college_wide_software_is_read_only_for_admins_too(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    AcademicSession::factory().current().create().await?;
    let previous = AcademicSession::factory().create().await?;
    college_wide_in(&previous, "Old Matlab").await?;

    app.get(route!(college_wide::index)?)
        .acting_as(&admin)
        .with_session(json!({ "academic_session_id": previous.id }))
        .await
        .assert_inertia()
        .equals("isPastYear", true)
        .equals("canEdit", false)
        .equals("software.0.name", "Old Matlab");

    app.post(route!(college_wide::store)?)
        .acting_as(&admin)
        .with_session(json!({ "academic_session_id": previous.id }))
        .form(form("Matlab"))
        .await
        .assert_forbidden();

    Ok(())
}

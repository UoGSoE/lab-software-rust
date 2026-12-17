mod common;

use app::http::handlers::{software, software_removals};
use app::models::{AcademicSession, Course, Os, Software, User};
use laravel::db::Json;
use laravel::model::create;
use laravel::testing::prelude::*;

async fn course_in(session: &AcademicSession, code: &str) -> laravel::Result<Course> {
    create!(Course::factory() { code, academic_session: session }).await
}

fn request_form<'a>(course_code: &'a str, extra: &[(&'a str, &'a str)]) -> Vec<(&'a str, &'a str)> {
    let mut form = vec![
        ("name", "StarCCM+"),
        ("version", "2024.01"),
        ("os[]", "Windows"),
        ("os[]", "BSD"),
        ("course_code", course_code),
        ("lab", "Rankine 329"),
        ("config", "With the CFD plugin"),
        ("notes", "https://example.com"),
        ("is_free", "1"),
    ];
    form.extend_from_slice(extra);
    form
}

#[laravel::test]
async fn staff_can_request_software_for_a_course(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let current = AcademicSession::factory().current().create().await?;
    common::open_software_requests().await?;
    let course = course_in(&current, "ENG1001").await?;

    app.post(route!(software::store)?)
        .acting_as(&user)
        .from("/")
        .form(request_form("eng1001", &[]))
        .await
        .assert_redirect_back_without_errors();

    let added = Software::first_where(Software::name.eq("StarCCM+"))
        .await?
        .expect("software was saved");
    assert_eq!(added.course_id, Some(course.id));
    assert_eq!(added.created_by, user.id);
    assert_eq!(added.academic_session_id, current.id);
    assert_eq!(added.os, Json(vec![Os::Windows, Os::Bsd]));
    assert_eq!(added.version.as_deref(), Some("2024.01"));
    assert_eq!(added.lab.as_deref(), Some("Rankine 329"));
    assert!(added.is_free);

    Ok(())
}

#[laravel::test]
async fn a_new_course_code_creates_the_course_in_the_current_session(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let current = AcademicSession::factory().current().create().await?;
    common::open_software_requests().await?;
    let previous = AcademicSession::factory().create().await?;
    course_in(&previous, "ENG9999").await?;

    app.post(route!(software::store)?)
        .acting_as(&user)
        .form(request_form("eng9999", &[]))
        .await
        .assert_redirect();

    let course = Course::first_where(Course::academic_session_id.eq(current.id))
        .await?
        .expect("course was created");
    assert_eq!(course.code, "ENG9999");
    assert_eq!(course.title, "ENG9999");

    let added = Software::first_where(Software::name.eq("StarCCM+"))
        .await?
        .expect("software was saved");
    assert_eq!(added.course_id, Some(course.id));

    Ok(())
}

#[laravel::test]
async fn software_requests_are_validated(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    AcademicSession::factory().current().create().await?;
    common::open_software_requests().await?;

    app.post(route!(software::store)?)
        .acting_as(&user)
        .from("/")
        .form([("name", ""), ("course_code", "1234ENG"), ("os[]", "Amiga")])
        .await
        .assert_redirect_back_with_errors(&["name", "course_code", "os.0"]);

    app.assert_database_count("software", 0).await;

    Ok(())
}

#[laravel::test]
async fn editing_software_keeps_who_asked_for_it(app: Application) -> laravel::Result<()> {
    let requester = User::factory().create().await?;
    let editor = User::factory().create().await?;
    let current = AcademicSession::factory().current().create().await?;
    common::open_software_requests().await?;
    let course = course_in(&current, "ENG1001").await?;
    let original = create!(Software::factory() {
        name: "Matlab",
        is_free: true,
        creator: &requester,
        course: &course,
    })
    .recycle(&current)
    .await?;

    app.put(route!(software::update, &original)?)
        .acting_as(&editor)
        .form([("name", "Matlab"), ("os[]", "Linux"), ("course_code", "ENG2002")])
        .await
        .assert_redirect();

    let edited = Software::find(original.id).await?.expect("software still exists");
    assert_eq!(edited.created_by, requester.id);
    assert_eq!(edited.os, Json(vec![Os::Linux]));
    assert!(!edited.is_free, "an unticked box clears is_free");
    assert_ne!(edited.course_id, Some(course.id));

    Ok(())
}

#[laravel::test]
async fn software_from_another_academic_session_cannot_be_edited(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    AcademicSession::factory().current().create().await?;
    common::open_software_requests().await?;
    let previous = AcademicSession::factory().create().await?;
    let old = Software::factory().recycle(&previous).create().await?;

    app.put(route!(software::update, &old)?)
        .acting_as(&user)
        .form(request_form("ENG1001", &[]))
        .await
        .assert_not_found();

    app.post(route!(software_removals::store, &old)?)
        .acting_as(&user)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn software_can_be_marked_and_unmarked_for_removal(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let current = AcademicSession::factory().current().create().await?;
    common::open_software_requests().await?;
    let installed = Software::factory().recycle(&current).create().await?;

    app.post(route!(software_removals::store, &installed)?)
        .acting_as(&user)
        .await
        .assert_redirect();

    let marked = Software::find(installed.id).await?.expect("software still exists");
    assert!(marked.removed_at.is_some());
    assert_eq!(marked.removed_by, Some(user.id));

    app.delete(route!(software_removals::destroy, &installed)?)
        .acting_as(&user)
        .await
        .assert_redirect();

    let unmarked = Software::find(installed.id).await?.expect("software still exists");
    assert!(unmarked.removed_at.is_none());
    assert_eq!(unmarked.removed_by, None);

    Ok(())
}

#[laravel::test]
async fn guests_cannot_request_software(app: Application) -> laravel::Result<()> {
    AcademicSession::factory().current().create().await?;

    app.post(route!(software::store)?)
        .form(request_form("ENG1001", &[]))
        .await
        .assert_redirect_to("/login");

    app.assert_database_count("software", 0).await;

    Ok(())
}

#[laravel::test]
async fn the_course_codes_are_only_sent_when_the_form_asks_for_them(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let current = AcademicSession::factory().current().create().await?;
    let previous = AcademicSession::factory().create().await?;
    course_in(&current, "ENG2002").await?;
    course_in(&current, "ENG1001").await?;
    course_in(&previous, "PHAS1234").await?;

    let response = app.get("/").acting_as(&user).await;
    let page = response.assert_inertia();
    page.missing("courseCodes");

    page.reload_only(&["courseCodes"])
        .await
        .equals("courseCodes", json!(["ENG1001", "ENG2002"]));

    Ok(())
}

#[laravel::test]
async fn staff_requests_always_go_into_the_current_session(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let current = AcademicSession::factory().current().create().await?;
    common::open_software_requests().await?;
    let previous = AcademicSession::factory().create().await?;
    let old = Software::factory().recycle(&previous).create().await?;

    app.post(route!(software::store)?)
        .acting_as(&user)
        .with_session(json!({ "academic_session_id": previous.id }))
        .form(request_form("ENG1001", &[]))
        .await
        .assert_redirect();

    let added = Software::first_where(Software::name.eq("StarCCM+"))
        .await?
        .expect("software was saved");
    assert_eq!(added.academic_session_id, current.id);

    app.put(route!(software::update, &old)?)
        .acting_as(&user)
        .with_session(json!({ "academic_session_id": previous.id }))
        .form(request_form("ENG1001", &[]))
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn past_years_cannot_be_changed_even_by_admins(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    AcademicSession::factory().current().create().await?;
    common::open_software_requests().await?;
    let previous = create!(AcademicSession::factory() { name: "2020-2021" }).await?;
    let old = Software::factory().recycle(&previous).create().await?;
    let old_course = course_in(&previous, "ENG1001").await?;
    let in_past_year = json!({ "academic_session_id": previous.id });

    app.put(route!(software::update, &old)?)
        .acting_as(&admin)
        .with_session(in_past_year.clone())
        .form(request_form("ENG1001", &[]))
        .await
        .assert_forbidden();
    app.post(route!(software::store)?)
        .acting_as(&admin)
        .with_session(in_past_year.clone())
        .form(request_form("ENG1001", &[]))
        .await
        .assert_forbidden();
    app.post(route!(software_removals::store, &old)?)
        .acting_as(&admin)
        .with_session(in_past_year.clone())
        .await
        .assert_forbidden();
    app.post(format!("/courses/{}/sign-off", old_course.id))
        .acting_as(&admin)
        .with_session(in_past_year)
        .await
        .assert_forbidden();

    let unchanged = Software::find_or_fail(old.id).await?;
    assert_eq!(unchanged.name, old.name);
    assert!(unchanged.removed_at.is_none());
    app.assert_database_count("software", 1).await;
    app.assert_database_count("course_user", 0).await;

    Ok(())
}

#[laravel::test]
async fn course_codes_may_end_in_letters_or_join_two_codes(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    AcademicSession::factory().current().create().await?;
    common::open_software_requests().await?;

    app.post(route!(software::store)?)
        .acting_as(&user)
        .from("/")
        .form(request_form("eng5059p", &[]))
        .await
        .assert_redirect_back_without_errors();
    app.assert_database_has("courses", json!({ "code": "ENG5059P" })).await;

    app.post(route!(software::store)?)
        .acting_as(&user)
        .from("/")
        .form(request_form("eng1234-abc5678", &[]))
        .await
        .assert_redirect_back_without_errors();
    app.assert_database_has("courses", json!({ "code": "ENG1234-ABC5678" }))
        .await;

    app.post(route!(software::store)?)
        .acting_as(&user)
        .from("/")
        .form(request_form("ENG59", &[]))
        .await
        .assert_redirect_back_with_errors(&["course_code"]);

    Ok(())
}

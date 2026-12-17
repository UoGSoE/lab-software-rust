use app::models::{AcademicSession, Course, Os, Software, User};
use laravel::db::Json;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn starting_a_new_year_copies_courses_and_software_and_makes_it_current(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let academic = User::factory().create().await?;
    let this_year = create!(AcademicSession::factory() { name: "2026-2027", is_default: true }).await?;
    let course =
        create!(Course::factory() { code: "ENG1001", title: "Engineering 1", academic_session: &this_year }).await?;
    create!(Software::factory() {
        name: "Matlab",
        version: Some("2024a"),
        os: Json(vec![Os::Windows, Os::Linux]),
        is_free: false,
        course: &course,
        creator: &academic,
    })
    .recycle(&this_year)
    .await?;
    create!(Software::factory() {
        name: "SolidWorks",
        course: &course,
        removed_by: Some(academic.id),
        removed_at: Some(laravel::now()),
    })
    .recycle(&this_year)
    .recycle(&academic)
    .await?;
    course.sign_off(&academic).await?;

    let response = app
        .post("/academic-sessions")
        .acting_as(&admin)
        .from("/settings")
        .form([("name", "2027-2028")])
        .await;

    let next_year = AcademicSession::current().await?;
    response
        .assert_redirect_back_without_errors()
        .assert_session_has("academic_session_id", next_year.id);
    assert_eq!(next_year.name, "2027-2028");
    assert!(!AcademicSession::find_or_fail(this_year.id).await?.is_default);

    let copy = Course::first_where(Course::in_session(&next_year))
        .await?
        .expect("the course was copied");
    assert_eq!(copy.code, "ENG1001");
    assert_eq!(copy.title, "Engineering 1");
    assert!(!copy.is_signed_off_by(&academic).await?, "sign-offs start again");

    let software = Software::query()
        .filter(Software::in_session(&next_year))
        .order_by(Software::name.asc())
        .get()
        .await?;
    assert_eq!(software.len(), 2);
    let matlab = &software[0];
    assert_eq!(matlab.version.as_deref(), Some("2024a"));
    assert_eq!(matlab.os.0, vec![Os::Windows, Os::Linux]);
    assert_eq!(matlab.course_id, Some(copy.id));
    assert_eq!(matlab.created_by, academic.id);
    assert!(matlab.removed_at.is_none());
    let solidworks = &software[1];
    assert_eq!(solidworks.removed_by, Some(academic.id), "it stays marked for removal");
    assert!(solidworks.removed_at.is_some());

    app.assert_database_count("courses", 2).await;
    app.assert_database_count("software", 4).await;
    assert!(course.is_signed_off_by(&academic).await?, "last year is left alone");

    Ok(())
}

#[laravel::test]
async fn the_new_year_must_be_a_sensible_name(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    create!(AcademicSession::factory() { name: "2025-2026" }).await?;
    create!(AcademicSession::factory() { name: "2026-2027", is_default: true }).await?;

    for name in ["", "2027/2028", "next year", "2026-2027", "2027-2029", "2024-2025"] {
        app.post("/academic-sessions")
            .acting_as(&admin)
            .from("/settings")
            .form([("name", name)])
            .await
            .assert_redirect_back_with_errors(&["name"]);
    }

    app.assert_database_count("academic_sessions", 2).await;
    assert_eq!(AcademicSession::current().await?.name, "2026-2027");

    Ok(())
}

#[laravel::test]
async fn course_codes_are_unique_within_a_year(_app: Application) -> laravel::Result<()> {
    let this_year = create!(AcademicSession::factory() { name: "2026-2027", is_default: true }).await?;
    let last_year = create!(AcademicSession::factory() { name: "2025-2026" }).await?;
    create!(Course::factory() { code: "ENG1001", academic_session: &this_year }).await?;
    create!(Course::factory() { code: "ENG1001", academic_session: &last_year }).await?;

    let duplicate = create!(Course::factory() { code: "ENG1001", academic_session: &this_year }).await;

    assert!(duplicate.is_err());

    Ok(())
}

#[laravel::test]
async fn only_admins_can_start_a_new_year(app: Application) -> laravel::Result<()> {
    let staff = User::factory().create().await?;
    create!(AcademicSession::factory() { name: "2026-2027", is_default: true }).await?;

    app.post("/academic-sessions")
        .acting_as(&staff)
        .form([("name", "2027-2028")])
        .await
        .assert_forbidden();

    app.assert_database_count("academic_sessions", 1).await;

    Ok(())
}

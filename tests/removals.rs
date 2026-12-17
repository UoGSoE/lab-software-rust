mod common;

use app::events::SomethingNoteworthyHappened;
use app::http::handlers::removals;
use app::models::{AcademicSession, Course, Software, User};
use laravel::event;
use laravel::model::create;
use laravel::testing::prelude::*;

async fn software_on(
    session: &AcademicSession,
    code: Option<&str>,
    name: &str,
    removed_by: Option<&User>,
) -> laravel::Result<Software> {
    let course_id = match code {
        Some(code) => Some(create!(Course::factory() { code, academic_session: session }).await?.id),
        None => None,
    };

    create!(Software::factory() {
        name,
        course_id,
        removed_by: removed_by.map(|user| user.id),
        removed_at: removed_by.map(|_| laravel::now()),
    })
    .recycle(session)
    .await
}

#[laravel::test]
async fn admins_see_each_marked_package_and_who_still_uses_it(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let academic = create!(User::factory() { forenames: "Academic", surname: "User" }).await?;
    let current = AcademicSession::factory().current().create().await?;
    let previous = AcademicSession::factory().create().await?;
    software_on(&current, Some("ENG1001"), "SolidWorks", Some(&academic)).await?;
    software_on(&current, Some("ENG2002"), "SOLIDWORKS", None).await?;
    software_on(&current, None, "solidworks", None).await?;
    software_on(&current, Some("ENG3003"), "Abaqus", Some(&academic)).await?;
    software_on(&current, Some("ENG4004"), "Matlab", None).await?;
    software_on(&previous, Some("ENG5005"), "Old Thing", Some(&academic)).await?;

    app.get(route!(removals::index)?)
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("Removals/Index")
        .equals("canEdit", true)
        .has_count("packages", 2)
        .equals("packages.0.name", "Abaqus")
        .has_count("packages.0.stillUsedBy", 0)
        .equals("packages.1.name", "SolidWorks")
        .equals("packages.1.marked.0.place", "ENG1001")
        .equals("packages.1.marked.0.removedBy", "Academic User")
        .equals("packages.1.stillUsedBy", json!(["College-wide", "ENG2002"]));

    Ok(())
}

#[laravel::test]
async fn removing_a_package_from_the_images_deletes_every_marked_entry(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let current = AcademicSession::factory().current().create().await?;
    let marked_course = software_on(&current, Some("ENG1001"), "SolidWorks", Some(&admin)).await?;
    let marked_everywhere = software_on(&current, None, "solidworks", Some(&admin)).await?;
    let still_used = software_on(&current, Some("ENG2002"), "SolidWorks", None).await?;
    let events = event::fake();

    app.post(route!(removals::removed)?)
        .acting_as(&admin)
        .from("/removals")
        .form([("name", "SolidWorks")])
        .await
        .assert_redirect_back_without_errors();

    assert!(Software::find(marked_course.id).await?.is_none());
    assert!(Software::find(marked_everywhere.id).await?.is_none());
    assert!(
        Software::find(still_used.id).await?.is_some(),
        "unmarked entries are left alone"
    );
    events.assert_dispatched_where::<SomethingNoteworthyHappened>(|event| {
        event.user_id == Some(admin.id)
            && event.message
                == "Removed SolidWorks from the lab images, and took it off ENG1001 and the college-wide list."
    });

    Ok(())
}

#[laravel::test]
async fn keeping_a_package_drops_it_from_the_courses_that_marked_it(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let current = AcademicSession::factory().current().create().await?;
    let marked_course = software_on(&current, Some("ENG1001"), "Matlab", Some(&admin)).await?;
    let marked_everywhere = software_on(&current, None, "Matlab", Some(&admin)).await?;
    let events = event::fake();

    app.post(route!(removals::kept)?)
        .acting_as(&admin)
        .from("/removals")
        .form([("name", "matlab")])
        .await
        .assert_redirect_back_without_errors();

    assert!(
        Software::find(marked_course.id).await?.is_none(),
        "the course said it doesn't need it"
    );
    let everywhere = Software::find(marked_everywhere.id)
        .await?
        .expect("college-wide software stays");
    assert!(everywhere.removed_at.is_none());
    assert!(everywhere.removed_by.is_none());
    events.assert_dispatched_where::<SomethingNoteworthyHappened>(|event| {
        event.message == "Kept matlab on the lab images. Took it off ENG1001, which no longer need it. It stays on the college-wide list."
    });

    Ok(())
}

#[laravel::test]
async fn names_with_like_wildcards_only_match_themselves(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let current = AcademicSession::factory().current().create().await?;
    software_on(&current, Some("ENG1001"), "R_Studio", Some(&admin)).await?;
    let lookalike = software_on(&current, Some("ENG2002"), "RxStudio", Some(&admin)).await?;

    app.post(route!(removals::removed)?)
        .acting_as(&admin)
        .form([("name", "R_Studio")])
        .await
        .assert_redirect();

    assert!(Software::find(lookalike.id).await?.is_some());

    Ok(())
}

#[laravel::test]
async fn only_admins_can_reconcile_removals(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let current = AcademicSession::factory().current().create().await?;
    common::open_software_requests().await?;
    let marked = software_on(&current, Some("ENG1001"), "Matlab", Some(&user)).await?;

    app.get(route!(removals::index)?)
        .acting_as(&user)
        .await
        .assert_forbidden();
    app.post(route!(removals::removed)?)
        .acting_as(&user)
        .form([("name", "Matlab")])
        .await
        .assert_forbidden();

    assert!(Software::find(marked.id).await?.is_some());

    Ok(())
}

#[laravel::test]
async fn past_years_cannot_be_reconciled(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    AcademicSession::factory().current().create().await?;
    let previous = AcademicSession::factory().create().await?;
    let marked = software_on(&previous, Some("ENG1001"), "Matlab", Some(&admin)).await?;

    app.get(route!(removals::index)?)
        .acting_as(&admin)
        .with_session(json!({ "academic_session_id": previous.id }))
        .await
        .assert_inertia()
        .equals("canEdit", false)
        .has_count("packages", 1);

    app.post(route!(removals::removed)?)
        .acting_as(&admin)
        .with_session(json!({ "academic_session_id": previous.id }))
        .form([("name", "Matlab")])
        .await
        .assert_forbidden();

    assert!(Software::find(marked.id).await?.is_some());

    Ok(())
}

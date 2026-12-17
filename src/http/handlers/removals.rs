//! Reconciling software marked for removal: once requests close, the sysadmins look at each package that
//! someone has marked, check whether anyone else still uses it, and decide whether it comes off the lab images.

use std::collections::BTreeMap;

use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::events::SomethingNoteworthyHappened;
use crate::http::success_toast;
use crate::models::{AcademicSession, Software, User};

pub async fn index(Authenticated(user): Authenticated<User>, session: Session) -> laravel::Result<Page> {
    let academic_session = AcademicSession::chosen(&session, &user).await?;
    let can_edit = user.can_edit_in(&academic_session).await?;
    let marked = Software::query()
        .filter(Software::in_session(&academic_session) & Software::is_pending_deletion())
        .with((Software::course, Software::remover))
        .order_by(Software::name.asc())
        .get()
        .await?;

    let mut packages: BTreeMap<String, Package> = BTreeMap::new();
    for software in &marked {
        packages
            .entry(software.name.to_lowercase())
            .or_insert_with(|| Package::new(&software.name))
            .marked
            .push(Mark::from(software));
    }

    let names: Vec<String> = packages.values().map(|package| package.name.clone()).collect();
    if !names.is_empty() {
        let still_used = Software::query()
            .filter(Software::in_session(&academic_session) & Software::removed_at.is_null())
            .filter(db::any(
                names.iter().map(|name| Software::named(name)).collect::<Vec<_>>(),
            ))
            .with(Software::course)
            .get()
            .await?;

        for software in &still_used {
            if let Some(package) = packages.get_mut(&software.name.to_lowercase()) {
                package.still_used_by.push(place(software));
            }
        }
    }

    let packages: Vec<Package> = packages
        .into_values()
        .map(|mut package| {
            package.still_used_by.sort();
            package.still_used_by.dedup();
            package
        })
        .collect();

    Ok(inertia::render(
        "Removals/Index",
        props! {
            academicSession => academic_session.name,
            isPastYear => !academic_session.is_default,
            canEdit => can_edit,
            packages,
        },
    ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct Decision {
    #[validate(required, max_length(255))]
    pub name: String,
}

/// The sysadmins have taken the package off the lab images: every mark has done its job, so the marked
/// software goes, and won't be copied into next year.
pub async fn removed(
    Authenticated(user): Authenticated<User>,
    session: Session,
    Valid(input): Valid<Decision>,
) -> laravel::Result<Redirect> {
    let academic_session = AcademicSession::chosen(&session, &user).await?;

    let count = db::transaction(async |_| {
        let marked = marked_in(&academic_session, &input.name).await?;
        delete(&marked).await?;

        SomethingNoteworthyHappened::by(
            &user,
            format!(
                "Removed {} from the lab images, and took it off {}.",
                input.name,
                places(&marked)
            ),
        )
        .dispatch()
        .await?;

        Ok(marked.len())
    })
    .await?;

    laravel::abort_unless(count > 0, 404)?;
    success_toast(format!("{} has been removed.", input.name))?;

    Ok(Redirect::back())
}

/// The package stays on the lab images because others still use it. The courses that marked it don't
/// need it, so their entries go; a college-wide entry stays college-wide, so its mark is cleared.
pub async fn kept(
    Authenticated(user): Authenticated<User>,
    session: Session,
    Valid(input): Valid<Decision>,
) -> laravel::Result<Redirect> {
    let academic_session = AcademicSession::chosen(&session, &user).await?;

    let count = db::transaction(async |_| {
        let marked = marked_in(&academic_session, &input.name).await?;
        let (college_wide, for_courses): (Vec<Software>, Vec<Software>) =
            marked.into_iter().partition(|software| software.course_id.is_none());

        delete(&for_courses).await?;
        for mut software in college_wide.clone() {
            update!(software {
                removed_by: None,
                removed_at: None
            })
            .await?;
        }

        let mut message = format!("Kept {} on the lab images.", input.name);
        if !for_courses.is_empty() {
            message.push_str(&format!(
                " Took it off {}, which no longer need it.",
                places(&for_courses)
            ));
        }
        if !college_wide.is_empty() {
            message.push_str(" It stays on the college-wide list.");
        }
        SomethingNoteworthyHappened::by(&user, message).dispatch().await?;

        Ok(for_courses.len() + college_wide.len())
    })
    .await?;

    laravel::abort_unless(count > 0, 404)?;
    success_toast(format!("{} stays on the lab images.", input.name))?;

    Ok(Redirect::back())
}

async fn marked_in(academic_session: &AcademicSession, name: &str) -> laravel::Result<Vec<Software>> {
    Software::query()
        .filter(Software::in_session(academic_session) & Software::is_pending_deletion() & Software::named(name))
        .with(Software::course)
        .get()
        .await
}

async fn delete(software: &[Software]) -> laravel::Result<()> {
    let ids: Vec<u64> = software.iter().map(|software| software.id).collect();
    if !ids.is_empty() {
        Software::query().filter(Software::id.is_in(&ids)).delete().await?;
    }

    Ok(())
}

/// "ENG1001, ENG2002 and the college-wide list"
fn places(software: &[Software]) -> String {
    let mut places: Vec<String> = software
        .iter()
        .map(|software| {
            software
                .course
                .as_ref()
                .map_or_else(|| "the college-wide list".to_owned(), |course| course.code.clone())
        })
        .collect();
    places.sort();
    places.dedup();

    match places.split_last() {
        Some((last, [])) => last.clone(),
        Some((last, rest)) => format!("{} and {last}", rest.join(", ")),
        None => String::new(),
    }
}

/// Where a piece of software is used: its course code, or the college-wide list.
fn place(software: &Software) -> String {
    software
        .course
        .as_ref()
        .map_or_else(|| "College-wide".to_owned(), |course| course.code.clone())
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Package {
    name: String,
    marked: Vec<Mark>,
    still_used_by: Vec<String>,
}

impl Package {
    fn new(name: &str) -> Self {
        Self {
            name: name.to_owned(),
            marked: Vec::new(),
            still_used_by: Vec::new(),
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Mark {
    id: u64,
    place: String,
    version: Option<String>,
    removed_by: Option<String>,
    removed_at: Option<Timestamp>,
}

impl From<&Software> for Mark {
    fn from(software: &Software) -> Self {
        Self {
            id: software.id,
            place: place(software),
            version: software.version.clone(),
            removed_by: software.remover.as_ref().map(User::full_name),
            removed_at: software.removed_at,
        }
    }
}

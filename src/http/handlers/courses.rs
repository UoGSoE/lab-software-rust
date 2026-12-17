use laravel::db::Json;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::models::{AcademicSession, Course, Os, School, Setting, Software, User};

#[laravel::query]
#[derive(Serialize)]
pub struct CourseFilters {
    #[default]
    #[validate(max_length(20))]
    school: String,
    #[default]
    #[validate(max_length(50))]
    course: String,
    #[default]
    #[validate(max_length(100))]
    software: String,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    session: Session,
    Query(filters): Query<CourseFilters>,
) -> laravel::Result<Page> {
    let academic_session = AcademicSession::chosen(&session, &user).await?;
    let can_edit = user.can_edit_in(&academic_session).await?;
    let is_past_year = !academic_session.is_default;
    let academic_sessions: Vec<SessionChoice> = if user.is_admin {
        AcademicSession::query()
            .order_by(AcademicSession::name.desc())
            .get()
            .await?
            .into_iter()
            .map(|academic_session| SessionChoice {
                id: academic_session.id,
                name: academic_session.name,
            })
            .collect()
    } else {
        Vec::new()
    };
    let setting = Setting::current().await?;
    let software_name = filters.software.trim().to_owned();

    let mut courses = academic_session
        .courses()
        .has_where(Course::software, Software::name.contains(&software_name))
        .with(Course::software.query(move |software| {
            software
                .filter(Software::name.contains(&software_name))
                .order_by(Software::name.asc())
        }))
        .with_exists(Course::users.query(move |users| users.filter(User::id.eq(user.id))))
        .order_by(Course::code.asc())
        .order_by(Course::id.asc());

    if !filters.school.trim().is_empty() {
        courses = courses.filter(Course::code.starts_with(filters.school.trim()));
    }

    if !filters.course.trim().is_empty() {
        courses = courses.filter(Course::code.contains(filters.course.trim()));
    }

    let courses = courses.paginate(10).await?.with_query_string().map(CourseRow::from);
    let schools = School::query().order_by(School::name.asc()).get().await?;
    let academic_session_id = academic_session.id;

    Ok(inertia::render(
        "Courses/Index",
        props! {
            academicSession => academic_session.name,
            courses,
            schools,
            filters,
            canEdit => can_edit,
            isPastYear => is_past_year,
            academicSessions => academic_sessions,
            requestPeriod => serde_json::json!({
                "requests_open_on": setting.requests_open_on,
                "requests_close_on": setting.requests_close_on,
            }),
            courseCodes => inertia::optional(async move || {
                let courses = Course::query()
                    .filter(Course::academic_session_id.eq(academic_session_id))
                    .order_by(Course::code.asc())
                    .get()
                    .await?;

                Ok::<_, laravel::Error>(courses.into_iter().map(|course| course.code).collect::<Vec<_>>())
            }),
        },
    ))
}

/// A year admins can switch to; staff get an empty list.
#[derive(Serialize)]
struct SessionChoice {
    id: u64,
    name: String,
}

#[derive(Serialize)]
struct CourseRow {
    id: u64,
    code: String,
    title: String,
    signed_off: bool,
    software: Vec<SoftwareRow>,
}

/// What a page shows of a piece of software.
#[derive(Serialize)]
pub struct SoftwareRow {
    id: u64,
    name: String,
    version: Option<String>,
    os: Json<Vec<Os>>,
    lab: Option<String>,
    config: Option<String>,
    notes: Option<String>,
    is_free: bool,
    removed_at: Option<Timestamp>,
}

impl From<Course> for CourseRow {
    fn from(course: Course) -> Self {
        Self {
            id: course.id,
            signed_off: course.users.exists(),
            software: course.software.iter().cloned().map(SoftwareRow::from).collect(),
            code: course.code,
            title: course.title,
        }
    }
}

impl From<Software> for SoftwareRow {
    fn from(software: Software) -> Self {
        Self {
            id: software.id,
            name: software.name,
            version: software.version,
            os: software.os,
            lab: software.lab,
            config: software.config,
            notes: software.notes,
            is_free: software.is_free,
            removed_at: software.removed_at,
        }
    }
}

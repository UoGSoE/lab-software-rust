use laravel::mail::Mailable;
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::url;
use serde::Serialize;

use crate::http::handlers::last_years_sign_offs;
use crate::models::{AcademicSession, Course, User};

/// A course someone signed off last year, and its software ("Matlab version 2024a").
#[derive(Clone, Debug, Serialize)]
pub struct LastYearsCourse {
    pub code: String,
    pub software: Vec<String>,
}

impl LastYearsCourse {
    /// The courses the user signed off last year, including those that needed no software.
    pub async fn for_user(user: &User) -> laravel::Result<Vec<LastYearsCourse>> {
        let current = AcademicSession::current().await?;
        let Some(previous) = current.previous().await? else {
            return Ok(Vec::new());
        };

        let courses = user.signed_off_courses_in(&previous).await?;

        Ok(courses.iter().map(LastYearsCourse::from).collect())
    }
}

impl From<&Course> for LastYearsCourse {
    fn from(course: &Course) -> Self {
        let software = course
            .software
            .iter()
            .map(|software| match &software.version {
                Some(version) => format!("{} version {version}", software.name),
                None => software.name.clone(),
            })
            .collect();

        Self {
            code: course.code.clone(),
            software,
        }
    }
}

/// Sent to everyone on the day software requests open.
#[derive(Mailable)]
#[mail(subject = "Lab Software System Open")]
pub struct SystemOpen {
    pub courses: Vec<LastYearsCourse>,
    /// A link that signs off last year's courses again, when there are any.
    pub sign_off_url: Option<String>,
}

impl SystemOpen {
    pub async fn for_user(user: &User) -> laravel::Result<Self> {
        let courses = LastYearsCourse::for_user(user).await?;
        let sign_off_url = if courses.is_empty() {
            None
        } else {
            Some(url::temporary_signed_route(
                last_years_sign_offs::show,
                30.days(),
                user,
            )?)
        };

        Ok(Self { courses, sign_off_url })
    }
}

/// Sent before requests close to staff who haven't signed off anything this year.
#[derive(Mailable)]
#[mail(subject = "Lab Software System Closing")]
pub struct SystemClosing {
    pub closing_date: String,
}

impl SystemClosing {
    pub fn new(closes_on: Date) -> Self {
        Self {
            closing_date: closes_on.strftime("%-d %B").to_string(),
        }
    }
}

use laravel::http::Download;
use laravel::prelude::*;

use crate::exports::software_workbook;
use crate::models::{AcademicSession, User};

/// Downloads the year the admin is looking at as an Excel file.
pub async fn software(Authenticated(user): Authenticated<User>, session: Session) -> laravel::Result<Download> {
    let academic_session = AcademicSession::chosen(&session, &user).await?;
    let workbook = software_workbook(&academic_session).await?;

    Ok(Download::new(
        format!("lab-software-{}.xlsx", academic_session.name),
        workbook,
    ))
}

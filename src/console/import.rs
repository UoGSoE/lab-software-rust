//! A one-off import of the hand-kept software spreadsheet, to seed the system.

use std::path::PathBuf;

use calamine::{Data, Reader, open_workbook_auto};
use laravel::console::{Console, command};
use laravel::db;
use laravel::model::create;
use laravel::validation::{Validate, ValidationError};

use crate::events::SomethingNoteworthyHappened;
use crate::models::{AcademicSession, Course, Software, User};
use crate::validation::CourseCode;

/// Import the old software spreadsheet into the current academic year.
///
/// Expects the columns of the hand-kept spreadsheet: (blank), Application, Version, Licence type,
/// Licence details, Course, Course contact, Room, CSCE, Eng builds, Request notes, Request notes 2.
/// Course contacts are added as people (if they aren't already) and signed off on their courses.
#[command("labsoftware:import")]
pub async fn import(
    /// The spreadsheet: .xlsx, .xls or .ods. Only the first sheet is read.
    file: PathBuf,
    /// The username to record as having requested the imported software.
    #[arg(long = "as", value_name = "USERNAME")]
    requested_by: String,
    /// Check every row and list the problems, without changing anything.
    #[arg(long)]
    dry_run: bool,
    console: &mut Console,
) -> laravel::Result<u8> {
    let Some(requester) = User::first_where(User::username.eq(&requested_by)).await? else {
        console.error(format!("There is no user called `{requested_by}`."));
        return Ok(1);
    };

    let rows = match read_rows(&file) {
        Ok(rows) => rows,
        Err(message) => {
            console.error(format!("Couldn't read {}: {message}", file.display()));
            return Ok(1);
        }
    };

    let mut valid = Vec::new();
    let mut problems = 0;
    for (index, cells) in rows.iter().enumerate() {
        let Some(row) = ImportRow::from_cells(cells) else {
            continue;
        };

        match row.check().await? {
            Ok(()) => valid.push(row),
            Err(messages) => {
                problems += 1;
                console.warn(format!("Row {}: {}", index + 1, messages.join(" ")));
            }
        }
    }

    if dry_run {
        console.info(format!(
            "{} rows can be imported and {problems} have problems. Nothing was changed.",
            valid.len()
        ));
        return Ok(0);
    }

    let academic_session = AcademicSession::current().await?;
    db::transaction(async |_| {
        for row in &valid {
            row.import(&academic_session, &requester).await?;
        }

        SomethingNoteworthyHappened::by(
            &requester,
            format!(
                "Imported {} rows from the spreadsheet {} into {}.",
                valid.len(),
                file.file_name().unwrap_or_default().to_string_lossy(),
                academic_session.name
            ),
        )
        .dispatch()
        .await?;

        Ok(())
    })
    .await?;

    console.success(format!(
        "Imported {} rows into {}. {problems} rows with problems were skipped.",
        valid.len(),
        academic_session.name
    ));

    Ok(0)
}

fn read_rows(file: &PathBuf) -> Result<Vec<Vec<String>>, String> {
    let mut workbook = open_workbook_auto(file).map_err(|error| error.to_string())?;
    let sheet = workbook
        .worksheet_range_at(0)
        .ok_or("the file has no sheets")?
        .map_err(|error| error.to_string())?;

    // The sheet's range starts at its first non-empty cell, so put back any blank rows and columns before it.
    let (first_row, first_column) = sheet.start().unwrap_or((0, 0));
    let blank_rows = (0..first_row).map(|_| Vec::new());
    let padding = usize::try_from(first_column).unwrap_or(0);

    Ok(blank_rows
        .chain(sheet.rows().map(|row| {
            std::iter::repeat_n(String::new(), padding)
                .chain(row.iter().map(|cell| match cell {
                    Data::Empty => String::new(),
                    other => other.to_string().trim().to_owned(),
                }))
                .collect()
        }))
        .collect())
}

#[derive(Validate)]
struct ImportRow {
    #[validate(required, max_length(255), label = "application")]
    name: String,
    #[validate(required, max_length(255))]
    version: String,
    #[validate(required, max_length(255), label = "licence type")]
    licence_type: String,
    #[validate(required, max_length(1024), label = "licence details")]
    licence_details: String,
    #[validate(each(CourseCode))]
    courses: Vec<String>,
    #[validate(each(email), label = "course contact")]
    contacts: Vec<String>,
    #[validate(max_length(255), label = "room")]
    lab: String,
    #[validate(max_length(1024), label = "request notes")]
    config: String,
    #[validate(max_length(1024), label = "request notes 2")]
    notes: String,
    /// "Y" in the CSCE column: installed everywhere, not for particular courses.
    everywhere: bool,
}

impl ImportRow {
    /// None for the heading row and blank rows.
    fn from_cells(cells: &[String]) -> Option<Self> {
        let cell = |index: usize| cells.get(index).map(String::as_str).unwrap_or_default();
        let list = |text: &str| -> Vec<String> {
            text.split(',')
                .map(str::trim)
                .filter(|item| !item.is_empty())
                .map(str::to_owned)
                .collect()
        };

        if cells.iter().all(String::is_empty) || cell(1).eq_ignore_ascii_case("application") {
            return None;
        }

        let everywhere = cell(8).to_lowercase().starts_with('y');

        Some(Self {
            name: cell(1).to_owned(),
            version: cell(2).to_owned(),
            licence_type: cell(3).to_owned(),
            licence_details: cell(4).to_owned(),
            courses: if everywhere {
                Vec::new()
            } else {
                list(&cell(5).to_uppercase())
            },
            contacts: list(&cell(6).to_lowercase()),
            lab: cell(7).to_owned(),
            config: cell(10).to_owned(),
            notes: cell(11).to_owned(),
            everywhere,
        })
    }

    /// The row's problems, if it has any.
    async fn check(&self) -> laravel::Result<Result<(), Vec<String>>> {
        let mut messages = match self.validate().await {
            Ok(()) => Vec::new(),
            Err(ValidationError::Invalid(errors)) => errors
                .errors()
                .iter()
                .flat_map(|(field, messages)| self.explain(field, messages))
                .collect(),
            Err(ValidationError::Failed(error)) => return Err(error),
        };

        if !self.everywhere && self.courses.is_empty() {
            messages.push("It has no course codes, and isn't marked as installed everywhere.".to_owned());
        }

        Ok(if messages.is_empty() { Ok(()) } else { Err(messages) })
    }

    /// Names the bad value for list items, rather than "the contacts.0 field".
    fn explain(&self, field: &str, messages: &[String]) -> Vec<String> {
        let item = |prefix: &str, list: &[String]| {
            field
                .strip_prefix(prefix)
                .and_then(|index| index.parse::<usize>().ok())
                .and_then(|index| list.get(index).cloned())
        };

        if let Some(code) = item("courses.", &self.courses) {
            return vec![format!(
                "\"{code}\" isn't a course code (they look like ENG1234, ENG5059P or ENG1234-ABC5678)."
            )];
        }
        if let Some(email) = item("contacts.", &self.contacts) {
            return vec![format!("\"{email}\" isn't an email address.")];
        }

        messages.to_vec()
    }

    async fn import(&self, academic_session: &AcademicSession, requester: &User) -> laravel::Result<()> {
        if self.everywhere {
            return self.find_or_create_software(academic_session, None, requester).await;
        }

        for code in &self.courses {
            let course = academic_session.find_or_create_course(code).await?;
            self.find_or_create_software(academic_session, Some(&course), requester)
                .await?;

            for email in &self.contacts {
                course.sign_off(&person(email).await?).await?;
            }
        }

        Ok(())
    }

    async fn find_or_create_software(
        &self,
        academic_session: &AcademicSession,
        course: Option<&Course>,
        requester: &User,
    ) -> laravel::Result<()> {
        let optional = |text: &str| (!text.is_empty()).then(|| text.to_owned());
        let (lab, config, notes) = (optional(&self.lab), optional(&self.config), optional(&self.notes));

        let same = Software::in_session(academic_session)
            & Software::name.eq(&self.name)
            & Software::version.eq(&self.version)
            & match &lab {
                Some(value) => Software::lab.eq(value),
                None => Software::lab.is_null(),
            }
            & match &config {
                Some(value) => Software::config.eq(value),
                None => Software::config.is_null(),
            }
            & match &notes {
                Some(value) => Software::notes.eq(value),
                None => Software::notes.is_null(),
            }
            & match course {
                Some(course) => Software::course_id.eq(course.id),
                None => Software::course_id.is_null(),
            };

        if Software::query().filter(same).exists().await? {
            return Ok(());
        }

        create!(Software {
            name: &self.name,
            version: Some(self.version.clone()),
            os: db::Json(Vec::new()),
            lab,
            config,
            notes,
            licence_type: Some(self.licence_type.clone()),
            licence_details: Some(self.licence_details.clone()),
            is_new: true,
            creator: requester,
            academic_session,
            course_id: course.map(|course| course.id),
        })
        .await?;

        Ok(())
    }
}

/// The person with this email address, added without a name if they're new. Their name and username
/// are filled in from single sign-on the first time they log in.
async fn person(email: &str) -> laravel::Result<User> {
    if let Some(user) = User::first_where(User::email.eq(email)).await? {
        return Ok(user);
    }

    create!(User {
        username: email,
        email,
        surname: "",
        forenames: "",
        is_staff: true,
        password: laravel::str::random(64),
    })
    .await
}

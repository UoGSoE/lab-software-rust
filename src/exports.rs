//! Builds the Excel download of a year's software requests.

use rust_xlsxwriter::{Format, Workbook, XlsxError};

use crate::models::{AcademicSession, Software};

const HEADINGS: [&str; 13] = [
    "Course code",
    "Course title",
    "Software",
    "Version",
    "O/S",
    "Lab",
    "Requested by",
    "New",
    "Free",
    "Config",
    "Notes",
    "Licence",
    "Marked for removal by",
];

/// One row per piece of software, sorted by course code then software name. Software that isn't
/// attached to a course comes first, with the course columns left empty.
pub async fn software_workbook(academic_session: &AcademicSession) -> laravel::Result<Vec<u8>> {
    let mut software = academic_session
        .software()
        .with((Software::course, Software::creator, Software::remover))
        .get()
        .await?;
    software.sort_by(|a, b| {
        let code = |software: &Software| software.course.as_ref().map(|course| course.code.clone());
        code(a)
            .cmp(&code(b))
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });

    let rows: Vec<[String; 13]> = software.iter().map(row).collect();

    Ok(write_workbook(&academic_session.name, &rows)?)
}

fn row(software: &Software) -> [String; 13] {
    let yes_no = |value: bool| if value { "Yes" } else { "No" }.to_owned();
    let text = |value: &Option<String>| value.clone().unwrap_or_default();
    let licence = [&software.licence_type, &software.licence_details]
        .into_iter()
        .flatten()
        .map(String::as_str)
        .collect::<Vec<_>>()
        .join(": ");

    [
        software
            .course
            .as_ref()
            .map(|course| course.code.clone())
            .unwrap_or_default(),
        software
            .course
            .as_ref()
            .map(|course| course.title.clone())
            .unwrap_or_default(),
        software.name.clone(),
        text(&software.version),
        software.os.0.iter().map(|os| os.label()).collect::<Vec<_>>().join(", "),
        text(&software.lab),
        software.creator.email.clone(),
        yes_no(software.is_new),
        yes_no(software.is_free),
        text(&software.config),
        text(&software.notes),
        licence,
        software
            .remover
            .as_ref()
            .map(|user| user.email.clone())
            .unwrap_or_default(),
    ]
}

fn write_workbook(sheet_name: &str, rows: &[[String; 13]]) -> Result<Vec<u8>, XlsxError> {
    let mut workbook = Workbook::new();
    let sheet = workbook.add_worksheet();
    sheet.set_name(sheet_name)?;

    sheet.write_row_with_format(0, 0, HEADINGS, &Format::new().set_bold())?;
    for (index, row) in rows.iter().enumerate() {
        let number = u32::try_from(index + 1).map_err(|_| XlsxError::RowColumnLimitError)?;
        sheet.write_row(number, 0, row)?;
    }

    let last_row = u32::try_from(rows.len()).map_err(|_| XlsxError::RowColumnLimitError)?;
    sheet.autofilter(0, 0, last_row, 12)?;
    sheet.set_freeze_panes(1, 0)?;
    sheet.autofit();

    workbook.save_to_buffer()
}

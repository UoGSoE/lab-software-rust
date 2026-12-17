use std::path::PathBuf;

use app::models::{AcademicSession, Course, Software, User};
use laravel::model::create;
use laravel::testing::prelude::*;
use rust_xlsxwriter::Workbook;

const HEADINGS: [&str; 12] = [
    "",
    "Application",
    "Version",
    "Licene Type",
    "Licene Details",
    "COURSE",
    "COURSE CONTACT",
    "ROOM",
    "CSCE",
    "ENG BUILDS",
    "Request Notes",
    "Request Notes 2",
];

/// The rows from the PHP app's import test.
fn spreadsheet_rows() -> Vec<Vec<&'static str>> {
    vec![
        HEADINGS.to_vec(),
        vec![
            "",
            "7-Zip",
            "24.06",
            "NO LICENSE NEEDED",
            "n/a",
            "General Use",
            "",
            "ALL",
            "Y",
            "ALL",
            "",
        ],
        vec![
            "",
            "Abaqus ",
            "Latest Version",
            "SCHOOL HELD",
            "See 'Licences' tab",
            "ENG4094, ENG5053, ENG5096",
            "person1@example.ac.uk, person2@example.ac.uk",
            "ALL",
            "N",
            "",
            "The version could be the current installed one or the latest version that is available and stable.",
        ],
        vec![
            "",
            "Acrobat Reader",
            "Latest Version",
            "NO LICENSE NEEDED",
            "n/a",
            "General Use",
            "",
            "ALL",
            "Y",
            "ALL",
            "",
        ],
        vec![
            "",
            "Advanced Design Systems ",
            "2024",
            "SCHOOL HELD",
            "See 'Licences' tab",
            "ENG4110P, ENG5041P, ENG5059P",
            "person3@example.ac.uk",
            "ALL",
            "N",
            "",
            "",
        ],
    ]
}

/// A spreadsheet file that is deleted when the test finishes with it.
struct Spreadsheet(PathBuf);

impl Spreadsheet {
    fn path(&self) -> &str {
        self.0.to_str().unwrap()
    }

    fn name(&self) -> String {
        self.0.file_name().unwrap().to_string_lossy().into_owned()
    }
}

impl Drop for Spreadsheet {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

fn spreadsheet(name: &str, rows: &[Vec<&str>]) -> Spreadsheet {
    let path = std::env::temp_dir().join(format!("lab-software-import-{name}-{}.xlsx", std::process::id()));
    let mut workbook = Workbook::new();
    let sheet = workbook.add_worksheet();
    for (row, cells) in rows.iter().enumerate() {
        sheet
            .write_row(u32::try_from(row).unwrap(), 0, cells.iter().copied())
            .unwrap();
    }
    workbook.save(&path).unwrap();

    Spreadsheet(path)
}

async fn setup() -> laravel::Result<(AcademicSession, User)> {
    let year = create!(AcademicSession::factory() { name: "2026-2027", is_default: true }).await?;
    let admin = create!(User::factory() { username: "admin2x", is_admin: true }).await?;

    Ok((year, admin))
}

#[laravel::test]
async fn the_spreadsheet_is_imported_into_the_current_year(app: Application) -> laravel::Result<()> {
    let (year, admin) = setup().await?;
    let file = spreadsheet("full", &spreadsheet_rows());

    app.command_args(["labsoftware:import", file.path(), "--as", "admin2x"])
        .await
        .assert_successful();

    app.assert_database_count("software", 8).await;
    app.assert_database_count("courses", 6).await;
    app.assert_database_count("users", 4).await;

    for code in ["ENG4094", "ENG5053", "ENG5096"] {
        let course = Course::first_where(Course::code.eq(code))
            .await?
            .expect("the course was created");
        assert_eq!(course.academic_session_id, year.id);
        let software = course.software().get().await?;
        assert_eq!(software.len(), 1);
        assert_eq!(software[0].name, "Abaqus", "names are trimmed");
        assert!(software[0].is_new);
        assert_eq!(software[0].created_by, admin.id);
        assert_eq!(software[0].licence_type.as_deref(), Some("SCHOOL HELD"));
        let contacts: Vec<String> = course.users().get().await?.into_iter().map(|user| user.email).collect();
        assert_eq!(contacts.len(), 2);
        assert!(contacts.contains(&"person1@example.ac.uk".to_owned()));
    }

    let everywhere = Software::query().filter(Software::course_id.is_null()).get().await?;
    assert_eq!(everywhere.len(), 2, "7-Zip and Acrobat Reader aren't tied to a course");

    app.assert_database_has(
        "activity_logs",
        json!({ "user_id": admin.id, "message": format!("Imported 4 rows from the spreadsheet {} into 2026-2027.", file.name()) }),
    )
    .await;

    let person = User::first_where(User::email.eq("person3@example.ac.uk"))
        .await?
        .expect("the contact was added");
    assert_eq!(
        person.username, "person3@example.ac.uk",
        "single sign-on fills in their real username later"
    );
    assert!(!person.is_admin);

    Ok(())
}

#[laravel::test]
async fn importing_twice_does_not_duplicate_anything(app: Application) -> laravel::Result<()> {
    setup().await?;
    let file = spreadsheet("twice", &spreadsheet_rows());

    for _ in 0..2 {
        app.command_args(["labsoftware:import", file.path(), "--as", "admin2x"])
            .await
            .assert_successful();
    }

    app.assert_database_count("software", 8).await;
    app.assert_database_count("courses", 6).await;
    app.assert_database_count("users", 4).await;
    app.assert_database_count("course_user", 9).await;

    Ok(())
}

#[laravel::test]
async fn a_dry_run_reports_problems_and_changes_nothing(app: Application) -> laravel::Result<()> {
    setup().await?;
    let mut rows = spreadsheet_rows();
    rows.push(vec![
        "",
        "Matlab",
        "2024a",
        "SITE",
        "n/a",
        "ENG12",
        "not-an-email",
        "",
        "N",
        "",
        "",
    ]);
    rows.push(vec!["", "", "1.0", "SITE", "n/a", "ENG1001", "", "", "N", "", ""]);
    let file = spreadsheet("dry", &rows);

    app.command_args(["labsoftware:import", file.path(), "--as", "admin2x", "--dry-run"])
        .await
        .assert_successful()
        .assert_error_output_contains("Row 6:")
        .assert_error_output_contains("\"ENG12\" isn't a course code")
        .assert_error_output_contains("\"not-an-email\" isn't an email address.")
        .assert_error_output_contains("The application field is required.")
        .assert_error_output_contains("Row 7:")
        .assert_error_output_contains("4 rows can be imported and 2 have problems. Nothing was changed.");

    app.assert_database_count("software", 0).await;
    app.assert_database_count("courses", 0).await;
    app.assert_database_count("users", 1).await;

    Ok(())
}

#[laravel::test]
async fn rows_with_problems_are_skipped_and_the_rest_imported(app: Application) -> laravel::Result<()> {
    setup().await?;
    let mut rows = spreadsheet_rows();
    rows.push(vec!["", "Matlab", "2024a", "SITE", "n/a", "ENG12", "", "", "N", "", ""]);
    let file = spreadsheet("skip", &rows);

    app.command_args(["labsoftware:import", file.path(), "--as", "admin2x"])
        .await
        .assert_successful()
        .assert_error_output_contains("Row 6:");

    app.assert_database_count("software", 8).await;
    app.assert_database_missing("software", json!({ "name": "Matlab" }))
        .await;

    Ok(())
}

#[laravel::test]
async fn an_unknown_requester_or_file_is_refused(app: Application) -> laravel::Result<()> {
    setup().await?;
    let file = spreadsheet("refused", &spreadsheet_rows());

    app.command_args(["labsoftware:import", file.path(), "--as", "nobody"])
        .await
        .assert_exit_code(1);
    app.command_args(["labsoftware:import", "/no/such/file.xlsx", "--as", "admin2x"])
        .await
        .assert_exit_code(1);

    app.assert_database_count("software", 0).await;

    Ok(())
}

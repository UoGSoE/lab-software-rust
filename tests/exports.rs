use std::io::Cursor;

use app::exports::software_workbook;
use app::models::{AcademicSession, Course, Os, Software, User};
use calamine::{Data, Reader, Xlsx};
use laravel::db::Json;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_export_has_a_row_for_every_piece_of_software(_app: Application) -> laravel::Result<()> {
    let year = create!(AcademicSession::factory() { name: "2026-2027", is_default: true }).await?;
    let academic = create!(User::factory() { email: "academic@example.com" }).await?;
    let admin = create!(User::factory() { email: "admin@example.com" }).await?;
    let engineering = create!(Course::factory() { code: "ENG1001", title: "Statics", academic_session: &year }).await?;
    let physics = create!(Course::factory() { code: "PHAS1001", academic_session: &year }).await?;
    create!(Course::factory() { code: "MATH1001", academic_session: &year }).await?;
    for (name, course) in [("Matlab", &engineering), ("Abaqus", &engineering), ("Python", &physics)] {
        create!(Software::factory() {
            name,
            version: Some("1.0"),
            os: Json(vec![Os::Windows, Os::Bsd]),
            course,
            creator: &academic,
            is_free: name == "Python",
        })
        .recycle(&year)
        .await?;
    }
    create!(Software::factory() {
        name: "SolidWorks",
        course: &engineering,
        creator: &academic,
        removed_by: Some(admin.id),
        removed_at: Some(laravel::now()),
    })
    .recycle(&year)
    .await?;
    let other_year = create!(AcademicSession::factory() { name: "2025-2026" }).await?;
    create!(Software::factory() { name: "Old thing", creator: &academic })
        .recycle(&other_year)
        .await?;

    let rows = read(software_workbook(&year).await?);

    assert_eq!(
        rows.len(),
        5,
        "a heading row and one row per piece of software in this year"
    );
    assert_eq!(rows[0][0], "Course code");
    assert_eq!(rows[1][..3], ["ENG1001", "Statics", "Abaqus"]);
    assert_eq!(rows[2][2], "Matlab");
    assert_eq!(rows[2][4], "Windows, BSD");
    assert_eq!(rows[2][6], "academic@example.com");
    assert_eq!(rows[3][2], "SolidWorks");
    assert_eq!(rows[3][12], "admin@example.com");
    assert_eq!(rows[4][..3], ["PHAS1001", physics.title.as_str(), "Python"]);
    assert_eq!(rows[4][8], "Yes");

    Ok(())
}

#[laravel::test]
async fn text_that_looks_like_a_formula_is_exported_as_plain_text(_app: Application) -> laravel::Result<()> {
    let year = create!(AcademicSession::factory() { name: "2026-2027", is_default: true }).await?;
    let sneaky = r#"=HYPERLINK("https://example.com","Click me")"#;
    create!(Software::factory() { name: sneaky, notes: Some("=1+1") })
        .recycle(&year)
        .await?;

    let workbook = software_workbook(&year).await?;
    let mut xlsx = Xlsx::new(Cursor::new(workbook.clone())).expect("a valid xlsx file");
    let formulas = xlsx.worksheet_formula("2026-2027").expect("the sheet's formulas");

    assert!(
        formulas.used_cells().next().is_none(),
        "nothing was written as a formula"
    );
    let rows = read(workbook);
    assert_eq!(rows[1][2], sneaky);
    assert_eq!(rows[1][10], "=1+1");

    Ok(())
}

#[laravel::test]
async fn only_admins_can_download_the_export(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let staff = User::factory().create().await?;
    create!(AcademicSession::factory() { name: "2026-2027", is_default: true }).await?;

    app.get("/exports/software")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_download("lab-software-2026-2027.xlsx");
    app.get("/exports/software").acting_as(&staff).await.assert_forbidden();

    Ok(())
}

/// Reads the first sheet back as rows of text.
fn read(workbook: Vec<u8>) -> Vec<Vec<String>> {
    let mut xlsx = Xlsx::new(Cursor::new(workbook)).expect("a valid xlsx file");
    let sheet = xlsx.worksheet_range_at(0).expect("a sheet").expect("a readable sheet");

    sheet
        .rows()
        .map(|row| {
            row.iter()
                .map(|cell| match cell {
                    Data::Empty => String::new(),
                    other => other.to_string(),
                })
                .collect()
        })
        .collect()
}

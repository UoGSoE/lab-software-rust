//! Validation rules shared by the web forms and the spreadsheet import.

use laravel::validation::{Field, RuleError, ValidationRule};

/// A course code: one or more parts joined by hyphens, each of at least two letters, four digits, then any
/// letters. That covers ENG1234, ENG5059P and joint courses like ENG1234-ABC5678. Schools may use other
/// formats; a dry run of the spreadsheet import lists any codes this rejects.
pub struct CourseCode;

impl ValidationRule for CourseCode {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        match field.value.and_then(|value| value.as_str()) {
            Some(code) if is_course_code(code) => Ok(()),
            _ => Err(field.reject("Course codes look like ENG1234, ENG5059P or ENG1234-ABC5678.")),
        }
    }
}

pub fn is_course_code(code: &str) -> bool {
    code.split('-').all(is_course_code_part)
}

fn is_course_code_part(part: &str) -> bool {
    let letters = part.chars().take_while(char::is_ascii_uppercase).count();
    let rest = &part[letters..];
    let digits = rest.chars().take_while(char::is_ascii_digit).count();

    letters >= 2 && digits == 4 && rest[digits..].chars().all(|c| c.is_ascii_uppercase())
}

#[cfg(test)]
mod tests {
    use super::is_course_code;

    #[test]
    fn course_codes() {
        for good in [
            "ENG1234",
            "ENG5059P",
            "PHAS1001",
            "COMPSCI4004",
            "ENG1234-ABC5678",
            "ENG1234P-ABCD5678P",
        ] {
            assert!(is_course_code(good), "{good}");
        }
        for bad in [
            "",
            "E1234",
            "ENG123",
            "ENG12345",
            "ENG1234p",
            "eng1234",
            "1234ENG",
            "ENG 1234",
            "ENG1234-",
            "-ENG1234",
            "ENG1234--ABC5678",
            "ENG1234-5678",
        ] {
            assert!(!is_course_code(bad), "{bad}");
        }
    }
}

use laravel::db::{Condition, Json};
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{AcademicSession, Course, User};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
pub enum Os {
    Windows,
    Mac,
    Linux,
    #[serde(rename = "BSD")]
    Bsd,
}

impl Os {
    /// The name people know it by: "BSD" rather than "Bsd".
    pub fn label(self) -> &'static str {
        match self {
            Os::Windows => "Windows",
            Os::Mac => "Mac",
            Os::Linux => "Linux",
            Os::Bsd => "BSD",
        }
    }
}

#[model(table = "software")]
pub struct Software {
    pub id: u64,
    pub name: String,
    pub version: Option<String>,
    pub os: Json<Vec<Os>>,
    pub lab: Option<String>,
    pub config: Option<String>,
    pub notes: Option<String>,
    #[default]
    pub is_new: bool,
    #[default]
    pub is_free: bool,
    pub licence_type: Option<String>,
    pub licence_details: Option<String>,
    pub created_by: u64,
    pub academic_session_id: u64,
    pub course_id: Option<u64>,
    pub removed_by: Option<u64>,
    pub removed_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "created_by")]
    pub creator: BelongsTo<User>,
    #[belongs_to(foreign_key = "removed_by")]
    pub remover: BelongsTo<Option<User>>,
    #[belongs_to]
    pub course: BelongsTo<Option<Course>>,
    #[belongs_to]
    pub academic_session: BelongsTo<AcademicSession>,
}

impl Software {
    pub fn in_session(session: &AcademicSession) -> Condition {
        Software::academic_session_id.eq(session.id)
    }

    pub fn is_pending_deletion() -> Condition {
        Software::removed_at.is_not_null()
    }

    /// Software with this name, ignoring case: "Matlab" matches "MATLAB".
    pub fn named(name: &str) -> Condition {
        let pattern = name.replace('\\', "\\\\").replace('%', "\\%").replace('_', "\\_");

        Software::name.like(pattern)
    }
}

#[factory(Software)]
pub struct SoftwareFactory;

impl SoftwareFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Software> {
        let os = *fake.pick(&[Os::Windows, Os::Windows, Os::Windows, Os::Mac, Os::Linux, Os::Bsd]);
        let version = fake.pick(&["1.0", "2.0", "3.0", "10.0"]).to_string();

        create!(Software {
            name: fake.words(2),
            version,
            os: Json(vec![os]),
            creator: User::factory(),
            academic_session: AcademicSession::factory(),
            course: Course::factory(),
        })
    }
}

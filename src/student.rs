use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Student {
    pub id: u32,
    pub name: String,
    pub age: u32,
    pub score: f64,
    pub status: StudentStatus,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub enum StudentStatus {
    #[default]
    Active,
    Inactive,
    Graduated,
    DropOut,
}

impl Student {
    pub fn new(id: u32, name: String, age: u32, score: f64, status: StudentStatus) -> Self {
        Self {
            id,
            name,
            age,
            score,
            status,
        }
    }
}

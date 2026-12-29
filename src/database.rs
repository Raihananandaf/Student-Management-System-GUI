use crate::student::Student;
use std::fs;
use std::io::ErrorKind;

const DATABASE_FILE: &str = "students.json";

// LOAD STUDENTS
pub fn load_students() -> Result<Vec<Student>, Box<dyn std::error::Error>> {
    let data = match fs::read_to_string(DATABASE_FILE) {
        Ok(data) => data,

        // File belum tersedia
        Err(error) if error.kind() == ErrorKind::NotFound => {
            return Ok(Vec::new());
        }

        // Error lainnya
        Err(error) => return Err(Box::new(error)),
    };

    let students: Vec<Student> = serde_json::from_str(&data)?;

    Ok(students)
}

// SAVE STUDENTS
pub fn save_students(students: &[Student]) -> Result<(), Box<dyn std::error::Error>> {
    let data = serde_json::to_string_pretty(students)?;

    fs::write(DATABASE_FILE, data)?;

    Ok(())
}

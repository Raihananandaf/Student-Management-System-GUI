use crate::database;
use crate::student::{Student, StudentStatus};
use eframe::egui;

#[derive(Default)]
pub struct StudentForm {
    pub open: bool,
    pub editing_id: Option<u32>,
    pub confirmation_delete: Option<u32>,
    pub name: String,
    pub age: String,
    pub score: String,
    pub status: StudentStatus,
    pub error: Option<String>,
}

impl StudentForm {
    fn reset(&mut self) {
        self.name.clear();
        self.age.clear();
        self.score.clear();
        self.error = None;
        self.open = false;
        self.status = StudentStatus::Active;
        self.editing_id = None;
    }
}

fn edit_status_form(student: &Student, form: &mut StudentForm) {
    form.open = true;
    form.editing_id = Some(student.id);

    form.name = student.name.clone();
    form.age = student.age.to_string();
    form.score = student.score.to_string();

    form.status = student.status.clone();
    form.error = None;
}

fn status_label(status: &StudentStatus) -> &'static str {
    match status {
        StudentStatus::Active => "Active",
        StudentStatus::Inactive => "Inactive",
        StudentStatus::Graduated => "Graduated",
        StudentStatus::DropOut => "DropOut",
    }
}

pub fn show(
    ui: &mut egui::Ui,
    students: &mut Vec<Student>,
    search_query: &mut String,
    form: &mut StudentForm,
) {
    ui.heading("Students Management");
    ui.label("Manage your student records.");

    ui.add_space(15.0);

    // ADD STUDENT BUTTON
    if ui.button("+ Add Student").clicked() {
        form.open = !form.open;
        form.error = None;
    }

    // ADD STUDENT FORM
    if form.open {
        egui::Frame::group(ui.style()).show(ui, |ui| {
            if form.editing_id.is_some() {
                ui.heading("Edit Student");
            } else {
                ui.heading("Add New Student");
            }

            ui.label("Student Name");
            ui.text_edit_singleline(&mut form.name);

            ui.label("Age");
            ui.text_edit_singleline(&mut form.age);

            ui.label("Score (0-100)");
            ui.text_edit_singleline(&mut form.score);

            // Pilihan Status pada mahasiswa
            ui.label("Student Status");

            egui::ComboBox::from_label("Select Status")
                .selected_text(status_label(&form.status))
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut form.status, StudentStatus::Active, "Active");

                    ui.selectable_value(&mut form.status, StudentStatus::Inactive, "Inactive");

                    ui.selectable_value(&mut form.status, StudentStatus::Graduated, "Graduated");

                    ui.selectable_value(&mut form.status, StudentStatus::DropOut, "DropOut");
                });

            if let Some(error) = &form.error {
                ui.colored_label(egui::Color32::RED, error);
            }

            ui.horizontal(|ui| {
                if ui.button("Save Student").clicked() {
                    let name = form.name.trim().to_string();
                    let age = form.age.trim().parse::<u32>();
                    let score = form.score.trim().parse::<f64>();

                    if name.is_empty() {
                        form.error = Some("Student name cannot be empty.".to_string());
                    } else if let Err(_) = age {
                        form.error = Some("Age must be a valid number.".to_string());
                    } else if let Err(_) = score {
                        form.error = Some("Score must be a valid number.".to_string());
                    } else {
                        let age = age.unwrap();
                        let score = score.unwrap();

                        if age == 0 {
                            form.error = Some("Age must be greater than zero.".to_string());
                        } else if !score.is_finite() || !(0.0..=100.0).contains(&score) {
                            form.error = Some("Score must be between 0 and 100.".to_string());
                        } else {
                            if let Some(id) = form.editing_id {
                                // UPDATE EXISTING STUDENT
                                if let Some(student) = students.iter_mut().find(|s| s.id == id) {
                                    student.name = name;
                                    student.age = age;
                                    student.score = score;
                                    student.status = form.status.clone();
                                }
                            } else {
                                // CREATE NEW STUDENT
                                let id =
                                    students.iter().map(|student| student.id).max().unwrap_or(0)
                                        + 1;

                                students.push(Student::new(
                                    id,
                                    name,
                                    age,
                                    score,
                                    form.status.clone(),
                                ));
                            }

                            form.reset();
                        }
                    }
                }

                if ui.button("Cancel").clicked() {
                    form.reset();
                }
            });
        });
    }

    ui.add_space(15.0);

    // SEARCH INPUT
    ui.horizontal(|ui| {
        ui.label("Search Student:");

        ui.add(
            egui::TextEdit::singleline(search_query)
                .hint_text("Enter student name...")
                .desired_width(220.0),
        );

        if ui.button("Clear").clicked() {
            search_query.clear();
        }
    });

    ui.add_space(15.0);

    // FILTER STUDENTS
    let query = search_query.to_lowercase();

    let filtered_ids: Vec<u32> = students
        .iter()
        .filter(|student| student.name.to_lowercase().contains(&query))
        .map(|student| student.id)
        .collect();

    ui.label(format!("Showing {} student(s)", filtered_ids.len()));

    ui.add_space(10.0);

    // ACTION STATE
    let mut edit_id: Option<u32> = None;
    let mut delete_id: Option<u32> = None;

    // STUDENT TABLE
    egui::ScrollArea::vertical().show(ui, |ui| {
        egui::Grid::new("students_table")
            .striped(true)
            .show(ui, |ui| {
                ui.strong("No.");
                ui.strong("ID");
                ui.strong("Name");
                ui.strong("Age");
                ui.strong("Score");
                ui.strong("Status");
                ui.strong("Actions");

                ui.end_row();

                for (row_number, id) in filtered_ids.iter().enumerate() {
                    if let Some(student) = students.iter().find(|student| student.id == *id) {
                        ui.label((row_number + 1).to_string());
                        ui.label(student.id.to_string());
                        ui.label(&student.name);
                        ui.label(student.age.to_string());
                        ui.label(format!("{:.1}", student.score));
                        ui.label(status_label(&student.status));

                        ui.horizontal(|ui| {
                            if ui.button("Edit").clicked() {
                                edit_id = Some(student.id);
                            }

                            if ui.button("Delete").clicked() {
                                delete_id = Some(student.id);
                            }
                        });

                        ui.end_row();
                    }
                }
            });
    });

    // PROCESS EDIT
    if let Some(id) = edit_id {
        if let Some(student) = students.iter().find(|student| student.id == id).cloned() {
            edit_status_form(&student, form);
        }
    }

    // PROCESS DELETE
    if let Some(id) = delete_id {
        form.confirmation_delete = Some(id);
    }

    if let Some(id) = form.confirmation_delete {
        egui::Window::new("Confirm Delete")
            .collapsible(false)
            .resizable(false)
            .show(ui.ctx(), |ui| {
                ui.label("Are you sure want to delete this student? ");
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    if ui.button("Cancel").clicked() {
                        form.confirmation_delete = None;
                    }

                    if ui.button("Confirm Delete").clicked() {
                        students.retain(|student| student.id != id);

                        if form.editing_id == Some(id) {
                            form.reset();
                        }
                        if let Err(error) = database::save_students(students) {
                            eprintln!("Failed to save students: {error}");
                        }
                        form.reset();

                        form.confirmation_delete = None;
                    }
                });
            });
    }

    // EMPTY STATE
    if students.is_empty() {
        ui.label("No student records available.");
    } else if filtered_ids.is_empty() {
        ui.label("No students match your search.");
    }
}

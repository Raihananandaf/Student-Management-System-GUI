use crate::database;
use crate::student::{Student, StudentStatus};
use eframe::egui;

use crate::components::{dashboard, sidebar, student_table};

#[derive(Default, PartialEq, Clone, Copy)]
pub enum Page {
    #[default]
    Dashboard,
    Students,
}

#[derive(Default)]
pub struct StudentApp {
    current_page: Page,
    students: Vec<Student>,
    search_query: String,
    student_form: student_table::StudentForm,
    database_error: Option<String>,
    dark_mode: bool,
}

impl StudentApp {
    pub fn new() -> Self {
        let mut database_error = None;

        let students = match database::load_students() {
            // Database berhasil dibaca dan memiliki data
            Ok(students) if !students.is_empty() => students,

            // Database berhasil dibaca, tetapi masih kosong
            Ok(_) => {
                let initial_students = vec![
                    Student::new(1, "Student 1".to_string(), 23, 90.0, StudentStatus::Active),
                    Student::new(2, "Student 2".to_string(), 22, 85.0, StudentStatus::Active),
                    Student::new(
                        3,
                        "Student 3".to_string(),
                        21,
                        95.0,
                        StudentStatus::Graduated,
                    ),
                    Student::new(
                        4,
                        "Student 4".to_string(),
                        24,
                        78.0,
                        StudentStatus::Inactive,
                    ),
                    Student::new(5, "Student 5".to_string(), 28, 67.0, StudentStatus::DropOut),
                ];

                if let Err(error) = database::save_students(&initial_students) {
                    database_error = Some(error.to_string());
                }

                initial_students
            }

            // Database gagal dibaca
            Err(error) => {
                database_error = Some(error.to_string());
                Vec::new()
            }
        };

        Self {
            current_page: Page::Dashboard,
            search_query: String::new(),
            student_form: student_table::StudentForm::default(),
            students,
            database_error,
            dark_mode: false,
        }
    }
}

impl eframe::App for StudentApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        ui.ctx().set_visuals(if self.dark_mode {
            egui::Visuals::dark()
        } else {
            egui::Visuals::light()
        });

        if let Some(error) = &self.database_error {
            egui::CentralPanel::default().show(ui, |ui| {
                ui.heading("Database Error");

                ui.colored_label(
                    egui::Color32::RED,
                    "Unable to load or initialize the database.",
                );

                ui.label(error);

                ui.label("Please check students.json before restarting the application.");
            });

            return;
        }

        // HEADER
        egui::Panel::top("header").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.heading("Student Management System");

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label("Admin");
                    let theme_button = if self.dark_mode {
                        "Switch to light mode"
                    } else {
                        "Switch to dark mode"
                    };
                    if ui.button(theme_button).clicked() {
                        self.dark_mode = !self.dark_mode;
                        ui.ctx().set_visuals(if self.dark_mode {
                            egui::Visuals::dark()
                        } else {
                            egui::Visuals::light()
                        });
                    }
                });
            });
        });

        // SIDEBAR
        egui::Panel::left("sidebar")
            .default_size(180.0)
            .show(ui, |ui| {
                if let Some(page) = sidebar::show(ui, self.current_page) {
                    self.current_page = page;
                }
            });

        // MAIN CONTENT
        egui::CentralPanel::default().show(ui, |ui| match self.current_page {
            Page::Dashboard => {
                dashboard::show(ui, &self.students);
            }

            Page::Students => {
                student_table::show(
                    ui,
                    &mut self.students,
                    &mut self.search_query,
                    &mut self.student_form,
                );
            }
        });
    }
}

mod app;
mod components;
mod database;
mod student;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions::default();

    eframe::run_native(
        "Student Management System",
        options,
        Box::new(|_cc| Ok(Box::new(app::StudentApp::new()))),
    )
}

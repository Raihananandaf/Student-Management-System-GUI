use crate::app::Page;
use eframe::egui;

pub fn show(ui: &mut egui::Ui, current_page: Page) -> Option<Page> {
    let mut selected_page = None;
    ui.heading("Aplikasi Portal Mahasiswa");
    ui.separator();

    ui.add_space(10.0);

    if ui
        .selectable_label(current_page == Page::Dashboard, "Dashboard")
        .clicked()
    {
        selected_page = Some(Page::Dashboard);
    }
    if ui
        .selectable_label(current_page == Page::Students, "Students")
        .clicked()
    {
        selected_page = Some(Page::Students);
    }

    selected_page
}

use eframe::egui;

use crate::student::{Student, StudentStatus};

const ACTIVE_COLOR: egui::Color32 = egui::Color32::from_rgb(42, 196, 146);
const INACTIVE_COLOR: egui::Color32 = egui::Color32::from_rgb(255, 181, 71);
const GRADUATED_COLOR: egui::Color32 = egui::Color32::from_rgb(91, 156, 255);
const DROPOUT_COLOR: egui::Color32 = egui::Color32::from_rgb(245, 101, 125);

fn percentage(count: usize, total: usize) -> u32 {
    if total == 0 {
        0
    } else {
        (count as f32 / total as f32 * 100.0).round() as u32
    }
}

fn stat_card(ui: &mut egui::Ui, title: &str, value: usize, color: egui::Color32) {
    egui::Frame::new()
        .fill(ui.visuals().faint_bg_color)
        .stroke(egui::Stroke::new(1.0, color.gamma_multiply(0.35)))
        .corner_radius(egui::CornerRadius::same(12))
        .inner_margin(egui::Margin::same(14))
        .show(ui, |ui| {
            ui.set_min_width(132.0);
            ui.label(title);
            ui.add_space(3.0);
            ui.label(
                egui::RichText::new(value.to_string())
                    .size(27.0)
                    .strong()
                    .color(color),
            );
        });
}

fn draw_donut(ui: &mut egui::Ui, total: usize, counts: &[usize; 4], colors: &[egui::Color32; 4]) {
    let (rect, _) = ui.allocate_exact_size(egui::Vec2::splat(156.0), egui::Sense::hover());
    let center = rect.center();
    let radius = 53.0;
    let stroke_width = 14.0;
    let painter = ui.painter();

    painter.circle_stroke(
        center,
        radius,
        egui::Stroke::new(
            stroke_width,
            ui.visuals().widgets.noninteractive.bg_stroke.color,
        ),
    );

    if total > 0 {
        let gap = 0.035;
        let mut start_angle = -std::f32::consts::FRAC_PI_2;
        for (count, color) in counts.iter().zip(colors) {
            if *count == 0 {
                continue;
            }

            let sweep = *count as f32 / total as f32 * std::f32::consts::TAU;
            let arc_start = start_angle + gap / 2.0;
            let arc_end = start_angle + sweep - gap / 2.0;
            if arc_end > arc_start {
                let steps = ((arc_end - arc_start) * 16.0).ceil().max(2.0) as usize;
                let points = (0..=steps)
                    .map(|step| {
                        let angle = arc_start + (arc_end - arc_start) * step as f32 / steps as f32;
                        center + egui::vec2(angle.cos() * radius, angle.sin() * radius)
                    })
                    .collect();
                painter.add(egui::Shape::line(
                    points,
                    egui::Stroke::new(stroke_width, *color),
                ));
            }
            start_angle += sweep;
        }
    }

    painter.text(
        center - egui::vec2(0.0, 8.0),
        egui::Align2::CENTER_CENTER,
        total.to_string(),
        egui::FontId::proportional(24.0),
        ui.visuals().text_color(),
    );
    painter.text(
        center + egui::vec2(0.0, 17.0),
        egui::Align2::CENTER_CENTER,
        "Students",
        egui::FontId::proportional(12.0),
        ui.visuals().weak_text_color(),
    );
}

fn status_row(ui: &mut egui::Ui, title: &str, count: usize, total: usize, color: egui::Color32) {
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new("●").color(color));
        ui.label(title);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                egui::RichText::new(format!("{}%", percentage(count, total)))
                    .strong()
                    .color(color),
            );
            ui.add_space(12.0);
            ui.label(format!("{count} students"));
        });
    });
}

pub fn show(ui: &mut egui::Ui, students: &[Student]) {
    ui.heading("Dashboard");
    ui.label("Selamat datang di portal mahasiswa.");
    ui.add_space(18.0);

    let total = students.len();
    let counts = [
        students
            .iter()
            .filter(|student| student.status == StudentStatus::Active)
            .count(),
        students
            .iter()
            .filter(|student| student.status == StudentStatus::Inactive)
            .count(),
        students
            .iter()
            .filter(|student| student.status == StudentStatus::Graduated)
            .count(),
        students
            .iter()
            .filter(|student| student.status == StudentStatus::DropOut)
            .count(),
    ];
    let colors = [ACTIVE_COLOR, INACTIVE_COLOR, GRADUATED_COLOR, DROPOUT_COLOR];

    ui.heading("Student Statistics");
    ui.add_space(8.0);
    ui.horizontal_wrapped(|ui| {
        stat_card(ui, "Total Students", total, GRADUATED_COLOR);
        stat_card(ui, "Active Students", counts[0], ACTIVE_COLOR);
        stat_card(ui, "Inactive", counts[1], INACTIVE_COLOR);
        stat_card(ui, "Graduated", counts[2], GRADUATED_COLOR);
        stat_card(ui, "Drop Out", counts[3], DROPOUT_COLOR);
    });

    ui.add_space(18.0);
    egui::Frame::new()
        .fill(ui.visuals().faint_bg_color)
        .stroke(ui.visuals().widgets.noninteractive.bg_stroke)
        .corner_radius(egui::CornerRadius::same(12))
        .inner_margin(egui::Margin::same(16))
        .show(ui, |ui| {
            ui.heading("Student Status Distribution");
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                draw_donut(ui, total, &counts, &colors);
                ui.add_space(12.0);
                ui.vertical(|ui| {
                    ui.set_min_width(230.0);
                    status_row(ui, "Active", counts[0], total, ACTIVE_COLOR);
                    status_row(ui, "Inactive", counts[1], total, INACTIVE_COLOR);
                    status_row(ui, "Graduated", counts[2], total, GRADUATED_COLOR);
                    status_row(ui, "Drop Out", counts[3], total, DROPOUT_COLOR);
                });
            });
        });

    ui.add_space(18.0);
    ui.weak("Recent Activity");
    ui.label("Belum ada aktivitas terbaru.");
}

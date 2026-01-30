//! Demo app for rendering Typst formulas in egui.

use eframe::egui;
use typst_egui::{frame_to_display_list, paint_display_list, PaintConfig, TypstAdapter};

const MATH_FONT: &[u8] = include_bytes!("../../../../husky/assets/fonts/NewCMMath-Regular.otf");

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([800.0, 600.0])
            .with_title("typst-egui formula demo"),
        ..Default::default()
    };

    eframe::run_native(
        "typst-egui formula demo",
        options,
        Box::new(|cc| {
            // Load math font
            let mut fonts = egui::FontDefinitions::default();
            fonts.font_data.insert(
                "NewCMMath".to_owned(),
                std::sync::Arc::new(egui::FontData::from_static(MATH_FONT)),
            );
            fonts
                .families
                .entry(egui::FontFamily::Proportional)
                .or_default()
                .insert(0, "NewCMMath".to_owned());
            cc.egui_ctx.set_fonts(fonts);

            // Use light mode so black text is visible
            cc.egui_ctx.set_visuals(egui::Visuals::light());

            Ok(Box::new(App::new()))
        }),
    )
}

struct App {
    adapter: TypstAdapter,
    input: String,
    display_mode: bool,
    scale: f32,
}

impl App {
    fn new() -> Self {
        Self {
            adapter: TypstAdapter::new(),
            input: "x^2 + y^2 = z^2".to_string(),
            display_mode: true,
            scale: 2.0,
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Top bar with close button
        egui::TopBottomPanel::top("top_bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("typst-egui");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let (rect, response) =
                        ui.allocate_exact_size(egui::vec2(20.0, 20.0), egui::Sense::click());
                    if ui.is_rect_visible(rect) {
                        let stroke = egui::Stroke::new(1.5, ui.visuals().text_color());
                        let margin = 5.0;
                        ui.painter().line_segment(
                            [
                                rect.left_top() + egui::vec2(margin, margin),
                                rect.right_bottom() - egui::vec2(margin, margin),
                            ],
                            stroke,
                        );
                        ui.painter().line_segment(
                            [
                                rect.right_top() + egui::vec2(-margin, margin),
                                rect.left_bottom() + egui::vec2(margin, -margin),
                            ],
                            stroke,
                        );
                    }
                    if response.clicked() {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                });
            });
        });

        egui::SidePanel::left("controls")
            .resizable(true)
            .default_width(250.0)
            .show(ctx, |ui| {
                ui.heading("Typst Formula");
                ui.separator();

                ui.label("Formula (Typst math syntax):");
                ui.text_edit_multiline(&mut self.input);

                ui.separator();
                ui.checkbox(&mut self.display_mode, "Display mode");

                ui.separator();
                ui.add(egui::Slider::new(&mut self.scale, 0.5..=4.0).text("Scale"));
            });

        egui::CentralPanel::default().show(ctx, |ui| {
            let rect = ui.max_rect();
            let painter = ui.painter_at(rect);
            let origin = rect.min + egui::vec2(20.0, 20.0);

            if !self.input.trim().is_empty() {
                match self.adapter.typeset_formula(self.input.trim(), self.display_mode) {
                    Ok(result) => {
                        // Convert to kathy DisplayList
                        let display_list = frame_to_display_list(&result.frame);

                        // Debug info
                        ui.painter().text(
                            origin + egui::vec2(0.0, -15.0),
                            egui::Align2::LEFT_BOTTOM,
                            format!(
                                "DisplayList: {:.1}x{:.1}pt, {} items",
                                display_list.width,
                                display_list.height,
                                display_list.items.len()
                            ),
                            egui::FontId::proportional(12.0),
                            egui::Color32::GRAY,
                        );

                        // Draw bounds
                        let scale = self.scale;
                        let bounds = egui::Rect::from_min_size(
                            origin,
                            egui::vec2(
                                display_list.width as f32 * scale,
                                display_list.height as f32 * scale,
                            ),
                        );
                        painter.rect_stroke(
                            bounds,
                            0.0,
                            egui::Stroke::new(1.0, egui::Color32::RED),
                            egui::StrokeKind::Outside,
                        );

                        // Render
                        paint_display_list(&painter, origin, &display_list, PaintConfig { scale });
                    }
                    Err(diags) => {
                        panic!("Typst error: {:?}", diags);
                    }
                }
            }
        });
    }
}

//! Demo app for rendering Typst formulas in egui.

use eframe::egui;
use typst_egui::{paint_frame, PaintConfig, TypstAdapter};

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
        Box::new(|_cc| Ok(Box::new(App::new()))),
    )
}

struct App {
    adapter: TypstAdapter,
    input: String,
    display_mode: bool,
    scale: f32,
    last_error: Option<String>,
}

impl App {
    fn new() -> Self {
        Self {
            adapter: TypstAdapter::new(),
            input: "x^2 + y^2 = z^2".to_string(),
            display_mode: true,
            scale: 2.0,
            last_error: None,
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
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

                if let Some(err) = &self.last_error {
                    ui.separator();
                    ui.colored_label(egui::Color32::RED, format!("Error: {}", err));
                }
            });

        egui::CentralPanel::default().show(ctx, |ui| {
            let rect = ui.max_rect();
            let painter = ui.painter_at(rect);

            // Add some padding
            let origin = rect.min + egui::vec2(20.0, 20.0);

            if !self.input.trim().is_empty() {
                match self.adapter.typeset_formula(self.input.trim(), self.display_mode) {
                    Ok(result) => {
                        self.last_error = None;
                        paint_frame(
                            &painter,
                            origin,
                            &result.frame,
                            PaintConfig { scale: self.scale },
                        );
                    }
                    Err(diags) => {
                        let msg = diags
                            .iter()
                            .map(|d| d.message.to_string())
                            .collect::<Vec<_>>()
                            .join("; ");
                        self.last_error = Some(msg);
                    }
                }
            }
        });
    }
}

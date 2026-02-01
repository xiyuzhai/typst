//! Demo app for rendering Typst formulas in egui with tree navigation.

use eframe::egui;
use typst::foundations::Bytes;
use typst::text::Font;
use typst_egui::{layout_math_formula, paint_display_list, LayoutConfig, PaintConfig};

const MATH_FONT: &[u8] = include_bytes!("../../../../husky/assets/fonts/NewCMMath-Regular.otf");

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1000.0, 700.0])
            .with_title("typst-egui formula demo"),
        ..Default::default()
    };

    let typst_font = Font::new(Bytes::new(MATH_FONT), 0).expect("Failed to load math font");

    eframe::run_native(
        "typst-egui formula demo",
        options,
        Box::new(move |cc| {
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
            cc.egui_ctx.set_visuals(egui::Visuals::light());

            Ok(Box::new(App::new(typst_font.clone())))
        }),
    )
}

/// A tree node representing a formula category or example.
#[derive(Clone)]
struct TreeNode {
    label: String,
    formula: Option<String>,
    children: Vec<TreeNode>,
    expanded: bool,
}

impl TreeNode {
    fn category(label: &str, children: Vec<TreeNode>) -> Self {
        Self {
            label: label.to_string(),
            formula: None,
            children,
            expanded: true,
        }
    }

    fn example(label: &str, formula: &str) -> Self {
        Self {
            label: label.to_string(),
            formula: Some(formula.to_string()),
            children: vec![],
            expanded: false,
        }
    }

    fn is_leaf(&self) -> bool {
        self.children.is_empty()
    }
}

/// Path to a node in the tree (indices at each level).
type TreePath = Vec<usize>;

struct App {
    tree: Vec<TreeNode>,
    followed: TreePath,
    scale: f32,
    layout_config: LayoutConfig,
    font: Font,
}

impl App {
    fn new(font: Font) -> Self {
        let tree = vec![
            TreeNode::category("Basic", vec![
                TreeNode::example("Variable", "x"),
                TreeNode::example("Number", "42"),
                TreeNode::example("Greek", "alpha + beta"),
            ]),
            TreeNode::category("Scripts", vec![
                TreeNode::example("Superscript", "x^2"),
                TreeNode::example("Subscript", "a_1"),
                TreeNode::example("Both", "x_i^n"),
                TreeNode::example("Nested", "e^(x^2)"),
            ]),
            TreeNode::category("Fractions", vec![
                TreeNode::example("Simple", "1/2"),
                TreeNode::example("Complex", "(a+b)/(c+d)"),
                TreeNode::example("Nested", "1/(1+1/x)"),
            ]),
            TreeNode::category("Radicals", vec![
                TreeNode::example("Square root", "sqrt(x)"),
                TreeNode::example("Cube root", "root(3, x)"),
                TreeNode::example("Complex", "sqrt(x^2 + y^2)"),
            ]),
            TreeNode::category("Fenced", vec![
                TreeNode::example("Parentheses", "(a + b)"),
                TreeNode::example("Brackets", "[x + y]"),
                TreeNode::example("Braces", "{a, b, c}"),
            ]),
            TreeNode::category("Equations", vec![
                TreeNode::example("Pythagorean", "x^2 + y^2 = z^2"),
                TreeNode::example("Quadratic", "x = (-b plus.minus sqrt(b^2 - 4 a c)) / (2a)"),
                TreeNode::example("Euler", "e^(i pi) + 1 = 0"),
            ]),
        ];

        Self {
            tree,
            followed: vec![0, 0], // First example in first category
            scale: 2.0,
            layout_config: LayoutConfig::default(),
            font,
        }
    }

    fn get_node(&self, path: &TreePath) -> Option<&TreeNode> {
        let mut nodes = &self.tree;
        let mut node: Option<&TreeNode> = None;
        for &idx in path {
            if idx < nodes.len() {
                node = Some(&nodes[idx]);
                nodes = &nodes[idx].children;
            } else {
                return None;
            }
        }
        node
    }

    fn get_node_mut(&mut self, path: &TreePath) -> Option<&mut TreeNode> {
        let mut nodes = &mut self.tree;
        for (i, &idx) in path.iter().enumerate() {
            if idx < nodes.len() {
                if i == path.len() - 1 {
                    return Some(&mut nodes[idx]);
                }
                nodes = &mut nodes[idx].children;
            } else {
                return None;
            }
        }
        None
    }

    fn get_formula(&self) -> Option<&str> {
        self.get_node(&self.followed)
            .and_then(|n| n.formula.as_deref())
    }

    /// Move to next sibling or next item in tree order.
    fn move_down(&mut self) {
        if self.followed.is_empty() {
            if !self.tree.is_empty() {
                self.followed = vec![0];
            }
            return;
        }

        // Try to go to first child if expanded
        if let Some(node) = self.get_node(&self.followed) {
            if node.expanded && !node.children.is_empty() {
                self.followed.push(0);
                return;
            }
        }

        // Try to go to next sibling
        loop {
            let len = self.followed.len();
            if len == 0 {
                self.followed = vec![0];
                return;
            }

            let last_idx = self.followed[len - 1];
            let parent_path: TreePath = self.followed[..len - 1].to_vec();
            let siblings_len = if parent_path.is_empty() {
                self.tree.len()
            } else {
                self.get_node(&parent_path)
                    .map(|n| n.children.len())
                    .unwrap_or(0)
            };

            if last_idx + 1 < siblings_len {
                self.followed[len - 1] = last_idx + 1;
                return;
            } else {
                // Go up and try next sibling
                self.followed.pop();
            }
        }
    }

    /// Move to previous item in tree order.
    fn move_up(&mut self) {
        if self.followed.is_empty() {
            return;
        }

        if let Some(last) = self.followed.last_mut() {
            if *last > 0 {
                *last -= 1;
                // Go to last descendant of previous sibling
                loop {
                    if let Some(node) = self.get_node(&self.followed) {
                        if node.expanded && !node.children.is_empty() {
                            self.followed.push(node.children.len() - 1);
                        } else {
                            break;
                        }
                    } else {
                        break;
                    }
                }
            } else {
                // Go to parent
                self.followed.pop();
            }
        }
    }

    /// Toggle expansion or go to first child.
    fn enter(&mut self) {
        let path = self.followed.clone();
        if let Some(node) = self.get_node_mut(&path) {
            if !node.children.is_empty() {
                if node.expanded {
                    self.followed.push(0);
                } else {
                    node.expanded = true;
                }
            }
        }
    }

    /// Go to parent or collapse.
    fn go_parent(&mut self) {
        let path = self.followed.clone();
        if self.followed.len() > 1 {
            // Check if current node is expanded with children
            if let Some(node) = self.get_node(&path) {
                if node.expanded && !node.children.is_empty() {
                    // Collapse instead of going to parent
                    if let Some(node) = self.get_node_mut(&path) {
                        node.expanded = false;
                    }
                    return;
                }
            }
            self.followed.pop();
        } else if let Some(node) = self.get_node_mut(&path) {
            node.expanded = false;
        }
    }

    fn handle_input(&mut self, ctx: &egui::Context) {
        if ctx.input(|i| i.key_pressed(egui::Key::J)) {
            self.move_down();
        }
        if ctx.input(|i| i.key_pressed(egui::Key::K)) {
            self.move_up();
        }
        if ctx.input(|i| i.key_pressed(egui::Key::L) || i.key_pressed(egui::Key::Enter)) {
            self.enter();
        }
        if ctx.input(|i| i.key_pressed(egui::Key::H)) {
            self.go_parent();
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.handle_input(ctx);

        // Top bar
        egui::TopBottomPanel::top("top_bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("typst-egui");
                ui.separator();
                ui.label("Navigate: h/j/k/l or arrows, Enter to expand");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("X").clicked() {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                });
            });
        });

        // Left panel: tree view
        egui::SidePanel::left("tree")
            .resizable(true)
            .default_width(250.0)
            .show(ctx, |ui| {
                ui.heading("Examples");
                ui.separator();

                egui::ScrollArea::vertical().show(ui, |ui| {
                    let tree = self.tree.clone();
                    for (i, node) in tree.iter().enumerate() {
                        self.render_tree_node(ui, node, &vec![i]);
                    }
                });

                ui.separator();
                ui.add(egui::Slider::new(&mut self.scale, 0.5..=4.0).text("Scale"));
                ui.add(
                    egui::Slider::new(&mut self.layout_config.font_size, 8.0..=48.0)
                        .text("Font size"),
                );
            });

        // Central panel: formula display
        egui::CentralPanel::default().show(ctx, |ui| {
            let rect = ui.max_rect();
            let painter = ui.painter_at(rect);
            let origin = rect.min + egui::vec2(20.0, 40.0);

            if let Some(formula) = self.get_formula() {
                // Show formula source
                ui.painter().text(
                    origin + egui::vec2(0.0, -25.0),
                    egui::Align2::LEFT_BOTTOM,
                    format!("Formula: {}", formula),
                    egui::FontId::proportional(14.0),
                    egui::Color32::DARK_GRAY,
                );

                let display_list =
                    layout_math_formula(formula, &self.font, &self.layout_config);

                // Debug info
                ui.painter().text(
                    origin + egui::vec2(0.0, -10.0),
                    egui::Align2::LEFT_BOTTOM,
                    format!(
                        "{:.1}x{:.1}pt, {} items",
                        display_list.width, display_list.height, display_list.items.len()
                    ),
                    egui::FontId::proportional(11.0),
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
                    egui::Stroke::new(1.0, egui::Color32::LIGHT_GRAY),
                    egui::StrokeKind::Outside,
                );

                // Render formula
                paint_display_list(&painter, origin, &display_list, PaintConfig { scale });
            } else {
                ui.painter().text(
                    origin,
                    egui::Align2::LEFT_TOP,
                    "Select an example from the tree",
                    egui::FontId::proportional(16.0),
                    egui::Color32::GRAY,
                );
            }
        });
    }
}

impl App {
    fn render_tree_node(&mut self, ui: &mut egui::Ui, node: &TreeNode, path: &TreePath) {
        let is_followed = *path == self.followed;
        let indent = (path.len() - 1) as f32 * 16.0;

        ui.horizontal(|ui| {
            ui.add_space(indent);

            // Expansion toggle
            if !node.is_leaf() {
                let symbol = if node.expanded { "▼" } else { "▶" };
                if ui.small_button(symbol).clicked() {
                    if let Some(n) = self.get_node_mut(path) {
                        n.expanded = !n.expanded;
                    }
                }
            } else {
                ui.add_space(20.0);
            }

            // Label (clickable, default cursor)
            let label_text = if is_followed {
                egui::RichText::new(&node.label).strong()
            } else {
                egui::RichText::new(&node.label)
            };

            // Use Button with no frame for consistent cursor
            let button = egui::Button::new(label_text).frame(false);
            let response = ui.add(button);

            // Orange border for followed item
            if is_followed {
                ui.painter().rect_stroke(
                    response.rect.expand(2.0),
                    2.0,
                    egui::Stroke::new(2.0, egui::Color32::from_rgb(255, 165, 0)),
                    egui::StrokeKind::Outside,
                );
            }

            if response.clicked() {
                self.followed = path.clone();
            }
        });

        // Render children if expanded
        if node.expanded {
            for (i, child) in node.children.iter().enumerate() {
                let mut child_path = path.clone();
                child_path.push(i);
                self.render_tree_node(ui, child, &child_path);
            }
        }
    }
}

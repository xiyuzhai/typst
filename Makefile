# typst-egui development helpers

.PHONY: egui-build egui-demo egui-demo-release check

egui-build:
	cargo build -p typst-egui

egui-demo:
	cargo run -p typst-egui --example formula

egui-demo-release:
	cargo run --release -p typst-egui --example formula

check:
	cargo check -p typst-adapter -p typst-egui

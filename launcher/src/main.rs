use eframe::egui;
use engine_shared::EngineConfig;
use std::path::PathBuf;
use std::process::Command;

const RESOLUTIONS: &[(u32, u32)] = &[
    (1280, 720),
    (1600, 900),
    (1920, 1080),
    (2560, 1440),
];

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([420.0, 380.0])
            .with_resizable(false),
        ..Default::default()
    };

    eframe::run_native(
        "Rust3D Engine Launcher",
        options,
        Box::new(|cc| {
            egui_extras_setup(&cc.egui_ctx);
            Box::new(LauncherApp::new())
        }),
    )
}

/// Slightly larger default text — launcher UIs get read at a glance, not
/// studied, so err toward legible over compact.
fn egui_extras_setup(ctx: &egui::Context) {
    let mut style = (*ctx.style()).clone();
    for (_, font_id) in style.text_styles.iter_mut() {
        font_id.size *= 1.1;
    }
    ctx.set_style(style);
}

#[derive(PartialEq, Clone, Copy)]
enum Quality {
    Low,
    Medium,
    High,
}

impl Quality {
    fn as_u8(self) -> u8 {
        match self {
            Quality::Low => 0,
            Quality::Medium => 1,
            Quality::High => 2,
        }
    }

    fn from_u8(v: u8) -> Self {
        match v {
            0 => Quality::Low,
            2 => Quality::High,
            _ => Quality::Medium,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Quality::Low => "Low",
            Quality::Medium => "Medium",
            Quality::High => "High",
        }
    }
}

struct LauncherApp {
    width: u32,
    height: u32,
    custom_resolution: bool,
    fullscreen: bool,
    vsync: bool,
    quality: Quality,
    status: Option<String>,
    status_is_error: bool,
}

impl LauncherApp {
    fn new() -> Self {
        let config = EngineConfig::load();
        let known_resolution = RESOLUTIONS.contains(&(config.width, config.height));
        Self {
            width: config.width,
            height: config.height,
            custom_resolution: !known_resolution,
            fullscreen: config.fullscreen,
            vsync: config.vsync,
            quality: Quality::from_u8(config.quality),
            status: None,
            status_is_error: false,
        }
    }

    fn current_config(&self) -> EngineConfig {
        EngineConfig {
            width: self.width,
            height: self.height,
            fullscreen: self.fullscreen,
            vsync: self.vsync,
            quality: self.quality.as_u8(),
        }
    }

    /// Looks for the engine binary next to the launcher binary first (how
    /// a packaged release ships: both exes in the same folder), then falls
    /// back to the workspace's target/<profile>/ dir so `cargo run -p
    /// launcher` works straight out of a dev checkout too.
    fn find_engine_binary() -> Option<PathBuf> {
        let exe_name = if cfg!(windows) {
            "rust3d_engine.exe"
        } else {
            "rust3d_engine"
        };

        if let Ok(launcher_exe) = std::env::current_exe() {
            if let Some(dir) = launcher_exe.parent() {
                let candidate = dir.join(exe_name);
                if candidate.exists() {
                    return Some(candidate);
                }
            }
        }

        // Dev fallback: CARGO_MANIFEST_DIR is baked in at compile time as
        // this crate's own directory, so this is correct regardless of the
        // cwd `cargo run` was invoked from (workspace root, this crate's
        // dir, wherever).
        let workspace_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .map(PathBuf::from);
        if let Some(root) = workspace_root {
            for profile in ["release", "debug"] {
                let candidate = root.join("target").join(profile).join(exe_name);
                if candidate.exists() {
                    return Some(candidate);
                }
            }
        }

        None
    }

    fn launch(&mut self) {
        if let Err(e) = self.current_config().save() {
            self.status = Some(format!("Failed to save config.toml: {e}"));
            self.status_is_error = true;
            return;
        }

        match Self::find_engine_binary() {
            Some(path) => match Command::new(&path).spawn() {
                Ok(_) => {
                    self.status = Some(format!("Launched {}", path.display()));
                    self.status_is_error = false;
                }
                Err(e) => {
                    self.status = Some(format!("Failed to launch {}: {e}", path.display()));
                    self.status_is_error = true;
                }
            },
            None => {
                self.status = Some(
                    "Couldn't find the engine binary. Build it first: \
                     `cargo build --release -p engine` (or --p rust3d_engine \
                     depending on your package name), then relaunch."
                        .to_string(),
                );
                self.status_is_error = true;
            }
        }
    }
}

impl eframe::App for LauncherApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Rust3D Engine");
            ui.add_space(8.0);

            ui.label("Resolution");
            ui.horizontal(|ui| {
                for &(w, h) in RESOLUTIONS {
                    let selected = !self.custom_resolution && self.width == w && self.height == h;
                    if ui.selectable_label(selected, format!("{w}×{h}")).clicked() {
                        self.width = w;
                        self.height = h;
                        self.custom_resolution = false;
                    }
                }
                let custom_selected = self.custom_resolution;
                if ui.selectable_label(custom_selected, "Custom").clicked() {
                    self.custom_resolution = true;
                }
            });

            if self.custom_resolution {
                ui.horizontal(|ui| {
                    ui.label("Width:");
                    ui.add(egui::DragValue::new(&mut self.width).clamp_range(320..=7680));
                    ui.label("Height:");
                    ui.add(egui::DragValue::new(&mut self.height).clamp_range(240..=4320));
                });
            }

            ui.add_space(12.0);
            ui.checkbox(&mut self.fullscreen, "Fullscreen (borderless)");
            ui.checkbox(&mut self.vsync, "V-Sync");

            ui.add_space(12.0);
            ui.label("Graphics quality");
            ui.horizontal(|ui| {
                for q in [Quality::Low, Quality::Medium, Quality::High] {
                    ui.selectable_value(&mut self.quality, q, q.label());
                }
            });

            ui.add_space(20.0);
            ui.separator();
            ui.add_space(10.0);

            let launch_button = egui::Button::new(egui::RichText::new("Launch").size(18.0))
                .min_size(egui::vec2(120.0, 36.0));
            if ui.add(launch_button).clicked() {
                self.launch();
            }

            if let Some(status) = &self.status {
                ui.add_space(8.0);
                let color = if self.status_is_error {
                    egui::Color32::from_rgb(220, 90, 90)
                } else {
                    egui::Color32::from_rgb(120, 200, 140)
                };
                ui.colored_label(color, status);
            }
        });
    }
}

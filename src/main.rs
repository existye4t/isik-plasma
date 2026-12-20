mod backend;
use eframe::egui::{self, Color32, RichText, Vec2};
use serde::{Deserialize, Serialize};
use std::{
    path::PathBuf,
    sync::mpsc,
    time::{Duration, Instant},
};

#[derive(Serialize, Deserialize)]
struct Preferences {
    presets: [u8; 4],
}
impl Default for Preferences {
    fn default() -> Self {
        Self {
            presets: [20, 45, 70, 100],
        }
    }
}
fn config_path() -> Option<PathBuf> {
    dirs::config_dir().map(|p| p.join("isik-plasma/preferences.json"))
}
fn load() -> Preferences {
    config_path()
        .and_then(|p| std::fs::read(p).ok())
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default()
}
fn save(prefs: &Preferences) -> Result<(), String> {
    let path = config_path().ok_or("No configuration directory")?;
    std::fs::create_dir_all(path.parent().unwrap()).map_err(|e| e.to_string())?;
    std::fs::write(path, serde_json::to_vec_pretty(prefs).unwrap()).map_err(|e| e.to_string())
}
enum Reply {
    Read(Result<Vec<backend::Display>, String>),
    Set(Result<(), String>),
}
struct App {
    displays: Vec<backend::Display>,
    selected: usize,
    level: u8,
    prefs: Preferences,
    editing: bool,
    draft: [u8; 4],
    message: String,
    tx: mpsc::Sender<Reply>,
    rx: mpsc::Receiver<Reply>,
    busy: bool,
    pending: Option<(String, u8, Instant)>,
    last_read: Instant,
}
impl App {
    fn new() -> Self {
        let (tx, rx) = mpsc::channel();
        let prefs = load();
        let draft = prefs.presets;
        let mut app = Self {
            displays: vec![],
            selected: 0,
            level: 45,
            prefs,
            editing: false,
            draft,
            message: "Connecting to KDE Plasma…".into(),
            tx,
            rx,
            busy: false,
            pending: None,
            last_read: Instant::now(),
        };
        app.read();
        app
    }
    fn read(&mut self) {
        if self.busy {
            return;
        }
        self.busy = true;
        self.last_read = Instant::now();
        let tx = self.tx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(Reply::Read(backend::read()));
        });
    }
    fn send(&mut self, name: String, level: u8) {
        self.busy = true;
        let tx = self.tx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(Reply::Set(backend::set(&name, level)));
        });
    }
}
fn sun(ui: &mut egui::Ui, level: u8) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(68.0), egui::Sense::hover());
    let c = rect.center();
    let p = ui.painter();
    let gold = Color32::from_rgb(255, 198, 105);
    p.circle_filled(
        c,
        32.0,
        Color32::from_rgba_unmultiplied(255, 174, 65, 12 + level / 5),
    );
    for i in 0..8 {
        let a = i as f32 * std::f32::consts::TAU / 8.0;
        let d = egui::vec2(a.cos(), a.sin());
        p.line_segment([c + d * 21.0, c + d * 29.0], egui::Stroke::new(2.5, gold));
    }
    p.circle_filled(c, 15.0, gold);
}
impl eframe::App for App {
    fn ui(&mut self, root: &mut egui::Ui, _: &mut eframe::Frame) {
        let ctx = root.ctx().clone();
        while let Ok(reply) = self.rx.try_recv() {
            self.busy = false;
            match reply {
                Reply::Read(Ok(displays)) => {
                    let old = self.displays.get(self.selected).map(|d| d.name.clone());
                    self.displays = displays;
                    self.selected = old
                        .and_then(|n| self.displays.iter().position(|d| d.name == n))
                        .unwrap_or(0);
                    if self.pending.is_none() {
                        if let Some(v) = self.displays.get(self.selected).and_then(|d| d.brightness)
                        {
                            self.level = v;
                        }
                    }
                    self.message = if self.displays.is_empty() {
                        "No displays found".into()
                    } else {
                        "Connected to KDE Plasma".into()
                    };
                }
                Reply::Read(Err(e)) => self.message = e,
                Reply::Set(Ok(())) => {
                    self.message = "Brightness updated".into();
                    self.read();
                }
                Reply::Set(Err(e)) => {
                    self.message = format!("Update failed: {e}");
                }
            }
        }
        if !self.busy {
            if let Some((name, level, at)) = self.pending.clone() {
                if at.elapsed() >= Duration::from_millis(180) {
                    self.pending = None;
                    self.send(name, level);
                }
            } else if self.last_read.elapsed() > Duration::from_secs(8) {
                self.read();
            }
        }
        egui::CentralPanel::default().show(root, |ui| {
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                sun(ui, self.level);
                ui.vertical(|ui| {
                    ui.label(RichText::new("Isik").size(27.0).strong());
                    ui.label(RichText::new("Plasma brightness control").weak());
                });
            });
            ui.add_space(14.0);
            egui::Frame::group(ui.style())
                .inner_margin(16)
                .show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    ui.label(RichText::new("DISPLAY").small().strong().weak());
                    let current = self
                        .displays
                        .get(self.selected)
                        .map(|d| d.name.as_str())
                        .unwrap_or("No display");
                    let mut next = self.selected;
                    egui::ComboBox::from_id_salt("display")
                        .selected_text(current)
                        .show_ui(ui, |ui| {
                            for (i, d) in self.displays.iter().enumerate() {
                                ui.selectable_value(&mut next, i, &d.name);
                            }
                        });
                    if next != self.selected {
                        self.selected = next;
                        if let Some(v) = self.displays.get(next).and_then(|d| d.brightness) {
                            self.level = v;
                        }
                    }
                    ui.add_space(14.0);
                    ui.horizontal(|ui| {
                        ui.label("Brightness");
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(
                                RichText::new(format!("{}%", self.level))
                                    .size(30.0)
                                    .strong()
                                    .color(Color32::from_rgb(255, 198, 105)),
                            );
                        });
                    });
                    let available = self
                        .displays
                        .get(self.selected)
                        .and_then(|d| d.brightness)
                        .is_some();
                    let mut changed = false;
                    ui.add_enabled_ui(available, |ui| {
                        ui.spacing_mut().slider_width = (ui.available_width() - 8.0).max(80.0);
                        changed |= ui
                            .add(egui::Slider::new(&mut self.level, 0..=100).show_value(false))
                            .changed();
                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            for level in self.prefs.presets {
                                if ui.button(format!("{level}%")).clicked() {
                                    self.level = level.min(100);
                                    changed = true;
                                }
                            }
                        });
                    });
                    if changed {
                        if let Some(d) = self.displays.get(self.selected) {
                            self.pending = Some((d.name.clone(), self.level, Instant::now()));
                        }
                    }
                    if !available {
                        ui.label("Brightness control is unavailable for this display.");
                    }
                });
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new(&self.message).small().weak());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Refresh").clicked() && self.pending.is_none() {
                        self.read();
                    }
                    if ui.button("Presets").clicked() {
                        self.draft = self.prefs.presets;
                        self.editing = true;
                    }
                });
            });
        });
        if self.editing {
            egui::Window::new("Edit presets")
                .collapsible(false)
                .resizable(false)
                .show(&ctx, |ui| {
                    for (i, v) in self.draft.iter_mut().enumerate() {
                        ui.add(egui::Slider::new(v, 0..=100).text(format!("Level {}", i + 1)));
                    }
                    ui.horizontal(|ui| {
                        if ui.button("Save").clicked() {
                            self.prefs.presets = self.draft;
                            self.message =
                                save(&self.prefs).err().unwrap_or("Presets saved".into());
                            self.editing = false;
                        }
                        if ui.button("Cancel").clicked() {
                            self.editing = false;
                        }
                    });
                });
        }
        ctx.request_repaint_after(Duration::from_millis(100));
    }
}
fn main() -> eframe::Result {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if !args.is_empty() {
        let result: Result<(), String> = match args.as_slice() {
            [flag] if flag == "--help" || flag == "-h" => {
                println!(
                    "Isik Plasma\n  isik-plasma                 Open the interface\n  isik-plasma --status        List displays\n  isik-plasma --set DISPLAY PERCENT"
                );
                Ok(())
            }
            [flag] if flag == "--status" => backend::read().map(|displays| {
                for d in displays {
                    println!(
                        "{}: {}",
                        d.name,
                        d.brightness
                            .map(|v| format!("{v}%"))
                            .unwrap_or_else(|| "unavailable".into())
                    );
                }
            }),
            [flag, display, value] if flag == "--set" => match value.parse::<u8>() {
                Ok(v) if v <= 100 => backend::set(display, v),
                _ => Err("Percentage must be between 0 and 100".into()),
            },
            _ => Err("Unknown arguments. Use --help.".into()),
        };
        if let Err(e) = result {
            eprintln!("{e}");
            std::process::exit(1);
        }
        return Ok(());
    }
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([460.0, 340.0])
            .with_min_inner_size([380.0, 300.0])
            .with_app_id("isik-plasma"),
        ..Default::default()
    };
    eframe::run_native(
        "Isik",
        options,
        Box::new(|cc| {
            let mut visuals = egui::Visuals::dark();
            visuals.panel_fill = Color32::from_rgb(25, 28, 34);
            visuals.weak_text_color = Some(Color32::from_rgb(172, 180, 194));
            visuals.override_text_color = Some(Color32::from_rgb(238, 240, 245));
            visuals.widgets.active.bg_fill = Color32::from_rgb(174, 116, 45);
            visuals.widgets.hovered.bg_fill = Color32::from_rgb(105, 78, 43);
            visuals.selection.bg_fill = Color32::from_rgb(174, 116, 45);
            cc.egui_ctx.set_visuals(visuals);
            Ok(Box::new(App::new()))
        }),
    )
}

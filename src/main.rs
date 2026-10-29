use eframe::egui;

mod heatsim;

#[derive(PartialEq)]
enum ScanType {
    Mura,
    Point,
}

struct GUI {
    frame_pos: i32,
    laser_power: f32,
    scan_type: ScanType,
    playing: bool,
    frames: Option<Vec<i32>>,
}

impl GUI {
    fn new(cc: &eframe::CreationContext<'_>) -> GUI {
        Self::default()
    }
}

impl Default for GUI {
    fn default() -> Self {
        Self {
            frame_pos: 0,
            laser_power: 100f32,
            scan_type: ScanType::Point,
            playing: false,
            frames: None,
        }
    }
}

impl eframe::App for GUI {
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        egui::Panel::top("frame_control_panel").show(ui, |ui| {
            ui.add_enabled_ui(self.frames.is_some(), |ui| {
                ui.horizontal(|ui| {
                    ui.add(
                        egui::Slider::new(
                            &mut self.frame_pos,
                            0..=self.frames.as_ref().map_or(0, |x| x.len() as i32),
                        )
                        .text("Frame"),
                    );
                    if ui.button("⏮").clicked() {
                        self.frame_pos = 0;
                    }
                    if ui.button(if self.playing { "⏸" } else { "▶" }).clicked() {
                        self.playing ^= true;
                    }
                    if ui.button("⏹").clicked() {
                        self.playing = false;
                        self.frame_pos = 0;
                    }
                    if ui.button("⏭").clicked() {
                        self.frame_pos = 100;
                    }
                });
            });
        });
        egui::Panel::right("param_control_panel").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.selectable_value(&mut self.scan_type, ScanType::Point, "Point");
                ui.selectable_value(&mut self.scan_type, ScanType::Mura, "MURA");
            });
            ui.add(
                egui::Slider::new(&mut self.laser_power, 100.0..=500.0).text("Laser Power (mW)"),
            );
            if ui.button("Generate").clicked() {
                self.frames = Some(vec![1; 100]);
                self.frame_pos = 0;
            }
        });
    }
}

fn main() -> eframe::Result {
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default(),
        ..Default::default()
    };
    eframe::run_native(
        "Heat Sim",
        native_options,
        Box::new(|cc| Ok(Box::new(GUI::new(cc)))),
    )
}

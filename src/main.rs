// use clap::Parser;

// mod metrics;

// #[derive(Parser, Debug)]
// #[command(name = "rusterOsMon")]
// #[command(about = "Rust system monitoring agent", long_about = None)]
// struct Args {
//     /// Interval between samples, in milliseconds
//     #[arg(long, default_value_t = 2000)]
//     interval_ms: u64,
// }

// #[tokio::main(flavor = "multi_thread")]
// async fn main() {
//     let args = Args::parse();

//     loop {
//         let snap = metrics::collect_snapshot(args.interval_ms);
//         println!("{}", serde_json::to_string(&snap).unwrap());
//         tokio::time::sleep(std::time::Duration::from_millis(args.interval_ms)).await;
//     }
// }

mod metrics;

struct MonitorApp {
    last: Option<metrics::Snapshot>,
    interval_ms: u64,
    next_refresh: std::time::Instant,
}

impl Default for MonitorApp {
    fn default() -> Self {
        Self {
            last: None,
            interval_ms: 2000,
            next_refresh: std::time::Instant::now(),
        }
    }
}

impl eframe::App for MonitorApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if std::time::Instant::now() >= self.next_refresh {
            self.last = Some(metrics::collect_snapshot(self.interval_ms));
            self.next_refresh =
                std::time::Instant::now() + std::time::Duration::from_millis(self.interval_ms);
        }

        egui::TopBottomPanel::top("top").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("rusterOsMon");
                ui.separator();
                ui.label("Interval (ms):");
                let mut ms = self.interval_ms as i64;
                if ui.add(egui::DragValue::new(&mut ms).speed(100)).changed() {
                    self.interval_ms = ms.max(200) as u64;
                }
            });
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            if let Some(snap) = &self.last {
                ui.heading("OS");
                ui.label(format!(
                    "{} | kernel: {} | version: {} | host: {}",
                    snap.os.name.clone().unwrap_or_default(),
                    snap.os.kernel_version.clone().unwrap_or_default(),
                    snap.os.os_version.clone().unwrap_or_default(),
                    snap.os.host_name.clone().unwrap_or_default()
                ));

                ui.separator();
                ui.heading("CPU");
                ui.label(format!(
                    "Cores: {} | Avg: {:.1}%",
                    snap.cpu.cores, snap.cpu.usage_percent
                ));
                for (i, p) in snap.cpu.per_core_percent.iter().enumerate() {
                    ui.add(
                        egui::widgets::ProgressBar::new((*p / 100.0) as f32)
                            .text(format!("CPU{}: {:.1}%", i, p)),
                    );
                }

                ui.separator();
                ui.heading("Memory");
                ui.label(format!(
                    "Used: {} / {} ({:.1}%)",
                    bytesize::to_string(snap.memory.used_bytes, true),
                    bytesize::to_string(snap.memory.total_bytes, true),
                    snap.memory.used_percent
                ));

                ui.separator();
                ui.heading("Disks");
                egui::Grid::new("disks_grid").striped(true).show(ui, |ui| {
                    ui.label("Name");
                    ui.label("FS");
                    ui.label("Mount");
                    ui.label("Total");
                    ui.label("Available");
                    ui.label("Used%");
                    ui.end_row();

                    for d in &snap.disks {
                        ui.label(&d.name);
                        ui.label(&d.fs);
                        ui.label(&d.mount);
                        ui.label(bytesize::to_string(d.total_bytes, true));
                        ui.label(bytesize::to_string(d.available_bytes, true));
                        ui.label(format!("{:.1}%", d.used_percent));
                        ui.end_row();
                    }
                });
            } else {
                ui.label("Collecting first snapshot...");
            }
        });

        ctx.request_repaint_after(std::time::Duration::from_millis(16));
    }
}

fn main() -> Result<(), eframe::Error> {
    let options = eframe::NativeOptions::default();
    eframe::run_native(
        "rusterOsMon",
        options,
        Box::new(|_cc| Box::new(MonitorApp::default())),
    )
}


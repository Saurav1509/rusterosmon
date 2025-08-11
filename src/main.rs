use clap::{Parser, Subcommand};
use std::sync::{Arc, Mutex};
use tokio::time::{interval, Duration};

mod metrics;
mod server;

#[derive(Parser)]
#[command(name = "rusterOsMon")]
#[command(about = "Rust system monitoring agent")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, PartialEq)]
enum Commands {
    /// Run GUI mode
    Gui,
    /// Run as HTTP server
    Server {
        #[arg(long, default_value_t = 3000)]
        port: u16,
        #[arg(long, default_value_t = 2000)]
        interval_ms: u64,
    },
    /// Output JSON to console
    Console {
        #[arg(long, default_value_t = 2000)]
        interval_ms: u64,
    },
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();

    if cli.command == Commands::Gui {
        println!("printed when run gui");
    }

    match cli.command {
        Commands::Gui => {
            run_gui().await?;
        }
        Commands::Server { port, interval_ms } => {
            run_server(port, interval_ms).await?;
        }
        Commands::Console { interval_ms } => {
            run_console(interval_ms).await?;
        }
    }

    Ok(())
}

async fn run_server(port: u16, interval_ms: u64) -> Result<(), Box<dyn std::error::Error>> {
    let state = server::AppState {
        latest_snapshot: Arc::new(Mutex::new(None)),
    };

    // Background task to collect metrics
    let metrics_state = state.clone();
    tokio::spawn(async move {
        let mut interval = interval(Duration::from_millis(interval_ms));
        loop {
            interval.tick().await;
            let snapshot = metrics::collect_snapshot(interval_ms);
            *metrics_state.latest_snapshot.lock().unwrap() = Some(snapshot);
        }
    });

    let app = server::create_router(state);
    let listener = tokio::net::TcpListener::bind(format!("0.0.0.0:{}", port)).await?;
    
    println!("Server running on http://localhost:{}", port);
    println!("API endpoint: http://localhost:{}/api/metrics", port);
    
    axum::serve(listener, app).await?;
    Ok(())
}

async fn run_console(interval_ms: u64) -> Result<(), Box<dyn std::error::Error>> {
    let mut interval = interval(Duration::from_millis(interval_ms));
    loop {
        interval.tick().await;
        let snapshot = metrics::collect_snapshot(interval_ms);
        println!("{}", serde_json::to_string_pretty(&snapshot)?);
    }
}

async fn run_gui() -> Result<(), Box<dyn std::error::Error>> {
    // Your existing GUI code here
    let options = eframe::NativeOptions::default();
    eframe::run_native(
        "rusterOsMon",
        options,
        Box::new(|_cc| Box::new(MonitorApp::default())),
    )?;
    Ok(())
}

// Include your existing MonitorApp struct and implementation here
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
        // Your existing GUI implementation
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

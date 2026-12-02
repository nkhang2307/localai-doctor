#![cfg_attr(all(target_os = "windows", not(debug_assertions)), windows_subsystem = "windows")]
mod gui;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([1050.0, 720.0])
            .with_min_inner_size([700.0, 520.0]),
        #[cfg(target_os = "windows")]
        renderer: eframe::Renderer::Wgpu,
        ..Default::default()
    };
    let result = eframe::run_native(
        "LocalAI Doctor",
        options,
        Box::new(|cc| Ok(Box::new(gui::Doctor::new(cc)))),
    );
    if let Err(ref error) = result {
        let message = format!("LocalAI Doctor startup failed: {error:?}\n");
        eprintln!("{message}");
        if let Some(path) = std::env::var_os("LOCALAI_DOCTOR_STARTUP_LOG") {
            let _ = std::fs::write(path, message);
        }
    }
    result
}

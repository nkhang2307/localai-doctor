use eframe::egui::{self, Color32, RichText};
use localai_doctor::{advisor::{self, Quant}, backend::{self, Backend, Benchmark, Connection, Run}, hardware::{self, Hardware}, report, gib, AppResult};
use std::{path::Path, sync::{Arc, atomic::{AtomicBool, Ordering}, mpsc::{self, Receiver, Sender, TryRecvError}}, thread, time::Duration};

#[derive(PartialEq, Eq, Clone, Copy)]
enum Page { Hardware, Advisor, Benchmark, Reports, About }
enum Event { Hardware(Hardware), Models(Vec<String>), Run(Run), Finished(Benchmark), Error(String) }

pub struct Doctor {
    page: Page,
    hardware: Option<Hardware>,
    quant: Quant,
    context: u32,
    engine: Backend,
    port: u16,
    model: String,
    models: Vec<String>,
    tokens: u32,
    runs: u32,
    active_runs: Vec<Run>,
    history: Vec<Benchmark>,
    receiver: Option<Receiver<Event>>,
    cancel: Option<Arc<AtomicBool>>,
    busy: Option<String>,
    status: String,
    error: bool,
    output_path: String,
    preview: String,
    dark: bool,
}
fn metric(v: Option<f64>) -> String { v.map(|x| format!("{x:.2}")).unwrap_or_else(|| "—".into()) }
fn task_result<T>(r: AppResult<T>, tx: &Sender<Event>, map: impl FnOnce(T) -> Event) { let _ = tx.send(match r { Ok(x) => map(x), Err(e) => Event::Error(e.to_string()) }); }
impl Doctor {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        cc.egui_ctx.set_visuals(egui::Visuals::dark());
        let mut app = Self { page: Page::Hardware, hardware: None, quant: Quant::Q4, context: 4096, engine: Backend::Ollama, port: 11434, model: String::new(), models: Vec::new(), tokens: 128, runs: 3, active_runs: Vec::new(), history: Vec::new(), receiver: None, cancel: None, busy: None, status: "Ready".into(), error: false, output_path: "localai-doctor-report.json".into(), preview: String::new(), dark: true };
        app.scan(); app
    }
    fn start(&mut self, label: &str, work: impl FnOnce(Sender<Event>) + Send + 'static) {
        if self.busy.is_some() { return; }
        let (tx, rx) = mpsc::channel();
        self.receiver = Some(rx); self.busy = Some(label.into()); self.status = label.into(); self.error = false;
        thread::spawn(move || work(tx));
    }
    fn scan(&mut self) { self.start("Scanning hardware…", |tx| { let _ = tx.send(Event::Hardware(hardware::scan())); }); }
    fn connection(&self) -> Connection { Connection { backend: self.engine, port: self.port } }
    fn fetch_models(&mut self) {
        let conn = self.connection();
        self.start("Fetching models…", move |tx| task_result(conn.models(), &tx, Event::Models));
    }
    fn begin_benchmark(&mut self) {
        if self.busy.is_some() { return; }
        if self.model.trim().is_empty() { self.status = "Select or enter a model first.".into(); self.error = true; return; }
        let conn = self.connection(); let model = self.model.trim().to_owned(); let tokens = self.tokens; let runs = self.runs;
        let cancel = Arc::new(AtomicBool::new(false)); self.cancel = Some(cancel.clone()); self.active_runs.clear();
        self.start("Benchmark running…", move |tx| {
            let result = backend::benchmark(&conn, &model, tokens, runs, &cancel, |run| { let _ = tx.send(Event::Run(run)); });
            task_result(result, &tx, Event::Finished);
        });
    }
    fn finish(&mut self, status: String, error: bool) { self.status = status; self.error = error; self.busy = None; self.receiver = None; self.cancel = None; }
    fn poll(&mut self) {
        loop {
            let event = match self.receiver.as_ref().map(|r| r.try_recv()) {
                Some(Ok(e)) => e,
                Some(Err(TryRecvError::Disconnected)) => { self.finish("Worker ended without a result.".into(), true); break; }
                _ => break,
            };
            match event {
                Event::Hardware(h) => { self.hardware = Some(h); self.preview.clear(); self.finish("Hardware scan complete.".into(), false); }
                Event::Models(models) => { if !models.contains(&self.model) { self.model = models.first().cloned().unwrap_or_default(); } self.models = models; self.finish(format!("{} model(s) found.", self.models.len()), false); }
                Event::Run(run) => { self.active_runs.push(run); }
                Event::Finished(b) => { let msg = if b.cancelled { "Benchmark cancelled between runs." } else { "Benchmark complete." }; self.history.push(b); self.preview.clear(); self.finish(msg.into(), false); }
                Event::Error(e) => { self.finish(e, true); }
            }
        }
    }
    fn hardware_page(&mut self, ui: &mut egui::Ui) {
        ui.heading("Hardware overview"); ui.label("Inspect your system without uploading any data.");
        if ui.add_enabled(self.busy.is_none(), egui::Button::new("Rescan hardware")).clicked() { self.scan(); }
        ui.separator();
        let Some(h) = &self.hardware else { ui.label("Hardware data not available yet."); return; };
        ui.columns(2, |cols| {
            cols[0].group(|ui| { ui.label("SYSTEM"); ui.heading(format!("{} / {}", h.os, h.arch)); ui.label(&h.cpu); ui.label(format!("{} logical CPU cores", h.logical_cores)); });
            cols[1].group(|ui| { ui.label("SYSTEM MEMORY"); ui.heading(format!("{:.1} GiB available", gib(h.available_bytes))); let fraction = if h.ram_bytes > 0 { (h.available_bytes as f32 / h.ram_bytes as f32).clamp(0.0,1.0) } else { 0.0 }; ui.add(egui::ProgressBar::new(fraction).text(format!("{:.1} GiB total",gib(h.ram_bytes)))); });
        });
        ui.add_space(10.0); ui.heading("Graphics devices");
        for g in &h.gpus {
            ui.group(|ui| { ui.strong(&g.name); ui.label(format!("{} · {}",g.vendor,g.source)); ui.label(format!("VRAM: {} | Free: {}", if g.unified { "Unified system memory".into() } else { g.dedicated_bytes.map(|x| format!("{:.2} GiB",gib(x))).unwrap_or_else(|| "Unknown".into()) }, g.free_bytes.map(|x| format!("{:.2} GiB",gib(x))).unwrap_or_else(|| "Unknown".into()))); });
        }
        for note in &h.notes { ui.label(RichText::new(note).weak()); }
    }
    fn advisor_page(&mut self, ui: &mut egui::Ui) {
        ui.heading("Model memory advisor"); ui.label("Estimate memory fit by model size, quantization and context length.");
        ui.horizontal_wrapped(|ui| { ui.label("Quantization"); for q in Quant::ALL { ui.selectable_value(&mut self.quant,q,q.label()); } });
        ui.add(egui::Slider::new(&mut self.context, 128..=131072).logarithmic(true).text("Context tokens"));
        ui.horizontal(|ui| { for c in [2048,4096,8192,16384,32768] { if ui.button(c.to_string()).clicked() { self.context=c; } } });
        ui.separator();
        ui.label("Candidates are memory estimates, not guaranteed runtime compatibility. VRAM is not pooled; AMD shared regions are excluded from ranking. KV cache varies by architecture.");
        let Some(h) = &self.hardware else { ui.label("Scan hardware first."); return; };
        let rows = advisor::recommendations(h,self.quant,self.context);
        let mut previous = String::new();
        for row in rows {
            if previous != row.target { ui.add_space(8.0); ui.strong(format!("{} · {:.2} GiB budget", row.target,row.budget_gib)); previous=row.target.clone(); }
            ui.horizontal(|ui| {
                ui.add_sized([50.0,22.0],egui::Label::new(format!("{}B",row.billions)));
                let fraction = if row.budget_gib > 0.0 { (row.total_gib/row.budget_gib).clamp(0.0,1.0) as f32 } else { 1.0 };
                let color = if row.fits { Color32::from_rgb(44,150,110) } else { Color32::from_rgb(190,87,67) };
                ui.add(egui::ProgressBar::new(fraction).desired_width(150.0).fill(color).text(format!("{:.2} GiB",row.total_gib)));
                ui.label(if row.fits { "Candidate" } else { "Over budget" }).on_hover_text(format!("Weights {:.2}, KV {:.2}, runtime {:.2} GiB",row.weights_gib,row.kv_gib,row.runtime_gib));
            });
        }
    }
    fn benchmark_page(&mut self, ui: &mut egui::Ui) {
        ui.heading("Local inference benchmark"); ui.label("Connect to a running local server. No model is downloaded automatically.");
        let enabled = self.busy.is_none();
        ui.add_enabled_ui(enabled, |ui| {
            let old = self.engine;
            ui.horizontal(|ui| { ui.label("Backend"); egui::ComboBox::from_id_salt("engine").selected_text(self.engine.label()).show_ui(ui, |ui| { for e in Backend::ALL { ui.selectable_value(&mut self.engine,e,e.label()); } }); });
            if old != self.engine { self.port=self.engine.port(); self.models.clear(); self.model.clear(); }
            ui.horizontal(|ui| { ui.label("127.0.0.1 port"); if ui.add(egui::DragValue::new(&mut self.port).range(1..=65535)).changed() { self.models.clear(); self.model.clear(); } if ui.button("Refresh models").clicked() { self.fetch_models(); } });
            ui.horizontal(|ui| { ui.label("Model ID"); ui.text_edit_singleline(&mut self.model); });
            if !self.models.is_empty() { egui::ComboBox::from_id_salt("model_list").selected_text("Choose discovered model").show_ui(ui,|ui| { for model in &self.models { ui.selectable_value(&mut self.model,model.clone(),model); } }); }
            ui.add(egui::Slider::new(&mut self.tokens, 1..=4096).logarithmic(true).text("Max output tokens"));
            ui.add(egui::Slider::new(&mut self.runs, 1..=20).text("Runs"));
            if ui.button("Start benchmark").clicked() { self.begin_benchmark(); }
        });
        if let Some(cancel) = &self.cancel {
            ui.add(egui::ProgressBar::new(self.active_runs.len() as f32 / self.runs as f32).text(format!("{}/{} runs",self.active_runs.len(),self.runs)));
            if ui.button("Cancel after current run").clicked() { cancel.store(true,Ordering::Relaxed); }
            if cancel.load(Ordering::Relaxed) { ui.label("Cancellation requested. Current HTTP request may take up to 300 seconds."); }
        }
        ui.separator(); ui.label("Decode = server generation-only rate (when reported). End-to-end = generated tokens / full request time. They are not interchangeable.");
        Self::run_table(ui,&self.active_runs);
        if let Some(last)=self.history.last() { ui.label(format!("Last completed session: {} | decode avg {} tok/s | end-to-end avg {} tok/s",last.model,metric(last.mean_decode()),metric(last.mean_wall()))); }
    }
    fn run_table(ui: &mut egui::Ui, runs: &[Run]) {
        if runs.is_empty() { ui.label("No benchmark results yet."); return; }
        egui::Grid::new("run_table").striped(true).show(ui,|ui| {
            for h in ["Run","Tokens","Decode tok/s","Total tok/s","Wall (s)","Load (s)"] { ui.strong(h); } ui.end_row();
            for r in runs { ui.label(r.index.to_string()); ui.label(r.generated_tokens.map(|n| n.to_string()).unwrap_or_else(|| "—".into())); ui.label(metric(r.decode_tps)); ui.label(metric(r.end_to_end_tps)); ui.label(format!("{:.2}",r.wall_seconds)); ui.label(metric(r.load_seconds)); ui.end_row(); }
        });
    }
    fn reports_page(&mut self,ui:&mut egui::Ui) {
        ui.heading("Reports & session history"); ui.label("Review results and export a community JSON report manually. Nothing is sent to the internet.");
        for (i,b) in self.history.iter().enumerate().rev() { ui.collapsing(format!("#{} · {} · {} · {} runs",i+1,b.backend.label(),b.model,b.runs.len()),|ui| { ui.label(format!("Decode avg {} tok/s | End-to-end avg {} tok/s | Cancelled: {}",metric(b.mean_decode()),metric(b.mean_wall()),b.cancelled)); ui.push_id(i,|ui|Self::run_table(ui,&b.runs)); }); }
        if self.history.is_empty() { ui.label("No saved sessions in this launch."); }
        ui.separator();
        ui.label("Export includes hardware models, OS, RAM and benchmark model IDs/metrics. Review before sharing; model IDs may reveal custom names. No serial numbers, hostnames, prompts, or generated text are deliberately collected.");
        if ui.button("Generate JSON preview").clicked() { if let Some(h)=&self.hardware { match report::community_json(h,&self.history) { Ok(s)=>self.preview=s, Err(e)=>{self.status=e.to_string();self.error=true;} } } }
        if !self.preview.is_empty() {
            egui::ScrollArea::vertical().max_height(210.0).id_salt("preview").show(ui,|ui| { ui.add(egui::TextEdit::multiline(&mut self.preview).desired_width(f32::INFINITY).font(egui::TextStyle::Monospace).interactive(false)); });
            ui.horizontal(|ui| { ui.label("Save path"); ui.text_edit_singleline(&mut self.output_path); });
            if ui.button("Save preview to new file").clicked() { match report::save_new(Path::new(&self.output_path),&self.preview) { Ok(())=>{self.status=format!("Saved {}",self.output_path);self.error=false;},Err(e)=>{self.status=format!("Cannot save: {e}");self.error=true;} } }
        }
        if ui.add_enabled(self.busy.is_none(),egui::Button::new("Clear session history")).clicked() { self.history.clear();self.active_runs.clear();self.preview.clear(); }
    }
    fn about_page(&mut self,ui:&mut egui::Ui,ctx:&egui::Context) {
        ui.heading("LocalAI Doctor 1.0"); ui.label("Open source · Rust · MIT license"); ui.separator();
        if ui.checkbox(&mut self.dark,"Dark theme").changed() { ctx.set_visuals(if self.dark { egui::Visuals::dark() } else { egui::Visuals::light() }); }
        ui.label("This application inspects hardware, estimates model memory, and benchmarks local inference servers. It does not install AI runtimes or verify GPU driver compatibility by itself.");
        ui.label("Backends must be started separately and listen on IPv4 loopback. Authentication is not supported in this release."); ui.label("Hardware scan and inference run on worker threads. Cancellation takes effect between benchmark requests.");
        ui.hyperlink_to("Ollama documentation","https://docs.ollama.com/"); ui.hyperlink_to("LM Studio documentation","https://lmstudio.ai/docs"); ui.hyperlink_to("llama.cpp","https://github.com/ggml-org/llama.cpp");
    }
}
impl eframe::App for Doctor {
    fn update(&mut self,ctx:&egui::Context,_frame:&mut eframe::Frame) {
        self.poll();
        if self.busy.is_some() { ctx.request_repaint_after(Duration::from_millis(100)); }
        egui::TopBottomPanel::top("header").show(ctx,|ui| { ui.horizontal(|ui| { ui.heading("LocalAI Doctor"); ui.label(RichText::new("v1.0.0  /  Local-first").weak()); }); });
        egui::SidePanel::left("nav").resizable(false).default_width(160.0).show(ctx,|ui| { ui.add_space(10.0); for (page,name) in [(Page::Hardware,"Hardware"),(Page::Advisor,"Model advisor"),(Page::Benchmark,"Benchmark"),(Page::Reports,"Reports"),(Page::About,"Settings / About")] { ui.selectable_value(&mut self.page,page,name); } });
        egui::TopBottomPanel::bottom("status").show(ctx,|ui| { ui.horizontal_wrapped(|ui| { if self.busy.is_some() { ui.spinner(); } ui.label(if self.error { RichText::new(&self.status).color(Color32::from_rgb(220,100,80)) } else { RichText::new(&self.status) }); }); });
        egui::CentralPanel::default().show(ctx,|ui| { egui::ScrollArea::vertical().show(ui,|ui| match self.page { Page::Hardware=>self.hardware_page(ui),Page::Advisor=>self.advisor_page(ui),Page::Benchmark=>self.benchmark_page(ui),Page::Reports=>self.reports_page(ui),Page::About=>self.about_page(ui,ctx) }); });
    }
}

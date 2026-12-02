use clap::{Parser, Subcommand, ValueEnum};
use localai_doctor::{advisor::{self, Quant}, backend::{self, Backend, Connection}, hardware, report, AppResult, gib};
use std::{path::PathBuf, sync::atomic::AtomicBool};
#[derive(Clone, Copy, ValueEnum)]
enum Engine { Ollama, Lmstudio, Llamacpp }
impl From<Engine> for Backend { fn from(e: Engine) -> Self { match e { Engine::Ollama => Self::Ollama, Engine::Lmstudio => Self::LmStudio, Engine::Llamacpp => Self::LlamaCpp } } }
#[derive(Clone, Copy, ValueEnum)]
enum Precision { Q4, Q5, Q8, F16 }
impl From<Precision> for Quant { fn from(p: Precision) -> Self { match p { Precision::Q4 => Self::Q4, Precision::Q5 => Self::Q5, Precision::Q8 => Self::Q8, Precision::F16 => Self::F16 } } }
#[derive(Parser)]
#[command(version, about)]
struct Cli { #[command(subcommand)] command: Command }
#[derive(Subcommand)]
enum Command {
    Scan { #[arg(long)] json: bool },
    Recommend { #[arg(long, default_value_t=4096, value_parser=clap::value_parser!(u32).range(128..=131072))] context: u32, #[arg(long,value_enum,default_value="q4")] quant: Precision, #[arg(long)] json: bool },
    Models { #[arg(long,value_enum,default_value="ollama")] backend: Engine, #[arg(long)] port: Option<u16> },
    Benchmark { model: String, #[arg(long,value_enum,default_value="ollama")] backend: Engine, #[arg(long)] port: Option<u16>, #[arg(long,default_value_t=128)] tokens: u32, #[arg(long,default_value_t=3)] runs: u32, #[arg(long)] export: Option<PathBuf> },
}
fn conn(engine: Engine, port: Option<u16>) -> Connection { let backend: Backend = engine.into(); Connection { backend, port: port.unwrap_or_else(|| backend.port()) } }
fn run() -> AppResult<()> {
    match Cli::parse().command {
        Command::Scan { json } => { let h=hardware::scan(); if json { println!("{}", serde_json::to_string_pretty(&h)?); } else { println!("{} / {}\nCPU: {} ({} logical cores)\nRAM: {:.2} GiB total / {:.2} GiB available",h.os,h.arch,h.cpu,h.logical_cores,gib(h.ram_bytes),gib(h.available_bytes)); for g in &h.gpus { println!("GPU: {} | VRAM: {} | {}",g.name,g.dedicated_bytes.map(|n| format!("{:.2} GiB",gib(n))).unwrap_or_else(|| if g.unified { "shared".into() } else { "unknown".into() }),g.source); } for note in &h.notes { println!("Note: {note}"); } } }
        Command::Recommend { context, quant, json } => { let rows=advisor::recommendations(&hardware::scan(),quant.into(),context); if json { println!("{}",serde_json::to_string_pretty(&rows)?); } else { println!("Approximate memory fit, not backend compatibility."); for r in rows { println!("{}B | {:>6.2}/{:.2} GiB | {} | {}",r.billions,r.total_gib,r.budget_gib,r.target,if r.fits { "candidate" } else { "over budget" }); } } }
        Command::Models { backend, port } => { println!("{}",serde_json::to_string_pretty(&conn(backend,port).models()?)?); }
        Command::Benchmark { model,backend:engine,port,tokens,runs,export } => { let result=backend::benchmark(&conn(engine,port),&model,tokens,runs,&AtomicBool::new(false),|r| eprintln!("Completed run {}",r.index))?; println!("{}",serde_json::to_string_pretty(&result)?); if let Some(path)=export { report::save_new(&path,&report::community_json(&hardware::scan(),&[result])?)?; } }
    }
    Ok(())
}
fn main() { if let Err(e)=run() { eprintln!("Error: {e}"); std::process::exit(1); } }

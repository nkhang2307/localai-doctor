use crate::AppResult;
use reqwest::blocking::Client;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{sync::atomic::{AtomicBool, Ordering}, time::{Duration, Instant}};

pub const PROMPT: &str = "Explain binary search with a worked example, pseudocode, complexity, edge cases, and five additional test cases. Be detailed and continue until all examples are complete.";
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Backend { Ollama, LmStudio, LlamaCpp }
impl Backend {
    pub const ALL: [Self; 3] = [Self::Ollama, Self::LmStudio, Self::LlamaCpp];
    pub fn label(self) -> &'static str { match self { Self::Ollama => "Ollama", Self::LmStudio => "LM Studio", Self::LlamaCpp => "llama.cpp" } }
    pub fn port(self) -> u16 { match self { Self::Ollama => 11434, Self::LmStudio => 1234, Self::LlamaCpp => 8080 } }
}
#[derive(Debug, Clone)]
pub struct Connection { pub backend: Backend, pub port: u16 }
impl Connection {
    fn base(&self) -> String { format!("http://127.0.0.1:{}", self.port) }
    fn client(&self, timeout: u64) -> AppResult<Client> {
        if self.port == 0 { return Err("Port must be between 1 and 65535".into()); }
        Ok(Client::builder().no_proxy().redirect(reqwest::redirect::Policy::none()).connect_timeout(Duration::from_secs(5)).timeout(Duration::from_secs(timeout)).build()?)
    }
    pub fn models(&self) -> AppResult<Vec<String>> {
        let (path, key, name) = if self.backend == Backend::Ollama { ("/api/tags", "models", "name") } else { ("/v1/models", "data", "id") };
        let value: Value = self.client(15)?.get(format!("{}{path}", self.base())).send()?.error_for_status()?.json()?;
        let rows = value[key].as_array().ok_or("Unexpected model list response")?;
        let mut result: Vec<String> = rows.iter().filter_map(|r| r[name].as_str().map(str::to_owned)).collect();
        result.sort(); result.dedup(); Ok(result)
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Run { pub index: u32, pub wall_seconds: f64, pub generated_tokens: Option<u64>, pub decode_tps: Option<f64>, pub end_to_end_tps: Option<f64>, pub load_seconds: Option<f64> }
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Benchmark { pub backend: Backend, pub model: String, pub requested_tokens: u32, pub requested_runs: u32, pub cancelled: bool, pub runs: Vec<Run> }
impl Benchmark {
    pub fn mean_decode(&self) -> Option<f64> { mean(self.runs.iter().filter_map(|r| r.decode_tps)) }
    pub fn mean_wall(&self) -> Option<f64> { mean(self.runs.iter().filter_map(|r| r.end_to_end_tps)) }
}
fn mean(xs: impl Iterator<Item=f64>) -> Option<f64> { let (sum, n) = xs.fold((0.0, 0u32), |(s,n),v| (s+v,n+1)); (n > 0).then(|| sum/n as f64) }
fn rate(count: Option<u64>, seconds: f64) -> Option<f64> { count.filter(|_| seconds.is_finite() && seconds > 0.0).map(|n| n as f64 / seconds) }
fn extract(backend: Backend, value: &Value, wall: f64, index: u32) -> Run {
    let (count, decode, load) = if backend == Backend::Ollama {
        let count = value["eval_count"].as_u64();
        (count, rate(count, value["eval_duration"].as_f64().unwrap_or(0.0) / 1e9), value["load_duration"].as_f64().map(|x| x/1e9))
    } else {
        let count = value["usage"]["completion_tokens"].as_u64().or_else(|| value["timings"]["predicted_n"].as_u64());
        let decode = value["timings"]["predicted_per_second"].as_f64().filter(|n| n.is_finite() && *n > 0.0);
        (count, decode, None)
    };
    Run { index, wall_seconds: wall, generated_tokens: count, decode_tps: decode, end_to_end_tps: rate(count, wall), load_seconds: load }
}
pub fn benchmark(conn: &Connection, model: &str, tokens: u32, runs: u32, cancel: &AtomicBool, mut progress: impl FnMut(Run)) -> AppResult<Benchmark> {
    if model.trim().is_empty() || model.len() > 256 { return Err("Select a model (1–256 bytes)".into()); }
    if !(1..=4096).contains(&tokens) || !(1..=20).contains(&runs) { return Err("Tokens must be 1–4096; runs 1–20".into()); }
    let client = conn.client(300)?;
    let mut result = Benchmark { backend: conn.backend, model: model.to_owned(), requested_tokens: tokens, requested_runs: runs, cancelled: false, runs: Vec::new() };
    for index in 1..=runs {
        if cancel.load(Ordering::Relaxed) { break; }
        let (path, body) = if conn.backend == Backend::Ollama {
            ("/api/generate", json!({"model":model,"prompt":PROMPT,"stream":false,"options":{"num_predict":tokens,"temperature":0,"seed":42}}))
        } else {
            ("/v1/chat/completions", json!({"model":model,"messages":[{"role":"user","content":PROMPT}],"stream":false,"max_tokens":tokens,"temperature":0,"seed":42}))
        };
        let start = Instant::now();
        let response: Value = client.post(format!("{}{path}", conn.base())).json(&body).send()?.error_for_status()?.json()?;
        if let Some(err) = response.get("error") { return Err(format!("Backend returned an error: {err}").into()); }
        let run = extract(conn.backend, &response, start.elapsed().as_secs_f64(), index);
        progress(run.clone()); result.runs.push(run);
    }
    result.cancelled = result.runs.len() < runs as usize;
    Ok(result)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn ollama_metrics() { let r=extract(Backend::Ollama,&json!({"eval_count":100,"eval_duration":2_000_000_000u64}),4.0,1); assert_eq!(r.decode_tps,Some(50.0)); assert_eq!(r.end_to_end_tps,Some(25.0)); }
    #[test] fn openai_metrics_distinct() { let r=extract(Backend::LmStudio,&json!({"usage":{"completion_tokens":40}}),2.0,1); assert_eq!(r.decode_tps,None); assert_eq!(r.end_to_end_tps,Some(20.0)); }
    #[test] fn missing_metrics() { let r=extract(Backend::LlamaCpp,&json!({}),1.0,1); assert_eq!(r.end_to_end_tps,None); }
}

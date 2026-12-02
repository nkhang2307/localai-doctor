use serde::{Deserialize, Serialize};
use crate::{gib, hardware::Hardware, GIB};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Quant { Q4, Q5, Q8, F16 }
impl Quant {
    pub const ALL: [Self; 4] = [Self::Q4, Self::Q5, Self::Q8, Self::F16];
    pub fn label(self) -> &'static str { match self { Self::Q4 => "Q4", Self::Q5 => "Q5", Self::Q8 => "Q8", Self::F16 => "F16" } }
    fn bytes_per_parameter(self) -> f64 { match self { Self::Q4 => 0.65, Self::Q5 => 0.80, Self::Q8 => 1.10, Self::F16 => 2.05 } }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Estimate { pub billions: u32, pub weights_gib: f64, pub kv_gib: f64, pub runtime_gib: f64, pub total_gib: f64, pub target: String, pub budget_gib: f64, pub fits: bool }

// Deliberately rough: KV cache varies dramatically by architecture, precision and batching.
// Assume single sequence and 128 KiB/token for illustration, not a model-specific guarantee.
pub fn estimate(billions: u32, quant: Quant, context: u32) -> (f64, f64, f64) {
    let weights = billions as f64 * 1e9 * quant.bytes_per_parameter() / GIB;
    let kv = context as f64 * 131_072.0 / GIB;
    let runtime = 0.75 + weights * 0.10;
    (weights, kv, runtime)
}
pub fn recommendations(h: &Hardware, quant: Quant, context: u32) -> Vec<Estimate> {
    let mut targets = vec![("CPU / system memory".to_owned(), gib(h.available_bytes) * 0.8)];
    if h.gpus.iter().any(|g| g.unified) { targets[0].0 = "CPU / shared unified memory".into(); }
    // Use known free independent VRAM only. Linux AMD regions may be shared, so label and exclude from ranking.
    for g in &h.gpus {
        if !g.unified && g.source == "nvidia-smi" {
            if let Some(free) = g.free_bytes { targets.push((format!("{} (VRAM only)", g.name), gib(free) * 0.85)); }
        }
    }
    let mut rows = Vec::new();
    for (target, budget) in targets {
        for billions in [1, 3, 7, 8, 14, 32, 70] {
            let (weights, kv, runtime) = estimate(billions, quant, context);
            let total = weights + kv + runtime;
            rows.push(Estimate { billions, weights_gib: weights, kv_gib: kv, runtime_gib: runtime, total_gib: total, target: target.clone(), budget_gib: budget, fits: total <= budget });
        }
    }
    rows
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn estimates_monotonic() { assert!(estimate(7, Quant::Q8, 4096).0 > estimate(7, Quant::Q4, 4096).0); assert!(estimate(7, Quant::Q4, 8192).1 > estimate(7, Quant::Q4, 4096).1); assert!(estimate(14, Quant::Q4, 4096).0 > estimate(7, Quant::Q4, 4096).0); }
}

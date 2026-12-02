use serde::{Deserialize, Serialize};
use std::process::Command;
use sysinfo::System;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Gpu {
    pub name: String,
    pub vendor: String,
    pub dedicated_bytes: Option<u64>,
    pub free_bytes: Option<u64>,
    pub unified: bool,
    pub source: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Hardware {
    pub os: String,
    pub arch: String,
    pub cpu: String,
    pub logical_cores: usize,
    pub ram_bytes: u64,
    pub available_bytes: u64,
    pub gpus: Vec<Gpu>,
    pub notes: Vec<String>,
}

fn output(cmd: &str, args: &[&str]) -> Option<String> {
    let mut command = Command::new(cmd);
    command.args(args);
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x08000000);
    }
    let out = command.output().ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}
fn vendor(name: &str) -> String {
    let s = name.to_lowercase();
    if s.contains("nvidia") || s.contains("geforce") || s.contains("quadro") { "NVIDIA" }
    else if s.contains("amd") || s.contains("radeon") || s.contains("advanced micro") { "AMD" }
    else if s.contains("intel") { "Intel" }
    else if s.contains("apple") { "Apple" }
    else { "Unknown" }.to_owned()
}
fn unknown(name: String, source: &str) -> Gpu {
    Gpu { vendor: vendor(&name), name, dedicated_bytes: None, free_bytes: None, unified: false, source: source.into() }
}
fn mib(s: &str) -> Option<u64> { s.trim().parse::<u64>().ok()?.checked_mul(1_048_576) }
fn parse_nvidia(raw: &str) -> Vec<Gpu> {
    raw.lines().filter_map(|line| {
        let mut fields = line.rsplitn(3, ',');
        let free = mib(fields.next()?);
        let total = mib(fields.next()?);
        let name = fields.next()?.trim();
        if name.is_empty() { return None; }
        Some(Gpu { name: name.into(), vendor: "NVIDIA".into(), dedicated_bytes: total, free_bytes: free, unified: false, source: "nvidia-smi".into() })
    }).collect()
}
fn nvidia() -> Vec<Gpu> {
    output("nvidia-smi", &["--query-gpu=name,memory.total,memory.free", "--format=csv,noheader,nounits"])
        .map(|s| parse_nvidia(&s)).unwrap_or_default()
}
#[cfg(target_os = "macos")]
fn platform() -> Vec<Gpu> {
    let raw = output("system_profiler", &["SPDisplaysDataType", "-json"]).unwrap_or_default();
    let value: serde_json::Value = serde_json::from_str(&raw).unwrap_or_default();
    value["SPDisplaysDataType"].as_array().into_iter().flatten().filter_map(|g| {
        let name = g["sppci_model"].as_str().or_else(|| g["_name"].as_str())?;
        let mut gpu = unknown(name.into(), "system_profiler");
        gpu.unified = cfg!(target_arch = "aarch64") && gpu.vendor == "Apple";
        Some(gpu)
    }).collect()
}
#[cfg(target_os = "windows")]
fn platform() -> Vec<Gpu> {
    // WMI AdapterRAM is limited to 32 bits: intentionally do not report it as VRAM.
    let raw = output("powershell.exe", &["-NoProfile", "-NonInteractive", "-Command", "Get-CimInstance Win32_VideoController | Select-Object -ExpandProperty Name"]).unwrap_or_default();
    raw.lines().map(str::trim).filter(|s| !s.is_empty()).map(|s| unknown(s.into(), "Windows CIM")).collect()
}
#[cfg(target_os = "linux")]
fn platform() -> Vec<Gpu> {
    use std::{fs, path::Path};
    let pci = output("lspci", &["-D", "-nn"]).unwrap_or_default();
    let mut result = Vec::new();
    if let Ok(entries) = fs::read_dir("/sys/class/drm") {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if !name.strip_prefix("card").is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit())) { continue; }
            let device = entry.path().join("device");
            if !device.exists() { continue; }
            let read = |file: &str| fs::read_to_string(device.join(file)).ok().map(|s| s.trim().to_owned());
            let id = fs::canonicalize(&device).ok().and_then(|p| p.file_name().map(|s| s.to_string_lossy().into_owned()));
            let label = id.as_ref().and_then(|id| pci.lines().find(|line| line.starts_with(&format!("{id} ")))).map(str::to_owned);
            let maker = match read("vendor").as_deref() { Some("0x1002") => "AMD", Some("0x10de") => "NVIDIA", Some("0x8086") => "Intel", _ => "Unknown" };
            let label = label.unwrap_or_else(|| format!("{maker} GPU ({})", id.as_deref().unwrap_or(&name)));
            let total = read("mem_info_vram_total").and_then(|x| x.parse::<u64>().ok()).filter(|n| *n > 0);
            let used = read("mem_info_vram_used").and_then(|x| x.parse::<u64>().ok());
            let mut gpu = unknown(label, "Linux DRM/sysfs");
            gpu.vendor = maker.into();
            // AMD APU VRAM counters may represent a reserved shared region, not independent RAM.
            let driver = fs::read_link(device.join("driver")).ok().and_then(|p| p.file_name().map(|v| v.to_string_lossy().into_owned()));
            if driver.as_deref() == Some("amdgpu") && total.is_some() {
                gpu.dedicated_bytes = total;
                gpu.free_bytes = total.zip(used).map(|(t,u)| t.saturating_sub(u));
                gpu.source = "Linux DRM VRAM region (may be shared)".into();
            }
            result.push(gpu);
        }
    }
    if result.is_empty() || !Path::new("/sys/class/drm").exists() {
        result.extend(pci.lines().filter(|s| s.contains("VGA compatible controller") || s.contains("3D controller") || s.contains("Display controller")).map(|s| unknown(s.into(), "lspci")));
    }
    result
}
#[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
fn platform() -> Vec<Gpu> { Vec::new() }

pub fn scan() -> Hardware {
    let mut sys = System::new_all();
    sys.refresh_all();
    let mut gpus = nvidia();
    let has_nvidia = !gpus.is_empty();
    for gpu in platform() {
        // Keep one authoritative NVIDIA inventory when nvidia-smi is available.
        if !(has_nvidia && gpu.vendor == "NVIDIA") { gpus.push(gpu); }
    }
    let mut notes = vec!["GPU detection does not prove that an inference backend is installed or usable.".into(), "Memory values are a snapshot; no cross-GPU memory pooling is assumed.".into()];
    if gpus.is_empty() { notes.push("No GPU identified. CPU recommendations remain available.".into()); }
    Hardware { os: std::env::consts::OS.into(), arch: std::env::consts::ARCH.into(), cpu: sys.cpus().first().map(|c| c.brand().to_string()).unwrap_or_else(|| "Unknown".into()), logical_cores: sys.cpus().len(), ram_bytes: sys.total_memory(), available_bytes: sys.available_memory(), gpus, notes }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn nvidia_csv() { let g = parse_nvidia("NVIDIA RTX, 16384, 8192\nNVIDIA second, N/A, N/A\ninvalid"); assert_eq!(g.len(), 2); assert_eq!(g[0].free_bytes, Some(8 * 1024 * 1024 * 1024)); assert_eq!(g[1].dedicated_bytes, None); }
}

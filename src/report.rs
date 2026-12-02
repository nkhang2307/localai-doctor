use crate::{backend::Benchmark, hardware::Hardware, AppResult};
use serde::Serialize;
use std::{fs::OpenOptions, io::Write, path::Path};
#[derive(Serialize)]
struct CommunityHardware<'a> { os: &'a str, arch: &'a str, cpu: &'a str, logical_cores: usize, ram_bytes: u64, gpus: Vec<CommunityGpu<'a>> }
#[derive(Serialize)]
struct CommunityGpu<'a> { name: &'a str, vendor: &'a str, dedicated_bytes: Option<u64>, unified: bool }
#[derive(Serialize)]
struct Report<'a> { schema_version: u32, app_version: &'static str, hardware: CommunityHardware<'a>, benchmarks: &'a [Benchmark] }
pub fn community_json(h: &Hardware, benchmarks: &[Benchmark]) -> AppResult<String> {
    let hardware = CommunityHardware { os: &h.os, arch: &h.arch, cpu: &h.cpu, logical_cores: h.logical_cores, ram_bytes: h.ram_bytes, gpus: h.gpus.iter().map(|g| CommunityGpu { name: &g.name, vendor: &g.vendor, dedicated_bytes: g.dedicated_bytes, unified: g.unified }).collect() };
    Ok(serde_json::to_string_pretty(&Report { schema_version: 1, app_version: env!("CARGO_PKG_VERSION"), hardware, benchmarks })?)
}
pub fn save_new(path: &Path, contents: &str) -> AppResult<()> {
    let mut file = OpenOptions::new().write(true).create_new(true).open(path)?;
    file.write_all(contents.as_bytes())?; file.write_all(b"\n")?; Ok(())
}

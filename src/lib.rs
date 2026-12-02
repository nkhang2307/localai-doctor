pub mod advisor;
pub mod backend;
pub mod hardware;
pub mod report;

pub type AppResult<T> = Result<T, Box<dyn std::error::Error + Send + Sync>>;
pub const GIB: f64 = 1_073_741_824.0;
pub fn gib(bytes: u64) -> f64 { bytes as f64 / GIB }

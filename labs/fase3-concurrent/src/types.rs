use serde::{Serialize, Deserialize};
use std::time::SystemTime;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessEvent {
    pub pid: u32,
    pub name: String,
    pub memory_kb: u64,
    pub timestamp: SystemTime,
    pub cpu_percent: f32,
}

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct SystemStats {
    pub total_processes: usize,
    pub total_memory_kb: u64,
    pub top_memory_process: Option<String>,
}

/// Eventos internos del sistema
#[derive(Debug, Clone)]
pub enum InternalEvent {
    ProcessDiscovered(ProcessEvent),
    Shutdown,
}

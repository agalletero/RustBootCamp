use serde::{Serialize, Deserialize};
use std::time::SystemTime;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ProcessInfo {
    pub pid: u32,
    pub name: String,
    pub state: ProcessState,
    pub cpu_usage: f32,
    pub memory_kb: u64,
    pub start_time: SystemTime,
    pub cmdline: Option<String>,
    // Nuevo en Módulo 2:
    pub cpu_cycles: Option<u64>,  // Solo si --perf está activo
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum ProcessState {
    Running,
    Sleeping,
    Waiting,
    Zombie { ppid: u32 },
    Stopped(u32),
    Dead,
    Unknown,
}

pub trait SystemRenderable {
    fn to_table(&self) -> String;
    fn to_json(&self) -> Result<String, serde_json::Error>;
}

impl SystemRenderable for Vec<ProcessInfo> {
    fn to_table(&self) -> String {
        let mut out = format!("{:<8} {:<20} {:<10} {:<12} {:<16} {}\n", 
            "PID", "NAME", "STATE", "MEM(KB)", "CPU_CYCLES", "CMD");
        out.push_str(&"-".repeat(100));
        out.push('\n');

        for p in self {
            let state = match &p.state {
                ProcessState::Running => "R".to_string(),
                ProcessState::Sleeping => "S".to_string(),
                ProcessState::Waiting => "D".to_string(),
                ProcessState::Zombie { ppid } => format!("Z({})", ppid),
                ProcessState::Stopped(sig) => format!("T({})", sig),
                ProcessState::Dead => "X".to_string(),
                ProcessState::Unknown => "?".to_string(),
            };

            let cycles_str = match p.cpu_cycles {
                Some(c) => format!("{}", c),
                None => "-".to_string(),
            };

            let cmd = p.cmdline.as_ref()
                .map(|s| if s.len() > 30 { &s[..30] } else { s })
                .unwrap_or("[kernel]");

            out.push_str(&format!("{:<8} {:<20} {:<10} {:<12} {:<16} {}\n",
                p.pid, 
                if p.name.len() > 20 { &p.name[..20] } else { &p.name }, 
                state, 
                p.memory_kb,
                cycles_str,
                cmd
            ));
        }
        out
    }

    fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }
}

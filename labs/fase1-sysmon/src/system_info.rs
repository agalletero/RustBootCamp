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
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum ProcessState {
    Running,
    Sleeping,
    Waiting,  // D state - Uninterruptible sleep
    Zombie { ppid: u32 },
    Stopped(u32), // Signal number
    Dead,     // X state
    Unknown,
}

pub trait SystemRenderable {
    fn to_table(&self) -> String;
    fn to_json(&self) -> Result<String, serde_json::Error>;
}

impl SystemRenderable for Vec<ProcessInfo> {
    fn to_table(&self) -> String {
        let mut out = format!("{:<8} {:<20} {:<10} {:<12} {}\n", 
            "PID", "NAME", "STATE", "MEM(KB)", "CMD");
        out.push_str(&"-".repeat(90));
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

            let cmd = p.cmdline.as_ref()
                .map(|s| if s.len() > 40 { &s[..40] } else { s })
                .unwrap_or("[kernel]");

            out.push_str(&format!("{:<8} {:<20} {:<10} {:<12} {}\n",
                p.pid, 
                if p.name.len() > 20 { &p.name[..20] } else { &p.name }, 
                state, 
                p.memory_kb, 
                cmd
            ));
        }
        out
    }

    fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }
}

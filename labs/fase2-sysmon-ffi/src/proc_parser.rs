use crate::system_info::{ProcessInfo, ProcessState};
use anyhow::{Context, Result};
use std::fs;
use std::time::{SystemTime, Duration};
use libc;

pub fn parse_process(pid: u32) -> Result<ProcessInfo> {
    let stat_path = format!("/proc/{}/stat", pid);
    let stat_content = fs::read_to_string(&stat_path)
        .with_context(|| format!("Cannot read PID {}", pid))?;

    let (name, rest) = parse_stat_name(&stat_content)?;
    let fields: Vec<&str> = rest.split_whitespace().collect();

    if fields.len() < 50 {
        return Err(anyhow::anyhow!("Stat file truncated"));
    }

    let state = match fields[0].chars().next() {
        Some('R') => ProcessState::Running,
        Some('S') => ProcessState::Sleeping,
        Some('D') => ProcessState::Waiting,
        Some('Z') => ProcessState::Zombie { 
            ppid: fields[1].parse().unwrap_or(0) 
        },
        Some('T') => ProcessState::Stopped(fields[37].parse().unwrap_or(0)),
        Some('t') => ProcessState::Stopped(fields[37].parse().unwrap_or(0)),
        Some('X') => ProcessState::Dead,
        _ => ProcessState::Unknown,
    };

    let clock_tick = 100i64; 
    let starttime: i64 = fields[19].parse()?;
    let boot_time = get_boot_time()?;
    let process_start = boot_time + Duration::from_secs((starttime / clock_tick) as u64);

    let rss: u64 = fields[21].parse()?;
    let memory_kb = rss * 4;

    Ok(ProcessInfo {
        pid,
        name,
        state,
        cpu_usage: 0.0,
        memory_kb,
        start_time: process_start,
        cmdline: read_cmdline(pid).ok(),
        cpu_cycles: None, // Se llena luego si se usa --perf
    })
}

fn parse_stat_name(content: &str) -> Result<(String, &str)> {
    let start = content.find('(').ok_or(anyhow::anyhow!("No opening paren"))?;
    let end = content.rfind(") ").ok_or(anyhow::anyhow!("No closing paren"))?;

    let name = content[start+1..end].to_string();
    let rest = &content[end+2..];

    Ok((name, rest))
}

fn read_cmdline(pid: u32) -> Result<String> {
    let path = format!("/proc/{}/cmdline", pid);
    let content = fs::read_to_string(&path)?;
    Ok(content.replace('\0', " ").trim().to_string())
}

fn get_boot_time() -> Result<SystemTime> {
    let uptime_content = fs::read_to_string("/proc/uptime")?;
    let uptime_secs: f64 = uptime_content
        .split_whitespace()
        .next()
        .and_then(|s| s.parse().ok())
        .unwrap_or(0.0);

    let now = SystemTime::now();
    Ok(now - Duration::from_secs(uptime_secs as u64))
}

/// Verifica si tenemos permisos para usar perf_event_open en este PID
pub fn check_perf_permissions(pid: u32) -> bool {
    unsafe {
        // Verificar si somos root o tenemos CAP_PERFMON
        let uid = libc::getuid();
        if uid == 0 {
            return true;
        }
        // Simplificación: en producción, verificar capget(CAP_PERFMON)
        pid == std::process::id() // Solo podemos monitorearnos a nosotros mismos sin root
    }
}

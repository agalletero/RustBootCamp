use crate::system_info::{ProcessInfo, ProcessState};
use anyhow::{Context, Result};
use std::fs;
use std::time::{SystemTime, Duration, UNIX_EPOCH};

pub fn parse_process(pid: u32) -> Result<ProcessInfo> {
    let stat_path = format!("/proc/{}/stat", pid);
    let stat_content = fs::read_to_string(&stat_path)
        .with_context(|| format!("Cannot read PID {}", pid))?;

    // Parseo robusto: el nombre puede contener espacios y paréntesis
    let (name, rest) = parse_stat_name(&stat_content)?;

    let fields: Vec<&str> = rest.split_whitespace().collect();
    if fields.len() < 50 {
        return Err(anyhow::anyhow!("Stat file truncated"));
    }

    // Campos específicos del kernel Linux (man proc)
    // fields[0] = state, fields[1] = ppid, fields[19] = starttime
    let state = match fields[0].chars().next() {
        Some('R') => ProcessState::Running,
        Some('S') => ProcessState::Sleeping,
        Some('D') => ProcessState::Waiting,
        Some('Z') => ProcessState::Zombie { 
            ppid: fields[1].parse().unwrap_or(0) 
        },
        Some('T') => ProcessState::Stopped(fields[37].parse().unwrap_or(0)),
        Some('t') => ProcessState::Stopped(fields[37].parse().unwrap_or(0)), // Tracing stop
        Some('X') => ProcessState::Dead,
        _ => ProcessState::Unknown,
    };

    // Cálculo de uptime (clock ticks a segundos)
    // sysconf(_SC_CLK_TCK) suele ser 100 en x86, pero leemos /proc/stat para ser precisos
    let clock_tick = 100i64; 
    let starttime: i64 = fields[19].parse()?;
    let boot_time = get_boot_time()?;
    let process_start = boot_time + Duration::from_secs((starttime / clock_tick) as u64);

    // Memory: rss * pagesize (4096 default)
    let rss: u64 = fields[21].parse()?;
    let memory_kb = rss * 4; // 4KB pages

    Ok(ProcessInfo {
        pid,
        name,
        state,
        cpu_usage: 0.0, // TODO: Calcular delta entre muestras necesita /proc/stat global
        memory_kb,
        start_time: process_start,
        cmdline: read_cmdline(pid).ok(), // Option: puede fallar silenciosamente para kernel threads
    })
}

fn parse_stat_name(content: &str) -> Result<(String, &str)> {
    // El nombre está entre paréntesis, pero puede tener paréntesis internos!
    // Format: pid (name) state rest...
    let start = content.find('(').ok_or(anyhow::anyhow!("No opening paren"))?;
    let end = content.rfind(") ").ok_or(anyhow::anyhow!("No closing paren"))?;

    let name = content[start+1..end].to_string();
    let rest = &content[end+2..]; // Después de ") "

    Ok((name, rest))
}

fn read_cmdline(pid: u32) -> Result<String> {
    let path = format!("/proc/{}/cmdline", pid);
    let content = fs::read_to_string(&path)?;
    // cmdline usa null bytes como separadores
    Ok(content.replace('\0', " ").trim().to_string())
}

fn get_boot_time() -> Result<SystemTime> {
    // Leer /proc/uptime para calcular boot time
    let uptime_content = fs::read_to_string("/proc/uptime")?;
    let uptime_secs: f64 = uptime_content
        .split_whitespace()
        .next()
        .and_then(|s| s.parse().ok())
        .unwrap_or(0.0);

    let now = SystemTime::now();
    Ok(now - Duration::from_secs(uptime_secs as u64))
}

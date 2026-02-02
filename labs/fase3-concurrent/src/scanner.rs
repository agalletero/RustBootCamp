use rayon::prelude::*;
use std::sync::mpsc::Sender;
use crate::types::{ProcessEvent, InternalEvent};
use std::time::{SystemTime, Duration};
use std::fs;

/// Escanea procesos en paralelo usando Rayon
pub fn scan_processes_parallel(tx: Sender<InternalEvent>, sample_interval_ms: u64) {
    loop {
        let pids: Vec<u32> = (1..=65535).collect();

        // Paralelismo data-intensive: cada PID se procesa en paralelo
        pids.par_iter()
            .filter_map(|&pid| parse_process_fast(pid))
            .for_each(|event| {
                // Enviar al channel (si falla el send, el receptor murió)
                if tx.send(InternalEvent::ProcessDiscovered(event)).is_err() {
                    return; // Canal cerrado, salir
                }
            });

        std::thread::sleep(Duration::from_millis(sample_interval_ms));
    }
}

fn parse_process_fast(pid: u32) -> Option<ProcessEvent> {
    // Versión rápida sin allocaciones innecesarias
    let stat_path = format!("/proc/{}/stat", pid);
    let content = fs::read_to_string(&stat_path).ok()?;

    // Parseo minimalista
    let parts: Vec<&str> = content.split_whitespace().collect();
    if parts.len() < 24 {
        return None;
    }

    let name = parts[1].trim_matches('(').trim_matches(')').to_string();
    let rss: u64 = parts[22].parse().unwrap_or(0);

    Some(ProcessEvent {
        pid,
        name,
        memory_kb: rss * 4,
        timestamp: SystemTime::now(),
        cpu_percent: 0.0, // Simplificado para el ejemplo
    })
}

/// Versión secuencial para comparación (debug)
pub fn scan_processes_seq(sample_interval_ms: u64) -> Vec<ProcessEvent> {
    (1..=1000u32) // Limitado para demo
        .filter_map(|pid| parse_process_fast(pid))
        .collect()
}

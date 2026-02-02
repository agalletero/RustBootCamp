use tokio::fs::OpenOptions;
use tokio::io::AsyncWriteExt;
use tokio::sync::mpsc::Receiver;
use tracing::{info, debug};
use chrono::Local;

use crate::bpf_monitor::KernelEvent;
use crate::rules::RuleEngine;

pub struct EventProcessor {
    rx: Receiver<KernelEvent>,
    output_path: String,
    rules: RuleEngine,
}

impl EventProcessor {
    pub fn new(rx: Receiver<KernelEvent>, output_path: String, rules: RuleEngine) -> Self {
        Self { rx, output_path, rules }
    }

    pub async fn run(mut self) {
        let mut file = match OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.output_path)
            .await
        {
            Ok(f) => f,
            Err(e) => {
                eprintln!("Error abriendo archivo: {}", e);
                return;
            }
        };

        let mut count = 0u64;

        while let Some(event) = self.rx.recv().await {
            if !self.rules.matches(&event) {
                continue;
            }

            let log_entry = format!(
                "[{}] PID={} UID={} PROCESS={} FILE={}\n",
                Local::now().format("%Y-%m-%d %H:%M:%S"),
                event.pid,
                event.uid,
                event.comm,
                event.filename
            );

            if let Err(e) = file.write_all(log_entry.as_bytes()).await {
                eprintln!("Error escribiendo: {}", e);
            }

            count += 1;
            if count % 100 == 0 {
                info!("Eventos procesados: {}", count);
            }
        }
    }
}

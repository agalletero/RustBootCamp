use tokio::fs::{File, OpenOptions};
use tokio::io::AsyncWriteExt;
use tokio::sync::mpsc;
use crate::types::{ProcessEvent, SystemStats};
use std::path::Path;
use serde_json;

pub struct AsyncLogger {
    tx: mpsc::Sender<LogCommand>,
}

enum LogCommand {
    Process(ProcessEvent),
    Stats(SystemStats),
    Flush,
    Shutdown,
}

impl AsyncLogger {
    pub async fn new<P: AsRef<Path>>(path: P) -> tokio::io::Result<Self> {
        let (tx, mut rx) = mpsc::channel(1000);

        // Abrir archivo en modo append asíncrono
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .await?;

        // Spawn task async que maneja la escritura
        tokio::spawn(async move {
            while let Some(cmd) = rx.recv().await {
                match cmd {
                    LogCommand::Process(evt) => {
                        let line = format!("{}\n", serde_json::to_string(&evt).unwrap());
                        if let Err(e) = file.write_all(line.as_bytes()).await {
                            eprintln!("Error escribiendo log: {}", e);
                        }
                    }
                    LogCommand::Stats(stats) => {
                        let line = format!("[STATS] {}\n", serde_json::to_string(&stats).unwrap());
                        let _ = file.write_all(line.as_bytes()).await;
                    }
                    LogCommand::Flush => {
                        let _ = file.flush().await;
                    }
                    LogCommand::Shutdown => break,
                }
            }
            // Cierre automático al terminar el loop (Drop de file)
        });

        Ok(Self { tx })
    }

    pub async fn log_process(&self, event: ProcessEvent) {
        let _ = self.tx.send(LogCommand::Process(event)).await;
    }

    pub async fn log_stats(&self, stats: SystemStats) {
        let _ = self.tx.send(LogCommand::Stats(stats)).await;
    }

    pub async fn shutdown(self) {
        let _ = self.tx.send(LogCommand::Shutdown).await;
    }
}

/// Versión síncrona (wrapper) para usar desde threads no-async
pub fn spawn_logger_thread(rx: std::sync::mpsc::Receiver<ProcessEvent>, path: &str) {
    let path = path.to_string();
    std::thread::spawn(move || {
        use std::io::Write;
        use std::fs::OpenOptions;

        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
            .expect("No se pudo abrir log");

        while let Ok(event) = rx.recv() {
            let line = serde_json::to_string(&event).unwrap();
            writeln!(file, "{}", line).unwrap();
        }
    });
}

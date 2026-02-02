use anyhow::Result;
use clap::Parser;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;
use tracing::{info, warn};

mod types;
mod scanner;
mod aggregator;
mod logger;

use types::{InternalEvent, SystemStats};
use aggregator::SharedState;
use logger::AsyncLogger;

#[derive(Parser)]
#[command(name = "sysmon-concurrent")]
#[command(about = "Monitor concurrente - Módulo 3", long_about = None)]
struct Args {
    #[arg(short, long, default_value = "1", help = "Intervalo de muestreo en segundos")]
    interval: u64,

    #[arg(short, long, help = "Modo paralelo (Rayon) vs secuencial")]
    parallel: bool,

    #[arg(short, long, default_value = "/var/log/sysmon.json", help = "Archivo de log")]
    logfile: String,

    #[arg(long, help = "Usar async I/O para logs (Tokio) vs sincrónico")]
    async_log: bool,
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt::init();
    let args = Args::parse();

    info!("Iniciando sysmon-concurrent...");
    info!("Modo parallel: {}, Async I/O: {}", args.parallel, args.async_log);

    // Estado compartido (Arc<Mutex<>>)
    let state = SharedState::new();

    // Channel para comunicación entre scanner y aggregator
    let (tx, rx) = mpsc::channel::<InternalEvent>();

    // 1. Thread Scanner (Productor)
    let tx_scanner = tx.clone();
    let interval_ms = args.interval * 1000;

    if args.parallel {
        info!("Iniciando scanner paralelo (Rayon)...");
        thread::spawn(move || {
            scanner::scan_processes_parallel(tx_scanner, interval_ms);
        });
    } else {
        info!("Iniciando scanner secuencial...");
        thread::spawn(move || {
            loop {
                let events = scanner::scan_processes_seq(interval_ms);
                for evt in events {
                    if tx_scanner.send(InternalEvent::ProcessDiscovered(evt)).is_err() {
                        break;
                    }
                }
                thread::sleep(Duration::from_millis(interval_ms));
            }
        });
    }

    // 2. Async Logger (Consumidor de I/O)
    let logger = if args.async_log {
        info!("Iniciando logger async (Tokio)...");
        Some(AsyncLogger::new(&args.logfile).await?)
    } else {
        info!("Iniciando logger sincrónico...");
        let (tx_log, rx_log) = mpsc::channel();
        logger::spawn_logger_thread(rx_log, &args.logfile);

        // Bridge: thread que recibe del main channel y envía al log channel
        let state_clone = state.clone();
        thread::spawn(move || {
            while let Ok(InternalEvent::ProcessDiscovered(evt)) = rx.recv() {
                state_clone.update_process(evt.clone());
                let _ = tx_log.send(evt);
            }
        });
        None
    };

    // 3. Task de reportes (cada 10 segundos muestra stats)
    let state_report = state.clone();
    let report_handle = tokio::spawn(async move {
        let mut interval = tokio::time::interval(Duration::from_secs(10));
        loop {
            interval.tick().await;
            let stats = state_report.calculate_stats();
            info!(
                "Stats -> Procesos: {}, Memoria total: {} MB, Top: {:?}",
                stats.total_processes,
                stats.total_memory_kb / 1024,
                stats.top_memory_process
            );
        }
    });

    // 4. Graceful Shutdown (Ctrl+C)
    let shutdown_state = state.clone();
    tokio::select! {
        _ = tokio::signal::ctrl_c() => {
            info!("Señal SIGINT recibida, cerrando...");

            // Imprimir reporte final
            let final_stats = shutdown_state.calculate_stats();
            println!("\n📊 Estado final:");
            println!("{}", serde_json::to_string_pretty(&final_stats)?);

            if let Some(l) = logger {
                l.shutdown().await;
            }
        }
        _ = report_handle => {}
    }

    Ok(())
}

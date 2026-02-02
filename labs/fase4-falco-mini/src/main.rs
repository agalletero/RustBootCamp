use anyhow::{Context, Result};
use clap::Parser;
use std::time::Duration;
use tokio::signal;
use tracing::{info, warn, debug};

// Módulos
mod bpf_monitor;
mod processor;
mod rules;

use bpf_monitor::BpfMonitor;
use processor::EventProcessor;
use rules::RuleEngine;

#[derive(Parser)]
#[command(name = "falco-mini")]
#[command(about = "Monitor de syscalls kernel usando eBPF y Rust", long_about = None)]
struct Args {
    #[arg(short, long, default_value = "/var/log/falco-mini.json", help = "Archivo de salida")]
    output: String,

    #[arg(short, long, help = "Filtrar solo archivos en estas rutas (regex)")]
    filter_path: Option<String>,

    #[arg(long, help = "No colorear output")]
    no_color: bool,
}

#[tokio::main]
async fn main() -> Result<()> {
    // Setup logging
    tracing_subscriber::fmt::init();

    let args = Args::parse();
    info!("Iniciando falco-mini...");
    info!("Requiere privilegios: sudo setcap cap_bpf,cap_perfmon+ep $(which falco-mini)");

    // 1. Inicializar motor de reglas
    let rule_engine = RuleEngine::new(args.filter_path);

    // 2. Inicializar procesador de eventos (async)
    let (tx_events, rx_events) = tokio::sync::mpsc::channel(10000);
    let processor = EventProcessor::new(rx_events, args.output, rule_engine);

    // 3. Spawnear procesador async
    let proc_handle = tokio::spawn(async move {
        processor.run().await;
    });

    // 4. Inicializar monitor BPF (bloqueante, en thread separado)
    // Usamos std::thread porque libbpf_rs::RingBuffer::poll es bloqueante
    let bpf_handle = std::thread::spawn(move || {
        match BpfMonitor::new() {
            Ok(mut monitor) => {
                info!("BPF Monitor iniciado. Capturando syscalls openat...");
                info!("Presiona Ctrl+C para detener");

                if let Err(e) = monitor.poll(tx_events, 100) {
                    warn!("Error en polling BPF: {}", e);
                }
            }
            Err(e) => {
                eprintln!("Error cargando BPF: {}", e);
                eprintln!("Asegúrate de tener CAP_BPF o ejecutar como root temporariamente");
            }
        }
    });

    // 5. Esperar señal de shutdown
    signal::ctrl_c().await?;
    info!("Señal de interrupción recibida. Cerrando...");

    // El Drop del BpfMonitor se encarga de detachear los programas BPF
    // Esperar al thread BPF (que debería salir del loop al cerrarse el channel)
    let _ = bpf_handle.join();

    proc_handle.abort();

    info!("Limpieza completada. Programas BPF descargados del kernel.");
    Ok(())
}

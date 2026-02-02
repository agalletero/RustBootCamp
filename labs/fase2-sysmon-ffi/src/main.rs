use anyhow::Result;
use clap::Parser;

mod proc_parser;
mod system_info;
mod perf_counter;
mod ffi_wrappers;

use system_info::{ProcessInfo, SystemRenderable};
use perf_counter::PerfCounter;

#[derive(Parser)]
#[command(author, version, about = "Sysmon con FFI - Módulo 2", long_about = None)]
struct Args {
    #[arg(short, long, default_value = "table", help = "Output format (table|json)")]
    format: String,

    #[arg(short, long, help = "Filter by process name")]
    filter: Option<String>,

    #[arg(short, long, help = "Show kernel threads too")]
    all: bool,

    #[arg(long, help = "Enable hardware performance counters (requiere root o CAP_PERFMON)")]
    perf: bool,

    #[arg(long, help = "Mostrar hostname actual (usando FFI)")]
    hostname: bool,
}

fn main() -> Result<()> {
    let args = Args::parse();

    // Demostración de FFI simple (gethostname)
    if args.hostname {
        let host = ffi_wrappers::get_hostname()?;
        println!("Hostname actual: {}", host);

        // Ejemplo de variable de entorno
        if let Some(shell) = ffi_wrappers::get_env_var("SHELL") {
            println!("Shell: {}", shell);
        }
        return Ok(());
    }

    let mut processes: Vec<ProcessInfo> = (1..=65535)
        .filter_map(|pid| proc_parser::parse_process(pid).ok())
        .filter(|p| {
            let keep_kernel = args.all || p.cmdline.is_some();
            let matches_name = args.filter.as_ref()
                .map(|f| p.name.to_lowercase().contains(&f.to_lowercase()))
                .unwrap_or(true);
            keep_kernel && matches_name
        })
        .collect();

    // Si se solicitó modo performance
    if args.perf {
        eprintln!("⚡ Modo performance counters activado (requiere privilegios)...");
        eprintln!("Nota: Sin root/CAP_PERFMON solo puedes monitorear tus propios procesos");

        for proc in &mut processes {
            // Solo intentar para procesos existentes y accesibles
            if proc.pid == std::process::id() || unsafe { libc::getuid() } == 0 {
                if let Ok(mut counter) = PerfCounter::for_pid(proc.pid) {
                    std::thread::sleep(std::time::Duration::from_millis(5));
                    if let Ok(cycles) = counter.read() {
                        proc.cpu_cycles = Some(cycles);
                    }
                }
            }
        }
    }

    match args.format.as_str() {
        "json" => println!("{}", processes.to_json()?),
        "table" => print!("{}", processes.to_table()),
        _ => eprintln!("Formato no soportado. Use 'json' o 'table'"),
    }

    Ok(())
}

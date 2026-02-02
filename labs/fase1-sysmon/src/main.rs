use anyhow::Result;
use clap::Parser;
use std::collections::VecDeque;

mod proc_parser;
mod system_info;

use system_info::{ProcessInfo, SystemRenderable};

#[derive(Parser)]
#[command(author, version, about = "Modern process monitoring for Linux sysadmins", long_about = None)]
struct Args {
    #[arg(short, long, default_value = "table", help = "Output format (table|json)")]
    format: String,

    #[arg(short, long, help = "Filter by process name")]
    filter: Option<String>,

    #[arg(short, long, help = "Show kernel threads too")]
    all: bool,
}

fn main() -> Result<()> {
    let args = Args::parse();

    // Recolectar procesos usando iterator lazy (eficiente en memoria)
    let processes: Vec<ProcessInfo> = (1..=65535)
        .filter_map(|pid| proc_parser::parse_process(pid).ok())
        .filter(|p| {
            // Filtrar kernel threads a menos que --all
            let keep_kernel = args.all || p.cmdline.is_some();

            let matches_name = args.filter.as_ref()
                .map(|f| p.name.to_lowercase().contains(&f.to_lowercase()))
                .unwrap_or(true);

            keep_kernel && matches_name
        })
        .collect();

    match args.format.as_str() {
        "json" => println!("{}", processes.to_json()?),
        "table" => print!("{}", processes.to_table()),
        _ => eprintln!("Formato no soportado. Use 'json' o 'table'"),
    }

    Ok(())
}

# Módulo 1: Fundamentos - Construyendo sysmon

## Objetivo
Crear un reemplazo moderno de `ps aux` con salida JSON, usable en pipelines de administración.

## Conceptos cubiertos
1. Structs avanzados (con métodos asociados)
2. Enums con datos (estados de procesos kernel)
3. Pattern matching exhaustivo
4. Traits para serialización

## El struct ProcessInfo

```rust
use serde::{Serialize, Deserialize};
use std::time::{SystemTime, Duration};

#[derive(Debug, Serialize, Deserialize)]
pub struct ProcessInfo {
    pub pid: u32,
    pub name: String,
    pub state: ProcessState,
    pub cpu_usage: f32,
    pub memory_kb: u64,
    pub start_time: SystemTime,
    pub cmdline: Option<String>,  // None si es kernel thread
}

#[derive(Debug, Serialize, Deserialize)]
pub enum ProcessState {
    Running,
    Sleeping,
    Waiting,  // Uninterruptible
    Zombie { ppid: u32 },  // Datos asociados al estado
    Stopped(u32),          // Signal number que lo detuvo
    Unknown,
}
```

## Parseo seguro de /proc

En C, parsear `/proc/[pid]/stat` es propenso a overflows:
```c
// C - Vulnerable a format string problems
fscanf(fp, "%d %s %c %d...", &pid, name, &state, &ppid);
```

En Rust con pattern matching:
```rust
impl ProcessInfo {
    pub fn from_procfs(pid: u32) -> Result<Self, Box<dyn std::error::Error>> {
        let path = format!("/proc/{}/stat", pid);
        let content = std::fs::read_to_string(&path)?;

        // Parseo manual pero seguro (sin undefined behavior)
        let parts: Vec<&str> = content.split_whitespace().collect();

        if parts.len() < 24 {
            return Err("Invalid stat format".into());
        }

        let state_char = parts[2].chars().next().unwrap_or('?');
        let state = match state_char {
            'R' => ProcessState::Running,
            'S' => ProcessState::Sleeping,
            'D' => ProcessState::Waiting,
            'Z' => ProcessState::Zombie { 
                ppid: parts[3].parse()? 
            },
            'T' => ProcessState::Stopped(parts[6].parse()?),
            _ => ProcessState::Unknown,
        };

        Ok(ProcessInfo {
            pid,
            name: parts[1].trim_matches('(').trim_matches(')').to_string(),
            state,
            cpu_usage: 0.0,  // Calculado luego
            memory_kb: parts[22].parse()?,
            start_time: calculate_start_time(parts[21].parse()?)?,
            cmdline: read_cmdline(pid).ok(),  // Option: puede fallar silenciosamente
        })
    }
}
```

## Traits: Interfaces type-safe

Definimos un trait para "renderizable":
```rust
pub trait SystemRenderable {
    fn to_table(&self) -> String;
    fn to_json(&self) -> Result<String, serde_json::Error>;
}

impl SystemRenderable for Vec<ProcessInfo> {
    fn to_table(&self) -> String {
        let mut output = String::from("PID\tNAME\tSTATE\tMEM(KB)\n");
        for proc in self {
            let state_str = match &proc.state {
                ProcessState::Running => "R".to_string(),
                ProcessState::Zombie { ppid } => format!("Z({})", ppid),
                _ => "Other".to_string(),
            };
            output.push_str(&format!("{}\t{}\t{}\t{}\n", 
                proc.pid, proc.name, state_str, proc.memory_kb));
        }
        output
    }

    fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }
}
```

## Gestión de errores sysadmin-style

Usamos `anyhow` para ergonomía (similar a propagar errores en shell scripts pero type-safe):

```rust
use anyhow::{Context, Result};

fn main() -> Result<()> {
    let processes = gather_processes()
        .context("Failed to read process list")?;

    let json = processes.to_json()
        .context("Serialization failed")?;

    println!("{}", json);
    Ok(())
}
```

## Ejercicios prácticos

1. **Agregar filtrado:** Implementar `--user` usando `std::fs::metadata()` en `/proc/[pid]/`
2. **Jerarquía:** Agregar campo `children: Vec<u32>` usando `/proc/[pid]/task/[tid]/children`
3. **Performance:** Usar `rayon` para paralelizar el parseo de 1000+ procesos

## Comparativa de rendimiento

Compilado con `cargo build --release`:
- Binario estático: ~2MB (con musl libc)
- Tiempo de ejecución: Comparable a C (sin overhead de GC como Go)
- Uso de memoria: Constante, sin leaks verificables con `valgrind`

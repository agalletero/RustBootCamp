use std::sync::{Arc, Mutex};
use std::collections::HashMap;
use crate::types::{ProcessEvent, SystemStats};
use std::time::SystemTime;

/// Estado compartido thread-safe para métricas agregadas
#[derive(Debug, Clone)]
pub struct SharedState {
    inner: Arc<Mutex<AggregatorInner>>,
}

#[derive(Debug)]
struct AggregatorInner {
    processes: HashMap<u32, ProcessEvent>,
    stats: SystemStats,
    last_update: SystemTime,
}

impl SharedState {
    pub fn new() -> Self {
        Self {
            inner: Arc::new(Mutex::new(AggregatorInner {
                processes: HashMap::new(),
                stats: SystemStats::default(),
                last_update: SystemTime::now(),
            })),
        }
    }

    /// Agregar o actualizar un proceso (llamado desde múltiples threads)
    pub fn update_process(&self, event: ProcessEvent) {
        let mut guard = self.inner.lock().unwrap();

        // Actualizar top memory process si es necesario
        let current_max = guard.stats.total_memory_kb;
        if event.memory_kb > current_max / std::cmp::max(guard.processes.len(), 1) as u64 {
            guard.stats.top_memory_process = Some(event.name.clone());
        }

        guard.processes.insert(event.pid, event);
        guard.last_update = SystemTime::now();
    }

    /// Calcular estadísticas globales
    pub fn calculate_stats(&self) -> SystemStats {
        let guard = self.inner.lock().unwrap();
        let total_mem: u64 = guard.processes.values().map(|p| p.memory_kb).sum();

        SystemStats {
            total_processes: guard.processes.len(),
            total_memory_kb: total_mem,
            top_memory_process: guard.stats.top_memory_process.clone(),
        }
    }

    /// Obtener snapshot de procesos (para exportación)
    pub fn get_processes(&self) -> Vec<ProcessEvent> {
        let guard = self.inner.lock().unwrap();
        guard.processes.values().cloned().collect()
    }
}

// Implementar Send y Sync es automático porque Arc<Mutex<T>> ya lo son

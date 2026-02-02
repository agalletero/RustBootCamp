# Lab Fase 3: sysmon-concurrent

Arquitectura de monitoreo concurrente y asíncrona. Fundamentos para construir el lector de eventos kernel (Falco-like).

## Arquitectura

```
┌──────────────┐      mpsc::channel      ┌──────────────┐
│   Scanner    │  -------------------->  │ Aggregator   │
│  (Rayon)     │   InternalEvent         │ (Arc<Mutex>) │
└──────────────┘                         └──────────────┘
       │                                         │
       │                                         │
       v                                         v
┌──────────────┐                         ┌──────────────┐
│ syslog/async │                         │   Logger     │
│   (Tokio)    │                         │  (file I/O)  │
└──────────────┘                         └──────────────┘
```

## Componentes

### 1. Scanner (Rayon)
- Usa `rayon::par_iter()` para escanear /proc en paralelo
- Distribuye trabajo automáticamente entre todos los cores disponibles
- Envía eventos vía `std::sync::mpsc::channel`

### 2. Aggregator (Shared State)
- `Arc<Mutex<HashMap>>` para caché de procesos thread-safe
- Cálculo de estadísticas globales (memoria total, top process)
- No hay data races posibles: el compilador garantiza exclusión mutua

### 3. Logger (Async I/O)
- **Modo Async (Tokio):** Task dedicado que escribe a disco sin bloquear threads de procesamiento
- **Modo Sync:** Thread separado con channel dedicado
- Demuestra la diferencia entre concurrencia (threads) y paralelismo (trabajo simultáneo)

## Uso

```bash
# Modo paralelo con async I/O (recomendado)
cargo run --release -- --parallel --async-log --interval 2

# Modo secuencial (para comparación de performance)
cargo run --release -- --interval 2

# Log personalizado
sudo cargo run --release -- --parallel --logfile /var/log/sysmon-events.json
```

## Benchmarks Comparativos

Comparar rendimiento entre modos:

```bash
# 1. Secuencial (un thread)
time cargo run --release -- --interval 1

# 2. Paralelo (todos los cores)
time cargo run --release -- --parallel --interval 1

# En una máquina moderna (8+ cores), el modo paralelo debe ser 
# significativamente más rápido para escanear rangos grandes de PIDs
```

## Conceptos demostrados

### Channels (mpsc)
```rust
let (tx, rx) = mpsc::channel();

// Múltiples productores
tx.clone(); // Cada thread tiene su sender

// Consumidor único
for event in rx { /* procesar */ }
```
**Ventaja:** Type-safe, no puedes enviar un tipo y recibir otro.

### Arc<Mutex<T>> (Shared Mutable State)
```rust
let state = Arc::new(Mutex::new(HashMap::new()));

// Thread 1
state.lock().unwrap().insert(key, value);

// Thread 2
state.lock().unwrap().get(&key);
```
**Garantías:**
- Solo un thread puede tener el lock a la vez
- El lock se libera automáticamente (RAII)
- Los datos solo son accesibles a través del guard

### Async/Await (Tokio)
```rust
#[tokio::main]
async fn main() {
    // Task concurrente (cooperativa, no preemptiva)
    tokio::spawn(async { /* I/O work */ });

    // Select: esperar múltiples fuentes
    tokio::select! {
        _ = signal::ctrl_c() => { /* shutdown */ },
        _ = interval.tick() => { /* report */ },
    }
}
```
**Cuándo usar:** I/O intensivo (red, discos, timers). No usar para CPU intensivo (usar Rayon).

## Ejercicios propuestos

1. **RwLock:** Cambiar el Aggregator para usar `RwLock` en lugar de `Mutex`. Medir contención cuando hay muchos lectores (reportes frecuentes) vs pocos escritores.

2. **Graceful Shutdown:** Implementar manejo de SIGTERM además de SIGINT, asegurando que todos los eventos en el buffer se escriban antes de salir.

3. **Backpressure:** Limitar el channel a N mensajes. Si el logger no puede escribir tan rápido como el scanner produce, el scanner debe bloquearse (backpressure natural).

4. **Batching:** Modificar el logger para acumular eventos en batches de 100ms antes de escribir a disco (reduce syscalls).

5. **crossbeam:** Reemplazar `std::sync::mpsc` por `crossbeam::channel` que permite select! en threads nativos (no async).

## Debugging de Concurrencia

```bash
# Ver threads del proceso
ps -T -p $(pgrep sysmon-concurrent)

# Ver file descriptors (cada thread tiene su stack)
ls -la /proc/$(pgrep sysmon-concurrent)/fd/

# Ver locks del kernel (debugging avanzado)
cat /proc/lock_stat  # Si está habilitado en kernel

# Trace de syscalls mostrando threads
strace -f -e trace=futex,write,openat ./target/release/sysmon-concurrent
```

## Transición al Módulo 4 (eBPF/Falco)

Este patrón de arquitectura es exactamente lo que necesitas para el lector de eventos kernel:

1. **eBPF Loader** (async/thread) -> carga programa kernel
2. **Ring Buffer Reader** (async) -> lee eventos del kernel
3. **Filter Engine** (Rayon parallel iter) -> aplica reglas en paralelo
4. **Output Plugins** (async channels) -> envía a syslog/slack/files concurrentemente

La única diferencia: la fuente de eventos cambia de `/proc` (polling) a `perf_event_open` con eBPF (push events).

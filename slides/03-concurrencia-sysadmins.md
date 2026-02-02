---
marp: true
theme: default
paginate: true
backgroundColor: #0d1117
color: #c9d1d9
style: |
  section {
    font-family: "Fira Code", monospace;
  }
  code {
    background-color: #21262d;
  }
  h1 { color: #58a6ff; }
  h2 { color: #58a6ff; }
  .important { color: #f85149; font-weight: bold; }
---

# Concurrencia en Rust
## Desde pthreads hasta Async/Await

**Módulo 3 - Rust for Systems**

---

## El problema de C: Data Races

```c
int counter = 0;  // Global shared

void* thread_fn(void* arg) {
    for (int i = 0; i < 100000; i++) {
        counter++;  // Data race! No es atómico
    }
    return NULL;
}
// Resultado: indeterminado (undefined behavior)
```

**Rust:** Si compila, **no hay data races**. Garantizado por el ownership system.

---

## Threads en Rust: Seguros por diseño

```rust
use std::thread;

let data = vec![1, 2, 3];

let handle = thread::spawn(move || {  // move = transferir ownership
    println!("Datos en thread: {:?}", data);
    // data se destruye aquí automáticamente
});

// Error si intentas usar 'data' aquí: ya fue movido
handle.join().unwrap();
```

**Sin `move`:** El compilador rechaza si intentas compartir referencias no 'static.

---

## Channels: Pipes con Type Safety

```rust
use std::sync::mpsc::channel;
use std::thread;

let (tx, rx) = channel::<KernelEvent>();

// Múltiples productores
for i in 0..4 {
    let tx_clone = tx.clone();
    thread::spawn(move || {
        tx_clone.send(KernelEvent::new(i)).unwrap();
    });
}

drop(tx);  // Cerrar cuando todos los clones se destruyen

// Consumidor único
for event in rx {  // Iterador bloqueante
    process(event);
}
```

**Ventaja:** No puedes enviar un `int` y recibir un `char*` por error.

---

## Shared State: Arc<Mutex<T>>

```rust
use std::sync::{Arc, Mutex};
use std::thread;

let counter = Arc::new(Mutex::new(0));
let mut handles = vec![];

for _ in 0..10 {
    let counter = Arc::clone(&counter);
    handles.push(thread::spawn(move || {
        let mut num = counter.lock().unwrap();
        *num += 1;
        // Lock se libera automáticamente al salir de scope (RAII)
    }));
}

for h in handles { h.join().unwrap(); }
println!("Resultado: {}", *counter.lock().unwrap());  // 10
```

**Comparativa pthreads:**
- No necesitas `pthread_mutex_destroy` manual
- No puedes olvidar hacer unlock (Drop implícito)
- No puedes acceder a los datos sin lockear primero

---

## RwLock: Lectura Concurrente

**Escenario:** Configuración leída frecuentemente, modificada raramente.

```rust
use std::sync::RwLock;

let config = Arc::new(RwLock::new(Config::default()));

// Lectores concurrentes (no se bloquean entre sí)
let cfg = config.read().unwrap();
apply_rules(&cfg);  // Muchos threads pueden hacer esto

// Escritor exclusivo
let mut cfg = config.write().unwrap();
cfg.update_rules();  // Bloquea a todos lectores y escritores
```

---

## Rayon: Data Parallelism

Para trabajo CPU-intensive (parsear miles de eventos):

```rust
use rayon::prelude::*;

let events: Vec<RawEvent> = read_kernel_buffer();

// Automáticamente usa todos los cores disponibles
let processed: Vec<Alert> = events.par_iter()
    .filter(|e| e.is_suspicious())
    .map(|e| analyze(e))
    .collect();
```

**Magic:** Convierte iteradores secuenciales en paralelos con un cambio de import.

---

## Async/Await: El nuevo epoll

**Problema C:** Callback hell con epoll/select

**Solución Rust:**
```rust
#[tokio::main]
async fn main() {
    // Esperar múltiples fuentes de I/O concurrentemente
    tokio::select! {
        event = kernel_stream.next() => handle_kernel(event),
        cmd = control_socket.recv() => handle_cmd(cmd),
        _ = tokio::time::sleep(Duration::from_secs(5)) => heartbeat(),
    }
}
```

**Runtime:** Tokio maneja epoll/kqueue/IOCP por ti.

---

## Arquitectura Sysadmin: Patrón Actor

```rust
// Sistema de monitoreo tipo Falco

// 1. Productor: Lee del kernel (async)
tokio::spawn(async {
    let mut buffer = ring_buffer().await;
    while let Some(event) = buffer.next().await {
        tx.send(event).await;  // Channel al analizador
    }
});

// 2. Consumidor: Procesamiento (puede ser sync con Rayon)
thread::spawn(move || {
    while let Ok(event) = rx.recv() {
        if is_threat(&event) {
            alert(tx_alert.clone(), event);
        }
    }
});

// 3. Output: Async I/O no bloqueante
tokio::spawn(async {
    while let Some(alert) = rx_alert.recv().await {
        write_to_syslog(alert).await;
    }
});
```

---

## .important[Reglas de Oro]

1. **Async para I/O, Threads para CPU**
2. **Channels > Shared State** (cuando sea posible)
3. **Si necesitas shared state: Arc<Mutex<T>>**
4. **Si es read-heavy: Arc<RwLock<T>>**
5. **Nunca uses unsafe para concurrencia** (a menos que escribas un runtime)

---

# Fin Módulo 3

## Lab: sysmon-concurrent

**Objetivo:** Versión thread-safe que agrega:
- Thread paralelo para escanear procesos (Rayon)
- Channel para enviar eventos a logger async
- RwLock para configuración en caliente

**Próximo:** Módulo 4 - eBPF y el kernel (tu Falco completo)

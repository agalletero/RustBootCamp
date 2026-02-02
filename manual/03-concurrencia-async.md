# Módulo 3: Concurrencia sin Miedo - De pthreads a Rust Moderno

## Objetivo
Diseñar arquitecturas multi-threaded para procesamiento de eventos de sistema (logs, métricas, syscalls) sin data races ni deadlocks. Fundamento para construir el lector de eventos kernel (Módulo 4).

## El problema de los sysadmins con concurrencia

En C/C++:
```c
pthread_mutex_t lock = PTHREAD_MUTEX_INITIALIZER;
// ... 500 líneas de código ...
pthread_mutex_lock(&lock);
// Modificar shared state
pthread_mutex_unlock(&lock);  // ¿Y si hay early return? ¿Y si exception?
```

**En Rust:** El compilador garantiza que si compila, no hay data races. Punto.

## 1. Threads en Rust: Spawn y Join

```rust
use std::thread;
use std::time::Duration;

fn monitor_process(pid: u32) {
    std::thread::spawn(move || {  // move transfiere ownership al thread
        loop {
            // Leer /proc/[pid]/stat
            std::thread::sleep(Duration::from_secs(1));
        }
    });
    // El handle se destruye aquí pero el thread sigue (detach implícito controlado)
}
```

**Diferencia clave con C:**
- No hay pthread_detach explícito descontrolado
- El handle (`JoinHandle`) garantiza que puedes esperar al thread (join) o dejarlo detached *intencionalmente*

## 2. Channels: Pipes Type-Safe (mpsc)

Patrón Productor/Consumidor sin locks explícitos:

```rust
use std::sync::mpsc;
use std::thread;

// mpsc: multiple producer, single consumer (perfecto para logs/kernel events)
let (tx, rx) = mpsc::channel();

// Thread productor: lee eventos del kernel
let tx_prod = tx.clone();
thread::spawn(move || {
    for event in kernel_event_source() {
        tx_prod.send(event).expect("Channel cerrado");
    }
});

// Thread productor 2: métricas de red
thread::spawn(move || {
    loop {
        tx.send(Event::NetworkStats).unwrap();
        thread::sleep(Duration::from_secs(5));
    }
});

// Thread consumidor (main) procesa secuencialmente sin locks
for event in rx {  // Iterador bloqueante
    process_event(event);  // Siempre thread-safe, el channel sincroniza
}
```

**Ventaja sobre pipes C:**
- Type safety: No puedes enviar `struct Event` por un lado y leer `char*` por error
- Backpressure: El channel tiene buffer limitado; `send` bloquea si el consumidor no lee

## 3. Shared State: Arc<Mutex<T>>

Cuando necesitas verdaderamente shared mutable state (caché de procesos, estadísticas agregadas):

```rust
use std::sync::{Arc, Mutex};
use std::collections::HashMap;

// Caché compartida de información de procesos
let cache: Arc<Mutex<HashMap<u32, ProcessInfo>>> = Arc::new(Mutex::new(HashMap::new()));

for pid in pids {
    let cache_clone = Arc::clone(&cache);  // Aumenta reference count (atomico)

    thread::spawn(move || {
        let info = expensive_parse(pid);
        // Lock automático RAII: se libera al salir del scope
        cache_clone.lock().unwrap().insert(pid, info);
    });
}
```

**Reglas del compilador:**
- Solo un thread puede tener el lock del Mutex a la vez (garantizado)
- No puedes olvidar liberar el lock (implementa Drop)
- Los datos solo son accesibles a través del guard del Mutex

## 4. RwLock: Optimización Read-Heavy

Para tu lector de eventos kernel: muchos threads leen configuración, pocos escriben.

```rust
use std::sync::RwLock;

let config = Arc::new(RwLock::new(Config::default()));

// Muchos threads lectores (concurrentes)
let config_r = Arc::clone(&config);
thread::spawn(move || {
    let cfg = config_r.read().unwrap();  // No bloquea a otros lectores
    apply_rules(&cfg.rules);
});

// Un thread escritor (ocasional) bloquea a todos
let config_w = Arc::clone(&config);
thread::spawn(move || {
    let mut cfg = config_w.write().unwrap();  // Exclusivo
    cfg.rules.push(new_rule);
});
```

**Comparativa:**
- `Mutex`: Un lector/escritor a la vez (mejor para contención baja)
- `RwLock`: Múltiples lectores o un escritor (mejor para configuración/leído frecuentemente)

## 5. Scoped Threads (Rayon opcional)

Para trabajo paralelo de data processing (parsear 1000 procesos simultáneamente):

```rust
use rayon::prelude::*;

let processes: Vec<u32> = (1..1000).collect();

// Parallel map: divide trabajo en thread pool óptimo
let infos: Vec<ProcessInfo> = processes.par_iter()
    .filter_map(|&pid| parse_process(pid).ok())
    .collect();
```

**Cuándo usar:** CPU-bound tasks (parseo masivo). No usar para I/O blocking (usar async).

## 6. Async/Await: El reemplazo de epoll/select

Para I/O intensivo (tu lector Falco escuchando múltiples fuentes: kernel events, red, archivos):

### Motivación
En C clásico:
```c
// Complejidad de epoll manual
int epoll_fd = epoll_create1(0);
struct epoll_event ev, events[MAX_EVENTS];
// ... configurar fds ...
n = epoll_wait(epoll_fd, events, MAX_EVENTS, -1);
// ... manejar cada evento con switch/case ...
```

En Rust con Tokio:
```rust
use tokio::fs::File;
use tokio::io::AsyncReadExt;
use tokio::sync::mpsc;

#[tokio::main]
async fn main() -> Result<()> {
    // Múltiples tareas concurrentes en un solo thread (o pool)
    let (tx, mut rx) = mpsc::channel(100);

    // Task: Monitor de archivos
    tokio::spawn(async move {
        let mut file = File::open("/proc/kmsg").await?;
        loop {
            let mut line = String::new();
            file.read_line(&mut line).await?;
            tx.send(line).await?;
        }
    });

    // Task: Procesamiento
    while let Some(line) = rx.recv().await {
        process_kernel_log(line).await;
    }

    Ok(())
}
```

### Select! para Multiplexación

Esperar múltiples fuentes de eventos (timeout incluido):

```rust
use tokio::select;
use tokio::time::{sleep, Duration};

loop {
    select! {
        // Evento del kernel
        event = kernel_receiver.recv() => {
            handle_kernel_event(event?);
        }
        // Evento de red (comando de control)
        cmd = control_socket.recv() => {
            handle_control(cmd?);
        }
        // Timeout de flush
        _ = sleep(Duration::from_secs(5)) => {
            flush_buffer();
        }
    }
}
```

## Arquitectura Recomendada para tu Lector Falco

```
[Kernel Events] --> [Async Task Parser] --> [Channel mpsc] --> [Async Task Filter/Rule Engine] --> [Output Plugins]
                                ^
                                |
                    [Config Watch] (RwLock)
```

**Por qué esta arquitectura:**
1. **Parser**: Async porque espera I/O del kernel (ring buffer)
2. **Channel**: Desacopla velocidad de lectura del kernel vs procesamiento
3. **Rule Engine**: Puede paralelizarse con Rayon si es CPU-intensive
4. **Config**: RwLock para hot-reload de reglas sin detener el sistema

## Ejercicios

1. **Parallel Parser**: Extender sysmon para que use Rayon y parsee 1000 PIDs en paralelo
2. **Channel Logger**: Modificar sysmon para que un thread separado escriba logs a disco mientras otro lee /proc
3. **Async Monitor**: Crear versión async de sysmon usando tokio::fs para leer /proc/
4. **Graceful Shutdown**: Implementar manejo de señales (SIGTERM) usando channels para detener threads limpiamente

## Checklist de Concurrencia en Rust

- [ ] ¿Usaste `move` en closures de threads para transferir ownership?
- [ ] ¿Evitas compartir estado mutable? (Prefiere channels)
- [ ] ¿Si usas Mutex, es el scope lo más pequeño posible?
- [ ] ¿Consideraste contención? (RwLock para lecturas frecuentes)
- [ ] ¿Async solo para I/O, threads solo para CPU work?

## Referencias

- Rust Book: Capítulo 16 (Concurrency)
- Tokio Tutorial (async runtime)
- Rayon Documentation (data parallelism)

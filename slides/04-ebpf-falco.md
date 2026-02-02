---
marp: true
theme: default
paginate: true
backgroundColor: #000000
color: #e6edf3
style: |
  section {
    font-family: "Fira Code", monospace;
  }
  code {
    background-color: #161b22;
    border: 1px solid #30363d;
  }
  h1 { color: #2f81f7; }
  h2 { color: #2f81f7; }
---

# eBPF y Kernel Tracing
## Construyendo herramientas tipo Falco en Rust

**Módulo 4 - Rust Advanced Systems**

---

## ¿Qué es eBPF? (para Sysadmins)

**No es solo networking:** Es un **entorno de ejecución seguro dentro del kernel Linux**.

- **JavaScript para el kernel:** Código bytecode verificado y ejecutado en eventos del kernel
- **Garantías de seguridad:** El verifier rechaza código que pueda colgar el sistema (loops infinitos, acceso arbitrario a memoria)
- **Hook points:** Tracepoints, kprobes, uprobes, sockets, XDP

---

## Arquitectura: Kernel + Userspace

```
┌─────────────────────────────────────┐
│         eBPF Program (C)            │  
│  SEC("tracepoint/syscalls/...")      │
│  int trace_open(...) {              │
│      bpf_ringbuf_submit(...);       │
│  }                                  │
└──────────────┬──────────────────────┘
               │ Ring Buffer (mmap)
               ▼
┌─────────────────────────────────────┐
│         Rust Loader (Userspace)     │
│  - libbpf-rs: Cargar y adjuntar    │
│  - RingBuffer: Poll de eventos     │
│  - Tokio: Async processing         │
└─────────────────────────────────────┘
```

---

## Por qué Rust + eBPF es superior

### Problema C tradicional:
```c
// Loader en C: gestión manual de recursos, casts raw pointers
struct perf_buffer *pb = perf_buffer__new(...);
// ... si hay error antes de aquí -> leak de memoria kernel
perf_buffer__free(pb);
```

### Solución Rust:
```rust
// Skel implementa Drop: limpia automáticamente kprobes al salir
let skel = MinimalSkelBuilder::default().open()?.load()?;
skel.attach()?;  // Si falla aquí, el Drop anterior ya limpió
// Al salir de scope: automáticamente detach y unload
```

---

## El código eBPF (simplificado)

```c
struct event {
    u32 pid;
    char filename[256];
};

// Mapa: ring buffer para comunicación eficiente
struct {
    __uint(type, BPF_MAP_TYPE_RINGBUF);
    __uint(max_entries, 256 * 1024);
} ringbuf SEC(".maps");

// Hook: Cada vez que alguien abre un archivo
SEC("tracepoint/syscalls/sys_enter_openat")
int trace_openat(struct trace_event_raw_sys_enter *ctx) {
    struct event *e = bpf_ringbuf_reserve(&ringbuf, sizeof(*e), 0);
    if (!e) return 0;

    e->pid = bpf_get_current_pid_tgid() >> 32;
    bpf_probe_read_user_str(&e->filename, sizeof(e->filename), 
                           (char *)ctx->args[1]);

    bpf_ringbuf_submit(e, 0);  // Enviar a userspace
    return 0;
}
```

---

## El Loader Rust: Type Safety en el límite

```rust
// Bindgen genera esto desde el C header:
#[repr(C)]
pub struct event {
    pub pid: u32,
    pub filename: [c_char; 256],
}

// Callback del ring buffer: recibimos &[u8] crudo
builder.add(&skel.maps.ringbuf, |data: &[u8]| {
    // Conversión segura: verificamos tamaño antes de cast
    if data.len() >= std::mem::size_of::<event>() {
        let evt = unsafe { 
            *(data.as_ptr() as *const event) 
        };

        // Procesamiento Rust seguro
        tx.send(KernelEvent::from_raw(evt));
    }
    0
})?;
```

**Seguridad:** El `unsafe` está delimitado a la conversión de bytes a struct. El resto es código seguro.

---

## Integración: El Pipeline Completo

```rust
#[tokio::main]
async fn main() -> Result<()> {
    // 1. Cargar eBPF
    let monitor = BpfMonitor::new()?;

    // 2. Channels para desacoplar
    let (tx, rx) = tokio::sync::mpsc::channel(10000);

    // 3. Thread dedicado para polling del kernel
    std::thread::spawn(move || {
        monitor.poll(tx, 100);  // Bloqueante
    });

    // 4. Async processing (non-blocking)
    while let Some(event) = rx.recv().await {
        if is_suspicious(&event).await {
            alert(event).await;
        }
    }
}
```

---

## Capabilities: Seguridad least-privilege

**No necesitas root completo:**

```bash
# Minimal capabilities necesarios:
cap_bpf       # Cargar programas BPF
cap_perfmon   # Abrir tracepoints
cap_net_admin # Si haces networking (XDP)

# Aplicar:
sudo setcap cap_bpf,cap_perfmon+ep ./falco-mini

# Verificar:
./falco-mini  # Corre sin sudo!
```

**Systemd unit:**
```ini
[Service]
AmbientCapabilities=CAP_BPF CAP_PERFMON
NoNewPrivileges=true
RestrictSUIDSGID=true
```

---

## Performance Tuning

**Problema:** Overhead de pasar cada syscall al userspace.

**Soluciones:**
1. **Kernel-side filtering:** Filtrar en BPF antes de enviar
   ```c
   if (uid != 0) return 0;  // Solo root events
   ```

2. **Batching:** Acumular N eventos antes de procesar
   ```rust
   let batch: Vec<_> = rx.recv_many(100).await;
   batch.par_iter().for_each(process);  // Rayon
   ```

3. **Zero-copy:** Usar `mmap` del ring buffer (libbpf-rs ya lo hace)

---

## Debugging BPF

```bash
# Ver programas cargados en el kernel
sudo bpftool prog list

# Verificar si adjuntó correctamente
sudo bpftool perf list

# Dump del bytecode BPF
sudo bpftool prog dump xlated id <ID>

# Trace de logs del programa (printk)
sudo cat /sys/kernel/debug/tracing/trace_pipe
```

---

## Cuándo NO usar eBPF

- **Tracing de corta duración:** Usa strace (más simple)
- **Lógica compleja:** El verifier rechaza loops complejos
- **Alto throughput sin filtros:** Puedes saturar el ring buffer

---

# Fin del Bootcamp

## Objetivo Logrado

Has construido un sistema de detección de intrusiones kernel-level con:
- **Seguridad:** Memory-safe gracias a Rust + Verifier BPF
- **Performance:** Kernel-space filtering, userspace async
- **Mantenibilidad:** Código claro sin macros C complejas

**Producción:** Reemplaza auditd, construye WAFs con XDP, monitorea containers.

---

## Referencias

- `libbpf-rs`: Bindings idiomaticos de Rust para libbpf
- `bpftool`: Swiss army knife para debugging
- "BPF Performance Tools" - Brendan Gregg
- `aya`: Alternativa crate eBPF 100% Rust (sin depender de libbpf C)

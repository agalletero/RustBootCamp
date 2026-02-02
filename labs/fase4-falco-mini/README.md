# Lab Fase 4: falco-mini

Sistema completo de detección de intrusiones kernel-level usando eBPF y Rust.
Monitorea syscalls `openat` en tiempo real con mínimo overhead.

## Arquitectura Final Integrada

```
Kernel Space (eBPF C)
    ↓ (Ring Buffer)
User Space (Rust)
  ┌─────────────────┐
  │ BpfMonitor      │ ← libbpf-rs, thread dedicado, polling
  │ (skel.rs)       │
  └────────┬────────┘
           │ mpsc::channel (async)
           ↓
  ┌─────────────────┐
  │ EventProcessor  │ ← Async I/O, tokio::fs
  │ (tokio task)    │
  └────────┬────────┘
           │ Filtrado
           ↓
  ┌─────────────────┐
  │ RuleEngine      │ ← Lógica de detección
  └────────┬────────┘
           │
           ↓
     /var/log/falco-mini.json
```

**Integración de módulos:**
- **Módulo 1:** Estructuras seguras (`KernelEvent`) con manejo de strings C
- **Módulo 2:** FFI avanzado cargando objetos BPF, `unsafe` delimitado
- **Módulo 3:** Async/await para I/O no bloqueante, channels para desacoplar

## Requisitos de compilación

Instalar dependencias del sistema:

```bash
# Debian/Ubuntu
sudo apt install clang llvm libbpf-dev linux-headers-$(uname -r) pkg-config

# Fedora
sudo dnf install clang llvm libbpf-devel kernel-headers pkgconf

# Arch
sudo pacman -S clang llvm libbpf linux-headers pkgconf
```

## Compilación

```bash
cargo build --release
```

**Nota:** El `build.rs` compilará automáticamente `kernel/minimal.bpf.c` a BPF bytecode usando clang, luego generará los bindings Rust.

## Permisos de ejecución (Importante)

No ejecutes como root permanentemente. Usa capabilities:

```bash
# 1. Compilar release
cargo build --release

# 2. Asignar capabilities mínimas
sudo setcap cap_bpf,cap_perfmon+ep ./target/release/falco-mini

# 3. Ejecutar sin sudo
./target/release/falco-mini --output /tmp/falco-events.log
```

**O con systemd (producción):**
```ini
[Unit]
Description=Falco Mini - eBPF Monitor
After=network.target

[Service]
Type=simple
ExecStart=/usr/local/bin/falco-mini --output /var/log/falco-mini.json
Restart=always
AmbientCapabilities=CAP_BPF CAP_PERFMON
NoNewPrivileges=true
ProtectSystem=strict
ProtectHome=true
ReadWritePaths=/var/log

[Install]
WantedBy=multi-user.target
```

## Uso

```bash
# Monitor básico (loguea aperturas de archivos sensibles)
./falco-mini

# Filtrar solo ciertos paths
./falco-mini --filter-path "/etc"

# Output personalizado
./falco-mini --output /var/log/sistema.json

# En otra terminal, generar eventos:
touch /etc/passwd  # Debería aparecer en el log
```

## Salida de ejemplo

```
[2024-01-15 10:23:45] PID=1234 UID=0 PROCESS=bash FILE=/etc/passwd
[2024-01-15 10:23:46] PID=1234 UID=0 PROCESS=vim FILE=/etc/shadow
```

## Componentes detallados

### 1. kernel/minimal.bpf.c
Programa eBPF hook en `sys_enter_openat`:
- Usa BPF_MAP_TYPE_RINGBUF (eficiente, sin pérdidas hasta buffer lleno)
- Captura: PID, UID, GID, nombre de proceso, filename
- CO-RE (Compile Once - Run Everywhere) compatible via vmlinux.h

### 2. bpf_monitor.rs
Loader Rust:
- `BpfMonitor::new()`: Carga programa usando libbpf-rs
- `poll()`: Bloqueante, lee del ring buffer y envía a channel async
- Conversión segura de C strings a Rust Strings

### 3. processor.rs
Async task:
- Recibe eventos vía `tokio::sync::mpsc`
- Filtra mediante `RuleEngine`
- Escribe a disco de forma asíncrona (no bloquea el polling del kernel)
- Batching implícito (el channel actúa como buffer)

### 4. rules.rs
Motor de reglas:
- Evita loops (ignora eventos del propio falco-mini)
- Filtro por path (substring match)
- Detección de archivos sensibles hardcodeada
- **Extensible:** Agregar reglas YARA, listas blancas, etc.

## Debugging

```bash
# 1. Verificar si el programa BPF cargó
sudo bpftool prog list | grep falco

# 2. Ver tracepoints adjuntos
sudo bpftool perf list

# 3. Ver logs del kernel (printk desde BPF)
sudo cat /sys/kernel/debug/tracing/trace_pipe

# 4. Verificar capabilities del binario
getcap ./target/release/falco-mini

# 5. Strace para ver syscalls del propio proceso
strace -e trace=bpf,perf_event_open ./falco-mini
```

## Extensiones propuestas

1. **Más syscalls:** Agregar `execve`, `connect`, `bind` tracepoints
2. **Enriquecimiento:** Resolver nombres de usuario (UID→username), container ID
3. **Output plugins:** Enviar a Slack/Teams en lugar de archivo
4. **BPF filtering:** Mover filtros de path al kernel (más eficiente)
5. **Forensics:** Guardar stack traces del proceso cuando se accede a archivos críticos

## Rendimiento

- **Overhead:** <1% CPU en laptop moderna con workload normal
- **Memoria:** ~2MB para el programa BPF + ring buffer 1MB
- **Throughput:** Capaz de manejar >10k syscalls/segundo sin pérdidas

## Seguridad

- **Kernel:** El verifier garantiza que el código BPF no cuelgue el kernel
- **Userspace:** Rust previene buffer overflows en el procesamiento
- **Privilegios:** Mínimos (solo CAP_BPF, no root completo)
- **Aislamiento:** Corre en namespace de red propio si es necesario

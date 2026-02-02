# El Kernel Linux y /proc: La Interfaz de Observabilidad

## Introducción: Tu Ventana al Sistema Operativo

Como administrador de sistemas Linux, interactúas constantemente con `/proc`:

```bash
ps aux           # Lee /proc/[pid]/stat
cat /proc/cpuinfo # Lee estructuras del kernel exportadas como texto
top              # Lee /proc/[pid]/stat y /proc/stat en tiempo real
```

Pero **¿qué es realmente `/proc`?** No es un sistema de archivos tradicional en disco. Es una ventana **en tiempo real** hacia las estructuras de datos internas del kernel Linux, montada en memoria RAM.

> **Analogía**: Si el kernel Linux fuera una base de datos, `/proc` sería su API REST, donde los "archivos" son endpoints que devuelven el estado actual del sistema.

---

## 1. Arquitectura: User Space vs Kernel Space

El sistema operativo Linux divide la memoria en dos mundos distintos:

```
┌─────────────────────────────────────────────────────────────────┐
│                         USER SPACE                              │
│  (Aplicaciones: bash, nginx, tu programa Rust)                 │
│                                                                 │
│  ┌──────────────┐      System Calls      ┌──────────────────┐  │
│  │   Proceso    │  ─────────────────────→ │   Kernel Space   │  │
│  │   (PID 42)   │  ←────────────────────  │                  │  │
│  └──────────────┘    (resultado/error)    │  • Scheduling    │  │
│                                           │  • Memory Mgmt   │  │
│  Acceso a /proc:                          │  • Drivers       │  │
│  ┌──────────────┐                         │  • Networking    │  │
│  │  /proc/42/   │ ←────────────────────── │  • File Systems  │  │
│  │  status      │    (VFS layer)          └──────────────────┘  │
│  └──────────────┘                                               │
│                                                                 │
└─────────────────────────────────────────────────────────────────┘
                              │
                              │ Hardware Abstraction Layer
                              ▼
                    ┌──────────────────────┐
                    │   Hardware Físico    │
                    │  (CPU, RAM, Discos)  │
                    └──────────────────────┘
```

### 1.1 El Sistema de Archivos /proc

`/proc` es un **sistema de archivos virtual (VFS)** implementado por el kernel. Cuando lees un archivo:

1. **No hay disco involucrado**: Los datos se generan dinámicamente desde estructuras C del kernel (`task_struct`, `mm_struct`, etc.)
2. **Latencia cero**: Es una lectura directa de memoria RAM
3. **Volatilidad**: Los archivos no ocupan espacio en disco (`du -h /proc` devuelve 0)

```
Estructura de /proc:

/proc
├── 1/                    # Directorio por cada proceso (PID)
│   ├── cmdline          # Argumentos del proceso (C string)
│   ├── exe              # Symlink al binario ejecutable
│   ├── fd/              # File descriptors abiertos
│   │   ├── 0 → /dev/pts/0    # stdin
│   │   ├── 1 → /dev/pts/0    # stdout
│   │   └── 2 → /dev/pts/0    # stderr
│   ├── maps             # Mapa de memoria virtual
│   ├── stat             # Estado: CPU, memoria, estado (R/S/D/Z)
│   ├── status           # Versión legible de stat
│   └── task/            # Threads del proceso
│
├── cpuinfo              # Información de CPU (/cache, flags)
├── meminfo              # Estadísticas de memoria RAM
├── net/                 # Estado de red (sockets, conexiones)
│   ├── tcp             # Conexiones TCP activas
│   └── dev             # Estadísticas por interfaz
├── sys/                 # Parámetros tuneables del kernel
│   └── kernel/
│       └── pid_max     # Límite máximo de PIDs
└── self/                # Symlink al proceso actual
    └── → /proc/$$/
```

---

## 2. Del Código Fuente al Archivo de Texto

Cuando ejecutas `cat /proc/1234/stat`, ¿qué ocurre realmente?

### Flujo de Datos:

```
┌──────────────────────────────────────────────────────────────────┐
│                    KERNEL SPACE (C Code)                          │
│                                                                   │
│  Estructura Interna:                                              │
│  ┌──────────────┐                                                 │
│  │ task_struct  │ ←── Representación de un proceso en kernel      │
│  │ {            │                                                 │
│  │   pid_t pid; │                                                 │
│  │   char comm; │ ←── Nombre del proceso                          │
│  │   long utime;│ ←── Tiempo CPU usuario                          │
│  │   struct     │                                                 │
│  │     mm_struct│ ←── Información de memoria                      │
│  │ }            │                                                 │
│  └──────────────┘                                                 │
│         │                                                         │
│         │ seq_printf(), sprintf()                                 │
│         ▼                                                         │
│  ┌────────────────────────────────────────────────────────────┐  │
│  │  seq_file Interface ("/proc/[pid]/stat" handler)           │  │
│  │                                                            │  │
│  │  static int proc_pid_stat() {                              │  │
│  │    seq_printf(m, "%d %s %c %d...",                         │  │
│  │              task->pid, task->comm,                        │  │
│  │              state, ppid...);                              │  │
│  │  }                                                         │  │
│  └────────────────────────────────────────────────────────────┘  │
│                              │                                    │
└──────────────────────────────┼────────────────────────────────────┘
                               │ copy_to_user()
                               ▼
┌──────────────────────────────────────────────────────────────────┐
│                      USER SPACE                                   │
│                                                                   │
│  ┌──────────────┐               ┌──────────────┐                 │
│  │  read()      │ ←──────────   │   cat        │                 │
│  │  syscall     │               │   (userspace)│                 │
│  └──────────────┘               └──────────────┘                 │
│        │                                                         │
│        ▼                                                         │
│  "1234 (bash) S 1233 ..."  ←── String formateado del kernel      │
│                                                                   │
└──────────────────────────────────────────────────────────────────┘
```

### 2.1 Formato de los Archivos

Los archivos `/proc` usan formatos específicos que **nunca cambian** (contrato de estabilidad del kernel):

**Ejemplo: /proc/[pid]/stat**
```
PID (1) COMM (2) STATE (3) PPID (4) ...
1234 (bash) S 1233 1234 1234 34816 ...

Campos críticos:
- (1)  PID: Process ID
- (2)  COMM: Nombre entre paréntesis (puede tener espacios!)
- (3)  STATE: R (running), S (sleeping), D (disk wait), Z (zombie), T (stopped)
- (14) UTIME: Ticks de CPU en modo usuario
- (15) STIME: Ticks de CPU en modo sistema (kernel)
- (23) VSIZE: Tamaño virtual de memoria en bytes
- (24) RSS: Páginas residentes en memoria física
```

**El problema para programadores:**
En C, parsear esto es propenso a bugs:
```c
// Código C vulnerable (buffer overflow, format string bugs)
int pid;
char name[100];
char state;
sscanf(buffer, "%d %s %c", &pid, name, &state);  // ¡Peligroso!
```

En Rust (como veremos en el curso), es seguro y robusto:
```rust
// Rust: Pattern matching exhaustivo, sin buffer overflows
let parts: Vec<&str> = buffer.split_whitespace().collect();
let pid: u32 = parts[0].parse()?;
let state = match parts[2] {
    "R" => ProcessState::Running,
    "S" => ProcessState::Sleeping,
    _ => ProcessState::Unknown,
};
```

---

## 3. /proc vs Métodos Modernos: La Evolución

Aunque `/proc` es fundamental, tiene limitaciones para herramientas modernas de observabilidad:

| Característica | /proc (POLLING) | eBPF (EVENT-DRIVEN) |
|----------------|----------------|---------------------|
| **Latencia** | Alta (consulta periódica) | Baja (evento inmediato) |
| **Overhead** | Alto en muchos procesos | Bajo (kernel-side filtering) |
| **Datos** | Estado estático | Contexto completo (stack traces, args) |
| **Seguridad** | Acceso a /proc explícito | Verifier BPF asegura seguridad |
| **Granularidad** | Snapshot | Stream continuo |

### Arquitectura Comparativa:

```
ANTIGUO ENFOQUE (Polling /proc):
┌──────────────┐     cada 1s      ┌──────────────┐
│   Tu App     │ ──────────────→  │  /proc/[pid] │
│   (Rust)     │  leer 1000 dirs  │ stat/status  │
└──────────────┘                  └──────────────┘
        │                                │
        │ overhead: O(n) procesos        │ kernel genera texto
        ▼                                ▼
   CPU usage alto                    Latencia 1s


NUEVO ENFOQUE (eBPF + Ring Buffer):
┌──────────────────────────────────────────────────────┐
│ KERNEL SPACE                                          │
│  ┌──────────────┐    evento syscall    ┌──────────┐ │
│  │ eBPF Program │ ───────────────────→ │  Ring    │ │
│  │  (seguro)    │   openat/execve      │  Buffer  │ │
│  └──────────────┘                      └──────────┘ │
└──────────────────────────────────────────────────────┘
                              │ mmap (zero-copy)
                              ▼
┌──────────────────────────────────────────────────────┐
│ USER SPACE (Rust)                                     │
│  ┌──────────────┐  async channel   ┌──────────────┐  │
│  │  Tokio Async │ ───────────────→ │  Procesador  │  │
│  │  Receiver    │   sin polling    │  (Zero-copy) │  │
│  └──────────────┘                  └──────────────┘  │
└──────────────────────────────────────────────────────┘
        Latencia: ~microsegundos
        Overhead: constante (independiente de #procesos)
```

---

## 4. Objetivo de este Curso: De la Observación a la Seguridad

Este bootcamp te llevará desde la **lectura pasiva** de `/proc` hasta la **instrumentación activa** del kernel:

### Fase 1: Dominar /proc (Fundamentos Rust)
- Construir reemplazos seguros de `ps`, `top`
- Parsear formatos C complejos sin vulnerabilidades
- Entender Rust Ownership aplicado a recursos del sistema

### Fase 2: Integración Sistema (FFI)
- Llamar syscalls directamente cuando `/proc` no alcanza
- Leer performance counters (CPU cycles, cache misses)
- Wrapper seguros de recursos kernel (mmap, file descriptors)

### Fase 3: Arquitectura Concurrente
- Procesar miles de eventos /proc en paralelo (Rayon)
- Async I/O para monitoreo continuo sin bloquear (Tokio)
- Channels para comunicación inter-thread segura

### Fase 4: eBPF y Kernel Tracing
- **Reemplazar polling por eventos**: Detector de intrusiones tipo Falco
- Hook en syscalls críticas (`openat`, `execve`, `connect`)
- Filtros kernel-side: descartar ruido antes de llegar a userspace

```
Progresión del Curso:

Nivel 1: User Space       Nivel 2: Kernel Integration    Nivel 3: Kernel Programming
(Rust Safe)               (FFI + Syscalls)               (eBPF)
    │                            │                              │
    │  /proc/[pid]/stat          │  perf_event_open()           │  SEC("kprobe/...")
    │       ↓                    │       ↓                      │       ↓
    │  Proceso Rust              │  Contadores HW               │  Eventos Kernel
    │  (Seguro)                  │  (Precisión)                 │  (Tiempo real)
    └────────────────────────────┴──────────────────────────────┴──────────────────────
                                 │
                                 ▼
                    ┌────────────────────────┐
                    │   TOOL PROFESIONAL     │
                    │   (Memory Safe +       │
                    │    Zero Copy +         │
                    │    Concurrente)        │
                    └────────────────────────┘
```

---

## 5. Conceptos Clave del Kernel que Dominarás

### 5.1 Process Scheduler y Estados

```
        ┌──────────┐
    ┌───┤ RUNNING  │◄────────────────────────────┐
    │   │ (en CPU) │                             │
    │   └────┬─────┘                             │
    │        │                                   │
    │        │ schedule()                        │
    │        ▼                                   │
    │   ┌──────────┐      I/O o sleep()   ┌─────┴──────┐
    │   │ RUNNABLE │  ─────────────────→ │ SLEEPING   │
    │   │ (cola)   │                      │ (esperando)│
    │   └────┬─────┘                      └─────┬──────┘
    │        │                                  │
    │        │ wakeup()                         │ I/O completa
    │        └──────────────────────────────────┘
    │
    │   kill -STOP
    │      ▼
    │   ┌──────────┐     kill -CONT      ┌──────────┐
    └──►│ STOPPED  │ ─────────────────→  │ RUNNABLE │
        │ (pausado)│                     │          │
        └──────────┘                     └──────────┘

        exit()
           ▼
        ┌──────────┐
        │ ZOMBIE   │ ← Padre debe hacer wait()
        │ (muerto, │   para liberar PID
        │  esperando)
        └──────────┘
```

- **R (Running/Runnable)**: Tiene trabajo, espera o usa CPU
- **S (Sleeping Interruptible)**: Espera I/O, puede interrumpirse
- **D (Uninterruptible Sleep)**: Espera disco (no puede matarse)
- **Z (Zombie)**: Proceso terminado, padre no leyó exit status

En tu código Rust:
```rust
enum ProcessState {
    Running,          // R
    Sleeping,         // S  
    Waiting,          // D (Disk/IO wait)
    Zombie { ppid: u32 }, // Z + parent PID
    Stopped(u32),     // T + signal number
}
```

### 5.2 Memory Layout de un Proceso

```
Espacio de Direcciones Virtuales (32/64-bit)

Alto ────────────────────────────────────────
     │ Stack (crece hacia abajo)            │
     │ - Variables locales                  │
     │ - Argumentos funciones               │
     │                                      │
     │ ──────── (hueco protegido) ───────── │
     │                                      │
     │ Heap (crece hacia arriba)            │
     │ - malloc/new en C/C++                │
     │ - Box::new() en Rust                 │
     │                                      │
     │ ──────── Segmentos de Datos ─────────│
     │ BSS (vars no inicializadas)          │
     │ Data (vars inicializadas)            │
     │                                      │
     │ ─────── Código (Text) ───────────────│
Bajo │ /proc/[pid]/maps muestra esto        │
     └──────────────────────────────────────┘
```

En `/proc/[pid]/maps`:
```
address           perms offset  dev   inode   pathname
00400000-00410000 r-xp 00000000 08:01 786432  /bin/bash
00610000-00611000 r--p 00010000 08:01 786432  /bin/bash
00611000-00612000 rw-p 00011000 08:01 786432  /bin/bash
7ffd12345000-7ffd12366000 rw-p 00000000 00:00 0 [stack]
```

**Permisos (rwxp/s):**
- **r/x**: Código ejecutable (texto del programa)
- **rw-**: Datos modificables (heap, stack, variables globales)
- **p/s**: Privado (copy-on-write) vs Compartido (librerías compartidas)

---

## 6. Relación con Rust: Por Qué Este Lenguaje

### El Problema C tradicional
Los administradores de sistemas han usado C para estas tareas durante décadas:

```c
// Problema típico en C: gestión de recursos
int monitor_process(pid_t pid) {
    char *path = malloc(256);
    sprintf(path, "/proc/%d/stat", pid);  // ¿Buffer overflow?

    int fd = open(path, O_RDONLY);
    // ... código ...
    if (error) {
        return -1;  // ¡Olvidé liberar path y cerrar fd!
    }
    close(fd);
    free(path);
    return 0;
}
```

**Problemas:**
- Memory leaks en daemons de larga ejecución
- Buffer overflows parseando /proc (archivos pueden ser enormes)
- Race conditions en herramientas concurrentes
- SegFaults impredecibles en producción

### La Solución Rust
Rust aplica las garantías del Kernel a tu código de userspace:

```rust
// Rust: Seguridad garantizada en tiempo de compilación
fn monitor_process(pid: u32) -> Result<ProcessInfo> {
    // Path se crea en stack, no malloc
    let path = format!("/proc/{}/stat", pid);

    // File implementa Drop: se cierra automáticamente
    let file = File::open(&path)?;

    // Errores propagados automáticamente (?)
    let mut buffer = String::new();
    file.read_to_string(&mut buffer)?;

    // Análisis seguro: sin buffer overflows posibles
    parse_proc_stat(&buffer)
} // file se cierra aquí automáticamente, incluso si hubo error
```

**Garantías:**
1. **No memory leaks**: RAII (como C++ pero obligatorio)
2. **No buffer overflows**: Bounds checking en colecciones
3. **No data races**: Mutex guards, ownership threading
4. **No null pointers**: `Option<T>` fuerza manejo explícito
5. **Zero-cost abstractions**: Tan rápido como C, más seguro

---

## 7. Checklist de Conocimientos Previos

Antes de comenzar los laboratorios, verifica que entiendes:

- [ ] **¿Qué representa cada directorio en `/proc/[pid]/`?**
  - `cmdline` vs `comm` vs `exe`
  - `fd/` (file descriptors) vs `maps` (memory layout)

- [ ] **¿Cómo se calcula CPU usage desde `/proc/stat`?**
  - User time vs System time
  - Ticks del scheduler (usualmente 100Hz)

- [ ] **¿Qué es un zombie process y por qué ocurre?**
  - Relación padre-hijo en Unix
  - Señal SIGCHLD

- [ ] **¿Por qué /proc/[pid]/stat usa formato texto y no binario?**
  - Unix Philosophy: "Everything is a file"
  - Legibilidad humana vs eficiencia máquina
  - Interoperabilidad entre herramientas (awk, cut, grep)

- [ ] **¿Qué diferencia /proc de /sys?**
  - `/proc`: Información de procesos y sistema (histórico)
  - `/sys`: Interfaz sysfs para configuración de devices (moderno)

---

## 8. Primer Laboratorio: Exploración Manual

Antes de escribir código, explora tu sistema:

```bash
# 1. Ver tu propio proceso actual
cd /proc/self
cat status | head -n 20
cat cmdline | tr ' ' ' ' && echo

# 2. Ver file descriptors de un proceso
sudo ls -la /proc/1/fd/  # systemd

# 3. Ver estadísticas de memoria
cat /proc/self/status | grep -E '^(VmRSS|VmSize|Threads)'

# 4. Ver conexiones de red activas (formato más crudo que netstat)
sudo cat /proc/net/tcp | head

# 5. Ver detalles del CPU
cat /proc/cpuinfo | grep "model name" | head -1

# 6. Estadísticas del kernel desde el boot
cat /proc/stat | head -5
# cpu  user nice system idle iowait irq softirq
# cpu0 1234 0 567 99999 12 0 34 ... (ticks)
```

**Observa:** Todo es texto plano, estructurado pero delicado. Un espacio extra o un cambio de formato entre versiones de kernel puede romper parsers frágiles.

---

## Conclusión: El Camino Adelante

`/proc` es tu interfaz de bajo nivel hacia el kernel. Dominarlo significa:

1. **Entender la arquitectura interna** del scheduler, memoria y procesos
2. **Parsear datos correctamente** sin introducir vulnerabilidades
3. **Migrar de polling (/proc) a event-driven (eBPF)** para escalabilidad

Este curso te dará las herramientas Rust para hacer esto de forma **profesional, segura y mantenible**.

**Next:** Módulo 0 - Mindset Shift: De C a Rust

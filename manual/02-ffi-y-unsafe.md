# Módulo 2: FFI y Sistemas - Integrando con el Kernel Linux

## Objetivo
Extender `sysmon` usando llamadas a sistema directas (syscalls) y librerías C que no tienen binding Rust nativo, manteniendo garantías de seguridad donde sea posible.

## Contexto: ¿Por qué FFI en administración de sistemas?

- El kernel Linux expone interfaces vía syscalls que `std` no cubre (ej: `bpf`, `perf_event_open`, `prctl` específicos)
- Librerías existentes: `libbpf`, `libnl` (netlink), `libpcap`, `systemd` APIs
- Legacy: Integrar con módulos C existentes en tu infraestructura

## Conceptos clave

### 1. Unsafe Rust no es "código inseguro", es "seguridad manual"

```rust
// Código seguro que contiene bloques unsafe
pub fn get_pid_info(pid: u32) -> Result<ProcessInfo> {
    // Verificaciones previas (seguro)
    if pid == 0 {
        return Err("Invalid PID".into());
    }

    // Bloque unsafe delimitado y justificado
    let raw_info = unsafe {
        // Llamada directa a syscall: raw pointer manipulation
        libc::syscall(libc::SYS_getpid)  // Ejemplo ilustrativo
    };

    // Procesamiento seguro del resultado
    ProcessInfo::from_raw(raw_info)
}
```

**Regla de oro:** Minimizar `unsafe` al mínimo absoluto, encapsular en APIs seguras.

### 2. El tipo CString: Frontera C/Rust

```rust
use std::ffi::{CString, CStr};
use std::os::raw::c_char;

// Rust String -> C char*
fn send_to_kernel(name: &str) -> Result<(), io::Error> {
    // CString garantiza null-termination y validación UTF-8
    let c_name = CString::new(name)
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "null byte in name"))?;

    unsafe {
        // libc::sethostname(c_name.as_ptr(), c_name.as_bytes().len())
        libc::syscall(libc::SYS_sethostname, c_name.as_ptr(), c_name.as_bytes().len());
    }
    Ok(())
}

// C char* -> Rust &str
fn from_kernel(ptr: *const c_char) -> Option<&'static str> {
    if ptr.is_null() {
        return None;
    }
    unsafe {
        CStr::from_ptr(ptr)
            .to_str()  // Valida UTF-8
            .ok()
    }
}
```

### 3. Wrappers RAII para recursos C

**El problema:** C devuelve punteros crudos que deben liberarse (`free`, `close`, `munmap`).

**La solución Rust:** Structs que implementan `Drop`:

```rust
use std::os::raw::{c_void, c_int};
use std::mem;

pub struct MmapRegion {
    addr: *mut c_void,
    len: usize,
}

impl MmapRegion {
    pub fn new(len: usize) -> Result<Self, io::Error> {
        unsafe {
            let addr = libc::mmap(
                ptr::null_mut(),
                len,
                libc::PROT_READ | libc::PROT_WRITE,
                libc::MAP_PRIVATE | libc::MAP_ANONYMOUS,
                -1,
                0,
            );

            if addr == libc::MAP_FAILED {
                return Err(io::Error::last_os_error());
            }

            Ok(Self { addr, len })
        }
    }

    // Acceso seguro verificado
    pub fn as_slice(&self) -> &[u8] {
        unsafe {
            std::slice::from_raw_parts(self.addr as *const u8, self.len)
        }
    }
}

impl Drop for MmapRegion {
    fn drop(&mut self) {
        unsafe {
            libc::munmap(self.addr, self.len);
        }
    }
}
```

**Uso:**
```rust
{
    let region = MmapRegion::new(4096)?;
    // Usar region.as_slice()...
} // munmap llamado automáticamente, incluso si hay panic
```

### 4. Bindgen: Generación automática de bindings

Para librerías C complejas (ej: `libbpf`, `linux/kernel.h`):

**`wrapper.h`:**
```c
#include <linux/bpf.h>
#include <linux/perf_event.h>
// Headers específicos del kernel
```

**`build.rs`:**
```rust
use std::env;
use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-changed=wrapper.h");

    let bindings = bindgen::Builder::default()
        .header("wrapper.h")
        .parse_callbacks(Box::new(bindgen::CargoCallbacks))
        .generate()
        .expect("Unable to generate bindings");

    let out_path = PathBuf::from(env::var("OUT_DIR").unwrap());
    bindings
        .write_to_file(out_path.join("bindings.rs"))
        .expect("Couldn't write bindings!");
}
```

**Uso en Rust:**
```rust
include!(concat!(env!("OUT_DIR"), "/bindings.rs"));

// Ahora puedes usar bpf_attr, perf_event_attr, etc.
```

## Lab: sysmon-ffi

Extendemos el sysmon del Módulo 1 agregando:

1. **Syscall directo** para `perf_event_open` (monitoreo de performance counters)
2. **Wrapper seguro** para `ioctl` con estructuras C complejas
3. **Lectura de environment** vía `/proc/[pid]/environ` usando mmap

### Estructura del proyecto

```rust
// src/kernel_syscalls.rs
pub struct PerfCounter {
    fd: RawFd,
}

impl PerfCounter {
    pub fn new(pid: u32) -> Result<Self> {
        let fd = unsafe {
            libc::syscall(
                libc::SYS_perf_event_open,
                &attr as *const _,
                pid as i32,
                -1, // cpu
                -1, // group_fd
                0   // flags
            )
        };

        if fd < 0 {
            return Err(io::Error::last_os_error().into());
        }

        Ok(Self { fd })
    }

    pub fn read(&self) -> Result<u64> {
        let mut value: u64 = 0;
        unsafe {
            let ret = libc::read(self.fd, &mut value as *mut _ as *mut c_void, 8);
            if ret != 8 {
                return Err("Failed to read perf counter".into());
            }
        }
        Ok(value)
    }
}

impl Drop for PerfCounter {
    fn drop(&mut self) {
        unsafe { libc::close(self.fd); }
    }
}
```

## Manejo de Errores C -> Rust

C usa `errno` global (thread-unsafe en implementaciones antiguas). Rust moderno:

```rust
use std::io;

pub fn check_errno<T>(result: T, check: impl Fn(&T) -> bool) -> io::Result<T> {
    if check(&result) {
        Err(io::Error::last_os_error())
    } else {
        Ok(result)
    }
}

// Uso
let fd = check_errno(
    unsafe { libc::open(path.as_ptr(), libc::O_RDONLY) },
    |fd| *fd < 0
)?;
```

## Seguridad en FFI: Checklist

- [ ] ¿Validaste todos los punteros antes de desreferenciar?
- [ ] ¿Manejas correctamente null byte injection en CStrings?
- [ ] ¿Implementaste Drop para todos los recursos C?
- [ ] ¿Los bloques unsafe son lo más pequeños posible?
- [ ] ¿Documentaste las precondiciones de seguridad?

## Ejercicios

1. **Extender sysmon** con `--perf` para mostrar contadores de CPU cycles por proceso (requiere CAP_PERFMON)
2. **Wrapper de netlink:** Crear struct seguro para sockets netlink (rtnetlink) para obtener estadísticas de red por proceso
3. **Integrar libbpf-cargo:** Cargar un programa BPF simple y leer mapa desde Rust

## Referencias

- Rustnomicon: "FFI" capítulo (documento oficial avanzado)
- `libc` crate: Bindings de standard C library
- `bindgen` automáticamente desde headers del kernel

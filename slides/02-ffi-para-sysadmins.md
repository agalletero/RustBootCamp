---
marp: true
theme: default
paginate: true
backgroundColor: #1a1a1a
color: #cccccc
style: |
  section {
    font-family: "Fira Code", monospace;
  }
  code {
    background-color: #2d2d2d;
  }
  h1 { color: #dea584; }
  h2 { color: #dea584; }
---

# FFI y Unsafe Rust
## Cuándo romper las reglas (responsablemente)

**Módulo 2 - Rust for Systems**

---

## El límite de la Sandbox

Rust std cubre ~80% de syscalls comunes. Para el resto:

- **Syscalls específicas:** `bpf`, `seccomp`, `perf_event_open`
- **Librerías legacy:** `libpcap`, `libvirt`, `systemd-dbus`
- **Kernel interfaces:** estructuras C complejas (unions, bitflags)

```
[Rust Safe] <--FFI--> [C/Kernel] <--Syscall--> [Hardware]
```

---

## Unsafe no significa "código peligroso"

Significa: **"El compilador ya no verifica esto, tú asumes la responsabilidad"**

```rust
// API Segura que encapsula unsafe
pub fn read_phys_addr(addr: usize) -> Option<u8> {
    if addr == 0 {
        return None;  // Check seguro
    }

    unsafe {
        // Dereferencia raw pointer (undefined behavior si addr es inválida)
        Some(ptr::read_volatile(addr as *const u8))
    }
}
```

**Invariantes que DEBES mantener manualmente:**
- No aliasing mut (&mut T) + shared (&T) simultáneo
- No data races
- No unaligned pointer access
- No uso después de free

---

## El puente C String <-> Rust String

### CString (Rust -> C)
```rust
// Valida: no puede contener null bytes internos
let name = CString::new("/proc/1/exe")
    .expect("Rust strings no tienen nulls\0");

unsafe {
    libc::open(name.as_ptr(), O_RDONLY);  // Null-terminated garantizado
}
```

### CStr (C -> Rust)
```rust
let ptr = libc::getenv(b"HOME\0".as_ptr() as *const i8);

if !ptr.is_null() {
    let cstr = unsafe { CStr::from_ptr(ptr) };
    let str_slice: &str = cstr.to_str()?;  // Validación UTF-8
}
```

---

## RAII para recursos del Kernel

**Problema C clásico:**
```c
int fd = open("/dev/kmsg", O_RDONLY);
// ... 50 líneas de código ...
return;  // ¡Olvidé close(fd)! Leak de FD.
```

**Solución Rust:**
```rust
pub struct KernelLog {
    fd: RawFd,
}

impl KernelLog {
    pub fn open() -> io::Result<Self> {
        let fd = unsafe {
            libc::open(b"/dev/kmsg\0".as_ptr() as *const i8, libc::O_RDONLY)
        };
        if fd < 0 { return Err(io::Error::last_os_error()); }
        Ok(Self { fd })
    }
}

impl Drop for KernelLog {
    fn drop(&mut self) {
        unsafe { libc::close(self.fd); }  // Garantizado
    }
}
```

---

## Bindgen: Automatización

No escribas bindings a mano a menos que sea trivial.

```bash
# Genera miles de líneas de código seguro automáticamente
bindgen /usr/include/linux/bpf.h     --whitelist-type 'bpf_.*'     --whitelist-function 'bpf_.*'     --output src/bpf_bindings.rs
```

**En build.rs:**
```rust
use std::process::Command;

fn main() {
    Command::new("bindgen")
        .args(&["wrapper.h", "-o", concat!(env!("OUT_DIR"), "/bindings.rs")])
        .status()
        .unwrap();
}
```

---

## Pattern: Type State para Syscalls

Prevenir uso incorrecto de FDs en tiempo de compilación:

```rust
struct PerfFd(RawFd);
struct MmapFd(RawFd);

// No puedes confundir tipos
impl PerfFd {
    fn read_counter(&self) -> u64 { /* ... */ }
}

impl MmapFd {
    fn as_slice(&self) -> &[u8] { /* ... */ }
}

// El compilador evita: perf_fd.as_slice() -> Error de tipos
```

---

## Errores comunes en FFI

| Error | Cómo evitarlo en Rust |
|-------|---------------------|
| Use after free | Smart pointers + lifetimes |
| Double close | Struct RAII + ManuallyDrop si es necesario |
| Null pointer deref | Validación explícita con `?.ok_or()` |
| Buffer overflow | `std::slice::from_raw_parts` con len verificada |
| Data races | `Send`/`Sync` traits implementados manualmente solo cuando es seguro |

---

## Demo: ioctl seguro

```rust
pub fn get_proc_info(pid: u32) -> io::Result<ProcInfo> {
    let fd = unsafe {
        libc::open(b"/proc/self\0".as_ptr() as _, libc::O_RDONLY)
    };

    let mut info: ProcInfo = unsafe { mem::zeroed() };

    let ret = unsafe {
        libc::ioctl(fd, PROC_INFO_CMD, &mut info as *mut _)
    };

    if ret < 0 {
        return Err(io::Error::last_os_error());
    }

    unsafe { libc::close(fd); }
    Ok(info)
}
```

---

# Fin Módulo 2

## Lab: Extender sysmon con `perf_event_open`

**Objetivo:** Medir CPU cycles reales de procesos usando syscall directo.

**Entrega:** Wrapper seguro que nunca leak el FD de performance counter.

**Siguiente:** Módulo 3 - Concurrencia lock-free y canales mpsc.

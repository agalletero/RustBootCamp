# Lab Fase 2: sysmon-ffi

Extensión del monitor de procesos usando FFI (Foreign Function Interface) para acceder a funcionalidad del kernel no disponible en `std`.

## Nuevas capacidades

- **Performance Counters:** Medición de ciclos de CPU por proceso vía `perf_event_open`
- **Syscalls directos:** Uso de `libc` para operaciones de sistema de bajo nivel
- **Memoria compartida:** Wrapper RAII para `mmap` seguro
- **Variables de entorno:** Acceso seguro a C strings (getenv)

## Requisitos especiales

```bash
# Para usar --perf necesitas:
sudo setcap cap_perfmon=+ep ./target/release/sysmon-ffi
# O ejecutar como root (no recomendado para producción)
```

## Uso

```bash
# Compilar (incluye bindgen, puede tardar la primera vez)
cargo build --release

# Ver hostname vía FFI
./target/release/sysmon-ffi --hostname

# Monitor normal con ciclos de CPU (requiere privilegios)
sudo ./target/release/sysmon-ffi --perf --format table

# Pipeline JSON con datos de performance
./target/release/sysmon-ffi --perf --format json | jq '.[] | select(.cpu_cycles > 1000000)'
```

## Estructura del código FFI

- `perf_counter.rs`: Wrapper seguro RAII para `perf_event_open`
  - Implementa `Drop` para cerrar FD automáticamente
  - Manejo de errores via `io::Error::last_os_error()`

- `ffi_wrappers.rs`: Utilidades varias
  - `MmapRegion`: Wrapper RAII para memoria mapeada
  - `get_hostname()`, `set_hostname()`: Ejemplos de string handling
  - `get_env_var()`: Conversión segura C string <-> Rust String

- `build.rs`: Configuración de bindgen
  - Genera bindings automáticos desde `wrapper.h`
  - Incluye estructuras como `perf_event_attr`

## Ejemplos de código seguro vs inseguro

### Inseguro (C-style)
```c
int fd = perf_event_open(&attr, pid, -1, -1, 0);
read(fd, &value, 8);  // ¿Y si fd es -1? ¿Y si read falla?
close(fd); // ¿Y si hay early return antes de llegar aquí?
```

### Seguro (Rust FFI)
```rust
// El constructor chequea errores
let counter = PerfCounter::for_pid(pid)?;

// El compilador garantiza que read es seguro
let value = counter.read()?;

// Drop se llama automáticamente, incluso si hay panic
```

## Debugging de FFI

```bash
# Ver syscalls involucrados
strace -e trace=perf_event_open,ioctl,close ./target/release/sysmon-ffi --perf

# Verificar fugas de FD
ls -la /proc/$$/fd/  # Antes y después de ejecutar
```

## Ejercicios propuestos

1. **Extender MmapRegion:** Agregar método `resize()` usando `mremap`
2. **Netlink sockets:** Crear wrapper para `socket(AF_NETLINK, ...)` y obtener stats de red por proceso desde `/proc/net/dev`
3. **Seccomp:** Usar `libc::prctl(PR_SET_SECCOMP, ...)` para sandboxing del propio sysmon
4. **Integrar libbpf:** Usar bindgen con `/usr/include/bpf/bpf.h` y cargar un programa BPF simple

## Seguridad

Este código usa `unsafe` en tres lugares controlados:
1. Llamadas a syscalls de libc (verificadas por OS)
2. Conversión de punteros crudos a slices (verificada por bounds checking previo)
3. Lectura de C strings (verificada por null-check y UTF-8 validation)

Ningún bloque `unsafe` expone la aplicación a undefined behavior dado uso normal.

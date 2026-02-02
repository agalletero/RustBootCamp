# Módulo 0: De C a Rust - El Cambio de Paradigma para Sysadmins

## Por qué Rust en administración de sistemas

Como sysadmin experimentado en C, ya manejas:
- File descriptors y syscalls crudos
- Gestión manual de memoria (malloc/free)
- Concurrencia con pthreads y locks explícitos
- Tools que deben correr meses sin memory leaks

**El problema:** En C, la seguridad de memoria es responsabilidad tuya 100%. En tools de monitoreo kernel (como tu proyecto Falco), un use-after-free o race condition puede colapsar el sistema.

**La propuesta Rust:** El compilador es tu co-revisor de código. Elimina categorías enteras de bugs en tiempo de compilación, sin runtime overhead.

## Analogía directa: malloc vs Ownership

### C (El clásico)
```c
struct process_info *get_process(pid_t pid) {
    struct process_info *info = malloc(sizeof(*info));
    if (!info) return NULL;

    if (read_proc(pid, info) < 0) {
        free(info);  // ¿Y si olvidas esto?
        return NULL;
    }
    return info;  // ¿Y si el llamador olvida liberar?
}
```

### Rust (Equivalente seguro)
```rust
fn get_process(pid: u32) -> Result<ProcessInfo, io::Error> {
    let mut info = ProcessInfo::default();  // Stack alloc, no malloc

    read_proc(pid, &mut info)?;  // ? reemplaza check manual de errores

    Ok(info)  // Ownership transferido. Se libera automáticamente si no se usa
}
```

## Concepto clave: RAII aplicado a sistemas

En C++ conoces RAII, pero en Rust es **obligatorio y automático**:

- **FileDescriptor:** Cuando el struct sale de scope, se cierra automáticamente (incluso si hay panic)
- **Mutex:** El lock se adquiere al crear el guard, se libera al destruirse (sin deadlocks por olvido)
- **Memoria mapeada:** Unmap automático garantizado

## Cargo como herramienta de sysadmin

Reemplaza tu Makefile heterogéneo:
```bash
# Build optimizado para producción (equivalente a gcc -O3 -s)
cargo build --release

# Tests con sanitizers integrados ( AddressSanitizer equivalente)
cargo test

# Documentación automática desde comentarios
cargo doc --no-deps

# Instalación en ~/.cargo/bin (mejor que /usr/local para tools personales)
cargo install --path .
```

## Preparación mental

1. **El borrow checker no es tu enemigo:** Es el static analyzer más estricto que jamás usarás. Cuando compila, es probable que funcione correctamente.
2. **Abandona el NULL:** Usa `Option<T>` para valores opcionales. Nunca más segmentation faults por nullptr.
3. **Errores son valores:** No más errno global thread-unsafe. `Result<T,E>` fuerza manejo explícito.

## Referencias rápidas del Rust Book
- Si sabes C: Lee capítulos 4 (Ownership), 15 (Smart Pointers), 16 (Concurrency)
- Si sabes C++: Enfócate en 10 (Generics/Traits) y 19 (Unsafe/FFI)

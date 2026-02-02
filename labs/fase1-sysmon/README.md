# Lab Fase 1: sysmon

Monitor de procesos Linux moderno escrito en Rust. Reemplazo type-safe de `ps` con salida JSON.

## Compilación

```bash
# Build de desarrollo (rápido, con símbolos de debug)
cargo build

# Build de producción (optimizado, estático opcional)
cargo build --release

# Ejecución con checks de sanitizers (detecta overflow en runtime)
RUSTFLAGS="-Z sanitizer=address" cargo +nightly build
```

## Uso ejemplos

```bash
# Tabla estilo ps aux
./target/release/sysmon --format table

# JSON para pipelines
./target/release/sysmon --format json | jq '.[] | select(.memory_kb > 100000)'

# Filtrar por nombre
./target/release/sysmon --format table --filter ssh

# Ver kernel threads también
./target/release/sysmon --format table --all
```

## Retos adicionales

1. **Agregar `--tree`:** Usar recursión sobre los PPID para mostrar jerarquía
2. **Implementar modo `watch`:** Actualización cada N segundos sin usar `clear` (sobrescribir líneas)
3. **Agregar consumo de CPU real:** Requiere leer /proc/stat global y calcular delta entre muestras
4. **Filtrar por usuario:** Usar `std::fs::metadata()` en `/proc/[pid]/` para obtener UID

## Debugging

```bash
# Ver syscalls en tiempo real
strace -e trace=openat,read,close ./target/debug/sysmon

# Check de memoria (aunque Rust es seguro, FFI puede no serlo)
valgrind --leak-check=full ./target/release/sysmon
```

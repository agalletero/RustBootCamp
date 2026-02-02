---
marp: true
theme: default
paginate: true
backgroundColor: #1e1e1e
color: #d4d4d4
style: |
  section {
    font-family: "Fira Code", monospace;
  }
  code {
    font-family: "Fira Code", monospace;
    background-color: #2d2d2d;
  }
---

# Ownership para Sysadmins
## De punteros colgantes a garantías en compilación

**Módulo 1 - Rust for Systems**

---

## El problema del C en tools de sistema

```c
char *buffer = malloc(1024);
read(fd, buffer, 4096);  // Buffer overflow silencioso
free(buffer);
printf("%s", buffer);    // Use after free: UNDEFINED BEHAVIOR
```

**Riesgos en producción:**
- 💥 Segmentation faults en daemons críticos
- 🧠 Memory leaks acumulativos (tools que corren meses)
- ⚔️ Data races imposibles de debuggear en CPUs multi-core

---

## El contrato de Ownership

**Reglas inmutables verificadas en compile-time:**

1. **Cada valor tiene UN dueño**
2. **Solo un mutable borrow (&mut T) o múltiples inmutables (&T)** - nunca ambos
3. **Los valores se liberan cuando el dueño sale de scope** (RAII garantizado)

```rust
let fd = File::open("/proc/1/status")?;  // fd es dueño del FD
let mut buf = String::new();
fd.read_to_string(&mut buf)?;            // préstamo mutable
// fd y buf se liberan automáticamente aquí (close() llamado)
```

---

## Analogía: File Descriptors

### C (Manual)
```c
int fd = open("file", O_RDONLY);
if (fork() == 0) {
    close(fd);  // ¿Afecta al padre? No, pero es fácil confundirse
}
```

### Rust (RAII + Ownership)
```rust
let file = File::open("file")?;
let file2 = file.try_clone()?;  // Duplicado FD explícito (dup2)
// Ambos cierran al salir de scope
// ¡Ni un solo FD leak posible!
```

---

## Lifetimes: El scope que no delegas

```rust
fn parse_proc<'a>(pid: u32, buffer: &'a mut String) -> &'a str {
    buffer.clear();
    std::fs::read_to_string(format!("/proc/{}/stat", pid), buffer)?;
    &buffer[0..10]
}  // El return NO puede vivir más que buffer
   // Error de compilación si intentas retornar referencia inválida
```

**Para sysadmins:** Es como verificar que no devuelves puntero a stack local, pero el **compilador lo comprueba SIEMPRE**.

---

## Pattern Matching vs Switch

```rust
// Más potente que switch/case
match process_state {
    ProcessState::Zombie { ppid } => {
        println!("Proceso huérfano, padre: {}", ppid);
        kill(ppid, SIGCHLD)?;
    }
    ProcessState::Stopped(sig) if sig == SIGSTOP => {
        println!("Detenido por debugger");
    }
    _ => {} // Exhaustivo: el compilador fuerza manejar todos los casos
}
```

---

## Result<T,E> vs errno global

```rust
// Thread-safe, type-safe, explícito
fn read_proc(pid: u32) -> Result<ProcessInfo, io::Error> {
    let data = std::fs::read_to_string(path)?;  // Early return si falla
    Ok(ProcessInfo::parse(&data)?)
}

// Comparado con C:
// if (read_proc(pid, &info) < 0) { perror("read_proc"); return -1; }
// Riesgo: Olvidar check de error -> comportamiento indefinido
```

---

## Herramientas visuales

- **Godbolt:** [godbolt.org](https://godbolt.org) - Ver ASM generado (¡zero-cost abstractions!)
- **Cargo expand:** Ver macros expandidas
- **Clippy:** Linter más estricto que gcc -Wall

```bash
# Comparativa de binarios
$ size target/release/sysmon   # Rust
$ size ./ps                     # C tradicional
```

---

# Fin Módulo 1

## Lab: Implementar sysmon completo

**Objetivo:** Reemplazo type-safe de `ps aux` que nunca tendrá:
- Buffer overflows
- Dangling pointers  
- Memory leaks en daemons

**Siguiente:** Módulo 2 - FFI con librerías C existentes

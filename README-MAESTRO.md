# Rust Sysadmin Bootcamp - Guía Completa

## 🎨 Material Visual Incluido

Este bootcamp incluye **diagramas vectoriales (SVG)** profesionales para facilitar la comprensión de conceptos complejos del kernel:

- 📊 `diagramas-svg/01-arquitectura-user-kernel.svg` - Separación de espacios y flujo de datos
- 📊 `diagramas-svg/02-estructura-proc.svg` - Mapa completo del filesystem /proc  
- 📊 `diagramas-svg/03-polling-vs-ebpf.svg` - Comparativa de arquitecturas
- 📊 `diagramas-svg/04-estados-procesos.svg` - Máquina de estados del scheduler

**Uso:** Importar directamente en presentaciones (PowerPoint, Google Slides) o visualizar en navegador.

---


**Formación intensiva para administradores de sistemas Linux**
*De C/C++ a Rust: Construyendo herramientas de sistema seguras y performantes*

## 🎯 Objetivo del Bootcamp

Transformar sysadmins con background en C/C++/Shell en desarrolladores Rust productivos, capaces de construir herramientas de sistema tipo Falco, monitores de recursos, y utilidades kernel-space seguras.

## 📦 Contenido del Paquete

```
rust-sysadmin-bootcamp/
├── manual/                    # Documentación técnica profunda
│   ├── 00-mindset-shift.md   # Transición C→Rust, ownership
│   ├── 01-fundamentos-sistemas.md  # Structs, enums, traits
│   ├── 02-ffi-y-unsafe.md    # Syscalls, FFI, bindgen
│   ├── 03-concurrencia-async.md    # Threads, channels, async
│   └── 04-ebpf-kernel-tracing.md   # eBPF, kernel tracing
│
├── slides/                    # Presentaciones (Marp/Reveal.js)
│   ├── 01-ownership-for-sysadmins.md
│   ├── 02-ffi-para-sysadmins.md
│   ├── 03-concurrencia-sysadmins.md
│   └── 04-ebpf-falco.md
│
├── labs/                      # Proyectos prácticos funcionales
│   ├── fase1-sysmon/         # Reemplazo de ps con JSON output
│   ├── fase2-sysmon-ffi/     # Performance counters con syscalls
│   ├── fase3-concurrent/     # Monitor paralelo con Rayon+Tokio
│   └── fase4-falco-mini/     # Detector intrusiones kernel eBPF
│
├── docker/                    # Entorno de desarrollo reproducible
│   └── Dockerfile
│
└── tools/                     # Scripts de utilidad
    ├── build.sh              # Build de todos los labs
    └── check-env.sh          # Verificar prerequisitos
```

## 🚀 Guía de Aprendizaje Rápida

### Semana 1: Fundamentos y Seguridad
**Lectura:** Módulos 0 y 1  
**Práctica:** Lab fase1-sysmon  
**Objetivo:** Entender por qué Rust evita bugs de memoria sin GC. Construir primera utilidad usable (reemplazo de ps).

**Ejercicios clave:**
- Modificar sysmon para filtrar por usuario
- Agregar exportación a CSV además de JSON
- Benchmark contra ps estándar (`time ps aux` vs `time ./sysmon`)

### Semana 2: Sistemas e Integración
**Lectura:** Módulo 2  
**Práctica:** Lab fase2-sysmon-ffi  
**Objetivo:** Integrar con el kernel Linux real, llamar syscalls no cubiertos por std.

**Ejercicios clave:**
- Extender para monitorear ciclos de CPU reales (requiere CAP_PERFMON)
- Crear wrapper seguro para `inotify` (monitoreo de cambios en filesystem)
- Experimentar con `mmap` para leer archivos grandes

### Semana 3: Concurrencia y Performance
**Lectura:** Módulo 3  
**Práctica:** Lab fase3-concurrent  
**Objetivo:** Construir arquitecturas multi-threaded seguras, usar async para I/O.

**Ejercicios clave:**
- Implementar modo "watch" (actualización continua) en sysmon
- Agregar WebSocket server async para streaming de métricas
- Comparar throughput: single-thread vs Rayon vs async

### Semana 4: Kernel Tracing (eBPF)
**Lectura:** Módulo 4  
**Práctica:** Lab fase4-falco-mini  
**Objetivo:** Construir herramienta profesional tipo Falco para detección de intrusiones.

**Ejercicios clave:**
- Agregar trace de `execve` (monitorear ejecución de comandos)
- Implementar filtrado kernel-side (más eficiente)
- Agregar output a syslog/journald
- Empaquetar como systemd service

## 🛠️ Setup Inicial

### Opción A: Docker (Recomendado)

```bash
# Construir imagen con todas las dependencias
docker build -t rust-sysadmin docker/

# Entrar al entorno
docker run -it   --privileged   -v $(pwd)/labs:/workspace   -v /lib/modules:/lib/modules:ro   -v /sys/kernel/debug:/sys/kernel/debug:ro   -w /workspace   rust-sysadmin

# Dentro del contenedor
cd fase1-sysmon && cargo build --release
```

**Nota:** Para eBPF (fase4) necesitas `--privileged` y montar `/sys/kernel/debug`.

### Opción B: Nativo Linux

```bash
# 1. Instalar Rust (rustup)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env

# 2. Instalar dependencias del sistema
# Debian/Ubuntu:
sudo apt-get install -y     llvm clang libbpf-dev linux-headers-$(uname -r)     build-essential pkg-config

# 3. Verificar instalación
./tools/check-env.sh
```

## 📋 Verificación de Entorno

Ejecutar el script de verificación:

```bash
./tools/check-env.sh
```

Debería confirmar:
- ✅ Rust toolchain (rustc, cargo)
- ✅ Clang/LLVM (para eBPF)
- ✅ Headers del kernel
- ✅ libbpf instalado
- ✅ Capacidades BPF disponibles

## 🔨 Compilación de Todos los Labs

```bash
# Usando el script proporcionado
cd tools && ./build.sh

# O manualmente:
for lab in labs/fase*; do
    echo "Building $lab..."
    cd $lab && cargo build --release && cd ../..
done
```

## 🎓 Metodología de Estudio

### Para cada módulo:

1. **Leer el manual** (~1 hora): Teoría con ejemplos de código
2. **Revisar slides** (~30 min): Conceptos visuales clave
3. **Compilar y ejecutar el lab** (~30 min): Ver que funciona
4. **Modificar el código** (~2 horas): Ejercicios propuestos en README de cada lab
5. **Revisar soluciones** y comparar enfoques

### Patrón de "Error-Driven Learning":

Los manuales están diseñados para que **intente primero escribir el código**, vea el error del compilador, y luego entienda por qué Rust lo protege. Esto es más efectivo que leer sobre ownership sin contexto.

## 🔒 Seguridad y Capabilities

Los labs avanzados (fase2+) requieren privilegios específicos del kernel. **Nunca ejecutes como root** permanentemente:

```bash
# Asignar solo capabilities necesarias
sudo setcap cap_bpf,cap_perfmon,cap_net_admin+ep ./target/release/falco-mini

# O usar sudo temporal solo para setup
sudo sysctl kernel.perf_event_paranoid=-1  # Temporal para desarrollo
```

Ver `docker/Dockerfile` para entorno least-privilege.

## 📊 Benchmarks y Comparativas

Scripts incluidos para comparar contra herramientas tradicionales:

```bash
# Lab 1: vs ps
time ps aux > /dev/null
time ./labs/fase1-sysmon/target/release/sysmon --format table > /dev/null

# Lab 2: vs perf
time perf stat -e cycles ls
time ./labs/fase2-sysmon-ffi/target/release/sysmon-ffi --perf

# Lab 4: vs auditd
time cat /var/log/audit/audit.log | wc -l
time tail -f /var/log/falco-mini.json
```

## 🧪 Testing

Cada lab incluye tests (usar `cargo test`):

```bash
cd labs/fase3-concurrent
cargo test

# Tests específicos de integración
cargo test --features integration-tests
```

## 📈 Roadmap de Producción

Una vez completado el bootcamp, tu equipo puede:

### Proyectos Inmediatos
1. **Reemplazar auditd** con falco-mini extendido (más filtros, menos overhead)
2. **Monitor de recursos distribuido:** Agregar gRPC para enviar métricas a servidor central
3. **Firewall XDP:** Extender a network filtering (módulo adicional sugerido)

### Optimizaciones
- **Static linking:** Compilar con musl para binarios sin dependencias (`cargo build --target x86_64-unknown-linux-musl`)
- **UPX:** Comprimir binarios para despliegue en embedded
- **eBPF CO-RE:** Asegurar compatibilidad con múltiples versiones de kernel

## 📚 Referencias Cruzadas

Cada manual referencia al "Rust Book" oficial:
- Si sabes C: Lee Rust Book capítulos 4, 15, 16, 19
- Si sabes C++: Enfócate en capítulos 10 (Generics), 15 (Smart Pointers)
- Si sabes Go/Java: Capítulos 4 (Ownership) son críticos

## 🤝 Contribución al Bootcamp

Para agregar nuevos labs o mejorar existentes:

1. Cada lab debe ser autocontenido (`cargo build` funcione solo)
2. README en cada lab con objetivos de aprendizaje explícitos
3. Código debe compilar sin warnings (`cargo build` limpio)
4. Incluir ejercicios de extensión al final

## ⚠️ Troubleshooting Común

### "cannot find -lbpf"
```bash
sudo apt install libbpf-dev
# o compilar libbpf desde fuentes
```

### "failed to run custom build command" (fase4)
Verifica que tienes headers del kernel exactos:
```bash
uname -r
ls /lib/modules/$(uname -r)/build
```

### "CAP_BPF" permission denied
```bash
# Verificar capabilities actuales
cat /proc/self/status | grep Cap

# Aplicar al binario
sudo setcap cap_bpf,cap_perfmon+ep ./falco-mini
```

## 📝 Licencia

MIT - Libre para uso interno, modificación y distribución en tu organización.

## 🎯 Resultado Esperado

Al completar este bootcamp, un sysadmin podrá:
- Escribir herramientas de sistema en Rust sin ayuda
- Debuggear problemas de ownership lifetimes
- Integrar código Rust con bases de código C existentes
- Diseñar arquitecturas concurrentes seguras
- Construir y desplegar herramientas eBPF en producción

**¡Adelante! Empieza con el manual/00-mindset-shift.md y tu primer lab.**

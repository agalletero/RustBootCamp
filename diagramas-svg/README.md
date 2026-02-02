# Diagramas Vectoriales del Bootcamp

Esta carpeta contiene diagramas SVG profesionales para uso en presentaciones, documentación y referencia visual durante el curso.

## 📊 Lista de Diagramas

### 1. `01-arquitectura-user-kernel.svg`
**Tema:** Separación User Space / Kernel Space  
**Uso:** Introducción a sistemas operativos, explicar por qué /proc existe  
**Contenido:**
- Diagrama de capas: User Space → Kernel Space → Hardware
- Proceso de lectura de /proc (system call → VFS → task_struct → copy_to_user)
- Estructura task_struct simplificada

**Cuándo usarlo:** Módulo 0, antes de explicar parsing de /proc

---

### 2. `02-estructura-proc.svg`
**Tema:** Filesystem /proc completo  
**Uso:** Referencia rápida de qué contiene cada directorio/archivo  
**Contenido:**
- Árbol jerárquico: /proc → [pid]/ → stat, status, fd/, etc.
- Referencia visual rápida: cpuinfo, meminfo, net/, self/
- Tabla de campos: /proc/[pid]/stat explicado (pid, comm, state, utime, rss)
- Leyenda de estados de proceso con colores

**Cuándo usarlo:** Módulo 1, como cheat sheet durante el desarrollo de sysmon

---

### 3. `03-polling-vs-ebpf.svg`
**Tema:** Evolución arquitectónica  
**Uso:** Justificar por qué aprender eBPF (Módulo 4) después de /proc (Módulo 1)  
**Contenido:**
- Comparativa lado a lado: Polling vs Event-Driven
- Diagrama de flujo de datos en cada arquitectura
- Métricas de comparación: Latencia, Overhead, Escalabilidad
- Visualización del Ring Buffer (mmap) vs read() syscalls

**Cuándo usarlo:** Transición del Módulo 3 al 4, para motivar el uso de eBPF

---

### 4. `04-estados-procesos.svg`
**Tema:** Máquina de estados del scheduler Linux  
**Uso:** Entender el campo (3) de /proc/[pid]/stat  
**Contenido:**
- Estados R (Running), S (Sleeping), D (Disk), Z (Zombie), T (Stopped)
- Transiciones entre estados (flechas con eventos: schedule(), I/O, signals)
- Servicio disk sleep (uninterruptible) vs sleep normal
- Nota sobre Zombies y por qué ocurren

**Cuándo usarlo:** Módulo 1, al parsear el campo state y definir el enum ProcessState

---

## 🎨 Cómo Usar los SVGs

### En Markdown/Presentaciones:
```markdown
![Arquitectura Kernel](diagramas-svg/01-arquitectura-user-kernel.svg)
```

### En HTML:
```html
<img src="diagramas-svg/01-arquitectura-user-kernel.svg" alt="Arquitectura" width="800">
<!-- o inline para animaciones CSS/JS -->
<object data="diagramas-svg/01-arquitectura-user-kernel.svg" type="image/svg+xml"></object>
```

### En LaTeX:
```latex
\usepackage{svg}
\includesvg[width=\textwidth]{diagramas-svg/01-arquitectura-user-kernel.svg}
```

### En PowerPoint/Google Slides:
1. Arrastrar el archivo .svg directamente
2. O Insertar → Imagen → Elegir archivo SVG
3. Ventaja: Escalable sin pérdida de calidad al hacer zoom

---

## 🎨 Especificaciones Técnicas

- **Formato:** SVG 1.1 (compatible con todos los navegadores modernos)
- **Fuentes:** Arial (sistema), Courier New (código)
- **Colores:** Paleta Material Design para consistencia visual
- **Dimensiones:** Optimizados para proyección 1920x1080 y documentos A4
- **Tamaño:** < 15KB cada uno (livianos para web)

---

## 🔧 Edición

Si necesitas modificar los diagramas:

1. **Inkscape** (Linux/Windows/Mac): Editor vectorial open source
   ```bash
   sudo apt install inkscape
   inkscape 01-arquitectura-user-kernel.svg
   ```

2. **VS Code con extensiones:**
   - "SVG" de jock (previsualización inline)
   - "SVG Editor" para edición visual básica

3. **Adobe Illustrator / Figma:** Importar SVG y editar

---

## 📝 Notas para Instructores

**Secuencia recomendada de uso:**

1. **Inicio del curso:** Mostrar `01-arquitectura-user-kernel.svg` para establecer el contexto de por qué necesitamos /proc

2. **Lab 1 (sysmon):** Tener `02-estructura-proc.svg` impreso o en segunda pantalla como referencia mientras los estudiantes parsean campos

3. **Antes del Lab 4:** Usar `03-polling-vs-ebpf.svg` para motivar el cambio de arquitectura. Preguntar: "¿Por qué no usamos /proc para Falco?"

4. **Debugging:** `04-estados-procesos.svg` es útil cuando un estudiante ve un proceso en estado D y no sabe qué significa

---

Conecta estos diagramas con el documento `manual/00-proc-y-el-kernel.md` para una experiencia de aprendizaje completa (teoría + visual).

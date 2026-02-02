#!/bin/bash
set -e

echo "🔍 Verificando entorno para Rust Sysadmin Bootcamp"
echo "================================================"
echo ""

# Colores
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

check_pass() {
    echo -e "${GREEN}✅ $1${NC}"
}

check_fail() {
    echo -e "${RED}❌ $1${NC}"
}

check_warn() {
    echo -e "${YELLOW}⚠️  $1${NC}"
}

# 1. Verificar Rust
if command -v rustc &> /dev/null; then
    VERSION=$(rustc --version)
    check_pass "Rust instalado: $VERSION"

    # Verificar versión mínima (1.70+)
    MAJOR=$(rustc --version | grep -oP '\d+\.\d+' | head -1 | cut -d. -f1)
    MINOR=$(rustc --version | grep -oP '\d+\.\d+' | head -1 | cut -d. -f2)

    if [ "$MAJOR" -ge 1 ] && [ "$MINOR" -ge 70 ]; then
        check_pass "Versión Rust >= 1.70 (compatible)"
    else
        check_warn "Versión Rust < 1.70. Se recomienda actualizar: rustup update"
    fi
else
    check_fail "Rust no encontrado. Instalar: https://rustup.rs"
    exit 1
fi

if command -v cargo &> /dev/null; then
    check_pass "Cargo disponible"
else
    check_fail "Cargo no encontrado"
fi

# 2. Herramientas C/Compilación
if command -v clang &> /dev/null; then
    VERSION=$(clang --version | head -n1)
    check_pass "Clang instalado: $VERSION"
else
    check_fail "Clang no encontrado (necesario para eBPF). Instalar: apt install clang"
fi

if command -v make &> /dev/null; then
    check_pass "Make disponible"
else
    check_warn "Make no encontrado (opcional para algunos labs)"
fi

# 3. Kernel headers (para eBPF)
if [ -d "/lib/modules/$(uname -r)/build" ]; then
    check_pass "Kernel headers instalados ($(uname -r))"
else
    check_warn "Kernel headers no encontrados. Instalar: apt install linux-headers-$(uname -r)"
    echo "   Esto es necesario solo para el Módulo 4 (eBPF)"
fi

# 4. libbpf
if pkg-config --exists libbpf 2>/dev/null; then
    VERSION=$(pkg-config --modversion libbpf)
    check_pass "libbpf instalado: $VERSION"
else
    check_warn "libbpf no encontrado (necesario para fase4). Instalar: apt install libbpf-dev"
fi

# 5. Capabilities del kernel
echo ""
echo "🔐 Verificando soporte de capabilities..."

if [ -f /proc/sys/kernel/perf_event_paranoid ]; then
    VAL=$(cat /proc/sys/kernel/perf_event_paranoid)
    if [ "$VAL" -le 1 ]; then
        check_pass "perf_event_paranoid=$VAL (acceso a perf events permitido)"
    else
        check_warn "perf_event_paranoid=$VAL (requiere <= 1 para monitoreo sin root)"
        echo "   Solución: echo 1 | sudo tee /proc/sys/kernel/perf_event_paranoid"
    fi
fi

if [ -f /proc/sys/kernel/unprivileged_bpf_disabled ]; then
    VAL=$(cat /proc/sys/kernel/unprivileged_bpf_disabled)
    if [ "$VAL" -eq 0 ]; then
        check_pass "BPF sin privilegios habilitado"
    else
        check_warn "BPF restringido a root (unprivileged_bpf_disabled=$VAL)"
    fi
fi

# 6. Verificar targets disponibles
echo ""
echo "🎯 Verificando targets Rust..."
if rustup target list --installed | grep -q "x86_64-unknown-linux-gnu"; then
    check_pass "Target x86_64-unknown-linux-gnu instalado"
else
    check_warn "Target x86_64-unknown-linux-gnu no instalado"
fi

# Opcional: musl target
if rustup target list --installed | grep -q "x86_64-unknown-linux-musl"; then
    check_pass "Target musl instalado (para binarios estáticos)"
else
    echo "   ℹ️  Target musl no instalado (opcional). Instalar: rustup target add x86_64-unknown-linux-musl"
fi

# 7. Verificar herramientas adicionales
echo ""
echo "🛠️  Herramientas adicionales..."

tools=("bpftool" "strace" "perf" "valgrind")
for tool in "${tools[@]}"; do
    if command -v $tool &> /dev/null; then
        check_pass "$tool disponible"
    else
        echo "   ℹ️  $tool no encontrado (opcional para debugging)"
    fi
done

# 8. Verificar capacidades de Docker (si aplica)
if command -v docker &> /dev/null; then
    check_pass "Docker disponible"
    if docker info &> /dev/null; then
        check_pass "Docker daemon accesible"
    else
        check_warn "Docker daemon no accesible (necesario para entorno containerizado)"
    fi
else
    echo "   ℹ️  Docker no instalado (opcional, puedes usar setup nativo)"
fi

# 9. Verificar espacio en disco
echo ""
SPACE=$(df -h . | tail -1 | awk '{print $4}')
echo "💾 Espacio disponible: $SPACE"

# Resumen
echo ""
echo "================================================"
echo "🎉 Verificación completada"
echo ""
echo "Si ves ❌ arriba, corrige antes de continuar."
echo "Si ves solo ✅ y ℹ️ , estás listo para comenzar."
echo ""
echo "Próximo paso: cd labs/fase1-sysmon && cargo build --release"

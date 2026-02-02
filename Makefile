# Makefile para Rust Sysadmin Bootcamp
# Uso: make build | test | clean | check

.PHONY: all build test clean check help install-deps

# Directorios de labs
LABS = labs/fase1-sysmon labs/fase2-sysmon-ffi labs/fase3-concurrent labs/fase4-falco-mini

# Targets principales

all: check build
	@echo "✅ Bootcamp listo para usar"

help:
	@echo "Rust Sysadmin Bootcamp - Comandos disponibles:"
	@echo ""
	@echo "  make check        - Verificar entorno y dependencias"
	@echo "  make build        - Compilar todos los labs en modo release"
	@echo "  make test         - Ejecutar tests de todos los labs"
	@echo "  make clean        - Limpiar builds intermedios"
	@echo "  make install-deps - Instalar dependencias del sistema (Ubuntu/Debian)"
	@echo "  make fmt          - Formatear código de todos los labs"
	@echo "  make audit        - Auditar dependencias de seguridad"
	@echo ""

check:
	@echo "🔍 Verificando entorno..."
	@./tools/check-env.sh

build:
	@echo "🏗️  Compilando todos los labs..."
	@for lab in $(LABS); do \
		echo "  → $$lab"; \
		(cd $$lab && cargo build --release) || exit 1; \
	done
	@echo "✅ Build completado"
	@echo "Binarios disponibles:"
	@find labs -name '*.rs' -exec dirname {} \; | sort -u | while read dir; do \
		find $$dir/target/release -maxdepth 1 -type f -executable -name '*' ! -name '*.so' ! -name '*.rlib' -print 2>/dev/null | head -1 | xargs ls -lh 2>/dev/null || true; \
	done

test:
	@echo "🧪 Ejecutando tests..."
	@for lab in $(LABS); do \
		echo "  Testing $$lab..."; \
		(cd $$lab && cargo test) || echo "  ⚠️  Fallos en $$lab"; \
	done

clean:
	@echo "🧹 Limpiando builds..."
	@for lab in $(LABS); do \
		(cd $$lab && cargo clean); \
	done
	@echo "✅ Limpieza completada"

fmt:
	@echo "📝 Formateando código..."
	@for lab in $(LABS); do \
		(cd $$lab && cargo fmt); \
	done

audit:
	@echo "🔍 Auditando dependencias..."
	@for lab in $(LABS); do \
		(cd $$lab && cargo audit 2>/dev/null || echo "  ⚠️  cargo-audit no instalado en $$lab"); \
	done

install-deps:
	@echo "📦 Instalando dependencias del sistema..."
	@echo "Detectando distribución..."
	@if command -v apt-get >/dev/null 2>&1; then \
		echo "Debian/Ubuntu detectado"; \
		sudo apt-get update; \
		sudo apt-get install -y \
			build-essential \
			clang \
			llvm \
			libbpf-dev \
			linux-headers-$$(uname -r) \
			pkg-config \
			bpftool \
			linux-tools-common; \
	elif command -v dnf >/dev/null 2>&1; then \
		echo "Fedora detectado"; \
		sudo dnf install -y \
			clang \
			llvm \
			libbpf-devel \
			kernel-headers \
			pkgconfig \
			bpftool; \
	elif command -v pacman >/dev/null 2>&1; then \
		echo "Arch detectado"; \
		sudo pacman -S --needed \
			clang \
			llvm \
			libbpf \
			linux-headers \
			pkgconf \
			bpftool; \
	else \
		echo "Distribución no soportada automáticamente"; \
		echo "Instala manualmente: clang, llvm, libbpf-dev, linux-headers"; \
	fi
	@echo "✅ Dependencias instaladas"

docker-build:
	@echo "🐳 Construyendo imagen Docker..."
	@docker build -t rust-sysadmin:latest docker/

docker-run:
	@echo "🐳 Ejecutando entorno Docker..."
	@docker run -it \
		--privileged \
		-v $(PWD)/labs:/workspace \
		-v /lib/modules:/lib/modules:ro \
		-v /sys/kernel/debug:/sys/kernel/debug:ro \
		-w /workspace \
		rust-sysadmin:latest

# Meta-targets para desarrollo rápido

lab1:
	cd labs/fase1-sysmon && cargo run --release -- --format table

lab2:
	cd labs/fase2-sysmon-ffi && sudo ./target/release/sysmon-ffi --hostname

lab3:
	cd labs/fase3-concurrent && cargo run --release -- --parallel --async-log

lab4:
	@echo "Compilando falco-mini (requiere clang y headers)..."
	cd labs/fase4-falco-mini && cargo build --release
	@echo "Ejecutar con: sudo setcap cap_bpf,cap_perfmon+ep target/release/falco-mini && ./target/release/falco-mini"

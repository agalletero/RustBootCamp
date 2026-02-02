FROM rust:1.75-slim-bookworm

# Herramientas de sysadmin para testing
RUN apt-get update && apt-get install -y \
    procps \
    strace \
    valgrind \
    linux-perf \
    build-essential \
    pkg-config \
    libssl-dev \
    && rm -rf /var/lib/apt/lists/*

# Configuración de Rust para targets musl (binarios estáticos)
RUN rustup target add x86_64-unknown-linux-musl
RUN cargo install cargo-audit cargo-outdated cargo-expand

WORKDIR /workspace

# Copiar el proyecto
COPY . /workspace/

CMD ["/bin/bash"]

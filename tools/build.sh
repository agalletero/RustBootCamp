#!/bin/bash
set -e

echo "🦀 Sysadmin Rust Bootcamp Builder"
echo "================================"

# Verificar formato (equivalente a clang-format)
echo "📋 Checking format..."
cargo fmt -- --check

# Tests unitarios
echo "🧪 Running tests..."
cargo test --verbose

# Build release estático (opcional, requiere musl)
# cargo build --release --target x86_64-unknown-linux-musl

echo "🔨 Building release..."
cargo build --release

# Verificar vulnerabilidades en deps (como npm audit)
echo "🔍 Auditing dependencies..."
cargo audit

# Generar documentación
echo "📚 Generating docs..."
cargo doc --no-deps

echo ""
echo "✅ Build completado exitosamente!"
echo "📦 Binario en: ./target/release/sysmon"
echo "📖 Documentación en: ./target/doc/sysmon/index.html"

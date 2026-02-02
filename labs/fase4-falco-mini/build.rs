use std::env;
use std::path::PathBuf;

fn main() {
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());

    // Compilar el código BPF usando libbpf-cargo
    let obj = out.join("minimal.bpf.o");
    let skel = out.join("minimal.skel.rs");

    // Nota: Esto requiere clang y kernel headers instalados
    // En Dockerfile proporcionado instalamos: linux-headers-$(uname -r)

    if std::process::Command::new("clang")
        .args(&[
            "-g",
            "-O2",
            "-target", "bpf",
            "-D__TARGET_ARCH_x86_64",
            "-I/usr/include/x86_64-linux-gnu",
            "-c", "kernel/minimal.bpf.c",
            "-o", obj.to_str().unwrap()
        ])
        .status()
        .expect("clang no instalado. Instalar: apt install clang llvm libbpf-dev linux-headers-$(uname -r)")
        .success()
    {
        // Generar skeleton de Rust desde el objeto BPF
        libbpf_cargo::SkeletonBuilder::new()
            .obj(obj.to_str().unwrap())
            .source("kernel/minimal.bpf.c")
            .build_and_generate(skel.to_str().unwrap())
            .expect("Failed to generate skeleton");
    }

    println!("cargo:rerun-if-changed=kernel/minimal.bpf.c");
}

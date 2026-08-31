fn main() {
    let mut build = cc::Build::new();

    println!("cargo:rerun-if-changed=platform/doom_arcadia.c");

    build
        .compiler("clang")
        .target("riscv32i-unknown-none-elf")
        .warnings(false) // i dont care at all. not my code
        .flag("-march=rv32im")
        .flag("-mabi=ilp32")
        .flag("-ffreestanding")
        .flag("-fno-builtin")
        .flag("-nostdinc")
        .include("../ego/include")
        .include("vendor/PureDOOM")
        .file("platform/doom_arcadia.c");

    build.compile("puredoom");
}

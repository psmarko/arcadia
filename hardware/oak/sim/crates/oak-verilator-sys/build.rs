use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};

fn main() {
    println!("cargo:rerun-if-changed=native/wrapper.cpp");
    println!("cargo:rerun-if-changed=native/wrapper.h");

    let out_dir = PathBuf::from(env::var_os("OUT_DIR").expect("cargo didnt provide OUT_DIR"));
    let verilated_dir = out_dir.join("verilated");

    let src_dir = Path::new("../../../rtl");
    let sources = [
        src_dir.join("oak_types.sv"),
        src_dir.join("oak_core.sv"),
        src_dir.join("program_counter.sv"),
        src_dir.join("instruction_memory.sv"),
        src_dir.join("data_memory.sv"),
        src_dir.join("register_file.sv"),
        src_dir.join("control_unit.sv"),
        src_dir.join("branch_comparator.sv"),
        src_dir.join("immediate_generator.sv"),
        src_dir.join("alu.sv"),
    ];

    println!("cargo:rerun-if-changed={}", src_dir.display());

    std::fs::create_dir_all(&verilated_dir).expect("msg");

    // TODO:
    let verilator = if cfg!(windows) {
        "verilator.bat"
    } else {
        "verilator"
    };

    // generate model
    let status = Command::new(verilator)
        .args([
            "--cc",
            "--trace-vcd",
            "--top-module",
            "oak_core",
            "--prefix",
            "VOak",
            "--Mdir",
        ])
        .arg(&verilated_dir)
        .args(&sources)
        .status()
        .expect("failed to verilate");

    assert!(status.success(), "verilator failed");

    // compile model
    let verilator_root = PathBuf::from(
        env::var_os("VERILATOR_ROOT").expect("set VERILATOR_ROOT to the Verilator installation"),
    );

    let include_dir = verilator_root.join("include");
    let mut build = cc::Build::new();

    build
        .cpp(true)
        .std("c++17")
        .define("VL_TIME_CONTEXT", None)
        .flag_if_supported("/EHsc")
        .include(&verilated_dir)
        .include(&include_dir)
        .file("native/wrapper.cpp")
        .file(include_dir.join("verilated.cpp"))
        .file(include_dir.join("verilated_threads.cpp"))
        .file(include_dir.join("verilated_vcd_c.cpp"));

    for entry in fs::read_dir(verilated_dir).unwrap() {
        let path = entry.unwrap().path();

        if path.extension().is_some_and(|ext| ext == "cpp") {
            build.file(path);
        }
    }

    build.compile("oak_verilated");
}

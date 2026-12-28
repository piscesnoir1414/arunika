fn main() {
    // The bundled GNU toolchain lacks libimm32; winapi ships the same import
    // library under a prefixed name. Resolve miniquad's unprefixed reference.
    if std::env::var("TARGET").unwrap() == "x86_64-pc-windows-gnu" {
        let out = std::env::var("OUT_DIR").unwrap();
        std::fs::write(format!("{out}/libimm32.a"), "INPUT(-lwinapi_imm32)\n").unwrap();
        println!("cargo:rustc-link-search=native={out}");
    }
    println!("cargo:rerun-if-changed=build.rs");
}

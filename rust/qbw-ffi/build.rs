//! Generates the C# declarations of the C ABI in `src/abi.rs`.

fn main() {
    println!("cargo::rerun-if-changed=src/abi.rs");
    let generated = csbindgen::Builder::default()
        .input_extern_file("src/abi.rs")
        .csharp_dll_name("qbw_ffi")
        .csharp_namespace("Qbw.Native")
        .csharp_class_name("NativeMethods")
        .csharp_class_accessibility("internal")
        .generate_csharp_file("../../dotnet/Qbw/NativeMethods.g.cs");
    if let Err(error) = generated {
        panic!("csbindgen could not write the C# bindings: {error}");
    }
}

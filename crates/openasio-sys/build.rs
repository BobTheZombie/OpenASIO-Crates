fn main() {
    // Consumers can use this to locate headers if they vendor the C SDK.
    println!("cargo:rerun-if-changed=../../sdk/include/openasio/openasio.h");
    println!("cargo:include=../../sdk/include");
}

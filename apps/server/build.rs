fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    // Windows gives a program's main thread 1 MiB of stack, which a debug build overflows while it starts; Linux gives 8 MiB.
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        println!("cargo:rustc-link-arg-bins=/STACK:8388608");
    }
}

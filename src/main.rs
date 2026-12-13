fn main() {
    #[cfg(not(target_os = "android"))]
    {
        let path = std::env::var_os("SALUBRIS_DB_PATH")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| std::path::PathBuf::from("salubris.sqlite"));
        salubris_rust_slint::run_app(path).expect("Failed to run Salubris");
    }
}

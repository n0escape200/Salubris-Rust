mod app;
pub mod database;

slint::include_modules!();

pub use app::run_app;

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: slint::android::AndroidApp) {
    slint::android::init(app.clone()).expect("Failed to initialize Slint Android backend");
    let path = app
        .internal_data_path()
        .expect("Android app data directory is unavailable")
        .join("salubris.sqlite");
    run_app(path).expect("Failed to run Salubris");
}

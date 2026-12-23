// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#[cfg(not(dev))]
use std::env;
fn main() {
    #[cfg(not(dev))]
    {
        env::set_var("WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS", "--ignore-gpu-blocklist --enable-gpu-rasterization");
        #[cfg(not(target_os = "linux"))]
        if let Ok(exe_path) = env::current_exe() {
            // Get the directory containing the executable
            if let Some(exe_dir) = exe_path.parent() {
                // Set the current working directory to the exe's location
                if let Err(e) = env::set_current_dir(exe_dir) {
                    eprintln!("Failed to set working directory: {}", e);
                }
            }
        }
    }
    // Do not set WEBKIT_DISABLE_DMABUF_RENDERER or WEBKIT_DISABLE_COMPOSITING_MODE here: on
    // NVIDIA with WebKitGTK 2.54 the window only renders correctly with both left alone.
    // Users who need either workaround can still set it in the environment.
    // NVIDIA's driver on Wayland can crash at startup with DMA-BUF (Gdk "Error 71 (Protocol error)")
    // unless explicit sync is off. Mesa ignores this variable. Set it to 0 to keep explicit sync on.
    #[cfg(target_os = "linux")]
    if std::env::var_os("__NV_DISABLE_EXPLICIT_SYNC").is_none() {
        std::env::set_var("__NV_DISABLE_EXPLICIT_SYNC", "1");
    }
    wuwa_mod_manager_lib::run()
}

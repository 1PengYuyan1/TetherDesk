#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    #[cfg(target_os = "linux")]
    {
        // On Wayland + proprietary NVIDIA drivers (e.g. RTX 50 series on Ubuntu 24.04),
        // WebKitGTK's DMA-BUF renderer can cause black screens or Wayland protocol errors.
        // Default to disabling DMA-BUF only when an NVIDIA device is present and the user
        // has not explicitly overridden WEBKIT_DISABLE_DMABUF_RENDERER.
        if std::env::var_os("WEBKIT_DISABLE_DMABUF_RENDERER").is_none()
            && std::path::Path::new("/dev/nvidiactl").exists()
        {
            std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1");
        }
    }

    tether_desktop_lib::run();
}

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    #[cfg(target_os = "linux")]
    {
        // On Wayland + proprietary NVIDIA drivers (e.g. RTX 50 series on Ubuntu 24.04),
        // or headless / sandboxed Xvfb environments without /dev/dri GPU acceleration,
        // WebKitGTK's DMA-BUF renderer can cause black screens, Wayland protocol errors,
        // or immediate startup crashes. Disable DMA-BUF automatically in those cases
        // unless the user explicitly configured WEBKIT_DISABLE_DMABUF_RENDERER.
        if std::env::var_os("WEBKIT_DISABLE_DMABUF_RENDERER").is_none()
            && (std::path::Path::new("/dev/nvidiactl").exists()
                || !std::path::Path::new("/dev/dri").exists())
        {
            std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1");
        }
    }

    tether_desktop_lib::run();
}

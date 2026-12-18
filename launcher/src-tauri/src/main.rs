// No console window on Windows release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    typex2_launcher_lib::run_player_if_asked();
    // WebKitGTK 2.52+ on newer Mesa/X11 can paint a blank background with hardware GL.
    // Force software GL for the webview unless already configured; child x2-player
    // processes strip it when X2_LAUNCHER_SW_GL is set.
    #[cfg(target_os = "linux")]
    if std::env::var_os("LIBGL_ALWAYS_SOFTWARE").is_none() {
        unsafe {
            std::env::set_var("LIBGL_ALWAYS_SOFTWARE", "1");
            std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1");
            std::env::set_var("X2_LAUNCHER_SW_GL", "1");
        }
    }
    typex2_launcher_lib::run()
}

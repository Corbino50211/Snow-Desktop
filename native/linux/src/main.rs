mod chores;
mod hyprland;
mod kwin;
mod light;
mod log;
mod niri;
mod prefs;
mod render;
mod screen;
mod snow;
mod source;
mod sway;
mod tray;
mod windows;

fn main() {
    if std::env::args().any(|arg| arg == "--version") { println!("Snow Desktop {}", env!("CARGO_PKG_VERSION")); return; }
    if std::env::var_os("WAYLAND_DISPLAY").is_none() { eprintln!("Snow Desktop requires a Plasma 6 Wayland session. Choose Plasma (Wayland) on the login screen."); std::process::exit(1); }
    if let Err(error) = snow::run() {
        log!("failed: {error}");
        eprintln!("Snow Desktop couldn't start: {error}");
        std::process::exit(1);
    }
}

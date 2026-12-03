// Windows: no console window next to the app.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

fn main() -> iced::Result {
    // The desktop hands koko:// links to the app; the CLI performs them.
    if let Some(url) = std::env::args().nth(1) {
        if url.starts_with("koko://") {
            let status = std::process::Command::new("koko")
                .args(["uri", &url])
                .status();
            return match status {
                Ok(s) if s.success() => Ok(()),
                _ => {
                    eprintln!("could not handle {url}: is the koko CLI installed?");
                    std::process::exit(1);
                }
            };
        }
    }
    koko_ui::run()
}

#[cfg(target_os = "macos")]
mod firmware;
#[cfg(target_os = "macos")]
mod mac;

#[cfg(target_os = "macos")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    mac::run()
}

#[cfg(not(target_os = "macos"))]
fn main() {
    eprintln!("Venus Run is a macOS app.");
}

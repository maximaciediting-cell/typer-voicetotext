use anyhow::Result;
use enigo::{Direction, Enigo, Key, Keyboard, Settings};

pub fn get_focused_app() -> Option<String> {
    let output = std::process::Command::new("osascript")
        .arg("-e")
        .arg("tell application \"System Events\" to get name of first process where it is frontmost")
        .output()
        .ok()?;
    let name = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if name.is_empty() { None } else { Some(name) }
}

// Returns whether the app has Accessibility permission (required for keystroke injection).
pub fn is_accessibility_trusted() -> bool {
    #[link(name = "ApplicationServices", kind = "framework")]
    extern "C" {
        fn AXIsProcessTrusted() -> bool;
    }
    unsafe { AXIsProcessTrusted() }
}

pub fn open_accessibility_settings() {
    let _ = std::process::Command::new("open")
        .arg("x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility")
        .spawn();
}

pub fn inject(text: &str, target_app: Option<&str>) -> Result<()> {
    let mut clipboard = arboard::Clipboard::new()?;
    clipboard.set_text(text.to_string())?;

    std::thread::sleep(std::time::Duration::from_millis(80));

    if let Some(app) = target_app {
        std::process::Command::new("osascript")
            .arg("-e")
            .arg(format!("tell application \"{app}\" to activate"))
            .output()?;
        std::thread::sleep(std::time::Duration::from_millis(150));
    }

    let mut enigo = Enigo::new(&Settings::default())?;
    enigo.key(Key::Meta, Direction::Press)?;
    enigo.key(Key::Unicode('v'), Direction::Click)?;
    enigo.key(Key::Meta, Direction::Release)?;

    Ok(())
}

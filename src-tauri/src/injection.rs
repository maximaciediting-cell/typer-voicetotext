use anyhow::Result;
use enigo::{Direction, Enigo, Key, Keyboard, Settings};

/// Returns the name of the currently focused macOS app (e.g. "Slack")
pub fn get_focused_app() -> Option<String> {
    let output = std::process::Command::new("osascript")
        .arg("-e")
        .arg("tell application \"System Events\" to get name of first process where it is frontmost")
        .output()
        .ok()?;
    let name = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if name.is_empty() { None } else { Some(name) }
}

fn activate_app(app_name: &str) -> Result<()> {
    std::process::Command::new("osascript")
        .arg("-e")
        .arg(format!("tell application \"{app_name}\" to activate"))
        .output()?;
    Ok(())
}

pub fn inject(text: &str, target_app: Option<&str>) -> Result<()> {
    let mut clipboard = arboard::Clipboard::new()?;
    clipboard.set_text(text.to_string())?;

    std::thread::sleep(std::time::Duration::from_millis(80));

    if let Some(app) = target_app {
        activate_app(app)?;
        std::thread::sleep(std::time::Duration::from_millis(150));
    }

    let mut enigo = Enigo::new(&Settings::default())?;
    enigo.key(Key::Meta, Direction::Press)?;
    enigo.key(Key::Unicode('v'), Direction::Click)?;
    enigo.key(Key::Meta, Direction::Release)?;

    Ok(())
}

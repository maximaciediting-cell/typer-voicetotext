use keyring::Entry;

const SERVICE: &str = "com.typr.app";

pub fn set_groq_key(key: &str) -> anyhow::Result<()> {
    Entry::new(SERVICE, "groq_api_key")?.set_password(key)?;
    Ok(())
}

pub fn get_groq_key() -> Option<String> {
    Entry::new(SERVICE, "groq_api_key")
        .ok()?
        .get_password()
        .ok()
        .filter(|s| !s.is_empty())
}

pub fn delete_groq_key() -> anyhow::Result<()> {
    let entry = Entry::new(SERVICE, "groq_api_key")?;
    let _ = entry.delete_credential().or_else(|_| entry.delete_password());
    Ok(())
}

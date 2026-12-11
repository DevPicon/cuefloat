use std::process::Command;

pub const DOMAIN: &str = "dev.picon.kuromaku";
const PROTECTION_KEY: &str = "ContentProtection";

pub fn read(domain: &str, key: &str) -> Option<String> {
    let output = Command::new("/usr/bin/defaults")
        .args(["read", domain, key])
        .output()
        .ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

pub fn protection(domain: &str) -> bool {
    read(domain, PROTECTION_KEY).as_deref() != Some("0")
}

pub fn save_protection(domain: &str, enabled: bool) -> bool {
    save_bool(domain, PROTECTION_KEY, enabled)
}

pub const MULTIPLE: &str = "AllowMultipleInstances";

pub fn multiple() -> bool {
    read(DOMAIN, MULTIPLE).as_deref() == Some("1")
}

pub fn save_bool(domain: &str, key: &str, enabled: bool) -> bool {
    Command::new("/usr/bin/defaults")
        .args([
            "write",
            domain,
            key,
            "-bool",
            if enabled { "true" } else { "false" },
        ])
        .status()
        .is_ok_and(|status| status.success())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn protection_defaults_on_and_remembers_both_choices() {
        let directory =
            std::env::temp_dir().join(format!("cuefloat-preferences-{}", std::process::id()));
        std::fs::create_dir(&directory).unwrap();
        let plist = directory.join("settings.plist");
        let domain = plist.to_str().unwrap();
        assert!(protection(domain));
        for enabled in [false, true] {
            assert!(save_protection(domain, enabled));
            assert_eq!(protection(domain), enabled);
        }
        std::fs::remove_file(plist).unwrap();
        std::fs::remove_dir(directory).unwrap();
    }
}

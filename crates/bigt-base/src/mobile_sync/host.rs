use std::path::Path;

/// `cloud` when running on a Bigt Cloud machine, `local` otherwise.
pub fn session_source() -> &'static str {
    if bigt_env::var_os("BIGT_CLOUD_ENV_SESSION").is_some()
        || bigt_env::var_os("BIGT_CLOUD_MACHINE").is_some()
        || bigt_env::var("BIGT_SERVER_NAME").as_deref() == Ok("bigt-cloud")
        || Path::new("/opt/bigt-cloud/ready").exists()
    {
        "cloud"
    } else {
        "local"
    }
}

pub(crate) fn host_name() -> Option<String> {
    bigt_env::var_os("HOSTNAME")
        .map(|value| value.to_string_lossy().into_owned())
        .or_else(|| match std::fs::read_to_string("/etc/hostname") {
            Ok(value) => Some(value),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
            Err(error) => {
                crate::logging::debug(&format!("Mobile hostname unavailable: {error}"));
                None
            }
        })
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

/// Presence and layout must use exactly the same machine identifier.
pub(crate) fn machine_name() -> String {
    host_name().unwrap_or_else(|| "computer".to_string())
}

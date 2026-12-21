//! Mapping from parsed CLI arguments to an initial process title.
//!
//! This logic depends on the clap `Args`/`Command` types defined in `cli`, so
//! it lives in the CLI layer. The low-level title-setting primitives it uses
//! (`compact_process_title`, `session_name`, `set_title`) live in the
//! `process_title` core module.

use crate::cli::args::{AmbientCommand, Args, Command};
use crate::process_title::{compact_process_title, session_name, set_title};

pub(crate) fn initial_title(args: &Args) -> String {
    match &args.command {
        Some(Command::Serve { .. }) => "bigt:server".to_string(),
        Some(Command::Acp) => "bigt acp".to_string(),
        Some(Command::Server { .. }) => "bigt server".to_string(),
        Some(Command::Connect) => "bigt:client".to_string(),
        #[cfg(unix)]
        Some(Command::ApiBridge { .. }) => "bigt api-bridge".to_string(),
        Some(Command::Run { .. }) => "bigt run".to_string(),
        Some(Command::Login { .. }) => "bigt login".to_string(),
        Some(Command::Account { .. }) => "bigt account".to_string(),
        Some(Command::Mobile { .. }) => "bigt mobile".to_string(),
        Some(Command::Mcp { .. }) => "bigt mcp".to_string(),
        Some(Command::Repl) => "bigt repl".to_string(),
        Some(Command::Update { .. }) => "bigt update".to_string(),
        Some(Command::Version { .. }) => "bigt version".to_string(),
        Some(Command::Usage { .. }) => "bigt usage".to_string(),
        Some(Command::Telemetry(_)) => "bigt telemetry".to_string(),
        Some(Command::SelfDev { .. }) => "bigt:selfdev".to_string(),
        Some(Command::Debug { .. }) => "bigt debug".to_string(),
        Some(Command::Auth(_)) => "bigt auth".to_string(),
        Some(Command::Provider(_)) => "bigt provider".to_string(),
        Some(Command::Memory(_)) => "bigt memory".to_string(),
        Some(Command::Session(_)) => "bigt session".to_string(),
        Some(Command::Ambient(subcommand)) => match subcommand {
            AmbientCommand::RunVisible => "bigt ambient visible".to_string(),
            _ => "bigt ambient".to_string(),
        },
        Some(Command::Cloud(_)) => "bigt cloud".to_string(),
        Some(Command::Pair { .. }) => "bigt pair".to_string(),
        Some(Command::Permissions) => "bigt permissions".to_string(),
        Some(Command::Transcript { .. }) => "bigt transcript".to_string(),
        Some(Command::Companion { .. }) => "bigt companion".to_string(),
        Some(Command::Dictate { .. }) => "bigt dictate".to_string(),
        Some(Command::SetupHotkey {
            listen_macos_hotkey,
            notify_cli_launch,
            listen_windows_hotkey,
            uninstall,
        }) => {
            if *listen_macos_hotkey || *listen_windows_hotkey {
                "bigt hotkey listener".to_string()
            } else if notify_cli_launch.is_some() {
                "bigt shortcut reminder".to_string()
            } else if *uninstall {
                "bigt hotkey uninstall".to_string()
            } else {
                "bigt hotkey setup".to_string()
            }
        }
        Some(Command::Browser { .. }) => "bigt browser".to_string(),
        Some(Command::Replay { .. }) => "bigt replay".to_string(),
        Some(Command::Model(_)) => "bigt model".to_string(),
        Some(Command::ProviderTestCoverage { .. }) => "bigt provider-test-coverage".to_string(),
        Some(Command::ProviderDoctor { .. }) => "bigt provider-doctor".to_string(),
        Some(Command::AuthTest { .. }) => "bigt auth-test".to_string(),
        Some(Command::Restart { .. }) => "bigt restart".to_string(),
        // A brief probe must not look like a running status item to other launchers.
        Some(Command::Menubar { ensure: true, .. }) => "bigt menubar --ensure".to_string(),
        Some(Command::Menubar { .. }) => "bigt menubar".to_string(),
        Some(Command::SetupLauncher) => "bigt setup-launcher".to_string(),
        None => {
            if let Some(resume) = args.resume.as_deref().filter(|resume| !resume.is_empty()) {
                let prefix = if crate::cli::selfdev::client_selfdev_requested() {
                    "bigt:d:"
                } else {
                    "bigt:c:"
                };
                compact_process_title(prefix, Some(&session_name(resume)))
            } else if crate::cli::selfdev::client_selfdev_requested() {
                "bigt:selfdev".to_string()
            } else {
                "bigt:client".to_string()
            }
        }
    }
}

pub(crate) fn set_initial_title(args: &Args) {
    set_title(initial_title(args));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::lock_test_env;
    use clap::Parser;

    const SELFDEV_ENV: &str = bigt_selfdev_types::CLIENT_SELFDEV_ENV;

    fn with_selfdev_env_removed<T>(f: impl FnOnce() -> T) -> T {
        let _guard = lock_test_env();
        let previous = bigt_env::var_os(SELFDEV_ENV);
        crate::env::remove_var(SELFDEV_ENV);
        let result = f();
        if let Some(value) = previous {
            crate::env::set_var(SELFDEV_ENV, value);
        }
        result
    }

    #[test]
    fn initial_title_labels_server() {
        with_selfdev_env_removed(|| {
            let args = Args::parse_from(["bigt", "serve"]);
            assert_eq!(initial_title(&args), "bigt:server");
        });
    }

    #[test]
    fn initial_title_labels_resume_client_with_short_name() {
        with_selfdev_env_removed(|| {
            let args = Args::parse_from(["bigt", "--resume", "session_fox_123"]);
            assert_eq!(initial_title(&args), "bigt:c:fox");
        });
    }

    #[test]
    fn initial_title_labels_selfdev_command() {
        with_selfdev_env_removed(|| {
            let args = Args::parse_from(["bigt", "self-dev"]);
            assert_eq!(initial_title(&args), "bigt:selfdev");
        });
    }

    #[test]
    fn initial_title_labels_windows_hotkey_listener() {
        let args = Args::parse_from(["bigt", "setup-hotkey", "--listen-windows-hotkey"]);
        assert_eq!(initial_title(&args), "bigt hotkey listener");
    }

    #[test]
    fn initial_title_labels_hotkey_uninstall() {
        let args = Args::parse_from(["bigt", "setup-hotkey", "--uninstall"]);
        assert_eq!(initial_title(&args), "bigt hotkey uninstall");
    }
}

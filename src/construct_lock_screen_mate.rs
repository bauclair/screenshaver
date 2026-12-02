//! Per-user registration of the native MATE screensaver theme.
//!
//! The approved executable must be installed separately by the package or
//! installer. This module never elevates privileges, changes MATE's selected
//! theme, or replaces MATE's authentication mechanism.

use std::fs;
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

const MATE_SCREENSAVER: &str = "/usr/bin/mate-screensaver";
const TRUSTED_PRESENTER: &str = "/usr/libexec/mate-screensaver/screenshaver";
const LEGACY_PRESENTER: &str = "/usr/lib/mate-screensaver/mate-screensaver/screenshaver";
const THEME_FILENAME: &str = "screenshaver-mate.desktop";

#[derive(Debug, Clone)]
pub struct MateLockConfigurationStatus {
    pub mate_screensaver_available: bool,
    pub trusted_presenter_installed: bool,
    pub saver_desktop_registered: bool,
}

impl MateLockConfigurationStatus {
    pub fn ready_for_runtime(&self) -> bool {
        self.mate_screensaver_available
            && self.trusted_presenter_installed
            && self.saver_desktop_registered
    }
}

// The privileged launcher is installed by packaging, not by this module.
// Verify the two essential production contract lines before advertising readiness.
fn trusted_presenter_ready() -> bool {
    let path = Path::new(TRUSTED_PRESENTER);
    if !is_executable(path) {
        return false;
    }
    let Ok(contents) = fs::read_to_string(path) else {
        return false;
    };
    contents.lines().any(|line| line.trim() == "export SCREENSHAVER_MATE_PRESENTATION=1")
        && contents.lines().any(|line| line.trim() == "exec /usr/local/bin/screenshaver")
}

fn theme_entry_for(presenter: &str) -> String {
    format!(
        "[Desktop Entry]\n\
Name=Screenshaver\n\
Comment=Screenshaver shader presentation for the native MATE screensaver\n\
Exec={presenter}\n\
TryExec={presenter}\n\
StartupNotify=false\n\
Terminal=false\n\
Type=Application\n\
Categories=Screensaver;\n\
OnlyShowIn=MATE;\n"
    )
}

fn theme_entry() -> String {
    theme_entry_for(TRUSTED_PRESENTER)
}

fn theme_path() -> Result<PathBuf, String> {
    let data_home = match std::env::var_os("XDG_DATA_HOME") {
        Some(value) => {
            let path = PathBuf::from(value);
            if !path.is_absolute() {
                return Err(crate::manage_localization::runtime_text_or_factory_english("mate.theme.data_home"));
            }
            path
        }
        None => {
            let home = PathBuf::from(std::env::var_os("HOME")
                .ok_or_else(|| crate::manage_localization::runtime_text_or_factory_english("mate.theme.home_unset"))?);
            if !home.is_absolute() {
                return Err(crate::manage_localization::runtime_text_or_factory_english("mate.theme.home_path"));
            }
            home.join(".local/share")
        }
    };
    Ok(data_home.join("applications/screensavers").join(THEME_FILENAME))
}

fn is_executable(path: &Path) -> bool {
    fs::metadata(path)
        .map(|metadata| metadata.is_file() && metadata.permissions().mode() & 0o111 != 0)
        .unwrap_or(false)
}

pub fn inspect() -> Result<MateLockConfigurationStatus, String> {
    let theme = theme_path()?;
    Ok(MateLockConfigurationStatus {
        mate_screensaver_available: is_executable(Path::new(MATE_SCREENSAVER)),
        trusted_presenter_installed: trusted_presenter_ready(),
        saver_desktop_registered: fs::read_to_string(&theme)
            .map(|contents| contents == theme_entry())
            .unwrap_or(false),
    })
}

/// Register the theme without selecting it. A separate runtime integration
/// must manage temporary selection and restoration before production use.
pub fn configure_user() -> Result<MateLockConfigurationStatus, String> {
    if !is_executable(Path::new(MATE_SCREENSAVER)) {
        return Err(crate::manage_localization::format_named_parameters(&crate::manage_localization::runtime_text_or_factory_english("mate.theme.screensaver"), &[("path", MATE_SCREENSAVER)]));
    }
    if !trusted_presenter_ready() {
        return Err(crate::manage_localization::format_named_parameters(&crate::manage_localization::runtime_text_or_factory_english("mate.theme.presenter"), &[("path", TRUSTED_PRESENTER)]));
    }

    let destination = theme_path()?;
    let expected = theme_entry();
    match fs::read_to_string(&destination) {
        Ok(existing) if existing == expected => return inspect(),
        Ok(existing) if existing == theme_entry_for(LEGACY_PRESENTER) => {
            // Upgrade only the exact previous Screenshaver-generated entry.
            // Never follow or replace a symlink, or rewrite a customized theme.
            let metadata = fs::symlink_metadata(&destination)
                .map_err(|error| crate::manage_localization::format_named_parameters(&crate::manage_localization::runtime_text_or_factory_english("mate.theme.inspect"), &[("path", &destination.display().to_string()), ("error", &error.to_string())]))?;
            if !metadata.file_type().is_file() {
                return Err(crate::manage_localization::format_named_parameters(&crate::manage_localization::runtime_text_or_factory_english("mate.theme.nonregular"), &[("path", &destination.display().to_string())]));
            }
            // Recheck immediately before replacement to avoid overwriting a
            // file changed since the first read.
            if fs::read_to_string(&destination).ok().as_deref()
                != Some(existing.as_str())
            {
                return Err(crate::manage_localization::format_named_parameters(&crate::manage_localization::runtime_text_or_factory_english("mate.theme.changed_path"), &[("path", &destination.display().to_string())]));
            }
            let parent = destination.parent().ok_or_else(|| crate::manage_localization::runtime_text_or_factory_english("mate.theme.invalid_destination"))?;
            let (temp_path, mut temp_file) = (0..100)
                .find_map(|attempt| {
                    let path = parent.join(format!(
                        ".screenshaver-mate.desktop.{}.{}.tmp",
                        std::process::id(), attempt
                    ));
                    match fs::OpenOptions::new().write(true).create_new(true).open(&path) {
                        Ok(file) => Some(Ok((path, file))),
                        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => None,
                        Err(error) => Some(Err(crate::manage_localization::format_named_parameters(&crate::manage_localization::runtime_text_or_factory_english("mate.theme.create_migration"), &[("error", &error.to_string())]))),
                    }
                })
                .ok_or_else(|| crate::manage_localization::runtime_text_or_factory_english("mate.theme.allocate"))??;
            let result = (|| -> Result<(), String> {
                temp_file.write_all(expected.as_bytes())
                    .and_then(|_| temp_file.sync_all())
                    .map_err(|error| crate::manage_localization::format_named_parameters(&crate::manage_localization::runtime_text_or_factory_english("mate.theme.write_migration"), &[("error", &error.to_string())]))?;
                // Preserve the original theme file permissions.
                fs::set_permissions(&temp_path, metadata.permissions())
                    .map_err(|error| crate::manage_localization::format_named_parameters(&crate::manage_localization::runtime_text_or_factory_english("mate.theme.permissions"), &[("error", &error.to_string())]))?;
                if fs::symlink_metadata(&destination).map(|m| !m.file_type().is_file()).unwrap_or(true)
                    || fs::read_to_string(&destination).ok().as_deref() != Some(existing.as_str())
                {
                    return Err(crate::manage_localization::runtime_text_or_factory_english("mate.theme.changed"));
                }
                fs::rename(&temp_path, &destination)
                    .map_err(|error| crate::manage_localization::format_named_parameters(&crate::manage_localization::runtime_text_or_factory_english("mate.theme.install"), &[("error", &error.to_string())]))
            })();
            if result.is_err() { let _ = fs::remove_file(&temp_path); }
            result?;
            let status = inspect()?;
            if !status.ready_for_runtime() {
                return Err(crate::manage_localization::format_named_parameters(&crate::manage_localization::runtime_text_or_factory_english("mate.theme.verify_migration"), &[("status", &format!("{status:?}"))]));
            }
            return Ok(status);
        }
        Ok(_) => return Err(crate::manage_localization::format_named_parameters(&crate::manage_localization::runtime_text_or_factory_english("mate.theme.different_theme"), &[("path", &destination.display().to_string())])),
        Err(error) if error.kind() != std::io::ErrorKind::NotFound => {
            return Err(crate::manage_localization::format_named_parameters(&crate::manage_localization::runtime_text_or_factory_english("mate.theme.inspect"), &[("path", &destination.display().to_string()), ("error", &error.to_string())]));
        }
        Err(_) => {}
    }

    let parent = destination.parent().ok_or_else(|| crate::manage_localization::runtime_text_or_factory_english("mate.theme.invalid_destination"))?;
    fs::create_dir_all(parent)
        .map_err(|error| crate::manage_localization::format_named_parameters(&crate::manage_localization::runtime_text_or_factory_english("mate.theme.create"), &[("path", &parent.display().to_string()), ("error", &error.to_string())]))?;

    // create_new prevents overwriting a theme created by another process.
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&destination)
        .map_err(|error| crate::manage_localization::format_named_parameters(&crate::manage_localization::runtime_text_or_factory_english("mate.theme.create"), &[("path", &destination.display().to_string()), ("error", &error.to_string())]))?;
    if let Err(error) = file.write_all(expected.as_bytes()).and_then(|_| file.sync_all()) {
        let _ = fs::remove_file(&destination);
        return Err(crate::manage_localization::format_named_parameters(&crate::manage_localization::runtime_text_or_factory_english("mate.theme.write"), &[("path", &destination.display().to_string()), ("error", &error.to_string())]));
    }

    let status = inspect()?;
    if !status.ready_for_runtime() {
        return Err(crate::manage_localization::format_named_parameters(&crate::manage_localization::runtime_text_or_factory_english("mate.theme.verify_registration"), &[("status", &format!("{status:?}"))]));
    }
    Ok(status)
}

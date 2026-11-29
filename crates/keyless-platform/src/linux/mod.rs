//! Linux backend: X11 and Wayland alike, since it works below the display server.

mod blocker;
mod device;
mod keys;
mod session;

pub mod autostart;
pub mod desktop;
pub mod instance;
pub mod layout;
pub mod notice;

/// Keyless doesn't go online on Linux: the `.deb` gets updates from the apt repository,
/// and AppImage users download new versions themselves.
pub mod update {
    use crate::{Error, UpdateChannel};

    pub fn channel() -> UpdateChannel {
        let packaged = std::env::var_os("APPIMAGE").is_none()
            && std::env::current_exe().is_ok_and(|exe| exe.starts_with("/usr/"));
        if packaged { UpdateChannel::SystemPackages } else { UpdateChannel::DownloadPage }
    }
    pub fn download(_url: &str, _user_agent: &str) -> Result<Vec<u8>, Error> {
        Err(Error::Unsupported)
    }
}

pub use blocker::Blocker;

/// File name for this app's files: `keyless`, or `keyless-dev` for debug builds.
fn app_id() -> String {
    keyless_core::APP_NAME.to_lowercase().replace(' ', "-")
}

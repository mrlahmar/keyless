//! Update support: how this copy was installed, and HTTPS downloads through WinHTTP,
//! Windows' own HTTP stack. It uses the system's certificates and proxy settings, so
//! Keyless needs no TLS library of its own. Only called when the user checks for updates.

use std::ffi::c_void;

use windows::Win32::Networking::WinHttp::{
    INTERNET_DEFAULT_HTTPS_PORT, WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, WINHTTP_FLAG_SECURE,
    WINHTTP_QUERY_FLAG_NUMBER, WINHTTP_QUERY_STATUS_CODE, WinHttpCloseHandle, WinHttpConnect, WinHttpOpen,
    WinHttpOpenRequest, WinHttpQueryHeaders, WinHttpReadData, WinHttpReceiveResponse, WinHttpSendRequest,
    WinHttpSetTimeouts,
};
use windows::core::{HSTRING, PCWSTR, w};

use crate::{Error, UpdateChannel};

/// Per step (name lookup, connecting, sending, each wait for data).
const TIMEOUT_MS: i32 = 30_000;
/// Far above the installer's size; stops a runaway download.
const MAX_SIZE: usize = 100 * 1024 * 1024;

/// The installer puts its uninstaller next to `keyless.exe`; the portable zip has none.
pub fn channel() -> UpdateChannel {
    let installed = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|dir| dir.join("unins000.exe").is_file()))
        .unwrap_or(false);
    if installed { UpdateChannel::Installer } else { UpdateChannel::Portable }
}

/// Downloads `url` (HTTPS only), following redirects. Blocks: call it off the UI thread.
pub fn download(url: &str, user_agent: &str) -> Result<Vec<u8>, Error> {
    let rest = url.strip_prefix("https://").ok_or_else(|| Error::Os("only HTTPS downloads".into()))?;
    let (host, path) = match rest.split_once('/') {
        Some((host, path)) => (host, format!("/{path}")),
        None => (rest, "/".to_owned()),
    };
    // SAFETY: every handle is checked before use and closed by `Handle` after its children
    // (declared later, so dropped first). Strings outlive the calls that read them, and
    // the buffers passed for writing are as large as stated.
    unsafe {
        let session = Handle::new(WinHttpOpen(
            &HSTRING::from(user_agent),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            PCWSTR::null(),
            PCWSTR::null(),
            0,
        ))?;
        WinHttpSetTimeouts(session.0, TIMEOUT_MS, TIMEOUT_MS, TIMEOUT_MS, TIMEOUT_MS).map_err(os)?;
        let connection =
            Handle::new(WinHttpConnect(session.0, &HSTRING::from(host), INTERNET_DEFAULT_HTTPS_PORT, 0))?;
        let request = Handle::new(WinHttpOpenRequest(
            connection.0,
            w!("GET"),
            &HSTRING::from(path.as_str()),
            PCWSTR::null(),
            PCWSTR::null(),
            std::ptr::null(),
            WINHTTP_FLAG_SECURE,
        ))?;
        WinHttpSendRequest(request.0, None, None, 0, 0, 0).map_err(os)?;
        WinHttpReceiveResponse(request.0, std::ptr::null_mut()).map_err(os)?;

        let mut status = 0u32;
        let mut size = size_of::<u32>() as u32;
        WinHttpQueryHeaders(
            request.0,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            PCWSTR::null(),
            Some((&raw mut status).cast()),
            &mut size,
            std::ptr::null_mut(),
        )
        .map_err(os)?;
        if status != 200 {
            return Err(Error::Os(format!("HTTP status {status}")));
        }

        let mut body = Vec::new();
        let mut buffer = vec![0u8; 64 * 1024];
        loop {
            let mut read = 0u32;
            WinHttpReadData(request.0, buffer.as_mut_ptr().cast(), buffer.len() as u32, &mut read)
                .map_err(os)?;
            if read == 0 {
                return Ok(body);
            }
            body.extend_from_slice(&buffer[..read as usize]);
            if body.len() > MAX_SIZE {
                return Err(Error::Os("download too large".into()));
            }
        }
    }
}

fn os(error: windows::core::Error) -> Error {
    Error::Os(error.message())
}

/// A WinHTTP handle, closed when dropped.
struct Handle(*mut c_void);

impl Handle {
    fn new(handle: *mut c_void) -> Result<Self, Error> {
        if handle.is_null() {
            Err(Error::Os(std::io::Error::last_os_error().to_string()))
        } else {
            Ok(Self(handle))
        }
    }
}

impl Drop for Handle {
    fn drop(&mut self) {
        // SAFETY: a valid handle from WinHTTP, closed once.
        let _ = unsafe { WinHttpCloseHandle(self.0) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Goes online: `cargo test -p keyless-platform -- --ignored`.
    #[test]
    #[ignore = "needs the network"]
    fn downloads_and_verifies_the_latest_installer() {
        use keyless_core::update::{find_update, installer_name, matches_checksum, releases_api_url};
        let list = download(&releases_api_url(), "Keyless-test").unwrap();
        let update = find_update(&String::from_utf8(list).unwrap(), "0.0.1").unwrap().unwrap();
        // Release assets redirect to GitHub's file storage.
        let sums = String::from_utf8(download(&update.checksums.unwrap(), "Keyless-test").unwrap()).unwrap();
        let installer = download(&update.installer.unwrap(), "Keyless-test").unwrap();
        assert!(matches_checksum(&installer, &sums, &installer_name(&update.version)));
        assert!(!matches_checksum(&installer[1..], &sums, &installer_name(&update.version)));
        assert!(download("http://github.com/", "Keyless-test").is_err());
    }
}

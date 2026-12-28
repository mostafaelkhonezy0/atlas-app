//! A secret kept for this Windows account alone (DPAPI): Windows encrypts it with the account's own key, so a copy of the settings
//! file, another account, or the same file on another PC cannot read it back. What reaches the disk is never the secret itself.
//!
//! Only two calls, and both are the same shape: a byte count and a pointer Windows gives and Windows frees.

use std::ffi::c_void;

/// A Windows blob: how many bytes, and where they are (freed with `LocalFree`).
#[repr(C)]
struct Blob {
    cb_data: u32,
    pb_data: *mut u8,
}

#[link(name = "crypt32")]
unsafe extern "system" {
    fn CryptProtectData(
        data_in: *const Blob,
        description: *const u16,
        entropy: *const Blob,
        reserved: *const c_void,
        prompt: *const c_void,
        flags: u32,
        data_out: *mut Blob,
    ) -> i32;
    fn CryptUnprotectData(
        data_in: *const Blob,
        description: *mut *mut u16,
        entropy: *const Blob,
        reserved: *const c_void,
        prompt: *const c_void,
        flags: u32,
        data_out: *mut Blob,
    ) -> i32;
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn LocalFree(mem: *mut c_void) -> *mut c_void;
}

/// Never ask the user: the app has its own window for the question, and this runs on a worker thread.
const CRYPTPROTECT_UI_FORBIDDEN: u32 = 0x1;

/// `plain` encrypted for this account.
pub fn protect(plain: &[u8]) -> anyhow::Result<Vec<u8>> {
    anyhow::ensure!(!plain.is_empty(), "there is nothing to keep");
    let data_in = Blob { cb_data: plain.len() as u32, pb_data: plain.as_ptr() as *mut u8 };
    let mut out = Blob { cb_data: 0, pb_data: std::ptr::null_mut() };
    let ok = unsafe {
        CryptProtectData(&data_in, std::ptr::null(), std::ptr::null(), std::ptr::null(), std::ptr::null(), CRYPTPROTECT_UI_FORBIDDEN, &mut out)
    };
    anyhow::ensure!(ok != 0, "Windows could not keep the secret: {}", std::io::Error::last_os_error());
    let bytes = unsafe { std::slice::from_raw_parts(out.pb_data, out.cb_data as usize) }.to_vec();
    unsafe {
        LocalFree(out.pb_data as *mut c_void);
    }
    Ok(bytes)
}

/// The secret back, or an error when the blob was written by another account or on another PC.
pub fn unprotect(blob: &[u8]) -> anyhow::Result<Vec<u8>> {
    anyhow::ensure!(!blob.is_empty(), "there is nothing to read");
    let data_in = Blob { cb_data: blob.len() as u32, pb_data: blob.as_ptr() as *mut u8 };
    let mut out = Blob { cb_data: 0, pb_data: std::ptr::null_mut() };
    let ok = unsafe {
        CryptUnprotectData(&data_in, std::ptr::null_mut(), std::ptr::null(), std::ptr::null(), std::ptr::null(), CRYPTPROTECT_UI_FORBIDDEN, &mut out)
    };
    anyhow::ensure!(ok != 0, "this Windows account cannot read the secret: {}", std::io::Error::last_os_error());
    let bytes = unsafe { std::slice::from_raw_parts(out.pb_data, out.cb_data as usize) }.to_vec();
    unsafe {
        LocalFree(out.pb_data as *mut c_void);
    }
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What was kept comes back, and the bytes on disk are not the secret.
    #[test]
    fn a_secret_comes_back_and_is_not_written_as_itself() {
        let plain = b"AIzaSy-not-a-real-key-0123456789";
        let kept = protect(plain).expect("Windows keeps it for this account");
        assert_ne!(&kept[..], &plain[..], "the file does not hold the secret");
        assert_eq!(unprotect(&kept).expect("and reads it back"), plain);
    }
}

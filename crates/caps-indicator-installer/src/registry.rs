//! Registry helpers. Errors are Win32 error codes.

use std::ffi::c_void;
use windows::core::PCWSTR;
use windows::Win32::Foundation::WIN32_ERROR;
use windows::Win32::System::Registry::{
    RegDeleteKeyValueW, RegDeleteTreeW, RegGetValueW, RegSetKeyValueW, HKEY, REG_DWORD, REG_SZ,
    REG_VALUE_TYPE, RRF_RT_REG_SZ,
};

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn check(code: WIN32_ERROR) -> Result<(), u32> {
    if code.is_ok() {
        Ok(())
    } else {
        Err(code.0)
    }
}

/// Writes a value, creating the key when missing. No name is the default value.
fn set_value<T>(
    root: HKEY,
    subkey: &str,
    name: Option<&str>,
    kind: REG_VALUE_TYPE,
    data: &[T],
) -> Result<(), u32> {
    let subkey = wide(subkey);
    let name = name.map(wide);
    check(unsafe {
        RegSetKeyValueW(
            root,
            PCWSTR(subkey.as_ptr()),
            name.as_ref().map_or(PCWSTR::null(), |n| PCWSTR(n.as_ptr())),
            kind.0,
            Some(data.as_ptr() as *const c_void),
            std::mem::size_of_val(data) as u32,
        )
    })
}

pub fn set_reg_string(
    root: HKEY,
    subkey: &str,
    name: Option<&str>,
    value: &str,
) -> Result<(), u32> {
    set_value(root, subkey, name, REG_SZ, &wide(value))
}

pub fn set_reg_dword(root: HKEY, subkey: &str, name: &str, value: u32) -> Result<(), u32> {
    set_value(root, subkey, Some(name), REG_DWORD, &[value])
}

pub fn delete_reg_tree(root: HKEY, subkey: &str) -> Result<(), u32> {
    check(unsafe { RegDeleteTreeW(root, PCWSTR(wide(subkey).as_ptr())) })
}

pub fn delete_reg_value(root: HKEY, subkey: &str, name: &str) -> Result<(), u32> {
    check(unsafe {
        RegDeleteKeyValueW(
            root,
            PCWSTR(wide(subkey).as_ptr()),
            PCWSTR(wide(name).as_ptr()),
        )
    })
}

pub fn get_reg_string(root: HKEY, subkey: &str, name: &str) -> Result<String, u32> {
    let mut buf = [0u16; 512];
    let mut size = std::mem::size_of_val(&buf) as u32;
    check(unsafe {
        RegGetValueW(
            root,
            PCWSTR(wide(subkey).as_ptr()),
            PCWSTR(wide(name).as_ptr()),
            RRF_RT_REG_SZ,
            None,
            Some(buf.as_mut_ptr().cast()),
            Some(&mut size),
        )
    })?;
    let len = (size as usize / 2).saturating_sub(1);
    Ok(String::from_utf16_lossy(&buf[..len]))
}

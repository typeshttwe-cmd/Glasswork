//! Minimal HKCU/HKLM registry helpers (string and DWORD values).

use crate::{from_wide, pcwstr, wide, Res};
use windows::Win32::Foundation::ERROR_SUCCESS;
use windows::Win32::System::Registry::*;

pub use windows::Win32::System::Registry::{HKEY_CURRENT_USER as HKCU, HKEY_LOCAL_MACHINE as HKLM};

struct Key(HKEY);
impl Drop for Key {
    fn drop(&mut self) {
        unsafe {
            let _ = RegCloseKey(self.0);
        }
    }
}

fn open(root: HKEY, path: &str, write: bool) -> Res<Key> {
    let p = wide(path);
    let mut k = HKEY::default();
    unsafe {
        let r = if write {
            RegCreateKeyExW(
                root,
                pcwstr(&p),
                None,
                None,
                REG_OPTION_NON_VOLATILE,
                KEY_READ | KEY_WRITE,
                None,
                &mut k,
                None,
            )
        } else {
            RegOpenKeyExW(root, pcwstr(&p), None, KEY_READ, &mut k)
        };
        if r != ERROR_SUCCESS {
            return Err(format!("open {path}: error {}", r.0));
        }
    }
    Ok(Key(k))
}

fn query(root: HKEY, path: &str, name: &str) -> Option<(REG_VALUE_TYPE, Vec<u8>)> {
    let k = open(root, path, false).ok()?;
    let n = wide(name);
    let mut ty = REG_VALUE_TYPE::default();
    let mut len = 0u32;
    unsafe {
        if RegQueryValueExW(k.0, pcwstr(&n), None, Some(&mut ty), None, Some(&mut len))
            != ERROR_SUCCESS
        {
            return None;
        }
        let mut buf = vec![0u8; len as usize + 2];
        if RegQueryValueExW(
            k.0,
            pcwstr(&n),
            None,
            Some(&mut ty),
            Some(buf.as_mut_ptr()),
            Some(&mut len),
        ) != ERROR_SUCCESS
        {
            return None;
        }
        buf.truncate(len as usize);
        Some((ty, buf))
    }
}

fn bytes_to_string(b: &[u8]) -> String {
    let w: Vec<u16> = b
        .as_chunks::<2>()
        .0
        .iter()
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .collect();
    from_wide(&w)
}

pub fn get_string(root: HKEY, path: &str, name: &str) -> Option<String> {
    let (ty, b) = query(root, path, name)?;
    (ty == REG_SZ || ty == REG_EXPAND_SZ).then(|| bytes_to_string(&b))
}

pub fn get_dword(root: HKEY, path: &str, name: &str) -> Option<u32> {
    let (ty, b) = query(root, path, name)?;
    (ty == REG_DWORD && b.len() >= 4).then(|| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
}

pub fn set_string(root: HKEY, path: &str, name: &str, value: &str, expand: bool) -> Res<()> {
    let k = open(root, path, true)?;
    let n = wide(name);
    let v = wide(value);
    let bytes: &[u8] = unsafe { std::slice::from_raw_parts(v.as_ptr() as *const u8, v.len() * 2) };
    let ty = if expand { REG_EXPAND_SZ } else { REG_SZ };
    let r = unsafe { RegSetValueExW(k.0, pcwstr(&n), None, ty, Some(bytes)) };
    if r != ERROR_SUCCESS {
        return Err(format!("set {path}\\{name}: error {}", r.0));
    }
    Ok(())
}

pub fn set_dword(root: HKEY, path: &str, name: &str, value: u32) -> Res<()> {
    let k = open(root, path, true)?;
    let n = wide(name);
    let r = unsafe { RegSetValueExW(k.0, pcwstr(&n), None, REG_DWORD, Some(&value.to_le_bytes())) };
    if r != ERROR_SUCCESS {
        return Err(format!("set {path}\\{name}: error {}", r.0));
    }
    Ok(())
}

pub fn delete_value(root: HKEY, path: &str, name: &str) -> Res<()> {
    let k = open(root, path, true)?;
    let n = wide(name);
    let r = unsafe { RegDeleteValueW(k.0, pcwstr(&n)) };
    if r != ERROR_SUCCESS && r.0 != 2 {
        return Err(format!("delete {path}\\{name}: error {}", r.0));
    }
    Ok(())
}

pub fn get_qword(root: HKEY, path: &str, name: &str) -> Option<u64> {
    let (_, b) = query(root, path, name)?;
    (b.len() >= 8).then(|| u64::from_le_bytes(b[..8].try_into().unwrap()))
}

/// Names of the direct subkeys of a key.
pub fn subkeys(root: HKEY, path: &str) -> Vec<String> {
    use windows::Win32::System::Registry::RegEnumKeyExW;
    let Ok(k) = open(root, path, false) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    let mut i = 0u32;
    loop {
        let mut name = [0u16; 512];
        let mut len = name.len() as u32;
        let r = unsafe {
            RegEnumKeyExW(
                k.0,
                i,
                Some(windows::core::PWSTR(name.as_mut_ptr())),
                &mut len,
                None,
                None,
                None,
                None,
            )
        };
        if r != ERROR_SUCCESS {
            break;
        }
        out.push(String::from_utf16_lossy(&name[..len as usize]));
        i += 1;
    }
    out
}

/// Raw bytes of a REG_BINARY (or any) value.
pub fn get_binary(root: HKEY, path: &str, name: &str) -> Option<Vec<u8>> {
    query(root, path, name).map(|(_, b)| b)
}

//! The installed-apps list: the shell's AppsFolder, which contains every Start
//! menu entry, both classic desktop apps and Store/packaged apps, with the
//! names Windows shows. Each entry launches through `shell:AppsFolder\<id>`.

use crate::{expand_env, hstr, Ctx, Res};
use serde::Serialize;
use windows::Win32::Storage::EnhancedStorage::PKEY_Link_TargetParsingPath;
use windows::Win32::System::Com::{
    CoCreateInstance, CoTaskMemFree, CLSCTX_INPROC_SERVER, STGM_READ,
};
use windows::Win32::UI::Shell::*;

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AppEntry {
    pub name: String,
    /// The AppsFolder id (an AUMID or a known-folder relative path).
    pub id: String,
    /// The launch target, `shell:AppsFolder\<id>`.
    pub target: String,
    /// Lower-cased executable path, when the entry is a desktop shortcut.
    pub exe: Option<String>,
}

unsafe fn display_name(item: &IShellItem, sigdn: SIGDN) -> Option<String> {
    let p = item.GetDisplayName(sigdn).ok()?;
    let s = p.to_string().ok();
    CoTaskMemFree(Some(p.0 as _));
    s
}

pub fn list() -> Res<Vec<AppEntry>> {
    let mut out = Vec::new();
    unsafe {
        let folder: IShellItem =
            SHGetKnownFolderItem(&FOLDERID_AppsFolder, KF_FLAG_DEFAULT, None).ctx("AppsFolder")?;
        let en: IEnumShellItems = folder
            .BindToHandler(None, &BHID_EnumItems)
            .ctx("enum apps")?;
        loop {
            let mut items = [None];
            let mut fetched = 0u32;
            if en.Next(&mut items, Some(&mut fetched)).is_err() || fetched == 0 {
                break;
            }
            let Some(item) = items[0].take() else { break };
            let (Some(name), Some(id)) = (
                display_name(&item, SIGDN_NORMALDISPLAY),
                display_name(&item, SIGDN_PARENTRELATIVEPARSING),
            ) else {
                continue;
            };
            let exe = windows::core::Interface::cast::<IShellItem2>(&item)
                .ok()
                .and_then(|i2| i2.GetString(&PKEY_Link_TargetParsingPath).ok())
                .and_then(|p| {
                    let s = p.to_string().ok();
                    CoTaskMemFree(Some(p.0 as _));
                    s
                })
                .filter(|s| s.to_lowercase().ends_with(".exe"))
                .map(|s| expand_env(&s).to_lowercase());
            out.push(AppEntry {
                target: format!("shell:AppsFolder\\{id}"),
                name,
                id,
                exe,
            });
        }
    }
    out.sort_by_key(|a| a.name.to_lowercase());
    out.dedup_by(|a, b| a.id == b.id);
    Ok(out)
}

/// Resolves a `.lnk` shortcut to its target path.
pub fn resolve_shortcut(path: &str) -> Option<String> {
    use windows::core::Interface;
    use windows::Win32::System::Com::IPersistFile;
    unsafe {
        let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).ok()?;
        let pf: IPersistFile = link.cast().ok()?;
        pf.Load(&hstr(path), STGM_READ).ok()?;
        let mut buf = [0u16; 1024];
        link.GetPath(&mut buf, std::ptr::null_mut(), 0).ok()?;
        let s = crate::from_wide(&buf);
        (!s.is_empty()).then(|| expand_env(&s))
    }
}

/// What identifies a dock target among running windows.
#[derive(Debug, Clone, Default, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Identity {
    pub exe: Option<String>,
    pub aumid: Option<String>,
}

/// Works out the executable and/or AUMID a dock target corresponds to.
pub fn identity(target: &str, apps: &[AppEntry]) -> Identity {
    let t = expand_env(target);
    let lower = t.to_lowercase();
    if let Some(id) = t
        .strip_prefix("shell:AppsFolder\\")
        .or_else(|| t.strip_prefix("shell:appsfolder\\"))
    {
        let entry = apps.iter().find(|a| a.id.eq_ignore_ascii_case(id));
        return Identity {
            exe: entry.and_then(|e| e.exe.clone()),
            aumid: Some(id.to_string()),
        };
    }
    if lower.ends_with(".lnk") {
        let exe = resolve_shortcut(&t).map(|s| s.to_lowercase());
        return Identity { exe, aumid: None };
    }
    if lower.ends_with(".exe") {
        return Identity {
            exe: Some(lower),
            aumid: None,
        };
    }
    Identity::default()
}

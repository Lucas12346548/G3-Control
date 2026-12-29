//! Réglage automatique du soundboard : choix du micro et du casque, et micro par défaut de Windows.
//! Discord réglé sur « Par défaut » reçoit alors la voix et les sons sans rien toucher.
use crate::sound::{is_cable, is_cable_in, is_cable_out, is_virtual, names, Profile};
use std::ffi::c_void;
use windows::core::{w, Interface, IUnknown, GUID, HRESULT, HSTRING, PCWSTR};
use windows::Win32::Devices::FunctionDiscovery::PKEY_Device_FriendlyName;
use windows::Win32::Media::Audio::{*, Endpoints::IAudioEndpointVolume};
use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CoTaskMemFree, CLSCTX_ALL, COINIT_APARTMENTTHREADED, STGM_READ};
use windows::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_SZ};

unsafe fn enumerator() -> Option<IMMDeviceEnumerator> { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).ok() }
unsafe fn id_of(d: &IMMDevice) -> Option<HSTRING> {
    let p = d.GetId().ok()?;
    let id = p.to_hstring().ok();
    CoTaskMemFree(Some(p.0 as *const c_void));
    id
}
pub unsafe fn name_of(d: &IMMDevice) -> Option<String> {
    let store = d.OpenPropertyStore(STGM_READ).ok()?;
    let value = store.GetValue(&PKEY_Device_FriendlyName).ok()?;
    // Lecture directe de la chaîne (type VT_LPWSTR)
    let raw = &value.as_raw().Anonymous.Anonymous;
    if raw.vt != 31 || raw.Anonymous.pwszVal.is_null() { return None; }
    PCWSTR(raw.Anonymous.pwszVal).to_string().ok()
}
/// Noms des sorties ou des micros actifs. Seuls les noms sont lus : la bibliothèque audio, elle,
/// ouvrait chaque appareil pour essayer tous ses formats, ce qui figeait la fenêtre sur les vieux PC.
pub fn device_names(input: bool) -> Vec<String> {
    unsafe {
        // Sans effet si Windows est déjà prêt sur ce fil
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let Some(all) = enumerator().and_then(|e| e.EnumAudioEndpoints(if input { eCapture } else { eRender }, DEVICE_STATE_ACTIVE).ok()) else { return Vec::new() };
        (0..all.GetCount().unwrap_or(0)).filter_map(|i| all.Item(i).ok()).filter_map(|d| name_of(&d)).collect()
    }
}
fn default_device(flow: EDataFlow, role: ERole) -> Option<(HSTRING, String)> {
    unsafe {
        let d = enumerator()?.GetDefaultAudioEndpoint(flow, role).ok()?;
        Some((id_of(&d)?, name_of(&d)?))
    }
}
/// Empreinte des périphériques actifs et par défaut : elle change dès qu'on branche ou débranche.
/// Elle ne lit que les identifiants, sans ouvrir aucun périphérique.
pub fn signature() -> String {
    let mut s = String::new();
    unsafe {
        let Some(e) = enumerator() else { return s };
        for flow in [eRender, eCapture] {
            for role in [eConsole, eCommunications] {
                if let Some(id) = e.GetDefaultAudioEndpoint(flow, role).ok().and_then(|d| id_of(&d)) { s += &id.to_string_lossy(); }
                s.push('|');
            }
        }
        if let Ok(all) = e.EnumAudioEndpoints(eAll, DEVICE_STATE_ACTIVE) {
            for i in 0..all.GetCount().unwrap_or(0) {
                if let Some(id) = all.Item(i).ok().and_then(|d| id_of(&d)) { s += &id.to_string_lossy(); s.push(';'); }
            }
        }
    }
    s
}
/// Premier périphérique actif dont le nom convient
fn find(flow: EDataFlow, wanted: impl Fn(&str) -> bool) -> Option<HSTRING> {
    unsafe {
        let all = enumerator()?.EnumAudioEndpoints(flow, DEVICE_STATE_ACTIVE).ok()?;
        (0..all.GetCount().ok()?).filter_map(|i| all.Item(i).ok()).find(|d| name_of(d).map_or(false, |n| wanted(&n))).and_then(|d| id_of(&d))
    }
}
/// Vrai micro de l'utilisateur, pour le fader « Micro Windows » quand le câble est le micro par défaut
pub unsafe fn real_mic(saved: &str) -> Option<IMMDevice> {
    let e = enumerator()?;
    let d = e.GetDefaultAudioEndpoint(eCapture, eConsole).ok()?;
    if !name_of(&d).map_or(false, |n| is_virtual(&n)) { return Some(d); }
    let id = find(eCapture, |n| n == saved)?;
    e.GetDevice(&id).ok()
}

/// Change le périphérique par défaut (interface PolicyConfig de Windows, celle des réglages de son)
fn set_default(id: &HSTRING) -> bool {
    const CLIENT: GUID = GUID::from_u128(0x870af99c_171d_4f9e_af0d_e63df40c2bc9);
    const CONFIG: GUID = GUID::from_u128(0xf8679f50_850a_41cf_9c72_430f290290c8);
    type Set = unsafe extern "system" fn(*mut c_void, PCWSTR, u32) -> HRESULT;
    type Release = unsafe extern "system" fn(*mut c_void) -> u32;
    unsafe {
        let Ok(object) = CoCreateInstance::<_, IUnknown>(&CLIENT, None, CLSCTX_ALL) else { return false };
        let mut ptr: *mut c_void = std::ptr::null_mut();
        if object.query(&CONFIG, &mut ptr).is_err() || ptr.is_null() { return false; }
        let table = *(ptr as *const *const *const c_void);
        let set: Set = std::mem::transmute(*table.add(13));      // SetDefaultEndpoint
        let release: Release = std::mem::transmute(*table.add(2));
        let mut ok = true;
        for role in 0..3 { ok &= set(ptr, PCWSTR(id.as_ptr()), role).is_ok(); }
        release(ptr);
        ok
    }
}

/// « Démarrer avec Windows » est coché
pub fn autostart() -> bool {
    let mut size = 0u32;
    unsafe { RegGetValueW(HKEY_CURRENT_USER, w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run"), w!("G3Control"), RRF_RT_REG_SZ, None, None, Some(&mut size)).is_ok() }
}
fn first_real(list: &[String], preferred: Option<String>) -> String {
    preferred.filter(|n| !is_virtual(n) && list.contains(n))
        .or_else(|| list.iter().find(|n| !is_virtual(n) && n.contains("(G3)")).cloned())   // la table d'abord
        .or_else(|| list.iter().find(|n| !is_virtual(n)).cloned()).unwrap_or_default()
}

/// Câble à fond dans Windows : son entrée, sa sortie et le volume de G3 Control dans le mélangeur
pub fn full_volume(output: &str) {
    unsafe {
        let Some(e) = enumerator() else { return };
        for flow in [eRender, eCapture] {
            let Ok(all) = e.EnumAudioEndpoints(flow, DEVICE_STATE_ACTIVE) else { continue };
            for d in (0..all.GetCount().unwrap_or(0)).filter_map(|i| all.Item(i).ok()) {
                let Some(name) = name_of(&d) else { continue };
                if !(if flow == eRender { name == output && is_cable_in(&name) } else { is_cable_out(&name) }) { continue; }
                if let Ok(v) = d.Activate::<IAudioEndpointVolume>(CLSCTX_ALL, None) {
                    let _ = v.SetMasterVolumeLevelScalar(1.0, std::ptr::null());
                    let _ = v.SetMute(false, std::ptr::null());
                }
                if flow == eRender {
                    if let Ok(v) = d.Activate::<IAudioSessionManager2>(CLSCTX_ALL, None).and_then(|m| m.GetSimpleAudioVolume(None, 0)) {
                        let _ = v.SetMasterVolume(1.0, std::ptr::null());
                        let _ = v.SetMute(false, std::ptr::null());
                    }
                }
            }
        }
    }
}

/// Où Discord enregistre en ce moment : Some(true) le câble, Some(false) un micro directement,
/// None s'il n'enregistre rien (pas en vocal).
pub fn discord_input() -> Option<bool> {
    let mut found = None;
    unsafe {
        let all = enumerator()?.EnumAudioEndpoints(eCapture, DEVICE_STATE_ACTIVE).ok()?;
        for d in (0..all.GetCount().ok()?).filter_map(|i| all.Item(i).ok()) {
            let Ok(list) = d.Activate::<IAudioSessionManager2>(CLSCTX_ALL, None).and_then(|m| m.GetSessionEnumerator()) else { continue };
            let listening = (0..list.GetCount().unwrap_or(0)).filter_map(|i| list.GetSession(i).ok()).any(|c| {
                c.GetState() == Ok(AudioSessionStateActive)
                    && c.cast::<IAudioSessionControl2>().and_then(|c| c.GetProcessId()).ok()
                        .and_then(|pid| crate::engine::process_name(pid)).map_or(false, |p| p.0.to_lowercase().starts_with("discord"))
            });
            if listening {
                if name_of(&d).map_or(false, |n| is_cable_out(&n)) { return Some(true); }
                found = Some(false);
            }
        }
    }
    found
}

/// Une fois le câble présent : remplit ce qui est vide et rend le son au casque
pub fn prepare(p: &mut Profile) {
    if !p.discord_auto { return; }
    let outputs = names(false);
    if !outputs.iter().any(|n| is_cable_in(n)) { return; }
    crate::sound::use_cable(p, &outputs);
    if p.monitor_dev.is_empty() || is_virtual(&p.monitor_dev) {
        p.monitor_dev = first_real(&outputs, default_device(eRender, eConsole).map(|d| d.1));
    }
    if p.input.is_empty() || is_virtual(&p.input) {
        p.input = first_real(&names(true), default_device(eCapture, eConsole).map(|d| d.1));
        p.mic_on = !p.input.is_empty();
    }
    // Première fois avec le câble : la voix est mélangée et les sons s'entendent au casque
    if !p.auto_done && !p.input.is_empty() {
        (p.mic_on, p.monitor_on, p.auto_done) = (true, true, true);
    }
    // L'installation du câble le met souvent en sortie par défaut : on n'entendrait plus rien
    if [eConsole, eCommunications].into_iter().any(|r| default_device(eRender, r).map_or(false, |d| is_cable(&d.1))) {
        if let Some(id) = find(eRender, |n| n == p.monitor_dev) { set_default(&id); }
    }
}

/// Met le câble en micro par défaut tant que la voix y est mélangée, sinon rend le vrai micro.
/// Sans démarrage avec Windows, on ne touche à rien : Discord resterait muet après un redémarrage.
pub fn sync(p: &mut Profile, mic_running: bool) {
    let want = p.discord_auto && mic_running && autostart();
    if want && !p.wired {
        if let Some(id) = find(eCapture, is_cable_out) { p.wired = set_default(&id); }
    } else if !want && p.wired {
        restore(p);
    }
}
pub fn restore(p: &mut Profile) {
    if !p.wired { return; }
    // L'utilisateur a choisi un autre micro entre-temps : on le garde
    if default_device(eCapture, eConsole).map_or(false, |d| !is_cable(&d.1)) { p.wired = false; return; }
    let other = first_real(&names(true), None);
    let id = find(eCapture, |n| n == p.input).or_else(|| find(eCapture, |n| n == other));
    if let Some(id) = id { if set_default(&id) { p.wired = false; } }
}

#[cfg(test)]
mod tests {
    /// Les noms lus directement sont ceux que la bibliothèque audio retrouve et ouvre
    #[test]
    #[ignore]
    fn cartes_son() {
        for input in [false, true] {
            let names = super::device_names(input);
            println!("{} : {names:?}", if input { "micros" } else { "sorties" });
            assert!(!names.is_empty(), "aucune carte son sur la machine d'essai");
            for name in names { assert!(crate::sound::device(&name, input).is_some(), "{name} introuvable"); }
        }
    }
}

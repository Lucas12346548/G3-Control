//! Câble virtuel VB-CABLE (VB-Audio, donationware) : téléchargé depuis le site officiel à la demande.
use std::{fs, mem::size_of, os::windows::{fs::OpenOptionsExt, process::CommandExt}, path::{Path, PathBuf}, process::Command};
use windows::core::{w, HSTRING, PCWSTR};
use windows::Win32::Foundation::HWND;
use windows::Win32::Security::Cryptography::{CertGetNameStringW, CERT_NAME_SIMPLE_DISPLAY_TYPE};
use windows::Win32::Security::WinTrust::*;
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

const URL: &str = "https://download.vb-audio.com/Download_CABLE/VBCABLE_Driver_Pack46.zip";
const NO_WINDOW: u32 = 0x0800_0000;

/// Outil fourni avec Windows, appelé par son chemin complet et sans fenêtre noire
fn system(tool: &str) -> Command {
    let root = std::env::var_os("SystemRoot").unwrap_or("C:\\Windows".into());
    let mut c = Command::new(PathBuf::from(root).join("System32").join(tool));
    c.creation_flags(NO_WINDOW);
    c
}
fn succeeds(c: &mut Command) -> bool { c.status().map(|s| s.success()).unwrap_or(false) }

/// Nom du signataire, seulement si Windows juge la signature du fichier valide
fn signer(file: &Path) -> Option<String> {
    let path = HSTRING::from(file.as_os_str());
    let mut info = WINTRUST_FILE_INFO { cbStruct: size_of::<WINTRUST_FILE_INFO>() as u32, pcwszFilePath: PCWSTR(path.as_ptr()), ..Default::default() };
    unsafe {
        let mut data: WINTRUST_DATA = std::mem::zeroed();
        data.cbStruct = size_of::<WINTRUST_DATA>() as u32;
        data.dwUIChoice = WTD_UI_NONE;
        data.fdwRevocationChecks = WTD_REVOKE_NONE;
        data.dwUnionChoice = WTD_CHOICE_FILE;
        data.Anonymous.pFile = &mut info;
        data.dwStateAction = WTD_STATEACTION_VERIFY;
        let mut action = WINTRUST_ACTION_GENERIC_VERIFY_V2;
        let mut name = None;
        if WinVerifyTrust(HWND::default(), &mut action, &mut data as *mut _ as *mut _) == 0 {
            let provider = WTHelperProvDataFromStateData(data.hWVTStateData);
            let chain = if provider.is_null() { std::ptr::null_mut() } else { WTHelperGetProvSignerFromChain(provider, 0, false, 0) };
            let cert = if chain.is_null() { std::ptr::null_mut() } else { WTHelperGetProvCertFromChain(chain, 0) };
            if !cert.is_null() {
                let mut text = [0u16; 256];
                let n = CertGetNameStringW((*cert).pCert, CERT_NAME_SIMPLE_DISPLAY_TYPE, 0, None, Some(&mut text));
                if n > 1 { name = Some(String::from_utf16_lossy(&text[..n as usize - 1])); }
            }
        }
        data.dwStateAction = WTD_STATEACTION_CLOSE;
        WinVerifyTrust(HWND::default(), &mut action, &mut data as *mut _ as *mut _);
        name
    }
}
/// VB-CABLE est signé par son auteur, Vincent Burel
fn from_author(name: &str) -> bool { let n = name.to_uppercase(); n.contains("BUREL") && n.contains("VINCENT") }

/// Télécharge le paquet officiel et l'extrait ; renvoie son programme d'installation
fn fetch() -> Result<PathBuf, &'static str> {
    let dir = crate::sound::data_dir().join("vbcable");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).map_err(|_| "Impossible de créer le dossier de téléchargement")?;
    let zip = dir.join("vbcable.zip");
    if !succeeds(system("curl.exe").args(["-sS", "-L", "--fail", "--max-time", "180", "-o"]).arg(&zip).arg(URL)) {
        return Err("Téléchargement impossible. Vérifie Internet ou passe par vb-cable.com");
    }
    if !succeeds(system("tar.exe").arg("-xf").arg(&zip).arg("-C").arg(&dir)) { return Err("Archive VB-CABLE illisible. Passe par vb-cable.com"); }
    let setup = dir.join("VBCABLE_Setup_x64.exe");
    if !setup.exists() { return Err("Programme VB-CABLE introuvable. Passe par vb-cable.com"); }
    Ok(setup)
}

/// Ouvre le programme d'installation (Windows demande l'accord), après avoir vérifié qui l'a signé
pub fn install() -> Result<(), &'static str> {
    let setup = fetch()?;
    let dir = setup.parent().ok_or("Programme VB-CABLE introuvable. Passe par vb-cable.com")?;
    // Tant que ce fichier reste ouvert, personne ne peut le remplacer entre la vérification et le lancement
    let _lock = fs::OpenOptions::new().read(true).share_mode(1).open(&setup).map_err(|_| "Programme VB-CABLE illisible. Passe par vb-cable.com")?;
    if !signer(&setup).map_or(false, |n| from_author(&n)) { return Err("Signature de VB-CABLE refusée, rien n'a été lancé. Passe par vb-cable.com"); }
    let started = unsafe { ShellExecuteW(HWND::default(), w!("runas"), &HSTRING::from(setup.as_os_str()), PCWSTR::null(), &HSTRING::from(dir.as_os_str()), SW_SHOWNORMAL) };
    if started.0 as isize <= 32 { return Err("Installation de VB-CABLE annulée"); }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Sur un vrai Windows avec Internet : le vrai programme passe, tout le reste est refusé
    #[test]
    #[ignore]
    fn signature_du_cable() {
        let setup = fetch().unwrap();
        let name = signer(&setup).expect("vraie signature refusée");
        println!("signataire du câble : {name}");
        assert!(from_author(&name));
        // Un seul octet changé
        let mut bytes = fs::read(&setup).unwrap();
        let middle = bytes.len() / 2;
        bytes[middle] ^= 1;
        let altered = setup.with_file_name("modifie.exe");
        fs::write(&altered, bytes).unwrap();
        assert_eq!(signer(&altered), None);
        // Pas signé du tout
        assert_eq!(signer(&std::env::current_exe().unwrap()), None);
        // Bien signé, mais par quelqu'un d'autre
        let other = PathBuf::from(std::env::var_os("ProgramFiles").unwrap()).join("PowerShell\\7\\pwsh.exe");
        let name = signer(&other).expect("signature de PowerShell refusée");
        println!("autre signataire : {name}");
        assert!(!from_author(&name));
        // Le vrai chemin : le fichier reste verrouillé et Windows le lance quand même
        install().unwrap();
        std::thread::sleep(std::time::Duration::from_secs(3));
        assert!(succeeds(system("taskkill.exe").args(["/f", "/im", "VBCABLE_Setup_x64.exe"])), "le programme ne s'est pas lancé");
    }
}

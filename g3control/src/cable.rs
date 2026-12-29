//! Câble virtuel VB-CABLE (VB-Audio, donationware) : téléchargé depuis le site officiel à la demande.
use std::{fs, mem::size_of, os::windows::{fs::OpenOptionsExt, process::CommandExt}, path::{Path, PathBuf}, process::Command};
use windows::core::{w, HSTRING, PCWSTR};
use windows::Win32::Foundation::{CloseHandle, HWND};
use windows::Win32::Security::Cryptography::{CertGetNameStringW, CERT_NAME_SIMPLE_DISPLAY_TYPE};
use windows::Win32::Security::WinTrust::*;
use windows::Win32::System::Threading::{WaitForSingleObject, INFINITE};
use windows::Win32::UI::Shell::{ShellExecuteExW, SEE_MASK_NOASYNC, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW};
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

const PAGE: &str = "https://vb-audio.com/Cable/";
const FOLDER: &str = "https://download.vb-audio.com/Download_CABLE/";
/// Dernier paquet connu : sert si la page officielle ne répond pas
const KNOWN: u32 = 46;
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
/// VB-CABLE est signé par VB-Audio, c'est-à-dire par son auteur Vincent Burel
fn from_author(name: &str) -> bool { let n = name.to_uppercase(); n.contains("VB-AUDIO") || (n.contains("BUREL") && n.contains("VINCENT")) }

/// Le plus grand numéro de paquet annoncé sur la page, jamais moins que celui connu
fn newest(page: &str) -> u32 {
    page.split("VBCABLE_Driver_Pack").skip(1).filter_map(|rest| rest.split_once(".zip")?.0.parse().ok()).fold(KNOWN, u32::max)
}
fn page() -> Option<String> {
    let out = system("curl.exe").args(["-sS", "-L", "--fail", "--max-time", "20", PAGE]).output().ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}
fn download(pack: u32, zip: &Path) -> bool {
    succeeds(system("curl.exe").args(["-sS", "-L", "--fail", "--max-time", "180", "-o"]).arg(zip).arg(format!("{FOLDER}VBCABLE_Driver_Pack{pack}.zip")))
}

/// Télécharge le paquet officiel et l'extrait ; renvoie son programme d'installation
fn fetch() -> Result<PathBuf, &'static str> {
    let dir = crate::sound::data_dir().join("vbcable");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).map_err(|_| "Impossible de créer le dossier de téléchargement")?;
    let zip = dir.join("vbcable.zip");
    let latest = page().map_or(KNOWN, |p| newest(&p));
    if !download(latest, &zip) && (latest == KNOWN || !download(KNOWN, &zip)) {
        return Err("Téléchargement impossible. Vérifie Internet ou passe par vb-cable.com");
    }
    if !succeeds(system("tar.exe").arg("-xf").arg(&zip).arg("-C").arg(&dir)) { return Err("Archive VB-CABLE illisible. Passe par vb-cable.com"); }
    let setup = dir.join("VBCABLE_Setup_x64.exe");
    if !setup.exists() { return Err("Programme VB-CABLE introuvable. Passe par vb-cable.com"); }
    Ok(setup)
}

/// Vérifie qui a signé le programme puis l'ouvre (Windows demande l'accord).
/// `silent` : l'installateur de G3 le fait travailler sans fenêtre et attend la fin.
pub fn install(silent: bool) -> Result<(), &'static str> {
    let setup = fetch()?;
    let dir = setup.parent().ok_or("Programme VB-CABLE introuvable. Passe par vb-cable.com")?;
    // Tant que ce fichier reste ouvert, personne ne peut le remplacer entre la vérification et le lancement
    let _lock = fs::OpenOptions::new().read(true).share_mode(1).open(&setup).map_err(|_| "Programme VB-CABLE illisible. Passe par vb-cable.com")?;
    if !signer(&setup).map_or(false, |n| from_author(&n)) { return Err("Signature de VB-CABLE refusée, rien n'a été lancé. Passe par vb-cable.com"); }
    let (file, folder, args) = (HSTRING::from(setup.as_os_str()), HSTRING::from(dir.as_os_str()), HSTRING::from(if silent { "-i -h" } else { "" }));
    let mut run = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32, fMask: SEE_MASK_NOCLOSEPROCESS | SEE_MASK_NOASYNC, nShow: SW_SHOWNORMAL.0,
        lpVerb: w!("runas"), lpFile: PCWSTR(file.as_ptr()), lpParameters: PCWSTR(args.as_ptr()), lpDirectory: PCWSTR(folder.as_ptr()), ..Default::default()
    };
    unsafe {
        ShellExecuteExW(&mut run).map_err(|_| "Installation de VB-CABLE annulée")?;
        if !run.hProcess.is_invalid() {
            if silent { WaitForSingleObject(run.hProcess, INFINITE); }
            let _ = CloseHandle(run.hProcess);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paquet_le_plus_recent() {
        assert_eq!(newest("a href=VBCABLE_Driver_Pack46.zip puis VBCABLE_Driver_Pack43.zip"), 46);
        assert_eq!(newest("VBCABLE_Driver_Pack43.zip VBCABLE_Driver_Pack51.zip"), 51);
        assert_eq!(newest(""), KNOWN);
        assert_eq!(newest("VBCABLE_Driver_Pack.zip et VBCABLE_Driver_Pack46b"), KNOWN);
    }
    #[test]
    fn signataires_reconnus() {
        for ok in ["BUREL VINCENT Entrepreneur individuel", "Vincent Burel", "VB-Audio Software"] { assert!(from_author(ok), "{ok}"); }
        for non in ["Microsoft Corporation", "Jean Burel", ""] { assert!(!from_author(non), "{non}"); }
    }

    /// Sur un vrai Windows avec Internet : le vrai programme passe, tout le reste est refusé
    #[test]
    #[ignore]
    fn signature_du_cable() {
        let text = page().expect("page officielle illisible");
        assert!(text.contains("VBCABLE_Driver_Pack"), "la page n'annonce plus de paquet");
        println!("dernier paquet annoncé : {}", newest(&text));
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
        install(false).unwrap();
        std::thread::sleep(std::time::Duration::from_secs(3));
        assert!(succeeds(system("taskkill.exe").args(["/f", "/im", "VBCABLE_Setup_x64.exe"])), "le programme ne s'est pas lancé");
    }
}

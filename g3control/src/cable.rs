//! Câble virtuel VB-CABLE (VB-Audio, donationware) : téléchargé depuis le site officiel à la demande.
use std::{os::windows::process::CommandExt, path::PathBuf, process::Command};
use windows::core::{w, HSTRING, PCWSTR};
use windows::Win32::Foundation::HWND;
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

/// Télécharge le paquet officiel, l'extrait et ouvre son programme d'installation (Windows demande l'accord)
pub fn install() -> Result<(), &'static str> {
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
    let started = unsafe { ShellExecuteW(HWND::default(), w!("runas"), &HSTRING::from(setup.as_os_str()), PCWSTR::null(), &HSTRING::from(dir.as_os_str()), SW_SHOWNORMAL) };
    if started.0 as isize <= 32 { return Err("Installation de VB-CABLE annulée"); }
    Ok(())
}

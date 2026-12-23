//! Mise à jour : dernière version sur GitHub Releases, signature ECDSA P-256, téléchargement.
//! La recherche et le téléchargement tournent dans un second processus : la mémoire réseau ne reste pas dans G3 Control.
use crate::sound::data_dir;
use std::{fs, io::Read, os::windows::{fs::OpenOptionsExt, process::CommandExt}, process::Command, sync::{Mutex, OnceLock}, time::Duration};
use windows::core::{w, HSTRING, PCWSTR};
use windows::Win32::Networking::WinHttp::*;
use windows::Win32::Security::Cryptography::*;

const VERSION: &str = env!("CARGO_PKG_VERSION");
const REPO: &str = "/Lucas12346548/G3-Control/releases/";
const SETUP: &str = "MAONO_G3_Control_Setup.exe";
/// Clé publique (X puis Y en hexadécimal), posée à la compilation par GitHub. Sans elle, pas de mise à jour.
const KEY: Option<&str> = option_env!("UPDATE_KEY");
/// Serveur local, seulement pour les essais
const TEST_PORT: Option<&str> = option_env!("UPDATE_TEST_PORT");

pub fn enabled() -> bool { KEY.map_or(false, |k| k.len() == 128) }

// ---------------------------------------------------------------- côté logiciel

#[derive(Clone, PartialEq, Default)]
pub enum State { #[default] Idle, Checking, UpToDate, Available(String), Installing(String), Failed }

static STATE: Mutex<State> = Mutex::new(State::Idle);
static NOTIFY: OnceLock<Box<dyn Fn() + Send + Sync>> = OnceLock::new();

pub fn state() -> State { STATE.lock().unwrap().clone() }
fn set(s: State) {
    *STATE.lock().unwrap() = s;
    if let Some(f) = NOTIFY.get() { f(); }
}
fn child(arg: &str) -> Option<std::process::Output> {
    Command::new(std::env::current_exe().ok()?).arg(arg).creation_flags(0x08000000).output().ok()
}

/// Cherche une version plus récente, sans rien installer
pub fn look() {
    if !enabled() || matches!(state(), State::Checking | State::Installing(_)) { return; }
    set(State::Checking);
    std::thread::spawn(|| {
        set(match child("--maj-verifier") {
            Some(o) if o.status.success() => {
                let v = String::from_utf8_lossy(&o.stdout).trim().to_string();
                if v.is_empty() { State::UpToDate } else { State::Available(v) }
            }
            _ => State::Failed,
        });
    });
}

/// Télécharge, vérifie et lance l'installateur, qui ferme puis relance G3 Control
pub fn install() {
    let State::Available(v) = state() else { return };
    set(State::Installing(v.clone()));
    std::thread::spawn(move || {
        if !child("--maj-installer").map_or(false, |o| o.status.success()) { set(State::Failed); return; }
        // L'installateur ferme le logiciel en quelques secondes. Sinon, on propose de recommencer.
        std::thread::sleep(Duration::from_secs(120));
        set(State::Available(v));
    });
}

/// Une recherche peu après le lancement, puis une fois par jour
pub fn start(notify: impl Fn() + Send + Sync + 'static) {
    let _ = NOTIFY.set(Box::new(notify));
    if !enabled() { return; }
    std::thread::spawn(|| {
        std::thread::sleep(Duration::from_secs(20));
        loop {
            look();
            std::thread::sleep(Duration::from_secs(24 * 3600));
        }
    });
}

// ---------------------------------------------------------------- second processus

struct Release { version: String, size: usize, sha: [u8; 32] }

/// "2.2.0" devient 2002000
fn number(v: &str) -> Option<u64> {
    let parts: Vec<&str> = v.split('.').collect();
    if parts.len() != 3 { return None; }
    parts.iter().try_fold(0, |n, p| (!p.is_empty() && p.len() <= 3 && p.bytes().all(|b| b.is_ascii_digit())).then(|| n * 1000 + p.parse::<u64>().unwrap()))
}
fn hex<const N: usize>(s: &str) -> Option<[u8; N]> {
    if s.len() != N * 2 || !s.bytes().all(|b| b.is_ascii_hexdigit()) { return None; }
    let mut out = [0; N];
    for (i, b) in out.iter_mut().enumerate() { *b = u8::from_str_radix(&s[i * 2..i * 2 + 2], 16).ok()?; }
    Some(out)
}
fn sha256(data: &[u8]) -> Option<[u8; 32]> {
    let mut out = [0; 32];
    unsafe { BCryptHash(BCRYPT_SHA256_ALG_HANDLE, None, data, &mut out).ok().ok()?; }
    Some(out)
}
/// signature : r puis s. key : X puis Y.
fn verify(text: &[u8], signature: &[u8; 64], key: &[u8; 64]) -> bool {
    // En-tête BCRYPT_ECCKEY_BLOB : "ECS1" puis la taille d'une coordonnée
    let mut blob = [0x45, 0x43, 0x53, 0x31, 32, 0, 0, 0].to_vec();
    blob.extend_from_slice(key);
    let Some(hash) = sha256(text) else { return false };
    unsafe {
        let mut alg = BCRYPT_ALG_HANDLE::default();
        if BCryptOpenAlgorithmProvider(&mut alg, BCRYPT_ECDSA_P256_ALGORITHM, PCWSTR::null(), Default::default()).is_err() { return false; }
        let mut k = BCRYPT_KEY_HANDLE::default();
        let ok = BCryptImportKeyPair(alg, None, BCRYPT_ECCPUBLIC_BLOB, &mut k, &blob, 0).is_ok()
            && BCryptVerifySignature(k, None, &hash, signature, Default::default()).is_ok();
        if !k.is_invalid() { let _ = BCryptDestroyKey(k); }
        let _ = BCryptCloseAlgorithmProvider(alg, 0);
        ok
    }
}
/// Fiche publiée avec chaque version : une ligne « nom=valeur ». La signature couvre version, taille et SHA-256.
fn read_sheet(text: &str, key: &str) -> Option<Release> {
    let value = |name: &str| text.lines().find_map(|l| l.trim().strip_prefix(name)?.strip_prefix('='));
    let (version, size, sha) = (value("version")?, value("size")?, value("sha256")?);
    number(version)?;
    let signed = format!("g3control\n{version}\n{size}\n{sha}\n");
    if !verify(signed.as_bytes(), &hex(value("signature")?)?, &hex(key)?) { return None; }
    let size: usize = size.parse().ok().filter(|&n| n > 0 && n < 100_000_000)?;
    Some(Release { version: version.into(), size, sha: hex(sha)? })
}

/// HTTPS, certificats vérifiés par Windows, redirections suivies
fn fetch(path: &str, limit: usize) -> Option<Vec<u8>> {
    let port: Option<u16> = TEST_PORT.and_then(|p| p.parse().ok());
    let (host, port, flags) = match port {
        Some(p) => (w!("127.0.0.1"), p, WINHTTP_OPEN_REQUEST_FLAGS(0)),
        None => (w!("github.com"), 443, WINHTTP_FLAG_SECURE),
    };
    unsafe {
        let net = WinHttpOpen(w!("G3 Control"), WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, PCWSTR::null(), PCWSTR::null(), 0);
        if net.is_null() { return None; }
        let _ = WinHttpSetTimeouts(net, 8000, 8000, 15000, 15000);
        let conn = WinHttpConnect(net, host, port, 0);
        let req = if conn.is_null() { conn } else { WinHttpOpenRequest(conn, w!("GET"), &HSTRING::from(path), PCWSTR::null(), PCWSTR::null(), std::ptr::null(), flags) };
        let body = (!req.is_null()).then(|| {
            WinHttpSendRequest(req, None, None, 0, 0, 0).ok()?;
            WinHttpReceiveResponse(req, std::ptr::null_mut()).ok()?;
            let (mut code, mut len, mut index) = (0u32, 4u32, 0u32);
            WinHttpQueryHeaders(req, WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER, PCWSTR::null(), Some(&mut code as *mut u32 as *mut _), &mut len, &mut index).ok()?;
            if code != 200 { return None; }
            let (mut body, mut chunk) = (Vec::new(), vec![0u8; 65536]);
            loop {
                let mut n = 0;
                WinHttpReadData(req, chunk.as_mut_ptr() as *mut _, chunk.len() as u32, &mut n).ok()?;
                if n == 0 { return Some(body); }
                body.extend_from_slice(&chunk[..n as usize]);
                if body.len() > limit { return None; }
            }
        }).flatten();
        for h in [req, conn, net] { if !h.is_null() { let _ = WinHttpCloseHandle(h); } }
        body
    }
}

fn latest() -> Option<Release> {
    let sheet = fetch(&format!("{REPO}latest/download/g3control-update.txt"), 4096)?;
    read_sheet(std::str::from_utf8(&sheet).ok()?, KEY?)
}

/// --maj-verifier : écrit la version trouvée, rien si le logiciel est à jour. Code 0 si la recherche a réussi.
pub fn run_check() -> i32 {
    let Some(r) = latest() else { return 1 };
    if number(&r.version) > number(VERSION) { println!("{}", r.version.strip_suffix(".0").unwrap_or(&r.version)); }
    0
}

/// --maj-installer : télécharge, vérifie puis lance l'installateur sans fenêtre
pub fn run_install() -> i32 {
    let Some(r) = latest() else { return 1 };
    if number(&r.version) <= number(VERSION) { return 1; }
    let tag = r.version.strip_suffix(".0").unwrap_or(&r.version);
    let Some(body) = fetch(&format!("{REPO}download/v{tag}/{SETUP}"), r.size).filter(|b| b.len() == r.size && sha256(b) == Some(r.sha)) else { return 2 };
    let folder = data_dir().join("maj");
    let file = folder.join(SETUP);
    if fs::create_dir_all(&folder).and_then(|_| fs::write(&file, &body)).is_err() { return 3; }
    // Le fichier reste ouvert en lecture seule pendant le contrôle et le lancement : personne ne peut le remplacer entre les deux.
    let Ok(mut held) = fs::OpenOptions::new().read(true).share_mode(1).open(&file) else { return 3 };
    let mut again = Vec::new();
    if held.read_to_end(&mut again).is_err() || sha256(&again) != Some(r.sha) { return 2; }
    let started = Command::new(&file).args(["/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART", "/MAJ=1"]).current_dir(&folder).spawn().is_ok();
    drop(held);
    if started { 0 } else { 4 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions() {
        assert_eq!(number("2.2.0"), Some(2_002_000));
        assert!(number("2.10.0") > number("2.9.9"));
        assert_eq!(number("2.2"), None);
        assert_eq!(number("2.a.0"), None);
    }

    /// Fiche signée avec une clé d'essai (openssl), puis la même fiche modifiée
    #[test]
    fn fiche_signee() {
        let key = include_str!("../essai/cle-publique.txt").trim();
        let sheet = include_str!("../essai/fiche.txt");
        let r = read_sheet(sheet, key).expect("signature refusée");
        assert_eq!(r.version, "9.0.0");
        assert!(read_sheet(&sheet.replace("9.0.0", "9.1.0"), key).is_none());
        assert!(read_sheet(&sheet.replace("size=", "size=1"), key).is_none());
        let other = format!("{}0", &key[..127]);
        assert!(other == key || read_sheet(sheet, &other).is_none());
    }
}

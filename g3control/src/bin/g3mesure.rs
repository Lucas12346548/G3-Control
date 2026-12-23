//! Mesure la RAM et le CPU de G3 Control dans trois cas : fenêtre ouverte, réduite, près de l'horloge.
//! La RAM est la mémoire privée résidente, comme la colonne « Mémoire » du Gestionnaire des tâches.
use std::{collections::HashMap, ffi::c_void, io::Write, mem::size_of, thread::sleep, time::{Duration, Instant}};
use windows::core::{HSTRING, PCWSTR, PWSTR};
use windows::Win32::Foundation::{CloseHandle, FILETIME, HANDLE, LPARAM, WPARAM};
use windows::Win32::System::Memory::*;
use windows::Win32::System::ProcessStatus::*;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::WindowsAndMessaging::*;

const TITLE: &str = "G3 Control · Mixage";

fn find() -> Option<(HANDLE, u32)> {
    let mut ids = [0u32; 4096];
    let mut bytes = 0;
    unsafe {
        EnumProcesses(ids.as_mut_ptr(), size_of::<[u32; 4096]>() as u32, &mut bytes).ok()?;
        // Le dernier lancé d'abord : après une relance, c'est le bon
        for &id in ids[..bytes as usize / 4].iter().rev() {
            let Ok(h) = OpenProcess(PROCESS_QUERY_INFORMATION | PROCESS_VM_READ, false, id) else { continue };
            let mut buf = [0u16; 520];
            let mut len = buf.len() as u32;
            if QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut len).is_ok()
                && String::from_utf16_lossy(&buf[..len as usize]).to_lowercase().ends_with("\\g3control.exe") {
                return Some((h, id));
            }
            let _ = CloseHandle(h);
        }
    }
    None
}
fn cpu_seconds(h: HANDLE) -> f64 {
    let (mut a, mut b, mut k, mut u) = (FILETIME::default(), FILETIME::default(), FILETIME::default(), FILETIME::default());
    unsafe { let _ = GetProcessTimes(h, &mut a, &mut b, &mut k, &mut u); }
    let s = |t: FILETIME| (((t.dwHighDateTime as u64) << 32) | t.dwLowDateTime as u64) as f64 / 1e7;
    s(k) + s(u)
}
/// Mémoire privée résidente en Mo, total et par module
fn memory(h: HANDLE) -> (f64, Vec<(String, f64)>) {
    let mut by: HashMap<String, usize> = HashMap::new();
    let mut total = 0;
    let mut addr = 0usize;
    unsafe {
        loop {
            let mut m = MEMORY_BASIC_INFORMATION::default();
            if VirtualQueryEx(h, Some(addr as *const c_void), &mut m, size_of::<MEMORY_BASIC_INFORMATION>()) == 0 { break; }
            let (base, size) = (m.BaseAddress as usize, m.RegionSize);
            if m.State == MEM_COMMIT {
                let mut pages: Vec<PSAPI_WORKING_SET_EX_INFORMATION> = (0..size / 4096)
                    .map(|i| PSAPI_WORKING_SET_EX_INFORMATION { VirtualAddress: (base + i * 4096) as *mut c_void, ..Default::default() }).collect();
                if !pages.is_empty() && QueryWorkingSetEx(h, pages.as_mut_ptr() as *mut c_void, (pages.len() * size_of::<PSAPI_WORKING_SET_EX_INFORMATION>()) as u32).is_ok() {
                    // bit 0 : page présente en mémoire ; bit 15 : page partagée
                    let n = pages.iter().filter(|p| { let f = p.VirtualAttributes.Flags; f & 1 != 0 && f & (1 << 15) == 0 }).count();
                    if n > 0 {
                        total += n;
                        let name = if m.Type == MEM_IMAGE {
                            let mut buf = [0u16; 520];
                            let len = GetModuleFileNameExW(h, windows::Win32::Foundation::HMODULE(m.AllocationBase), &mut buf);
                            String::from_utf16_lossy(&buf[..len as usize]).rsplit('\\').next().unwrap_or("").to_string()
                        } else if m.Type == MEM_MAPPED { "fichiers et zones partagées".into() } else { "données du programme".into() };
                        *by.entry(name).or_default() += n;
                    }
                }
            }
            addr = base + size;
        }
    }
    let mb = |n: usize| n as f64 * 4096.0 / 1_048_576.0;
    let mut list: Vec<(String, f64)> = by.into_iter().map(|(k, v)| (k, mb(v))).collect();
    list.sort_by(|a, b| b.1.total_cmp(&a.1));
    (mb(total), list)
}
fn window() -> Option<windows::Win32::Foundation::HWND> { unsafe { FindWindowW(PCWSTR::null(), &HSTRING::from(TITLE)).ok() } }

fn main() {
    let cores = std::thread::available_parallelism().map_or(1, |n| n.get()) as f64;
    let secs: u64 = std::env::args().nth(1).and_then(|a| a.parse().ok()).unwrap_or(20);
    let mut out = String::new();
    let mut say = |line: String| { println!("{line}"); out.push_str(&line); out.push_str("\r\n"); };
    if find().is_none() {
        say("G3 Control n'est pas lancé. Ouvre le puis relance la mesure.".into());
    } else {
        say(format!("Mesure de G3 Control, {secs} secondes par cas. Ne touche à rien."));
        if window().is_none() { say("Ouvre d'abord la fenêtre de G3 Control puis relance la mesure.".into()); }
        else {
            for (label, step) in [("Fenêtre ouverte", 0), ("Fenêtre réduite", 1), ("Près de l'horloge", 2)] {
                match (window(), step) {
                    (Some(w), 0) => unsafe { let _ = ShowWindow(w, SW_SHOW); let _ = ShowWindow(w, SW_RESTORE); let _ = SetForegroundWindow(w); },
                    (Some(w), 1) => unsafe { let _ = ShowWindow(w, SW_MINIMIZE); },
                    // La version 1.80 se relance quand on la réduit : la fenêtre n'existe déjà plus
                    (Some(w), _) => unsafe { let _ = PostMessageW(w, WM_CLOSE, WPARAM(0), LPARAM(0)); },
                    (None, _) => {}
                }
                sleep(Duration::from_secs(8));
                let Some((h, _)) = find() else { say(format!("{label} : le programme s'est fermé (réglage « Fermer complètement »)")); continue };
                let (start, cpu0) = (Instant::now(), cpu_seconds(h));
                sleep(Duration::from_secs(secs));
                let cpu = (cpu_seconds(h) - cpu0) / start.elapsed().as_secs_f64() / cores * 100.0;
                let (ram, parts) = memory(h);
                let mut m = PROCESS_MEMORY_COUNTERS::default();
                unsafe { let _ = GetProcessMemoryInfo(h, &mut m, size_of::<PROCESS_MEMORY_COUNTERS>() as u32); }
                let (total, committed) = (m.WorkingSetSize as f64 / 1_048_576.0, m.PagefileUsage as f64 / 1_048_576.0);
                let ram = if ram > 0.0 { format!("{ram:.1} Mo") } else { "illisible".into() };
                say(format!("{label} : RAM {ram} (totale avec partagée {total:.1} Mo, réservée {committed:.1} Mo), CPU {cpu:.1} %"));
                let top: Vec<String> = parts.iter().take(6).map(|(n, m)| format!("{n} {m:.1}")).collect();
                say(format!("    détail (Mo) : {}", top.join(", ")));
                unsafe { let _ = CloseHandle(h); }
            }
        }
    }
    let file = std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.join("mesure_g3.txt"))).unwrap_or_else(|| "mesure_g3.txt".into());
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&file) {
        let _ = writeln!(f, "{out}");
        println!("\nRésultat enregistré dans {}", file.display());
    }
    println!("Appuie sur Entrée pour fermer.");
    let _ = std::io::stdin().read_line(&mut String::new());
}

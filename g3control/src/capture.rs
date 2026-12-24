//! Son d'une application, demandé directement à Windows (boucle par processus,
//! Windows 10 version 2004 et après). Rien n'est installé dans l'application écoutée.
use std::{collections::{HashMap, HashSet, VecDeque}, sync::{atomic::{AtomicBool, Ordering}, mpsc, Arc, Mutex}, time::Duration};
use windows::core::{Interface, IUnknown, PROPVARIANT};
use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::Media::Audio::*;
use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_MULTITHREADED};
use windows::Win32::System::Diagnostics::ToolHelp::*;
use windows::Win32::System::Threading::{CreateEventW, WaitForSingleObject};

pub const RATE: u32 = 48_000;
pub const CHANNELS: u16 = 2;
pub type Samples = Arc<Mutex<VecDeque<f32>>>;

/// Une écoute en cours ; elle s'arrête quand cet objet disparaît
pub struct Tap { pub samples: Samples, stop: Arc<AtomicBool>, failed: Arc<AtomicBool> }
impl Tap {
    /// Écoute le processus `pid` et ceux qu'il a lancés
    pub fn start(pid: u32) -> Tap {
        let tap = Tap { samples: Default::default(), stop: Default::default(), failed: Default::default() };
        let (samples, stop, failed) = (tap.samples.clone(), tap.stop.clone(), tap.failed.clone());
        std::thread::spawn(move || unsafe {
            let com = CoInitializeEx(None, COINIT_MULTITHREADED).is_ok();
            if let Err(e) = listen(pid, &samples, &stop) { eprintln!("écoute {pid} : {e}"); failed.store(true, Ordering::Relaxed); }
            if com { CoUninitialize(); }
        });
        tap
    }
    pub fn broken(&self) -> bool { self.failed.load(Ordering::Relaxed) }
}
impl Drop for Tap {
    fn drop(&mut self) { self.stop.store(true, Ordering::Relaxed); }
}

#[windows::core::implement(IActivateAudioInterfaceCompletionHandler)]
struct Done(mpsc::Sender<()>);
impl IActivateAudioInterfaceCompletionHandler_Impl for Done_Impl {
    fn ActivateCompleted(&self, _: Option<&IActivateAudioInterfaceAsyncOperation>) -> windows::core::Result<()> { let _ = self.0.send(()); Ok(()) }
}

/// PROPVARIANT de type VT_BLOB, la forme que Windows attend pour les paramètres d'activation
#[repr(C)]
struct Blob { vt: u16, reserved: [u16; 3], size: u32, data: *const AUDIOCLIENT_ACTIVATION_PARAMS }

unsafe fn client(pid: u32) -> windows::core::Result<IAudioClient> {
    let params = AUDIOCLIENT_ACTIVATION_PARAMS {
        ActivationType: AUDIOCLIENT_ACTIVATION_TYPE_PROCESS_LOOPBACK,
        Anonymous: AUDIOCLIENT_ACTIVATION_PARAMS_0 { ProcessLoopbackParams: AUDIOCLIENT_PROCESS_LOOPBACK_PARAMS { TargetProcessId: pid, ProcessLoopbackMode: PROCESS_LOOPBACK_MODE_INCLUDE_TARGET_PROCESS_TREE } },
    };
    let blob = Blob { vt: 65, reserved: [0; 3], size: std::mem::size_of_val(&params) as u32, data: &params };
    let (tx, rx) = mpsc::channel();
    let done: IActivateAudioInterfaceCompletionHandler = Done(tx).into();
    let operation = ActivateAudioInterfaceAsync(VIRTUAL_AUDIO_DEVICE_PROCESS_LOOPBACK, &IAudioClient::IID, Some(&blob as *const Blob as *const PROPVARIANT), &done)?;
    let refused = || windows::core::Error::from(windows::Win32::Foundation::E_FAIL);
    rx.recv_timeout(Duration::from_secs(5)).map_err(|_| refused())?;
    let (mut result, mut object) = (windows::core::HRESULT(0), None::<IUnknown>);
    operation.GetActivateResult(&mut result, &mut object)?;
    result.ok()?;
    object.ok_or_else(refused)?.cast()
}

struct Event(HANDLE);
impl Drop for Event { fn drop(&mut self) { unsafe { let _ = CloseHandle(self.0); } } }

unsafe fn listen(pid: u32, samples: &Samples, stop: &AtomicBool) -> windows::core::Result<()> {
    let client = client(pid)?;
    // 3 : nombres à virgule de 32 bits
    let format = WAVEFORMATEX { wFormatTag: 3, nChannels: CHANNELS, nSamplesPerSec: RATE, nAvgBytesPerSec: RATE * CHANNELS as u32 * 4, nBlockAlign: CHANNELS * 4, wBitsPerSample: 32, cbSize: 0 };
    client.Initialize(AUDCLNT_SHAREMODE_SHARED, AUDCLNT_STREAMFLAGS_LOOPBACK | AUDCLNT_STREAMFLAGS_EVENTCALLBACK | AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM, 2_000_000, 0, &format, None)?;
    let ready = Event(CreateEventW(None, false, false, None)?);
    client.SetEventHandle(ready.0)?;
    let capture: IAudioCaptureClient = client.GetService()?;
    client.Start()?;
    // Environ 80 ms au plus, pour que le son ne prenne pas de retard sur la voix
    let max = RATE as usize * CHANNELS as usize * 80 / 1000;
    while !stop.load(Ordering::Relaxed) {
        WaitForSingleObject(ready.0, 100);
        while capture.GetNextPacketSize()? > 0 {
            let (mut data, mut frames, mut flags) = (std::ptr::null_mut(), 0u32, 0u32);
            capture.GetBuffer(&mut data, &mut frames, &mut flags, None, None)?;
            let count = frames as usize * CHANNELS as usize;
            if let Ok(mut b) = samples.lock() {
                if flags & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32 != 0 || data.is_null() { b.extend(std::iter::repeat(0.0).take(count)); }
                else { b.extend(std::slice::from_raw_parts(data as *const f32, count).iter().copied()); }
                while b.len() > max { for _ in 0..CHANNELS { b.pop_front(); } }
            }
            capture.ReleaseBuffer(frames)?;
        }
    }
    client.Stop()
}

/// Processus -> processus qui l'a lancé
fn parents() -> HashMap<u32, u32> {
    let mut out = HashMap::new();
    unsafe {
        let Ok(snapshot) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else { return out };
        let mut entry = PROCESSENTRY32W { dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        let mut more = Process32FirstW(snapshot, &mut entry).is_ok();
        while more {
            out.insert(entry.th32ProcessID, entry.th32ParentProcessID);
            more = Process32NextW(snapshot, &mut entry).is_ok();
        }
        let _ = CloseHandle(snapshot);
    }
    out
}
fn ancestors(mut pid: u32, parents: &HashMap<u32, u32>) -> impl Iterator<Item = u32> + '_ {
    std::iter::from_fn(move || { pid = *parents.get(&pid).filter(|p| **p != 0 && **p != pid)?; Some(pid) }).take(32)
}
/// Les processus à écouter vraiment. Écouter un processus écoute aussi ses enfants :
/// un enfant n'est donc pas repris, et un parent de G3 Control (souvent l'Explorateur)
/// est laissé de côté, sinon G3 s'écouterait lui-même et le son tournerait en boucle.
pub fn roots(wanted: &HashSet<u32>) -> HashSet<u32> {
    let parents = parents();
    let me = std::process::id();
    let mine: HashSet<u32> = ancestors(me, &parents).chain([me]).collect();
    let usable: HashSet<u32> = wanted.iter().copied().filter(|p| *p != 0 && !mine.contains(p)).collect();
    usable.iter().copied().filter(|&p| !ancestors(p, &parents).any(|a| usable.contains(&a))).collect()
}

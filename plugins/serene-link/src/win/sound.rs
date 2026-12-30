//! The volume and what plays, for the phone's remote; and quieter music while the phone rings.
use serde_json::{Value, json};
use std::sync::Mutex;
use windows::{Media::Control::{GlobalSystemMediaTransportControlsSessionManager as Manager, GlobalSystemMediaTransportControlsSessionPlaybackStatus as Status}, Win32::{Media::Audio::{Endpoints::IAudioEndpointVolume, IMMDeviceEnumerator, MMDeviceEnumerator, eConsole, eRender}, System::Com::{CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx}}};

fn volume() -> Option<IAudioEndpointVolume> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED); // each of these threads once; it ends with the thread
        let all: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).ok()?;
        all.GetDefaultAudioEndpoint(eRender, eConsole).ok()?.Activate(CLSCTX_ALL, None).ok()
    }
}

pub fn state() -> Value {
    let v = volume();
    let (level, muted) = v.map_or((0.0, false), |v| unsafe { (v.GetMasterVolumeLevelScalar().unwrap_or(0.0), v.GetMute().is_ok_and(|m| m.as_bool())) });
    let plays = (|| {
        let s = Manager::RequestAsync().ok()?.join().ok()?.GetCurrentSession().ok()?;
        let p = s.TryGetMediaPropertiesAsync().ok()?.join().ok()?;
        Some((p.Title().ok()?.to_string(), p.Artist().map(|a| a.to_string()).unwrap_or_default(), s.GetPlaybackInfo().ok()?.PlaybackStatus().ok()? == Status::Playing))
    })();
    let (title, artist, playing) = plays.unwrap_or_default();
    json!({ "volume": (level * 100.0).round() as u32, "muted": muted, "title": title, "artist": artist, "playing": playing })
}

pub fn set(percent: f64) -> bool { volume().is_some_and(|v| unsafe { v.SetMasterVolumeLevelScalar((percent / 100.0).clamp(0.0, 1.0) as f32, std::ptr::null()).is_ok() }) }

pub fn mute(on: Option<bool>) -> bool { volume().is_some_and(|v| unsafe { let on = on.unwrap_or_else(|| !v.GetMute().is_ok_and(|m| m.as_bool())); v.SetMute(on, std::ptr::null()).is_ok() }) }

/// How loud it was before the call, and what we made of it.
static BEFORE: Mutex<Option<(f32, f32)>> = Mutex::new(None);

/// During a call a third of the volume, afterwards as before, unless somebody turned it meanwhile.
pub fn call(on: bool) {
    let (Some(v), mut before) = (volume(), BEFORE.lock().unwrap()) else { return };
    let now = unsafe { v.GetMasterVolumeLevelScalar() }.unwrap_or(0.0);
    let to = match (on, *before) {
        (true, None) => { *before = Some((now, now / 3.0)); now / 3.0 }
        (false, Some((was, low))) => { *before = None; if (now - low).abs() > 0.02 { return; } was }
        _ => return,
    };
    let _ = unsafe { v.SetMasterVolumeLevelScalar(to, std::ptr::null()) };
}

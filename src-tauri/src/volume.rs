//! Windows' volume, for the slider in the open music panel: the master level and the mute of the default output
//! device, through Core Audio. A thread of its own opens it as the panel opens, hears it change elsewhere and follows
//! the default device, then ends as the panel closes, so nothing listens at rest. The level goes to the page and
//! nowhere else.

use std::sync::Mutex;
use std::sync::mpsc::{Receiver, Sender, channel};

use serde::Serialize;
use tauri::AppHandle;

/// What the slider shows. Mirrored in src/lib/music.ts.
#[derive(Clone, Serialize)]
struct Level {
    /// From 0 to 1.
    level: f32,
    muted: bool,
}

enum Msg {
    /// A level the slider set, from 0 to 1.
    Set(f32),
    /// The speaker's click: mute, or unmute.
    Mute(bool),
    /// The level changed, from the slider or elsewhere.
    Changed,
    /// Another output device became the default.
    Device,
    /// The panel closed.
    Close,
}

/// The open panel's thread, while there is one.
#[derive(Default)]
pub struct Volume(Mutex<Option<Sender<Msg>>>);

/// Opens Windows' volume as the music panel opens, sets it from the slider, mutes it from the speaker, and lets it go
/// as the panel closes. The level and the mute come on volume://level.
#[tauri::command]
pub fn volume(
    app: AppHandle,
    volume: tauri::State<'_, Volume>,
    open: bool,
    level: Option<f32>,
    muted: Option<bool>,
) {
    let Ok(mut thread) = volume.0.lock() else {
        return;
    };
    if !open {
        if let Some(tx) = thread.take() {
            let _ = tx.send(Msg::Close);
        }
        return;
    }
    let tx = thread.get_or_insert_with(|| {
        let (tx, rx) = channel();
        let ping = tx.clone();
        std::thread::spawn(move || run(&app, &ping, &rx));
        tx
    });
    if let Some(level) = level {
        let _ = tx.send(Msg::Set(level.clamp(0.0, 1.0)));
    }
    if let Some(muted) = muted {
        let _ = tx.send(Msg::Mute(muted));
    }
}

#[cfg(not(windows))]
fn run(_: &AppHandle, _: &Sender<Msg>, _: &Receiver<Msg>) {}

#[cfg(windows)]
fn run(app: &AppHandle, tx: &Sender<Msg>, rx: &Receiver<Msg>) {
    win::run(app, tx, rx);
}

#[cfg(windows)]
mod win {
    use std::sync::mpsc::{Receiver, Sender};

    use tauri::{AppHandle, Emitter};
    use windows::Win32::Foundation::PROPERTYKEY;
    use windows::Win32::Media::Audio::Endpoints::{
        IAudioEndpointVolume, IAudioEndpointVolumeCallback, IAudioEndpointVolumeCallback_Impl,
    };
    use windows::Win32::Media::Audio::{
        AUDIO_VOLUME_NOTIFICATION_DATA, DEVICE_STATE, EDataFlow, ERole, IMMDeviceEnumerator,
        IMMNotificationClient, IMMNotificationClient_Impl, MMDeviceEnumerator, eConsole, eRender,
    };
    use windows::Win32::System::Com::{
        CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoUninitialize,
    };
    use windows::core::{ComObject, PCWSTR, implement};

    use super::{Level, Msg};

    /// Callbacks run on Windows' threads: they only post a message.
    #[implement(IMMNotificationClient, IAudioEndpointVolumeCallback)]
    struct Ping(Sender<Msg>);

    impl Ping {
        fn send(&self, msg: Msg) -> windows::core::Result<()> {
            let _ = self.0.send(msg);
            Ok(())
        }
    }

    impl IMMNotificationClient_Impl for Ping_Impl {
        fn OnDeviceStateChanged(&self, _: &PCWSTR, _: DEVICE_STATE) -> windows::core::Result<()> {
            Ok(())
        }
        fn OnDeviceAdded(&self, _: &PCWSTR) -> windows::core::Result<()> {
            Ok(())
        }
        fn OnDeviceRemoved(&self, _: &PCWSTR) -> windows::core::Result<()> {
            Ok(())
        }
        fn OnDefaultDeviceChanged(
            &self,
            flow: EDataFlow,
            role: ERole,
            _: &PCWSTR,
        ) -> windows::core::Result<()> {
            if flow == eRender && role == eConsole {
                self.send(Msg::Device)?;
            }
            Ok(())
        }
        fn OnPropertyValueChanged(&self, _: &PCWSTR, _: &PROPERTYKEY) -> windows::core::Result<()> {
            Ok(())
        }
    }

    impl IAudioEndpointVolumeCallback_Impl for Ping_Impl {
        fn OnNotify(&self, _: *mut AUDIO_VOLUME_NOTIFICATION_DATA) -> windows::core::Result<()> {
            self.send(Msg::Changed)
        }
    }

    /// The default output device's volume, with the callback for its changes. None without one.
    fn open(
        devices: &IMMDeviceEnumerator,
        callback: &IAudioEndpointVolumeCallback,
    ) -> Option<IAudioEndpointVolume> {
        let device = unsafe { devices.GetDefaultAudioEndpoint(eRender, eConsole) }.ok()?;
        let volume: IAudioEndpointVolume = unsafe { device.Activate(CLSCTX_ALL, None) }.ok()?;
        unsafe { volume.RegisterControlChangeNotify(callback) }.ok()?;
        Some(volume)
    }

    fn close(volume: Option<IAudioEndpointVolume>, callback: &IAudioEndpointVolumeCallback) {
        if let Some(volume) = volume {
            let _ = unsafe { volume.UnregisterControlChangeNotify(callback) };
        }
    }

    pub(super) fn run(app: &AppHandle, tx: &Sender<Msg>, rx: &Receiver<Msg>) {
        if unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.is_err() {
            let _ = app.emit("volume://level", None::<Level>);
            return;
        }
        listen(app, tx, rx);
        // SAFETY: matches the successful CoInitializeEx above, once every COM object of this thread is gone.
        unsafe { CoUninitialize() };
    }

    /// Sends the level and the mute, `None` when Windows' volume can't be read, which hides the slider, until the panel
    /// closes.
    fn listen(app: &AppHandle, tx: &Sender<Msg>, rx: &Receiver<Msg>) {
        let ping = ComObject::new(Ping(tx.clone()));
        let client: IMMNotificationClient = ping.to_interface();
        let callback: IAudioEndpointVolumeCallback = ping.to_interface();
        let devices: Option<IMMDeviceEnumerator> =
            unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) }.ok();
        let follows = devices
            .as_ref()
            .is_some_and(|d| unsafe { d.RegisterEndpointNotificationCallback(&client) }.is_ok());
        let mut volume = devices.as_ref().and_then(|d| open(d, &callback));
        // The callback fires for the mute too, so both are read again on each change.
        let level = |volume: &Option<IAudioEndpointVolume>| {
            let volume = volume.as_ref()?;
            Some(Level {
                level: unsafe { volume.GetMasterVolumeLevelScalar() }.ok()?,
                muted: unsafe { volume.GetMute() }.is_ok_and(|muted| muted.as_bool()),
            })
        };
        let _ = app.emit("volume://level", level(&volume));
        while let Ok(msg) = rx.recv() {
            match msg {
                // The level or the mute set comes back through the callback once Windows has it.
                Msg::Set(to) => {
                    if let Some(volume) = &volume {
                        let _ = unsafe { volume.SetMasterVolumeLevelScalar(to, std::ptr::null()) };
                    }
                    continue;
                }
                Msg::Mute(muted) => {
                    if let Some(volume) = &volume {
                        let _ = unsafe { volume.SetMute(muted, std::ptr::null()) };
                    }
                    continue;
                }
                Msg::Changed => {}
                Msg::Device => {
                    close(volume.take(), &callback);
                    volume = devices.as_ref().and_then(|d| open(d, &callback));
                }
                Msg::Close => break,
            }
            let _ = app.emit("volume://level", level(&volume));
        }
        close(volume, &callback);
        if let Some(devices) = devices.filter(|_| follows) {
            let _ = unsafe { devices.UnregisterEndpointNotificationCallback(&client) };
        }
    }
}

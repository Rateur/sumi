//! The Microsoft Store's Sumi, the same exe inside a package (src-tauri/store). Windows keeps a package's registry
//! writes to itself, so the `Run` key would never start it: the package declares a startup task instead, on from the
//! install, which Task Manager can turn off too. And the Store alone updates it: updates.rs then asks GitHub nothing.

/// Whether this Sumi runs from the Store's package.
#[cfg(windows)]
pub fn packaged() -> bool {
    use windows_sys::Win32::Foundation::APPMODEL_ERROR_NO_PACKAGE;
    use windows_sys::Win32::Storage::Packaging::Appx::GetCurrentPackageFullName;
    let mut len = 0;
    // SAFETY: with a length of 0 and no buffer, Windows only writes the length it would need.
    let answer = unsafe { GetCurrentPackageFullName(&mut len, std::ptr::null_mut()) };
    answer != APPMODEL_ERROR_NO_PACKAGE
}

#[cfg(not(windows))]
pub fn packaged() -> bool {
    false
}

/// The startup task's state, after turning it on or off when `to` says so. False when Windows can't say, and when it
/// was turned off in Task Manager: only the user can turn it on again there.
#[cfg(windows)]
pub fn startup(to: Option<bool>) -> bool {
    use windows::ApplicationModel::{StartupTask, StartupTaskState};
    // `TaskId` in src-tauri/store/AppxManifest.xml.
    let ask = move || -> windows::core::Result<StartupTaskState> {
        let task = StartupTask::GetAsync(&"Sumi".into())?.join()?;
        match to {
            Some(true) => task.RequestEnableAsync()?.join(),
            Some(false) => {
                task.Disable()?;
                task.State()
            }
            None => task.State(),
        }
    };
    // On a thread of its own: the settings' commands run on the main thread, which must not wait on WinRT.
    let state = std::thread::spawn(ask).join();
    matches!(
        state,
        Ok(Ok(
            StartupTaskState::Enabled | StartupTaskState::EnabledByPolicy
        ))
    )
}

#[cfg(not(windows))]
pub fn startup(_: Option<bool>) -> bool {
    false
}

#[cfg(all(test, windows))]
mod tests {
    #[test]
    fn a_test_runs_from_no_package() {
        assert!(!super::packaged());
    }
}

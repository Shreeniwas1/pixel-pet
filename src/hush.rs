//! Windows' own "do not disturb" during a focus round, if the user asks for it: notifications go
//! quietly to the notification centre instead of popping up. Windows has no public switch for this
//! (the focus-session API is kept for Microsoft's own apps), so this sets the quiet-hours state the
//! notification system listens to, as other focus tools do. The pet only ever turns it off again
//! when it was the one that turned it on, and remembers that across a restart.

#[cfg(windows)]
mod imp {
    use crate::prelude::*;
    use std::ffi::c_void;

    /// WNF_SHEL_QUIETHOURS_ACTIVE_PROFILE_CHANGED: 0 = off, 1 = priority only, 2 = alarms only.
    const QUIET_HOURS: u64 = 0x0D83_063E_A3BF_1C75;

    type Update = unsafe extern "system" fn(*const u64, *const c_void, u32, *const c_void, *const c_void, u32, i32) -> i32;
    type Query = unsafe extern "system" fn(*const u64, *const c_void, *const c_void, *mut u32, *mut c_void, *mut u32) -> i32;

    /// Found at run time rather than linked, as it is not a documented part of Windows.
    unsafe fn ntdll(name: &[u8]) -> Option<unsafe extern "system" fn() -> isize> {
        let dll = GetModuleHandleW(wide("ntdll.dll").as_ptr());
        if dll.is_null() {
            return None;
        }
        windows_sys::Win32::System::LibraryLoader::GetProcAddress(dll, name.as_ptr())
    }

    pub fn get() -> Option<u32> {
        unsafe {
            let f: Query = std::mem::transmute(ntdll(b"NtQueryWnfStateData\0")?);
            let (mut stamp, mut v, mut len) = (0u32, 0u32, 4u32);
            let ok = f(&QUIET_HOURS, std::ptr::null(), std::ptr::null(), &mut stamp, &mut v as *mut u32 as *mut c_void, &mut len) == 0;
            (ok && len == 4).then_some(v)
        }
    }

    pub fn set(v: u32) -> bool {
        unsafe {
            let Some(f) = ntdll(b"NtUpdateWnfStateData\0") else { return false };
            let f: Update = std::mem::transmute(f);
            f(&QUIET_HOURS, &v as *const u32 as *const c_void, 4, std::ptr::null(), std::ptr::null(), 0, 0) == 0
        }
    }
}

#[cfg(not(windows))]
mod imp {
    pub fn get() -> Option<u32> {
        None
    }
    pub fn set(_: u32) -> bool {
        false
    }
}

/// Is there a switch to work on this computer?
pub(crate) fn available() -> bool {
    imp::get().is_some()
}

/// Once a second: quiet while `want`, and back as it was after. `hushed` says the pet turned it on.
/// Returns whether `hushed` changed (so it can be saved).
pub(crate) fn tend(want: bool, hushed: &mut bool) -> bool {
    match (want, *hushed) {
        // only if it is off now: a user who has it on already keeps it, and it is not ours to undo
        (true, false) if imp::get() == Some(0) && imp::set(1) => {
            *hushed = true;
            true
        }
        (false, true) => {
            if imp::get() == Some(1) {
                imp::set(0);
            }
            *hushed = false;
            true
        }
        _ => false,
    }
}

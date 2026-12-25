use serde::Deserialize;
use std::ffi::{CStr, CString};
use std::os::raw::c_char;
use std::process::Command;
use std::ptr;
use std::str::FromStr;

/* The only way to not leak memory is to return pointers to static buffer */
const MAXNAME: usize = 255;
static mut BUFFER: [u8; MAXNAME + 1] = [0; MAXNAME + 1];

#[derive(Deserialize, Debug)]
struct KeyboardLayouts {
    names: Vec<String>,
    current_idx: usize,
}

fn get_keyboard_layouts() -> Option<KeyboardLayouts> {
    let output = Command::new("niri")
        .args(["msg", "--json", "keyboard-layouts"])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    serde_json::from_slice(&output.stdout).ok()
}

fn set_layout(layout: &str) -> Option<()> {
    let layouts = get_keyboard_layouts()?;
    let index = layouts.names.iter().position(|name| name == layout)?;

    let output = Command::new("niri")
        .args(["msg", "action", "switch-layout", &index.to_string()])
        .output()
        .ok()?;
    output.status.success().then_some(())
}

/// # Safety
/// * Not thread safe
/// * Invalidates results of previous calls to this functions (returns pointer
///   to the same buffer)
#[unsafe(no_mangle)]
pub unsafe extern "C" fn Xkb_Switch_getXkbLayout(_unused: *const c_char) -> *const c_char {
    let Some(layouts) = get_keyboard_layouts() else {
        return ptr::null();
    };

    let Some(current) = layouts.names.get(layouts.current_idx) else {
        return ptr::null();
    };
    let current = current.as_bytes();
    let len = std::cmp::min(current.len(), MAXNAME);

    {
        let buffer = &raw mut BUFFER;
        // SAFETY: caller is single-threaded or uses proper synchronization.
        // Caller performs strcpy on result of this function between sequential
        // calls
        let buffer = unsafe { &mut *buffer };

        buffer[..len].copy_from_slice(&current[..len]);
        buffer[len] = 0;
    }
    (&raw const BUFFER).cast()
}

/* Thread and memory safe version... but leaks memory */
#[unsafe(no_mangle)]
pub extern "C" fn Xkb_Switch_getXkbLayout_s(_unused: *const c_char) -> *const c_char {
    let Some(layouts) = get_keyboard_layouts() else {
        return ptr::null();
    };
    let current = &layouts.names[layouts.current_idx];
    if let Ok(current) = CString::from_str(current) {
        current.into_raw()
    } else {
        ptr::null()
    }
}

/// # Safety
/// `layout` must be a valid C string
#[unsafe(no_mangle)]
pub unsafe extern "C" fn Xkb_Switch_setXkbLayout(layout: *const c_char) -> *const c_char {
    // SAFETY: The caller has provided a valid C string
    let layout = unsafe { CStr::from_ptr(layout) };
    if let Ok(layout) = layout.to_str() {
        set_layout(layout);
    }
    std::ptr::null()
}

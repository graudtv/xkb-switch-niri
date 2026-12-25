use serde::Deserialize;
use std::ffi::{CStr, CString};
use std::os::raw::c_char;
use std::process::Command;
use std::ptr;
use std::str::FromStr;

/* Vim does not frees pointers returned by Xkb_Switch_getXkbLayout.
 * The only way to not leak memory is to return pointers to static buffer */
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

fn set_keyboard_layout(layout: &str) -> Option<()> {
    let layouts = get_keyboard_layouts()?;
    let index = layouts.names.iter().position(|name| name == layout)?;

    let output = Command::new("niri")
        .args(["msg", "action", "switch-layout", &index.to_string()])
        .output()
        .ok()?;
    output.status.success().then_some(())
}

/// # Safety
/// The returned pointer refers to an internal buffer and is valid
/// only until the next call to this function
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
        // SAFETY: when this function is called, all previously returned
        // pointers to the buffer are assumed to be invalidated. Thus, we have
        // exclusive access to the buffer
        let buffer = unsafe { &mut *buffer };

        buffer[..len].copy_from_slice(&current[..len]);
        buffer[len] = 0;
    }
    (&raw const BUFFER).cast()
}

/// Thread and memory safe version... but leaks memory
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
        set_keyboard_layout(layout);
    }
    std::ptr::null()
}

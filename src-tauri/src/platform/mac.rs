//! macOS: processes come from NSWorkspace, window titles and focus from the
//! Accessibility API (the user grants it once in System Settings).
//!
//! Each Dofus client is its own process with a single game window, so the
//! window id is the process PID.

use std::ffi::c_void;
use std::sync::Once;

use core_foundation::base::{CFType, CFTypeRef, TCFType};
use core_foundation::boolean::CFBoolean;
use core_foundation::dictionary::{CFDictionary, CFDictionaryRef};
use core_foundation::number::CFNumber;
use core_foundation::string::{CFString, CFStringRef};
use objc2_app_kit::{NSApplicationActivationOptions, NSRunningApplication, NSWorkspace};

use super::{matches_process, AttentionCallback, Foreground, RawWindow};

mod fnkeys;
pub use fnkeys::start_fn_key_tap;

type AXError = i32;
const AX_SUCCESS: AXError = 0;

#[link(name = "ApplicationServices", kind = "framework")]
extern "C" {
    static kAXTrustedCheckOptionPrompt: CFStringRef;
    fn AXIsProcessTrusted() -> bool;
    fn AXIsProcessTrustedWithOptions(options: CFDictionaryRef) -> bool;
    fn AXUIElementCreateApplication(pid: i32) -> CFTypeRef;
    fn AXUIElementCreateSystemWide() -> CFTypeRef;
    fn AXUIElementCopyAttributeValue(
        element: CFTypeRef,
        attribute: CFStringRef,
        value: *mut CFTypeRef,
    ) -> AXError;
    fn AXUIElementSetAttributeValue(
        element: CFTypeRef,
        attribute: CFStringRef,
        value: CFTypeRef,
    ) -> AXError;
    fn AXUIElementPerformAction(element: CFTypeRef, action: CFStringRef) -> AXError;
    fn AXUIElementSetMessagingTimeout(element: CFTypeRef, seconds: f32) -> AXError;
}

#[link(name = "CoreGraphics", kind = "framework")]
extern "C" {
    fn CGWindowListCopyWindowInfo(option: u32, relative_to: u32) -> CFTypeRef;
}

#[link(name = "CoreFoundation", kind = "framework")]
extern "C" {
    fn CFArrayGetCount(array: CFTypeRef) -> isize;
    fn CFArrayGetValueAtIndex(array: CFTypeRef, index: isize) -> *const c_void;
    fn CFArrayGetTypeID() -> usize;
    fn CFGetTypeID(cf: CFTypeRef) -> usize;
}

/// A hung game client must not stall the watcher loop for the default 6 s.
fn init_timeout() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| unsafe {
        let sys = CFType::wrap_under_create_rule(AXUIElementCreateSystemWide());
        AXUIElementSetMessagingTimeout(sys.as_CFTypeRef(), 0.5);
    });
}

pub fn accessibility_granted() -> bool {
    unsafe { AXIsProcessTrusted() }
}

/// Asks for the Accessibility permission: macOS shows its own dialog (only
/// once per app; later it just returns the current status).
pub fn request_accessibility() -> bool {
    let key = unsafe { CFString::wrap_under_get_rule(kAXTrustedCheckOptionPrompt) };
    let opts = CFDictionary::from_CFType_pairs(&[(key, CFBoolean::true_value())]);
    unsafe { AXIsProcessTrustedWithOptions(opts.as_concrete_TypeRef()) }
}

pub fn open_accessibility_settings() {
    let _ = std::process::Command::new("open")
        .arg("x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility")
        .spawn();
}

fn app_element(pid: i32) -> Option<CFType> {
    let el = unsafe { AXUIElementCreateApplication(pid) };
    (!el.is_null()).then(|| unsafe { CFType::wrap_under_create_rule(el) })
}

fn attr(el: &CFType, name: &str) -> Option<CFType> {
    let key = CFString::new(name);
    let mut value: CFTypeRef = std::ptr::null();
    let err = unsafe {
        AXUIElementCopyAttributeValue(el.as_CFTypeRef(), key.as_concrete_TypeRef(), &mut value)
    };
    (err == AX_SUCCESS && !value.is_null())
        .then(|| unsafe { CFType::wrap_under_create_rule(value) })
}

fn attr_string(el: &CFType, name: &str) -> Option<String> {
    attr(el, name)?
        .downcast::<CFString>()
        .map(|s| s.to_string())
}

fn set_attr(el: &CFType, name: &str, value: &CFType) -> bool {
    let key = CFString::new(name);
    unsafe {
        AXUIElementSetAttributeValue(
            el.as_CFTypeRef(),
            key.as_concrete_TypeRef(),
            value.as_CFTypeRef(),
        ) == AX_SUCCESS
    }
}

fn set_bool(el: &CFType, name: &str, v: bool) -> bool {
    let b = if v {
        CFBoolean::true_value()
    } else {
        CFBoolean::false_value()
    };
    set_attr(el, name, &b.as_CFType())
}

fn array_items(arr: &CFType) -> Vec<CFType> {
    let r = arr.as_CFTypeRef();
    unsafe {
        if CFGetTypeID(r) != CFArrayGetTypeID() {
            return Vec::new();
        }
        (0..CFArrayGetCount(r))
            .filter_map(|i| {
                let v = CFArrayGetValueAtIndex(r, i);
                (!v.is_null()).then(|| CFType::wrap_under_get_rule(v))
            })
            .collect()
    }
}

fn attr_bool(el: &CFType, name: &str) -> Option<bool> {
    attr(el, name)?.downcast::<CFBoolean>().map(bool::from)
}

/// The game window of a process. Preference: a standard window, then a
/// minimized one (macOS reports minimized windows with the AXDialog subrole),
/// then any titled window, front to back.
fn game_window(app: &CFType) -> Option<(CFType, String)> {
    let windows = attr(app, "AXWindows")?;
    let mut best: Option<(u8, CFType, String)> = None;
    for w in array_items(&windows) {
        if attr_string(&w, "AXRole").is_some_and(|r| r != "AXWindow") {
            continue;
        }
        let title = attr_string(&w, "AXTitle").unwrap_or_default();
        let rank = if attr_string(&w, "AXSubrole").is_none_or(|s| s == "AXStandardWindow") {
            0
        } else if attr_bool(&w, "AXMinimized") == Some(true) {
            1
        } else if !title.is_empty() {
            2
        } else {
            continue;
        };
        if best.as_ref().is_none_or(|(r, ..)| rank < *r) {
            best = Some((rank, w, title));
        }
    }
    best.map(|(_, w, t)| (w, t))
}

fn exe_name(app: &NSRunningApplication) -> Option<String> {
    let url = app.executableURL()?;
    Some(url.lastPathComponent()?.to_string())
}

pub fn list_windows(process_names: &[String]) -> Vec<RawWindow> {
    init_timeout();
    let trusted = accessibility_granted();
    let apps = NSWorkspace::sharedWorkspace().runningApplications();
    let mut out = Vec::new();
    for app in apps.iter() {
        let pid = app.processIdentifier();
        if pid <= 0 || app.isTerminated() {
            continue;
        }
        if !exe_name(&app).is_some_and(|n| matches_process(&n, process_names)) {
            continue;
        }
        let title = if trusted {
            // No window yet (still starting) or no title: same as Windows, skip it.
            match app_element(pid).and_then(|ax| game_window(&ax)) {
                Some((_, t)) if !t.is_empty() => t,
                _ => continue,
            }
        } else {
            // Without the permission the titles are unreadable: the client is
            // still listed (by PID) so it can be switched to.
            app.localizedName()
                .map(|n| n.to_string())
                .unwrap_or_else(|| "Dofus".into())
        };
        out.push(RawWindow {
            id: pid as u64,
            pid: pid as u32,
            title,
        });
    }
    out
}

/// PID of the frontmost app, asked live from the window server: the owner of
/// the frontmost normal-level window (layer 0; the floating bar and the menu
/// bar are on other layers). NSWorkspace.frontmostApplication and the
/// Accessibility equivalent are cached values that only refresh on the
/// calling thread's run loop, and the watcher runs on its own thread.
fn window_server_frontmost_pid() -> Option<i32> {
    const ON_SCREEN_ONLY: u32 = 1 << 0;
    const EXCLUDE_DESKTOP: u32 = 1 << 4;
    let list = unsafe { CGWindowListCopyWindowInfo(ON_SCREEN_ONLY | EXCLUDE_DESKTOP, 0) };
    if list.is_null() {
        return None;
    }
    let list = unsafe { CFType::wrap_under_create_rule(list) };
    let layer_key = CFString::from_static_string("kCGWindowLayer");
    let pid_key = CFString::from_static_string("kCGWindowOwnerPID");
    array_items(&list).into_iter().find_map(|item| {
        let dict = item.downcast::<CFDictionary>()?;
        let num = |k: &CFString| {
            let v = dict.find(k.as_concrete_TypeRef().cast())?;
            let v = unsafe { CFType::wrap_under_get_rule(*v) };
            v.downcast::<CFNumber>()?.to_i64()
        };
        (num(&layer_key)? == 0)
            .then(|| num(&pid_key))?
            .map(|p| p as i32)
    })
}

pub fn foreground() -> Option<Foreground> {
    let pid = window_server_frontmost_pid().or_else(|| {
        let app = NSWorkspace::sharedWorkspace().frontmostApplication()?;
        Some(app.processIdentifier())
    })?;
    (pid > 0).then_some(Foreground {
        id: pid as u64,
        pid: pid as u32,
    })
}

fn raise_window(win: &CFType) {
    set_bool(win, "AXMain", true);
    let raise = CFString::new("AXRaise");
    unsafe { AXUIElementPerformAction(win.as_CFTypeRef(), raise.as_concrete_TypeRef()) };
}

pub fn focus(id: u64) -> bool {
    let Ok(pid) = i32::try_from(id) else {
        return false;
    };
    let Some(app) = NSRunningApplication::runningApplicationWithProcessIdentifier(pid) else {
        return false;
    };
    if app.isTerminated() {
        return false;
    }
    if app.isHidden() {
        app.unhide();
    }
    if accessibility_granted() {
        init_timeout();
        if let Some(ax) = app_element(pid) {
            // Activate the app first: unlike NSRunningApplication.activate,
            // this is honoured even when the request comes from a background
            // app (macOS 14+). A window restored from the Dock after that
            // comes up in front; one restored before would not.
            let activated = set_bool(&ax, "AXFrontmost", true);
            if let Some((win, _)) = game_window(&ax) {
                if attr_bool(&win, "AXMinimized") == Some(true) {
                    set_bool(&win, "AXMinimized", false);
                    // The window only comes back on screen at the end of the
                    // Dock animation; activate and raise it again then.
                    std::thread::spawn(move || {
                        std::thread::sleep(std::time::Duration::from_millis(450));
                        if let Some(ax) = app_element(pid) {
                            if let Some((win, _)) = game_window(&ax) {
                                raise_window(&win);
                            }
                            set_bool(&ax, "AXFrontmost", true);
                        }
                    });
                } else {
                    raise_window(&win);
                }
            }
            if activated {
                return true;
            }
        }
    }
    #[allow(deprecated)]
    app.activateWithOptions(NSApplicationActivationOptions::ActivateIgnoringOtherApps)
}

/// macOS has no public way to see another app's Dock icon bouncing, so turn
/// detection is not available here yet.
pub fn start_attention_listener(_cb: AttentionCallback) -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Manual smoke test against running Dofus clients (real or fake):
    /// `cargo test smoke -- --ignored --nocapture`. Needs the Accessibility permission.
    #[test]
    #[ignore]
    fn smoke_lists_and_focuses_dofus_windows() {
        assert!(
            accessibility_granted(),
            "grant Accessibility to the terminal first"
        );
        let windows = list_windows(&["Dofus".into()]);
        println!("found: {windows:#?}");
        assert!(!windows.is_empty(), "no Dofus window found");
        // A minimized window must come back too.
        let first = app_element(windows[0].pid as i32)
            .and_then(|ax| game_window(&ax))
            .unwrap()
            .0;
        assert!(set_bool(&first, "AXMinimized", true));
        std::thread::sleep(std::time::Duration::from_millis(800));
        for w in &windows {
            assert!(focus(w.id), "focus refused for {}", w.title);
            std::thread::sleep(std::time::Duration::from_millis(900));
            let fg = foreground().map(|f| f.pid);
            println!(
                "focused {:>6} {:<45} -> frontmost pid {fg:?}",
                w.pid, w.title
            );
            assert_eq!(fg, Some(w.pid), "{} did not come to the front", w.title);
            let ax = app_element(w.pid as i32)
                .and_then(|ax| game_window(&ax))
                .unwrap()
                .0;
            assert_eq!(
                attr_bool(&ax, "AXMinimized"),
                Some(false),
                "{} is still minimized",
                w.title
            );
        }
    }
}

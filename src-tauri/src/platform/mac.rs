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
use core_foundation::string::{CFString, CFStringRef};
use objc2_app_kit::{NSApplicationActivationOptions, NSRunningApplication, NSWorkspace};

use super::{matches_process, AttentionCallback, Foreground, RawWindow};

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
    (err == AX_SUCCESS && !value.is_null()).then(|| unsafe { CFType::wrap_under_create_rule(value) })
}

fn attr_string(el: &CFType, name: &str) -> Option<String> {
    attr(el, name)?.downcast::<CFString>().map(|s| s.to_string())
}

fn set_attr(el: &CFType, name: &str, value: &CFType) -> bool {
    let key = CFString::new(name);
    unsafe {
        AXUIElementSetAttributeValue(el.as_CFTypeRef(), key.as_concrete_TypeRef(), value.as_CFTypeRef())
            == AX_SUCCESS
    }
}

fn set_bool(el: &CFType, name: &str, v: bool) -> bool {
    let b = if v { CFBoolean::true_value() } else { CFBoolean::false_value() };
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

/// The game window of a process: its first standard window, front to back.
fn game_window(app: &CFType) -> Option<(CFType, String)> {
    let windows = attr(app, "AXWindows")?;
    array_items(&windows).into_iter().find_map(|w| {
        let subrole = attr_string(&w, "AXSubrole");
        if subrole.is_some_and(|s| s != "AXStandardWindow") {
            return None;
        }
        let title = attr_string(&w, "AXTitle").unwrap_or_default();
        Some((w, title))
    })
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

pub fn foreground() -> Option<Foreground> {
    let app = NSWorkspace::sharedWorkspace().frontmostApplication()?;
    let pid = app.processIdentifier();
    (pid > 0).then_some(Foreground {
        id: pid as u64,
        pid: pid as u32,
    })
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
            if let Some((win, _)) = game_window(&ax) {
                set_bool(&win, "AXMinimized", false);
                set_bool(&win, "AXMain", true);
                let raise = CFString::new("AXRaise");
                unsafe { AXUIElementPerformAction(win.as_CFTypeRef(), raise.as_concrete_TypeRef()) };
            }
            // Unlike NSRunningApplication.activate, this is honoured even when
            // the request comes from a background app (macOS 14+).
            if set_bool(&ax, "AXFrontmost", true) {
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

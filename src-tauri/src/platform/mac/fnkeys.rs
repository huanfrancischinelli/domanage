//! Lets the F-row work as F1–F12 without holding `fn`.
//!
//! On Mac keyboards the top row sends brightness, Mission Control, media and
//! similar keys unless `fn` is held. An event tap sees those keys, and when
//! the matching F key is an active Domanage hotkey, it swallows the key and
//! reports it as that F key. Every other key passes through untouched. Only
//! real key presses are observed: nothing is ever sent to the game.

use std::ffi::c_void;
use std::sync::{
    atomic::{AtomicBool, AtomicPtr, Ordering},
    OnceLock,
};

use objc2_app_kit::NSEvent;
use objc2_core_graphics::CGEvent;

use crate::platform::{FnKeyCallback, FnMods};

type CGEventRef = *mut c_void;
type CFMachPortRef = *mut c_void;

const SESSION_TAP: u32 = 1;
const HEAD_INSERT: u32 = 0;
const TAP_DEFAULT: u32 = 0;
const KEY_DOWN: u32 = 10;
const KEY_UP: u32 = 11;
/// NX_SYSDEFINED: media and brightness keys.
const SYSTEM_DEFINED: u32 = 14;
const TAP_DISABLED_BY_TIMEOUT: u32 = 0xFFFF_FFFE;
const TAP_DISABLED_BY_USER_INPUT: u32 = 0xFFFF_FFFF;
const FIELD_KEYCODE: u32 = 9;
const FIELD_AUTOREPEAT: u32 = 8;
/// NSEventSubtypeScreenChanged, the subtype media keys use.
const MEDIA_KEY_SUBTYPE: i16 = 8;

#[link(name = "CoreGraphics", kind = "framework")]
extern "C" {
    fn CGEventTapCreate(
        tap: u32,
        place: u32,
        options: u32,
        events_of_interest: u64,
        callback: extern "C" fn(*mut c_void, u32, CGEventRef, *mut c_void) -> CGEventRef,
        user_info: *mut c_void,
    ) -> CFMachPortRef;
    fn CGEventTapEnable(tap: CFMachPortRef, enable: bool);
    fn CGEventGetIntegerValueField(event: CGEventRef, field: u32) -> i64;
    fn CGEventGetFlags(event: CGEventRef) -> u64;
}

#[link(name = "CoreFoundation", kind = "framework")]
extern "C" {
    static kCFRunLoopCommonModes: *const c_void;
    fn CFMachPortCreateRunLoopSource(
        alloc: *const c_void,
        port: CFMachPortRef,
        order: isize,
    ) -> *mut c_void;
    fn CFRunLoopGetCurrent() -> *mut c_void;
    fn CFRunLoopAddSource(rl: *mut c_void, source: *mut c_void, mode: *const c_void);
    fn CFRunLoopRun();
}

static CALLBACK: OnceLock<FnKeyCallback> = OnceLock::new();
static STARTED: AtomicBool = AtomicBool::new(false);
static TAP: AtomicPtr<c_void> = AtomicPtr::new(std::ptr::null_mut());

/// Key codes the F-row sends without `fn` (keyDown/keyUp events).
fn fkey_for_keycode(code: i64) -> Option<u8> {
    match code {
        160 => Some(3), // Mission Control
        131 => Some(4), // Launchpad (older keyboards)
        177 => Some(4), // Spotlight
        176 => Some(5), // Dictation
        178 => Some(6), // Do Not Disturb
        _ => None,
    }
}

/// Media keys (NX_KEYTYPE_*) the F-row sends without `fn`.
fn fkey_for_media(key: i64) -> Option<u8> {
    match key {
        3 => Some(1),       // brightness down
        2 => Some(2),       // brightness up
        18 | 20 => Some(7), // previous / rewind
        16 => Some(8),      // play
        17 | 19 => Some(9), // next / fast forward
        7 => Some(10),      // mute
        1 => Some(11),      // volume down
        0 => Some(12),      // volume up
        _ => None,
    }
}

fn mods(flags: u64) -> FnMods {
    FnMods {
        shift: flags & 0x0002_0000 != 0,
        control: flags & 0x0004_0000 != 0,
        alt: flags & 0x0008_0000 != 0,
        command: flags & 0x0010_0000 != 0,
    }
}

/// (F key number, pressed, auto-repeat) for an F-row key sent without `fn`.
fn decode(kind: u32, event: CGEventRef) -> Option<(u8, bool, bool)> {
    match kind {
        KEY_DOWN | KEY_UP => {
            let code = unsafe { CGEventGetIntegerValueField(event, FIELD_KEYCODE) };
            let repeat = unsafe { CGEventGetIntegerValueField(event, FIELD_AUTOREPEAT) } != 0;
            fkey_for_keycode(code).map(|f| (f, kind == KEY_DOWN, repeat))
        }
        SYSTEM_DEFINED => objc2::rc::autoreleasepool(|_| {
            let cg = unsafe { &*(event as *const CGEvent) };
            let ns = NSEvent::eventWithCGEvent(cg)?;
            if ns.subtype().0 != MEDIA_KEY_SUBTYPE {
                return None;
            }
            let data = ns.data1() as i64;
            let key = (data & 0xFFFF_0000) >> 16;
            let state = (data & 0xFF00) >> 8;
            let down = state == 0x0A;
            if !down && state != 0x0B {
                return None;
            }
            fkey_for_media(key).map(|f| (f, down, data & 0x1 != 0))
        }),
        _ => None,
    }
}

extern "C" fn on_event(
    _proxy: *mut c_void,
    kind: u32,
    event: CGEventRef,
    _user: *mut c_void,
) -> CGEventRef {
    // macOS turns a slow or interrupted tap off; turn it back on.
    if kind == TAP_DISABLED_BY_TIMEOUT || kind == TAP_DISABLED_BY_USER_INPUT {
        let tap = TAP.load(Ordering::Relaxed);
        if !tap.is_null() {
            unsafe { CGEventTapEnable(tap, true) };
        }
        return event;
    }
    let Some((fkey, down, repeat)) = decode(kind, event) else {
        return event;
    };
    let Some(cb) = CALLBACK.get() else {
        return event;
    };
    let m = mods(unsafe { CGEventGetFlags(event) });
    if cb(fkey, m, down && !repeat) {
        std::ptr::null_mut() // swallowed: brightness, volume etc. do not react
    } else {
        event
    }
}

/// Starts the tap. `cb(fkey, mods, pressed)` returns whether the key is a
/// Domanage hotkey (then it is swallowed); `pressed` is true only for the
/// first key-down, not for key-up or auto-repeat. Needs the Accessibility
/// permission; returns false without it, so it can be retried later.
pub fn start_fn_key_tap(cb: FnKeyCallback) -> bool {
    if STARTED.load(Ordering::Acquire) {
        return true;
    }
    let _ = CALLBACK.set(cb);
    let (tx, rx) = std::sync::mpsc::channel::<bool>();
    std::thread::spawn(move || unsafe {
        let mask = (1u64 << KEY_DOWN) | (1u64 << KEY_UP) | (1u64 << SYSTEM_DEFINED);
        let tap = CGEventTapCreate(
            SESSION_TAP,
            HEAD_INSERT,
            TAP_DEFAULT,
            mask,
            on_event,
            std::ptr::null_mut(),
        );
        if tap.is_null() {
            let _ = tx.send(false);
            return;
        }
        TAP.store(tap, Ordering::Relaxed);
        let source = CFMachPortCreateRunLoopSource(std::ptr::null(), tap, 0);
        CFRunLoopAddSource(CFRunLoopGetCurrent(), source, kCFRunLoopCommonModes);
        CGEventTapEnable(tap, true);
        let _ = tx.send(true);
        CFRunLoopRun();
    });
    let ok = rx.recv().unwrap_or(false);
    if ok {
        STARTED.store(true, Ordering::Release);
    }
    ok
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_the_f_row_of_current_mac_keyboards() {
        // Codes recorded from a MacBook keyboard without fn, F1..F8.
        assert_eq!(fkey_for_media(3), Some(1));
        assert_eq!(fkey_for_media(2), Some(2));
        assert_eq!(fkey_for_keycode(160), Some(3));
        assert_eq!(fkey_for_keycode(177), Some(4));
        assert_eq!(fkey_for_keycode(176), Some(5));
        assert_eq!(fkey_for_keycode(178), Some(6));
        assert_eq!(fkey_for_media(20), Some(7));
        assert_eq!(fkey_for_media(16), Some(8));
        // Ordinary keys are never touched.
        assert_eq!(fkey_for_keycode(0), None);
        assert_eq!(fkey_for_keycode(122), None);
    }
}

use std::sync::{
    atomic::{AtomicU32, Ordering},
    OnceLock,
};

use windows::core::{w, BOOL, PWSTR};
use windows::Win32::Foundation::{CloseHandle, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::{
    AttachThreadInput, GetCurrentThreadId, OpenProcess, QueryFullProcessImageNameW,
    PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    keybd_event, KEYEVENTF_EXTENDEDKEY, KEYEVENTF_KEYUP, VK_MENU,
};
use windows::Win32::UI::WindowsAndMessaging::*;

use super::{matches_process, AttentionCallback, Foreground, RawWindow};

fn hwnd_from(id: u64) -> HWND {
    HWND(id as usize as *mut core::ffi::c_void)
}

fn id_from(hwnd: HWND) -> u64 {
    hwnd.0 as usize as u64
}

fn window_pid(hwnd: HWND) -> u32 {
    let mut pid = 0u32;
    unsafe { GetWindowThreadProcessId(hwnd, Some(&mut pid)) };
    pid
}

fn process_path(pid: u32) -> Option<String> {
    unsafe {
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut buf = [0u16; 1024];
        let mut len = buf.len() as u32;
        let res = QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut len);
        let _ = CloseHandle(h);
        res.ok()?;
        Some(String::from_utf16_lossy(&buf[..len as usize]))
    }
}

fn window_title(hwnd: HWND) -> String {
    let mut buf = [0u16; 512];
    let n = unsafe { GetWindowTextW(hwnd, &mut buf) };
    String::from_utf16_lossy(&buf[..n.max(0) as usize])
}

unsafe extern "system" fn collect(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let out = &mut *(lparam.0 as *mut Vec<HWND>);
    out.push(hwnd);
    BOOL(1)
}

pub fn list_windows(process_names: &[String]) -> Vec<RawWindow> {
    let mut hwnds: Vec<HWND> = Vec::new();
    unsafe {
        let _ = EnumWindows(Some(collect), LPARAM(&mut hwnds as *mut _ as isize));
    }
    let mut out = Vec::new();
    let mut checked: Vec<(u32, bool)> = Vec::new();
    for hwnd in hwnds {
        unsafe {
            if !IsWindowVisible(hwnd).as_bool() {
                continue;
            }
            // Só janelas principais (sem dono), como as que aparecem no Alt+Tab.
            if GetWindow(hwnd, GW_OWNER).is_ok_and(|o| !o.is_invalid()) {
                continue;
            }
        }
        let pid = window_pid(hwnd);
        let is_game = match checked.iter().find(|(p, _)| *p == pid) {
            Some((_, m)) => *m,
            None => {
                let m = process_path(pid).is_some_and(|p| matches_process(&p, process_names));
                checked.push((pid, m));
                m
            }
        };
        if !is_game {
            continue;
        }
        let title = window_title(hwnd);
        if title.is_empty() {
            continue;
        }
        out.push(RawWindow { id: id_from(hwnd), pid, title });
    }
    out
}

pub fn foreground() -> Option<Foreground> {
    let hwnd = unsafe { GetForegroundWindow() };
    if hwnd.is_invalid() {
        return None;
    }
    Some(Foreground { id: id_from(hwnd), pid: window_pid(hwnd) })
}

pub fn focus(id: u64) -> bool {
    let hwnd = hwnd_from(id);
    unsafe {
        if !IsWindow(Some(hwnd)).as_bool() {
            return false;
        }
        if IsIconic(hwnd).as_bool() {
            let _ = ShowWindow(hwnd, SW_RESTORE);
        }
        if GetForegroundWindow() == hwnd {
            return true;
        }
        if SetForegroundWindow(hwnd).as_bool() && GetForegroundWindow() == hwnd {
            return true;
        }

        // O Windows bloqueia SetForegroundWindow de processos em segundo plano.
        // Contorno 1: compartilhar a fila de entrada com a janela em foco.
        let fg_thread = GetWindowThreadProcessId(GetForegroundWindow(), None);
        let me = GetCurrentThreadId();
        let attached = fg_thread != 0 && fg_thread != me && AttachThreadInput(me, fg_thread, true).as_bool();
        let _ = BringWindowToTop(hwnd);
        let _ = SetForegroundWindow(hwnd);
        if attached {
            let _ = AttachThreadInput(me, fg_thread, false);
        }
        if GetForegroundWindow() == hwnd {
            return true;
        }

        // Contorno 2: um toque na tecla Alt libera a troca de foco.
        keybd_event(VK_MENU.0 as u8, 0, KEYEVENTF_EXTENDEDKEY, 0);
        keybd_event(VK_MENU.0 as u8, 0, KEYEVENTF_EXTENDEDKEY | KEYEVENTF_KEYUP, 0);
        let _ = SetForegroundWindow(hwnd);
        GetForegroundWindow() == hwnd
    }
}

// ---- Pedidos de atenção (janela piscando na barra de tarefas) ----

const HSHELL_FLASH: usize = 0x8006; // HSHELL_REDRAW | HSHELL_HIGHBIT

static SHELL_MSG: AtomicU32 = AtomicU32::new(0);
static CALLBACK: OnceLock<AttentionCallback> = OnceLock::new();

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    let shell = SHELL_MSG.load(Ordering::Relaxed);
    if shell != 0 && msg == shell && wparam.0 == HSHELL_FLASH {
        if let Some(cb) = CALLBACK.get() {
            cb(lparam.0 as usize as u64);
        }
        return LRESULT(0);
    }
    DefWindowProcW(hwnd, msg, wparam, lparam)
}

/// Cria uma janela oculta registrada como "shell hook" para receber
/// HSHELL_FLASH, que o Windows envia quando uma janela pisca.
pub fn start_attention_listener(cb: AttentionCallback) -> bool {
    if CALLBACK.set(cb).is_err() {
        return false;
    }
    let (tx, rx) = std::sync::mpsc::channel::<bool>();
    std::thread::spawn(move || unsafe {
        let Ok(module) = GetModuleHandleW(None) else {
            let _ = tx.send(false);
            return;
        };
        let class = w!("OrganizadorContasShellHook");
        let wc = WNDCLASSW {
            lpfnWndProc: Some(wndproc),
            hInstance: module.into(),
            lpszClassName: class,
            ..Default::default()
        };
        RegisterClassW(&wc);
        let hwnd = match CreateWindowExW(
            WINDOW_EX_STYLE::default(),
            class,
            w!(""),
            WINDOW_STYLE::default(),
            0,
            0,
            0,
            0,
            None,
            None,
            Some(module.into()),
            None,
        ) {
            Ok(h) => h,
            Err(_) => {
                let _ = tx.send(false);
                return;
            }
        };
        SHELL_MSG.store(RegisterWindowMessageW(w!("SHELLHOOK")), Ordering::Relaxed);
        let ok = RegisterShellHookWindow(hwnd).as_bool();
        let _ = tx.send(ok);
        if !ok {
            return;
        }
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    });
    rx.recv().unwrap_or(false)
}

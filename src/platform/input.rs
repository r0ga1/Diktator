use crate::{
    app::{App, Control},
    edit,
    store::{self, Shortcut},
};
use std::{
    ptr::null_mut,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, OnceLock,
    },
    thread,
};
use windows_sys::Win32::{
    Foundation::*,
    System::Threading::*,
    UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
};
const OUR_INPUT: usize = 0xD17A7040;
static APP: OnceLock<Arc<App>> = OnceLock::new();
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Target {
    pub window: isize,
    pub focus: isize,
}
pub fn target() -> Target {
    unsafe {
        let top = GetForegroundWindow();
        if top.is_null() {
            return Target::default();
        }
        let mut pid = 0;
        let tid = GetWindowThreadProcessId(top, &mut pid);
        if pid == GetCurrentProcessId()
            || APP
                .get()
                .is_some_and(|a| a.main_window.load(Ordering::Relaxed) == top as isize)
        {
            return Target::default();
        }
        let mut info: GUITHREADINFO = std::mem::zeroed();
        info.cbSize = std::mem::size_of::<GUITHREADINFO>() as u32;
        if GetGUIThreadInfo(tid, &mut info) == 0 {
            return Target::default();
        }
        Target {
            window: top as isize,
            focus: info.hwndFocus as isize,
        }
    }
}
pub fn same_target(current: Target, anchor: Target) -> bool {
    anchor.window != 0
        && current.window == anchor.window
        && (current.focus == anchor.focus || current.focus == 0)
}
pub fn paste_target(current: Target, anchor: Target) -> bool {
    current.window != 0 && (current.focus != 0 || current.window == anchor.window)
}
pub fn is_paused(a: &App) -> bool {
    if a.input_paused.load(Ordering::SeqCst) {
        return true;
    }
    let s = a.snapshot();
    if s.phase != crate::app::Phase::Recording {
        return false;
    }
    match s.output_mode {
        crate::store::OutputMode::Live => !same_target(target(), s.anchor),
        crate::store::OutputMode::Paste => !paste_target(target(), s.anchor),
        crate::store::OutputMode::Clipboard => false,
    }
}
fn is_non_typing_key(vk: u32) -> bool {
    matches!(vk, 0x13 | 0x14 | 0x2C | 0x5F | 0x90 | 0x91 | 0xA6..=0xB7)
}
pub fn modifiers() -> u32 {
    unsafe {
        let down = |k| GetAsyncKeyState(k) as u16 & 0x8000 != 0;
        (if down(0x12) { 1 } else { 0 })
            | (if down(0x11) { 2 } else { 0 })
            | (if down(0x10) { 4 } else { 0 })
            | (if down(0x5b) || down(0x5c) { 8 } else { 0 })
    }
}
fn key(vk: u16, scan: u16, flags: u32) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk,
                wScan: scan,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: OUR_INPUT,
            },
        },
    }
}
/// Paste only a clipboard value written successfully by the caller. The tagged
/// Ctrl+V sequence bypasses our physical-input pause hook, never the external-target guard.
pub fn paste_clipboard(anchor: Target, paused: &AtomicBool) -> Result<bool, String> {
    if paused.load(Ordering::SeqCst) {
        return Err("Automatische Eingabe pausiert. Fertiger Text bleibt in der Zwischenablage und im Verlauf.".into());
    }
    if !paste_target(target(), anchor) {
        return Ok(false);
    }
    if modifiers() != 0 {
        return Ok(false);
    }
    let events = [
        key(VK_CONTROL, 0, 0),
        key(0x56, 0, 0),
        key(0x56, 0, KEYEVENTF_KEYUP),
        key(VK_CONTROL, 0, KEYEVENTF_KEYUP),
    ];
    let count = unsafe {
        SendInput(
            events.len() as u32,
            events.as_ptr(),
            std::mem::size_of::<INPUT>() as i32,
        )
    };
    if count != events.len() as u32 {
        // Always release our Ctrl key if Windows accepted only part of the batch.
        let release = key(VK_CONTROL, 0, KEYEVENTF_KEYUP);
        unsafe {
            SendInput(1, &release, std::mem::size_of::<INPUT>() as i32);
        }
        paused.store(true, Ordering::SeqCst);
        return Err("Windows hat automatisches Einfügen blockiert. Text bleibt in der Zwischenablage und im Verlauf.".into());
    }
    Ok(true)
}
pub fn apply_text(
    anchor: Target,
    old: &str,
    new: &str,
    paused: &AtomicBool,
) -> Result<bool, String> {
    if old == new {
        return Ok(true);
    }
    if paused.load(Ordering::SeqCst) {
        return Err("Automatische Eingabe pausiert: Tastatur wurde während des Diktats bedient. Fertiger Text bleibt im Verlauf.".into());
    }
    if !same_target(target(), anchor) || modifiers() != 0 {
        return Ok(false);
    }
    let p = edit::patch(old, new);
    let mut events = Vec::with_capacity(p.backspaces * 2 + p.insert.len() * 2);
    for _ in 0..p.backspaces {
        events.push(key(8, 0, 0));
        events.push(key(8, 0, KEYEVENTF_KEYUP));
    }
    for ch in p.insert.encode_utf16() {
        events.push(key(0, ch, KEYEVENTF_UNICODE));
        events.push(key(0, ch, KEYEVENTF_UNICODE | KEYEVENTF_KEYUP));
    }
    if paused.load(Ordering::SeqCst) {
        return Err("Eingabe wurde vor dem Einfügen pausiert.".into());
    }
    if !same_target(target(), anchor) {
        return Ok(false);
    }
    if events.is_empty() {
        return Ok(true);
    }
    let count = unsafe {
        SendInput(
            events.len() as u32,
            events.as_ptr(),
            std::mem::size_of::<INPUT>() as i32,
        )
    };
    if count != events.len() as u32 {
        paused.store(true, Ordering::SeqCst);
        return Err("Windows hat die Texteingabe blockiert. Das Zielprogramm darf nicht mit höheren Administratorrechten laufen.".into());
    }
    Ok(true)
}
/// Cancel Windows/Alt's menu action and release the passed-through modifier.
/// Runs on the control thread, never recursively inside the low-level hook.
pub fn complete_modifier_tap(vk: u32) {
    let extended = if matches!(vk, 91 | 92 | 165) {
        KEYEVENTF_EXTENDEDKEY
    } else {
        0
    };
    let events = [
        key(0xfc, 0, 0),
        key(0xfc, 0, KEYEVENTF_KEYUP),
        key(vk as u16, 0, KEYEVENTF_KEYUP | extended),
    ];
    unsafe {
        SendInput(
            events.len() as u32,
            events.as_ptr(),
            std::mem::size_of::<INPUT>() as i32,
        );
    }
}
#[derive(Default)]
struct Keys {
    down: [u64; 4],
    pending: Option<(u32, bool)>,
    held: Option<u32>,
    captured: Option<Shortcut>,
    sides: u32,
}
impl Keys {
    fn event(&mut self, key: u32, down: bool) -> bool {
        let slot = (key / 64) as usize;
        let bit = 1u64 << (key % 64);
        let repeat = down && self.down[slot] & bit != 0;
        if down {
            self.down[slot] |= bit;
            self.sides |= store::side_modifier(key);
        } else {
            self.down[slot] &= !bit;
            self.sides &= !store::side_modifier(key);
        }
        repeat
    }
}
thread_local! {static KEYS:std::cell::RefCell<Keys>=std::cell::RefCell::new(Keys::default());}
unsafe extern "system" fn keyboard(code: i32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if code < 0 {
        return CallNextHookEx(null_mut(), code, wp, lp);
    }
    let Some(a) = APP.get() else {
        return CallNextHookEx(null_mut(), code, wp, lp);
    };
    let d = &*(lp as *const KBDLLHOOKSTRUCT);
    if d.dwExtraInfo == OUR_INPUT || d.vkCode > 255 {
        return CallNextHookEx(null_mut(), code, wp, lp);
    }
    let down = matches!(wp as u32, WM_KEYDOWN | WM_SYSKEYDOWN);
    let up = matches!(wp as u32, WM_KEYUP | WM_SYSKEYUP);
    if !down && !up {
        return CallNextHookEx(null_mut(), code, wp, lp);
    }
    let vk = store::physical_key(d.vkCode, d.scanCode, d.flags & LLKHF_EXTENDED != 0);
    // Do not ask GetAsyncKeyState for the key being delivered: Windows has not
    // updated it yet. This hook owns physical press/release state and does no I/O.
    let consume = KEYS.with(|slot| {
        let mut keys = slot.borrow_mut();
        let repeat = keys.event(vk, down);
        let capture = a.capture_shortcut.load(Ordering::Relaxed);
        // AltGr has a synthetic left-Ctrl partner on Windows; capture AltGr
        // itself rather than an accidental Ctrl+Alt binding.
        let sides = if keys.sides & 128 != 0 {
            keys.sides & !16
        } else {
            keys.sides
        };
        if capture > 0 && GetForegroundWindow() as isize != a.main_window.load(Ordering::Relaxed) {
            a.capture_shortcut.store(0, Ordering::SeqCst);
            keys.captured = None;
        } else if capture > 0 {
            if down && !repeat {
                let shortcut = Shortcut {
                    key: vk,
                    modifiers: store::without_key(sides, vk),
                };
                if store::modifier(vk) == 0 {
                    a.capture_shortcut.store(0, Ordering::SeqCst);
                    let _ = a.control.send(Control::SetShortcut(shortcut));
                    keys.captured = None;
                } else {
                    keys.captured = Some(shortcut);
                }
            }
            if up && keys.captured.is_some_and(|s| s.key == vk) {
                let shortcut = keys.captured.take().unwrap();
                a.capture_shortcut.store(0, Ordering::SeqCst);
                let _ = a.control.send(Control::SetShortcut(shortcut));
            }
            // Release events remain swallowed after capture ends (see held).
            if down {
                keys.held = Some(vk);
            } else if keys.held == Some(vk) {
                keys.held = None;
            }
            return true;
        }
        if keys.held == Some(vk) {
            if up {
                keys.held = None;
            }
            return true;
        }
        if let Some((key, used)) = keys.pending.as_mut() {
            if *key == vk && up {
                let trigger = !*used;
                keys.pending = None;
                if trigger {
                    let _ = a.control.send(if matches!(vk, 91 | 92 | 164 | 165) {
                        Control::ModifierTap(vk)
                    } else {
                        Control::Toggle
                    });
                }
                // Modifier taps pass through normally, so Ctrl+C/V and Shift
                // never require replaying SendInput recursively inside the hook.
                return trigger && matches!(vk, 91 | 92 | 164 | 165);
            }
            if down && *key != vk {
                *used = true;
            }
        }
        if down && !repeat {
            let shortcut = App::decode_shortcut(a.record_key.load(Ordering::Relaxed));
            if store::shortcut_matches(shortcut, vk, sides) {
                if shortcut.modifiers == 0 && store::modifier(vk) != 0 {
                    keys.pending = Some((vk, false));
                    return false;
                }
                keys.held = Some(vk);
                let _ = a.control.send(Control::Toggle);
                return true;
            }
            if store::modifier(vk) == 0
                && !is_non_typing_key(vk)
                && a.insertion_active.load(Ordering::SeqCst)
            {
                a.input_paused.store(true, Ordering::SeqCst);
            }
        }
        false
    });
    if consume {
        1
    } else {
        CallNextHookEx(null_mut(), code, wp, lp)
    }
}
pub fn start_hooks(a: Arc<App>) {
    let _ = APP.set(a.clone());
    thread::spawn(move || unsafe {
        a.hook_thread.store(GetCurrentThreadId(), Ordering::SeqCst);
        let module = crate::platform::main_module();
        let keyboard = SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard), module, 0);
        if keyboard.is_null() {
            a.fail("Globale Eingabeüberwachung konnte nicht gestartet werden. Diktieren ist zum Schutz des Zielfelds deaktiviert.".into());
            a.hooks_ready.store(false, Ordering::SeqCst);
        } else {
            a.hooks_ready.store(true, Ordering::SeqCst)
        }
        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        if !keyboard.is_null() {
            UnhookWindowsHookEx(keyboard);
        }
    });
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn target_matching_handles_focus_flicker_and_paste_retarget() {
        let anchor = Target {
            window: 100,
            focus: 200,
        };
        assert!(same_target(anchor, anchor));
        assert!(same_target(
            Target {
                window: 100,
                focus: 0,
            },
            anchor
        ));
        assert!(!same_target(
            Target {
                window: 100,
                focus: 201,
            },
            anchor
        ));
        assert!(!same_target(
            Target {
                window: 101,
                focus: 200,
            },
            anchor
        ));
        assert!(paste_target(
            Target {
                window: 101,
                focus: 300,
            },
            anchor
        ));
        assert!(paste_target(
            Target {
                window: 100,
                focus: 0,
            },
            anchor
        ));
        assert!(!paste_target(Target::default(), anchor));
        assert!(!paste_target(
            Target {
                window: 101,
                focus: 0,
            },
            anchor
        ));
    }
}

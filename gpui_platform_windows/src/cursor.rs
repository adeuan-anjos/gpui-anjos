//! The open and closed hands. Windows has no system cursor for either, so they
//! ship with the crate (`cursors/draw.py` draws them) and are loaded at the size
//! the system cursors have on the monitor under the pointer.

use std::{collections::HashMap, sync::Mutex};

use gpui::CursorStyle;
use gpui_util::ResultExt;
use windows::Win32::{
    Foundation::POINT,
    Graphics::Gdi::{MONITOR_DEFAULTTONEAREST, MonitorFromPoint},
    UI::{
        HiDpi::{GetDpiForMonitor, GetSystemMetricsForDpi, MDT_EFFECTIVE_DPI},
        WindowsAndMessaging::*,
    },
};

use crate::wrapper::SafeCursor;

const OPEN: &[u8] = include_bytes!("cursors/hand_open.cur");
const CLOSED: &[u8] = include_bytes!("cursors/hand_closed.cur");

/// The cursor for `style`, if it is one of the hands and could be created.
/// Handles live as long as the process, one per hand and size.
pub(crate) fn hand_cursor(style: CursorStyle) -> Option<HCURSOR> {
    static LOADED: Mutex<Option<HashMap<(bool, i32), SafeCursor>>> = Mutex::new(None);
    let closed = match style {
        CursorStyle::OpenHand => false,
        CursorStyle::ClosedHand => true,
        _ => return None,
    };
    let size = cursor_size();
    let mut loaded = LOADED.lock().ok()?;
    let loaded = loaded.get_or_insert_default();
    if let Some(cursor) = loaded.get(&(closed, size)) {
        return Some(**cursor);
    }
    let cursor = create(if closed { CLOSED } else { OPEN }, size)?;
    loaded.insert((closed, size), cursor.into());
    Some(cursor)
}

fn cursor_size() -> i32 {
    let mut point = POINT::default();
    let (mut dpi, mut dpi_y) = (USER_DEFAULT_SCREEN_DPI, USER_DEFAULT_SCREEN_DPI);
    unsafe {
        // Fails while another desktop has the input; the primary monitor will do.
        let _ = GetCursorPos(&mut point);
        let monitor = MonitorFromPoint(point, MONITOR_DEFAULTTONEAREST);
        GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dpi, &mut dpi_y).log_err();
        GetSystemMetricsForDpi(SM_CXCURSOR, dpi).max(1)
    }
}

/// Picks the smallest image of the `.cur` file that covers `size`.
fn create(file: &[u8], size: i32) -> Option<HCURSOR> {
    let u16_at = |at: usize| Some(u16::from_le_bytes(file.get(at..at + 2)?.try_into().ok()?));
    let u32_at = |at: usize| Some(u32::from_le_bytes(file.get(at..at + 4)?.try_into().ok()?));
    let count = u16_at(4)? as usize;
    let entry = (0..count)
        .map(|ix| 6 + ix * 16)
        .find(|&at| file.get(at).is_some_and(|&width| i32::from(width) >= size))
        .unwrap_or(6 + count.checked_sub(1)? * 16);
    let (length, offset) = (u32_at(entry + 8)? as usize, u32_at(entry + 12)? as usize);
    // As a resource, a cursor is its hotspot followed by the image.
    let mut resource = file.get(entry + 4..entry + 8)?.to_vec();
    resource.extend_from_slice(file.get(offset..offset + length)?);
    let icon = unsafe {
        CreateIconFromResourceEx(&resource, false, 0x0003_0000, size, size, LR_DEFAULTCOLOR)
    }
    .log_err()?;
    Some(HCURSOR(icon.0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::Graphics::Gdi::{BITMAP, DeleteObject, GetObjectW};

    #[test]
    fn hands_are_created_at_every_size() {
        for file in [OPEN, CLOSED] {
            for size in [32, 40, 48, 56, 64, 72, 96, 128, 160] {
                let cursor = create(file, size).unwrap();
                let mut info = ICONINFO::default();
                let mut bitmap = BITMAP::default();
                unsafe {
                    GetIconInfo(HICON(cursor.0), &mut info).unwrap();
                    GetObjectW(
                        info.hbmColor.into(),
                        size_of::<BITMAP>() as i32,
                        Some((&raw mut bitmap).cast()),
                    );
                    let _ = DeleteObject(info.hbmColor.into());
                    let _ = DeleteObject(info.hbmMask.into());
                    DestroyCursor(cursor).unwrap();
                }
                assert!(!info.fIcon.as_bool());
                assert_eq!((bitmap.bmWidth, bitmap.bmHeight), (size, size));
                let middle = size as u32 / 2;
                assert!(
                    info.xHotspot.abs_diff(middle) <= 1,
                    "{size}: {}",
                    info.xHotspot
                );
                assert!(
                    info.yHotspot.abs_diff(middle) <= 1,
                    "{size}: {}",
                    info.yHotspot
                );
            }
        }
    }
}

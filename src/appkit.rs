//! The AppKit pieces the app reaches for directly, in one place: a GPUI window's NSWindow
//! and content view, and the geometry types AppKit messages take and return. Every raw
//! AppKit call elsewhere starts from these.

use objc2::runtime::AnyObject;
use objc2::{Encode, Encoding, RefEncode, msg_send};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};

/// `NSPoint` (`CGPoint`).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct NSPoint {
    pub x: f64,
    pub y: f64,
}

/// `NSSize` (`CGSize`).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct NSSize {
    pub width: f64,
    pub height: f64,
}

/// `NSRect` (`CGRect`).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct NSRect {
    pub origin: NSPoint,
    pub size: NSSize,
}

impl NSRect {
    #[cfg_attr(test, allow(dead_code))] // only the Mac web view uses it
    pub fn new(x: f64, y: f64, width: f64, height: f64) -> Self {
        Self {
            origin: NSPoint { x, y },
            size: NSSize { width, height },
        }
    }
}

// SAFETY: the encodings of these structs on 64-bit macOS, whose layouts the `repr(C)`
// structs above match.
unsafe impl Encode for NSPoint {
    const ENCODING: Encoding = Encoding::Struct("CGPoint", &[f64::ENCODING, f64::ENCODING]);
}
// SAFETY: CGSize's encoding on 64-bit macOS, which the `repr(C)` NSSize above matches.
unsafe impl Encode for NSSize {
    const ENCODING: Encoding = Encoding::Struct("CGSize", &[f64::ENCODING, f64::ENCODING]);
}
// SAFETY: CGRect's encoding on 64-bit macOS, which the `repr(C)` NSRect above matches.
unsafe impl Encode for NSRect {
    const ENCODING: Encoding = Encoding::Struct("CGRect", &[NSPoint::ENCODING, NSSize::ENCODING]);
}

/// CoreGraphics' opaque CGImage, only ever behind a pointer (`CGImageRef`).
pub enum CGImage {}
// SAFETY: `CGImageRef`'s encoding, `^{CGImage=}`, which debug builds check messages against.
unsafe impl RefEncode for CGImage {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Encoding::Struct("CGImage", &[]));
}

/// The window's content view (GPUI's view), if it has one.
pub fn ns_view(window: &gpui::Window) -> Option<*mut AnyObject> {
    let handle = HasWindowHandle::window_handle(window).ok()?;
    let RawWindowHandle::AppKit(handle) = handle.as_raw() else {
        return None;
    };
    Some(handle.ns_view.as_ptr() as *mut AnyObject)
}

/// The window's NSWindow, if it has one. Only valid while `window` is (GPUI hands out a
/// `&Window` on the main thread only).
pub fn ns_window(window: &gpui::Window) -> Option<*mut AnyObject> {
    let view = ns_view(window)?;
    // SAFETY: the live content view of this window, on the main thread.
    let found: *mut AnyObject = unsafe { msg_send![view, window] };
    (!found.is_null()).then_some(found)
}

//! macOS: Nimbra's icon in the menu bar (`NSStatusItem`), a template image so it follows
//! the menu bar's colours, with a menu: Open Nimbra, Check for Mail, Quit Nimbra. The Dock
//! icon stays; closing the window hides it, as it always has.

use std::cell::Cell;

use objc2::runtime::ClassBuilder;
use objc2::runtime::{AnyClass, AnyObject, Sel};
use objc2::{class, msg_send, sel};

use super::Clicked;
use crate::integration::{Event, post};

/// The class that hears the menu's items.
const TARGET: &std::ffi::CStr = c"NimbraTrayTarget";

/// The menu's labels, in the app's language.
pub struct Labels {
    pub open: String,
    pub check: String,
    pub quit: String,
}

thread_local! {
    /// The status item, while it shows (retained).
    static ITEM: Cell<usize> = const { Cell::new(0) };
}

/// An NSString of `text` (autoreleased).
unsafe fn ns_string(text: &str) -> *mut AnyObject {
    // SAFETY: the caller's; `text` is valid UTF-8 for its length.
    unsafe {
        let object: *mut AnyObject = msg_send![class!(NSString), alloc];
        let object: *mut AnyObject = msg_send![object,
            initWithBytes: text.as_ptr().cast::<std::ffi::c_void>(),
                   length: text.len(),
                 encoding: 4usize];
        msg_send![object, autorelease]
    }
}

extern "C" fn open(_: &AnyObject, _: Sel, _: *mut AnyObject) {
    post(Event::Tray(Clicked::Open));
}

extern "C" fn check(_: &AnyObject, _: Sel, _: *mut AnyObject) {
    post(Event::Tray(Clicked::Check));
}

extern "C" fn quit(_: &AnyObject, _: Sel, _: *mut AnyObject) {
    post(Event::Tray(Clicked::Quit));
}

/// The menu's target, made once and kept for the life of the app.
fn target() -> Option<*mut AnyObject> {
    if AnyClass::get(TARGET).is_none() {
        let mut decl = ClassBuilder::new(TARGET, class!(NSObject))?;
        // SAFETY: the signatures match an action's (`-(void)name:(id)sender`).
        unsafe {
            decl.add_method(sel!(openNimbra:), open as extern "C" fn(_, _, _));
            decl.add_method(sel!(checkMail:), check as extern "C" fn(_, _, _));
            decl.add_method(sel!(quitNimbra:), quit as extern "C" fn(_, _, _));
        }
        decl.register();
    }
    thread_local! {
        static MADE: Cell<usize> = const { Cell::new(0) };
    }
    let made = MADE.with(Cell::get);
    if made != 0 {
        return Some(made as *mut AnyObject);
    }
    let class = AnyClass::get(TARGET)?;
    // SAFETY: main thread; a new NSObject of our class, kept (never released).
    let object: *mut AnyObject = unsafe { msg_send![class, new] };
    (!object.is_null()).then(|| {
        MADE.with(|m| m.set(object as usize));
        object
    })
}

/// Shows the icon. False when the menu bar would not take it.
pub fn install(labels: Labels) -> bool {
    if ITEM.with(Cell::get) != 0 {
        return true;
    }
    let Some(target) = target() else {
        return false;
    };
    // SAFETY: main thread; AppKit objects made and wired here, the item retained in ITEM.
    unsafe {
        let bar: *mut AnyObject = msg_send![class!(NSStatusBar), systemStatusBar];
        // NSVariableStatusItemLength.
        let item: *mut AnyObject = msg_send![bar, statusItemWithLength: -1.0f64];
        if item.is_null() {
            return false;
        }
        let item: *mut AnyObject = msg_send![item, retain];
        let button: *mut AnyObject = msg_send![item, button];
        if !button.is_null() {
            let bytes = include_bytes!("../assets/tray-macos.png");
            let data: *mut AnyObject = msg_send![class!(NSData),
                dataWithBytes: bytes.as_ptr().cast::<std::ffi::c_void>(), length: bytes.len()];
            let image: *mut AnyObject = msg_send![class!(NSImage), alloc];
            let image: *mut AnyObject = msg_send![image, initWithData: data];
            if !image.is_null() {
                // 24 by 18 points (the PNG is drawn at 2x, from Figma's Menu bar icon ·
                // macOS); a template takes the bar's colour.
                let _: () =
                    msg_send![image, setSize: crate::appkit::NSSize { width: 24., height: 18. }];
                let _: () = msg_send![image, setTemplate: true];
                let _: () = msg_send![button, setImage: image];
                let _: () = msg_send![image, release];
            }
            let _: () = msg_send![button, setToolTip: ns_string("Nimbra")];
        }
        let menu: *mut AnyObject = msg_send![class!(NSMenu), new];
        let empty = ns_string("");
        for (label, action) in [
            (labels.open.as_str(), Some(sel!(openNimbra:))),
            (labels.check.as_str(), Some(sel!(checkMail:))),
            ("", None),
            (labels.quit.as_str(), Some(sel!(quitNimbra:))),
        ] {
            let entry: *mut AnyObject = match action {
                Some(action) => {
                    let entry: *mut AnyObject = msg_send![class!(NSMenuItem), alloc];
                    let entry: *mut AnyObject = msg_send![entry,
                        initWithTitle: ns_string(label), action: action, keyEquivalent: empty];
                    let _: () = msg_send![entry, setTarget: target];
                    msg_send![entry, autorelease]
                }
                None => msg_send![class!(NSMenuItem), separatorItem],
            };
            let _: () = msg_send![menu, addItem: entry];
        }
        let _: () = msg_send![item, setMenu: menu];
        let _: () = msg_send![menu, release];
        ITEM.with(|i| i.set(item as usize));
    }
    true
}

/// Takes the icon out of the menu bar.
pub fn remove() {
    let item = ITEM.with(|i| i.replace(0)) as *mut AnyObject;
    if item.is_null() {
        return;
    }
    // SAFETY: main thread; the item retained by `install`.
    unsafe {
        let bar: *mut AnyObject = msg_send![class!(NSStatusBar), systemStatusBar];
        let _: () = msg_send![bar, removeStatusItem: item];
        let _: () = msg_send![item, release];
    }
}

/// Every Mac has a menu bar.
pub fn available() -> bool {
    true
}

//! macOS Launch Services integration for the local AppBrowser prototype.
//!
//! Finder and `open` do not pass the selected document as a normal command-line
//! argument. They send an AppKit `application:openURLs:` event to the
//! NSApplication delegate.
//!
//! Winit installs its own NSApplication delegate, and its event dispatch
//! relies on that object, so replacing the delegate would crash. Instead we
//! add the optional `application:openURLs:` method to the existing delegate
//! class at runtime. The implementation only enqueues URL strings; the eframe
//! app polls the queue on the main thread and performs the actual loading, so
//! AppKit never calls into the egui app directly.

use std::cell::RefCell;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock};

use anyhow::{Result, anyhow};
use objc2::runtime::{AnyClass, AnyObject, Sel};
use objc2::{AnyThread, ClassType, MainThreadOnly, define_class, msg_send, sel};
use objc2_app_kit::{
    NSApplication, NSApplicationDelegate, NSImage, NSWorkspace, NSWorkspaceIconCreationOptions,
};
use objc2_foundation::{
    MainThreadMarker, NSAppleEventDescriptor, NSAppleEventManager, NSArray, NSObject,
    NSObjectProtocol, NSProcessInfo, NSString, NSURL,
};

static OPEN_URLS: OnceLock<Mutex<Vec<String>>> = OnceLock::new();
static REOPEN_REQUESTS: AtomicUsize = AtomicUsize::new(0);

fn open_urls() -> &'static Mutex<Vec<String>> {
    OPEN_URLS.get_or_init(|| Mutex::new(Vec::new()))
}

const KEY_DIRECT_OBJECT: u32 = u32::from_be_bytes(*b"----");
const INTERNET_EVENT_CLASS: u32 = u32::from_be_bytes(*b"GURL");
const GET_URL_EVENT: u32 = u32::from_be_bytes(*b"GURL");

fn enqueue_url_string(url: String) {
    if let Ok(mut queue) = open_urls().lock() {
        queue.push(url);
    }
}

fn enqueue_reopen_request() {
    REOPEN_REQUESTS.fetch_add(1, Ordering::SeqCst);
}

/// Take the number of app-icon activation requests from Dock/Applications.
///
/// Each request opens a fresh empty AppBrowser window; it never replaces or
/// focuses one of the existing app windows.
pub fn take_reopen_requests() -> usize {
    REOPEN_REQUESTS.swap(0, Ordering::SeqCst)
}

fn enqueue_descriptor_urls(descriptor: &NSAppleEventDescriptor) {
    if let Some(text) = descriptor.stringValue() {
        enqueue_url_string(text.to_string());
        return;
    }
    if let Some(url) = descriptor.fileURLValue()
        && let Some(text) = url.absoluteString()
    {
        enqueue_url_string(text.to_string());
        return;
    }
    for index in 1..=descriptor.numberOfItems() {
        if let Some(item) = descriptor.descriptorAtIndex(index) {
            enqueue_descriptor_urls(&item);
        }
    }
}

thread_local! {
    /// NSAppleEventManager does not retain its handler object.
    static GURL_HANDLER: RefCell<Option<objc2::rc::Retained<OpenDelegate>>> =
        const { RefCell::new(None) };
}

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "ApexAppBrowserOpenDelegate"]
    struct OpenDelegate;

    impl OpenDelegate {
        #[unsafe(method(handleGetURLEvent:withReplyEvent:))]
        fn handle_get_url_event(
            &self,
            event: &NSAppleEventDescriptor,
            _reply_event: &NSAppleEventDescriptor,
        ) {
            if let Some(direct) = event.paramDescriptorForKeyword(KEY_DIRECT_OBJECT) {
                enqueue_descriptor_urls(&direct);
            }
        }
    }

    unsafe impl NSObjectProtocol for OpenDelegate {}

    unsafe impl NSApplicationDelegate for OpenDelegate {
        #[unsafe(method(application:openURLs:))]
        fn application_open_urls(&self, _application: &NSApplication, urls: &NSArray<NSURL>) {
            for index in 0..urls.count() {
                let url = urls.objectAtIndex(index);
                if let Some(text) = url.absoluteString() {
                    enqueue_url_string(text.to_string());
                }
            }
        }

        #[unsafe(method(applicationShouldHandleReopen:hasVisibleWindows:))]
        fn application_should_handle_reopen(
            &self,
            _sender: &NSApplication,
            _has_visible_windows: bool,
        ) -> bool {
            enqueue_reopen_request();
            // The Rust side will open the new window. Suppress AppKit's
            // default reopen behavior so an existing app window is not raised.
            false
        }

    }
);

impl OpenDelegate {
    fn new(mtm: MainThreadMarker) -> objc2::rc::Retained<Self> {
        unsafe { msg_send![super(Self::alloc(mtm).set_ivars(())), init] }
    }
}

/// Install the AppKit delegate that receives document and custom-scheme opens.
///
/// Call this on the main thread after the event loop exists (the eframe app
/// creator is a suitable point).
pub fn install_open_delegate() -> Result<()> {
    let mtm = MainThreadMarker::new()
        .ok_or_else(|| anyhow!("the macOS open handler must be installed on the main thread"))?;
    let application = NSApplication::sharedApplication(mtm);
    let delegate = application
        .delegate()
        .ok_or_else(|| anyhow!("winit did not install its NSApplication delegate"))?;
    let delegate_object: &AnyObject = delegate.as_ref();
    let delegate_class = delegate_object.class();

    add_delegate_method(
        delegate_class,
        sel!(application:openURLs:),
        "application:openURLs:",
    )?;
    add_delegate_method(
        delegate_class,
        sel!(applicationShouldHandleReopen:hasVisibleWindows:),
        "applicationShouldHandleReopen:hasVisibleWindows:",
    )?;

    // AppKit's default kAEGetURL handler is not reliably reaching a method
    // that was added to the delegate after launch. Install a dedicated
    // NSAppleEventManager handler, which replaces the default GURL handler.
    let handler = OpenDelegate::new(mtm);
    let handler_object: &AnyObject =
        unsafe { &*(&*handler as *const OpenDelegate).cast::<AnyObject>() };
    let manager = NSAppleEventManager::sharedAppleEventManager();
    // SAFETY: The handler implements handleGetURLEvent:withReplyEvent: with the
    // exact signature expected by NSAppleEventManager. We retain the handler in
    // thread-local storage because the manager does not own it.
    unsafe {
        manager.setEventHandler_andSelector_forEventClass_andEventID(
            handler_object,
            sel!(handleGetURLEvent:withReplyEvent:),
            INTERNET_EVENT_CLASS,
            GET_URL_EVENT,
        );
    }
    GURL_HANDLER.with(|slot| {
        *slot.borrow_mut() = Some(handler);
    });
    Ok(())
}

fn add_delegate_method(delegate_class: &AnyClass, selector: Sel, name: &str) -> Result<()> {
    if delegate_class.instance_method(selector).is_some() {
        return Ok(());
    }

    let method = OpenDelegate::class()
        .instance_method(selector)
        .ok_or_else(|| anyhow!("missing helper implementation for {name}"))?;
    let implementation = method.implementation();
    // SAFETY:
    // - The helper method uses the same selector and Objective-C signature.
    // - The delegate class is a registered class, and the selector is absent
    //   (checked above), so class_addMethod installs a new method.
    // - The method implementation only uses static storage and ignores self.
    let added = unsafe {
        objc2::ffi::class_addMethod(
            std::ptr::from_ref(delegate_class).cast_mut(),
            selector,
            implementation,
            objc2::ffi::method_getTypeEncoding(method),
        )
    };
    if !added.as_bool() {
        return Err(anyhow!(
            "could not add {name} to winit's NSApplication delegate"
        ));
    }
    Ok(())
}

/// Use the browser name in the macOS application menu and standard menu items.
///
/// This must run before eframe/winit creates its default menu.
pub fn set_process_name(name: &str) {
    NSProcessInfo::processInfo().setProcessName(&NSString::from_str(name));
}

/// Keep the top-level application menu labeled as the browser, not the
/// initial document's window title. Winit creates this menu after the app
/// creator, so this is applied from the first UI frames.
pub fn set_app_menu_title(name: &str) {
    let Some(mtm) = MainThreadMarker::new() else {
        return;
    };
    let application = NSApplication::sharedApplication(mtm);
    if let Some(main_menu) = application.mainMenu()
        && let Some(app_menu_item) = main_menu.itemAtIndex(0)
    {
        app_menu_item.setTitle(&NSString::from_str(name));
    }
}

/// Take the URLs delivered since the last call.
///
/// These are the original absolute URL strings: file URLs for documents opened
/// from Finder, and `app://` URLs for the registered custom scheme.
pub fn take_open_urls() -> Vec<String> {
    match open_urls().lock() {
        Ok(mut queue) => std::mem::take(&mut *queue),
        Err(poisoned) => std::mem::take(&mut *poisoned.into_inner()),
    }
}

/// Apply a per-file Finder icon to an installed APX and/or its app folder.
pub fn set_file_icon(icon_file: &std::path::Path, target: &std::path::Path) -> Result<()> {
    let icon_path = icon_file
        .to_str()
        .ok_or_else(|| anyhow!("icon path is not valid UTF-8: {}", icon_file.display()))?;
    let target_path = target
        .to_str()
        .ok_or_else(|| anyhow!("install path is not valid UTF-8: {}", target.display()))?;
    let image = NSImage::initWithContentsOfFile(NSImage::alloc(), &NSString::from_str(icon_path))
        .ok_or_else(|| anyhow!("Finder could not load the icon {}", icon_file.display()))?;
    let workspace = NSWorkspace::sharedWorkspace();
    let applied = workspace.setIcon_forFile_options(
        Some(&image),
        &NSString::from_str(target_path),
        NSWorkspaceIconCreationOptions(0),
    );
    if !applied {
        anyhow::bail!("Finder refused the icon for {}", target.display());
    }
    Ok(())
}

import AppKit
import Darwin
import Foundation

/// Small one-shot bootstrap for AppBrowser.app.
///
/// eframe/winit install their own NSApplication delegate and only let us add
/// openURLs handling after the app creator runs. A document-open event on a
/// cold launch arrives before that point. This bootstrap catches the initial
/// event (or URL), spawns the Rust AppBrowser with the captured URL as a
/// normal command-line argument, and exits.
///
/// When the Rust app is already running, its own (added) delegate method
/// handles later open events; this launcher has already exited by then.

final class BootstrapDelegate: NSObject, NSApplicationDelegate {
    private var urls: [URL] = []
    private var finishScheduled = false

    func applicationDidFinishLaunching(_ notification: Notification) {
        scheduleHandoff()
    }

    func application(_ application: NSApplication, open urls: [URL]) {
        self.urls.append(contentsOf: urls)
        scheduleHandoff()
    }

    private func scheduleHandoff() {
        if finishScheduled { return }
        finishScheduled = true
        // Give AppKit a moment to deliver all URLs belonging to this launch.
        DispatchQueue.main.asyncAfter(deadline: .now() + 0.25) { [weak self] in
            self?.handoff()
        }
    }

    private func handoff() -> Never {
        let worker = Bundle.main.executableURL!
            .deletingLastPathComponent()
            .appendingPathComponent("apex-appbrowser")

        // The prototype worker accepts one input. For multi-file opens, the
        // first captured URL wins; later ones can be opened from Finder again.
        var arguments = urls.prefix(1).map { $0.absoluteString }

        let process = Process()
        process.executableURL = worker
        process.arguments = arguments
        do {
            try process.run()
        } catch {
            let alert = NSAlert()
            alert.messageText = "AppBrowser could not start"
            alert.informativeText = error.localizedDescription
            alert.runModal()
            exit(1)
        }
        arguments.removeAll()
        exit(0)
    }
}

let application = NSApplication.shared
let delegate = BootstrapDelegate()
application.delegate = delegate
application.setActivationPolicy(.accessory)
application.run()
